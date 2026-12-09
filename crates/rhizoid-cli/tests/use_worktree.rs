//! `rhizoid use-worktree` and `rhizoid use-tag`: a consumer that pins a cutting by a Cargo git tag builds against the
//! cutting's worktree through a [patch."URL"] in its own .cargo/config.toml, kept out of its commits; status names
//! the override, bump moves nothing while it is in place, and once it is out bump moves the tag to the new cut.
//! Real repositories and a real cargo in a temporary folder; the cutting's GitHub URL is sent to a local bare one.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_rhizoid")
}

fn tempdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rhizoid-use-worktree-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@example.com"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@example.com"),
];

const URL: &str = "https://github.com/acme/lib";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(["-c", "commit.gpgSign=false"])
        .args(args)
        .envs(IDENTITY)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn write(dir: &Path, path: &str, text: &str) {
    std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
    std::fs::write(dir.join(path), text).unwrap();
}

/// The cutting's word, as its crate `greet` (in a workspace, under crates/) says it.
fn greet(word: &str) -> String {
    format!("pub fn word() -> &'static str {{\n    \"{word}\"\n}}\n")
}

struct World {
    root: PathBuf,
    lib: PathBuf,
    app: PathBuf,
    graph: PathBuf,
    bare_lib: PathBuf,
}

/// A clone at ROOT/NAME of a bare origin at ROOT/bare/NAME.git seeded with these files.
fn cloned(root: &Path, name: &str, files: &[(&str, &str)]) -> (PathBuf, PathBuf) {
    let seed = root.join("seed").join(name);
    std::fs::create_dir_all(&seed).unwrap();
    git(&seed, &["init", "-q", "-b", "main"]);
    for (path, text) in files {
        write(&seed, path, text);
    }
    git(&seed, &["add", "-A"]);
    git(&seed, &["commit", "-q", "-m", "first"]);
    let bare = root.join("bare").join(format!("{name}.git"));
    let ok =
        Command::new("git").args(["clone", "-q", "--bare"]).arg(&seed).arg(&bare).status().unwrap();
    assert!(ok.success());
    let clone = root.join(name);
    let ok = Command::new("git").args(["clone", "-q"]).arg(&bare).arg(&clone).status().unwrap();
    assert!(ok.success());
    (clone, bare)
}

/// The cutting acme/lib (a workspace whose crate greet says "one", cut as 1.0.0-cut.1) and the consumer acme/app,
/// which pins it by that tag in its Cargo.toml.
fn world() -> World {
    let root = tempdir();
    let (lib, bare_lib) = cloned(
        &root,
        "acme/lib",
        &[
            ("Cargo.toml", "[workspace]\nmembers = [\"crates/greet\"]\nresolver = \"2\"\n"),
            (
                "crates/greet/Cargo.toml",
                "[package]\nname = \"greet\"\nversion = \"1.0.0\"\nedition = \"2021\"\n",
            ),
            ("crates/greet/src/lib.rs", &greet("one")),
        ],
    );
    git(&lib, &["tag", "1.0.0-cut.1"]);
    git(&lib, &["push", "-q", "origin", "1.0.0-cut.1"]);
    let (app, _) = cloned(
        &root,
        "acme/app",
        &[
            (
                "Cargo.toml",
                &format!(
                    "[package]\nname = \"app\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n\
                     [dependencies]\ngreet = {{ git = \"{URL}\", tag = \"1.0.0-cut.1\" }}\n"
                ),
            ),
            ("src/main.rs", "fn main() {\n    println!(\"{}\", greet::word());\n}\n"),
            (".gitignore", "/target\n"),
        ],
    );
    let graph = root.join("graph.toml");
    std::fs::write(
        &graph,
        "[[tool]]\nname = \"greet\"\nsource = \"acme/lib\"\ntag_prefix = \"\"\ntag_suffix = \"-cut.N\"\n\
         pin = \"Cargo.toml\"\nkey = \"dependencies.greet.tag\"\nfollowers = [\"acme/app\"]\n",
    )
    .unwrap();
    World { root, lib, app, graph, bare_lib }
}

impl World {
    /// The environment cargo runs in, here and in rhizoid's own `cargo update`: its own CARGO_HOME, the cutting's
    /// URL sent to the bare repository.
    fn cargo_env(&self) -> Vec<(String, String)> {
        [
            ("CARGO_HOME", self.root.join("cargo-home").display().to_string()),
            ("CARGO_TARGET_DIR", self.root.join("target").display().to_string()),
            ("CARGO_NET_GIT_FETCH_WITH_CLI", "true".to_string()),
            ("GIT_CONFIG_COUNT", "1".to_string()),
            ("GIT_CONFIG_KEY_0", format!("url.{}.insteadOf", self.bare_lib.display())),
            ("GIT_CONFIG_VALUE_0", URL.to_string()),
        ]
        .into_iter()
        .map(|(k, v)| (k.to_string(), v))
        .collect()
    }

