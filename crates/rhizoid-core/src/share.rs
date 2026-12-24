//! `assemble --push`: what a tag's list names - the tag, every entry's branch and the base - pushed to the clone's
//! `origin`, so another clone can assemble the same list. Create-only: a ref `origin` holds at another object is
//! never moved, and then nothing at all is pushed, so `origin` never has a tag without the branches it names.

use crate::assemble::{AssembleError, Report};
use crate::candidate;
use crate::integration::is_release;
use crate::ports::{BranchSource, GitPort};
use serde::Serialize;

/// The remote a list is shared with.
pub const SHARE_REMOTE: &str = "origin";

/// What became of one ref.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum PushState {
    /// `origin` lacked it and has it now.
    Pushed,
    /// `origin` already held it at the same object.
    Held,
    /// `origin` holds it at another object, or had it and dropped it: never moved.
    Refused,
    /// `origin` lacks it, and nothing was pushed because another ref was refused.
    NotPushed,
}

impl PushState {
    fn word(self) -> &'static str {
        match self {
            PushState::Pushed => "pushed",
            PushState::Held => "held",
            PushState::Refused => "refused",
            PushState::NotPushed => "not-pushed",
        }
    }
}

/// One ref of the list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SharedRef {
    /// The full ref name.
    #[serde(rename = "ref")]
    pub name: String,
    /// The object the clone holds it at (an annotated tag's own object).
    pub sha: String,
    /// What became of it.
    pub state: PushState,
    /// The object `origin` holds it at, when that is another one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Why it was refused.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub finding: Option<String>,
}

/// What a push did.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Push {
    /// The refs, the tag first, then the base and the entries in the list's order.
    pub refs: Vec<SharedRef>,
}

impl Push {
    /// Whether a ref was refused: nothing was pushed then.
    pub fn refused(&self) -> bool {
        self.refs.iter().any(|r| r.state == PushState::Refused)
    }

    /// The push as `key=value` pairs.
    pub(crate) fn key_values(&self) -> Vec<(String, String)> {
        let mut kv = Vec::new();
        for (i, r) in self.refs.iter().enumerate() {
            let k = |f: &str| format!("push.{}.{f}", i + 1);
            kv.push((k("ref"), r.name.clone()));
            kv.push((k("sha"), r.sha.clone()));
            kv.push((format!("push.{}", i + 1), r.state.word().to_string()));
            if let Some(origin) = &r.origin {
                kv.push((k("origin"), origin.clone()));
            }
        }
        for r in &self.refs {
            if let Some(finding) = &r.finding {
                kv.push(("push.finding".to_string(), finding.clone()));
            }
        }
        kv.push(("push".to_string(), if self.refused() { "refused" } else { "done" }.to_string()));
        kv
    }
}

/// A ref of the list as the clone holds it.
struct Wanted {
    name: String,
    sha: String,
    /// Only `origin`'s remote-tracking branch names it: `origin` lacking it now means it was deleted there.
    tracked_only: bool,
}

/// The refs a tag's list names that the clone holds: the tag, the base when it is the fork's own tag or a branch
/// (a sha travels with the tag, whose history holds it; a release is upstream's), and each entry's branch.
fn wanted(
    git: &impl GitPort,
    report: &Report,
    tag: &str,
    release_prefixes: &[String],
) -> Result<Vec<Wanted>, AssembleError> {
    let mut wanted: Vec<Wanted> = Vec::new();
    let mut add = |name: String, sha: String, tracked_only: bool| {
        if !wanted.iter().any(|w| w.name == name) {
            wanted.push(Wanted { name, sha, tracked_only });
        }
    };
    let tag_ref = format!("refs/tags/{tag}");
    let object = git
        .object(&tag_ref)?
        .ok_or_else(|| AssembleError(format!("the tag {tag} is not in the clone")))?;
    add(tag_ref, object, false);
    let base_tag = format!("refs/tags/{}", report.base);
    if let Some(sha) = git.object(&base_tag)? {
        if !release_prefixes.iter().any(|p| is_release(&report.base, p)) {
            add(base_tag, sha, false);
        }
    } else {
        let base_branch = format!("refs/heads/{}", report.base);
        if let Some(sha) = git.object(&base_branch)? {
            add(base_branch, sha, false);
        }
    }
    for m in &report.entries {
        let branch = &m.entry.branch;
        let (sha, source) = git
            .branch(branch)?
            .ok_or_else(|| AssembleError(format!("no branch {branch} (locally or on origin)")))?;
        add(format!("refs/heads/{branch}"), sha, source == BranchSource::Origin);
    }
    Ok(wanted)
}

