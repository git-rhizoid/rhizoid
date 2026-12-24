//! The edges a graph states, as `rhizoid check --json` prints them: what another program reads, so that it never
//! parses `rhizoid.graph.toml`, whose form is rhizoid's. Made from the graph alone - no clone, no network - so it says
//! who follows what, where the pin is written and what moves it, never what the pin holds today.
//!
//! The output's shape is these types, not the graph's: its schema ([`SCHEMA_FILE`]) is generated from them and named
//! in the output. Each graph type is taken apart field by field here, so a field the graph gains does not build until
//! the output says it.

use crate::cutting::PatchSide;
use crate::graph::{one_place_one_origin, one_way_read};
use crate::graph::{Checksum, DeclaredCopy, Fork, Graph, Layer, PinRead, PinTable, Reference};
use crate::graph::{RepoName, Slice, SumOf, Tool};
use crate::integration::{Integration, Scheme};
use crate::pattern::Pattern;
use schemars::JsonSchema;
use serde::Serialize;
use std::collections::BTreeMap;

/// Where the schema of `check --json` is in rhizoid's repository: generated from [`EdgeReport`], held to it by a test.
pub const SCHEMA_FILE: &str = "schema/rhizoid.edges.schema.json";

/// What `rhizoid check --json` prints: every edge of one graph.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(title = "rhizoid check --json")]
pub struct EdgeReport {
    /// This output's schema, at the tag of the release that printed it: always printed. Not required by the schema,
    /// as a data file's line naming its schema never is.
    #[serde(rename = "$schema")]
    #[schemars(default)]
    pub schema: String,
    /// The version of the rhizoid that read the graph.
    pub rhizoid: String,
    /// The edges: slices, layers, tools, forks, integrations, pin tables, references, each kind in the graph's order.
    pub edges: Vec<Edge>,
}

