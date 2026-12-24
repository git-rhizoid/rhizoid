//! A `[[tool]]` edge's `sha256`: the checksums pinned beside a version, moved with it in one commit, from a release
//! asset's digest or a file of the source at the tag. The shapes are surya-lab's device.toml
//! (`[procedures.surya-pack-root]`: osfact, osfact_sha256, distribution_sha256) and a script pinning a binary's sum
//! (idealkb, decision 2026-12-24-rhizoid-is-the-one-follow). A stand-in gh answers each release's assets as
//! `gh api ... --jq '.assets[]|[.name,.digest]|@tsv'` does; `sha256sum` is the other source of truth.

use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};

const IDENTITY: [(&str, &str); 4] = [
    ("GIT_AUTHOR_NAME", "t"),
    ("GIT_AUTHOR_EMAIL", "t@example.com"),
    ("GIT_COMMITTER_NAME", "t"),
    ("GIT_COMMITTER_EMAIL", "t@example.com"),
];

const DIST: [&str; 2] = ["suite = \"bookworm\"\n", "suite = \"trixie\"\n"];

const BRANCH: &str = "rhizoid/bump/osfact-0.55.0";

const PACK_EDGE: &str = "pin = \"device.toml\"\nkey = \"procedures.pack.osfact\"\nsha256 = [\n\
    { key = \"procedures.pack.osfact_sha256\", asset = \"osfact-x86_64\" },\n\
    { key = \"procedures.pack.distribution_sha256\", path = \"osfact/distribution.toml\" },\n]\n";

fn tempdir() -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "rhizoid-sha256-test-{}-{}",
        std::process::id(),
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
    ));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::canonicalize(dir).unwrap()
}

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

/// What `sha256sum` says of `text`.
fn sha256(text: &str) -> String {
    let mut child =
        Command::new("sha256sum").stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    let out = child.wait_with_output().unwrap();
    String::from_utf8_lossy(&out.stdout).split(' ').next().unwrap().to_string()
}

fn pack(version: &str, asset: &str, dist: &str) -> String {
    format!(
        "# the root\n[procedures.pack]\nosfact = \"{version}\"\nosfact_sha256 = \"{asset}\"   # the asset osfact-x86_64\ndistribution_sha256 = \"{dist}\"\n"
    )
}

/// The device.toml of release `n` (0 or 1) with its own sums.
fn packed(n: usize) -> String {
    let v = ["0.54.0", "0.55.0"][n];
    pack(v, &sha256(v), &sha256(DIST[n]))
}

struct World {
    root: PathBuf,
    lab: PathBuf,
    graph: PathBuf,
    path: String,
}

/// `acme/lab-tools` with releases 0.54.0 and 0.55.0, each with an asset, and a follower cloned from a bare origin
/// holding `files`, on a graph whose one edge is `edge`.
fn world(files: &[(&str, &str)], edge: &str) -> World {
    let root = tempdir();
    let tools = root.join("acme/lab-tools");
    repo(&tools, &[("osfact/distribution.toml", DIST[0])], &["osfact-v0.54.0"]);
    repo(&tools, &[("osfact/distribution.toml", DIST[1])], &["osfact-v0.55.0"]);
    let seed = root.join("seed");
    repo(&seed, files, &[]);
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
            "[[tool]]\nname = \"osfact\"\nsource = \"acme/lab-tools\"\ntag_prefix = \"osfact-v\"\n{edge}followers = [\"acme/lab\"]\n"
        ),
    )
    .unwrap();
    std::fs::create_dir_all(root.join("releases")).unwrap();
    let fake = root.join("fakegh");
    std::fs::create_dir_all(&fake).unwrap();
    std::fs::write(
        fake.join("gh"),
        format!(
            "#!/bin/sh\ncase \"$1 $2\" in\n\
             'api repos/acme/lab-tools/releases/tags/'*) f='{dir}'/${{2##*/}}; if [ -f \"$f\" ]; then cat \"$f\"; else echo 'gh: Not Found (HTTP 404)' >&2; exit 1; fi ;;\n\
             *) echo \"unexpected: $*\" >&2; exit 2 ;;\nesac\n",
            dir = root.join("releases").display()
        ),
    )
    .unwrap();
    assert!(Command::new("chmod").arg("+x").arg(fake.join("gh")).status().unwrap().success());
    let path = format!("{}:{}", fake.display(), std::env::var("PATH").unwrap_or_default());
    let w = World { root, lab, graph, path };
    for v in ["0.54.0", "0.55.0"] {
        w.publish(v);
    }
    w
}

