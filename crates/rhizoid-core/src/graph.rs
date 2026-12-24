//! The graph file: the edges of one repository graph, read once at the edge into types that hold the rules.
//!
//! A follower's own pin files say which release it follows; they do not say which repositories follow
//! which source, nor what a source's tags look like. That is what `rhizoid.graph.toml` says, and nothing
//! more: a name misspelled, a pin that reads two ways, a repository that is not `owner/repo` is refused
//! here, not found out later in a check.

use schemars::JsonSchema;
use serde::Deserialize;
use std::collections::BTreeMap;
use std::fmt;

/// Where the graph file's schema is in rhizoid's repository: generated from [`Graph`], held to it by a test.
pub const SCHEMA_FILE: &str = "schema/rhizoid.graph.schema.json";

/// The graph file's schema at this release's tag (`vX.Y.Z`), as raw GitHub serves it: what a graph rhizoid writes
/// names on its first line.
pub fn schema_url() -> String {
    schema_from_types::raw_url(
        env!("CARGO_PKG_REPOSITORY"),
        &format!("v{}", env!("CARGO_PKG_VERSION")),
        SCHEMA_FILE,
    )
}

/// `text` with its first line naming the graph's schema at this release: a line naming another is replaced, the rest
/// kept as it was.
pub fn named(text: &str) -> String {
    schema_from_types::named(schema_from_types::Format::Toml, text, &schema_url())
        .expect("a TOML file takes a schema line")
}

/// A repository as GitHub names it: `owner/repo`, nothing else.
#[derive(
    Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Deserialize, serde::Serialize, JsonSchema,
)]
#[serde(try_from = "String")]
#[schemars(extend("pattern" = REPO_NAME_PATTERN))]
pub struct RepoName(String);

/// What a repository name looks like, as [`RepoName`]'s `try_from` takes it: two parts of letters, digits, `-`, `_`
/// and `.`, neither starting with `-` nor all dots - the schema says the first; the rest only rhizoid refuses.
const REPO_NAME_PATTERN: &str = "^[A-Za-z0-9_.][A-Za-z0-9_.-]*/[A-Za-z0-9_.][A-Za-z0-9_.-]*$";

impl RepoName {
    /// The name as `owner/repo`.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl TryFrom<String> for RepoName {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        let ok = match s.split_once('/') {
            Some((o, r)) => [o, r].iter().all(|p| {
                !p.is_empty()
                    && !p.starts_with('-')
                    && !p.chars().all(|c| c == '.')
                    && p.chars().all(|c| c.is_ascii_alphanumeric() || "-_.".contains(c))
            }),
            None => false,
        };
        if ok {
            Ok(RepoName(s))
        } else {
            Err(format!("`{s}` is not a repository name (owner/repo)"))
        }
    }
}

impl fmt::Display for RepoName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Where a git remote is: a GitHub `owner/repo`, or any URL or path git can ask.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub enum Remote {
    /// A repository on GitHub.
    GitHub(RepoName),
    /// Any other place `git ls-remote` accepts.
    Url(String),
}

impl Remote {
    /// What to give `git ls-remote`.
    pub fn url(&self) -> String {
        match self {
            Remote::GitHub(n) => format!("https://github.com/{n}"),
            Remote::Url(u) => u.clone(),
        }
    }
}

impl TryFrom<String> for Remote {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        if s.starts_with('-') {
            Err(format!("`{s}` starts with a dash: git would read it as an option"))
        } else if s.contains("://") || s.starts_with('/') || s.starts_with('.') {
            Ok(Remote::Url(s))
        } else {
            RepoName::try_from(s).map(Remote::GitHub)
        }
    }
}

impl fmt::Display for Remote {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Remote::GitHub(n) => write!(f, "{n}"),
            Remote::Url(u) => write!(f, "{u}"),
        }
    }
}

fn default_rev() -> Rev {
    Rev("origin/main".to_string())
}
fn default_tag_prefix() -> String {
    "v".to_string()
}
fn default_part_file() -> String {
    "tables.toml".to_string()
}
fn default_items() -> String {
    "data/upstream_items.json".to_string()
}
fn default_own_key() -> String {
    "own".to_string()
}
fn default_why_key() -> String {
    "why".to_string()
}
/// The mover an edge names when it names none: `rhizoid bump`, which moves only the pins naming it.
pub const BUMP_MOVER: &str = "rhizoid-bump";
fn default_moved_by() -> String {
    BUMP_MOVER.to_string()
}

