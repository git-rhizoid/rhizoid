//! `rhizoid status` over an integration edge: a clone made in a temporary folder, its tags made by the real
//! `rhizoid assemble`, then read against the graph's scheme and topics, its releases and what assemble made.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn bin() -> &'static str {
    env!("CARGO_BIN_EXE_rhizoid")
}

fn tempdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rhizoid-status-kernel-test-{}-{}",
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

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).envs(IDENTITY).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn commit(dir: &Path, file: &str, text: &str) {
    std::fs::write(dir.join(file), text).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", file]);
}

const GRAPH: &str = r#"
[[integration]]
repo = "acme/linux"
topics = ["topic/ITEM", "backport/ITEM/BASE"]
assembled = "int/NAME/LIST/BASE/N"
scheme = { branches = ["main", "topic/ITEM", "backport/ITEM/BASE"], tags = ["int/NAME/LIST/BASE/N"] }
"#;

const LISTS: &str = r#"device = "dev"

[lists.two]
base = "v1.1"

[[lists.two.entries]]
branch = "topic/a"
for = "the a part"
state = "trying"

[[lists.two.entries]]
branch = "backport/b/v1.0"
for = "the b part"
state = "trying"
"#;

struct World {
    root: PathBuf,
    repo: PathBuf,
    graph: PathBuf,
}

/// A kernel clone: releases v1.0 and v1.1, topic/a on v1.1, backport/b/v1.0 on v1.0, both assembled to
/// int/dev/two/v1.1/1 (the default scheme: no int/ branch).
fn world() -> World {
    let root = tempdir();
    let repo = root.join("acme/linux");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    commit(&repo, "base.txt", "1.0\n");
    git(&repo, &["tag", "-a", "-m", "v1.0", "v1.0"]);
    commit(&repo, "base.txt", "1.1\n");
    git(&repo, &["tag", "-a", "-m", "v1.1", "v1.1"]);
    git(&repo, &["checkout", "-q", "-b", "topic/a", "v1.1"]);
    commit(&repo, "a.txt", "a\n");
    git(&repo, &["checkout", "-q", "-b", "backport/b/v1.0", "v1.0"]);
    commit(&repo, "b.txt", "b\n");
    git(&repo, &["checkout", "-q", "main"]);
    let graph = root.join("rhizoid.graph.toml");
    std::fs::write(&graph, format!("{GRAPH}releases = \"{}\"\n", repo.display())).unwrap();
    let w = World { root, repo, graph };
    let out = w.assemble();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    w
}

impl World {
    fn assemble(&self) -> Output {
        self.assemble_list("two", LISTS)
    }

    fn assemble_list(&self, list: &str, text: &str) -> Output {
        let lists = self.root.join("topics.toml");
        std::fs::write(&lists, text).unwrap();
        Command::new(bin())
            .args(["assemble", list, "--lists"])
            .arg(&lists)
            .arg("--repo")
            .arg(&self.repo)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .output()
            .unwrap()
    }

    fn status(&self) -> (Option<i32>, Vec<serde_json::Value>) {
        let out = Command::new(bin())
            .args(["status", "--json", "--graph"])
            .arg(&self.graph)
            .arg("--root")
            .arg(&self.root)
            .output()
            .unwrap();
        let findings = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
        (out.status.code(), findings)
    }

    fn worktree(&self) -> PathBuf {
        self.root.join("worktrees/linux/rhizoid/int-dev-two-v1.1-1")
    }
}

/// The findings of one check, as `verdict: detail`.
fn of(findings: &[serde_json::Value], check: &str) -> Vec<String> {
    findings
        .iter()
        .filter(|f| f["check"] == check)
        .map(|f| format!("{}: {}", f["verdict"].as_str().unwrap(), f["detail"].as_str().unwrap()))
        .collect()
}

