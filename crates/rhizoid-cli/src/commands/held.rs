//! What GitHub holds of a pin's bumps: the follower's open pull requests, asked and changed through gh. A failed
//! bump's record is in its pull request's body ([`rhizoid_core::held`]), so a round reads there what an earlier one
//! saw, and a pull request whose pin has landed is closed. One a hand committed to is the hand's: never closed.

use crate::git_cli::{git_in, GitCli};
use rhizoid_core::held::{self, Mark};
use rhizoid_core::pins::Pin;
use rhizoid_core::GitPort;
use std::path::Path;
use std::process::{Command, Stdio};

/// An open pull request of the follower.
#[derive(serde::Deserialize)]
pub struct Open {
    number: u64,
    #[serde(rename = "headRefName")]
    head: String,
    /// The commit its branch is at on GitHub.
    #[serde(rename = "headRefOid", default)]
    pub tip: String,
    /// Its address.
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    body: String,
    /// Its title.
    #[serde(default)]
    pub title: String,
    /// A draft cannot be merged until it is made ready.
    #[serde(rename = "isDraft", default)]
    pub draft: bool,
}

impl Open {
    /// What rhizoid recorded on it, when its branch is still at the commit the record is of.
    pub fn mark(&self) -> Option<Mark> {
        held::read(&self.body).filter(|m| m.tip == self.tip)
    }

    /// Its branch moved past the commit rhizoid recorded: a hand is working there.
    fn taken_up(&self) -> bool {
        held::read(&self.body).is_some_and(|m| m.tip != self.tip)
    }
}

/// The open pull requests of one pin's bumps in one follower's clone.
pub struct Bumps {
    open: Vec<Open>,
}

impl Bumps {
    /// Ask GitHub: the open pull requests whose branch is this pin's bump to any release.
    pub fn of(clone: &Path, pin: &Pin) -> Result<Self, String> {
        let fields = "number,headRefName,headRefOid,url,body,title,isDraft";
        let said =
            gh(clone, &["pr", "list", "--state", "open", "--limit", "200", "--json", fields])?;
        let mut open: Vec<Open> =
            serde_json::from_str(&said).map_err(|e| format!("gh pr list said no JSON: {e}"))?;
        open.retain(|o| is_bump_of(&o.head, pin));
        Ok(Self { open })
    }

    /// The one on `branch`.
    pub fn on(&self, branch: &str) -> Option<&Open> {
        self.open.iter().find(|o| o.head == branch)
    }

    /// Whether any of them records a failure for the same reason.
    pub fn failed_alike(&self, reason: &str) -> bool {
        self.open
            .iter()
            .any(|o| held::read(&o.body).is_some_and(|m| held::same_reason(&m.reason, reason)))
    }

    /// Close each but the one on `keep` and those a hand took up, with `comment`: the ones closed, and why one could
    /// not be.
    pub fn close(
        &self,
        clone: &Path,
        keep: Option<&str>,
        comment: &str,
    ) -> (Vec<String>, Option<String>) {
        let mut closed = Vec::new();
        let ours = |o: &&Open| Some(o.head.as_str()) != keep && !o.taken_up();
        for o in self.open.iter().filter(ours) {
            let number = o.number.to_string();
            if let Err(e) = gh(clone, &["pr", "close", &number, "--comment", comment]) {
                return (closed, Some(e));
            }
            closed.push(format!("#{number}"));
        }
        (closed, None)
    }
}

/// Write this failure into the body of the pull request at `url`, read from it first: nothing of it is lost.
pub fn record(clone: &Path, url: &str, mark: &Mark) -> Result<(), String> {
    let said = gh(clone, &["pr", "view", url, "--json", "body"])?;
    let body = serde_json::from_str::<serde_json::Value>(&said)
        .ok()
        .and_then(|v| v["body"].as_str().map(str::to_string))
        .ok_or_else(|| format!("gh pr view {url} said no body"))?;
    gh(clone, &["pr", "edit", url, "--body", &held::write(&body, mark)]).map(drop)
}

