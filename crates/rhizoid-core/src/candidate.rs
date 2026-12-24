//! A tag held back as a candidate: made, not to be shared until it is released.
//!
//! The mark is a ref of the clone, `refs/rhizoid/hold/TAG`, naming a commit (of the empty tree) whose message
//! says why, and whose date says since when; it names the tag object it holds, so a tag deleted or made anew
//! takes no hold with it. It is in no list file and no tag message, and `assemble --push` never pushes it
//! (decision 2026-12-24-a-candidate-hold-is-a-ref-of-the-clone). Releasing it keeps the mark, saying when and
//! why it was let go; dropping the candidate removes tag, worktree and mark.

use crate::assemble::{done, recipe_of, AssembleError};
use crate::ports::GitPort;
use crate::share::SHARE_REMOTE;
use std::collections::BTreeMap;

/// Where the marks are kept.
pub const MARKS: &str = "refs/rhizoid/hold/";

/// A mark as git keeps it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The tag it is of.
    pub tag: String,
    /// The date of the mark's commit, strict ISO 8601.
    pub date: String,
    /// The mark's commit message.
    pub message: String,
}

/// A hold of one tag, held or released.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Hold {
    /// The tag.
    pub tag: String,
    /// The tag object it holds.
    #[serde(skip)]
    pub object: String,
    /// Since when it is held.
    pub since: String,
    /// Why.
    pub why: String,
    /// When and why it was let go, once it was.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub released: Option<Release>,
}

/// A hold let go.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Release {
    /// When.
    pub at: String,
    /// Why, when it was said.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub why: Option<String>,
}

impl Hold {
    /// Whether the tag is still held back.
    pub fn is_held(&self) -> bool {
        self.released.is_none()
    }

    /// The hold a mark says; `None` for one not as rhizoid writes it.
    fn parse(mark: &Mark) -> Option<Hold> {
        let mut said = BTreeMap::new();
        for (k, v) in mark.message.lines().filter_map(|l| l.split_once('=')) {
            said.insert(k, v.to_string());
        }
        let released = (said.get("state")? == "released").then(|| Release {
            at: said.get("released_at").cloned().unwrap_or_else(|| mark.date.clone()),
            why: said.get("released_why").cloned(),
        });

        Some(Hold {
            tag: mark.tag.clone(),
            object: said.get("object")?.clone(),
            since: said.get("since").cloned().unwrap_or_else(|| mark.date.clone()),
            why: said.get("why")?.clone(),
            released,
        })
    }

    /// The message of the mark: what [`Hold::parse`] reads back. `since` and a release's `at` are left to the
    /// commit's date while they are new.
    fn message(object: &str, why: &str, since: Option<&str>, release: Option<Let<'_>>) -> String {
        let mut m = format!("rhizoid hold\n\nobject={object}\nwhy={why}\n");
        if let Some(since) = since {
            m.push_str(&format!("since={since}\n"));
        }
        match release {
            None => m.push_str("state=held\n"),
            Some(Let { at, why }) => {
                m.push_str("state=released\n");
                if let Some(at) = at {
                    m.push_str(&format!("released_at={at}\n"));
                }
                if let Some(why) = why {
                    m.push_str(&format!("released_why={why}\n"));
                }
            }
        }
        m
    }
}

/// What a mark says of a release: when, unless it is now, and why.
struct Let<'a> {
    at: Option<&'a str>,
    why: Option<&'a str>,
}

/// The holds that are of a tag as it is now, by tag: `object_of` says the object a tag names, if it is there.
pub fn live(marks: &[Mark], object_of: impl Fn(&str) -> Option<String>) -> BTreeMap<String, Hold> {
    marks
        .iter()
        .filter_map(Hold::parse)
        .filter(|h| object_of(&h.tag).as_deref() == Some(h.object.as_str()))
        .map(|h| (h.tag.clone(), h))
        .collect()
}

