//! `rhizoid assemble LIST` - one named list of a lab's list file merged onto its base in a fresh worktree of
//! rhizoid's home, and tagged `int/DEVICE/LIST/BASE/N`. It ends 0 when tagged (and equal to `--reproduces`, if
//! asked), 1 when it stopped at a conflict or the tree differs, 2 when it could not run.

use crate::git_cli::GitCli;
use rhizoid_core::assemble::{assemble, Ask as CoreAsk, Lists, Report};
use rhizoid_core::candidate::{drop_candidate, hold, release, Why};
use rhizoid_core::share::share;
use std::path::{Component, Path, PathBuf};

/// What assemble was asked, with every default already decided.
pub struct Ask {
    /// The list's name in the file.
    pub list: String,
    /// The list file.
    pub lists: PathBuf,
    /// The clone the branches are in.
    pub repo: PathBuf,
    /// The agent worktree home (`AGENT_WORKTREES`, else `~/.local/share/agent-worktrees`).
    pub worktrees: PathBuf,
    /// The worktree folder asked for, if any.
    pub worktree: Option<PathBuf>,
    pub fetch: bool,
    pub reproduces: Option<String>,
    pub json: bool,
    /// The graph file, when given: its reference tags are refused as a base or an entry.
    pub graph: Option<PathBuf>,
    /// Push the tag, the base and the entries' branches to the clone's `origin`, never moving one it holds.
    pub push: bool,
    /// Why the tag made is held back as a candidate, when it is to be.
    pub hold: Option<Why>,
}

/// What is done to a tag held, or to be held, as a candidate.
pub enum Candidate {
    Hold { tag: String, why: Why },
    Release { tag: String, why: Option<Why> },
    Drop { tag: String, force: bool },
}

/// `assemble --hold --tag`, `--release` and `--drop`; print what was done.
pub fn candidate(repo: &Path, of: &Candidate) -> Result<(), String> {
    let git = GitCli::new(repo);
    rhizoid_core::candidate::prune(&git).map_err(|e| e.to_string())?;
    let report = match of {
        Candidate::Hold { tag, why } => {
            let h = hold(&git, tag, why).map_err(|e| e.to_string())?;
            format!("held={tag}\nsince={}\nwhy={}\n", h.since, h.why)
        }
        Candidate::Release { tag, why } => {
            let h = release(&git, tag, why.as_ref()).map_err(|e| e.to_string())?;
            let r = h.released.ok_or_else(|| format!("{tag} is still held"))?;
            let why = r.why.map_or_else(String::new, |w| format!("released_why={w}\n"));
            format!("released={tag}\nsince={}\nreleased_at={}\n{why}", h.since, r.at)
        }
        Candidate::Drop { tag, force } => {
            drop_candidate(&git, tag, *force).map_err(|e| e.to_string())?;
            format!("dropped={tag}\n")
        }
    };
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)
}

/// The agent worktree home when `AGENT_WORKTREES` is not set: `~/.local/share/agent-worktrees`.
pub fn default_worktrees(home: Option<&str>) -> Result<PathBuf, String> {
    match home {
        Some(h) if !h.is_empty() => Ok(Path::new(h).join(".local/share/agent-worktrees")),
        _ => Err("no AGENT_WORKTREES and no HOME to find ~/.local/share/agent-worktrees from"
            .to_string()),
    }
}

