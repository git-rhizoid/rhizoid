//! `rhizoid use-worktree MODULE DIR` - build a consumer against a worktree of the cutting MODULE before a cut tag
//! holds the change: each package the consumer takes from MODULE by git is patched to its folder in DIR, in the
//! consumer's own `.cargo/config.toml`, kept out of its commits. `rhizoid use-tag MODULE` takes that out again, and
//! the consumer builds against its pinned tag. Which file pins MODULE is the graph's: its `[[tool]]` edges whose
//! source is MODULE.

use crate::git_cli::git_in;
use rhizoid_core::graph::RepoName;
use rhizoid_core::local_patch::{git_dependencies, part, with_part, without_part, CONFIG};
use rhizoid_core::Graph;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// What use-worktree and use-tag were asked, with every default already decided.
pub struct Ask {
    /// The cutting.
    pub module: String,
    /// use-worktree: the worktree to build against; use-tag: none.
    pub worktree: Option<PathBuf>,
    /// The consumer's checkout.
    pub repo: PathBuf,
    /// The graph whose `[[tool]]` edges say which files pin the module.
    pub graph: PathBuf,
}

/// Patch the consumer's build to the worktree, then say what was written.
pub fn use_worktree(ask: &Ask) -> Result<(), String> {
    let module = module(&ask.module)?;
    let worktree = ask.worktree.as_deref().ok_or("use-worktree needs the worktree: DIR")?;
    let worktree = std::fs::canonicalize(worktree)
        .map_err(|e| format!("the worktree {}: {e}", worktree.display()))?;
    let deps = consumed(ask, &module)?;
    let folders = packages(&worktree)?;
    let mut by_url: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for d in &deps {
        let folder = folders.get(&d.package).ok_or_else(|| {
            format!(
                "{} has no package {}: is it a worktree of {module}?",
                worktree.display(),
                d.package
            )
        })?;
        by_url.entry(d.url.clone()).or_default().push((d.package.clone(), folder.clone()));
    }
    let patches: Vec<(String, Vec<(String, String)>)> = by_url.into_iter().collect();
    refuse_tracked(&ask.repo)?;
    let file = ask.repo.join(CONFIG);
    let text = read_or_empty(&file)?;
    let written = with_part(&text, &module, &part(&module, &patches))
        .map_err(|e| format!("{}: {e}", file.display()))?;
    written.parse::<toml::Table>().map_err(|e| {
        format!("{} with the override would not be valid TOML: {e}", file.display())
    })?;
    let excluded = keep_out(&ask.repo)?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&file, written).map_err(|e| format!("{}: {e}", file.display()))?;
    let mut report = format!(
        "verb=use-worktree\nmodule={module}\nrepo={}\nconfig={CONFIG}\n",
        ask.repo.display()
    );
    let mut n = 0;
    for (url, packages) in &patches {
        for (package, folder) in packages {
            n += 1;
            report.push_str(&format!("patch.{n}={url} {package} -> {folder}\n"));
        }
    }
    report.push_str(&format!("kept-out={excluded}\n"));
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)
}

/// Take the override out: the consumer builds against its pinned tag again.
pub fn use_tag(ask: &Ask) -> Result<(), String> {
    let module = module(&ask.module)?;
    let file = ask.repo.join(CONFIG);
    let text = read_or_empty(&file)?;
    let (rest, found) =
        without_part(&text, &module).map_err(|e| format!("{}: {e}", file.display()))?;
    if !found {
        return Err(format!("{} has no override of {module} that rhizoid wrote", file.display()));
    }
    if rest.trim().is_empty() {
        std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
        // the folder goes too when the file was all it held
        if let Some(dir) = file.parent() {
            let _ = std::fs::remove_dir(dir);
        }
    } else {
        std::fs::write(&file, rest).map_err(|e| format!("{}: {e}", file.display()))?;
    }
    let report =
        format!("verb=use-tag\nmodule={module}\nrepo={}\nconfig={CONFIG}\n", ask.repo.display());
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)
}

fn module(name: &str) -> Result<RepoName, String> {
    RepoName::try_from(name.to_string()).map_err(|e| format!("the module {name}: {e}"))
}

