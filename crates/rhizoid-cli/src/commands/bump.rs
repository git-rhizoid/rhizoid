//! `rhizoid bump [now]` - every pin of a graph in one place: each tool's and each slice's, what it names and the
//! newest release. With `now`, each pin that is behind and names `rhizoid-bump` as its mover is bumped on a branch of its follower's clone (gated
//! when the tool says so), pushed and its pull request opened when asked. Slices are moved by `follow`.
//! A bump that fails as an earlier one of the same pin did is `held`: recorded in its pull request, tried again when
//! the source releases or the follower's main moves, and no failure of the round.
//! It ends 0 when every pin is current (or, with `now`, every pin it moves bumped, held, or refused only for a
//! standing reason status reports as drift: its tag name copied), 1 when this run failed at something, 2 when it
//! could not run.

use crate::commands::held::{self, Bumps, Held};
use crate::git_cli::{GitCli, Programs};
use crate::git_repos::GitRepos;
use rhizoid_core::held::Mark;
use rhizoid_core::pins::{bump, bump_slice, plan, BumpAt, Bumped, Declared, Kind, Over, Pin};
use rhizoid_core::{GitPort, Graph, Repos};
use std::path::PathBuf;

/// What bump was asked, with every default already decided.
pub struct Ask {
    pub graph: PathBuf,
    pub root: PathBuf,
    pub worktrees: PathBuf,
    pub now: bool,
    pub push: bool,
    pub pr: bool,
    pub land: bool,
    pub only: Option<String>,
    pub fetch: bool,
    pub json: bool,
}

/// The pull request command: gh, filled from the bump's commit.
const PR: &[&str] = &["gh", "pr", "create", "--fill", "--head", "{branch}"];

/// The draft pull request command for a bump whose gate failed: gh, its title and body rhizoid's.
const DRAFT: &[&str] = &[
    "gh", "pr", "create", "--draft", "--head", "{branch}", "--title", "{title}", "--body", "{body}",
];

/// One pin and, with `now`, how its bump ended.
#[derive(serde::Serialize)]
struct Row {
    #[serde(flatten)]
    pin: Pin,
    state: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    bump: Option<Bumped>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<String>,
    /// The earlier pull requests of the same pin this bump's replaced, closed.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    replaced: Vec<String>,
    /// Earlier pull requests could not be read or closed: why.
    #[serde(skip_serializing_if = "Option::is_none")]
    replace_error: Option<String>,
    /// Why a held pin did not land.
    #[serde(skip_serializing_if = "Option::is_none")]
    why: Option<String>,
    /// The open pull request a held pin waits in, when this run opened none.
    #[serde(skip_serializing_if = "Option::is_none")]
    held_pr: Option<String>,
    /// Refused for a standing reason status reports as drift: a checkout of the follower builds against a worktree of
    /// the source (patched-to-worktree), or a sum cannot be moved (pin-sha256, or the pin behind).
    #[serde(skip)]
    standing: bool,
}

