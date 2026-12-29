//! `rhizoid bump` against real repositories in a temporary folder: a tools source with releases, a slice source,
//! and a follower cloned from a bare origin that pins both tools (one through a Cargo git tag, gated) and the slice.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

mod support;
use support::TestDir;

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_rhizoid")
}

fn tempdir() -> TestDir {
    TestDir::new("bump")
}

const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@example.com"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@example.com"),
];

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

fn repo(dir: &Path, files: &[(&str, &str)], tags: &[&str]) {
    std::fs::create_dir_all(dir).unwrap();
    if !dir.join(".git").exists() {
        git(dir, &["init", "-q", "-b", "main"]);
    }
    for (path, text) in files {
        std::fs::create_dir_all(dir.join(path).parent().unwrap()).unwrap();
        std::fs::write(dir.join(path), text).unwrap();
    }
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "--allow-empty", "-m", "change"]);
    for t in tags {
        git(dir, &["tag", t]);
    }
}

const CARGO: &str = "[dependencies]\nlpoco-attended = { git = \"https://example.org/lab-tools\", tag = \"lpoco-attended-v0.1.0\" }\n";

struct World {
    root: TestDir,
    lab: PathBuf,
    bare: PathBuf,
    graph: PathBuf,
}

fn world(gate: &str) -> World {
    let root = tempdir();
    let tools = root.join("acme/tools");
    repo(&tools, &[("a", "1")], &["lpoco-v1.0.0", "lpoco-attended-v0.1.0"]);
    repo(&tools, &[("a", "2")], &["lpoco-v1.1.0", "lpoco-attended-v0.2.0"]);
    repo(
        &root.join("acme/kb"),
        &[("generic", "queries/k.sql\n"), ("queries/k.sql", "-- k v1\n")],
        &["v0.1.0"],
    );
    repo(&root.join("acme/kb"), &[("queries/k.sql", "-- k v2\n")], &["v0.2.0"]);
    let seed = root.join("seed");
    repo(
        &seed,
        &[
            ("lab.toml", "# the lab\n[tools]\nlpoco = \"1.0.0\"\nother = \"1.0.0-x\"\n"),
            ("steps/Cargo.toml", CARGO),
            ("idealkb.toml", "source = \"acme/kb\"\nversion = \"0.1.0\"\nown = []\n"),
            ("queries/k.sql", "-- k v1\n"),
        ],
        &[],
    );
    let bare = root.join("bare/lab.git");
    let ok =
        Command::new("git").args(["clone", "-q", "--bare"]).arg(&seed).arg(&bare).status().unwrap();
    assert!(ok.success());
    let lab = root.join("acme/lab");
    let ok = Command::new("git").args(["clone", "-q"]).arg(&bare).arg(&lab).status().unwrap();
    assert!(ok.success());
    let graph = root.join("graph.toml");
    std::fs::write(
        &graph,
        format!(
            r#"[[slice]]
source = "acme/kb"
pin = "idealkb.toml"
marker = "kb"
followers = ["acme/lab"]

[[tool]]
name = "lpoco"
source = "acme/tools"
tag_prefix = "lpoco-v"
pin = "lab.toml"
key = "tools.lpoco"
followers = ["acme/lab"]

[[tool]]
name = "lpoco-attended"
source = "acme/tools"
tag_prefix = "lpoco-attended-v"
pin = "steps/Cargo.toml"
key = "dependencies.lpoco-attended.tag"
value = "lpoco-attended-v{{version}}"
gate = {gate}
followers = ["acme/lab"]
"#
        ),
    )
    .unwrap();
    World { root, lab, bare, graph }
}

impl World {
    fn bump(&self, args: &[&str]) -> Output {
        Command::new(bin())
            .arg("bump")
            .args(args)
            .arg("--graph")
            .arg(&self.graph)
            .arg("--root")
            .arg(&self.root)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .output()
            .unwrap()
    }
}

fn value(out: &Output, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix(&prefix).map(str::to_string))
}

const PASSING_GATE: &str = r#"["sh", "-c", "grep -q 'lpoco-attended-v0.2.0' steps/Cargo.toml"]"#;