/// The whole graph: the revision every clone is read at, where clones differ from their names, and the edges by kind.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(title = "rhizoid.graph.toml")]
pub struct Graph {
    /// The revision each clone is read at (`origin/main`).
    #[serde(default = "default_rev")]
    pub rev: Rev,
    /// Where a clone lives under the root when it is not `owner/repo`.
    #[serde(default)]
    pub clones: BTreeMap<RepoName, String>,
    /// Sources that give files to followers by a pin file.
    #[serde(default, rename = "slice")]
    pub slices: Vec<Slice>,
    /// Device layers: a source pinned by a release, whose contract has one reader.
    #[serde(default, rename = "layer")]
    pub layers: Vec<Layer>,
    /// Tools pinned at a release of their source.
    #[serde(default, rename = "tool")]
    pub tools: Vec<Tool>,
    /// Forks whose tracking branch should be their upstream's head.
    #[serde(default, rename = "fork")]
    pub forks: Vec<Fork>,
    /// The GitHub org or user a new cutting is forked into when `add` names none.
    #[serde(default)]
    pub fork_org: Option<String>,
    /// Repositories whose branches are assembled into tags: their names, topics, and what assemble made.
    #[serde(default, rename = "integration")]
    pub integrations: Vec<crate::integration::Integration>,
    /// How `bump now` finishes what it moved.
    #[serde(default)]
    pub bump: BumpSettings,
    /// Tables of pins the graph covers whole: every key an edge, or named unpinned with a why.
    #[serde(default, rename = "pins")]
    pub pin_tables: Vec<PinTable>,
    /// Sources kept as they were at a build, by an exact commit, under a local tag: read, never moved or built on.
    #[serde(default, rename = "reference")]
    pub references: Vec<Reference>,
}

/// A source kept as it was at a build (decision 2026-11-23-reference-edge): a vendor kernel, busybox, an AOSP piece -
/// any repository, any source. Its local tag must peel to `commit`; `status --fetch` makes a missing tag from `url` and
/// `ref`, and never moves one. No pin and no fork: bump, update and send-back never read it, and assemble refuses it
/// as a base or an entry.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Reference {
    /// The clone it lives in (a `[clones]` key, or `owner/repo`).
    pub repo: RepoName,
    /// What it is, in a word or two (`android-walleye`).
    pub name: String,
    /// Where it comes from.
    pub url: String,
    /// The upstream tag or branch at the build.
    #[serde(rename = "ref")]
    pub reference: String,
    /// The exact commit: the check.
    pub commit: String,
    /// The local tag that holds it (`reference/android-walleye/BUILD`).
    pub tag: String,
    /// Why it is kept.
    pub why: String,
    /// Fetch only this many commits of history.
    #[serde(default)]
    pub depth: Option<u32>,
}

impl Reference {
    /// The commands that make its missing tag in its clone, each value quoted for a shell: the fetch, then the tag
    /// made at the commit and only when absent (which fails when the fetch did not bring that commit).
    pub fn fetch_command(&self) -> String {
        let q = |s: &str| format!("'{}'", s.replace('\'', r"'\''"));
        let depth = self.depth.map_or(String::new(), |d| format!(" --depth {d}"));
        format!(
            "git fetch --no-tags --no-recurse-submodules{depth} -- {} {} && git update-ref {} {} {}",
            q(&self.url),
            q(&self.reference),
            q(&format!("refs/tags/{}", self.tag)),
            self.commit,
            "0".repeat(self.commit.len())
        )
    }

    /// Why the graph cannot hold it, if it cannot.
    fn invalid(&self) -> Option<String> {
        // lowercase, as git prints it: the check compares it with what git says
        let hex = |s: &str| {
            (s.len() == 40 || s.len() == 64)
                && s.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        };
        let plain = |s: &str| {
            !s.trim().is_empty() && !s.starts_with('-') && !s.contains(char::is_whitespace)
        };
        if !hex(&self.commit) {
            return Some(format!("commit {:?} is not a whole sha in lowercase hex", self.commit));
        }
        for (field, value) in
            [("url", &self.url), ("ref", &self.reference), ("tag", &self.tag), ("name", &self.name)]
        {
            if !plain(value) {
                return Some(format!(
                    "{field} {value:?} is empty, has a space or starts with a dash"
                ));
            }
        }
        // a ref that is a refspec (`a:b`, `+a`) would write a ref of the clone itself; a tag must be a ref name
        for (field, value) in [("ref", &self.reference), ("tag", &self.tag), ("name", &self.name)] {
            if !ref_name(value) {
                return Some(format!("{field} {value:?} is not a plain ref name (no : + * ? [ \\ ^ ~ .. @{{ or .lock)"));
            }
        }
        if self.why.trim().is_empty() {
            return Some("says no why".to_string());
        }
        (self.depth == Some(0)).then(|| "depth 0 is no history: leave it out for all".to_string())
    }
}