/// Print every pin; whether all is as asked.
pub fn run(ask: &Ask) -> Result<bool, String> {
    if !ask.now && (ask.push || ask.pr || ask.land) {
        return Err("--push, --pr and --land change followers' remotes: they go with `bump now`"
            .to_string());
    }
    let text = std::fs::read_to_string(&ask.graph)
        .map_err(|e| format!("cannot read the graph file {}: {e}", ask.graph.display()))?;
    let graph = Graph::parse(&text).map_err(|e| format!("{}: {e}", ask.graph.display()))?;
    if ask.land && graph.bump.land.is_none() {
        return Err(format!(
            "--land runs the graph's [bump] land command, and {} names none (land = [\"land\"])",
            ask.graph.display()
        ));
    }
    let repos = GitRepos::new(&ask.root, &graph, ask.fetch);
    let pins: Vec<Pin> = plan(&graph, &repos)
        .map_err(|e| e.to_string())?
        .into_iter()
        .filter(|p| ask.only.as_deref().map_or(true, |o| p.follower.as_str() == o))
        .collect();
    if let (Some(only), true) = (&ask.only, pins.is_empty()) {
        return Err(format!("--only {only}: no pin of the graph is that follower's"));
    }
    let mut rows = Vec::new();
    for pin in pins {
        let mut row = Row {
            state: if pin.current() { "current" } else { "behind" },
            bump: None,
            error: None,
            replaced: Vec::new(),
            replace_error: None,
            why: None,
            held_pr: None,
            standing: false,
            pin,
        };
        // a release this pin's sums could not be read from is this pin's error alone
        if let Some(e) = row.pin.sum_error() {
            row.error = Some(e.to_string());
            row.state = "error";
        }
        // a pin another job moves is listed, never moved here: each pin has one mover
        if ask.now && row.state == "behind" && row.pin.moved_by_bump() {
            // a follower built against a worktree of the source moves nothing until the override is out; one pin's
            // failure is its own: the others are still bumped, and every one is reported
            let clone = ask.root.join(graph.clone_path(&row.pin.follower));
            let tried_on = GitCli::new(&clone).commit(&graph.rev).ok().flatten();
            let outcome = match row.pin.tool {
                Some(t) => {
                    let source = &graph.tools[t].source;
                    rhizoid_core::local_patch::override_of(&repos, &row.pin.follower, source)
                        .map_err(|e| e.to_string())
                        .map(|o| o.map(|o| o.describe(source)))
                }
                None => Ok(None),
            }
            .and_then(|built_against| match built_against {
                Some(how) => {
                    row.standing = true;
                    Ok(Bumped::Refused { why: format!("built against a worktree: {how}") })
                }
                None => {
                    row.standing = row
                        .pin
                        .tool
                        .is_some_and(|t| row.pin.sum_refusal(&graph.tools[t].tag_prefix).is_some());
                    bump_unless_copied(ask, &graph, &row.pin, None)
                }
            });
            match outcome.and_then(|o| retry_held(ask, &graph, &mut row, o)) {
                Ok((outcome, retried)) => settle(ask, &graph, &mut row, outcome, retried, tried_on),

                Err(e) => {
                    row.state = "error";
                    row.error = Some(e);
                }
            }
        }
        // a pin that landed some other way leaves no pull request of its bumps open
        if ask.now && (ask.pr || ask.land) && row.pin.current() && row.pin.moved_by_bump() {
            close_landed(ask, &graph, &mut row);
        }
        rows.push(row);
    }
    let mut report = render(&rows, ask.json);
    // a tag origin moved that a clone holds as it was is kept and said: after the pins in the text report, on
    // stderr beside the JSON one, whose stdout stays the pins; the exit still says only how the pins stand
    for (i, finding) in repos.fetch_findings().iter().enumerate() {
        if ask.json {
            eprintln!("rhizoid: {finding}");
        } else {
            report.push_str(&format!("finding.{}={finding}\n", i + 1));
        }
    }
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)?;
    // with `now`, how the pins another job moves stand is that job's to say
    // an earlier pull request left open is a failure of this run: the next run says branch-exists and never retries
    Ok(rows.iter().filter(|r| !ask.now || r.pin.moved_by_bump()).all(|r| {
        r.replace_error.is_none()
            && match r.state {
                // held: it failed before for this reason and is recorded in its pull request
                "current" | "branch-exists" | "held" => true,
                "bumped" => match &r.bump {
                    Some(Bumped::Bumped { pr_error, landed, .. }) => {
                        pr_error.is_none() && (*landed || !ask.land)
                    }
                    _ => false,
                },
                // refused for a standing reason status reports as drift (pin-copies, patched-to-worktree): status and patrol carry it, and a
                // run that failed at nothing is no failure - an hourly unit stays green for a known finding
                "refused" => {
                    let drift =
                        !r.pin.copies.is_empty() || r.pin.declared.iter().any(Declared::missing);
                    ask.now && (drift || r.standing)
                }
                _ => false,
            }
    }))
}

