//! Outbound ports: what the core needs from git and GitHub, as traits.
//!
//! Hexagonal-style on purpose (see the canon this project keeps citing
//! itself against): the core depends on these interfaces, never on `git`/`gh`
//! directly, so the real adapter (shelling out to `gh`, per
//! `auth-via-gh`) can be swapped or, for now, simply not exist yet without
//! blocking everything that sits above it.
//!
//! No implementation lives in this crate: the adapters are in `rhizoid-cli`
//! (`GitCli` for [`GitPort`]; the GitHub one is not built yet - see the design
//! log's `design-boundary-layer` entry).

/// What Rhizoid needs from GitHub itself, independent of local git state.
pub trait GitHubPort {
    /// Fork `source` (`owner/repo`) into `org`. Returns the new fork's
    /// `owner/repo`.
    fn fork(&self, source: &str, org: &str) -> Result<String, PortError>;

    /// Fast-forward `fork`'s `branch` to match its upstream parent (GitHub's
    /// own `merge-upstream` endpoint - see the `wei-pull`/`github-merge-upstream`
    /// sources this design already cites).
    fn merge_upstream(&self, fork: &str, branch: &str) -> Result<MergeOutcome, PortError>;

    /// Whether `full_name` (`owner/repo`) exists and is reachable.
    fn repo_exists(&self, full_name: &str) -> Result<bool, PortError>;

    /// The repository `full_name` was forked from on GitHub (`owner/repo`); `None` when it is no GitHub fork.
    fn parent(&self, full_name: &str) -> Result<Option<String>, PortError>;

    /// The branch `full_name` names as its default.
    fn default_branch(&self, full_name: &str) -> Result<String, PortError>;
}

/// What Rhizoid needs from one local clone, as git's own work: rhizoid drives the git CLI for it
/// (decision `2026-11-23-standard-tools-drive-cut-or-write`), so worktrees and the rerere memory are
/// exactly the ones a person's git sees. The real adapter is `rhizoid-cli`'s `GitCli`.
pub trait GitPort {
    /// Fetch every remote, pruning the branches they no longer have (`git fetch --all --prune`).
    fn fetch_prune(&self) -> Result<(), PortError>;

    /// The commit `rev` names (a tag, a branch, a sha), or `None` when the clone has none.
    fn commit(&self, rev: &str) -> Result<Option<String>, PortError>;

    /// The commit branch `name` points at and where it was found: the local branch, else `origin`'s; `None` when
    /// neither exists.
    fn branch(&self, name: &str) -> Result<Option<(String, BranchSource)>, PortError>;

    /// The object the full ref `name` names (an annotated tag's own object, unpeeled), or `None`.
    fn object(&self, name: &str) -> Result<Option<String>, PortError>;

    /// Every ref `remote` holds (`git ls-remote`), by full name, each with the object it names, unpeeled.
    fn remote_refs(
        &self,
        remote: &str,
    ) -> Result<std::collections::BTreeMap<String, String>, PortError>;

    /// Push each `(object, full ref)` to `remote` as a ref it does not have yet, all or none (`--atomic`): a ref
    /// that is there by then refuses the whole push.
    fn push_new(&self, remote: &str, refs: &[(&str, &str)]) -> Result<(), PortError>;

    /// The tags whose names start with `prefix`.
    fn tags(&self, prefix: &str) -> Result<Vec<String>, PortError>;

    /// A tag's object sha and its message (empty for a lightweight tag).
    fn tag_object(&self, name: &str) -> Result<(String, String), PortError>;

    /// The marks of the tags held back as candidates ([`crate::candidate::MARKS`]).
    fn hold_marks(&self) -> Result<Vec<crate::candidate::Mark>, PortError>;

    /// Write `tag`'s mark: a commit of the empty tree with `message`, under [`crate::candidate::MARKS`].
    fn write_mark(&self, tag: &str, message: &str) -> Result<(), PortError>;

    /// Remove `tag`'s mark.
    fn delete_mark(&self, tag: &str) -> Result<(), PortError>;

    /// The clone's worktrees.
    fn worktrees(&self) -> Result<Vec<crate::integration::Worktree>, PortError>;

    /// Remove the worktree at `path`, locked or not, changes and all (`git worktree remove -f -f`): whether it
    /// may go is decided before.
    fn remove_worktree(&self, path: &std::path::Path) -> Result<(), PortError>;