/// A follower's table of pins, covered whole (decision 2026-11-23-every-pin-one-pushed-mover (3)): each key is a
/// `[[tool]]` edge's, or named in `unpinned` with why it is not pinned - a key that is neither is a pin no mover
/// moves.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct PinTable {
    /// The repository whose file it is.
    pub follower: RepoName,
    /// The file (TOML).
    pub file: String,
    /// The table's dotted path in it (`tools`, `dependencies`).
    pub table: String,
    /// Only the entries that name a `git` source count (a Cargo.toml's git dependencies).
    #[serde(default)]
    pub git_only: bool,
    /// The keys that are not pinned, each with why (`land = "pins a git rev"`).
    #[serde(default)]
    pub unpinned: BTreeMap<String, String>,
}

impl PinTable {
    /// The table's dotted path, its parts (checked when the graph was read).
    pub fn path(&self) -> Vec<String> {
        key_path(&self.table).unwrap_or_default()
    }
}

/// The graph's `[bump]` table.
#[derive(Debug, Clone, Default, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct BumpSettings {
    /// The command that lands a pushed bump branch through the follower's checks (argv, run in the bump's worktree on
    /// its branch, once its pull request is open), for `bump now --land`: `["land"]`.
    #[serde(default)]
    pub land: Option<Vec<String>>,
}

impl Graph {
    /// Read a graph file's text; a misspelled key or a malformed name is an error naming it.
    pub fn parse(text: &str) -> Result<Graph, String> {
        let graph: Graph = toml::from_str(text).map_err(|e| e.to_string())?;
        for (repo, path) in &graph.clones {
            let plain = !path.is_empty()
                && !path.starts_with('/')
                && !path.starts_with('-')
                && !path.split('/').any(|p| p == "..");
            if !plain {
                return Err(format!(
                    "the clone of {repo} is at `{path}`: a folder under the root, no `..`"
                ));
            }
        }
        for f in &graph.forks {
            if let Some(a) = f.added.as_deref().filter(|a| *a != "add" && *a != "import") {
                return Err(format!("fork {}: added is \"add\" or \"import\", not {a:?}", f.fork));
            }
            if f.patches.as_deref() == Some("") {
                return Err(format!("fork {}: patches names a branch, or \"integration\"", f.fork));
            }
        }
        let movers = graph.tools.iter().map(|t| (t.name.clone(), &t.moved_by));
        let movers = movers.chain(graph.slices.iter().map(|s| (s.source.to_string(), &s.moved_by)));
        for (edge, mover) in movers {
            if mover.trim().is_empty() {
                return Err(format!(
                    "{edge}: moved_by names the one job that moves its pins, not nothing"
                ));
            }
        }
        for p in &graph.pin_tables {
            key_path(&p.table)
                .map_err(|e| format!("pins {} {}: table: {e}", p.follower, p.file))?;
            if let Some((key, _)) = p.unpinned.iter().find(|(_, why)| why.trim().is_empty()) {
                return Err(format!("pins {} {}: unpinned {key} says no why", p.follower, p.file));
            }
        }
        let mut tags = std::collections::BTreeSet::new();
        for r in &graph.references {
            if let Some(why) = r.invalid() {
                return Err(format!("reference {}: {why}", r.name));
            }
            if !tags.insert((r.repo.clone(), r.tag.clone())) {
                return Err(format!(
                    "reference {}: the tag {} in {} is another reference's too",
                    r.name, r.tag, r.repo
                ));
            }
        }
        if graph.bump.land.as_ref().is_some_and(|l| l.is_empty()) {
            return Err("[bump] land is a command: argv, not empty".to_string());
        }
        Ok(graph)
    }

    /// The folder a repository's clone is in, relative to the root.
    pub fn clone_path<'a>(&'a self, repo: &'a RepoName) -> &'a str {
        self.clones.get(repo).map(String::as_str).unwrap_or(repo.as_str())
    }
}

