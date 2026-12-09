//! `rhizoid use-worktree MODULE DIR` - build a consumer against a worktree of the cutting MODULE before a cut tag
//! holds the change: each package the consumer takes from MODULE by git is patched to its folder in DIR, in the
//! consumer's own `.cargo/config.toml`, kept out of its commits. `rhizoid use-tag MODULE` takes that out again, and
//! the consumer builds against its pinned tag. Which file pins MODULE is the graph's: its `[[tool]]` edges whose
//! source is MODULE.

use crate::git_cli::git_in;
use rhizoid_core::graph::RepoName;
use rhizoid_core::local_patch::{
    git_dependencies, part, same_but_for, with_part, without_folder_entries, without_part, CONFIG,
    LOCK,
};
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
    let (pins, deps) = consumed(ask, &module)?;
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
    let found = found_now(&ask.repo, &pins, &deps)?;
    let overridden = without_part(&text, &module).map(|(_, had)| had).unwrap_or(false);
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&file, written).map_err(|e| format!("{}: {e}", file.display()))?;
    // kept only once the override is in: a run that failed before leaves nothing for use-tag to give back
    let kept = keep_lock(&ask.repo, &module, &found, overridden)?;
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
    report.push_str(&format!("kept-out={excluded}\nlock-kept={kept}\n"));
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)
}

/// Take the override out: the consumer builds against its pinned tag again.
pub fn use_tag(ask: &Ask) -> Result<(), String> {
    let module = module(&ask.module)?;
    let file = ask.repo.join(CONFIG);
    let text = read_or_empty(&file)?;
    let (rest, found) =
        without_part(&text, &module).map_err(|e| format!("{}: {e}", file.display()))?;
    let kept = kept_file(&ask.repo, &module)?;
    if !found && !kept.exists() {
        return Err(format!("{} has no override of {module} that rhizoid wrote", file.display()));
    }
    // with no part but a kept lock, a use-tag that took the override out and then failed at the lock: the lock alone
    if found {
        take_out(&file, &rest)?;
    }
    let lock = give_back_lock(&ask.repo, &module)?;
    let report = format!(
        "verb=use-tag\nmodule={module}\nrepo={}\nconfig={CONFIG}\nlock={lock}\n",
        ask.repo.display()
    );
    crate::commands::status::write_report(&mut std::io::stdout().lock(), &report)
}

/// Write the config without rhizoid's part: the file goes when nothing else was in it, and its folder with it.
fn take_out(file: &Path, rest: &str) -> Result<(), String> {
    if rest.trim().is_empty() {
        std::fs::remove_file(file).map_err(|e| format!("{}: {e}", file.display()))?;
        if let Some(dir) = file.parent() {
            let _ = std::fs::remove_dir(dir);
        }
        Ok(())
    } else {
        std::fs::write(file, rest).map_err(|e| format!("{}: {e}", file.display()))
    }
}

/// What use-worktree keeps for use-tag (rhizoid's own state under the clone's git folder, never committed or
/// shared): where the consumer's workspace lock is, that lock as it was found (none when there was none), the text of
/// each manifest that pins the module, and the packages the override patches.
#[derive(serde::Serialize, serde::Deserialize)]
struct Kept {
    lock_file: PathBuf,
    lock: Option<String>,
    pins: BTreeMap<String, String>,
    packages: Vec<String>,
}

/// The consumer's lock, pins and patched packages as they are now, before the override goes in. The lock is the
/// workspace's that the first pin manifest belongs to, as cargo locates it.
fn found_now(
    repo: &Path,
    pins: &[String],
    deps: &[rhizoid_core::local_patch::GitDependency],
) -> Result<Kept, String> {
    let first = pins.first().ok_or("no pin manifest was read")?;
    let lock_file = workspace_lock(&repo.join(first))?;
    let lock = match std::fs::read_to_string(&lock_file) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", lock_file.display())),
    };
    let mut kept_pins = BTreeMap::new();
    for pin in pins {
        let path = repo.join(pin);
        let text =
            std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        kept_pins.insert(pin.clone(), text);
    }
    let mut packages: Vec<String> = deps.iter().map(|d| d.package.clone()).collect();
    packages.sort();
    packages.dedup();
    Ok(Kept { lock_file, lock, pins: kept_pins, packages })
}

/// The Cargo.lock of the workspace `manifest` belongs to: `cargo locate-project --workspace`, beside its root.
fn workspace_lock(manifest: &Path) -> Result<PathBuf, String> {
    let out = Command::new("cargo")
        .args(["locate-project", "--workspace", "--message-format", "plain", "--manifest-path"])
        .arg(manifest)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo locate-project --workspace --manifest-path {}: {}",
            manifest.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    let root = PathBuf::from(String::from_utf8_lossy(&out.stdout).trim());
    Ok(root.with_file_name(LOCK))
}