fn pack_world(device: &str) -> World {
    world(&[("device.toml", device)], PACK_EDGE)
}

impl World {
    /// Release `v`'s assets as GitHub answers them: name, tab, `sha256:HEX`.
    fn publish(&self, v: &str) {
        std::fs::write(
            self.root.join(format!("releases/osfact-v{v}")),
            format!("osfact-x86_64\tsha256:{}\n", sha256(v)),
        )
        .unwrap();
    }

    fn run(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_rhizoid"))
            .args(args)
            .arg("--graph")
            .arg(&self.graph)
            .arg("--root")
            .arg(&self.root)
            .env("AGENT_WORKTREES", self.root.join("worktrees"))
            .env("PATH", &self.path)
            .envs(IDENTITY)
            .output()
            .unwrap()
    }

    /// Commit `file` in the follower's origin and fetch it.
    fn follower_has(&self, file: &str, text: &str) {
        std::fs::write(self.lab.join(file), text).unwrap();
        git(&self.lab, &["add", file]);
        git(&self.lab, &["commit", "-q", "-m", "more"]);
        git(&self.lab, &["push", "-q", "origin", "main"]);
        git(&self.lab, &["fetch", "-q"]);
    }

    /// status's pin-sha256 lines.
    fn sum_findings(&self) -> String {
        let out = self.run(&["status"]);
        let text = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(!text.is_empty(), "{out:?}");
        text.lines().filter(|l| l.contains("pin-sha256")).collect::<Vec<_>>().join("\n")
    }

    fn branches(&self) -> String {
        git(&self.lab, &["branch", "--list", "rhizoid/*"])
    }
}

fn value(out: &Output, key: &str) -> Option<String> {
    let prefix = format!("{key}=");
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find_map(|l| l.strip_prefix(&prefix).map(str::to_string))
}

#[test]
fn a_pin_and_its_checksums_at_an_older_release_list_behind_and_move_in_one_commit() {
    let w = pack_world(&packed(0));
    let list = w.run(&["bump"]);
    assert_eq!(value(&list, "pin.1.state").as_deref(), Some("behind"), "{list:?}");
    assert_eq!(value(&list, "pin.1.sha256.1.at").as_deref(), Some("procedures.pack.osfact_sha256"));
    assert_eq!(value(&list, "pin.1.sha256.1.of").as_deref(), Some("asset osfact-x86_64"));
    assert_eq!(value(&list, "pin.1.sha256.1.pinned"), Some(sha256("0.54.0")));
    assert_eq!(value(&list, "pin.1.sha256.1.latest"), Some(sha256("0.55.0")));
    assert_eq!(value(&list, "pin.1.sha256.2.latest"), Some(sha256(DIST[1])));
    assert!(w.sum_findings().starts_with("current "), "the old sums are the old release's");

    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.branch").as_deref(), Some(BRANCH), "{out:?}");
    assert_eq!(git(&w.lab, &["show", &format!("{BRANCH}:device.toml")]), packed(1).trim_end());
    assert_eq!(git(&w.lab, &["rev-list", "--count", &format!("origin/main..{BRANCH}")]), "1");
}

#[test]
fn a_pin_whose_checksums_are_the_latest_releases_is_current() {
    let w = pack_world(&packed(1));
    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("current"), "{out:?}");
    assert!(w.sum_findings().starts_with("current "), "{}", w.sum_findings());
}