#[test]
fn every_pin_is_listed_in_one_place_and_nothing_changes() {
    let w = world(PASSING_GATE);
    let out = w.bump(&[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.name").as_deref(), Some("lpoco"));
    assert_eq!(value(&out, "pin.1.pinned").as_deref(), Some("1.0.0"));
    assert_eq!(value(&out, "pin.1.latest").as_deref(), Some("1.1.0"));
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("behind"));
    assert_eq!(value(&out, "pin.2.pinned").as_deref(), Some("0.1.0"), "the Cargo tag's version");
    assert_eq!(value(&out, "pin.3.kind").as_deref(), Some("slice"));
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/*"]), "");
}

#[test]
fn now_bumps_each_tool_pin_on_a_branch_with_only_its_value_changed() {
    let w = world(PASSING_GATE);
    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"));
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some("rhizoid/bump/lpoco-1.1.0"));
    assert_eq!(value(&out, "pin.1.pushed").as_deref(), Some("no"));
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("bumped"), "the gate passed");
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("bumped"), "a slice, through follow");
    assert_eq!(value(&out, "pin.3.branch").as_deref(), Some("rhizoid/bump/acme-kb-0.2.0"));
    assert_eq!(git(&w.lab, &["show", "rhizoid/bump/acme-kb-0.2.0:queries/k.sql"]), "-- k v2");
    assert!(git(&w.lab, &["show", "rhizoid/bump/acme-kb-0.2.0:idealkb.toml"])
        .contains("version = \"0.2.0\""));
    assert_eq!(
        git(&w.lab, &["log", "-1", "--format=%s", "rhizoid/bump/acme-kb-0.2.0"]),
        "chore(deps): follow acme/kb 0.1.0 -> 0.2.0"
    );
    assert_eq!(
        git(&w.lab, &["show", "rhizoid/bump/lpoco-1.1.0:lab.toml"]),
        "# the lab\n[tools]\nlpoco = \"1.1.0\"\nother = \"1.0.0-x\""
    );
    let cargo = git(&w.lab, &["show", "rhizoid/bump/lpoco-attended-0.2.0:steps/Cargo.toml"]);
    assert!(
        cargo.contains("tag = \"lpoco-attended-v0.2.0\"")
            && cargo.contains("example.org/lab-tools"),
        "{cargo}"
    );
    assert_eq!(
        git(&w.lab, &["log", "-1", "--format=%s", "rhizoid/bump/lpoco-1.1.0"]),
        "chore(deps): lpoco 1.0.0 -> 1.1.0"
    );
    assert_eq!(
        git(&w.lab, &["diff", "--name-only", "origin/main", "rhizoid/bump/lpoco-1.1.0"]),
        "lab.toml"
    );
    assert_eq!(
        git(&w.lab, &["status", "--porcelain"]),
        "",
        "the follower's own checkout untouched"
    );
    assert!(
        !w.root.join("worktrees/lab/rhizoid/rhizoid-bump-lpoco-1.1.0").exists(),
        "the worktree goes"
    );
    assert_eq!(git(&w.bare, &["branch", "--list", "rhizoid/*"]), "", "nothing pushed unasked");

    let again = w.bump(&["now"]);
    assert_eq!(value(&again, "pin.1.state").as_deref(), Some("branch-exists"));
}

#[test]
fn a_failing_gate_commits_nothing() {
    let w = world(r#"["sh", "-c", "echo 'the attended check says no'; exit 4"]"#);
    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("gated-out"));
    assert_eq!(value(&out, "pin.2.gate.exit").as_deref(), Some("4"));
    assert_eq!(value(&out, "pin.2.gate.output").as_deref(), Some("the attended check says no"));
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/lpoco-attended*"]), "");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "the other pin is its own");
}

#[test]
fn push_sends_the_branch_to_origin_and_only_there() {
    let w = world(PASSING_GATE);
    let out = w.bump(&["now", "--push", "--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.pushed").as_deref(), Some("yes"));
    assert!(git(&w.bare, &["branch", "--list", "rhizoid/*"]).contains("rhizoid/bump/lpoco-1.1.0"));
    assert_eq!(
        git(&w.bare, &["rev-parse", "main"]),
        git(&w.lab, &["rev-parse", "origin/main"]),
        "main untouched"
    );
}

#[test]
fn a_value_that_is_not_certain_is_left_to_a_hand() {
    let w = world(PASSING_GATE);
    std::fs::write(
        w.lab.join("lab.toml"),
        "[tools]\nlpoco = \"1.0.0\"\n[also]\nlpoco = \"1.0.0\"\n",
    )
    .unwrap();
    git(&w.lab, &["commit", "-q", "-am", "twice"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"));
    assert!(value(&out, "pin.1.why").unwrap().contains("2 times"), "{out:?}");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/lpoco-1*"]), "");
}

#[test]
fn a_gate_that_changes_more_than_the_pin_is_refused() {
    let w =
        world(r#"["sh", "-c", "echo built >> lab.toml.lock && echo more >> steps/Cargo.toml"]"#);
    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("refused"));
    assert!(value(&out, "pin.2.why").unwrap().contains("lab.toml.lock"), "{out:?}");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/lpoco-attended*"]), "");
}

#[test]
fn pushing_needs_now_and_only_must_name_a_follower() {
    let w = world(PASSING_GATE);
    let out = w.bump(&["--push"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("go with `bump now`"), "{out:?}");
    let out = w.bump(&["now", "--only", "acme/lsb"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("no pin of the graph"), "{out:?}");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/*"]), "");
}

#[test]
fn a_failed_pull_request_keeps_the_pushed_branch_and_says_so() {
    let w = world(PASSING_GATE);
    let fake = w.root.join("fakebin");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(fake.join("gh"), "#!/bin/sh\necho 'gh: not logged in' >&2\nexit 4\n").unwrap();
    let ok = Command::new("chmod").arg("+x").arg(fake.join("gh")).status().unwrap();
    assert!(ok.success());
    let path = format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default());
    let out = Command::new(bin())
        .args(["bump", "now", "--pr", "--only", "acme/lab", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .env("AGENT_WORKTREES", w.root.join("worktrees"))
        .env("PATH", path)
        .envs(IDENTITY)
        .output()
        .unwrap();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.pushed").as_deref(), Some("yes"));
    assert_eq!(value(&out, "pin.1.pr_error").as_deref(), Some("gh: not logged in"));
    assert!(
        git(&w.lab, &["branch", "--list", "rhizoid/*"]).contains("rhizoid/bump/lpoco-1.1.0"),
        "kept"
    );
    assert!(git(&w.bare, &["branch", "--list", "rhizoid/*"]).contains("rhizoid/bump/lpoco-1.1.0"));
    let again = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&again, "pin.1.state").as_deref(), Some("branch-exists"));
}

#[test]
fn what_the_gate_may_change_is_committed_with_the_pin() {
    let w = world(r#"["sh", "-c", "echo 'tag = 0.2.0' > steps/Cargo.lock"]"#);
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    std::fs::write(
        &w.graph,
        graph.replace("gate = [\"sh\"", "also = [\"steps/Cargo.lock\"]\ngate = [\"sh\""),
    )
    .unwrap();
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("bumped"));
    let files =
        git(&w.lab, &["diff", "--name-only", "origin/main", "rhizoid/bump/lpoco-attended-0.2.0"]);
    assert_eq!(files, "steps/Cargo.lock\nsteps/Cargo.toml");
}

#[test]
fn a_follower_that_changed_a_generic_file_is_left_for_a_hand() {
    let w = world(PASSING_GATE);
    std::fs::write(w.lab.join("queries/k.sql"), "-- k, changed by the lab\n").unwrap();
    git(&w.lab, &["commit", "-q", "-am", "the lab's own k"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("refused"));
    assert!(value(&out, "pin.3.why").unwrap().contains("changed a generic file"), "{out:?}");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/kb*"]), "");
}

#[test]
fn a_slice_gate_that_fails_commits_nothing() {
    let w = world(PASSING_GATE);
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    std::fs::write(
        &w.graph,
        graph
            .replace("marker = \"kb\"\n", "marker = \"kb\"\ngate = [\"sh\", \"-c\", \"exit 6\"]\n"),
    )
    .unwrap();
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("gated-out"), "{out:?}");
    assert_eq!(value(&out, "pin.3.gate.exit").as_deref(), Some("6"));
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/kb*"]), "");
}

#[test]
fn a_slice_release_naming_a_path_outside_the_follower_is_not_laid() {
    let w = world(PASSING_GATE);
    repo(
        &w.root.join("acme/kb"),
        &[("generic", "queries/k.sql\n../escape.txt\n"), ("queries/k.sql", "-- k v3\n")],
        &["v0.3.0"],
    );
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.3.why").unwrap().contains("outside the follower"), "{out:?}");
    assert!(!w.root.join("acme/escape.txt").exists());
}

#[test]
fn a_slice_release_removing_a_path_outside_the_follower_is_not_laid() {
    let w = world(PASSING_GATE);
    let outside = w.root.join("outside.txt");
    std::fs::write(&outside, "someone else's\n").unwrap();
    let generic = format!("#! remove = {}\nqueries/k.sql\n", outside.display());
    repo(
        &w.root.join("acme/kb"),
        &[("generic", &generic), ("queries/k.sql", "-- k v3\n")],
        &["v0.3.0"],
    );
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.3.why").unwrap().contains("outside the follower"), "{out:?}");
    assert!(outside.exists());
}

/// follow reads a line as the shell does: only ASCII space before `#` makes it a comment, so this one lists files.
#[test]
fn a_slice_release_hiding_a_path_behind_a_space_the_shell_does_not_know_is_not_laid() {
    let w = world(PASSING_GATE);
    repo(
        &w.root.join("acme/kb"),
        &[("generic", "queries/k.sql\n\u{a0}# ../escape.txt\n"), ("queries/k.sql", "-- k v3\n")],
        &["v0.3.0"],
    );
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.3.why").unwrap().contains("outside the follower"), "{out:?}");
}

#[test]
fn a_cuttings_pin_moves_to_its_newest_cut_never_to_a_plain_upstream_tag() {
    let w = world(PASSING_GATE);
    git(&w.root.join("acme/tools"), &["tag", "lpoco-v1.0.0-cut.3"]);
    git(&w.root.join("acme/tools"), &["tag", "lpoco-v1.0.0-cut.10"]);
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    std::fs::write(
        &w.graph,
        graph.replace(
            "tag_prefix = \"lpoco-v\"\n",
            "tag_prefix = \"lpoco-v\"\ntag_suffix = \"-cut.N\"\n",
        ),
    )
    .unwrap();
    let out = w.bump(&["--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.1.latest").as_deref(), Some("1.0.0-cut.10"), "{out:?}");
}

#[test]
fn a_tag_origin_moved_is_kept_and_said_and_the_rest_of_the_fetch_goes_on() {
    let w = world(PASSING_GATE);
    // every source gets an origin, as a clone under ~/Projects has
    for name in ["tools", "kb"] {
        let clone = w.root.join("acme").join(name);
        let bare = w.root.join("bare").join(format!("{name}.git"));
        let ok =
            Command::new("git").args(["clone", "-q", "--bare"]).arg(&clone).arg(&bare).status();
        assert!(ok.unwrap().success());
        git(&clone, &["remote", "add", "origin", bare.to_str().unwrap()]);
    }
    let tools = w.root.join("acme/tools");
    let bare = w.root.join("bare/tools.git");
    let here = git(&tools, &["rev-parse", "lpoco-v1.0.0"]);
    let theirs = git(&tools, &["rev-parse", "lpoco-v1.1.0"]);
    // origin moves a release by hand, and makes a new one the clone has not fetched yet
    git(&bare, &["tag", "-f", "lpoco-v1.0.0", &theirs]);
    git(&bare, &["tag", "lpoco-v1.2.0", &theirs]);

    let out = w.bump(&["--fetch"]);
    let report = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "the pins are behind, nothing failed: {out:?}");
    assert_eq!(value(&out, "pin.1.latest").as_deref(), Some("1.2.0"), "{report}");
    let finding = value(&out, "finding.1").expect("the moved tag is a finding");
    assert!(finding.starts_with("moved-by-hand acme/tools <- origin  tag-origin: "), "{finding}");
    assert!(finding.contains(&format!("lpoco-v1.0.0 is {here} here and {theirs} on origin")));
    assert_eq!(git(&tools, &["rev-parse", "lpoco-v1.0.0"]), here, "never clobbered");

    // status says the same, as drift
    let out = Command::new(bin())
        .args(["status", "--fetch", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert!(
        report
            .lines()
            .any(|l| l
                .starts_with("moved-by-hand acme/tools <- origin  tag-origin: tag lpoco-v1.0.0")),
        "{report}"
    );
}

#[test]
fn a_failed_fetch_names_git_and_what_it_said() {
    // the sources here have no origin to fetch from
    let w = world(PASSING_GATE);
    let out = w.bump(&["--fetch"]);
    let said = String::from_utf8_lossy(&out.stderr);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(said.contains("git fetch --prune --no-prune-tags origin: "), "{said}");
    assert!(said.contains("does not appear to be a git repository"), "git's own words: {said}");
}

#[test]
fn a_pin_another_job_moves_is_listed_and_left() {
    let w = world(PASSING_GATE);
    let graph = std::fs::read_to_string(&w.graph)
        .unwrap()
        .replace(
            "tag_prefix = \"lpoco-v\"\n",
            "tag_prefix = \"lpoco-v\"\nmoved_by = \"lpoco-host-follow\"\n",
        )
        .replace("marker = \"kb\"\n", "marker = \"kb\"\nmoved_by = \"idealkb-update-pins\"\n");
    std::fs::write(&w.graph, graph).unwrap();
    let list = w.bump(&[]);
    assert_eq!(value(&list, "pin.1.moved_by").as_deref(), Some("lpoco-host-follow"));
    assert_eq!(value(&list, "pin.2.moved_by").as_deref(), Some("rhizoid-bump"), "the default");
    assert_eq!(list.status.code(), Some(1), "listing says every pin that is behind");

    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "the pins bump moves were bumped: {out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("behind"), "listed, left");
    assert_eq!(value(&out, "pin.1.branch"), None);
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("bumped"));
    assert_eq!(value(&out, "pin.3.moved_by").as_deref(), Some("idealkb-update-pins"));
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("behind"), "a slice another job moves");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/lpoco-1*"]), "", "never moved here");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/acme-kb*"]), "");
}

#[test]
fn the_json_report_names_each_pins_mover_and_an_empty_mover_is_refused() {
    let w = world(PASSING_GATE);
    let out = w.bump(&["--json"]);
    let rows: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(rows[0]["moved_by"], "rhizoid-bump", "{rows}");
    let graph = std::fs::read_to_string(&w.graph)
        .unwrap()
        .replace("tag_prefix = \"lpoco-v\"\n", "tag_prefix = \"lpoco-v\"\nmoved_by = \"\"\n");
    std::fs::write(&w.graph, graph).unwrap();
    let out = w.bump(&[]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("moved_by"), "{out:?}");
}

#[test]
fn a_pin_whose_tag_name_is_written_twice_is_named_and_refused() {
    let w = world(PASSING_GATE);
    std::fs::create_dir_all(w.lab.join(".github")).unwrap();
    std::fs::write(w.lab.join(".github/ci.yml"), "steps:\n  - uses: lpoco-attended-v0.1.0\n")
        .unwrap();
    git(&w.lab, &["add", "-A"]);
    git(&w.lab, &["commit", "-q", "-m", "a second copy"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);

    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.2.name").as_deref(), Some("lpoco-attended"));
    assert_eq!(value(&out, "pin.2.copies").as_deref(), Some(".github/ci.yml:2"));
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.2.why").unwrap().contains(".github/ci.yml:2"));
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "the other pins still move");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/bump/lpoco-attended*"]), "");
    assert_eq!(
        out.status.code(),
        Some(0),
        "refused for a standing finding status carries: no failure"
    );

    let status = Command::new(bin())
        .args(["status", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    let report = String::from_utf8_lossy(&status.stdout);
    assert!(
        report.lines().any(|l| l.starts_with("moved-by-hand acme/lab <- acme/tools  pin-copies: lpoco-attended-v0.1.0 is also written in .github/ci.yml:2: bump refuses")),
        "{report}"
    );
}

/// bump with a stand-in gh that opens every pull request and the graph's [bump] land = `land`.
fn bump_landing(w: &World, land: &str, args: &[&str]) -> Output {
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    let land = format!("\n[bump]\nland = [\"sh\", \"-c\", {land:?}]\n");
    std::fs::write(&w.graph, format!("{graph}{land}")).unwrap();
    let fake = w.root.join("fakebin");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(fake.join("gh"), "#!/bin/sh\n[ \"$1 $2\" = \"pr list\" ] && { echo '[]'; exit 0; }\n[ \"$1 $2\" = \"pr view\" ] && { echo '{\"body\":\"\"}'; exit 0; }\necho https://example.org/pr/1\n").unwrap();
    assert!(Command::new("chmod").arg("+x").arg(fake.join("gh")).status().unwrap().success());
    let path = format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default());
    Command::new(bin())
        .args(["bump", "now", "--land"])
        .args(args)
        .arg("--graph")
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .env("AGENT_WORKTREES", w.root.join("worktrees"))
        .env("PATH", path)
        .envs(IDENTITY)
        .output()
        .unwrap()
}

#[test]
fn land_brings_each_bump_to_main_through_the_land_command() {
    let w = world(PASSING_GATE);
    // a land stand-in whose checks pass: it merges the branch into main
    let land = "case $(git branch --show-current) in rhizoid/bump/*) ;; *) exit 9 ;; esac; git fetch -q origin main && git merge -q --no-edit FETCH_HEAD && git push -q origin HEAD:main";
    let out = bump_landing(&w, land, &[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    for n in 1..=3 {
        assert_eq!(value(&out, &format!("pin.{n}.landed")).as_deref(), Some("yes"), "{out:?}");
        assert_eq!(
            value(&out, &format!("pin.{n}.pr")).as_deref(),
            Some("https://example.org/pr/1")
        );
    }
    let main = git(&w.bare, &["show", "main:lab.toml"]);
    assert!(main.contains("lpoco = \"1.1.0\""), "{main}");
    assert!(git(&w.bare, &["show", "main:idealkb.toml"]).contains("version = \"0.2.0\""));
    assert_eq!(
        git(&w.lab, &["branch", "--list", "rhizoid/*"]),
        "",
        "a landed bump leaves no branch"
    );
}

#[test]
fn a_land_that_fails_keeps_the_pull_request_and_says_why() {
    let w = world(PASSING_GATE);
    let out = bump_landing(&w, "echo 'land: check ci failed' >&2; exit 1", &["--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"));
    assert_eq!(value(&out, "pin.1.pushed").as_deref(), Some("yes"));
    assert_eq!(value(&out, "pin.1.landed").as_deref(), Some("no"));
    assert_eq!(value(&out, "pin.1.land_error").as_deref(), Some("land: check ci failed"));
    assert!(git(&w.bare, &["branch", "--list", "rhizoid/*"]).contains("rhizoid/bump/lpoco-1.1.0"));
    assert!(
        git(&w.bare, &["show", "main:lab.toml"]).contains("lpoco = \"1.0.0\""),
        "main untouched"
    );
}

#[test]
fn land_needs_now_and_a_land_command_in_the_graph() {
    let w = world(PASSING_GATE);
    let out = w.bump(&["--land"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    let out = w.bump(&["now", "--land"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(String::from_utf8_lossy(&out.stderr).contains("[bump] land"), "{out:?}");
}

#[test]
fn a_copy_in_a_file_marked_rhizoid_records_never_stops_a_bump() {
    let w = world(PASSING_GATE);
    std::fs::create_dir_all(w.lab.join("data")).unwrap();
    std::fs::write(w.lab.join(".gitattributes"), "data/** rhizoid-records\n").unwrap();
    std::fs::write(w.lab.join("data/log.json"), "{\"done\":\"lpoco-attended-v0.1.0 laid\"}\n")
        .unwrap();
    std::fs::write(w.lab.join("ci.yml"), "uses: lpoco-v1.0.0\n").unwrap();
    git(&w.lab, &["add", "-A"]);
    git(&w.lab, &["commit", "-q", "-m", "a record and a second copy"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.copies").as_deref(), Some("ci.yml:1"), "unmarked: found");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"));
    assert_eq!(value(&out, "pin.2.copies"), None, "marked as a record: skipped");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("bumped"), "{out:?}");
}

#[test]
fn thousands_of_marked_records_are_read_without_a_stall() {
    let w = world(PASSING_GATE);
    std::fs::create_dir_all(w.lab.join("data/log")).unwrap();
    std::fs::write(w.lab.join(".gitattributes"), "data/** rhizoid-records\n").unwrap();
    for n in 0..5000 {
        std::fs::write(
            w.lab.join(format!("data/log/entry-with-a-long-name-{n:05}.json")),
            "lpoco-attended-v0.1.0\n",
        )
        .unwrap();
    }
    git(&w.lab, &["add", "-A"]);
    git(&w.lab, &["commit", "-q", "-m", "many records"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let out = w.bump(&[]);
    assert_eq!(value(&out, "pin.2.copies"), None, "{out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("behind"));
}

#[test]
fn a_standing_refusal_beside_a_failing_gate_still_ends_1() {
    let w = world(r#"["sh", "-c", "exit 4"]"#);
    std::fs::write(w.lab.join("ci.yml"), "uses: lpoco-v1.0.0\n").unwrap();
    git(&w.lab, &["add", "-A"]);
    git(&w.lab, &["commit", "-q", "-m", "a second copy"]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"));
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("gated-out"));
    assert_eq!(out.status.code(), Some(1), "the gate failed in this run: {out:?}");
}

/// A stand-in gh: `pr create` answers an address naming the branch and logs its argv; `pr list` answers the open
/// pull requests from a file; `pr close` logs. Its folder goes first on PATH.
fn fake_gh(w: &World) -> String {
    let fake = w.root.join("fakegh");
    std::fs::create_dir_all(&fake).unwrap();
    let log = w.root.join("gh.log");
    let open = w.root.join("open.json");
    std::fs::write(&open, "[]").unwrap();
    std::fs::write(
        fake.join("gh"),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$*\" >> '{log}'\ncase \"$1 $2\" in\n\
             'pr create') while [ $# -gt 0 ]; do [ \"$1\" = --head ] && b=$2; shift; done; echo \"https://example.org/pr/$b\" ;;\n\
             'pr view') echo '{{\"body\":\"\"}}' ;;\n\
             'pr list') cat '{open}' ;;\nesac\n",

            log = log.display(),
            open = open.display()
        ),
    )
    .unwrap();
    assert!(Command::new("chmod").arg("+x").arg(fake.join("gh")).status().unwrap().success());
    format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default())
}

fn bump_with_path(w: &World, path: &str, args: &[&str]) -> Output {
    Command::new(bin())
        .args(["bump", "now"])
        .args(args)
        .arg("--graph")
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .env("AGENT_WORKTREES", w.root.join("worktrees"))
        .env("PATH", path)
        .envs(IDENTITY)
        .output()
        .unwrap()
}

#[test]
fn a_failed_gate_is_a_draft_pull_request_a_person_sees_and_a_newer_release_replaces_it() {
    let w = world(r#"["sh", "-c", "echo 'test result: FAILED. 1 failed'; exit 101"]"#);
    let path = fake_gh(&w);
    let log = w.root.join("gh.log");

    let out = bump_with_path(&w, &path, &["--pr", "--only", "acme/lab"]);
    assert_eq!(out.status.code(), Some(1), "a gate failed in this run: {out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("gated-out"));
    assert_eq!(value(&out, "pin.2.draft").as_deref(), Some("yes"));
    assert_eq!(value(&out, "pin.2.branch").as_deref(), Some("rhizoid/bump/lpoco-attended-0.2.0"));
    let said = std::fs::read_to_string(&log).unwrap();
    let draft = said.lines().find(|l| l.contains("--draft")).expect("a draft was opened");
    assert!(draft.contains("rhizoid/bump/lpoco-attended-0.2.0"), "{draft}");
    assert!(said.contains("Exit: 101") && said.contains("test result: FAILED. 1 failed"), "{said}");
    assert!(git(&w.bare, &["branch", "--list", "rhizoid/*"])
        .contains("rhizoid/bump/lpoco-attended-0.2.0"));
    let cargo = git(&w.bare, &["show", "rhizoid/bump/lpoco-attended-0.2.0:steps/Cargo.toml"]);
    assert!(cargo.contains("lpoco-attended-v0.2.0"), "the failed bump is committed: {cargo}");
    assert!(
        git(&w.bare, &["show", "main:steps/Cargo.toml"]).contains("lpoco-attended-v0.1.0"),
        "nothing on main"
    );

    let creates = |s: &str| s.lines().filter(|l| l.starts_with("pr create")).count();
    let before = creates(&std::fs::read_to_string(&log).unwrap());
    let again = bump_with_path(&w, &path, &["--pr", "--only", "acme/lab"]);
    assert_eq!(value(&again, "pin.2.state").as_deref(), Some("branch-exists"));
    let after = std::fs::read_to_string(&log).unwrap();
    assert_eq!(creates(&after), before, "a second run opens nothing: {after}");

    // a newer release: its draft replaces the earlier one, closed with a comment naming the new one
    repo(&w.root.join("acme/tools"), &[("a", "3")], &["lpoco-attended-v0.3.0"]);
    std::fs::write(
        w.root.join("open.json"),
        r#"[{"number":7,"headRefName":"rhizoid/bump/lpoco-attended-0.2.0"},{"number":8,"headRefName":"rhizoid/bump/lpoco-1.1.0"},{"number":9,"headRefName":"someone/else"}]"#,
    )
    .unwrap();
    let newer = bump_with_path(&w, &path, &["--pr", "--only", "acme/lab"]);
    assert_eq!(value(&newer, "pin.2.branch").as_deref(), Some("rhizoid/bump/lpoco-attended-0.3.0"));
    assert_eq!(value(&newer, "pin.2.replaced").as_deref(), Some("#7"), "{newer:?}");
    let said = std::fs::read_to_string(&log).unwrap();
    let close = said.lines().find(|l| l.starts_with("pr close")).expect("the earlier one closed");
    assert!(
        close.starts_with("pr close 7 --comment Replaced by https://example.org/pr/rhizoid/bump/lpoco-attended-0.3.0"),
        "{close}"
    );
    assert!(!said.contains("pr close 8") && !said.contains("pr close 9"), "{said}");
}

#[test]
fn a_failed_gate_without_a_pull_request_commits_nothing_still() {
    let w = world(r#"["sh", "-c", "exit 4"]"#);
    let out = w.bump(&["now", "--push"]);
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("gated-out"));
    assert_eq!(value(&out, "pin.2.branch"), None);
    assert_eq!(git(&w.bare, &["branch", "--list", "rhizoid/bump/lpoco-attended*"]), "");
}

#[test]
fn a_gate_that_says_more_than_a_body_holds_is_kept_whole_in_the_report_and_cut_in_the_draft() {
    // 20000 lines, about 600 KB: far past GitHub's body limit
    let w = world(
        r#"["sh", "-c", "seq -f 'test gate line %g of a long cargo test run, with its noise' 1 20000; exit 101"]"#,
    );
    let path = fake_gh(&w);
    let out = bump_with_path(&w, &path, &["--pr", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("gated-out"));
    let report = String::from_utf8_lossy(&out.stdout);
    let kept = report.lines().filter(|l| l.starts_with("pin.2.gate.output=")).count();
    assert_eq!(kept, 20000, "the report holds all of it");
    assert!(report.contains("pin.2.gate.output=test gate line 20000 of"), "its last line too");

    let said = std::fs::read_to_string(w.root.join("gh.log")).unwrap();
    let draft = &said[said.find("pr create --draft").expect("a draft")..];
    let body = &draft[draft.find("rhizoid bump moved this pin").unwrap()..];
    assert!(body.len() < 65_536, "under GitHub's limit: {}", body.len());
    assert!(body.contains("    test gate line 1 of"), "the head");
    assert!(body.contains("    test gate line 20000 of"), "the tail");
    let left: usize =
        body.split("[... ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
    let shown = body.lines().filter(|l| l.starts_with("    test gate line ")).count();
    assert_eq!(left + shown, 20000, "every line shown or counted");
}

// A device.toml first lines: walleye's schema line is verbatim from linux-phone-oco/google-walleye-lab, 2026-12-13 (first line,
// a comment after it); surya-lab has no schema line yet, so its shape (comments first) is the one it would take.
const SCHEMA_URL: &str = "https://raw.githubusercontent.com/linux-phone-oco/lab-tools/lpoco-lab-v";
const SCHEMA_TAIL: &str = "/manifest/device.schema.json";

fn schema_line(version: &str) -> String {
    format!("#:schema {SCHEMA_URL}{version}{SCHEMA_TAIL}")
}

fn walleye_device(version: &str) -> String {
    format!(
        "{}\n# ^ the lpoco-lab release this file follows: editors complete and check from its schema.\n[device]\ncodename = \"walleye\"\n",
        schema_line(version)
    )
}

fn surya_device(version: &str) -> String {
    format!(
        "# This device's manifest, read by linux-phone-oco/lab-tools (lpoco lab).\n# Secrets stay outside the repository.\n{}\n[device]\ncodename = \"surya\"\n",
        schema_line(version)
    )
}

/// lab-tools with two lpoco-lab releases and the two followers, one shape each, on a graph whose one edge is the
/// schema line pin the docs graph would carry.
fn schema_world() -> World {
    let root = tempdir();
    let tools = root.join("acme/lab-tools");
    repo(&tools, &[("a", "1")], &["lpoco-lab-v0.60.0", "lpoco-v9.0.0"]);
    repo(&tools, &[("a", "2")], &["lpoco-lab-v0.60.5"]);
    let mut bare = PathBuf::new();
    for (name, device) in [("walleye", walleye_device("0.60.0")), ("surya", surya_device("0.60.0"))]
    {
        let seed = root.join(format!("seed-{name}"));
        // an older release written elsewhere, as walleye's test fixtures hold them, is not this pin's copy
        let fixture = format!("{}\n", schema_line("0.55.16"));
        repo(&seed, &[("device.toml", &device), ("tests/old.device.toml", &fixture)], &[]);
        bare = root.join(format!("bare/{name}.git"));
        let ok = Command::new("git")
            .args(["clone", "-q", "--bare"])
            .arg(&seed)
            .arg(&bare)
            .status()
            .unwrap();
        assert!(ok.success());
        let ok = Command::new("git")
            .args(["clone", "-q"])
            .arg(&bare)
            .arg(root.join(format!("acme/{name}")))
            .status()
            .unwrap();
        assert!(ok.success());
    }
    let graph = root.join("graph.toml");
    std::fs::write(
        &graph,
        format!(
            r#"[[tool]]
name = "lpoco-lab"
source = "acme/lab-tools"
tag_prefix = "lpoco-lab-v"
pin = "device.toml"
line = '#:schema {SCHEMA_URL}{{version}}{SCHEMA_TAIL}'
followers = ["acme/walleye", "acme/surya"]
"#
        ),
    )
    .unwrap();
    World { lab: root.join("acme/walleye"), root, bare, graph }
}

#[test]
fn a_device_tomls_schema_line_is_a_pin_that_lists_behind_and_moves_with_the_release() {
    let w = schema_world();
    let list = w.bump(&[]);
    assert_eq!(list.status.code(), Some(1), "{list:?}");
    for pin in ["pin.1", "pin.2"] {
        assert_eq!(value(&list, &format!("{pin}.name")).as_deref(), Some("lpoco-lab"));
        assert_eq!(value(&list, &format!("{pin}.file")).as_deref(), Some("device.toml"));
        assert_eq!(value(&list, &format!("{pin}.pinned")).as_deref(), Some("0.60.0"));
        assert_eq!(value(&list, &format!("{pin}.latest")).as_deref(), Some("0.60.5"));
        assert_eq!(value(&list, &format!("{pin}.state")).as_deref(), Some("behind"));
    }

    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    for (pin, name, device) in
        [("pin.1", "walleye", walleye_device("0.60.5")), ("pin.2", "surya", surya_device("0.60.5"))]
    {
        assert_eq!(value(&out, &format!("{pin}.state")).as_deref(), Some("bumped"), "{name}");
        let repo = w.root.join("acme").join(name);
        let branch = "rhizoid/bump/lpoco-lab-0.60.5";
        assert_eq!(value(&out, &format!("{pin}.branch")).as_deref(), Some(branch));
        assert_eq!(git(&repo, &["show", &format!("{branch}:device.toml")]), device.trim_end());
        assert_eq!(git(&repo, &["diff", "--name-only", "origin/main", branch]), "device.toml");
        assert_eq!(
            git(&repo, &["log", "-1", "--format=%s", branch]),
            "chore(deps): lpoco-lab 0.60.0 -> 0.60.5"
        );
    }
}

/// A tool pinned by a commit and a version together, as lab-machine's `[tools.land]` is: both come from one annotated
/// tag of the source, and `rev` is the commit under the tag, never the tag object.
struct Landed {
    w: World,
    /// The commit each annotated tag peels to: v0.3.122's, then v0.3.123's.
    commits: [String; 2],
}

fn landed(pinned_version: &str, pinned_rev: usize) -> Landed {
    let root = tempdir();
    let source = root.join("acme/ideal");
    repo(&source, &[("a", "1")], &[]);
    git(&source, &["tag", "-a", "-m", "release", "v0.3.122"]);
    repo(&source, &[("a", "2")], &[]);
    git(&source, &["tag", "-a", "-m", "release", "v0.3.123"]);
    let commits =
        ["v0.3.122", "v0.3.123"].map(|t| git(&source, &["rev-parse", &format!("{t}^{{commit}}")]));
    let toml = format!(
        "# the lab\n[tools.land]\ngit = \"https://example.org/ideal\"\npath = \"scripts/land\"\nrev = \"{}\"\nversion = \"{pinned_version}\"\n",
        commits[pinned_rev]
    );
    let seed = root.join("seed");
    repo(&seed, &[("lab.toml", &toml)], &[]);
    let bare = root.join("bare/lab.git");
    let ok =
        Command::new("git").args(["clone", "-q", "--bare"]).arg(&seed).arg(&bare).status().unwrap();
    assert!(ok.success());
    let lab = root.join("acme/lab");
    let ok = Command::new("git").args(["clone", "-q"]).arg(&bare).arg(&lab).status().unwrap();
    assert!(ok.success());
    let graph = root.join("graph.toml");
    std::fs::write(
        &graph,
        r#"[[tool]]
name = "land"
source = "acme/ideal"
tag_prefix = "v"
pin = "lab.toml"
key = "tools.land.version"
rev_key = "tools.land.rev"
followers = ["acme/lab"]
"#,
    )
    .unwrap();
    Landed { w: World { root, lab, bare, graph }, commits }
}

#[test]
fn a_follower_whose_rev_and_version_are_at_an_older_tag_lists_as_behind() {
    let l = landed("0.3.122", 0);
    let out = l.w.bump(&[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.pinned").as_deref(), Some("0.3.122"));
    assert_eq!(value(&out, "pin.1.latest").as_deref(), Some("0.3.123"));
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("behind"));
    assert_eq!(value(&out, "pin.1.pinned_rev").as_deref(), Some(l.commits[0].as_str()));
    assert_eq!(value(&out, "pin.1.latest_rev").as_deref(), Some(l.commits[1].as_str()));
}

#[test]
fn a_version_at_the_latest_tag_with_its_rev_behind_is_still_behind() {
    let l = landed("0.3.123", 0);
    let out = l.w.bump(&[]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("behind"), "{out:?}");
    let current = landed("0.3.123", 1);
    let out = current.w.bump(&[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("current"));
}

#[test]
fn now_moves_the_rev_and_the_version_in_one_commit_to_the_commit_under_the_tag() {
    let l = landed("0.3.122", 0);
    let out = l.w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"));
    let branch = "rhizoid/bump/land-0.3.123";
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some(branch));
    let tag_object = git(&l.w.root.join("acme/ideal"), &["rev-parse", "v0.3.123"]);
    assert_ne!(tag_object, l.commits[1], "an annotated tag is an object of its own");
    assert_eq!(
        git(&l.w.lab, &["show", &format!("{branch}:lab.toml")]),
        format!(
            "# the lab\n[tools.land]\ngit = \"https://example.org/ideal\"\npath = \"scripts/land\"\nrev = \"{}\"\nversion = \"0.3.123\"",
            l.commits[1]
        )
    );
    assert_eq!(git(&l.w.lab, &["rev-list", "--count", &format!("origin/main..{branch}")]), "1");
    assert_eq!(
        git(&l.w.lab, &["log", "-1", "--format=%s", branch]),
        "chore(deps): land 0.3.122 -> 0.3.123"
    );
    assert!(l.w.bare.exists());
}

#[test]
fn a_rev_behind_a_current_version_moves_alone_on_a_branch_of_its_own() {
    let l = landed("0.3.123", 0);
    let out = l.w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let branch = "rhizoid/bump/land-0.3.123-rev";
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some(branch), "{out:?}");
    assert!(git(&l.w.lab, &["show", &format!("{branch}:lab.toml")]).contains(&l.commits[1]));
    assert_eq!(
        git(&l.w.lab, &["log", "-1", "--format=%s", branch]),
        format!("chore(deps): land 0.3.123 rev {} -> {}", &l.commits[0][..8], &l.commits[1][..8])
    );
}

#[test]
fn a_pin_file_naming_no_rev_is_left_to_a_hand_saying_which_key() {
    let l = landed("0.3.122", 0);
    std::fs::write(l.w.lab.join("lab.toml"), "[tools.land]\nversion = \"0.3.122\"\n").unwrap();
    git(&l.w.lab, &["commit", "-q", "-am", "no rev"]);
    git(&l.w.lab, &["push", "-q", "origin", "main"]);
    git(&l.w.lab, &["fetch", "-q"]);
    let out = l.w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.1.why").unwrap().contains("`tools.land.rev`"), "{out:?}");
}

/// surya's shape: a pin in device.toml, and the `#:schema` line of each part naming the same release's tag
/// (the osfact line as surya-lab's parts/core.toml writes it, the source renamed).
fn part(version: &str) -> String {
    format!("#:schema https://raw.githubusercontent.com/acme/lab-tools/osfact-v{version}/osfact/schema/part.schema.json\nname = \"core\"\n")
}

fn device_pin(version: &str) -> String {
    format!("[procedures.pack]\nosfact = \"{version}\"\n")
}

/// A follower of `acme/lab-tools` (releases 0.54.0, 0.55.0) holding the pin at `pin` and two parts at `parts`,
/// plus `more` files; the edge declares the parts as copies.
fn copies_world(pin: &str, parts: [&str; 2], more: &[(&str, &str)]) -> World {
    let root = tempdir();
    let tools = root.join("acme/lab-tools");
    repo(&tools, &[("a", "1")], &["osfact-v0.54.0"]);
    repo(&tools, &[("a", "2")], &["osfact-v0.55.0"]);
    let device = device_pin(pin);
    let [core, health] = parts.map(part);
    let mut files = vec![
        ("device.toml", device.as_str()),
        ("parts/core.toml", core.as_str()),
        ("parts/lab/health.toml", health.as_str()),
    ];
    files.extend_from_slice(more);
    let seed = root.join("seed");
    repo(&seed, &files, &[]);
    let bare = root.join("bare/lab.git");
    let ok =
        Command::new("git").args(["clone", "-q", "--bare"]).arg(&seed).arg(&bare).status().unwrap();
    assert!(ok.success());
    let lab = root.join("acme/lab");
    let ok = Command::new("git").args(["clone", "-q"]).arg(&bare).arg(&lab).status().unwrap();
    assert!(ok.success());
    let graph = root.join("graph.toml");
    std::fs::write(
        &graph,
        r#"[[tool]]
name = "osfact"
source = "acme/lab-tools"
tag_prefix = "osfact-v"
pin = "device.toml"
key = "procedures.pack.osfact"
copies = [{ file = "parts/**/*.toml", line = '#:schema https://raw.githubusercontent.com/acme/lab-tools/osfact-v{version}/osfact/schema/part.schema.json' }]
followers = ["acme/lab"]
"#,
    )
    .unwrap();
    World { root, lab, bare, graph }
}