    /// The full sha of the one commit whose sha starts with `hex`, read as a sha and never as a ref name;
    /// `None` when `hex` is not hex, names no commit, or names several objects.
    fn commit_by_sha(&self, hex: &str) -> Result<Option<String>, PortError>;

    /// Turn on the clone's shared rerere memory (`rerere.enabled` in its config), so every hand on the clone -
    /// rhizoid, a person resolving a conflict - records and replays the same resolutions.
    fn share_rerere(&self) -> Result<(), PortError>;

    /// A fresh worktree at `path`, detached at `commit` (`git worktree add --detach`).
    fn add_worktree(&self, path: &std::path::Path, commit: &str) -> Result<(), PortError>;

    /// Lock the worktree at `path` so `git worktree prune` keeps it (`git worktree lock --reason`).
    fn lock_worktree(&self, path: &std::path::Path, reason: &str) -> Result<(), PortError>;

    /// Merge `commit` into the worktree at `path` as a merge commit with `message`, rerere on.
    fn merge(
        &self,
        path: &std::path::Path,
        commit: &str,
        message: &str,
    ) -> Result<MergeResult, PortError>;

    /// The paths `commit` changed since it left `base` (`git diff --name-only base...commit`).
    fn changed_paths(&self, base: &str, commit: &str) -> Result<Vec<String>, PortError>;

    /// The commit the worktree at `path` is at.
    fn head(&self, path: &std::path::Path) -> Result<String, PortError>;

    /// An annotated tag `name` on `commit` with `message`; the tag object's sha.
    fn tag(&self, name: &str, commit: &str, message: &str) -> Result<String, PortError>;

    /// The paths whose content differs between the trees of `a` and `b`; empty when the trees are equal.
    fn tree_diff(&self, a: &str, b: &str) -> Result<Vec<String>, PortError>;

    /// A fresh worktree at `path` on a new branch `branch` made at `commit` (`git worktree add -b`).
    fn add_branch_worktree(
        &self,
        path: &std::path::Path,
        branch: &str,
        commit: &str,
    ) -> Result<(), PortError>;

    /// How many commits `to` has that `from` lacks.
    fn count(&self, from: &str, to: &str) -> Result<u64, PortError>;

    /// Where `a` and `b` meet (`git merge-base`); `None` when the clone's history holds no common commit (two
    /// histories, or a shallow clone cut above it).
    fn merge_base(&self, a: &str, b: &str) -> Result<Option<String>, PortError>;

    /// Rename the local branch `from` to `to` (`git branch -m`).
    fn rename_branch(&self, from: &str, to: &str) -> Result<(), PortError>;

    /// Whether a shallow boundary of the clone (a commit whose parents it was not given) lies in `from..to`.
    fn shallow_boundary_between(&self, from: &str, to: &str) -> Result<bool, PortError>;

    /// Delete the tag `name` (`git tag -d`).
    fn delete_tag(&self, name: &str) -> Result<(), PortError>;

    /// Commit these files (changed or new) in the worktree at `path` with `message`, and nothing else.
    fn commit_files(
        &self,
        path: &std::path::Path,
        files: &[String],
        message: &str,
    ) -> Result<(), PortError>;

    /// The paths changed in the worktree at `path`, tracked or not (`git status --porcelain`).
    fn changed_files(&self, path: &std::path::Path) -> Result<Vec<String>, PortError>;

    /// Push `branch` from the worktree at `path` to `origin`, never forced.
    fn push(&self, path: &std::path::Path, branch: &str) -> Result<(), PortError>;

    /// Push `branch` from the worktree at `path` over `origin`'s, only while `origin`'s is still at `old`
    /// (`--force-with-lease`): a commit anyone added meanwhile is never written over.
    fn push_over(&self, path: &std::path::Path, branch: &str, old: &str) -> Result<(), PortError>;

    /// A file's bytes at `rev` (`git show REV:PATH`); `None` when the revision has no such path.
    fn show(&self, rev: &str, path: &str) -> Result<Option<Vec<u8>>, PortError>;

    /// The URL of the remote `name`; `None` when the clone has no such remote.
    fn remote_url(&self, name: &str) -> Result<Option<String>, PortError>;