#[test]
fn a_checksum_that_is_not_the_pinned_releases_is_moved_by_hand_and_never_rewritten() {
    let w = pack_world(&pack("0.55.0", &"0".repeat(64), &sha256(DIST[1])));
    let status = w.sum_findings();
    assert!(
        status.starts_with("moved-by-hand ") && status.contains("procedures.pack.osfact_sha256"),
        "{status}"
    );
    assert!(!status.contains("distribution_sha256"), "only the wrong one: {status}");
    let list = w.run(&["bump"]);
    assert_eq!(value(&list, "pin.1.state").as_deref(), Some("behind"), "{list:?}");
    let out = w.run(&["bump", "now"]);
    // a standing reason status reports: the run failed at nothing
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.1.why").unwrap().contains("procedures.pack.osfact_sha256"), "{out:?}");
    assert_eq!(w.branches(), "");
}

#[test]
fn a_release_whose_asset_is_not_published_yet_moves_nothing_until_it_is() {
    let w = pack_world(&packed(0));
    std::fs::remove_file(w.root.join("releases/osfact-v0.55.0")).unwrap();
    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    let why = value(&out, "pin.1.why").unwrap();
    assert!(why.contains("osfact-v0.55.0") && why.contains("asset osfact-x86_64"), "{why}");
    assert_eq!(w.branches(), "");

    w.publish("0.55.0");
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
}

#[test]
fn a_checksum_the_file_does_not_name_is_left_to_a_hand_saying_which() {
    let device = "[procedures.pack]\nosfact = \"0.54.0\"\n";
    let w = pack_world(device);
    let status = w.sum_findings();
    assert!(status.starts_with("moved-by-hand "), "{status}");
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert!(value(&out, "pin.1.why").unwrap().contains("procedures.pack.osfact_sha256"), "{out:?}");
}

#[test]
fn a_gh_that_cannot_answer_is_that_pins_error_and_the_other_pins_go_on() {
    let w = pack_world(&packed(0));
    let graph = std::fs::read_to_string(&w.graph).unwrap();
    let other =
        "\n[[tool]]\nname = \"plain\"\nsource = \"acme/lab-tools\"\ntag_prefix = \"osfact-v\"\n\
                 pin = \"plain.toml\"\nkey = \"v\"\nfollowers = [\"acme/lab\"]\n";
    std::fs::write(&w.graph, graph + other).unwrap();
    w.follower_has("plain.toml", "v = \"0.54.0\"\n");
    std::fs::write(w.root.join("fakegh/gh"), "#!/bin/sh\necho 'gh: HTTP 502' >&2\nexit 1\n")
        .unwrap();
    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("error"), "{out:?}");
    assert!(value(&out, "pin.1.error").unwrap().contains("HTTP 502"), "{out:?}");
    assert_eq!(value(&out, "pin.2.state").as_deref(), Some("bumped"), "{out:?}");
    let status = w.sum_findings();
    assert!(status.starts_with("behind ") && status.contains("HTTP 502"), "{status}");
}

#[test]
fn a_gh_that_fails_once_never_lets_a_wrong_sum_be_written_over() {
    let w = pack_world(&pack("0.55.0", &"0".repeat(64), &sha256(DIST[1])));
    // the first call fails, every later one answers
    let gh = w.root.join("fakegh/gh");
    let answers = std::fs::read_to_string(&gh).unwrap();
    let flaky = format!(
        "#!/bin/sh\n[ -f '{mark}' ] || {{ : > '{mark}'; echo 'gh: HTTP 502' >&2; exit 1; }}\n",
        mark = w.root.join("failed-once").display()
    );
    std::fs::write(&gh, flaky + answers.strip_prefix("#!/bin/sh\n").unwrap()).unwrap();
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("error"), "{out:?}");
    assert_eq!(w.branches(), "");
}

