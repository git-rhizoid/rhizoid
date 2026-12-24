//! Integration edges for `status`: one repository whose branches are merged into tags by `rhizoid assemble`,
//! read against what its graph says - the names its branches and tags may have, the branches lists merge
//! (each on the newest release, or on the base its name says, and equal to `origin`'s), the tags assemble made
//! (each recipe read back from its message), and assemble's worktrees.
//!
//! Every name here is data the graph gives; no project's scheme is in code (decision
//! 2026-11-23-rhizoid-stays-general). What the clone cannot say is `not-known-yet`, never a verdict.

use crate::assemble::{assembled_for, recipe_of};
use crate::candidate::{self, Hold, Mark};
use crate::finding::{Check, Finding, Verdict};
use crate::graph::{Remote, RepoName};
use crate::pattern::Pattern;
use crate::repos::RepoError;
use crate::text::release_number;
use serde::Deserialize;
use std::collections::BTreeMap;

/// A repository of the graph whose branches are assembled into tags.
#[derive(Debug, Clone, PartialEq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Integration {
    /// The repository, its clone under the root (where `[clones]` says, else `owner/repo`).
    pub repo: RepoName,
    /// What an upstream release tag starts with, followed by a digit (`v`: `v6.18`, `v6.18-rc3`).
    #[serde(default = "default_release_prefix")]
    pub release_prefix: String,
    /// The names branches and tags may have; with none, names are not checked.
    pub scheme: Option<Scheme>,
    /// The branches lists merge: each on the newest release, or on what a `BASE` placeholder says, and equal to
    /// `origin`'s. With none, neither is checked.
    #[serde(default)]
    pub topics: Vec<Pattern>,
    /// The name of the tags assemble makes here: a tag of that shape without a recipe was made by hand.
    pub assembled: Option<Pattern>,
    /// Where releases come from (`torvalds/linux`, a URL): its tags are read with `git ls-remote`, which costs no
    /// objects. With none, a topic's base against the newest release is not known yet.
    pub releases: Option<Remote>,
}

fn default_release_prefix() -> String {
    "v".to_string()
}

/// The names a repository's branches and tags may have, beside its release tags.
#[derive(Debug, Clone, PartialEq, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Scheme {
    /// The branch names.
    #[serde(default)]
    pub branches: Vec<Pattern>,
    /// The tag names, beside the release tags.
    #[serde(default)]
    pub tags: Vec<Pattern>,
}

/// A worktree of a clone, as git lists it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Worktree {
    /// Its folder.
    pub path: String,
    /// The commit it is at.
    pub head: Option<String>,
    /// Why it is locked, when it is.
    pub lock_reason: Option<String>,
    /// Whether it has no change beyond its commit; `None` when it was not read or could not be.
    pub clean: Option<bool>,
}

/// What the integration checks read from a clone; the real reader drives git (rhizoid-cli).
pub trait IntegrationReads {
    /// The refs under `namespace` (`refs/heads/`), without it, each with the commit it names (a tag peeled).
    fn refs(&self, repo: &RepoName, namespace: &str) -> Result<Vec<(String, String)>, RepoError>;
    /// Every annotated tag's name and message, read at once.
    fn tag_messages(&self, repo: &RepoName) -> Result<Vec<(String, String)>, RepoError>;
    /// Whether `a` is an ancestor of `b` (or the same commit).
    fn is_ancestor(&self, repo: &RepoName, a: &str, b: &str) -> Result<bool, RepoError>;
    /// How many commits `to` has that `from` lacks.
    fn count(&self, repo: &RepoName, from: &str, to: &str) -> Result<u64, RepoError>;
    /// The nearest tag under `rev` whose name starts with `prefix` and a digit.
    fn nearest_release(
        &self,
        repo: &RepoName,
        rev: &str,
        prefix: &str,
    ) -> Result<Option<String>, RepoError>;
    /// A remote's refs under `namespace` (`refs/heads/`), without it, each with its commit (a tag peeled), asked
    /// with `git ls-remote` from the clone: `remote` is a remote's name (`origin`) or a URL. `Err` says why it
    /// could not be asked.
    fn ls_remote(
        &self,
        repo: &RepoName,
        remote: &str,
        namespace: &str,
    ) -> Result<Result<Vec<(String, String)>, String>, RepoError>;
    /// Whether the clone is shallow: a commit it lacks may be one it was never given.
    fn is_shallow(&self, repo: &RepoName) -> Result<bool, RepoError>;
    /// Whether the clone has the commit `sha`.
    fn has_commit(&self, repo: &RepoName, sha: &str) -> Result<bool, RepoError>;
    /// Whether the trees of `a` and `b` are the same.
    fn tree_equal(&self, repo: &RepoName, a: &str, b: &str) -> Result<bool, RepoError>;
    /// The clone's worktrees.
    fn worktrees(&self, repo: &RepoName) -> Result<Vec<Worktree>, RepoError>;
    /// The clone's folder, as a command names it.
    fn folder(&self, repo: &RepoName) -> Result<String, RepoError>;
    /// The tags of the clone, or of its remote `remote`, each with the object it names unpeeled (an annotated tag's
    /// own). `Err` inside says why the remote could not be asked.
    fn tag_objects(
        &self,
        repo: &RepoName,
        remote: Option<&str>,
    ) -> Result<Result<Vec<(String, String)>, String>, RepoError>;
    /// The marks of the tags held back as candidates ([`crate::candidate::MARKS`]).
    fn hold_marks(&self, repo: &RepoName) -> Result<Vec<Mark>, RepoError>;
}