    fn rhizoid(&self, args: &[&str]) -> Output {
        Command::new(bin())
            .args(args)
            .arg("--graph")
            .arg(&self.graph)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .envs(self.cargo_env())
            .output()
            .unwrap()
    }

    fn with_root(&self, args: &[&str]) -> Output {
        let mut all = args.to_vec();
        let root = self.root.to_str().unwrap();
        all.extend(["--root", root]);
        self.rhizoid(&all)
    }

    /// cargo in the consumer's checkout, in [`World::cargo_env`].
    fn cargo(&self, args: &[&str]) -> Output {
        Command::new("cargo")
            .args(args)
            .current_dir(&self.app)
            .envs(self.cargo_env())
            .output()
            .unwrap()
    }

    /// cargo run in the consumer's checkout: what it prints.
    fn run_app(&self) -> String {
        let out = self.cargo(&["run", "-q"]);
        assert!(out.status.success(), "cargo run: {}", String::from_utf8_lossy(&out.stderr));
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// cargo run --locked: what it prints, the lock left as it is or the run refused.
    fn run_app_locked(&self) -> String {
        let out = self.cargo(&["run", "-q", "--locked"]);
        assert!(
            out.status.success(),
            "cargo run --locked: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A worktree of the cutting at worktrees/acme-lib/change whose greet says "two".
    fn change(&self) -> PathBuf {
        let tree = self.root.join("worktrees/acme-lib/change");
        git(&self.lib, &["worktree", "add", "-q", "-b", "change", tree.to_str().unwrap()]);
        write(&tree, "crates/greet/src/lib.rs", &greet("two"));
        tree
    }
}

fn value(out: &Output, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix(&prefix).map(str::to_string))
}

fn tool_pin_line(out: &Output) -> String {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.contains(" acme/app <- acme/lib  tool-pin: "))
        .unwrap_or_else(|| panic!("no tool-pin line: {out:?}"))
        .to_string()
}

#[test]
fn a_consumer_builds_against_a_worktree_until_the_cut_and_bump_then_moves_its_tag() {
    let w = world();
    assert_eq!(w.run_app(), "one", "the consumer builds against its tag");

    // a change in a worktree of the cutting, before any cut tag holds it
    let tree = w.root.join("worktrees/acme-lib/change");
    git(&w.lib, &["worktree", "add", "-q", "-b", "change", tree.to_str().unwrap()]);
    write(&tree, "crates/greet/src/lib.rs", &greet("two"));

    let app = w.app.to_str().unwrap();
    let on = w.rhizoid(&["use-worktree", "acme/lib", tree.to_str().unwrap(), "--repo", app]);
    assert_eq!(on.status.code(), Some(0), "{on:?}");
    assert_eq!(value(&on, "config").as_deref(), Some(".cargo/config.toml"), "{on:?}");
    assert_eq!(
        value(&on, "patch.1").as_deref(),
        Some(format!("{URL} greet -> {}", tree.join("crates/greet").display()).as_str()),
        "{on:?}"
    );
    assert_eq!(w.run_app(), "two", "built against the worktree's change");
    assert_eq!(
        git(&w.app, &["status", "--porcelain", "--ignored=no", "--", ".cargo"]),
        "",
        "the override is never in a commit"
    );

    let status = w.with_root(&["status"]);
    assert_eq!(status.status.code(), Some(1), "an override is drift: {status:?}");
    let line = tool_pin_line(&status);
    assert!(line.starts_with("patched-to-worktree "), "{line}");
    assert!(line.contains(&tree.join("crates/greet").display().to_string()), "{line}");

    // the change is cut; bump moves nothing while the consumer builds against the worktree
    git(&tree, &["commit", "-q", "-am", "two"]);
    git(&tree, &["tag", "1.0.0-cut.2"]);
    git(&tree, &["push", "-q", "origin", "change", "1.0.0-cut.2"]);
    let held = w.with_root(&["bump", "now", "--only", "acme/app"]);
    assert_eq!(value(&held, "pin.1.state").as_deref(), Some("refused"), "{held:?}");
    assert!(value(&held, "pin.1.why").unwrap().contains("use-tag acme/lib"), "{held:?}");
    assert_eq!(git(&w.app, &["branch", "--list", "rhizoid/bump/*"]), "");

    let off = w.rhizoid(&["use-tag", "acme/lib", "--repo", app]);
    assert_eq!(off.status.code(), Some(0), "{off:?}");
    assert!(!w.app.join(".cargo/config.toml").exists(), "nothing else was in it: it is gone");
    assert_eq!(
        value(&off, "lock").as_deref(),
        Some("given back: the pins did not move"),
        "{off:?}"
    );
    assert_eq!(w.run_app_locked(), "one", "back on its tag, the lock as it was: --locked passes");
    let behind = w.with_root(&["status"]);
    assert!(tool_pin_line(&behind).starts_with("behind "), "{behind:?}");
    assert!(!String::from_utf8_lossy(&behind.stdout).contains("tool-lock"), "{behind:?}");

    let bumped = w.with_root(&["bump", "now", "--only", "acme/app"]);
    assert_eq!(value(&bumped, "pin.1.state").as_deref(), Some("bumped"), "{bumped:?}");
    let branch = git(&w.app, &["branch", "--list", "--format=%(refname:short)", "rhizoid/bump/*"]);
    assert!(
        git(&w.app, &["show", &format!("{branch}:Cargo.toml")]).contains("tag = \"1.0.0-cut.2\""),
        "the Cargo tag moved to the cut made from the change"
    );
}

#[test]
fn a_pin_moved_under_the_override_is_relocked_to_its_new_tag() {
    let w = world();
    assert_eq!(w.run_app(), "one");
    let tree = w.change();
    let app = w.app.to_str().unwrap();
    let on = w.rhizoid(&["use-worktree", "acme/lib", tree.to_str().unwrap(), "--repo", app]);
    assert_eq!(on.status.code(), Some(0), "{on:?}");
    assert_eq!(w.run_app(), "two");
    // the change is cut, and the consumer's pin moved to the cut by hand while the override was in place
    git(&tree, &["commit", "-q", "-am", "two"]);
    git(&tree, &["tag", "1.0.0-cut.2"]);
    git(&tree, &["push", "-q", "origin", "change", "1.0.0-cut.2"]);
    let manifest = std::fs::read_to_string(w.app.join("Cargo.toml")).unwrap();
    write(&w.app, "Cargo.toml", &manifest.replace("1.0.0-cut.1", "1.0.0-cut.2"));
    let off = w.rhizoid(&["use-tag", "acme/lib", "--repo", app]);
    assert_eq!(off.status.code(), Some(0), "{off:?}");
    assert_eq!(
        value(&off, "lock").as_deref(),
        Some("relocked: a pin moved, so greet resolved again from their pins"),
        "{off:?}"
    );
    assert_eq!(w.run_app_locked(), "two", "the lock takes greet from the new tag: --locked passes");
}

#[test]
fn a_dependency_added_under_the_override_stays_in_the_lock() {
    let w = world();
    assert_eq!(w.run_app(), "one");
    let tree = w.change();
    let app = w.app.to_str().unwrap();
    let on = w.rhizoid(&["use-worktree", "acme/lib", tree.to_str().unwrap(), "--repo", app]);
    assert_eq!(on.status.code(), Some(0), "{on:?}");
    // while the override is in, the consumer takes on a dependency of its own: the lock gains it
    write(
        &w.app,
        "extra/Cargo.toml",
        "[package]\nname = \"extra\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    );
    write(&w.app, "extra/src/lib.rs", "");
    let manifest = std::fs::read_to_string(w.app.join("Cargo.toml")).unwrap();
    write(&w.app, "Cargo.toml", &format!("{manifest}extra = {{ path = \"extra\" }}\n"));
    assert_eq!(w.run_app(), "two");
    let off = w.rhizoid(&["use-tag", "acme/lib", "--repo", app]);
    assert_eq!(off.status.code(), Some(0), "{off:?}");
    assert!(value(&off, "lock").unwrap().starts_with("relocked: "), "{off:?}");
    let lock = std::fs::read_to_string(w.app.join("Cargo.lock")).unwrap();
    assert!(lock.contains("name = \"extra\""), "the dependency added since is kept: {lock}");
    assert_eq!(w.run_app_locked(), "one", "greet from its tag again: --locked passes");
}

#[test]
fn a_second_use_worktree_keeps_what_the_first_found() {
    let w = world();
    assert_eq!(w.run_app(), "one");
    let tree = w.change();
    let app = w.app.to_str().unwrap();
    let tree_arg = tree.to_str().unwrap();
    let first = w.rhizoid(&["use-worktree", "acme/lib", tree_arg, "--repo", app]);
    assert_eq!(first.status.code(), Some(0), "{first:?}");
    assert_eq!(w.run_app(), "two");
    let second = w.rhizoid(&["use-worktree", "acme/lib", tree_arg, "--repo", app]);
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    assert!(value(&second, "lock-kept").unwrap().ends_with(" (from before)"), "{second:?}");
    let off = w.rhizoid(&["use-tag", "acme/lib", "--repo", app]);
    assert_eq!(
        value(&off, "lock").as_deref(),
        Some("given back: the pins did not move"),
        "{off:?}"
    );
    assert_eq!(w.run_app_locked(), "one", "the lock from before the first, not the override's");
}

#[test]
fn status_names_a_lock_left_pointing_at_a_worktree() {
    let w = world();
    let tree = w.change();
    let app = w.app.to_str().unwrap();
    let on = w.rhizoid(&["use-worktree", "acme/lib", tree.to_str().unwrap(), "--repo", app]);
    assert_eq!(on.status.code(), Some(0), "{on:?}");
    assert_eq!(w.run_app(), "two");
    // the override taken out by hand, not by use-tag: the lock still takes greet from the worktree
    std::fs::remove_file(w.app.join(".cargo/config.toml")).unwrap();
    let refused = w.cargo(&["build", "-q", "--locked"]);
    assert!(!refused.status.success(), "cargo --locked refuses the lock: {refused:?}");
    let status = w.with_root(&["status"]);
    assert_eq!(status.status.code(), Some(1), "{status:?}");
    let line = String::from_utf8_lossy(&status.stdout)
        .lines()
        .find(|l| l.contains(" acme/app <- acme/lib  tool-lock: "))
        .unwrap_or_else(|| panic!("no tool-lock line: {status:?}"))
        .to_string();
    assert!(line.starts_with("patched-to-worktree "), "{line}");
    assert!(
        line.contains(&format!("{}/Cargo.lock takes greet from a folder", w.app.display())),
        "{line}"
    );
    assert!(line.contains("a build without --locked relocks it"), "{line}");
    // as the line says: a build without --locked relocks it, and status has nothing more to say
    assert_eq!(w.run_app(), "one");
    assert_eq!(w.run_app_locked(), "one");
    let after = w.with_root(&["status"]);
    assert!(!String::from_utf8_lossy(&after.stdout).contains("tool-lock"), "{after:?}");
}

#[test]
fn an_override_keeps_what_the_config_had_and_takes_out_only_its_own() {
    let w = world();
    write(&w.app, ".cargo/config.toml", "[build]\njobs = 2\n");
    let tree = w.root.join("worktrees/acme-lib/change");
    git(&w.lib, &["worktree", "add", "-q", "-b", "change", tree.to_str().unwrap()]);
    let app = w.app.to_str().unwrap();
    assert_eq!(
        w.rhizoid(&["use-worktree", "acme/lib", tree.to_str().unwrap(), "--repo", app])
            .status
            .code(),
        Some(0)
    );
    let text = std::fs::read_to_string(w.app.join(".cargo/config.toml")).unwrap();
    assert!(text.starts_with("[build]\njobs = 2\n"), "{text}");
    assert!(text.contains(&format!("[patch.\"{URL}\"]")), "{text}");
    assert_eq!(w.rhizoid(&["use-tag", "acme/lib", "--repo", app]).status.code(), Some(0));
    assert_eq!(
        std::fs::read_to_string(w.app.join(".cargo/config.toml")).unwrap(),
        "[build]\njobs = 2\n"
    );
    let again = w.rhizoid(&["use-tag", "acme/lib", "--repo", app]);
    assert_eq!(again.status.code(), Some(2), "no override to take out: {again:?}");
}

#[test]
fn a_tracked_cargo_config_is_never_written() {
    let w = world();
    write(&w.app, ".cargo/config.toml", "[build]\njobs = 2\n");
    git(&w.app, &["add", "-A"]);
    git(&w.app, &["commit", "-q", "-m", "a config of its own"]);
    let tree = w.root.join("worktrees/acme-lib/change");
    git(&w.lib, &["worktree", "add", "-q", "-b", "change", tree.to_str().unwrap()]);
    let out = w.rhizoid(&[
        "use-worktree",
        "acme/lib",
        tree.to_str().unwrap(),
        "--repo",
        w.app.to_str().unwrap(),
    ]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("tracks .cargo/config.toml"), "{out:?}");
    assert_eq!(
        std::fs::read_to_string(w.app.join(".cargo/config.toml")).unwrap(),
        "[build]\njobs = 2\n"
    );
}