/// The held bump this run tried again.
struct Retried {
    branch: String,
    url: String,
    /// The commit recorded before this try.
    tip: String,
    draft: bool,
}

/// A bump whose branch waits with a recorded failure is tried again, landing, once the follower's main has moved: the
/// same branch and pull request. Else the row is held, or stays `branch-exists` when nothing is recorded or a hand
/// took the branch up.
fn retry_held(
    ask: &Ask,
    graph: &Graph,
    row: &mut Row,
    outcome: Bumped,
) -> Result<(Bumped, Option<Retried>), String> {
    let branch = match &outcome {
        Bumped::BranchExists { branch } if ask.pr || ask.land => branch.clone(),
        _ => return Ok((outcome, None)),
    };
    let clone = ask.root.join(graph.clone_path(&row.pin.follower));
    let bumps = Bumps::of(&clone, &row.pin)?;
    let Some((open, mark)) = bumps.on(&branch).and_then(|o| Some((o, o.mark()?))) else {
        return Ok((outcome, None));
    };
    match held::standing(&clone, &graph.rev, &branch, &mark)? {
        Held::Retry if ask.land => {}
        Held::Taken => return Ok((outcome, None)),
        Held::Waits | Held::Retry => {
            row.why = Some(mark.reason);
            row.held_pr = Some(open.url.clone());
            return Ok((outcome, None));
        }
    }
    let argv = |args: &[&str]| args.iter().map(|s| s.to_string()).collect::<Vec<_>>();
    // a draft was opened saying its gate failed: once the gate passes, neither its state nor its title says so (its
    // body keeps the record, and whatever a person wrote)
    let title = open.title.trim_end_matches(" (its gate failed)");
    let before_land = if open.draft {
        vec![
            argv(&["gh", "pr", "ready", &open.url]),
            argv(&["gh", "pr", "edit", &open.url, "--title", title]),
        ]
    } else {
        Vec::new()
    };

    let over = Over { tip: open.tip.clone(), url: open.url.clone(), before_land };
    let retried = Retried {
        branch: branch.clone(),
        url: open.url.clone(),
        tip: open.tip.clone(),
        draft: open.draft,
    };
    Ok((bump_unless_copied(ask, graph, &row.pin, Some(&over))?, Some(retried)))
}

/// How the pin's bump ended, and what that does to the follower's pull requests: a failure is recorded in the bump's,
/// one alike an earlier one holds the pin, and a newer bump's replaces the earlier ones. `tried_on` is the follower's
/// revision as the bump found it: land fetches, so what arrived while it checked is not yet tried.
fn settle(
    ask: &Ask,
    graph: &Graph,
    row: &mut Row,
    outcome: Bumped,
    retried: Option<Retried>,
    tried_on: Option<String>,
) {
    row.state = match &outcome {
        Bumped::Bumped { .. } => "bumped",
        Bumped::BranchExists { .. } if row.why.is_some() => "held",
        Bumped::BranchExists { .. } => "branch-exists",
        Bumped::GatedOut { .. } => "gated-out",
        Bumped::Refused { .. } => "refused",
    };
    let clone = ask.root.join(graph.clone_path(&row.pin.follower));
    // the pull request this run wrote to, and the commit its record is of
    let wrote = match (&outcome, &retried) {
        (Bumped::Bumped { branch, tip, pr: Some(url), .. }, _) => Some((branch, url, tip)),
        (Bumped::GatedOut { branch: Some(branch), tip: Some(tip), pr: Some(url), .. }, _) => {
            Some((branch, url, tip))
        }
        // tried again and not even committed: still to be recorded, or every round would try it
        (Bumped::Refused { .. }, Some(r)) => Some((&r.branch, &r.url, &r.tip)),
        _ => None,
    };
    if let Some((branch, url, pushed)) = wrote {
        let why = match &outcome {
            Bumped::Refused { why } => {
                Some(rhizoid_core::held::reasoned(&format!("refused: {why}")))
            }
            _ => rhizoid_core::held::reason(&outcome),
        };
        let settled = Bumps::of(&clone, &row.pin).and_then(|bumps| {
            if let Some(why) = why {
                let alike = bumps.failed_alike(&why);
                let tip = held::recorded_tip(&clone, &bumps, branch, pushed)?;
                let base = tried_on.ok_or_else(|| format!("the clone has no {}", graph.rev))?;
                held::record(&clone, url, &Mark { tip, base, reason: why.clone() })?;
                held::forget(&clone, branch)?;

                if alike {
                    row.state = "held";
                    row.why = Some(why);
                    row.held_pr = matches!(outcome, Bumped::Refused { .. }).then(|| url.clone());
                }
            }
            if matches!(outcome, Bumped::GatedOut { .. })
                && retried.as_ref().is_some_and(|r| !r.draft)
            {
                held::draft(&clone, url)?;
            }
            let comment = format!("Replaced by {url}, the bump to {}.", row.pin.latest);
            let (closed, error) = bumps.close(&clone, Some(branch), &comment);
            row.replaced = closed;
            error.map_or(Ok(()), Err)
        });
        row.replace_error = settled.err();
    }
    row.bump = Some(outcome);
}