/// One edge of the graph, said by its `kind`: the name of the graph's table (`[[tool]]` is `tool`). A field the graph
/// leaves to its default is printed with that default; an optional one it does not give is left out (`gate`,
/// `listed_in` and `scheme` too); `also`, `copies`, `sha256`, `topics` and `unpinned` are always there, empty when the
/// graph gives none. A `name` is not unique: two followers' tables of pins may both be `tools`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Edge {
    /// Files a source gives to its followers by a pin file.
    Slice {
        /// The source: a slice has no name of its own.
        name: String,
        /// The repository that gives.
        source: String,
        /// The repositories that follow.
        followers: Vec<String>,
        /// The followers' pin file.
        pin: PinPlace,
        /// The one job that moves its pins.
        moved_by: String,
        /// What a release tag of the source starts with.
        tag_prefix: String,
        /// The word around the source's part of `part_file`.
        marker: String,
        /// The file that holds a marked part.
        part_file: String,
        /// The follower's file of upstream items.
        items: String,
        /// The pin file's list of the follower's own files.
        own_key: String,
        /// The pin file's table of why each own file is kept.
        why_key: String,
        /// The command a bump must pass.
        #[serde(skip_serializing_if = "Option::is_none")]
        gate: Option<Vec<String>>,
    },
    /// A device layer: a source pinned by a release, whose contract has one reader. The graph names no mover for it.
    Layer {
        /// The layer's marker: a layer has no name of its own.
        name: String,
        /// The repository that gives the layer (`owner`): where a follower should pin it. What a follower does pin is
        /// in its own pin file, `default_source` when that names none.
        source: String,
        /// The repositories that follow.
        followers: Vec<String>,
        /// The followers' pin file.
        pin: PinPlace,
        /// The source when a follower's pin names none.
        default_source: String,
        /// The repository that gives the layer and reads its contract.
        owner: String,
        /// The owner's file that holds the layer's part.
        part: String,
        /// The marker around the part.
        marker: String,
        /// What a release tag of the owner starts with.
        tag_prefix: String,
        /// The follower's file that carries the part.
        file: String,
    },
    /// A tool pinned at a release of its source.
    Tool {
        /// The tool's name.
        name: String,
        /// The repository whose tags are its releases.
        source: String,
        /// The repositories that pin it.
        followers: Vec<String>,
        /// The followers' pin file, and the key or line that holds the version.
        pin: KeyedPin,
        /// The one job that moves its pins; with `listed_in`, only those of the followers on that list.
        moved_by: String,
        /// What a release tag starts with.
        tag_prefix: String,
        /// What `pin.key` holds, `{version}` where the version is (left out: the version alone).
        #[serde(skip_serializing_if = "Option::is_none")]
        value: Option<String>,
        /// The key of the same file that holds the release's commit.
        #[serde(skip_serializing_if = "Option::is_none")]
        rev_key: Option<String>,
        /// A cutting's releases: this suffix after the release, with its number at `N`.
        #[serde(skip_serializing_if = "Option::is_none")]
        tag_suffix: Option<String>,
        /// The command a bump must pass.
        #[serde(skip_serializing_if = "Option::is_none")]
        gate: Option<Vec<String>>,
        /// Files the gate may change, committed with the pin.
        also: Vec<String>,
        /// The list of the repositories whose pin a job moves.
        #[serde(skip_serializing_if = "Option::is_none")]
        listed_in: Option<ListedIn>,
        /// Other lines of a follower that name the release.
        copies: Vec<Copy>,
        /// The sha256 sums the pin file holds beside the version.
        sha256: Vec<Sum>,
    },
    /// A fork whose tracking branch should be its upstream's head. The graph names no pin and no mover for it.
    Fork {
        /// The fork, as the graph writes it.
        name: String,
        /// The upstream it follows.
        source: String,
        /// The fork itself.
        followers: Vec<String>,
        /// The fork: `owner/repo`, a URL or a path.
        fork: String,
        /// The fork's tracking branch (left out: its HEAD).
        #[serde(skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
        /// Where it came from.
        upstream: String,
        /// The upstream's branch (left out: its HEAD).
        #[serde(skip_serializing_if = "Option::is_none")]
        upstream_branch: Option<String>,
        /// A cutting's changes: a branch, or `integration`.
        #[serde(skip_serializing_if = "Option::is_none")]
        patches: Option<String>,
        /// The prefix of the upstream's release tags a cutting cuts its own releases from.
        #[serde(skip_serializing_if = "Option::is_none")]
        cut_tags: Option<String>,
        /// Whose releases an integration cutting's topics are on.
        #[serde(skip_serializing_if = "Option::is_none")]
        tracks: Option<String>,
        /// How a cutting came to rhizoid: `add` or `import`.
        #[serde(skip_serializing_if = "Option::is_none")]
        added: Option<String>,
    },
    /// A repository whose branches are assembled into tags.
    Integration {
        /// The repository.
        name: String,
        /// Where its releases come from (left out: the graph says none).
        #[serde(skip_serializing_if = "Option::is_none")]
        source: Option<String>,
        /// The repository itself.
        followers: Vec<String>,
        /// The repository.
        repo: String,
        /// What an upstream release tag starts with.
        release_prefix: String,
        /// The names its branches and tags may have.
        #[serde(skip_serializing_if = "Option::is_none")]
        scheme: Option<Names>,
        /// The branches its lists merge.
        topics: Vec<String>,
        /// The name of the tags assemble makes.
        #[serde(skip_serializing_if = "Option::is_none")]
        assembled: Option<String>,
        /// Where releases come from.
        #[serde(skip_serializing_if = "Option::is_none")]
        releases: Option<String>,
    },
    /// A table of pins the graph covers whole: every key a `tool` edge's, or named unpinned with why.
    Pins {
        /// The table's dotted path.
        name: String,
        /// The repository whose table it is.
        followers: Vec<String>,
        /// The file that holds the table.
        pin: PinPlace,
        /// The table's dotted path in it.
        table: String,
        /// Only the entries that name a `git` source count.
        git_only: bool,
        /// The keys that are not pinned, each with why.
        unpinned: BTreeMap<String, String>,
    },
    /// A source kept as it was at a build, by an exact commit under a local tag. Nothing moves it.
    Reference {
        /// What it is.
        name: String,
        /// Where it comes from.
        source: String,
        /// The repository whose clone keeps it.
        followers: Vec<String>,
        /// The clone it lives in.
        repo: String,
        /// Where it comes from.
        url: String,
        /// The upstream tag or branch at the build.
        #[serde(rename = "ref")]
        reference: String,
        /// The exact commit.
        commit: String,
        /// The local tag that holds it.
        tag: String,
        /// Why it is kept.
        why: String,
        /// How many commits of history are fetched (left out: all).
        #[serde(skip_serializing_if = "Option::is_none")]
        depth: Option<u32>,
    },
}

/// The file of a follower that holds a pin, where the kind says how it is read.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct PinPlace {
    /// The file, from the follower's root.
    pub file: String,
}

/// Where a tool's version is written in a follower: the file, and one of `key` and `line`.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(transform = one_way_read)]
pub struct KeyedPin {
    /// The file, from the follower's root.
    pub file: String,
    /// The TOML dotted key that holds it, a part quoted where TOML needs it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The whole line that holds it, `{version}` (a sum: `{sha256}`) where the value is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
}

