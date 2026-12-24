//! `rhizoid follow`, the slice format's conformance (docs/slice.md names each rule and the test here that proves it).
//! Each test builds a source and a base on disk, follows, and compares what was said, what was complained, how it
//! ended and the whole tree left with what is written in the test. The expectations were taken from
//! ideal-knowledge-base's `bin/follow.sh` 0.46.6, which rhizoid stood in for byte for byte, and are frozen: where
//! rhizoid refuses what that shell let through, the test says so. Only local git: no network, no other clone.

mod calls;
mod edges;
mod folder;
mod generic;
mod laid;
mod marked;
mod own;
mod pin;
mod places;
mod refused;
mod remove;
mod spec;

use std::collections::BTreeMap;
use std::ffi::OsStr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

/// A file's content that says: this release deletes it.
pub const DELETED: &str = "\u{0}deleted";

/// What a follower is given beside its repository, that nothing may touch.
pub const OUTSIDE: &[(&str, &str)] =
    &[("victim", "keep\n"), ("q.sql", "keep\n"), ("new", "keep\n")];

/// A source repository `src` and a follower `repo`, in a folder of their own that goes when the test ends.
pub struct World {
    root: PathBuf,
    pub src: PathBuf,
    pub repo: PathBuf,
}

/// What one run said and how it ended, the follower's folder written `BASE` and the source's `SOURCE`.
#[derive(Debug)]
pub struct Ran {
    code: Option<i32>,
    said: String,
    complained: String,
}

impl Ran {
    #[track_caller]
    pub fn ended(&self, code: i32, said: &str, complained: &str) {
        assert_eq!(
            (self.said.as_str(), self.complained.as_str(), self.code),
            (said, complained, Some(code))
        );
    }
}

impl World {
    /// Each release its files, committed and tagged vVERSION; `origin` the source's remote; `base` the follower's files.
    pub fn new(
        origin: Option<&str>,
        releases: &[(&str, &[(&str, &str)])],
        base: &[(&str, &str)],
    ) -> Self {
        static MADE: AtomicUsize = AtomicUsize::new(0);
        let root = std::env::temp_dir().join(format!(
            "rhizoid-follow-{}-{}",
            std::process::id(),
            MADE.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        let root = std::fs::canonicalize(root).unwrap();
        // made first, so that the folder goes even when what follows panics
        let world = Self { src: root.join("src"), repo: root.join("repo"), root };
        let Self { src, repo, .. } = &world;
        std::fs::create_dir_all(src).unwrap();
        std::fs::create_dir_all(repo).unwrap();
        git(src, &["init", "-q", "-b", "main"]);
        for (version, files) in releases {
            write(src, files);
            git(src, &["add", "-A"]);
            git(src, &["commit", "-q", "--allow-empty", "-m", version]);
            git(src, &["tag", &format!("v{version}")]);
        }
        if let Some(url) = origin {
            git(src, &["remote", "add", "origin", url]);
        }
        write(repo, base);
        world
    }

    /// A symlink in the follower.
    pub fn link(&self, path: &str, to: &str) {
        let link = self.repo.join(path);
        std::fs::create_dir_all(link.parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(to, link).unwrap();
    }

    /// Files beside the follower, in `../`.
    pub fn beside(&self, files: &[(&str, &str)]) {
        write(&self.root, files);
    }

    /// The `outside` folder beside the follower, which [`World::outside_untouched`] reads back.
    pub fn with_outside(&self) {
        write(&self.root.join("outside"), OUTSIDE);
    }

    #[track_caller]
    pub fn outside_untouched(&self) {
        assert_eq!(tree(&self.root.join("outside")), owned(OUTSIDE), "outside the repository");
    }

    pub fn follow(&self, version: &str) -> Ran {
        let (src, repo) = (self.src.as_os_str(), self.repo.as_os_str());
        self.run(&["follow".as_ref(), "--source".as_ref(), src, repo, version.as_ref()])
    }

    /// `rhizoid` with these arguments.
    pub fn run(&self, args: &[&OsStr]) -> Ran {
        let out = Command::new(env!("CARGO_BIN_EXE_rhizoid")).args(args).output().unwrap();
        let named = |bytes: &[u8]| {
            String::from_utf8_lossy(bytes)
                .replace(&self.repo.display().to_string(), "BASE")
                .replace(&self.src.display().to_string(), "SOURCE")
        };
        Ran { code: out.status.code(), said: named(&out.stdout), complained: named(&out.stderr) }
    }

    /// The follower's every file, a symlink by where it points.
    pub fn tree(&self) -> BTreeMap<String, String> {
        tree(&self.repo)
    }

    /// The follower holds exactly these files.
    #[track_caller]
    pub fn holds(&self, files: &[(&str, &str)]) {
        assert_eq!(self.tree(), owned(files));
    }
}

impl Drop for World {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.root);
    }
}

/// The pin follow makes where none was: its words, the source's name and the release.
pub fn made_pin(source: &str, version: &str) -> String {
    format!(
        "# This base follows {source} at the release named here: the files its generic list names, and the part of\n\
         # AGENTS.md and tables.toml between its marker lines. The pin job (ideal-knowledge-base bin/update-pins.sh) moves it;\n\
         # own names the files this base keeps as its own; source is where the job finds its releases.\n\
         source = \"{source}\"\nversion = \"{version}\"\nown = []\n"
    )
}

fn owned(files: &[(&str, &str)]) -> BTreeMap<String, String> {
    files.iter().map(|(p, t)| (p.to_string(), t.to_string())).collect()
}

fn git(dir: &Path, args: &[&str]) {
    let out = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@localhost",
            "-c",
            "commit.gpgSign=false",
            "-c",
            "tag.gpgSign=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(out.status.success(), "git {args:?}: {}", String::from_utf8_lossy(&out.stderr));
}

fn write(root: &Path, files: &[(&str, &str)]) {
    for (path, text) in files {
        let p = root.join(path);
        if *text == DELETED {
            let _ = std::fs::remove_file(&p);
            continue;
        }
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, text).unwrap();
    }
}

/// Every file under `dir`, by path; a symlink by where it points, never followed; an empty folder as `NAME/`.
fn tree(dir: &Path) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    let mut stack = vec![dir.to_path_buf()];
    while let Some(d) = stack.pop() {
        if d != dir && std::fs::read_dir(&d).unwrap().next().is_none() {
            let name = d.strip_prefix(dir).unwrap().display();
            out.insert(format!("{name}/"), String::new());
        }
        for e in std::fs::read_dir(&d).unwrap() {
            let p = e.unwrap().path();
            let name = p.strip_prefix(dir).unwrap().display().to_string();
            let kind = std::fs::symlink_metadata(&p).unwrap().file_type();
            if kind.is_symlink() {
                let to = std::fs::read_link(&p).unwrap();
                out.insert(name, format!("-> {}", to.display()));
            } else if kind.is_dir() {
                stack.push(p);
            } else {
                out.insert(name, std::fs::read_to_string(&p).unwrap());
            }
        }
    }
    out
}
