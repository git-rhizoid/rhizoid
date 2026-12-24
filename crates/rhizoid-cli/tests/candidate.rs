//! A tag held back as a candidate: a clone made in a temporary folder, its tags made by the real
//! `rhizoid assemble`, held, released and dropped, with what `status` says of each and what `--push` shares.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@example.com"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@example.com"),
];

const PROVEN: &str = "int/dev/proven/v1/1";
const CANDIDATE: &str = "int/dev/proven/v1/2";

fn git(dir: &Path, args: &[&str]) -> String {
    let out = Command::new("git").arg("-C").arg(dir).args(args).envs(IDENTITY).output().unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
    String::from_utf8_lossy(&out.stdout).into_owned()
}

fn commit(dir: &Path, file: &str) {
    std::fs::write(dir.join(file), file).unwrap();
    git(dir, &["add", "-A"]);
    git(dir, &["commit", "-q", "-m", file]);
}

/// The list `proven` holding `branches`.
fn lists(branches: &[&str]) -> String {
    let mut text = "name = \"dev\"\n[lists.proven]\nbase = \"v1\"\nentries = []\n".to_string();
    if !branches.is_empty() {
        text = "name = \"dev\"\n[lists.proven]\nbase = \"v1\"\n".to_string();
        for b in branches {
            text.push_str(&format!(
                "[[lists.proven.entries]]\nbranch = \"{b}\"\nfor = \"x\"\nstate = \"trying\"\n"
            ));
        }
    }
    text
}

struct World {
    root: PathBuf,
    repo: PathBuf,
    origin: PathBuf,
}