fn status_report(w: &World) -> String {
    let out = Command::new(bin())
        .args(["status", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    String::from_utf8_lossy(&out.stdout).into_owned()
}

#[test]
fn a_follower_with_copies_at_an_older_tag_lists_as_behind() {
    // the pin is at the newest release; one copy is not: still behind
    let w = copies_world("0.55.0", ["0.55.0", "0.54.0"], &[]);
    let out = w.bump(&[]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.pinned").as_deref(), Some("0.55.0"));
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("behind"), "{out:?}");
    assert_eq!(value(&out, "pin.1.declared_copy").as_deref(), Some("parts/core.toml:1 0.55.0"));
    let report = status_report(&w);
    assert!(
        report.lines().any(|l| l.starts_with("behind ")
            && l.contains("tool-pin: pins osfact 0.55.0")
            && l.contains("parts/lab/health.toml:1 is 0.54.0")),
        "{report}"
    );

    let current = copies_world("0.55.0", ["0.55.0", "0.55.0"], &[]);
    let out = current.bump(&[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("current"), "{out:?}");
}

#[test]
fn now_moves_the_pin_and_every_declared_copy_in_one_commit() {
    let w = copies_world("0.54.0", ["0.54.0", "0.54.0"], &[]);
    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
    let branch = "rhizoid/bump/osfact-0.55.0";
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some(branch));
    assert_eq!(
        git(&w.lab, &["show", &format!("{branch}:device.toml")]),
        device_pin("0.55.0").trim_end()
    );
    for file in ["parts/core.toml", "parts/lab/health.toml"] {
        assert_eq!(
            git(&w.lab, &["show", &format!("{branch}:{file}")]),
            part("0.55.0").trim_end(),
            "{file}"
        );
    }
    assert_eq!(git(&w.lab, &["rev-list", "--count", &format!("origin/main..{branch}")]), "1");
    assert_eq!(
        git(&w.lab, &["diff", "--name-only", "origin/main", branch]),
        "device.toml\nparts/core.toml\nparts/lab/health.toml"
    );
}

#[test]
fn copies_behind_a_current_pin_move_on_a_branch_of_their_own() {
    let w = copies_world("0.55.0", ["0.54.0", "0.55.0"], &[]);
    let out = w.bump(&["now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let branch = "rhizoid/bump/osfact-0.55.0-copies";
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some(branch), "{out:?}");
    assert_eq!(git(&w.lab, &["diff", "--name-only", "origin/main", branch]), "parts/core.toml");
    assert_eq!(
        git(&w.lab, &["log", "-1", "--format=%s", branch]),
        "chore(deps): osfact 0.55.0 copies"
    );
}

#[test]
fn a_stray_undeclared_copy_still_refuses() {
    let w = copies_world("0.54.0", ["0.54.0", "0.54.0"], &[("ci.yml", "uses: osfact-v0.54.0\n")]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert_eq!(
        value(&out, "pin.1.copies").as_deref(),
        Some("ci.yml:1"),
        "the declared are no stray"
    );
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/*"]), "");
}

#[test]
fn a_second_mention_in_a_declared_file_is_stray_too() {
    let core = format!("{}# as osfact-v0.54.0 says\n", part("0.54.0"));
    let w = copies_world("0.54.0", ["0.54.0", "0.54.0"], &[("parts/core.toml", &core)]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.copies").as_deref(), Some("parts/core.toml:3"), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
}

#[test]
fn a_file_of_the_glob_without_the_line_is_named_and_refused() {
    let w =
        copies_world("0.54.0", ["0.54.0", "0.54.0"], &[("parts/bare.toml", "name = \"bare\"\n")]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.1.why").unwrap().contains("parts/bare.toml"), "{out:?}");
    assert_eq!(git(&w.lab, &["branch", "--list", "rhizoid/*"]), "");
}

#[test]
fn a_stray_mention_of_a_copys_older_tag_refuses_too() {
    let w = copies_world("0.55.0", ["0.54.0", "0.55.0"], &[("ci.yml", "uses: osfact-v0.54.0\n")]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.copies").as_deref(), Some("ci.yml:1"), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    let report = status_report(&w);
    assert!(
        report.contains("osfact-v0.55.0 or osfact-v0.54.0 is also written in ci.yml:1"),
        "{report}"
    );
}

#[test]
fn a_record_the_glob_matches_is_never_a_copy() {
    let record = part("0.54.0");
    let w = copies_world(
        "0.54.0",
        ["0.54.0", "0.54.0"],
        &[
            (".gitattributes", "parts/old/** rhizoid-records\n"),
            ("parts/old/then.toml", record.as_str()),
            ("parts/old/note.toml", "name = \"then\"\n"),
        ],
    );
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
    assert_eq!(
        git(&w.lab, &["diff", "--name-only", "origin/main", "rhizoid/bump/osfact-0.55.0"]),
        "device.toml\nparts/core.toml\nparts/lab/health.toml"
    );
}

/// [`copies_world`] with a `rev_key` beside its copies: the pin file holds `rev`, the commit of `rev_of`, `times`.
fn rev_and_copies_world(rev_of: &str, times: usize, parts: [&str; 2]) -> World {
    let w = copies_world("0.55.0", parts, &[]);
    let rev = git(&w.root.join("acme/lab-tools"), &["rev-parse", &format!("{rev_of}^{{commit}}")]);
    let held: String = (0..times).map(|n| format!("k{n} = \"{rev}\"\n")).collect();
    let device = format!("{}{}", device_pin("0.55.0"), held);
    repo(&w.lab, &[("device.toml", &device)], &[]);
    git(&w.lab, &["push", "-q", "origin", "main"]);
    git(&w.lab, &["fetch", "-q"]);
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    std::fs::write(&w.graph, format!("{graph}rev_key = \"procedures.pack.k0\"\n")).unwrap();
    w
}

#[test]
fn copies_behind_a_current_pin_and_rev_move_without_touching_the_pin_file() {
    // the commit held twice: a rev that needs no move is not asked to
    let w = rev_and_copies_world("osfact-v0.55.0", 2, ["0.54.0", "0.55.0"]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
    let branch = "rhizoid/bump/osfact-0.55.0-copies";
    assert_eq!(git(&w.lab, &["diff", "--name-only", "origin/main", branch]), "parts/core.toml");
}

#[test]
fn a_rev_behind_beside_stale_copies_moves_both_in_one_commit() {
    let w = rev_and_copies_world("osfact-v0.54.0", 1, ["0.54.0", "0.55.0"]);
    let out = w.bump(&["now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
    let branch = "rhizoid/bump/osfact-0.55.0-rev";
    assert_eq!(
        git(&w.lab, &["diff", "--name-only", "origin/main", branch]),
        "device.toml\nparts/core.toml"
    );
}

/// The slice world with a next release that rewrites `k`, adds `new` and removes `old`, followed by a base in the
/// folder `kb/` (tad.toml) that holds `old` and `same`; `same` is listed and unchanged.
fn removing_world() -> World {
    let w = world(PASSING_GATE);
    repo(
        &w.lab,
        &[
            ("tad.toml", "base = \"kb\"\n"),
            ("kb/queries/k.sql", "-- k v1\n"),
            ("kb/queries/old.sql", "-- old\n"),
            ("kb/queries/same.sql", "-- same\n"),
        ],
        &[],
    );
    git(&w.lab, &["push", "-q", "origin", "main"]);
    repo(
        &w.root.join("acme/kb"),
        &[
            (
                "generic",
                "#! remove = queries/old.sql\nqueries/k.sql\nqueries/new.sql\nqueries/same.sql\n",
            ),
            ("queries/k.sql", "-- k v3\n"),
            ("queries/new.sql", "-- new\n"),
            ("queries/same.sql", "-- same\n"),
        ],
        &["v0.3.0"],
    );
    w
}

// update-pins.sh's rule (idealkb bin/pin-takes-out.sh): the followed files the commit changes or deletes, each on a
// `Takes-out: PATH` line, which is what land's stale-tree guard reads; a file the pin only adds is not one
const TAKEN: [&str; 3] =
    ["Takes-out: idealkb.toml", "Takes-out: kb/queries/k.sql", "Takes-out: kb/queries/old.sql"];

fn taken(dir: &Path, branch: &str) -> Vec<String> {
    let body = git(dir, &["log", "-1", "--format=%b", branch]);
    let mut lines: Vec<String> =
        body.lines().filter(|l| l.starts_with("Takes-out: ")).map(str::to_string).collect();
    lines.sort();
    lines
}

#[test]
fn a_slice_bump_names_each_followed_file_it_removes_or_changes_in_takes_out_lines() {
    let w = removing_world();
    let out = w.bump(&["now", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.state").as_deref(), Some("bumped"), "{out:?}");
    let branch = "rhizoid/bump/acme-kb-0.3.0";
    assert_eq!(
        git(&w.lab, &["diff", "--name-status", "origin/main", branch]),
        "M\tidealkb.toml\nM\tkb/queries/k.sql\nA\tkb/queries/new.sql\nD\tkb/queries/old.sql"
    );
    assert_eq!(taken(&w.lab, branch), TAKEN);
    assert_eq!(
        git(&w.lab, &["log", "-1", "--format=%s", branch]),
        "chore(deps): follow acme/kb 0.1.0 -> 0.3.0"
    );
}

#[test]
fn a_gated_slice_bumps_draft_names_what_it_takes_out_and_keeps_its_title_one_line() {
    let w = removing_world();
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    std::fs::write(
        &w.graph,
        graph
            .replace("marker = \"kb\"\n", "marker = \"kb\"\ngate = [\"sh\", \"-c\", \"exit 6\"]\n"),
    )
    .unwrap();
    let path = fake_gh(&w);
    let out = bump_with_path(&w, &path, &["--pr", "--only", "acme/lab"]);
    assert_eq!(value(&out, "pin.3.draft").as_deref(), Some("yes"), "{out:?}");
    assert_eq!(taken(&w.bare, "rhizoid/bump/acme-kb-0.3.0"), TAKEN);
    let said = std::fs::read_to_string(w.root.join("gh.log")).unwrap();
    assert!(said.contains("follow acme/kb 0.1.0 -> 0.3.0 (its gate failed)"), "{said}");
    assert!(!said.contains("Takes-out"), "the title stays the subject: {said}");
}

// A pin that fails the same way round after round is held, not a failed round. GitHub is a stand-in: `pr create`
// names the branch, `pr edit` keeps the body it was given, `pr list` answers what the test says is open.

/// The last line make prints when a check of `land-check` fails (rhizoid-bump's journal, 2026-12-24).
const CHECK_SAID: &str = "make: *** [Makefile:19: land-check] Error 101";

/// A world whose land command passes (merging into main) only while the file `land-ok` is there, and else says what
/// `land-says` holds; and a stateful gh.
struct Holding {
    w: World,
    path: String,
}

fn holding(gate: &str) -> Holding {
    let w = world(gate);
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    let root = w.root.display().to_string();
    let land = format!(
        "if [ -f {root}/land-ok ]; then git fetch -q origin main && git merge -q --no-edit FETCH_HEAD && git push -q origin HEAD:main; else cat {root}/land-says >&2; exit 2; fi"
    );
    std::fs::write(&w.graph, format!("{graph}\n[bump]\nland = [\"sh\", \"-c\", {land:?}]\n"))
        .unwrap();
    std::fs::write(w.root.join("land-says"), format!("{CHECK_SAID}\n")).unwrap();
    let fake = w.root.join("fakegh");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(w.root.join("open.json"), "[]").unwrap();
    std::fs::write(
        fake.join("gh"),
        format!(
            "#!/bin/sh\nprintf '%s\\n' \"$1 $2 $3\" >> '{root}/gh.log'\ncase \"$1 $2\" in\n\
             'pr create') while [ $# -gt 0 ]; do [ \"$1\" = --head ] && b=$2; shift; done; echo \"https://example.org/pr/$b\" ;;\n\
             'pr edit') printf '%s' \"$5\" > \"{root}/body-$(basename \"$3\")\" ;;\n\
             'pr view') echo '{{\"body\":\"\"}}' ;;\n\
             'pr list') cat '{root}/open.json' ;;\nesac\n"
        ),
    )
    .unwrap();
    assert!(Command::new("chmod").arg("+x").arg(fake.join("gh")).status().unwrap().success());
    let path = format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default());
    Holding { w, path }
}

impl Holding {
    fn round(&self) -> Output {
        git(&self.w.lab, &["fetch", "-q", "--prune"]);
        bump_with_path(&self.w, &self.path, &["--land"])
    }

    fn log(&self) -> String {
        std::fs::read_to_string(self.w.root.join("gh.log")).unwrap_or_default()
    }

    fn asked(&self, call: &str) -> usize {
        self.log().lines().filter(|l| l.starts_with(call)).count()
    }

    /// GitHub's open pull requests: each branch with the body last written to it, at its tip on origin.
    fn open(&self, branches: &[(u64, &str)]) {
        self.open_as(branches, false);
    }

    /// The same, each a draft or not.
    fn open_as(&self, branches: &[(u64, &str)], draft: bool) {
        let open: Vec<serde_json::Value> = branches
            .iter()
            .map(|(number, branch)| {
                let leaf = branch.rsplit('/').next().unwrap();
                let body = std::fs::read_to_string(self.w.root.join(format!("body-{leaf}")))
                    .unwrap_or_default();
                serde_json::json!({
                    "number": number,
                    "headRefName": branch,
                    "headRefOid": git(&self.w.bare, &["rev-parse", branch]),
                    "url": format!("https://example.org/pr/{branch}"),
                    "body": body,
                    "title": "chore(deps): a bump (its gate failed)",
                    "isDraft": draft,

                })
            })
            .collect();
        std::fs::write(self.w.root.join("open.json"), serde_json::Value::from(open).to_string())
            .unwrap();
    }
}

const FIRST: &str = "rhizoid/bump/lpoco-1.1.0";
const ATTENDED: &str = "rhizoid/bump/lpoco-attended-0.2.0";
const KB: &str = "rhizoid/bump/acme-kb-0.2.0";

#[test]
fn a_pin_that_failed_is_held_and_the_next_round_is_not_failed() {
    let h = holding(PASSING_GATE);
    let first = h.round();
    assert_eq!(first.status.code(), Some(1), "a new failure fails the round: {first:?}");
    assert_eq!(value(&first, "pin.1.landed").as_deref(), Some("no"), "{first:?}");
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    let before = h.asked("pr create");

    let second = h.round();
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    assert_eq!(value(&second, "pin.1.state").as_deref(), Some("held"), "{second:?}");
    assert_eq!(value(&second, "pin.1.name").as_deref(), Some("lpoco"));
    assert_eq!(value(&second, "pin.1.why").as_deref(), Some(&*format!("land: {CHECK_SAID}")));
    assert_eq!(
        value(&second, "pin.1.pr").as_deref(),
        Some("https://example.org/pr/rhizoid/bump/lpoco-1.1.0")
    );
    assert_eq!(h.asked("pr create"), before, "nothing is opened again");
}

#[test]
fn a_newer_release_failing_the_same_way_stays_held_and_one_failing_otherwise_fails_the_round() {
    let h = holding(PASSING_GATE);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);

    repo(&h.w.root.join("acme/tools"), &[("a", "3")], &["lpoco-v1.2.0"]);
    let newer = h.round();
    assert_eq!(newer.status.code(), Some(0), "{newer:?}");
    assert_eq!(value(&newer, "pin.1.state").as_deref(), Some("held"), "{newer:?}");
    assert_eq!(value(&newer, "pin.1.replaced").as_deref(), Some("#1"), "one item stays open");
    assert!(value(&newer, "pin.1.why").unwrap().contains("Error 101"));

    h.open(&[(4, "rhizoid/bump/lpoco-1.2.0"), (2, ATTENDED), (3, KB)]);
    std::fs::write(h.w.root.join("land-says"), "land: a check failed on 2066 - not merged\n")
        .unwrap();
    repo(&h.w.root.join("acme/tools"), &[("a", "4")], &["lpoco-v1.3.0"]);
    let other = h.round();
    assert_eq!(other.status.code(), Some(1), "another reason is news: {other:?}");
    assert_eq!(value(&other, "pin.1.state").as_deref(), Some("bumped"));
}

#[test]
fn a_held_pin_is_tried_again_when_the_followers_main_moves_and_lands_on_the_same_pull_request() {
    let h = holding(PASSING_GATE);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    let creates = h.asked("pr create");

    std::fs::write(h.w.lab.join("fix"), "fixed").unwrap();
    git(&h.w.lab, &["add", "-A"]);
    git(&h.w.lab, &["commit", "-q", "-m", "the follower is put right"]);
    git(&h.w.lab, &["push", "-q", "origin", "main"]);
    std::fs::write(h.w.root.join("land-ok"), "").unwrap();
    let out = h.round();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.landed").as_deref(), Some("yes"), "{out:?}");
    assert_eq!(h.asked("pr create"), creates, "the pull request is the same");
    assert!(git(&h.w.bare, &["show", "main:lab.toml"]).contains("lpoco = \"1.1.0\""));
}

#[test]
fn a_held_branch_someone_committed_to_is_left_alone() {
    let h = holding(PASSING_GATE);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);

    git(&h.w.lab, &["checkout", "-q", "--detach", &format!("origin/{FIRST}")]);
    std::fs::write(h.w.lab.join("hand"), "by hand").unwrap();
    git(&h.w.lab, &["add", "-A"]);
    git(&h.w.lab, &["commit", "-q", "-m", "a hand's fix"]);
    git(&h.w.lab, &["push", "-q", "origin", &format!("HEAD:{FIRST}")]);
    git(&h.w.lab, &["checkout", "-q", "main"]);
    std::fs::write(h.w.lab.join("fix"), "fixed").unwrap();
    git(&h.w.lab, &["add", "fix"]);
    git(&h.w.lab, &["commit", "-q", "-m", "main moves"]);
    git(&h.w.lab, &["push", "-q", "origin", "main"]);
    let tip = git(&h.w.bare, &["rev-parse", FIRST]);
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    std::fs::write(h.w.root.join("land-ok"), "").unwrap();

    let out = h.round();
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("branch-exists"), "{out:?}");
    assert_eq!(git(&h.w.bare, &["rev-parse", FIRST]), tip, "not written over");
}

#[test]
fn a_gate_failing_twice_is_held_too() {
    let h = holding(r#"["sh", "-c", "echo 'test result: FAILED. 1 failed'; exit 101"]"#);
    std::fs::write(h.w.root.join("land-ok"), "").unwrap();
    let first = h.round();
    assert_eq!(first.status.code(), Some(1), "{first:?}");
    h.open(&[(2, ATTENDED)]);
    let second = h.round();
    assert_eq!(second.status.code(), Some(0), "{second:?}");
    assert_eq!(value(&second, "pin.2.state").as_deref(), Some("held"), "{second:?}");
    assert!(value(&second, "pin.2.why").unwrap().contains("gate exit 101"), "{second:?}");
}

#[test]
fn a_pull_request_left_open_for_a_pin_that_landed_another_way_is_closed() {
    let h = holding(PASSING_GATE);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    git(&h.w.lab, &["checkout", "-q", "main"]);
    let lab = std::fs::read_to_string(h.w.lab.join("lab.toml")).unwrap();
    std::fs::write(h.w.lab.join("lab.toml"), lab.replace("lpoco = \"1.0.0\"", "lpoco = \"1.1.0\""))
        .unwrap();
    git(&h.w.lab, &["commit", "-q", "-am", "the pin, by hand"]);
    git(&h.w.lab, &["push", "-q", "origin", "main"]);

    let out = h.round();
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("current"), "{out:?}");
    assert_eq!(value(&out, "pin.1.replaced").as_deref(), Some("#1"), "{out:?}");
    assert!(h.log().contains("pr close 1"), "{}", h.log());
}

impl Holding {
    /// A commit on the follower's main, pushed.
    fn main_moves(&self, file: &str, text: &str) {
        git(&self.w.lab, &["pull", "-q", "--rebase", "origin", "main"]);
        std::fs::write(self.w.lab.join(file), text).unwrap();
        git(&self.w.lab, &["add", file]);
        git(&self.w.lab, &["commit", "-q", "-m", "main moves"]);
        git(&self.w.lab, &["push", "-q", "origin", "main"]);
    }

    fn says(&self, land: &str) {
        std::fs::write(self.w.root.join("land-says"), format!("{land}\n{CHECK_SAID}\n")).unwrap();
    }
}

#[test]
fn another_failing_test_behind_the_same_make_error_fails_the_round() {
    let h = holding(PASSING_GATE);
    h.says("test follows ... FAILED");
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    h.says("test refuses_an_absolute_name ... FAILED");
    repo(&h.w.root.join("acme/tools"), &[("a", "3")], &["lpoco-v1.2.0"]);
    let out = h.round();
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
}

#[test]
fn a_land_that_rebases_and_fails_is_still_recorded_at_the_commit_pushed() {
    let h = holding(PASSING_GATE);
    let graph = std::fs::read_to_string(&h.w.graph).unwrap();
    // land rebases onto a main that moved, its checks fail, and it pushes nothing
    std::fs::write(
        &h.w.graph,
        graph.replace("then cat", "then git commit -q --amend -m rebased; cat").replacen(
            "else cat",
            "else git commit -q --amend -m rebased; cat",
            1,
        ),
    )
    .unwrap();
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    let second = h.round();
    assert_eq!(value(&second, "pin.1.state").as_deref(), Some("held"), "{second:?}");
}

#[test]
fn a_fix_reaching_main_while_land_checks_is_tried_the_next_round() {
    let h = holding(PASSING_GATE);
    let graph = std::fs::read_to_string(&h.w.graph).unwrap();
    // lpoco's first land fails, and main moves while it checks
    let moving = format!(
        "else if [ $(git branch --show-current) = {FIRST} ] && [ ! -f {0}/moved ]; then touch {0}/moved; git push -q origin $(git commit-tree -p origin/main -m fixed origin/main^{{tree}}):main; git fetch -q origin; fi; cat",
        h.w.root.display()
    );
    std::fs::write(&h.w.graph, graph.replacen("else cat", &moving, 1)).unwrap();
    h.round();
    assert!(h.w.root.join("moved").exists());
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    let next = h.round();
    assert_eq!(value(&next, "pin.1.landed").as_deref(), Some("no"), "tried again: {next:?}");
}

#[test]
fn a_newer_release_never_closes_a_pull_request_a_hand_committed_to() {
    let h = holding(PASSING_GATE);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    git(&h.w.lab, &["checkout", "-q", "--detach", &format!("origin/{FIRST}")]);
    std::fs::write(h.w.lab.join("hand"), "by hand").unwrap();
    git(&h.w.lab, &["add", "hand"]);
    git(&h.w.lab, &["commit", "-q", "-m", "a hand's fix"]);
    git(&h.w.lab, &["push", "-q", "origin", &format!("HEAD:{FIRST}")]);
    git(&h.w.lab, &["checkout", "-q", "main"]);
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);

    repo(&h.w.root.join("acme/tools"), &[("a", "3")], &["lpoco-v1.2.0"]);
    let out = h.round();
    assert_eq!(value(&out, "pin.1.replaced"), None, "{out:?}");
    assert!(!h.log().contains("pr close 1"), "{}", h.log());
}

#[test]
fn a_retry_that_is_refused_is_recorded_and_held_not_failed_every_round() {
    // once the follower's main holds `extra`, the gate changes a file that is not the bump's: refused
    let h = holding(r#"["sh", "-c", "test ! -f extra || echo x > stray"]"#);
    h.round();
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    h.main_moves("extra", "yes");
    let refused = h.round();
    assert_eq!(value(&refused, "pin.2.state").as_deref(), Some("refused"), "{refused:?}");
    h.open(&[(1, FIRST), (2, ATTENDED), (3, KB)]);
    let next = h.round();
    assert_eq!(value(&next, "pin.2.state").as_deref(), Some("held"), "{next:?}");
    assert!(value(&next, "pin.2.why").unwrap().starts_with("refused: "), "{next:?}");
    assert_eq!(next.status.code(), Some(0), "{next:?}");
}

#[test]
fn a_draft_whose_gate_now_passes_is_made_ready_and_loses_its_failure_words_before_landing() {
    let h = holding(r#"["sh", "-c", "test -f fixed"]"#);
    std::fs::write(h.w.root.join("land-ok"), "").unwrap();
    h.round();
    h.open_as(&[(2, ATTENDED)], true);
    h.main_moves("fixed", "yes");
    let out = h.round();
    assert_eq!(value(&out, "pin.2.landed").as_deref(), Some("yes"), "{out:?}");
    let log = h.log();
    assert!(log.contains("pr ready https://example.org/pr/rhizoid/bump/lpoco-attended"), "{log}");
    assert!(log.contains("pr edit https://example.org/pr/rhizoid/bump/lpoco-attended"), "{log}");
}

// A tool pin whose gate is a real cargo: it rewrites the follower's locks, and land's stale-tree guard reads the
// `Takes-out: PATH` lines of the bump's commit. linux-phone-oco/surya-lab #829's shape: the follower pins `manifest`
// by tag, and `attended`, which it also takes, names a release of `manifest` of its own.

const PARTS_URL: &str = "https://github.com/acme/parts";

struct Locked {
    root: TestDir,
    app: PathBuf,
    graph: PathBuf,
}

impl Locked {
    /// What a cargo sees here and in rhizoid's gate: a CARGO_HOME of this test's own, the parts' URL sent to the
    /// folder that holds them.
    fn cargo_env(root: &Path) -> Vec<(&'static str, String)> {
        vec![
            ("CARGO_HOME", root.join("cargo-home").display().to_string()),
            ("CARGO_NET_GIT_FETCH_WITH_CLI", "true".to_string()),
            ("GIT_CONFIG_COUNT", "1".to_string()),
            ("GIT_CONFIG_KEY_0", format!("url.{}.insteadOf", root.join("acme/parts").display())),
            ("GIT_CONFIG_VALUE_0", PARTS_URL.to_string()),
        ]
    }

    /// The follower `acme/app`: `steps` pins manifest 0.1.0 and takes `attended`, which takes manifest
    /// `attended_takes`; `day` takes `steps` by path, so its lock holds the same while its manifest never changes.
    /// With `stale`, both locks also hold a part `steps` took once and no longer names, which the next cargo drops.
    fn new(attended_takes: &str, stale: bool) -> Locked {
        let root = tempdir();
        let parts = root.join("acme/parts");
        let package = |name: &str, version: &str, needs: &str| {
            format!(
                "[package]\nname = \"{name}\"\nversion = \"{version}\"\nedition = \"2021\"\n\n\
                 [dependencies]\n{needs}"
            )
        };
        let part = |name: &str, tag: &str| {
            format!("{name} = {{ git = \"{PARTS_URL}\", tag = \"{tag}\" }}\n")
        };
        repo(
            &parts,
            &[
                (
                    "manifest/Cargo.toml",
                    &package("manifest", "0.1.0", "deep = { path = \"../deep\" }\n"),
                ),
                ("manifest/src/lib.rs", ""),
                ("deep/Cargo.toml", &package("deep", "0.1.0", "")),
                ("deep/src/lib.rs", ""),
                ("stale/Cargo.toml", &package("stale", "1.0.0", "")),
                ("stale/src/lib.rs", ""),
            ],
            &["manifest-v0.1.0", "stale-v1.0.0"],
        );
        repo(
            &parts,
            &[(
                "manifest/Cargo.toml",
                &package("manifest", "0.2.0", "deep = { path = \"../deep\" }\n"),
            )],
            &["manifest-v0.2.0"],
        );
        let takes = part("manifest", &format!("manifest-v{attended_takes}"));
        repo(
            &parts,
            &[
                ("attended/Cargo.toml", &package("attended", "0.1.0", &takes)),
                ("attended/src/lib.rs", ""),
            ],
            &["attended-v0.1.0"],
        );
        let own = part("manifest", "manifest-v0.1.0") + &part("attended", "attended-v0.1.0");
        let steps = package("steps", "0.1.0", &own) + "\n[workspace]\n";
        let with_stale = package("steps", "0.1.0", &(own.clone() + &part("stale", "stale-v1.0.0")))
            + "\n[workspace]\n";
        let day = package("day", "0.1.0", "steps = { path = \"../steps\" }\n") + "\n[workspace]\n";
        let seed = root.join("seed");
        repo(
            &seed,
            &[
                ("steps/Cargo.toml", if stale { &with_stale } else { &steps }),
                ("steps/src/lib.rs", ""),
                ("day/Cargo.toml", &day),
                ("day/src/lib.rs", ""),
            ],
            &[],
        );
        for manifest in ["steps/Cargo.toml", "day/Cargo.toml"] {
            let out = Command::new("cargo")
                .args(["generate-lockfile", "--manifest-path"])
                .arg(seed.join(manifest))
                .envs(Self::cargo_env(&root))
                .output()
                .unwrap();
            assert!(out.status.success(), "cargo: {}", String::from_utf8_lossy(&out.stderr));
        }
        repo(&seed, &[("steps/Cargo.toml", &steps)], &[]);
        let bare = root.join("bare/app.git");
        let ok = Command::new("git")
            .args(["clone", "-q", "--bare"])
            .arg(&seed)
            .arg(&bare)
            .status()
            .unwrap();
        assert!(ok.success());
        let app = root.join("acme/app");
        let ok = Command::new("git").args(["clone", "-q"]).arg(&bare).arg(&app).status().unwrap();
        assert!(ok.success());
        let graph = root.join("graph.toml");
        std::fs::write(
            &graph,
            r#"[[tool]]
name = "manifest-library"
source = "acme/parts"
tag_prefix = "manifest-v"
pin = "steps/Cargo.toml"
key = "dependencies.manifest.tag"
value = "manifest-v{version}"
gate = ["sh", "-c", "for c in steps day; do cargo metadata --format-version 1 --manifest-path $c/Cargo.toml >/dev/null || exit 1; done"]
also = ["steps/Cargo.lock", "day/Cargo.lock"]
followers = ["acme/app"]
"#,
        )
        .unwrap();
        Locked { root, app, graph }
    }

    /// Bump it, and the `Takes-out:` lines of the commit that made.
    fn bumped(&self) -> Vec<String> {
        let out = Command::new(bin())
            .args(["bump", "now", "--graph"])
            .arg(&self.graph)
            .arg("--root")
            .arg(&self.root)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .envs(Self::cargo_env(&self.root))
            .output()
            .unwrap();
        assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
        let files = git(&self.app, &["diff", "--name-only", "origin/main", LOCKED_BRANCH]);
        assert_eq!(files, "day/Cargo.lock\nsteps/Cargo.lock\nsteps/Cargo.toml");
        taken(&self.app, LOCKED_BRANCH)
    }

    /// The names the lock `path` holds on the branch `rev`, in its order.
    fn locked(&self, rev: &str, path: &str) -> Vec<String> {
        git(&self.app, &["show", &format!("{rev}:{path}")])
            .lines()
            .filter_map(|l| l.strip_prefix("name = "))
            .map(|name| name.trim_matches('"').to_string())
            .collect()
    }
}

const LOCKED_BRANCH: &str = "rhizoid/bump/manifest-library-0.2.0";

#[test]
fn a_tool_bump_names_each_lock_its_gate_took_the_old_release_out_of() {
    let w = Locked::new("0.2.0", false);
    assert_eq!(w.bumped(), ["Takes-out: day/Cargo.lock", "Takes-out: steps/Cargo.lock"]);
    // the old manifest and the deep only it brought are gone
    assert_eq!(
        w.locked("origin/main", "day/Cargo.lock"),
        ["attended", "day", "deep", "deep", "manifest", "manifest", "steps"]
    );
    assert_eq!(
        w.locked(LOCKED_BRANCH, "day/Cargo.lock"),
        ["attended", "day", "deep", "manifest", "steps"]
    );
    assert_eq!(
        git(&w.app, &["log", "-1", "--format=%s", LOCKED_BRANCH]),
        "chore(deps): manifest-library 0.1.0 -> 0.2.0"
    );
}

#[test]
fn a_tool_bump_whose_gate_also_took_out_an_unrelated_part_names_nothing() {
    let w = Locked::new("0.2.0", true);
    assert_eq!(w.bumped(), Vec::<String>::new());
    assert!(w.locked("origin/main", "day/Cargo.lock").contains(&"stale".to_string()));
    assert!(!w.locked(LOCKED_BRANCH, "day/Cargo.lock").contains(&"stale".to_string()));
}

#[test]
fn a_tool_bump_whose_gate_only_adds_to_a_lock_names_nothing() {
    // attended takes manifest 0.1.0, so the lock keeps it beside the new one
    let w = Locked::new("0.1.0", false);
    assert_eq!(w.bumped(), Vec::<String>::new());
    assert_eq!(
        w.locked(LOCKED_BRANCH, "steps/Cargo.lock"),
        ["attended", "deep", "deep", "manifest", "manifest", "steps"]
    );
}