/// Push to `origin` what `tag`'s list names and `origin` lacks, all or nothing. A base tag named as
/// `release_prefixes` name releases stays upstream's to give.
pub fn share(
    git: &impl GitPort,
    report: &Report,
    tag: &str,
    release_prefixes: &[String],
) -> Result<Push, AssembleError> {
    let wanted = wanted(git, report, tag, release_prefixes)?;
    let holds = candidate::holds(git)?;
    let theirs = git.remote_refs(SHARE_REMOTE).map_err(|e| {
        AssembleError(format!("{tag} is made, but {SHARE_REMOTE} could not be asked: {e}"))
    })?;
    let mut refs: Vec<SharedRef> = Vec::new();
    for w in wanted {
        let origin = theirs.get(&w.name);
        let tag_name = w.name.strip_prefix("refs/tags/");
        // the held tag itself, or what would take its content out with it
        let mut held = tag_name.and_then(|t| holds.get(t)).filter(|h| h.is_held());
        if held.is_none() && origin != Some(&w.sha) {
            held = candidate::carried(git, &holds, &w.sha, tag_name.is_some())?;
        }
        let (state, finding) = match (held, origin) {
            (Some(h), _) => (
                PushState::Refused,
                Some(format!(
                    "{}: {} held back as a candidate since {} ({}), so nothing was pushed; after it passes: rhizoid assemble --release {}",
                    w.name,
                    if tag_name == Some(h.tag.as_str()) {
                        "it is".to_string()
                    } else {
                        format!("it has the content of {}, which is", h.tag)
                    },
                    h.since,
                    h.why,
                    h.tag
                )),
            ),
            (None, Some(o)) if *o == w.sha => (PushState::Held, None),
            (None, Some(o)) => (
                PushState::Refused,
                Some(format!(
                    "{}: {SHARE_REMOTE} holds {o}, this clone {}; never moved, so nothing was pushed",
                    w.name, w.sha
                )),
            ),
            (None, None) if w.tracked_only => (
                PushState::Refused,
                Some(format!(
                    "{}: {SHARE_REMOTE} no longer has it and this clone has no branch of that name ({} as last fetched); not made again, so nothing was pushed",
                    w.name, w.sha
                )),
            ),
            (None, None) => (PushState::Pushed, None),
        };
        let origin = origin.filter(|o| **o != w.sha).cloned();
        refs.push(SharedRef { name: w.name, sha: w.sha, state, origin, finding });
    }

    let refused = refs.iter().any(|r| r.state == PushState::Refused);
    if refused {
        for r in refs.iter_mut().filter(|r| r.state == PushState::Pushed) {
            r.state = PushState::NotPushed;
        }
    } else {
        let new: Vec<(&str, &str)> = refs
            .iter()
            .filter(|r| r.state == PushState::Pushed)
            .map(|r| (r.sha.as_str(), r.name.as_str()))
            .collect();
        if !new.is_empty() {
            git.push_new(SHARE_REMOTE, &new).map_err(|e| {
                AssembleError(format!("{tag} is made, but the push to {SHARE_REMOTE} failed: {e}"))
            })?;
        }
    }
    Ok(Push { refs })
}