#[test]
fn a_clone_as_assemble_left_it_is_current_on_every_check() {
    let w = world();
    let (code, f) = w.status();
    assert_eq!(code, Some(0), "{f:#?}");
    assert_eq!(of(&f, "name-scheme"), ["current: 3 branches and 3 tags, all in the scheme"]);
    assert_eq!(
        of(&f, "topic-base"),
        [
            "current: backport/b/v1.0 is on v1.0, as its name says",
            "current: topic/a is on v1.1, the newest release",
        ]
    );
    assert_eq!(
        of(&f, "recipe"),
        ["current: 2 entries on v1.1; every branch is where the tag took it"]
    );
    let worktree = w.worktree().display().to_string();
    assert_eq!(of(&f, "worktree-tag"), [format!("current: {worktree}: locked, at int/dev/two/v1.1/1 (rhizoid assemble --done int/dev/two/v1.1/1 ends it)")]);
}

#[test]
fn each_sign_of_work_outside_the_flow_is_named() {
    let w = world();
    git(&w.repo, &["branch", "stray", "v1.0"]);
    git(&w.repo, &["tag", "oops", "v1.0"]);
    git(&w.repo, &["checkout", "-q", "-b", "topic/old", "v1.0"]);
    commit(&w.repo, "old.txt", "old\n");
    git(&w.repo, &["branch", "int/dev/two", "main"]);
    git(&w.repo, &["checkout", "-q", "topic/a"]);
    commit(&w.repo, "a.txt", "a, moved on\n");
    git(&w.repo, &["checkout", "-q", "main"]);
    std::fs::write(w.worktree().join("a.txt"), "changed in the worktree\n").unwrap();

    let (code, f) = w.status();
    assert_eq!(code, Some(1), "{f:#?}");
    assert_eq!(
        of(&f, "name-scheme"),
        [
            "moved-by-hand: 2 branches outside the scheme: int/dev/two, stray",
            "moved-by-hand: 1 tags outside the scheme: oops",
        ]
    );
    assert!(
        of(&f, "topic-base")
            .contains(&"behind: topic/old is on v1.0; the newest release is v1.1".to_string()),
        "{f:#?}"
    );
    assert_eq!(of(&f, "recipe"), ["behind: topic/a moved since it was assembled: assemble again"]);
    let worktree = w.worktree().display().to_string();
    assert_eq!(
        of(&f, "worktree-tag"),
        [format!("moved-by-hand: {worktree}: locked, changed beyond int/dev/two/v1.1/1")]
    );
}