/// Whether `tag` names a release: `prefix`, then a digit.
pub fn is_release(tag: &str, prefix: &str) -> bool {
    tag.strip_prefix(prefix).is_some_and(|rest| rest.starts_with(|c: char| c.is_ascii_digit()))
}

/// Every integration edge's findings, in the graph's order.
pub fn integration_status(
    edges: &[Integration],
    references: &[crate::graph::Reference],
    git: &dyn IntegrationReads,
) -> Result<Vec<Finding>, RepoError> {
    let mut out = Vec::new();
    for edge in edges {
        let mut clone = Clone::read(edge, git)?;
        // a reference tag the graph names is in the scheme: the graph says what it is
        clone.references =
            references.iter().filter(|r| r.repo == edge.repo).map(|r| r.tag.clone()).collect();
        clone.scheme(&mut out);
        clone.topics(&mut out)?;
        let newest = clone.newest_recipes(|_| true);
        let listed = clone.listed(&clone.to_share(&newest));
        clone.against_origin(&listed, &mut out)?;
        clone.assembled_tags(&newest, &mut out)?;
        clone.shared(&listed, &mut out)?;
        clone.candidates(&listed, &mut out)?;
        clone.worktrees(&mut out)?;
    }
    Ok(out)
}

/// One clone, its refs and tag messages read once.
struct Clone<'a> {
    edge: &'a Integration,
    git: &'a dyn IntegrationReads,
    heads: BTreeMap<String, String>,
    origin: BTreeMap<String, String>,
    tags: BTreeMap<String, String>,
    messages: BTreeMap<String, String>,
    /// The tags the graph names as references in this clone.
    references: Vec<String>,
    /// The tags marked as candidates, held or let go, by tag.
    holds: BTreeMap<String, Hold>,
}

impl<'a> Clone<'a> {
    fn read(edge: &'a Integration, git: &'a dyn IntegrationReads) -> Result<Self, RepoError> {
        let refs = |ns: &str| -> Result<BTreeMap<String, String>, RepoError> {
            Ok(git.refs(&edge.repo, ns)?.into_iter().collect())
        };
        let marks = git.hold_marks(&edge.repo)?;
        let holds = if marks.is_empty() {
            BTreeMap::new()
        } else {
            let objects: BTreeMap<String, String> = match git.tag_objects(&edge.repo, None)? {
                Ok(tags) => tags.into_iter().collect(),
                Err(why) => return Err(RepoError::Failed(why)),
            };
            candidate::live(&marks, |tag| objects.get(tag).cloned())
        };
        Ok(Clone {
            edge,
            git,
            holds,
            heads: refs("refs/heads/")?,
            origin: refs("refs/remotes/origin/")?,
            tags: refs("refs/tags/")?,
            messages: git.tag_messages(&edge.repo)?.into_iter().collect(),
            references: Vec::new(),
        })
    }

    fn repo(&self) -> &RepoName {
        &self.edge.repo
    }

    fn finding(&self, check: Check, source: &str, verdict: Verdict, detail: String) -> Finding {
        Finding {
            follower: self.repo().to_string(),
            source: source.to_string(),
            check,
            verdict,
            carried_by: None,
            detail,
        }
    }

    fn is_release(&self, tag: &str) -> bool {
        is_release(tag, &self.edge.release_prefix)
    }