/// A clone with release v1, a bare origin holding `main`, the proven tag [`PROVEN`] pushed, and `topic/c` here
/// alone, which the candidate takes.
fn world() -> World {
    let root = std::env::temp_dir().join(format!(
        "rhizoid-candidate-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&root).unwrap();
    let root = std::fs::canonicalize(root).unwrap();
    let repo = root.join("acme/linux");
    std::fs::create_dir_all(&repo).unwrap();
    git(&repo, &["init", "-q", "-b", "main"]);
    commit(&repo, "base.txt");
    git(&repo, &["tag", "-a", "-m", "v1", "v1"]);
    git(&repo, &["checkout", "-q", "-b", "topic/c", "v1"]);
    commit(&repo, "c.txt");
    git(&repo, &["checkout", "-q", "main"]);
    let origin = root.join("origin.git");
    git(&root, &["init", "-q", "--bare", origin.to_str().unwrap()]);
    git(&repo, &["remote", "add", "origin", &format!("file://{}", origin.display())]);
    git(&repo, &["push", "-q", "origin", "main", "v1"]);
    std::fs::write(
        root.join("rhizoid.graph.toml"),
        format!("[[integration]]\nrepo = \"acme/linux\"\nreleases = \"{}\"\n", repo.display()),
    )
    .unwrap();
    let w = World { root, repo, origin };
    let out = w.assemble(&[], &["--push"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    w
}

impl World {
    fn rhizoid(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_rhizoid"))
            .args(args)
            .arg("--repo")
            .arg(&self.repo)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .envs(IDENTITY)
            .output()
            .unwrap()
    }

    fn assemble(&self, branches: &[&str], more: &[&str]) -> Output {
        let file = self.root.join("topics.toml");
        std::fs::write(&file, lists(branches)).unwrap();
        let mut args = vec!["assemble", "proven", "--lists", file.to_str().unwrap()];
        args.extend(more);
        self.rhizoid(&args)
    }

    /// The candidate [`CANDIDATE`]: `proven` with `topic/c`, held from the moment it is made.
    fn candidate(&self) {
        let out = self.assemble(&["topic/c"], &["--hold", "--why", "trying the c part"]);
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        assert_eq!(value(&out, "tag").as_deref(), Some(CANDIDATE), "{out:?}");
        assert_eq!(value(&out, "held.why").as_deref(), Some("trying the c part"), "{out:?}");
    }

    /// The exit code of status and each finding as `verdict source: detail`.
    fn status(&self) -> (Option<i32>, Vec<String>) {
        let out = Command::new(env!("CARGO_BIN_EXE_rhizoid"))
            .args(["status", "--json", "--graph"])
            .arg(self.root.join("rhizoid.graph.toml"))
            .arg("--root")
            .arg(&self.root)
            .output()
            .unwrap();
        let findings: Vec<serde_json::Value> = serde_json::from_slice(&out.stdout)
            .unwrap_or_else(|e| panic!("{e}: {}", String::from_utf8_lossy(&out.stderr)));
        let lines = findings
            .iter()
            .map(|f| {
                format!(
                    "{} {}: {}",
                    f["verdict"].as_str().unwrap(),
                    f["source"].as_str().unwrap(),
                    f["detail"].as_str().unwrap()
                )
            })
            .collect();
        (out.status.code(), lines)
    }

    fn origin_refs(&self) -> BTreeMap<String, String> {
        refs(&self.origin)
    }

    fn marks(&self) -> BTreeMap<String, String> {
        refs(&self.repo).into_iter().filter(|(r, _)| r.starts_with("refs/rhizoid/")).collect()
    }
}

fn refs(dir: &Path) -> BTreeMap<String, String> {
    git(dir, &["for-each-ref", "--format=%(refname) %(objectname)"])
        .lines()
        .map(|l| {
            let (name, sha) = l.split_once(' ').unwrap();
            (name.to_string(), sha.to_string())
        })
        .collect()
}

fn value(out: &Output, key: &str) -> Option<String> {
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix(&format!("{key}=")).map(str::to_string))
}

fn about<'a>(lines: &'a [String], source: &str) -> Vec<&'a String> {
    lines.iter().filter(|l| l.split(' ').nth(1) == Some(&format!("{source}:"))).collect()
}

#[test]
fn a_held_tag_reads_held_with_since_when_and_why_and_is_no_drift() {
    let w = world();
    w.candidate();
    let (code, lines) = w.status();
    assert_eq!(code, Some(0), "{lines:#?}");
    let tag = about(&lines, CANDIDATE);
    let held = tag.iter().find(|l| l.starts_with("held ")).unwrap_or_else(|| panic!("{lines:#?}"));
    assert!(held.contains("trying the c part"), "{held}");
    assert!(held.contains(&format!("rhizoid assemble --release {CANDIDATE}")), "{held}");
    let year = git(&w.repo, &["log", "-1", "--format=%cs", "main"]);
    assert!(held.contains(&format!("since {}", year.trim())), "{held}");
    // its branch only the candidate names is held with it, and nothing says to push either
    let branch = about(&lines, "origin/topic/c");
    assert!(branch.iter().any(|l| l.starts_with("held ")), "{lines:#?}");
    assert!(!lines.iter().any(|l| l.contains("push it:")), "{lines:#?}");
    // the proven tag beside it is read as before
    assert!(lines.iter().any(|l| l.starts_with("current origin: 1 tags")), "{lines:#?}");
}

#[test]
fn a_tag_held_after_it_was_made_reads_held_and_holding_again_changes_nothing() {
    let w = world();
    let out = w.assemble(&["topic/c"], &[]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let (code, lines) = w.status();
    assert_eq!(code, Some(1), "forgotten, until it is said held: {lines:#?}");
    let hold = ["assemble", "--hold", "--tag", CANDIDATE, "--why", "on the phone"];
    let out = w.rhizoid(&hold);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let first = w.marks();
    assert_eq!(first.len(), 1, "{first:?}");
    assert_eq!(w.rhizoid(&hold).status.code(), Some(0));
    assert_eq!(w.marks(), first, "the same hold again writes nothing");
    let (code, lines) = w.status();
    assert_eq!(code, Some(0), "{lines:#?}");
    assert!(about(&lines, CANDIDATE).iter().any(|l| l.starts_with("held ")), "{lines:#?}");
}

#[test]
fn push_refuses_a_held_tag_and_pushes_nothing_of_its_list() {
    let w = world();
    w.candidate();
    let before = w.origin_refs();
    let out = w.assemble(&["topic/c"], &["--push"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "push").as_deref(), Some("refused"), "{out:?}");
    let finding = value(&out, "push.finding").unwrap();
    assert!(finding.contains("trying the c part"), "{finding}");
    assert!(finding.contains("--release"), "{finding}");
    assert_eq!(w.origin_refs(), before, "neither the tag nor its branch left the clone");
}

#[test]
fn after_release_push_shares_it_and_status_reads_current_keeping_why() {
    let w = world();
    w.candidate();
    let out = w.rhizoid(&["assemble", "--release", CANDIDATE, "--why", "passed run 42"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "released").as_deref(), Some(CANDIDATE), "{out:?}");
    let out = w.assemble(&["topic/c"], &["--push"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(w.origin_refs().contains_key(&format!("refs/tags/{CANDIDATE}")));
    let (code, lines) = w.status();
    assert_eq!(code, Some(0), "{lines:#?}");
    assert!(!lines.iter().any(|l| l.starts_with("held ") || l.starts_with("local-only ")));
    let tag = about(&lines, CANDIDATE);
    assert!(
        tag.iter().any(|l| l.starts_with("current ")
            && l.contains("trying the c part")
            && l.contains("passed run 42")),
        "{lines:#?}"
    );
}

#[test]
fn a_held_tag_origin_already_has_is_said_and_cannot_be_held() {
    let w = world();
    let out = w.rhizoid(&["assemble", "--hold", "--tag", PROVEN, "--why", "late"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(w.marks().is_empty());
    w.candidate();
    // a plain git push, past rhizoid
    git(&w.repo, &["push", "-q", "origin", &format!("refs/tags/{CANDIDATE}")]);
    let (code, lines) = w.status();
    assert_eq!(code, Some(1), "{lines:#?}");
    assert!(about(&lines, CANDIDATE).iter().any(|l| l.starts_with("moved-by-hand ")), "{lines:#?}");
}

#[test]
fn drop_removes_a_held_candidate_and_leaves_nothing_behind() {
    let w = world();
    w.candidate();
    let out = w.rhizoid(&["assemble", "--drop", CANDIDATE]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert!(w.marks().is_empty());
    assert_eq!(git(&w.repo, &["tag", "-l", "int/*"]).trim(), PROVEN);
    assert!(!git(&w.repo, &["worktree", "list"]).contains("int-dev-proven-v1-2"));
    let (_, lines) = w.status();
    assert!(!lines.iter().any(|l| l.starts_with("held ") || l.contains(CANDIDATE)), "{lines:#?}");
    // the number is free again, and the next tag of it starts unheld
    let out = w.assemble(&["topic/c"], &[]);
    assert_eq!(value(&out, "tag").as_deref(), Some(CANDIDATE), "{out:?}");
    assert_eq!(value(&out, "held.why"), None, "{out:?}");
}

#[test]
fn a_tag_deleted_by_hand_takes_no_hold_to_the_next_and_the_next_assemble_clears_the_mark() {
    let w = world();
    w.candidate();
    git(&w.repo, &["tag", "-d", CANDIDATE]);
    let (_, lines) = w.status();
    assert!(!lines.iter().any(|l| l.starts_with("held ")), "{lines:#?}");
    let out = w.assemble(&["topic/c"], &[]);
    assert_eq!(value(&out, "held.why"), None, "{out:?}");
    assert!(w.marks().is_empty(), "{:?}", w.marks());
}

#[test]
fn a_hold_that_cannot_be_made_makes_no_tag() {
    let w = world();
    for why in ["   ", "two\nlines"] {
        let out = w.assemble(&["topic/c"], &["--hold", "--why", why]);
        assert_eq!(out.status.code(), Some(2), "{out:?}");
    }
    // the number is taken on origin, as another clone's run would take it
    git(&w.origin, &["update-ref", &format!("refs/tags/{CANDIDATE}"), "refs/heads/main"]);
    let out = w.assemble(&["topic/c"], &["--hold", "--why", "x"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(git(&w.repo, &["tag", "-l", "int/*"]).trim(), PROVEN);
    assert!(!git(&w.repo, &["worktree", "list"]).contains("int-dev-proven-v1-2"));
}

#[test]
fn another_clones_tag_of_the_same_name_is_not_ours_pushed() {
    let w = world();
    assert_eq!(w.assemble(&["topic/c"], &[]).status.code(), Some(0));
    git(&w.origin, &["update-ref", &format!("refs/tags/{CANDIDATE}"), "refs/heads/main"]);
    let out = w.rhizoid(&["assemble", "--hold", "--tag", CANDIDATE, "--why", "x"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    let (code, lines) = w.status();
    assert_eq!(code, Some(1), "{lines:#?}");
    let tag = about(&lines, CANDIDATE);
    assert!(tag.iter().any(|l| l.contains("another tag")), "{lines:#?}");
    assert!(!tag.iter().any(|l| l.contains("pushed past rhizoid")), "{lines:#?}");
    let out = w.rhizoid(&["assemble", "--drop", CANDIDATE]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
}

#[test]
fn what_a_verb_on_a_tag_would_ignore_is_refused() {
    let w = world();
    w.candidate();
    let release = ["assemble", "--release", CANDIDATE];
    for more in [vec!["--push"], vec!["--json"], vec!["proven"], vec!["--force"]] {
        let out = w.rhizoid(&[&release[..], &more[..]].concat());
        assert_eq!(out.status.code(), Some(2), "{more:?}: {out:?}");
    }
    let hold = ["assemble", "--hold", "--tag", CANDIDATE, "--why", "x", "--push"];
    assert_eq!(w.rhizoid(&hold).status.code(), Some(2));
    assert!(about(&w.status().1, CANDIDATE).iter().any(|l| l.starts_with("held ")));
}

#[test]
fn a_reason_given_after_the_release_is_kept_and_another_one_refused() {
    let w = world();
    w.candidate();
    let release = |why: &[&str]| w.rhizoid(&[&["assemble", "--release", CANDIDATE], why].concat());
    assert_eq!(release(&[]).status.code(), Some(0));
    let out = release(&["--why", "run 7"]);
    assert_eq!(value(&out, "released_why").as_deref(), Some("run 7"), "{out:?}");
    assert_eq!(release(&["--why", "run 7"]).status.code(), Some(0));
    assert_eq!(release(&["--why", "run 8"]).status.code(), Some(2));
}

#[test]
fn what_is_built_on_a_held_tag_or_is_the_same_tree_is_not_pushed() {
    let w = world();
    w.candidate();
    let before = w.origin_refs();
    // the same commits under another number: only what the entry is for differs
    let file = w.root.join("topics.toml");
    std::fs::write(&file, lists(&["topic/c"]).replace("for = \"x\"", "for = \"y\"")).unwrap();
    let out = w.rhizoid(&["assemble", "proven", "--push", "--lists", file.to_str().unwrap()]);
    assert_eq!(value(&out, "push").as_deref(), Some("refused"), "{out:?}");
    // a list whose base is the held tag, which a tag template without `/` allows
    let text = format!(
        "tag = \"{{list}}-{{n}}\"\n[lists.cand]\nbase = \"v1\"\n{entry}[lists.on]\nbase = \"cand-1\"\nentries = []\n",
        entry = "[[lists.cand.entries]]\nbranch = \"topic/c\"\nfor = \"x\"\nstate = \"trying\"\n"
    );
    std::fs::write(&file, text).unwrap();
    let run = |args: &[&str]| {
        let mut all = vec!["assemble", args[0], "--lists", file.to_str().unwrap()];
        all.extend(&args[1..]);
        w.rhizoid(&all)
    };
    assert_eq!(run(&["cand", "--hold", "--why", "x"]).status.code(), Some(0));
    let out = run(&["on", "--push"]);
    assert_eq!(value(&out, "push").as_deref(), Some("refused"), "{out:?}");
    assert_eq!(w.origin_refs(), before);
    let (_, lines) = w.status();
    assert!(!lines.iter().any(|l| l.contains("push origin refs/tags/on-1")), "{lines:#?}");
}

#[test]
fn a_held_candidates_branch_ahead_of_origin_is_held_too() {
    let w = world();
    git(&w.repo, &["push", "-q", "origin", "topic/c"]);
    git(&w.repo, &["checkout", "-q", "topic/c"]);
    commit(&w.repo, "more.txt");
    git(&w.repo, &["checkout", "-q", "main"]);
    let graph = w.root.join("rhizoid.graph.toml");
    let text = std::fs::read_to_string(&graph).unwrap();
    std::fs::write(&graph, format!("{text}topics = [\"topic/ITEM\"]\n")).unwrap();
    w.candidate();
    let (_, lines) = w.status();
    let branch = about(&lines, "origin/topic/c");
    assert!(branch.iter().any(|l| l.starts_with("held ")), "{lines:#?}");
    assert!(!branch.iter().any(|l| l.starts_with("moved-by-hand ")), "{lines:#?}");
}

#[test]
fn a_held_candidates_branch_ahead_is_held_without_topics_and_a_late_reason_keeps_the_release_time()
{
    let w = world();
    git(&w.repo, &["push", "-q", "origin", "topic/c"]);
    git(&w.repo, &["checkout", "-q", "topic/c"]);
    commit(&w.repo, "more.txt");
    git(&w.repo, &["checkout", "-q", "main"]);
    w.candidate();
    let (code, lines) = w.status();
    assert_eq!(code, Some(0), "{lines:#?}");
    assert!(about(&lines, "origin/topic/c").iter().any(|l| l.starts_with("held ")), "{lines:#?}");
    let release = |why: &[&str]| w.rhizoid(&[&["assemble", "--release", CANDIDATE], why].concat());
    let at = value(&release(&[]), "released_at").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(1100));
    let out = release(&["--why", "run 7"]);
    assert_eq!(value(&out, "released_at"), Some(at), "{out:?}");
}

#[test]
fn drop_and_release_are_for_held_tags_only_and_hold_needs_why() {
    let w = world();
    for args in [
        vec!["assemble", "--drop", PROVEN],
        vec!["assemble", "--release", PROVEN],
        vec!["assemble", "--hold", "--tag", PROVEN],
        vec!["assemble", "--hold", "--tag", "int/nope", "--why", "x"],
    ] {
        let out = w.rhizoid(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}: {out:?}");
    }
    let out = w.assemble(&["topic/c"], &["--hold", "--why", "x", "--push"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert_eq!(git(&w.repo, &["tag", "-l", "int/*"]).trim(), PROVEN);
}