/// Drop the clone's copy of a recorded bump's branch: `origin`'s is the record, and what `land` rebased here would
/// read as a hand's work.
pub fn forget(clone: &Path, branch: &str) -> Result<(), String> {
    let git = GitCli::new(clone);
    let local = git.commit(&format!("refs/heads/{branch}")).map_err(|e| e.to_string())?.is_some();
    if local {
        git.delete_branch(branch).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Make the pull request at `url` a draft again: its branch now holds a bump whose gate failed.
pub fn draft(clone: &Path, url: &str) -> Result<(), String> {
    gh(clone, &["pr", "ready", url, "--undo"]).map(drop)
}

/// The commit the record of this run's bump of `branch` is of: the one rhizoid pushed, or the branch as `land` left
/// and pushed it, when GitHub holds just that. A commit only GitHub holds is someone's, never taken for rhizoid's.
pub fn recorded_tip(
    clone: &Path,
    bumps: &Bumps,
    branch: &str,
    pushed: &str,
) -> Result<String, String> {
    let local =
        GitCli::new(clone).commit(&format!("refs/heads/{branch}")).map_err(|e| e.to_string())?;
    let landed_push = local.filter(|l| bumps.on(branch).is_some_and(|o| &o.tip == l));
    Ok(landed_push.unwrap_or_else(|| pushed.to_string()))
}

/// What may be done about a held bump's branch this round.
pub enum Held {
    /// The follower's main is where it was when the bump was tried: it waits.
    Waits,
    /// Someone here has the branch checked out or committed to: it is theirs.
    Taken,
    /// The follower moved on: the bump is tried again.
    Retry,
}

/// Where the held bump of `branch` stands, the follower's revision being `rev`.
pub fn standing(clone: &Path, rev: &str, branch: &str, mark: &Mark) -> Result<Held, String> {
    let git = GitCli::new(clone);
    let commit = |r: &str| git.commit(r).map_err(|e| e.to_string());
    let local = format!("refs/heads/{branch}");
    let taken = commit(&local)?.is_some_and(|at| at != mark.tip)
        || !git_in(clone, &["for-each-ref", "--format=%(worktreepath)", &local])?.trim().is_empty();
    Ok(match commit(rev)? {
        _ if taken => Held::Taken,
        Some(now) if now != mark.base => Held::Retry,
        _ => Held::Waits,
    })
}

/// Whether the clone saw a bump branch of this pin on `origin`: only then is GitHub asked about a current pin.
pub fn has_bump_branch(clone: &Path, pin: &Pin) -> Result<bool, String> {
    let namespace = "refs/remotes/origin/";
    let refs = GitCli::new(clone).refs_under(namespace).map_err(|e| e.to_string())?;
    Ok(refs.iter().any(|(name, _)| is_bump_of(name, pin)))
}

/// Whether `branch` is a bump of this pin: `rhizoid/bump/NAME-` and a release, never another pin's name (`20-1.0.0`
/// of a tool `node-20` beside `node`).
fn is_bump_of(branch: &str, pin: &Pin) -> bool {
    let prefix = format!("rhizoid/bump/{}-", pin.name.replace('/', "-"));
    branch.strip_prefix(&prefix).is_some_and(is_release)
}

fn gh(clone: &Path, args: &[&str]) -> Result<String, String> {
    let out = Command::new("gh")
        .args(args)
        .current_dir(clone)
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("cannot run gh: {e}"))?;
    if !out.status.success() {
        let said = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(format!("gh {} {}: {said}", args[0], args[1]));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Whether what follows a pin's branch prefix is a release: numbers joined by dots, then the end or a suffix after
/// `-` or `+` (`0.44.5`, `0.43.0-cut.2`).
fn is_release(rest: &str) -> bool {
    let head = rest.split(['-', '+']).next().unwrap_or("");
    let parts: Vec<&str> = head.split('.').collect();
    parts.len() >= 2 && parts.iter().all(|p| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::is_release;

    #[test]
    fn only_a_release_follows_a_pins_prefix() {
        for yes in ["0.44.5", "1.0", "0.43.0-cut.2", "2.0.0+build"] {
            assert!(is_release(yes), "{yes}");
        }
        for no in ["20-1.0.0", "attended-0.2.0", "1", "", "1.", "v1.0"] {
            assert!(!is_release(no), "{no}");
        }
    }
}