/// The packages the consumer takes from `module` by git, read from each file a `[[tool]]` edge pins it in.
fn consumed(
    ask: &Ask,
    module: &RepoName,
) -> Result<Vec<rhizoid_core::local_patch::GitDependency>, String> {
    let text = std::fs::read_to_string(&ask.graph)
        .map_err(|e| format!("cannot read the graph file {}: {e}", ask.graph.display()))?;
    let graph = Graph::parse(&text).map_err(|e| format!("{}: {e}", ask.graph.display()))?;
    // only a Cargo manifest takes a package by git; the same source pinned in another file is no build of it
    let mut pins: Vec<&str> = graph
        .tools
        .iter()
        .filter(|t| &t.source == module)
        .map(|t| t.pin.as_str())
        .filter(|p| Path::new(p).file_name().is_some_and(|n| n == "Cargo.toml"))
        .collect();
    pins.sort_unstable();
    pins.dedup();
    if pins.is_empty() {
        return Err(format!(
            "no [[tool]] edge of the graph pins {module} in a Cargo.toml: nothing says which packages it takes"
        ));
    }
    let mut deps = Vec::new();
    for pin in &pins {
        let path = ask.repo.join(pin);
        let Ok(manifest) = std::fs::read_to_string(&path) else { continue };
        deps.extend(
            git_dependencies(&manifest, module).map_err(|e| format!("{}: {e}", path.display()))?,
        );
    }
    deps.sort();
    deps.dedup();
    if deps.is_empty() {
        return Err(format!(
            "{} takes nothing from {module} by git in {}",
            ask.repo.display(),
            pins.join(", ")
        ));
    }
    Ok(deps)
}

/// Each package of the worktree's workspace and its folder, as cargo itself reads them.
fn packages(worktree: &Path) -> Result<BTreeMap<String, String>, String> {
    let manifest = worktree.join("Cargo.toml");
    let out = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1", "--manifest-path"])
        .arg(&manifest)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata --manifest-path {}: {}",
            manifest.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| format!("cargo metadata printed no JSON: {e}"))?;
    let mut folders = BTreeMap::new();
    for p in meta["packages"].as_array().into_iter().flatten() {
        let (Some(name), Some(path)) = (p["name"].as_str(), p["manifest_path"].as_str()) else {
            continue;
        };
        if let Some(dir) = Path::new(path).parent() {
            folders.insert(name.to_string(), dir.display().to_string());
        }
    }
    Ok(folders)
}

/// A config the consumer commits would carry the override into its commits: refused.
fn refuse_tracked(repo: &Path) -> Result<(), String> {
    if git_ok(repo, &["ls-files", "--error-unmatch", "--", CONFIG])? {
        return Err(format!(
            "{} tracks {CONFIG}: an override there would be committed; move what it holds elsewhere first",
            repo.display()
        ));
    }
    Ok(())
}

/// Keep the config out of the consumer's commits: ignored already, or named in the clone's own exclude file.
fn keep_out(repo: &Path) -> Result<String, String> {
    if git_ok(repo, &["check-ignore", "-q", "--", CONFIG])? {
        return Ok("ignored already".to_string());
    }
    let exclude =
        git_in(repo, &["rev-parse", "--path-format=absolute", "--git-path", "info/exclude"])?;
    let exclude = PathBuf::from(exclude.trim());
    let mut text = read_or_empty(&exclude)?;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(&format!("/{CONFIG}\n"));
    if let Some(dir) = exclude.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&exclude, text).map_err(|e| format!("{}: {e}", exclude.display()))?;
    if !git_ok(repo, &["check-ignore", "-q", "--", CONFIG])? {
        return Err(format!(
            "{CONFIG} is still not ignored after naming it in {}",
            exclude.display()
        ));
    }
    Ok(exclude.display().to_string())
}

/// Whether git in `dir` succeeds (exit 0) or says no (exit 1); anything else is an error.
fn git_ok(dir: &Path, args: &[&str]) -> Result<bool, String> {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(crate::git_repos::failure(args, &out)),
    }
}

fn read_or_empty(file: &Path) -> Result<String, String> {
    match std::fs::read_to_string(file) {
        Ok(t) => Ok(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(format!("{}: {e}", file.display())),
    }
}