/// A list of repositories in a file of a repository.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct ListedIn {
    /// The repository that holds the list.
    pub repo: String,
    /// The file, one repository name per line.
    pub file: String,
}

/// Lines of a follower that name the release its pin does.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Copy {
    /// The git glob of the files.
    pub file: String,
    /// The whole line, `{version}` where the release is.
    pub line: String,
}

/// One sha256 a pin file holds: where (`key` or `line`), and what of the release it is of (`asset` or `path`).
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
#[schemars(transform = one_place_one_origin)]
pub struct Sum {
    /// The TOML dotted key of the pin file that holds it.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key: Option<String>,
    /// The line of the pin file that holds it, `{sha256}` where it is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub line: Option<String>,
    /// The release's asset it is of.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub asset: Option<String>,
    /// The source's file it is of, at the release's tag.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
}

/// The names a repository's branches and tags may have, beside its release tags.
#[derive(Debug, Clone, PartialEq, Serialize, JsonSchema)]
pub struct Names {
    /// The branch names.
    pub branches: Vec<String>,
    /// The tag names.
    pub tags: Vec<String>,
}

impl EdgeReport {
    /// Every edge of `graph`, as this release says it.
    pub fn of(graph: &Graph) -> EdgeReport {
        let Graph {
            slices,
            layers,
            tools,
            forks,
            integrations,
            pin_tables,
            references,
            // how the edges are read and bumped, not edges
            rev: _,
            clones: _,
            fork_org: _,
            bump: _,
        } = graph;
        let edges = slices
            .iter()
            .map(slice)
            .chain(layers.iter().map(layer))
            .chain(tools.iter().map(tool))
            .chain(forks.iter().map(fork))
            .chain(integrations.iter().map(integration))
            .chain(pin_tables.iter().map(pins))
            .chain(references.iter().map(reference))
            .collect();
        let version = env!("CARGO_PKG_VERSION");
        let schema = schema_from_types::raw_url(
            env!("CARGO_PKG_REPOSITORY"),
            &format!("v{version}"),
            SCHEMA_FILE,
        );
        EdgeReport { schema, rhizoid: version.to_string(), edges }
    }
}

fn names(repos: &[RepoName]) -> Vec<String> {
    repos.iter().map(RepoName::to_string).collect()
}

fn texts(patterns: &[Pattern]) -> Vec<String> {
    patterns.iter().map(|p| p.as_str().to_string()).collect()
}

fn pin_file(file: &str) -> PinPlace {
    PinPlace { file: file.to_string() }
}

/// A key's parts as TOML writes them dotted: a part that is not a bare key is quoted.
fn dotted(parts: &[String]) -> String {
    parts.iter().map(|p| quoted_if_needed(p)).collect::<Vec<_>>().join(".")
}

fn quoted_if_needed(part: &str) -> String {
    let bare =
        !part.is_empty() && part.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-');
    if bare {
        part.to_string()
    } else if part.contains(['"', '\\']) {
        format!("'{part}'")
    } else {
        format!("\"{part}\"")
    }
}

/// A place as `(key, line)`, `what` being the placeholder of a line.
fn place(read: &PinRead, what: &str) -> (Option<String>, Option<String>) {
    match read {
        PinRead::Key(parts) => (Some(dotted(parts)), None),
        PinRead::Line { before, after } => (None, Some(format!("{before}{{{what}}}{after}"))),
    }
}

fn slice(s: &Slice) -> Edge {
    let Slice {
        source,
        pin,
        tag_prefix,
        marker,
        part_file,
        items,
        own_key,
        why_key,
        moved_by,
        gate,
        followers,
    } = s;
    Edge::Slice {
        name: source.to_string(),
        source: source.to_string(),
        followers: names(followers),
        pin: pin_file(pin),
        moved_by: moved_by.clone(),
        tag_prefix: tag_prefix.clone(),
        marker: marker.to_string(),
        part_file: part_file.clone(),
        items: items.clone(),
        own_key: own_key.clone(),
        why_key: why_key.clone(),
        gate: gate.clone(),
    }
}

fn layer(l: &Layer) -> Edge {
    let Layer { pin, default_source, owner, part, marker, tag_prefix, file, followers } = l;
    Edge::Layer {
        name: marker.to_string(),
        source: owner.to_string(),
        followers: names(followers),
        pin: pin_file(pin),
        default_source: default_source.to_string(),
        owner: owner.to_string(),
        part: part.clone(),
        marker: marker.to_string(),
        tag_prefix: tag_prefix.clone(),
        file: file.clone(),
    }
}