    /// Fetch `remote`'s (a remote's name or a URL) branch `branch`; the commit it is at.
    fn fetch_ref(&self, remote: &str, branch: &str) -> Result<String, PortError>;

    /// Push the commit `commit` to `remote`'s branch `branch`, never forced (a branch that moved elsewhere refuses).
    fn push_ref(&self, commit: &str, remote: &str, branch: &str) -> Result<(), PortError>;

    /// Fetch `remote` with one refspec (`+SRC:DST`), its tags not followed: into a namespace of rhizoid's own.
    fn fetch_into(&self, remote: &str, refspec: &str) -> Result<(), PortError>;

    /// The refs under `namespace`, without it, each with the commit it names (a tag peeled).
    fn refs_under(&self, namespace: &str) -> Result<Vec<(String, String)>, PortError>;

    /// Push the tag `name` to `remote`, never forced.
    fn push_tag(&self, remote: &str, name: &str) -> Result<(), PortError>;

    /// The clone's remotes, each with its fetch URL.
    fn remotes(&self) -> Result<Vec<(String, String)>, PortError>;

    /// Whether `a` is an ancestor of `b` (or the same commit).
    fn is_ancestor(&self, a: &str, b: &str) -> Result<bool, PortError>;

    /// Delete the local branch `name` (`git branch -D`).
    fn delete_branch(&self, name: &str) -> Result<(), PortError>;

    /// Rebase the worktree's branch onto `onto`, keeping authorship and never signing; at a conflict the
    /// worktree is left mid-rebase.
    fn rebase(&self, path: &std::path::Path, onto: &str) -> Result<RebaseResult, PortError>;

    /// `git format-patch --cover-letter -vN --base=BASE` of `range` into `out`, with `--range-diff` against
    /// the previous version when given; the files written, in order.
    fn format_patch(
        &self,
        path: &std::path::Path,
        patches: &FormatPatch,
    ) -> Result<Vec<String>, PortError>;
}

/// How a rebase ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RebaseResult {
    /// Every commit was replayed.
    Done,
    /// It stopped replaying this commit, with these paths in conflict.
    Conflict {
        /// The commit it could not replay.
        commit: String,
        /// Its subject.
        subject: String,
        /// The unmerged paths.
        paths: Vec<String>,
    },
}

/// What `format_patch` is asked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FormatPatch {
    /// The commits: `BASE..TIP`.
    pub range: String,
    /// The series version (`-vN`).
    pub version: u32,
    /// The base commit (`--base`).
    pub base: String,
    /// The previous version's commits (`PREV_BASE..PREV_TIP`), for `--range-diff`.
    pub range_diff: Option<String>,
    /// The folder the files go in.
    pub out: std::path::PathBuf,
}

/// Running the commands a user configures (checks, recipients): rhizoid knows them only as argv and exit code.
pub trait CommandPort {
    /// Run `argv` in `dir`; its exit code (`None`: killed by a signal) and what it printed, stdout then stderr.
    fn run(
        &self,
        argv: &[String],
        dir: &std::path::Path,
    ) -> Result<(Option<i32>, String, String), PortError>;
}

/// Where a branch was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum BranchSource {
    /// The clone's own branch.
    Local,
    /// `origin`'s, as last fetched: the clone has no branch of that name.
    Origin,
}

/// How one merge into a worktree ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeResult {
    /// The merge commit was made; `by_rerere` when a conflict was resolved from rerere's memory.
    Merged {
        /// A conflict came up and every path of it was resolved from a recorded resolution.
        by_rerere: bool,
    },
    /// The commit was already in the worktree's history: nothing was merged.
    AlreadyContained,
    /// The merge stopped with these paths still in conflict; the worktree is left mid-merge.
    Conflict {
        /// The unmerged paths.
        paths: Vec<String>,
    },
}

/// The result of a `merge_upstream` call: whether anything actually changed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MergeOutcome {
    /// The tracking branch was already level with upstream.
    AlreadyUpToDate,
    /// The tracking branch was fast-forwarded to this new commit.
    FastForwarded { new_commit: String },
}

/// A failure from either port. Deliberately coarse for now - this is a
/// boundary the real adapter will need to refine once it exists.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PortError(pub String);

impl std::fmt::Display for PortError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for PortError {}