    /// The newest release among `tags`: the highest version; release candidates (`-rcN`) do not count, a stable
    /// point release (`v6.18.5`) does.
    fn newest_of<'t>(&self, tags: impl Iterator<Item = &'t String>) -> Option<&'t str> {
        tags.filter(|t| self.is_release(t) && !t.contains("-rc"))
            .max_by_key(|t| release_order(t, &self.edge.release_prefix))
            .map(String::as_str)
    }

    fn scheme(&self, out: &mut Vec<Finding>) {
        let Some(scheme) = &self.edge.scheme else { return };
        let stray_branches: Vec<&String> =
            self.heads.keys().filter(|b| !scheme.branches.iter().any(|p| p.matches(b))).collect();
        let stray_tags: Vec<&String> = self
            .tags
            .keys()
            .filter(|t| !self.is_release(t) && !self.references.contains(t))
            .filter(|t| !scheme.tags.iter().any(|p| p.matches(t)))
            .collect();
        let stray = |kind: &str, names: &[&String]| {
            let shown: Vec<&str> = names.iter().take(STRAYS_SHOWN).map(|n| n.as_str()).collect();
            let more = match names.len().saturating_sub(STRAYS_SHOWN) {
                0 => String::new(),
                k => format!(" and {k} more"),
            };
            self.finding(
                Check::NameScheme,
                "scheme",
                Verdict::MovedByHand,
                format!("{} {kind} outside the scheme: {}{more}", names.len(), shown.join(", ")),
            )
        };
        if !stray_branches.is_empty() {
            out.push(stray("branches", &stray_branches));
        }
        if !stray_tags.is_empty() {
            out.push(stray("tags", &stray_tags));
        }
        if stray_branches.is_empty() && stray_tags.is_empty() {
            out.push(self.finding(
                Check::NameScheme,
                "scheme",
                Verdict::Current,
                format!(
                    "{} branches and {} tags, all in the scheme",
                    self.heads.len(),
                    self.tags.len()
                ),
            ));
        }
    }

    /// The local branches lists merge, each with the pattern it matched.
    fn topic_branches(&self) -> impl Iterator<Item = (&String, &String, &Pattern)> {
        self.heads.iter().filter_map(|(b, sha)| {
            self.edge.topics.iter().find(|p| p.matches(b)).map(|p| (b, sha, p))
        })
    }

    fn topics(&self, out: &mut Vec<Finding>) -> Result<(), RepoError> {
        let topics: Vec<_> = self.topic_branches().collect();
        // the newest release is asked for only when a topic needs it: one that names its base does not
        if topics.iter().all(|(b, _, p)| p.base_of(b).is_some()) {
            for (branch, sha, pattern) in topics {
                let base = pattern.base_of(branch).expect("every topic names its base");
                out.push(self.on_named_base(branch, sha, base)?);
            }
            return Ok(());
        }
        let releases = match &self.edge.releases {
            None => Err(format!(
                "where releases come from is not named (releases = \"owner/repo\" in the edge); the clone's own newest is {}",
                self.newest_of(self.tags.keys()).unwrap_or("none")
            )),
            Some(source) => match self.git.ls_remote(self.repo(), &source.url(), "refs/tags/")? {
                Err(why) => Err(format!("{source}'s releases could not be read: {why}")),
                Ok(tags) => {
                    let tags: BTreeMap<String, String> = tags.into_iter().collect();
                    match self.newest_of(tags.keys()) {
                        Some(newest) => Ok((newest.to_string(), tags[newest].clone())),
                        None => Err(format!("{source} has no release tagged {}N", self.edge.release_prefix)),
                    }
                }
            },
        };
        for (branch, sha, pattern) in topics {
            out.push(match (pattern.base_of(branch), &releases) {
                (Some(base), _) => self.on_named_base(branch, sha, base)?,
                (None, Ok((newest, newest_sha))) => {
                    self.on_newest(branch, sha, newest, newest_sha)?
                }
                (None, Err(why)) => self.finding(
                    Check::TopicBase,
                    "upstream",
                    Verdict::NotKnownYet,
                    format!("{branch}: {why}"),
                ),
            });
        }
        Ok(())
    }

    fn on_newest(
        &self,
        branch: &str,
        sha: &str,
        newest: &str,
        newest_sha: &str,
    ) -> Result<Finding, RepoError> {
        let have_it = self.git.has_commit(self.repo(), newest_sha)?;
        if !have_it && self.git.is_shallow(self.repo())? {
            return Ok(self.finding(
                Check::TopicBase,
                newest,
                Verdict::NotKnownYet,
                format!("{branch}: the newest release, {newest}, is not in this shallow clone - whether {branch} is on it is not known yet"),
            ));
        }
        if have_it && self.git.is_ancestor(self.repo(), newest_sha, sha)? {
            return Ok(self.finding(
                Check::TopicBase,
                newest,
                Verdict::Current,
                format!("{branch} is on {newest}, the newest release"),
            ));
        }
        let missing = if have_it { "" } else { " (not in the clone yet)" };
        Ok(match self.git.nearest_release(self.repo(), sha, &self.edge.release_prefix)? {
            Some(base) => self.finding(
                Check::TopicBase,
                newest,
                Verdict::Behind,
                format!("{branch} is on {base}; the newest release is {newest}{missing}"),
            ),
            None => self.finding(
                Check::TopicBase,
                newest,
                Verdict::NotKnownYet,
                format!("{branch} has no release under it (a fork commit?); the newest release is {newest}{missing}"),
            ),
        })
    }

    fn on_named_base(&self, branch: &str, sha: &str, base: &str) -> Result<Finding, RepoError> {
        let found =
            self.tags.get(base).or_else(|| self.heads.get(base)).or_else(|| self.origin.get(base));
        let Some(base_sha) = found else {
            return Ok(self.finding(
                Check::TopicBase,
                base,
                Verdict::NotKnownYet,
                format!("{branch}: the clone has no {base} to read it against"),
            ));
        };
        Ok(if self.git.is_ancestor(self.repo(), base_sha, sha)? {
            self.finding(
                Check::TopicBase,
                base,
                Verdict::Current,
                format!("{branch} is on {base}, as its name says"),
            )
        } else {
            self.finding(
                Check::TopicBase,
                base,
                Verdict::MovedByHand,
                format!("{branch} is not on {base}, which its name says"),
            )
        })
    }

    /// A topic branch whose local commit is not `origin`'s, asked of `origin` itself (a clone may track only some
    /// of its branches): assemble takes the local one, so it must be said.
    fn against_origin(&self, listed: &[Listed], out: &mut Vec<Finding>) -> Result<(), RepoError> {
        let topics: Vec<_> = self.topic_branches().collect();
        if topics.is_empty() {
            return Ok(());
        }
        let theirs: BTreeMap<String, String> =
            match self.git.ls_remote(self.repo(), "origin", "refs/heads/")? {
                Ok(heads) => heads.into_iter().collect(),
                Err(why) => {
                    out.push(self.finding(
                        Check::BranchOrigin,
                        "origin",
                        Verdict::NotKnownYet,
                        format!("origin could not be asked: {why}"),
                    ));
                    return Ok(());
                }
            };
        let (mut equal, mut only_local) = (Vec::new(), Vec::new());
        for (branch, local, _) in topics {
            let source = format!("origin/{branch}");
            let Some(theirs) = theirs.get(branch.as_str()) else {
                // one a list's tag names is said local-only by `shared`, with the command that shares it
                if !listed.iter().any(|l| l.is_branch(branch)) {
                    only_local.push(branch.as_str());
                }
                continue;
            };
            if theirs == local {
                equal.push(branch.as_str());
                continue;
            }
            if !self.git.has_commit(self.repo(), theirs)? {
                out.push(self.finding(
                    Check::BranchOrigin,
                    &source,
                    Verdict::Behind,
                    format!("{branch} is not origin's, whose commit the clone does not have (fetch it): assemble would take the local one"),
                ));
                continue;
            }
            let ahead = self.git.count(self.repo(), theirs, local)?;
            let behind = self.git.count(self.repo(), local, theirs)?;
            out.push(match (ahead, behind) {
                (0, n) => self.finding(
                    Check::BranchOrigin,
                    &source,
                    Verdict::Behind,
                    format!("{branch} is {n} commits behind origin's: assemble would take the stale local one"),
                ),
                // a candidate's own branch may be ahead while it is tried
                (n, 0) => match listed.iter().find(|l| l.is_branch(branch) && self.is_held(&l.tag)) {
                    Some(l) => self.finding(
                        Check::BranchOrigin,
                        &source,
                        Verdict::Held,
                        format!("{branch} has {n} commits origin does not, named by {} alone, which is held back", l.tag),
                    ),
                    None => self.finding(
                        Check::BranchOrigin,
                        &source,
                        Verdict::MovedByHand,
                        format!("{branch} has {n} commits origin does not"),
                    ),
                },

                (a, b) => self.finding(
                    Check::BranchOrigin,
                    &source,
                    Verdict::MovedByHand,
                    format!("{branch} has diverged from origin's: {a} commits ahead, {b} behind"),
                ),
            });
        }
        if !only_local.is_empty() {
            out.push(self.finding(
                Check::BranchOrigin,
                "origin",
                Verdict::Current,
                format!(
                    "{} topic branches are only in this clone, not on origin (not shared yet): {}",
                    only_local.len(),
                    only_local.join(", ")
                ),
            ));
        }
        if !equal.is_empty() {
            out.push(self.finding(
                Check::BranchOrigin,
                "origin",
                Verdict::Current,
                format!("{} topic branches are origin's", equal.len()),
            ));
        }
        Ok(())
    }

    fn is_held(&self, tag: &str) -> bool {
        self.holds.get(tag).is_some_and(Hold::is_held)
    }

    /// The held tag whose content `rev` has, as `--push` reads it: its history holds the tag's commit, or, for a
    /// tag, its tree is the same. A held tag that is its base alone holds nothing of its own.
    fn carried(&self, rev: &str, is_tag: bool) -> Result<Option<&str>, RepoError> {
        for tag in self.holds.values().filter(|h| h.is_held()).map(|h| h.tag.as_str()) {
            let Some(commit) = self.tags.get(tag) else { continue };
            let base = self.messages.get(tag).and_then(|m| recipe_of(m)?.remove("base_sha"));
            if base.as_ref() == Some(commit) {
                continue;
            }
            if self.git.is_ancestor(self.repo(), commit, rev)?
                || (is_tag && self.git.tree_equal(self.repo(), commit, rev)?)
            {
                return Ok(Some(tag));
            }
        }
        Ok(None)
    }

    /// The tags whose lists are to be shared: each recipe's newest, and where that is held back, the newest that
    /// is not (which the hold does not excuse) - that one first, so what both name is not held.
    fn to_share(&self, newest: &[(String, Recipe)]) -> Vec<(String, Recipe)> {
        let mut out = self.newest_recipes(|tag| !self.is_held(tag));
        out.extend(newest.iter().filter(|(tag, _)| self.is_held(tag)).cloned());
        out
    }

    /// Each assembled recipe's newest tag that `counts`, by name, list and base.
    fn newest_recipes(&self, counts: impl Fn(&str) -> bool) -> Vec<(String, Recipe)> {
        let mut newest: BTreeMap<RecipeKey, (u64, &String, Recipe)> = BTreeMap::new();
        for (tag, message) in self.messages.iter().filter(|(tag, _)| counts(tag)) {
            let Some(recipe) = recipe_of(message) else { continue };
            let n = recipe
                .get("n")
                .and_then(|n| n.parse().ok())
                .or_else(|| tag.rsplit('/').next().and_then(|n| n.parse().ok()))
                .unwrap_or(0);
            let field = |k: &str| recipe.get(k).cloned().unwrap_or_default();
            let key = (field("name"), field("list"), field("base"));
            if newest.get(&key).map_or(true, |(best, ..)| n > *best) {
                newest.insert(key, (n, tag, recipe));
            }
        }
        newest.into_values().map(|(_, tag, recipe)| (tag.clone(), recipe)).collect()
    }

    /// The refs the newest tags' lists name that the clone holds: each tag, its base when that is a tag or branch
    /// name, and each entry's branch - what another clone needs to assemble the same.
    fn listed(&self, newest: &[(String, Recipe)]) -> Vec<Listed> {
        let mut listed: Vec<Listed> = Vec::new();
        let mut add = |kind: RefKind, name: &str, tag: &str| {
            if !listed.iter().any(|l| l.kind == kind && l.name == name) {
                listed.push(Listed { kind, name: name.to_string(), tag: tag.to_string() });
            }
        };
        for (tag, recipe) in newest {
            add(RefKind::Tag, tag, tag);
            if let Some(base) = recipe.get("base") {
                // a release is upstream's: who assembles fetches it from there
                if self.tags.contains_key(base) && !self.is_release(base) {
                    add(RefKind::Tag, base, tag);
                } else if self.heads.contains_key(base) {
                    add(RefKind::Branch, base, tag);
                }
            }
            let mut i = 1;
            while let Some(branch) = recipe.get(&format!("entry.{i}.branch")) {
                if self.heads.contains_key(branch) || self.origin.contains_key(branch) {
                    add(RefKind::Branch, branch, tag);
                }
                i += 1;
            }
        }
        listed
    }

    /// Whether `origin` holds what the newest tags' lists name, asked of `origin` itself. A topic branch `origin`
    /// holds is [`Clone::against_origin`]'s to say; it is said here when `origin` lacks it or it is no topic.
    fn shared(&self, listed: &[Listed], out: &mut Vec<Finding>) -> Result<(), RepoError> {
        for kind in [RefKind::Branch, RefKind::Tag] {
            let listed: Vec<&Listed> = listed.iter().filter(|l| l.kind == kind).collect();
            if listed.is_empty() {
                continue;
            }
            // a tag is compared by its own object, as `--push` compares it: the same commit under another tag
            // object is another tag
            let (objects, asked) = match kind {
                RefKind::Branch => (
                    self.heads.clone(),
                    self.git.ls_remote(self.repo(), "origin", kind.namespace())?,
                ),
                RefKind::Tag => (
                    match self.git.tag_objects(self.repo(), None)? {
                        Ok(tags) => tags.into_iter().collect(),
                        Err(why) => return Err(RepoError::Failed(why)),
                    },
                    self.git.tag_objects(self.repo(), Some("origin"))?,
                ),
            };
            let theirs: BTreeMap<String, String> = match asked {
                Ok(refs) => refs.into_iter().collect(),
                Err(why) => {
                    let repo = self.repo().to_string();
                    let said = out.iter().any(|f| {
                        f.follower == repo
                            && f.check == kind.check()
                            && f.verdict == Verdict::NotKnownYet
                    });
                    if !said {
                        out.push(self.finding(
                            kind.check(),
                            "origin",
                            Verdict::NotKnownYet,
                            format!("origin could not be asked: {why}"),
                        ));
                    }
                    continue;
                }
            };
            let mut same = 0;
            for l in listed {
                // a held tag itself is `candidates`' to say
                if kind == RefKind::Tag && self.is_held(&l.name) {
                    continue;
                }
                let topic =
                    kind == RefKind::Branch && self.topic_branches().any(|(b, ..)| *b == l.name);
                let ours = match kind {
                    RefKind::Branch => objects.get(&l.name).or_else(|| self.origin.get(&l.name)),
                    RefKind::Tag => objects.get(&l.name),
                };
                let Some(ours) = ours else { continue };
                let source = match kind {
                    RefKind::Branch => format!("origin/{}", l.name),
                    RefKind::Tag => l.name.clone(),
                };
                // what only a held tag names, or what would take its content out with it
                let holder = match theirs.get(&l.name) {
                    Some(_) => None,
                    None if self.is_held(&l.tag) => Some(l.tag.as_str()),
                    None => self.carried(ours, kind == RefKind::Tag)?,
                };
                match theirs.get(&l.name) {
                    Some(theirs) if theirs == ours => same += usize::from(!topic),
                    Some(_) if topic => {}
                    // a candidate's own branch, ahead while it is tried (a topic's is `against_origin`'s to say)
                    Some(there)
                        if kind == RefKind::Branch
                            && self.is_held(&l.tag)
                            && self.git.has_commit(self.repo(), there)?
                            && self.git.is_ancestor(self.repo(), there, ours)? =>
                    {
                        out.push(self.finding(
                            kind.check(),
                            &source,
                            Verdict::Held,
                            format!(
                                "{} is ahead of origin's, named by {} alone, which is held back",
                                l.name, l.tag
                            ),
                        ))
                    }
                    Some(theirs) => out.push(self.finding(
                        kind.check(),
                        &source,
                        Verdict::MovedByHand,
                        format!("{}: origin holds {theirs}, this clone {ours}", l.name),
                    )),
                    None if holder.is_some() => out.push(self.finding(
                        kind.check(),
                        &source,
                        Verdict::Held,
                        format!(
                            "{}: only in this clone, and {} is held back",
                            l.name,
                            holder.unwrap_or_default()
                        ),
                    )),

                    None if kind == RefKind::Branch && !self.heads.contains_key(&l.name) => {
                        out.push(self.finding(
                            kind.check(),
                            &source,
                            Verdict::MovedByHand,
                            format!("{}, which {}'s list names, is gone from origin and the clone has no branch of that name", l.name, l.tag),
                        ));
                    }
                    None => {
                        let full = format!("{}{}", kind.namespace(), l.name);
                        out.push(self.finding(
                            kind.check(),
                            &source,
                            Verdict::LocalOnly,
                            format!(
                                "{} is only in this clone, so nobody else can assemble {}'s list - push it: git -C {} push origin {full}",
                                l.name,
                                l.tag,
                                shell_word(&self.git.folder(self.repo())?),
                                full = shell_word(&full),
                            ),
                        ));
                    }
                }
            }
            if same > 0 {
                out.push(self.finding(
                    kind.check(),
                    "origin",
                    Verdict::Current,
                    format!("{same} {} the lists name are origin's", kind.plural()),
                ));
            }
        }
        Ok(())
    }

    /// Each tag held back, as such - drift only if `origin` has it after all; and why each listed one let go was
    /// held, and why it was let go.
    fn candidates(&self, listed: &[Listed], out: &mut Vec<Finding>) -> Result<(), RepoError> {
        let held = self.holds.values().any(Hold::is_held);
        // an origin that cannot be asked is said by `shared`; a held tag reads held all the same
        let theirs: BTreeMap<String, String> = match held {
            false => BTreeMap::new(),
            true => self
                .git
                .tag_objects(self.repo(), Some("origin"))?
                .map(|tags| tags.into_iter().collect())
                .unwrap_or_default(),
        };
        for hold in self.holds.values() {
            let Hold { tag, object, since, why, released } = hold;
            let (verdict, detail) = match (released, theirs.get(tag)) {
                (None, Some(there)) if there == object => (
                    Verdict::MovedByHand,
                    format!("{tag} is held back as a candidate since {since} ({why}), yet origin has it: it was pushed past rhizoid"),
                ),
                (None, Some(there)) => (
                    Verdict::MovedByHand,
                    format!("{tag} is held back as a candidate since {since} ({why}), and origin has another tag of that name ({there}): it could not be pushed"),
                ),
                (None, None) => (
                    Verdict::Held,
                    format!(
                        "{tag} is held back as a candidate since {since} ({why}); not pushed until it passes: rhizoid assemble --release {} --repo {}",
                        shell_word(tag),
                        shell_word(&self.git.folder(self.repo())?)
                    ),
                ),
                (Some(release), _) => {

                    if !listed.iter().any(|l| l.kind == RefKind::Tag && l.name == *tag) {
                        continue;
                    }
                    let because =
                        release.why.as_ref().map_or_else(String::new, |w| format!(": {w}"));
                    (
                        Verdict::Current,
                        format!(
                            "{tag} was held back since {since} ({why}), released at {}{because}",
                            release.at
                        ),
                    )
                }
            };
            out.push(self.finding(Check::TagOrigin, tag, verdict, detail));
        }
        Ok(())
    }

    /// Each newest recipe read back against the branches now; a tag of the assembled shape without a recipe.
    fn assembled_tags(
        &self,
        newest: &[(String, Recipe)],
        out: &mut Vec<Finding>,
    ) -> Result<(), RepoError> {
        for (tag, recipe) in newest {
            out.push(self.recipe(tag, recipe)?);
        }
        if let Some(shape) = &self.edge.assembled {
            for tag in self.tags.keys().filter(|t| shape.matches(t)) {
                if self.messages.get(tag).and_then(|m| recipe_of(m)).is_none() {
                    out.push(self.finding(
                        Check::Recipe,
                        tag,
                        Verdict::MovedByHand,
                        format!(
                            "{tag} has the shape of an assembled tag but no recipe: made by hand"
                        ),
                    ));
                }
            }
        }
        Ok(())
    }

    /// A trying entry is read against its branch's tip; a known-good one against its tested commit, which is
    /// what assemble merges: the branch may go on past it, but must still hold it.
    fn recipe(&self, tag: &str, recipe: &BTreeMap<String, String>) -> Result<Finding, RepoError> {
        let mut moved = Vec::new();
        let mut untested = Vec::new();
        let mut unknown = Vec::new();
        let mut past = false;
        let mut i = 1;
        while let (Some(branch), Some(sha)) =
            (recipe.get(&format!("entry.{i}.branch")), recipe.get(&format!("entry.{i}.sha")))
        {
            let tested = recipe.get(&format!("entry.{i}.tested_commit"));
            // a tag made before assemble merged the tested commit holds the tip it took; a recipe of v0.1.1
            // wrote the tested commit as the list had it, often a prefix
            let at_test = tested.is_some_and(|t| sha.starts_with(t.as_str()));
            if let Some(tested) = tested.filter(|_| !at_test) {
                untested
                    .push(format!("{branch} went in at {sha}, not at its tested commit {tested}"));
            }
            match self.heads.get(branch).or_else(|| self.origin.get(branch)) {
                Some(now) if now == sha => {}
                Some(now) => match tested {
                    Some(tested) => {
                        let held = if at_test { sha } else { tested };
                        if !self.git.has_commit(self.repo(), held)? {
                            unknown.push(format!("{branch}: {held} is not in the clone"));
                        } else if self.git.is_ancestor(self.repo(), held, now)? {
                            past = true;
                        } else if self.git.is_shallow(self.repo())? {
                            unknown.push(format!("{branch}: the clone is shallow, whether it holds {held} cannot be said"));
                        } else {
                            moved.push(format!("{branch} no longer holds its tested commit"));
                        }
                    }
                    None => moved.push(format!("{branch} moved")),
                },
                None => moved.push(format!("{branch} is gone")),
            }
            i += 1;
        }
        let base = recipe.get("base").map_or("?", String::as_str);
        // an empty list's recipe has no entry line at all, and its tag points at the base
        let alone = !recipe.keys().any(|k| k.starts_with("entry."))
            && recipe.get("base_sha").is_some_and(|sha| self.tags.get(tag) == Some(sha));
        let (verdict, how) = if i == 1 && alone {
            (Verdict::Current, format!("no entries on {base}: the base alone"))
        } else if i == 1 {
            (
                Verdict::MovedByHand,
                format!("{tag}'s recipe names no entry and it is not at its base: not as rhizoid assemble writes one"),
            )
        } else if moved.is_empty() && untested.is_empty() && !unknown.is_empty() {
            (Verdict::NotKnownYet, unknown.join("; "))
        } else if moved.is_empty() && untested.is_empty() {
            let or_past = if past { ", or past its tested commit" } else { "" };
            (
                Verdict::Current,
                format!(
                    "{} entries on {base}; every branch is where the tag took it{or_past}",
                    i - 1
                ),
            )
        } else {
            if !moved.is_empty() {
                untested.push(format!("{} since it was assembled", moved.join(", ")));
            }
            (Verdict::Behind, format!("{}: assemble again", untested.join("; ")))
        };
        Ok(self.finding(Check::Recipe, tag, verdict, how))
    }

    /// rhizoid's worktrees: each locked one against its tag; an unlocked one in a `rhizoid` home was left at a
    /// conflict.
    fn worktrees(&self, out: &mut Vec<Finding>) -> Result<(), RepoError> {
        // the first is the main worktree: never one assemble made
        for w in self.git.worktrees(self.repo())?.into_iter().skip(1) {
            let in_home = std::path::Path::new(&w.path)
                .parent()
                .and_then(|p| p.file_name())
                .is_some_and(|n| n == "rhizoid");
            match w.lock_reason.as_deref().and_then(assembled_for) {
                Some(tag) => out.push(self.locked(&w, tag)?),
                None if in_home && w.lock_reason.is_none() => out.push(self.finding(
                    Check::WorktreeTag,
                    "rhizoid assemble",
                    Verdict::Behind,
                    format!("{}: unlocked, left at a conflict - resolve and commit there, assemble again, then git worktree remove it", w.path),
                )),
                None => {}
            }
        }
        Ok(())
    }

    fn locked(&self, w: &Worktree, tag: &str) -> Result<Finding, RepoError> {
        let at = |verdict, how: String| {
            self.finding(Check::WorktreeTag, tag, verdict, format!("{}: {how}", w.path))
        };
        Ok(match (self.tags.get(tag), w.head.as_deref(), w.clean) {
            (None, _, _) => {
                at(Verdict::MovedByHand, format!("locked for {tag}, which was never made"))
            }
            (Some(_), None, _) | (Some(_), _, None) => {
                at(Verdict::NotKnownYet, "its folder could not be read".to_string())
            }
            (Some(_), Some(head), Some(clean)) => {
                if !self.git.tree_equal(self.repo(), head, tag)? {
                    at(
                        Verdict::MovedByHand,
                        format!("locked, but its commit's tree is not {tag}'s"),
                    )
                } else if !clean {
                    at(Verdict::MovedByHand, format!("locked, changed beyond {tag}"))
                } else {
                    at(
                        Verdict::Current,
                        format!("locked, at {tag} (rhizoid assemble --done {tag} ends it)"),
                    )
                }
            }
        })
    }
}