fn tool(t: &Tool) -> Edge {
    let Tool {
        name,
        source,
        tag_prefix,
        pin,
        read,
        tag_suffix,
        value: (before, after),
        rev_key,
        copies,
        sha256,
        gate,
        also,
        listed_in,
        moved_by,
        followers,
    } = t;
    let (key, line) = place(read, "version");
    let value =
        (!before.is_empty() || !after.is_empty()).then(|| format!("{before}{{version}}{after}"));
    Edge::Tool {
        name: name.clone(),
        source: source.to_string(),
        followers: names(followers),
        pin: KeyedPin { file: pin.clone(), key, line },
        moved_by: moved_by.clone(),
        tag_prefix: tag_prefix.clone(),
        value,
        rev_key: rev_key.as_deref().map(dotted),
        tag_suffix: tag_suffix.clone(),
        gate: gate.clone(),
        also: also.clone(),
        listed_in: listed_in
            .as_ref()
            .map(|l| ListedIn { repo: l.repo.to_string(), file: l.file.clone() }),
        copies: copies.iter().map(copy).collect(),
        sha256: sha256.iter().map(sum).collect(),
    }
}

fn copy(c: &DeclaredCopy) -> Copy {
    let DeclaredCopy { file, before, after } = c;
    Copy { file: file.clone(), line: format!("{before}{{version}}{after}") }
}

fn sum(c: &Checksum) -> Sum {
    let Checksum { read, of } = c;
    let (key, line) = place(read, "sha256");
    let (asset, path) = match of {
        SumOf::Asset(name) => (Some(name.clone()), None),
        SumOf::Path(path) => (None, Some(path.clone())),
    };
    Sum { key, line, asset, path }
}

fn fork(f: &Fork) -> Edge {
    let Fork { fork, branch, upstream, upstream_branch, patches, cut_tags, tracks, added } = f;
    Edge::Fork {
        name: fork.to_string(),
        source: upstream.to_string(),
        followers: vec![fork.to_string()],
        fork: fork.to_string(),
        branch: branch.clone(),
        upstream: upstream.to_string(),
        upstream_branch: upstream_branch.clone(),
        // a cutting that names no patch branch has one all the same
        patches: match added {
            Some(_) => Some(PatchSide::of(patches.as_deref()).word().to_string()),
            None => patches.clone(),
        },
        cut_tags: cut_tags.clone(),
        tracks: tracks.clone(),
        added: added.clone(),
    }
}

fn integration(i: &Integration) -> Edge {
    let Integration { repo, release_prefix, scheme, topics, assembled, releases } = i;
    let releases = releases.as_ref().map(ToString::to_string);
    Edge::Integration {
        name: repo.to_string(),
        source: releases.clone(),
        followers: vec![repo.to_string()],
        repo: repo.to_string(),
        release_prefix: release_prefix.clone(),
        scheme: scheme.as_ref().map(|Scheme { branches, tags }| Names {
            branches: texts(branches),
            tags: texts(tags),
        }),
        topics: texts(topics),
        assembled: assembled.as_ref().map(|p| p.as_str().to_string()),
        releases,
    }
}

fn pins(p: &PinTable) -> Edge {
    let PinTable { follower, file, table, git_only, unpinned } = p;
    Edge::Pins {
        name: table.clone(),
        followers: vec![follower.to_string()],
        pin: pin_file(file),
        table: table.clone(),
        git_only: *git_only,
        unpinned: unpinned.clone(),
    }
}

fn reference(r: &Reference) -> Edge {
    let Reference { repo, name, url, reference, commit, tag, why, depth } = r;
    Edge::Reference {
        name: name.clone(),
        source: url.clone(),
        followers: vec![repo.to_string()],
        repo: repo.to_string(),
        url: url.clone(),
        reference: reference.clone(),
        commit: commit.clone(),
        tag: tag.clone(),
        why: why.clone(),
        depth: *depth,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The canon's practice schema-from-the-types: the committed schema of `check --json` is what [`EdgeReport`]
    /// generates (`UPDATE_SCHEMAS=1 cargo test` renews it).
    #[test]
    fn the_schema_of_the_edges_is_fresh() {
        schema_from_types::hold::<EdgeReport>(&format!("../../{SCHEMA_FILE}"));
    }

    #[test]
    fn a_key_part_that_is_not_bare_is_quoted() {
        let parts: Vec<String> =
            ["patch", "https://github.com/o/r", "a_b-1", "say \"x\""].map(String::from).into();
        assert_eq!(dotted(&parts), r#"patch."https://github.com/o/r".a_b-1.'say "x"'"#);
    }
}