/// A source whose files its followers take by a pin file (idealkb's way): the pin names a release,
/// `own` the files the follower keeps for itself, and one file carries a marked part of the source's.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Slice {
    /// The repository that gives.
    pub source: RepoName,
    /// The follower's pin file (`version`, `own`).
    pub pin: String,
    /// What a release tag of the source starts with.
    #[serde(default = "default_tag_prefix")]
    pub tag_prefix: String,
    /// The word in `MARKER:begin` and `MARKER:end` lines around the source's part of `part_file`.
    pub marker: Marker,
    /// The file that holds a marked part.
    #[serde(default = "default_part_file")]
    pub part_file: String,
    /// The follower's file of upstream items, which say a changed own file is on its way up.
    #[serde(default = "default_items")]
    pub items: String,
    /// The pin file's list of files the follower keeps as its own.
    #[serde(default = "default_own_key")]
    pub own_key: String,
    /// The pin file's table of why each own file is kept: a reason (the file is declared own), or
    /// `upstream:ITEM` (it is on its way up, as an upstream item would say).
    #[serde(default = "default_why_key")]
    pub why_key: String,
    /// The one job that moves this edge's pins (decision 2026-11-23-every-pin-one-pushed-mover): `rhizoid bump`
    /// moves only those naming `rhizoid-bump`, and lists the rest.
    #[serde(default = "default_moved_by")]
    pub moved_by: String,
    /// A command a bump must pass before it is committed (argv, run in the follower's worktree once laid).
    #[serde(default)]
    pub gate: Option<Vec<String>>,
    /// The repositories that follow.
    pub followers: Vec<RepoName>,
}

/// A layer a repository pins by a release of a source, whose contract has one home: the owner, which gives it and reads it.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    /// The follower's pin file (`source`, `version` or `template`).
    pub pin: String,
    /// The source when the pin names none.
    pub default_source: RepoName,
    /// The repository that gives the layer and reads its contract: where a follower should pin it.
    pub owner: RepoName,
    /// The owner's file that holds the layer's part.
    pub part: String,
    /// The marker around the layer's part, in the owner's file and in each follower's.
    pub marker: Marker,
    /// What a release tag of the owner starts with.
    #[serde(default = "default_tag_prefix")]
    pub tag_prefix: String,
    /// The follower's file that carries the part.
    #[serde(default = "default_part_file")]
    pub file: String,
    /// The repositories that follow.
    pub followers: Vec<RepoName>,
}

/// Where a tool's pinned version is written in the follower.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PinRead {
    /// A dotted key of a TOML file (`tools.lpoco`).
    Key(Vec<String>),
    /// A line of a file: this text before the version and this after it.
    Line {
        /// The line's text before the version.
        before: String,
        /// The line's text after the version.
        after: String,
    },
}

/// A file of the source listing the repositories whose pin a job moves.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Listing {
    /// The repository that holds the list.
    pub repo: RepoName,
    /// The file, one repository name per line.
    pub file: String,
}

/// One entry of a `[[tool]]` edge's `sha256` as it is written: where the pin file holds it (`key` or `line`), and
/// what of the release it is the sha256 of (`asset` or `path`).
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(transform = one_place_one_origin)]
struct RawChecksum {
    /// A dotted key of the pin file (TOML) that holds the sum.
    key: Option<String>,
    /// The whole line of the pin file that holds it, with one `{sha256}` where it is.
    line: Option<String>,
    /// The name of the release's asset.
    asset: Option<String>,
    /// A file of the source, as the release's tag holds it.
    path: Option<String>,
}

/// A sum is written in one place and is of one thing.
pub(crate) fn one_place_one_origin(schema: &mut schemars::Schema) {
    schema.insert(
        "allOf".to_string(),
        serde_json::json!([
            { "oneOf": [{ "required": ["key"] }, { "required": ["line"] }] },
            { "oneOf": [{ "required": ["asset"] }, { "required": ["path"] }] },
        ]),
    );
}

/// What a release's sha256 is of.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum SumOf {
    /// A release asset of this name.
    Asset(String),
    /// The file at this path of the source, at the release's tag.
    Path(String),
}

impl fmt::Display for SumOf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            SumOf::Asset(name) => write!(f, "asset {name}"),
            SumOf::Path(path) => write!(f, "path {path}"),
        }
    }
}