/// Print the report; whether it did what was asked.
pub fn run(ask: &Ask) -> Result<bool, String> {
    let text = std::fs::read_to_string(&ask.lists)
        .map_err(|e| format!("cannot read the list file {}: {e}", ask.lists.display()))?;
    let lists = Lists::parse(&text).map_err(|e| format!("{}: {e}", ask.lists.display()))?;
    let list = lists.get(&ask.list)?;
    let git = GitCli::new(&ask.repo);
    let clone = git.main_clone().map_err(|e| format!("no clone at {}: {e}", ask.repo.display()))?;
    let home = rhizoid_home(&ask.worktrees, &clone)?;
    let worktree = ask.worktree.as_deref().map(real_as_far_as_it_exists).transpose()?;
    let (mut references, mut releases) = (Vec::new(), Vec::new());
    if let Some(path) = &ask.graph {
        let text = std::fs::read_to_string(path)
            .map_err(|e| format!("cannot read the graph file {}: {e}", path.display()))?;
        let graph =
            rhizoid_core::Graph::parse(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        references = graph.references.iter().map(|r| r.tag.clone()).collect();
        // this clone's own edge alone says what its releases are named, as status reads it
        // of two paths the folder ends with, the longer one names it
        releases = graph
            .integrations
            .iter()
            .filter(|i| clone.ends_with(graph.clone_path(&i.repo)))
            .max_by_key(|i| Path::new(graph.clone_path(&i.repo)).components().count())
            .map(|i| i.release_prefix.clone())
            .into_iter()
            .collect();
    }
    if releases.is_empty() {
        releases.push("v".to_string());
    }
    let mut report = assemble(
        &git,
        &CoreAsk {
            name: lists.name.as_deref(),
            tag: &lists.tag,
            list_name: &ask.list,
            list,
            home: &home,
            worktree: worktree.as_deref(),
            fetch: ask.fetch,
            reproduces: ask.reproduces.as_deref(),
            references: &references,
            hold: ask.hold.as_ref(),
        },
    )
    .map_err(|e| e.to_string())?;
    // a push that could not be made still says what was assembled
    let pushed = push(&git, ask, &releases, &mut report);
    crate::commands::status::write_report(
        &mut std::io::stdout().lock(),
        &render(&report, ask.json),
    )?;
    pushed?;
    Ok(report.ok())
}

/// `--push`: share the tag and what its list names, when there is a tag that is the result.
fn push(git: &GitCli, ask: &Ask, releases: &[String], report: &mut Report) -> Result<(), String> {
    if let (true, true, Some(tag)) = (ask.push, report.made(), report.tag.clone()) {
        report.push = Some(share(git, report, &tag, releases).map_err(|e| e.to_string())?);
    }
    Ok(())
}

/// The report as `key=value` lines, or as JSON.
pub fn render(report: &Report, json: bool) -> String {
    if json {
        return serde_json::to_string_pretty(report).expect("a report serialises") + "\n";
    }
    report.key_values().into_iter().map(|(k, v)| format!("{k}={v}\n")).collect()
}

/// rhizoid's worktree home for a clone, `WORKTREES/CLONE/rhizoid` (named after the main clone's folder), as
/// real a path as exists yet; git makes the folders when it adds the first worktree.
pub fn rhizoid_home(worktrees: &Path, clone: &Path) -> Result<PathBuf, String> {
    let name =
        clone.file_name().ok_or_else(|| format!("{} has no folder name", clone.display()))?;
    real_as_far_as_it_exists(&worktrees.join(name).join("rhizoid"))
}

/// `wanted` (relative to the current folder) with its longest existing part resolved to a real path, so a
/// symbolic link cannot carry it outside the home; `.` and `..` in what does not exist yet are kept, and refused.
pub fn real_as_far_as_it_exists(wanted: &Path) -> Result<PathBuf, String> {
    let cwd =
        std::env::current_dir().map_err(|e| format!("cannot read the current folder: {e}"))?;
    let full = cwd.join(wanted);
    let mut existing = full.clone();
    let mut rest = Vec::new();
    while !existing.exists() {
        match (existing.file_name(), existing.parent()) {
            (Some(n), Some(p)) => {
                rest.push(n.to_os_string());
                existing = p.to_path_buf();
            }
            _ => break,
        }
    }
    let has_dots = full.components().any(|c| matches!(c, Component::ParentDir | Component::CurDir));
    if has_dots {
        return Ok(full);
    }
    let mut real =
        std::fs::canonicalize(&existing).map_err(|e| format!("{}: {e}", existing.display()))?;
    for n in rest.into_iter().rev() {
        real.push(n);
    }
    Ok(real)
}

/// `rhizoid assemble --done TAG`: unlock and remove the worktree assemble locked for TAG; print what went.
pub fn done(repo: &Path, tag: &str, force: bool) -> Result<(), String> {
    let path =
        rhizoid_core::assemble::done(&GitCli::new(repo), tag, force).map_err(|e| e.to_string())?;
    crate::commands::status::write_report(
        &mut std::io::stdout().lock(),
        &format!("done={tag}\nremoved={path}\n"),
    )
}