#[test]
fn what_the_clone_cannot_say_is_not_known_yet_and_not_drift() {
    let w = world();
    git(&w.repo, &["tag", "-d", "v1.0", "v1.1"]);
    let (code, f) = w.status();
    assert_eq!(code, Some(0), "{f:#?}");
    assert!(of(&f, "topic-base").iter().all(|l| l.starts_with("not-known-yet: ")), "{f:#?}");

    let out = Command::new(bin())
        .args(["status", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    // two bases, and whether origin has the lists' branches and tags: there is no origin to ask
    assert!(text.contains("4 not known yet (0 drift)"), "{text}");
}

#[test]
fn a_tag_under_int_not_made_by_assemble_is_named() {
    let w = world();
    git(&w.repo, &["tag", "-a", "-m", "made by hand", "int/dev/two/v1.1/2", "main"]);
    let (_, f) = w.status();
    assert_eq!(
        of(&f, "recipe"),
        [
            "current: 2 entries on v1.1; every branch is where the tag took it",
            "moved-by-hand: int/dev/two/v1.1/2 has the shape of an assembled tag but no recipe: made by hand",
        ]
    );
}

#[test]
fn a_worktree_left_at_a_conflict_and_one_locked_for_no_tag_are_named() {
    let w = world();
    let wt = w.worktree();
    git(&w.repo, &["worktree", "unlock", wt.to_str().unwrap()]);
    git(
        &w.repo,
        &[
            "worktree",
            "lock",
            "--reason",
            "rhizoid assemble int/dev/two/v1.1/9: wanted",
            wt.to_str().unwrap(),
        ],
    );
    let left = w.root.join("worktrees/linux/rhizoid/int-dev-two-v1.1-2");
    git(&w.repo, &["worktree", "add", "-q", "--detach", left.to_str().unwrap(), "v1.1"]);
    let (_, f) = w.status();
    assert_eq!(
        of(&f, "worktree-tag"),
        [
            format!("moved-by-hand: {}: locked for int/dev/two/v1.1/9, which was never made", wt.display()),
            format!("behind: {}: unlocked, left at a conflict - resolve and commit there, assemble again, then git worktree remove it", left.display()),
        ]
    );
}

#[test]
fn a_local_topic_behind_origins_is_flagged_and_fetch_keeps_local_int_tags() {
    let w = world();
    let clone = w.root.join("acme/clone");
    let ok = Command::new("git").args(["clone", "-q"]).arg(&w.repo).arg(&clone).status().unwrap();
    assert!(ok.success());
    git(&clone, &["branch", "-q", "topic/a", "origin/topic/a"]);
    git(&clone, &["tag", "int/dev/two/v1.1/5", "v1.1"]);
    git(&clone, &["config", "remote.origin.pruneTags", "true"]);
    git(&w.repo, &["checkout", "-q", "topic/a"]);
    commit(&w.repo, "a.txt", "a, moved on\n");
    git(&w.repo, &["checkout", "-q", "main"]);
    std::fs::write(&w.graph, "[[integration]]\nrepo = \"acme/clone\"\ntopics = [\"topic/ITEM\"]\n")
        .unwrap();

    let out = Command::new(bin())
        .args(["status", "--json", "--fetch", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    let f: Vec<serde_json::Value> =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    assert_eq!(
        of(&f, "branch-origin"),
        [
            "behind: topic/a is 1 commits behind origin's: assemble would take the stale local one",
            // the list's other branch, only tracked here
            "current: 1 branches the lists name are origin's",
        ]
    );
    assert!(
        git(&clone, &["tag", "-l", "int/*"]).contains("int/dev/two/v1.1/5"),
        "a local int tag survives --fetch"
    );
}

#[test]
fn without_a_releases_source_a_topics_base_is_not_known_yet() {
    let w = world();
    std::fs::write(&w.graph, GRAPH).unwrap();
    let (code, f) = w.status();
    assert_eq!(code, Some(0), "{f:#?}");
    assert!(
        of(&f, "topic-base").contains(&"not-known-yet: topic/a: where releases come from is not named (releases = \"owner/repo\" in the edge); the clone's own newest is v1.1".to_string()),
        "{f:#?}"
    );
}

#[test]
fn a_newer_release_the_clone_lacks_makes_a_topic_behind() {
    let w = world();
    let upstream = w.root.join("upstream");
    let ok =
        Command::new("git").args(["clone", "-q"]).arg(&w.repo).arg(&upstream).status().unwrap();
    assert!(ok.success());
    commit(&upstream, "base.txt", "1.2\n");
    git(&upstream, &["tag", "-a", "-m", "v1.2", "v1.2"]);
    std::fs::write(&w.graph, format!("{GRAPH}releases = \"{}\"\n", upstream.display())).unwrap();
    let (code, f) = w.status();
    assert_eq!(code, Some(1), "{f:#?}");
    assert!(
        of(&f, "topic-base").contains(
            &"behind: topic/a is on v1.1; the newest release is v1.2 (not in the clone yet)"
                .to_string()
        ),
        "{f:#?}"
    );
}

#[test]
fn origin_is_asked_even_when_the_clone_tracks_none_of_its_topics() {
    let w = world();
    let clone = w.root.join("acme/narrow");
    let ok = Command::new("git").args(["clone", "-q"]).arg(&w.repo).arg(&clone).status().unwrap();
    assert!(ok.success());
    git(&clone, &["branch", "-q", "topic/a", "origin/topic/a"]);
    git(&clone, &["branch", "-q", "backport/b/v1.0", "origin/backport/b/v1.0"]);
    git(&clone, &["branch", "-q", "topic/mine", "v1.1"]);
    git(&clone, &["config", "remote.origin.fetch", "+refs/heads/main:refs/remotes/origin/main"]);
    for r in ["refs/remotes/origin/topic/a", "refs/remotes/origin/backport/b/v1.0"] {
        git(&clone, &["update-ref", "-d", r]);
    }
    git(&w.repo, &["checkout", "-q", "topic/a"]);
    commit(&w.repo, "a.txt", "a, on origin only\n");
    git(&w.repo, &["checkout", "-q", "main"]);
    std::fs::write(
        &w.graph,
        "[[integration]]\nrepo = \"acme/narrow\"\ntopics = [\"topic/ITEM\", \"backport/ITEM/BASE\"]\n",
    )
    .unwrap();
    let (code, f) = w.status();
    assert_eq!(code, Some(1), "{f:#?}");
    assert_eq!(
        of(&f, "branch-origin"),
        [
            "behind: topic/a is not origin's, whose commit the clone does not have (fetch it): assemble would take the local one",
            "current: 1 topic branches are only in this clone, not on origin (not shared yet): topic/mine",
            "current: 1 topic branches are origin's",
        ]
    );
}

#[test]
fn in_a_shallow_clone_a_release_it_was_never_given_is_not_known_yet() {
    let w = world();
    let upstream = w.root.join("upstream");
    let ok =
        Command::new("git").args(["clone", "-q"]).arg(&w.repo).arg(&upstream).status().unwrap();
    assert!(ok.success());
    commit(&upstream, "base.txt", "1.2\n");
    git(&upstream, &["tag", "-a", "-m", "v1.2", "v1.2"]);
    let shallow = w.root.join("acme/shallow");
    let url = format!("file://{}", w.repo.display());
    let ok = Command::new("git")
        .args(["clone", "-q", "--depth", "1", "--no-single-branch", &url])
        .arg(&shallow)
        .status()
        .unwrap();
    assert!(ok.success());
    git(&shallow, &["branch", "-q", "topic/a", "origin/topic/a"]);
    std::fs::write(
        &w.graph,
        format!("[[integration]]\nrepo = \"acme/shallow\"\ntopics = [\"topic/ITEM\"]\nreleases = \"{}\"\n", upstream.display()),
    )
    .unwrap();
    let (_, f) = w.status();
    assert_eq!(
        of(&f, "topic-base"),
        ["not-known-yet: topic/a: the newest release, v1.2, is not in this shallow clone - whether topic/a is on it is not known yet"]
    );
}

#[test]
fn a_base_alone_as_assemble_left_it_is_current() {
    let w = world();
    let bare = "device = \"dev\"\n\n[lists.bare]\nbase = \"v1.1\"\nentries = []\n";
    let out = w.assemble_list("bare", bare);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let (code, f) = w.status();
    assert_eq!(code, Some(0), "{f:#?}");
    assert!(
        of(&f, "recipe").contains(&"current: no entries on v1.1: the base alone".to_string()),
        "{f:#?}"
    );
}

#[test]
fn a_recipe_with_no_entry_off_its_base_is_named() {
    let w = world();
    let base_sha = git(&w.repo, &["rev-parse", "v1.0^{commit}"]);
    let message = format!(
        "rhizoid assemble: dev/bare onto v1.0\n\nlist=bare\nbase=v1.0\nbase_sha={}\nn=1\n",
        base_sha.trim()
    );
    git(&w.repo, &["tag", "-a", "-m", &message, "int/dev/bare/v1.0/1", "topic/a"]);
    let (_, f) = w.status();
    let wanted = "moved-by-hand: int/dev/bare/v1.0/1's recipe names no entry and it is not at its base: not as rhizoid assemble writes one";
    assert!(of(&f, "recipe").contains(&wanted.to_string()), "{f:#?}");
}

#[test]
fn a_known_good_entry_is_read_back_against_its_tested_commit_not_the_tip() {
    let w = world();
    let tested = git(&w.repo, &["rev-parse", "topic/a"]).trim().to_string();
    let known_good = LISTS.replacen(
        "state = \"trying\"",
        &format!("state = \"known-good\"\ntest_run = \"r1\"\ntested_commit = \"{tested}\""),
        1,
    );
    let out = w.assemble_list("two", &known_good);
    assert_eq!(out.status.code(), Some(0), "{out:?}");

    git(&w.repo, &["checkout", "-q", "topic/a"]);
    commit(&w.repo, "a.txt", "a, moved on\n");
    git(&w.repo, &["checkout", "-q", "main"]);
    let (_, f) = w.status();
    assert_eq!(
        of(&f, "recipe"),
        ["current: 2 entries on v1.1; every branch is where the tag took it, or past its tested commit"]
    );

    git(&w.repo, &["branch", "-q", "-f", "topic/a", "v1.1"]);
    let (_, f) = w.status();
    assert_eq!(
        of(&f, "recipe"),
        ["behind: topic/a no longer holds its tested commit since it was assembled: assemble again"]
    );
}

/// A tag made before assemble merged the tested commit: its recipe holds the branch tip it took instead.
#[test]
fn a_tag_that_took_a_known_good_branch_past_its_test_says_so() {
    let w = world();
    let tip = git(&w.repo, &["rev-parse", "topic/a"]).trim().to_string();
    let tested = git(&w.repo, &["rev-parse", "v1.1^{commit}"]).trim().to_string();
    let message = format!(
        "rhizoid assemble: dev/old onto v1.1\n\nname=dev\nlist=old\nbase=v1.1\nn=1\nentry.1.branch=topic/a\nentry.1.sha={tip}\nentry.1.state=known-good\nentry.1.tested_commit={tested}\n"
    );
    git(&w.repo, &["tag", "-a", "-m", &message, "int/dev/old/v1.1/1", "topic/a"]);
    let (_, f) = w.status();
    let said = format!(
        "behind: topic/a went in at {tip}, not at its tested commit {tested}: assemble again"
    );
    assert!(of(&f, "recipe").contains(&said), "{f:#?}");

    // the branch put back to what was tested holds it: only the tag is at fault
    git(&w.repo, &["branch", "-q", "-f", "topic/a", &tested]);
    let (_, f) = w.status();
    assert!(of(&f, "recipe").contains(&said), "{f:#?}");
}

/// A recipe of v0.1.1 names the tested commit as the list did, often by a prefix.
#[test]
fn a_recipe_naming_the_tested_commit_by_a_prefix_is_that_commit() {
    let w = world();
    let tip = git(&w.repo, &["rev-parse", "topic/a"]).trim().to_string();
    let message = format!(
        "rhizoid assemble: dev/old onto v1.1\n\nname=dev\nlist=old\nbase=v1.1\nn=1\nentry.1.branch=topic/a\nentry.1.sha={tip}\nentry.1.state=known-good\nentry.1.tested_commit={}\n",
        &tip[..12]
    );
    git(&w.repo, &["tag", "-a", "-m", &message, "int/dev/old/v1.1/1", "topic/a"]);
    let (_, f) = w.status();
    let said = "current: 1 entries on v1.1; every branch is where the tag took it".to_string();
    assert!(of(&f, "recipe").contains(&said), "{f:#?}");
}

#[test]
fn a_listed_branch_or_tag_only_this_clone_holds_is_local_only_until_pushed() {
    let w = world();
    let origin = w.root.join("origin.git");
    git(&w.root, &["init", "-q", "--bare", origin.to_str().unwrap()]);
    git(&w.repo, &["remote", "add", "origin", &format!("file://{}", origin.display())]);
    git(&w.repo, &["push", "-q", "origin", "main"]);

    let (code, findings) = w.status();
    assert_eq!(code, Some(1), "nobody else can assemble the list: {findings:?}");
    let branches = of(&findings, "branch-origin");
    for name in ["topic/a", "backport/b/v1.0"] {
        let line =
            branches.iter().find(|l| l.contains(name)).unwrap_or_else(|| panic!("{branches:?}"));
        assert!(line.starts_with("local-only: "), "{line}");
        assert!(
            line.contains(&format!("git -C {} push origin refs/heads/{name}", w.repo.display())),
            "{line}"
        );
    }
    assert!(!branches.iter().any(|l| l.contains("not shared yet")), "{branches:?}");
    let tags = of(&findings, "tag-origin");
    assert!(
        tags.iter().any(|l| l.starts_with("local-only: ")
            && l.contains(&format!(
                "git -C {} push origin refs/tags/int/dev/two/v1.1/1",
                w.repo.display()
            ))),
        "{tags:?}"
    );
    assert!(!tags.iter().any(|l| l.contains("refs/tags/v1.1")), "upstream's release: {tags:?}");
    // the command said is the one that shares it
    let line = &tags[0];
    let command = line.split("push it: ").nth(1).unwrap();
    assert!(Command::new("sh").args(["-c", command]).status().unwrap().success(), "{command}");

    let out = w.push_list();
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let (code, findings) = w.status();
    assert_eq!(code, Some(0), "{findings:?}");
    for check in ["branch-origin", "tag-origin"] {
        let lines = of(&findings, check);
        assert!(
            !lines.is_empty() && lines.iter().all(|l| l.starts_with("current: ")),
            "{check}: {lines:?}"
        );
    }

    // origin's moves off the clone's: said with both shas
    git(&origin, &["update-ref", "refs/tags/int/dev/two/v1.1/1", "refs/heads/main"]);
    let (_, findings) = w.status();
    let tags = of(&findings, "tag-origin");
    let ours = git(&w.repo, &["rev-parse", "refs/tags/int/dev/two/v1.1/1"]);
    let theirs = git(&w.repo, &["rev-parse", "main"]);
    assert!(
        tags.iter().any(|l| l.starts_with("moved-by-hand: ")
            && l.contains(ours.trim())
            && l.contains(theirs.trim())),
        "{tags:?}"
    );
}

/// A bare origin holding `main` alone.
fn bare_origin(w: &World) -> PathBuf {
    let origin = w.root.join("origin.git");
    git(&w.root, &["init", "-q", "--bare", origin.to_str().unwrap()]);
    git(&w.repo, &["remote", "add", "origin", &format!("file://{}", origin.display())]);
    git(&w.repo, &["push", "-q", "origin", "main"]);
    origin
}

#[test]
fn the_push_command_quotes_a_branch_a_shell_would_read() {
    let w = world();
    bare_origin(&w);
    let odd = "topic/b$(id)";
    git(&w.repo, &["branch", "-q", odd, "topic/a"]);
    let lists = LISTS.replace("backport/b/v1.0", odd);
    assert_eq!(w.assemble_list("two", &lists).status.code(), Some(0));
    let (_, findings) = w.status();
    let branches = of(&findings, "branch-origin");
    assert!(
        branches.iter().any(|l| l.ends_with(&format!("push origin 'refs/heads/{odd}'"))),
        "{branches:?}"
    );
}

#[test]
fn a_listed_tag_origin_holds_as_another_object_is_not_current() {
    let w = world();
    bare_origin(&w);
    assert_eq!(w.push_list().status.code(), Some(0));
    // the same commit under another tag object, as another clone's assemble would write it
    git(&w.repo, &["tag", "-f", "-a", "-m", "another", "other", "int/dev/two/v1.1/1^{commit}"]);
    git(&w.repo, &["push", "-q", "-f", "origin", "other:refs/tags/int/dev/two/v1.1/1"]);
    let (_, findings) = w.status();
    let tags = of(&findings, "tag-origin");
    assert!(tags.iter().any(|l| l.starts_with("moved-by-hand: ")), "{tags:?}");

    // with --fetch the tag git refused to clobber is said once
    let out = Command::new(bin())
        .args(["status", "--json", "--fetch", "--graph"])
        .arg(&w.graph)
        .arg("--root")
        .arg(&w.root)
        .output()
        .unwrap();
    let f: Vec<serde_json::Value> =
        serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {out:?}"));
    let moved: Vec<String> =
        of(&f, "tag-origin").into_iter().filter(|l| l.starts_with("moved-by-hand: ")).collect();
    assert_eq!(moved.len(), 1, "{moved:?}");
}

impl World {
    fn push_list(&self) -> Output {
        Command::new(bin())
            .args(["assemble", "two", "--push", "--lists"])
            .arg(self.root.join("topics.toml"))
            .arg("--repo")
            .arg(&self.repo)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .output()
            .unwrap()
    }
}