/// A sha256 a tool pin holds beside its version, moved with it in one commit.
#[derive(Debug, Clone, PartialEq)]
pub struct Checksum {
    /// Where the pin file holds it: a key, or a line with the sum where a version would stand.
    pub read: PinRead,
    /// What of the release it is the sha256 of.
    pub of: SumOf,
}

impl Checksum {
    /// The place as the graph writes it: the dotted key, or the line with `{sha256}`.
    pub fn at(&self) -> String {
        match &self.read {
            PinRead::Key(path) => path.join("."),
            PinRead::Line { before, after } => format!("{before}{{sha256}}{after}"),
        }
    }
}

impl TryFrom<RawChecksum> for Checksum {
    type Error = String;
    fn try_from(r: RawChecksum) -> Result<Checksum, String> {
        let read = match (r.key, r.line) {
            (Some(k), None) => PinRead::Key(key_path(&k).map_err(|e| format!("sha256: {e}"))?),
            (None, Some(l)) => match l.split_once("{sha256}") {
                Some((before, after)) if !after.contains("{sha256}") && !l.contains('\n') => {
                    PinRead::Line { before: before.to_string(), after: after.to_string() }
                }
                _ => {
                    return Err(format!(
                        "sha256: `line` is one line with one {{sha256}} in it, not {l:?}"
                    ))
                }
            },
            _ => return Err("sha256: give exactly one of `key` and `line`".to_string()),
        };
        let of = match (r.asset, r.path) {
            (Some(a), None) => {
                if a.is_empty() || a.contains(|c: char| c == '/' || c.is_whitespace()) {
                    return Err(format!("sha256: {a:?} is not an asset's name"));
                }
                SumOf::Asset(a)
            }
            (None, Some(p)) => {
                let climbs = p.starts_with('/') || p.split('/').any(|s| s == "..");
                if p.is_empty() || climbs {
                    return Err(format!("sha256: path {p:?} is a file of the source, no `..`"));
                }
                SumOf::Path(p)
            }
            _ => return Err("sha256: give exactly one of `asset` and `path`".to_string()),
        };
        Ok(Checksum { read, of })
    }
}

/// One entry of a `[[tool]]` edge's `copies` as it is written.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
struct RawCopy {
    /// The follower's files that hold the line: a git glob (`parts/*.toml`; `**/` for any depth).
    file: String,
    /// The whole line, with one `{version}` where the pinned release is.
    line: String,
}

/// Where else a tool pin's release is written in the follower: each file the glob names holds a line of this shape.
#[derive(Debug, Clone, PartialEq)]
pub struct DeclaredCopy {
    /// The git glob of the files, relative to the follower's root.
    pub file: String,
    /// The line's text before the version.
    pub before: String,
    /// The line's text after the version.
    pub after: String,
}

impl DeclaredCopy {
    /// The release `line` names, when it has this shape: one word between the two texts.
    pub fn version<'l>(&self, line: &'l str) -> Option<&'l str> {
        let inner = line.strip_prefix(self.before.as_str())?.strip_suffix(self.after.as_str())?;
        let word = !inner.is_empty() && !inner.contains(|c: char| c.is_whitespace() || c == '"');
        word.then_some(inner)
    }

    /// The line naming `version`.
    pub fn line_at(&self, version: &str) -> String {
        format!("{}{version}{}", self.before, self.after)
    }
}

impl TryFrom<RawCopy> for DeclaredCopy {
    type Error = String;
    fn try_from(r: RawCopy) -> Result<DeclaredCopy, String> {
        let climbs = r.file.starts_with('/') || r.file.split('/').any(|p| p == "..");
        if r.file.is_empty() || climbs {
            return Err(format!(
                "copies: file {:?} is a glob of files in the follower, no `..`",
                r.file
            ));
        }
        match r.line.split_once("{version}") {
            Some((before, after)) if !after.contains("{version}") && !r.line.contains('\n') => {
                Ok(DeclaredCopy {
                    file: r.file,
                    before: before.to_string(),
                    after: after.to_string(),
                })
            }
            _ => Err(format!(
                "copies: `line` is one line with one {{version}} in it, not {:?}",
                r.line
            )),
        }
    }
}