/// Close the open pull requests of a current pin's bumps: the pin landed, so what they held is over.
fn close_landed(ask: &Ask, graph: &Graph, row: &mut Row) {
    let clone = ask.root.join(graph.clone_path(&row.pin.follower));
    let closed = held::has_bump_branch(&clone, &row.pin).and_then(|seen| {
        if !seen {
            return Ok(());
        }
        let comment = format!("The pin is at {} already.", row.pin.latest);
        let (closed, error) = Bumps::of(&clone, &row.pin)?.close(&clone, None, &comment);
        row.replaced = closed;
        error.map_or(Ok(()), Err)
    });
    row.replace_error = closed.err();
}

/// A pin whose tag name is written in more places than its pin file is refused: bump would move one copy of several.
fn bump_unless_copied(
    ask: &Ask,
    graph: &Graph,
    pin: &Pin,
    over: Option<&Over>,
) -> Result<Bumped, String> {
    if pin.copies.is_empty() {
        return bump_one(ask, graph, pin, over);
    }
    Ok(Bumped::Refused {
        why: format!(
            "its tag name is also written in {}: move every copy to one place, then bump",
            pin.copies.join(", ")
        ),
    })
}

fn bump_one(ask: &Ask, graph: &Graph, pin: &Pin, over: Option<&Over>) -> Result<Bumped, String> {
    let clone = ask.root.join(graph.clone_path(&pin.follower));
    let git = GitCli::new(&clone);
    let main = git.main_clone().map_err(|e| e.to_string())?;
    let home = crate::commands::assemble::rhizoid_home(&ask.worktrees, &main)?;
    let pr: Vec<String> = PR.iter().map(|s| s.to_string()).collect();
    let draft: Vec<String> = DRAFT.iter().map(|s| s.to_string()).collect();
    let at = BumpAt {
        rev: &graph.rev,
        home: &home,
        push: ask.push,
        pr: (ask.pr || ask.land).then_some(pr.as_slice()),
        land: if ask.land { graph.bump.land.as_deref() } else { None },
        draft: (ask.pr || ask.land).then_some(draft.as_slice()),
        over,
    };
    match (pin.tool, pin.slice) {
        (Some(t), _) => bump(&git, &Programs, &graph.tools[t], pin, &at).map_err(|e| e.to_string()),
        (None, Some(s)) => {
            let slice = &graph.slices[s];
            let source = ask.root.join(graph.clone_path(&slice.source));
            let source =
                std::fs::canonicalize(&source).map_err(|e| format!("{}: {e}", source.display()))?;
            bump_slice(&git, &GitCli::new(&source), &Programs, slice, &source, pin, &at)
                .map_err(|e| e.to_string())
        }
        (None, None) => Err("a pin names neither a tool nor a slice".to_string()),
    }
}