/// One ref a tag's list names.
struct Listed {
    kind: RefKind,
    name: String,
    /// The tag whose list names it.
    tag: String,
}

impl Listed {
    fn is_branch(&self, name: &str) -> bool {
        self.kind == RefKind::Branch && self.name == name
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RefKind {
    Branch,
    Tag,
}

impl RefKind {
    fn namespace(self) -> &'static str {
        match self {
            RefKind::Branch => "refs/heads/",
            RefKind::Tag => "refs/tags/",
        }
    }

    fn check(self) -> Check {
        match self {
            RefKind::Branch => Check::BranchOrigin,
            RefKind::Tag => Check::TagOrigin,
        }
    }

    fn plural(self) -> &'static str {
        match self {
            RefKind::Branch => "branches",
            RefKind::Tag => "tags",
        }
    }
}

/// `word` as a shell reads it: quoted when it holds anything but what needs no quoting.
fn shell_word(word: &str) -> String {
    if word.chars().all(|c| c.is_ascii_alphanumeric() || "/._-+:@".contains(c)) {
        word.to_string()
    } else {
        format!("'{}'", word.replace('\'', r"'\''"))
    }
}

/// What a recipe is of: its name, list and base.
type RecipeKey = (String, String, String);

/// A recipe's lines, by key.
type Recipe = BTreeMap<String, String>;

