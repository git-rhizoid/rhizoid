//! The place of each file follow writes or deletes, as follow.sh checks it since idealkb 0.46.6, before anything is
//! laid: nothing leaves the repository through a symlink the follower already has. Its two complaints are the
//! shell's; rhizoid also refuses what the shell's check lets through (tests/follow_agrees.rs names each).

use crate::ports::PortError;
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

/// The repository nothing may be written outside of.
pub(super) struct Repository {
    /// Its folder with every symlink resolved (`cd -P && pwd -P`).
    real: PathBuf,
    /// Its git folder, resolved too: `.git` may itself be a link to a folder of another name.
    git: Option<PathBuf>,
}

impl Repository {
    pub(super) fn at(root: &Path) -> Result<Self, PortError> {
        let real = std::fs::canonicalize(root).map_err(|e| io(&e, root))?;
        Ok(Self { real, git: git_folder(root) })
    }

    /// Why the file `f` of the folder `folder` may not be written or deleted, if it may not: in follow.sh's words
    /// after the name. The nearest folder that is there is resolved, and the file itself may be no symlink.
    pub(super) fn refuses(&self, folder: &Path, f: &str) -> Result<Option<String>, PortError> {
        // the shell's "$1/$2", not `join`: what `f` ends with stays
        let file = [folder.as_os_str().as_bytes(), b"/", f.as_bytes()].concat();
        let mut dir = dirname(&file);
        while !path(dir).is_dir() {
            // the shell's check goes past a symlink that leads nowhere; laying a file listed before it may make it
            // lead somewhere, anywhere
            if is_link(path(dir)) && !path(dir).exists() {
                return Ok(refusal(f, "would be laid through a dangling symlink"));
            }
            dir = dirname(dir);
        }
        let real = std::fs::canonicalize(path(dir)).map_err(|e| io(&e, path(dir)))?;
        let Ok(inside) = real.strip_prefix(&self.real) else {
            return Ok(refusal(f, "would be laid outside the repository through a symlink"));
        };
        let in_git = self.git.as_ref().is_some_and(|git| real.starts_with(git));
        if in_git || inside.components().any(|c| c.as_os_str() == ".git") {
            return Ok(refusal(f, "would be laid inside .git"));
        }
        // the shell asks `-L` of the name as it is: one ending in `/` it follows
        if is_link(path(&file)) || is_link(path(without_trailing_slash(&file))) {
            return Ok(refusal(f, "is a symlink in this base"));
        }
        Ok(None)
    }
}

/// Where the git folder of the repository `root` really is, if anywhere: `.git`, or the folder a `.git` file names
/// on its `gitdir: ` line.
fn git_folder(root: &Path) -> Option<PathBuf> {
    let git = root.join(".git");
    let named = std::fs::read(&git).ok().and_then(|text| {
        let line = text.strip_prefix(b"gitdir: ")?.split(|c| *c == b'\n' || *c == b'\r').next()?;
        Some(root.join(path(line)))
    });
    std::fs::canonicalize(named.unwrap_or(git)).ok()
}

fn refusal(f: &str, why: &str) -> Option<String> {
    Some(format!("'{f}' {why}"))
}

fn path(bytes: &[u8]) -> &Path {
    Path::new(OsStr::from_bytes(bytes))
}

fn is_link(p: &Path) -> bool {
    std::fs::symlink_metadata(p).is_ok_and(|m| m.file_type().is_symlink())
}

fn io(e: &std::io::Error, p: &Path) -> PortError {
    PortError(format!("{}: {e}", p.display()))
}

/// An absolute path's folder as `dirname` gives it: by its text, a last `.` a name like any other (`Path::parent`
/// drops it).
fn dirname(p: &[u8]) -> &[u8] {
    let p = trim_slashes(p);
    let kept = p.iter().rposition(|c| *c == b'/').unwrap_or(0);
    let dir = trim_slashes(&p[..kept]);
    if dir.is_empty() {
        b"/"
    } else {
        dir
    }
}

fn trim_slashes(p: &[u8]) -> &[u8] {
    &p[..p.len() - p.iter().rev().take_while(|c| **c == b'/').count()]
}

/// A name without what only says "the folder of that name": trailing `/` and `/.`.
fn without_trailing_slash(mut p: &[u8]) -> &[u8] {
    loop {
        let shorter = trim_slashes(p);
        let shorter = shorter.strip_suffix(b"/.").unwrap_or(shorter);
        if shorter.len() == p.len() {
            return p;
        }
        p = shorter;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_folder_is_named_as_dirname_names_it() {
        for (p, dir) in
            [("/a/b", "/a"), ("/a/b/", "/a"), ("/a/b/.", "/a/b"), ("/a//b", "/a"), ("/a", "/")]
        {
            assert_eq!(dirname(p.as_bytes()), dir.as_bytes(), "{p}");
        }
        assert_eq!(without_trailing_slash(b"/a/b/./"), b"/a/b");
    }
}