/// A `[[tool]]` edge as it is written. Its schema says the fields and that a pin is read one way, `key` or `line`;
/// what holds between the rest (`value` only with `key`, one `N` in `tag_suffix`, a gate that is not empty) rhizoid
/// checks when it reads the edge.
#[derive(Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
#[schemars(transform = one_way_read)]
struct RawTool {
    name: String,
    source: RepoName,
    tag_prefix: String,
    pin: String,
    key: Option<String>,
    rev_key: Option<String>,
    line: Option<String>,
    value: Option<String>,
    tag_suffix: Option<String>,
    gate: Option<Vec<String>>,
    #[serde(default)]
    also: Vec<String>,
    listed_in: Option<Listing>,
    #[serde(default = "default_moved_by")]
    moved_by: String,
    #[serde(default)]
    copies: Vec<RawCopy>,
    #[serde(default)]
    sha256: Vec<RawChecksum>,
    followers: Vec<RepoName>,
}

/// A tool pinned at a release of its source.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(try_from = "RawTool")]
pub struct Tool {
    /// The tool's name, as the report says it.
    pub name: String,
    /// The repository whose tags are its releases.
    pub source: RepoName,
    /// What a release tag starts with.
    pub tag_prefix: String,
    /// The follower's file that holds the pin.
    pub pin: String,
    /// How the version is read from that file.
    pub read: PinRead,
    /// A cutting's releases: tags PREFIX + release + this suffix with its number (`-cut.N`), ordered by release, then N.
    pub tag_suffix: Option<String>,
    /// What a `key` holds around the version (`lpoco-attended-v{version}` for a Cargo git tag): before and after.
    pub value: (String, String),
    /// A second key of the same file that holds the commit the release's tag peels to (`tools.land.rev`): `status`
    /// and `bump` read it with the version and move both in one commit.
    pub rev_key: Option<Vec<String>>,
    /// Other lines of the follower that name the release the pin does (a data file's `#:schema` line): `status`
    /// reads them all, and `bump` moves them with the pin in one commit.
    pub copies: Vec<DeclaredCopy>,
    /// The sha256 sums the pin file holds beside the version (a release asset's, a source file's): `status` compares
    /// each with the pinned release's, and `bump` moves them with the version in one commit.
    pub sha256: Vec<Checksum>,
    /// A command a bump must pass before it is committed (argv, run in the follower's worktree): an attended pin's check.
    pub gate: Option<Vec<String>>,
    /// Files the gate may change, committed with the pin (a Cargo.lock that `cargo check` rewrites for a new tag).
    pub also: Vec<String>,
    /// A list of the repositories whose pin a job moves; a follower not on it moves its pin by hand.
    pub listed_in: Option<Listing>,
    /// The one job that moves its pins: `rhizoid bump` moves only those naming `rhizoid-bump`.
    pub moved_by: String,
    /// The repositories that pin it.
    pub followers: Vec<RepoName>,
}

/// A pin is read one way: by `key` or by `line`, never both nor neither.
pub(crate) fn one_way_read(schema: &mut schemars::Schema) {
    schema.insert(
        "oneOf".to_string(),
        serde_json::json!([{ "required": ["key"] }, { "required": ["line"] }]),
    );
}

/// A `[[tool]]` edge's schema is that of the fields it is written with; [`Tool`] is what they mean once checked.
impl JsonSchema for Tool {
    fn schema_name() -> std::borrow::Cow<'static, str> {
        "Tool".into()
    }
    fn json_schema(generator: &mut schemars::SchemaGenerator) -> schemars::Schema {
        RawTool::json_schema(generator)
    }
}