fn render(rows: &[Row], json: bool) -> String {
    if json {
        return serde_json::to_string_pretty(rows).expect("rows serialise") + "\n";
    }
    let mut out = String::new();
    for (i, r) in rows.iter().enumerate() {
        let k = |f: &str| format!("pin.{}.{f}", i + 1);
        let mut put = |key: String, v: &str| out.push_str(&format!("{key}={v}\n"));
        put(k("follower"), r.pin.follower.as_str());
        put(k("moved_by"), &r.pin.moved_by);
        if !r.pin.copies.is_empty() {
            put(k("copies"), &r.pin.copies.join(" "));
        }
        for declared in &r.pin.declared {
            put(k("declared_copy"), &declared.to_string());
        }
        put(
            k("kind"),
            match r.pin.kind {
                Kind::Tool => "tool",
                Kind::Slice => "slice",
            },
        );
        put(k("name"), &r.pin.name);
        put(k("file"), &r.pin.file);
        put(k("pinned"), r.pin.pinned.as_deref().unwrap_or("none"));
        put(k("latest"), &r.pin.latest);
        if let Some(rev) = &r.pin.rev {
            put(k("pinned_rev"), rev.pinned_rev.as_deref().unwrap_or("none"));
            put(k("latest_rev"), &rev.latest_rev);
        }
        for (n, sum) in r.pin.sha256.iter().enumerate() {
            let k = |f: &str| k(&format!("sha256.{}.{f}", n + 1));
            put(k("at"), &sum.at);
            put(k("of"), &sum.of);
            put(k("pinned"), sum.pinned.as_deref().unwrap_or("none"));
            put(k("latest"), sum.latest.as_deref().unwrap_or("none"));
        }
        put(k("state"), r.state);
        match &r.bump {
            Some(Bumped::Bumped { branch, pushed, pr, pr_error, landed, land_error, .. }) => {
                put(k("branch"), branch);
                put(k("pushed"), if *pushed { "yes" } else { "no" });
                if let Some(pr) = pr {
                    put(k("pr"), pr);
                }
                if let Some(e) = pr_error {
                    put(k("pr_error"), e.lines().last().unwrap_or(""));
                }
                if *landed {
                    put(k("landed"), "yes");
                }
                if let Some(e) = land_error {
                    put(k("landed"), "no");
                    put(k("land_error"), e.lines().last().unwrap_or(""));
                }
            }
            Some(Bumped::BranchExists { branch }) => put(k("branch"), branch),
            Some(Bumped::GatedOut { exit, output, branch, pr, pr_error, .. }) => {
                put(k("gate.exit"), &exit.map_or("signal".to_string(), |e| e.to_string()));
                // all of it, a line each, so the journal holds what the gate said
                if output.is_empty() {
                    put(k("gate.output"), "");
                }
                for line in rhizoid_core::pins::shown_lines(output) {
                    put(k("gate.output"), &line);
                }
                if let Some(branch) = branch {
                    put(k("branch"), branch);
                    put(k("pushed"), "yes");
                }
                if let Some(pr) = pr {
                    put(k("pr"), pr);
                    put(k("draft"), "yes");
                }
                if let Some(e) = pr_error {
                    put(k("pr_error"), e.lines().last().unwrap_or(""));
                }
            }
            Some(Bumped::Refused { why }) => put(k("why"), why),
            None => {}
        }
        if let Some(why) = &r.why {
            put(k("why"), why);
        }
        if let Some(pr) = &r.held_pr {
            put(k("pr"), pr);
        }
        if !r.replaced.is_empty() {
            put(k("replaced"), &r.replaced.join(" "));
        }
        if let Some(e) = &r.replace_error {
            put(k("replace_error"), e.lines().last().unwrap_or(""));
        }
        if let Some(e) = &r.error {
            put(k("error"), e);
        }
    }
    out
}