#[test]
fn a_line_sum_written_twice_is_moved_by_hand_and_not_moved() {
    // the shell takes the last assignment: the first alone says nothing
    let script =
        format!("VERSION=0.55.0\nSHA256={}\nSHA256={}\n", sha256("0.55.0"), "0".repeat(64));
    let edge = "pin = \"get.sh\"\nline = \"VERSION={version}\"\n\
                sha256 = [{ line = \"SHA256={sha256}\", asset = \"osfact-x86_64\" }]\n";
    let w = world(&[("get.sh", &script)], edge);
    let status = w.sum_findings();
    assert!(status.starts_with("moved-by-hand ") && status.contains("2 lines"), "{status}");
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert_eq!(w.branches(), "");
}

#[test]
fn a_path_that_is_no_regular_file_at_the_tag_fails_the_pin() {
    // a symlink's blob is its target's name, not the file a follower would hash
    let w = pack_world(&packed(0));
    let tools = w.root.join("acme/lab-tools");
    std::fs::remove_file(tools.join("osfact/distribution.toml")).unwrap();
    std::os::unix::fs::symlink("elsewhere", tools.join("osfact/distribution.toml")).unwrap();
    repo(&tools, &[("elsewhere", "x")], &["osfact-v0.56.0"]);
    w.publish("0.56.0");
    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(1), "{out:?}");
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("error"), "{out:?}");
    assert!(value(&out, "pin.1.error").unwrap().contains("osfact/distribution.toml"), "{out:?}");
    assert_eq!(w.branches(), "");
}

#[test]
fn status_says_why_a_bump_waits_when_the_newest_release_lacks_the_asset() {
    let w = pack_world(&packed(0));
    std::fs::write(
        w.root.join("releases/osfact-v0.55.0"),
        format!("osfact-renamed\tsha256:{}\n", sha256("0.55.0")),
    )
    .unwrap();
    let status = w.sum_findings();
    assert!(
        status.starts_with("behind ") && status.contains("osfact-v0.55.0 gives no sha256"),
        "{status}"
    );
}

#[test]
fn a_digest_that_is_no_sha256_is_never_written() {
    let w = pack_world(&packed(0));
    std::fs::write(w.root.join("releases/osfact-v0.55.0"), "osfact-x86_64\tsha256:\n").unwrap();
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("refused"), "{out:?}");
    assert_eq!(w.branches(), "");
}

#[test]
fn two_keys_holding_the_same_sum_both_move() {
    let edge = "pin = \"device.toml\"\nkey = \"procedures.pack.osfact\"\nsha256 = [\n\
        { key = \"procedures.pack.osfact_sha256\", path = \"osfact/distribution.toml\" },\n\
        { key = \"procedures.pack.distribution_sha256\", path = \"osfact/distribution.toml\" },\n]\n";
    let both = |v: &str, n: usize| pack(v, &sha256(DIST[n]), &sha256(DIST[n]));
    let w = world(&[("device.toml", &both("0.54.0", 0))], edge);
    let out = w.run(&["bump", "now"]);
    assert_eq!(value(&out, "pin.1.state").as_deref(), Some("bumped"), "{out:?}");
    assert_eq!(
        git(&w.lab, &["show", &format!("{BRANCH}:device.toml")]),
        both("0.55.0", 1).trim_end()
    );
}

#[test]
fn a_line_pin_moves_with_the_line_that_holds_its_binarys_checksum() {
    let script = |v: &str| format!("#!/bin/sh\nVERSION={v}\nSHA256={}\n", sha256(v));
    let edge = "pin = \"get.sh\"\nline = \"VERSION={version}\"\n\
                sha256 = [{ line = \"SHA256={sha256}\", asset = \"osfact-x86_64\" }]\n";
    let w = world(&[("get.sh", &script("0.54.0"))], edge);
    let out = w.run(&["bump", "now"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    assert_eq!(
        git(&w.lab, &["show", &format!("{BRANCH}:get.sh")]),
        script("0.55.0").trim_end(),
        "{out:?}"
    );
}