/// The clone's live holds, by tag.
pub fn holds(git: &impl GitPort) -> Result<BTreeMap<String, Hold>, AssembleError> {
    let marks = git.hold_marks()?;
    let mut objects = BTreeMap::new();
    for m in &marks {
        if let Some(object) = git.object(&tag_ref(&m.tag))? {
            objects.insert(m.tag.clone(), object);
        }
    }
    Ok(live(&marks, |tag| objects.get(tag).cloned()))
}

/// Remove the marks whose tag is gone or names another object: a candidate removed leaves nothing behind.
pub fn prune(git: &impl GitPort) -> Result<(), AssembleError> {
    let live = holds(git)?;
    for mark in git.hold_marks()? {
        if !live.contains_key(&mark.tag) {
            git.delete_mark(&mark.tag)?;
        }
    }
    Ok(())
}

fn tag_ref(tag: &str) -> String {
    format!("refs/tags/{tag}")
}

/// A reason: one line, saying something.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Why(String);

impl Why {
    /// The reason `text` says.
    pub fn parse(text: &str) -> Result<Why, String> {
        let why = text.trim();
        if why.is_empty() || why.chars().any(char::is_control) {
            return Err("--why is one line saying why".to_string());
        }
        Ok(Why(why.to_string()))
    }
}

/// The object `origin` holds `tag` at. `None` when it has none, when there is no `origin` or it cannot be asked:
/// status says so later if it has it.
fn on_origin(git: &impl GitPort, tag: &str) -> Result<Option<String>, AssembleError> {
    if git.remote_url(SHARE_REMOTE)?.is_none() {
        return Ok(None);
    }
    Ok(git.remote_refs(SHARE_REMOTE).ok().and_then(|mut theirs| theirs.remove(&tag_ref(tag))))
}

/// Refuses a name `origin` has a tag of: a tag made with it here could never be pushed.
pub fn refuse_taken(git: &impl GitPort, tag: &str) -> Result<(), AssembleError> {
    match on_origin(git, tag)? {
        Some(_) => Err(AssembleError(format!(
            "refused: {SHARE_REMOTE} already has a tag {tag} (fetch it): nothing was made"
        ))),
        None => Ok(()),
    }
}

/// Refuses a tag `origin` has as this very object: a hold cannot take it back.
fn refuse_shared(git: &impl GitPort, tag: &str, object: &str) -> Result<(), AssembleError> {
    if on_origin(git, tag)?.as_deref() == Some(object) {
        return Err(AssembleError(format!(
            "refused: {SHARE_REMOTE} already has {tag}: a hold cannot take it back"
        )));
    }
    Ok(())
}

/// Mark the tag object just made as held. Nothing is asked: nothing has it yet.
pub(crate) fn mark_new(
    git: &impl GitPort,
    tag: &str,
    object: &str,
    why: &Why,
) -> Result<Hold, AssembleError> {
    git.write_mark(tag, &Hold::message(object, &why.0, None, None))?;
    of(git, tag)
}

/// Hold `tag` back. The same hold again writes nothing; another reason keeps since when.
pub fn hold(git: &impl GitPort, tag: &str, why: &Why) -> Result<Hold, AssembleError> {
    let object = git
        .object(&tag_ref(tag))?
        .ok_or_else(|| AssembleError(format!("no tag {tag} in the clone")))?;
    let held = holds(git)?.remove(tag).filter(Hold::is_held);
    if let Some(held) = held.as_ref().filter(|h| h.why == why.0) {
        return Ok(held.clone());
    }
    refuse_shared(git, tag, &object)?;
    let since = held.map(|h| h.since);
    git.write_mark(tag, &Hold::message(&object, &why.0, since.as_deref(), None))?;
    of(git, tag)
}