impl TryFrom<RawTool> for Tool {
    type Error = String;
    fn try_from(r: RawTool) -> Result<Tool, String> {
        let read = match (r.key, r.line) {
            (Some(k), None) => {
                PinRead::Key(key_path(&k).map_err(|e| format!("tool {}: {e}", r.name))?)
            }
            (None, Some(l)) => match l.split_once("{version}") {
                Some((b, a)) => PinRead::Line { before: b.to_string(), after: a.to_string() },
                None => return Err(format!("tool {}: `line` has no {{version}} in it", r.name)),
            },
            _ => return Err(format!("tool {}: give exactly one of `key` and `line`", r.name)),
        };
        let value = match (&read, r.value.as_deref()) {
            (_, None) => (String::new(), String::new()),
            (PinRead::Key(_), Some(v)) => match v.split_once("{version}") {
                Some((b, a)) if !a.contains("{version}") => (b.to_string(), a.to_string()),
                _ => return Err(format!("tool {}: `value` needs one {{version}}", r.name)),
            },
            (PinRead::Line { .. }, Some(_)) => {
                return Err(format!(
                    "tool {}: `value` goes with `key`; a `line` says its own",
                    r.name
                ))
            }
        };
        let rev_key = match (&read, r.rev_key.as_deref()) {
            (_, None) => None,
            (PinRead::Key(k), Some(rk)) => {
                let path = key_path(rk).map_err(|e| format!("tool {}: {e}", r.name))?;
                if path == *k {
                    return Err(format!("tool {}: `rev_key` is the `key` itself", r.name));
                }
                Some(path)
            }
            (PinRead::Line { .. }, Some(_)) => {
                return Err(format!("tool {}: `rev_key` goes with `key`, not `line`", r.name))
            }
        };
        if let Some(s) = &r.tag_suffix {
            let fits = s.matches('N').count() == 1 && !s.starts_with('N');
            if !fits {
                return Err(format!(
                    "tool {}: tag_suffix has one N, after some text (-cut.N)",
                    r.name
                ));
            }
        }
        if r.gate.as_ref().is_some_and(|g| g.is_empty()) {
            return Err(format!("tool {}: `gate` is a command: argv, not empty", r.name));
        }
        let copies = r
            .copies
            .into_iter()
            .map(|c| DeclaredCopy::try_from(c).map_err(|e| format!("tool {}: {e}", r.name)))
            .collect::<Result<Vec<_>, _>>()?;
        let sha256 = checksums(r.sha256, &read, rev_key.as_deref())
            .map_err(|e| format!("tool {}: {e}", r.name))?;
        Ok(Tool {
            name: r.name,
            source: r.source,
            tag_prefix: r.tag_prefix,
            pin: r.pin,
            read,
            value,
            rev_key,
            copies,
            sha256,
            tag_suffix: r.tag_suffix,
            gate: r.gate,
            also: r.also,
            listed_in: r.listed_in,
            moved_by: r.moved_by,
            followers: r.followers,
        })
    }
}

/// An edge's `sha256`, each sum in a place of its own, none the version's or the commit's.
fn checksums(
    raw: Vec<RawChecksum>,
    version: &PinRead,
    rev_key: Option<&[String]>,
) -> Result<Vec<Checksum>, String> {
    let mut sums: Vec<Checksum> = Vec::new();
    for sum in raw {
        let sum = Checksum::try_from(sum)?;
        let taken = sum.read == *version
            || rev_key.is_some_and(|k| matches!(&sum.read, PinRead::Key(p) if p == k))
            || sums.iter().any(|s| s.read == sum.read);
        if taken {
            return Err(format!("sha256: {} is another value's place", sum.at()));
        }
        sums.push(sum);
    }
    Ok(sums)
}

/// A TOML dotted key's parts: `a.b.c`, a part in quotes kept whole (`patch."https://github.com/o/r".pkg.tag`).
fn key_path(key: &str) -> Result<Vec<String>, String> {
    let mut parts = Vec::new();
    let mut rest = key.trim();
    loop {
        let (part, after) = match rest.chars().next() {
            Some(q @ ('"' | '\'')) => {
                let end = rest[1..]
                    .find(q)
                    .ok_or_else(|| format!("key {key:?}: a quote is not closed"))?;
                (rest[1..=end].to_string(), &rest[end + 2..])
            }
            _ => {
                let end = rest.find('.').unwrap_or(rest.len());
                (rest[..end].trim().to_string(), &rest[end..])
            }
        };
        if part.is_empty() {
            return Err(format!("key {key:?} has an empty part"));
        }
        parts.push(part);
        let after = after.trim_start();
        match after.strip_prefix('.') {
            Some(next) => rest = next.trim_start(),
            None if after.is_empty() => return Ok(parts),
            None => return Err(format!("key {key:?}: something after a quoted part")),
        }
    }
}

/// A fork and the upstream its tracking branch should equal.
#[derive(Debug, Clone, PartialEq, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Fork {
    /// The fork.
    pub fork: Remote,
    /// The fork's tracking branch (its HEAD when none).
    pub branch: Option<String>,
    /// Where it came from.
    pub upstream: Remote,
    /// The upstream's branch (its HEAD when none).
    pub upstream_branch: Option<String>,
    /// For a cutting, where its changes live: one branch (`rhizoid/patch` when the cutting names none) or
    /// `"integration"`, the topic branches the repository's `[[integration]]` edge assembles.
    #[serde(default)]
    pub patches: Option<String>,
    /// For a one-branch cutting consumed by its releases (a Cargo git tag): the prefix of the upstream's release tags
    /// (`lpoco-v`). `update ... now` then tags the patch tip RELEASE-cut.N when it moved since its newest cut tag.
    #[serde(default)]
    pub cut_tags: Option<String>,
    /// For an integration cutting, whose releases its topics are on (`torvalds/linux`): what it tracks, in place
    /// of a branch.
    #[serde(default)]
    pub tracks: Option<String>,
    /// For a cutting, how it came to rhizoid: `"add"` (forked by rhizoid) or `"import"` (a fork adopted).
    #[serde(default)]
    pub added: Option<String>,
}