/// How many stray names one finding shows; the rest are counted.
const STRAYS_SHOWN: usize = 10;

/// A release's place in order: its numbers, then a release above its candidates (`-rcN`).
fn release_order(tag: &str, prefix: &str) -> (Vec<u64>, bool, u64) {
    let version = tag.strip_prefix(prefix).unwrap_or(tag);
    let (main, suffix) = version.split_once('-').unwrap_or((version, ""));
    let numbers = release_number(&format!("{prefix}{main}"), prefix).unwrap_or_default();
    let rc = suffix.strip_prefix("rc").and_then(|n| n.parse().ok());
    (numbers, rc.is_none(), rc.unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Graph;

    #[test]
    fn releases_order_by_number_and_a_release_above_its_candidates() {
        let o = |t: &str| release_order(t, "v");
        assert!(o("v6.18") > o("v6.18-rc7"));
        assert!(o("v6.18-rc7") > o("v6.18-rc3"));
        assert!(o("v6.18-rc1") > o("v6.9"));
        assert!(o("v6.10") > o("v6.9"));
        assert!(o("v6.1.12") > o("v6.1"));
        assert!(o("v6.18") > o("v2.6.39"));
    }

    #[test]
    fn the_example_kernel_graph_reads() {
        let g = Graph::parse(include_str!("../../../examples/kernel.graph.toml")).unwrap();
        assert_eq!(g.integrations.len(), 1);
        let edge = &g.integrations[0];
        assert!(edge.scheme.as_ref().unwrap().branches.iter().any(|p| p.matches("topic/panel")));
        assert!(edge.topics.iter().any(|p| p.base_of("backport/ufs/v6.12") == Some("v6.12")));
        assert!(edge.assembled.as_ref().unwrap().matches("int/walleye/ufs-off/v6.18/2"));
    }

    #[test]
    fn the_readme_example_edge_reads() {
        let readme = include_str!("../../../README.md");
        let start =
            readme.find("```toml\n[[integration]]").expect("the README shows an integration edge")
                + 8;
        let end = start + readme[start..].find("```").unwrap();
        let g = Graph::parse(&readme[start..end]).unwrap();
        assert!(g.integrations[0].assembled.as_ref().unwrap().matches("candidate/release/1"));
    }

    #[test]
    fn an_edge_names_only_its_repository_and_checks_only_what_it_is_given() {
        let g = Graph::parse("[[integration]]\nrepo = \"a/b\"\n").unwrap();
        let edge = &g.integrations[0];
        assert!(edge.scheme.is_none() && edge.topics.is_empty() && edge.assembled.is_none());
        assert!(Graph::parse("[[integration]]\nrepo = \"a/b\"\nscheme = { tags = [\"bad//\"] }")
            .unwrap_err()
            .contains("empty part"));
    }
}