/// Let a held tag go, keeping when and why: `--push` shares it from now on. One released already takes a reason it
/// had none of, and refuses another.
pub fn release(git: &impl GitPort, tag: &str, why: Option<&Why>) -> Result<Hold, AssembleError> {
    let held = holds(git)?.remove(tag).ok_or_else(|| {
        AssembleError(format!("{tag} is not held back (rhizoid status says which are)"))
    })?;
    let why = why.map(|w| w.0.as_str());
    if let Some(released) = &held.released {
        match (released.why.as_deref(), why) {
            (_, None) => return Ok(held),
            (Some(kept), Some(new)) if kept == new => return Ok(held),
            (Some(kept), Some(_)) => {
                return Err(AssembleError(format!("{tag} was released already, because: {kept}")))
            }
            (None, Some(_)) => {}
        }
    }
    let at = held.released.as_ref().map(|r| r.at.as_str());
    let let_go = Let { at, why };
    git.write_mark(tag, &Hold::message(&held.object, &held.why, Some(&held.since), Some(let_go)))?;
    of(git, tag)
}

/// The held tag whose content `rev` has: its history holds the tag's commit, or, for a tag, its tree is the same.
/// A held tag that is its base alone holds nothing of its own.
pub(crate) fn carried<'h>(
    git: &impl GitPort,
    holds: &'h BTreeMap<String, Hold>,
    rev: &str,
    is_tag: bool,
) -> Result<Option<&'h Hold>, AssembleError> {
    for hold in holds.values().filter(|h| h.is_held()) {
        let Some(commit) = git.commit(&hold.object)? else { continue };
        let base = recipe_of(&git.tag_object(&hold.tag)?.1).and_then(|mut r| r.remove("base_sha"));
        if base.as_deref() == Some(commit.as_str()) {
            continue;
        }
        if git.is_ancestor(&commit, rev)? || (is_tag && git.tree_diff(&commit, rev)?.is_empty()) {
            return Ok(Some(hold));
        }
    }
    Ok(None)
}

/// Remove a held candidate: its worktree, its tag and its mark. Only a tag still held - never one that was shared
/// or let go. A worktree with changes is refused unless `force`.
pub fn drop_candidate(git: &impl GitPort, tag: &str, force: bool) -> Result<(), AssembleError> {
    let Some(held) = holds(git)?.remove(tag).filter(Hold::is_held) else {
        return Err(AssembleError(format!(
            "{tag} is not held back: only a held candidate is dropped"
        )));
    };
    refuse_shared(git, tag, &held.object)?;
    if crate::assemble::worktree_of(git, tag)?.is_some() {
        done(git, tag, force)?;
    }
    git.delete_tag(tag)?;
    Ok(git.delete_mark(tag)?)
}

/// The live hold of `tag`, which was just written.
fn of(git: &impl GitPort, tag: &str) -> Result<Hold, AssembleError> {
    holds(git)?
        .remove(tag)
        .ok_or_else(|| AssembleError(format!("the hold of {tag} was not read back")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(message: String) -> Mark {
        Mark { tag: "t".into(), date: "2026-01-02T03:04:05+00:00".into(), message }
    }

    #[test]
    fn a_mark_is_read_as_written_and_only_for_its_tag_object() {
        let held = mark(Hold::message("abc", "because", None, None));
        let h = Hold::parse(&held).unwrap();
        assert!(h.is_held());
        assert_eq!((h.since.as_str(), h.why.as_str()), ("2026-01-02T03:04:05+00:00", "because"));
        let run = Let { at: None, why: Some("run 7") };
        let let_go = mark(Hold::message("abc", "because", Some("2026-01-01"), Some(run)));
        let h = Hold::parse(&let_go).unwrap();
        assert_eq!(h.since, "2026-01-01");
        assert_eq!(h.released.unwrap().why.as_deref(), Some("run 7"));
        let one = std::slice::from_ref(&held);
        assert!(live(one, |_| Some("abc".into())).contains_key("t"));
        assert!(live(one, |_| Some("other".into())).is_empty());
        assert!(live(one, |_| None).is_empty());
        assert!(Hold::parse(&mark("by hand".into())).is_none());
    }
}