/// A git revision as the graph names it (`origin/main`): something `git rev-parse` reads, never an option.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct Rev(String);

impl TryFrom<String> for Rev {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        if s.is_empty()
            || s.starts_with('-')
            || s.chars().any(|c| c.is_whitespace() || c.is_control())
        {
            Err(format!("`{s}` is not a revision"))
        } else {
            Ok(Rev(s))
        }
    }
}

impl std::ops::Deref for Rev {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Rev {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The word in `MARKER:begin` and `MARKER:end` lines: not empty, or every line would begin a part.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, JsonSchema)]
#[serde(try_from = "String")]
pub struct Marker(String);

impl TryFrom<String> for Marker {
    type Error = String;
    fn try_from(s: String) -> Result<Self, String> {
        if s.is_empty() || s.chars().any(|c| c.is_whitespace() || c.is_control()) {
            Err(format!("`{s}` is not a marker (a word, no spaces)"))
        } else {
            Ok(Marker(s))
        }
    }
}

impl std::ops::Deref for Marker {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for Marker {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// Whether `s` is a plain ref name, as git check-ref-format allows one and nothing a refspec or a revision reads
/// differently: no `:`, `+`, `*`, `?`, `[`, `\`, `^`, `~`, control character, `..`, `@{`, `//`, and no part that
/// starts with `.` or ends with `.lock`, and no `/` or `.` at the end.
pub fn ref_name(s: &str) -> bool {
    !s.is_empty()
        && !s.chars().any(|c| ":+*?[\\^~".contains(c) || c.is_control() || c == ' ')
        && !s.contains("..")
        && !s.contains("@{")
        && !s.contains("//")
        && !s.ends_with('/')
        && !s.ends_with('.')
        && s != "@"
        && s.split('/').all(|p| !p.starts_with('.') && !p.ends_with(".lock"))
}

#[cfg(test)]
mod schema_tests {
    use super::*;

    /// The canon's practice schema-from-the-types: the committed schema of the graph file is what [`Graph`]
    /// generates (`UPDATE_SCHEMAS=1 cargo test` renews it).
    #[test]
    fn the_schema_of_the_graph_file_is_fresh() {
        schema_from_types::hold::<Graph>(&format!("../../{SCHEMA_FILE}"));
    }

    #[test]
    fn a_graph_named_once_keeps_one_line_naming_this_release() {
        let url = schema_url();
        assert!(
            url.starts_with("https://raw.githubusercontent.com/git-rhizoid/rhizoid/v"),
            "{url}"
        );
        assert!(url.ends_with("/schema/rhizoid.graph.schema.json"), "{url}");
        let first = named("rev = \"origin/main\"\n");
        assert_eq!(first, format!("#:schema {url}\nrev = \"origin/main\"\n"));
        assert_eq!(named(&first), first, "named again: the same");
        let old = "#:schema https://raw.githubusercontent.com/git-rhizoid/rhizoid/v0.0.1/x.json\nrev = \"a\"\n";
        assert_eq!(
            named(old),
            format!("#:schema {url}\nrev = \"a\"\n"),
            "an older release's line renewed"
        );
        assert!(Graph::parse(&first).is_ok(), "the line is a comment to TOML");
    }
}

#[cfg(test)]
mod ref_name_tests {
    use super::*;

    #[test]
    fn only_a_plain_ref_name_passes() {
        for ok in [
            "build-1",
            "refs/tags/v1",
            "android-msm-wahoo-4.4",
            "reference/android-walleye/QQ3A.200805",
        ] {
            assert!(ref_name(ok), "{ok}");
        }
        for bad in [
            "v1:refs/tags/x",
            "+v1",
            "a*",
            "x~1",
            "x^{}",
            "a..b",
            "a@{1}",
            "x.lock",
            ".hidden",
            "a//b",
            "a/",
            "@",
            "a?",
        ] {
            assert!(!ref_name(bad), "{bad}");
        }
    }
}