/// Where use-worktree keeps the lock for `module`: under the clone's git folder, so it is never in a commit.
fn kept_file(repo: &Path, module: &RepoName) -> Result<PathBuf, String> {
    let name = format!("rhizoid/use-worktree/{}.json", module.as_str().replace('/', "__"));
    let path = git_in(repo, &["rev-parse", "--path-format=absolute", "--git-path", &name])?;
    Ok(PathBuf::from(path.trim()))
}

/// Keep what was found before the override: once while it stays in - a second use-worktree of the same module (to
/// another worktree, say) keeps what the first found, since the lock now is the override's. A kept file with no
/// override in place is from a run that ended before use-tag: what is found now replaces it. Says where it is kept.
fn keep_lock(
    repo: &Path,
    module: &RepoName,
    kept: &Kept,
    overridden: bool,
) -> Result<String, String> {
    let file = kept_file(repo, module)?;
    if overridden && file.exists() {
        return Ok(format!("{} (from before)", file.display()));
    }
    let json =
        serde_json::to_string(kept).map_err(|e| format!("cannot write what was kept: {e}"))?;
    if let Some(dir) = file.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    std::fs::write(&file, json).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file.display().to_string())
}

/// Give the consumer's lock back as use-worktree found it, when no pin of the module moved and the lock changed in
/// nothing but the patched packages' entries (with no lock before, the one the override's builds wrote goes). Else
/// relock only the patched packages: their folder entries out of the lock as it is now, and cargo resolves them again
/// from their pins, every other entry kept. Says which.
fn give_back_lock(repo: &Path, module: &RepoName) -> Result<String, String> {
    let file = kept_file(repo, module)?;
    let text = match std::fs::read_to_string(&file) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok("not kept: use-worktree kept none, the lock is as the last build left it"
                .to_string())
        }
        Err(e) => return Err(format!("{}: {e}", file.display())),
    };
    let kept: Kept = serde_json::from_str(&text)
        .map_err(|e| format!("{}: not what use-worktree keeps: {e}", file.display()))?;
    let unchanged = kept
        .pins
        .iter()
        .all(|(pin, was)| std::fs::read_to_string(repo.join(pin)).is_ok_and(|now| &now == was));
    let lock = &kept.lock_file;
    let now = match std::fs::read_to_string(lock) {
        Ok(t) => Some(t),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(format!("{}: {e}", lock.display())),
    };
    let only_patched = match (&now, &kept.lock) {
        (Some(now), Some(was)) => same_but_for(now, was, &kept.packages),
        // a lock where there was none is what the override's builds wrote
        (None, None) | (Some(_), None) => true,
        // the lock was taken away in between: nothing to give back over
        (None, Some(_)) => false,
    };
    let said = if unchanged && only_patched {
        match &kept.lock {
            Some(was) => {
                std::fs::write(lock, was).map_err(|e| format!("{}: {e}", lock.display()))?;
                "given back: the pins did not move".to_string()
            }
            None => {
                if now.is_some() {
                    std::fs::remove_file(lock).map_err(|e| format!("{}: {e}", lock.display()))?;
                }
                "given back: there was none".to_string()
            }
        }
    } else if let Some(now) = &now {
        let why = if unchanged { "the lock changed beyond them" } else { "a pin moved" };
        std::fs::write(lock, without_folder_entries(now, &kept.packages))
            .map_err(|e| format!("{}: {e}", lock.display()))?;
        resolve(lock)?;
        format!("relocked: {why}, so {} resolved again from their pins", kept.packages.join(", "))
    } else {
        "none: the lock is gone, the next build writes it".to_string()
    };
    std::fs::remove_file(&file).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(said)
}

/// Let cargo resolve what the lock beside it leaves out (`cargo metadata` writes the lock), every entry it has kept.
fn resolve(lock: &Path) -> Result<(), String> {
    let manifest = lock.with_file_name("Cargo.toml");
    let out = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--manifest-path"])
        .arg(&manifest)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run cargo: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "cargo metadata --manifest-path {}: {}",
            manifest.display(),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(())
}

fn module(name: &str) -> Result<RepoName, String> {
    RepoName::try_from(name.to_string()).map_err(|e| format!("the module {name}: {e}"))
}

/// The manifests a `[[tool]]` edge pins `module` in that the checkout has, and the packages the consumer takes from
/// it by git, read from them.
fn consumed(
    ask: &Ask,
    module: &RepoName,
) -> Result<(Vec<String>, Vec<rhizoid_core::local_patch::GitDependency>), String> {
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
    let mut read = Vec::new();
    for pin in &pins {
        let path = ask.repo.join(pin);
        let Ok(manifest) = std::fs::read_to_string(&path) else { continue };
        read.push(pin.to_string());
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
    Ok((read, deps))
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
