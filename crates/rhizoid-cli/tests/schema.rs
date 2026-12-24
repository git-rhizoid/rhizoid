//! The graph file and the list file name the schemas generated from rhizoid's types (the canon's practice
//! schema-from-the-types; backlog graph-and-lists-name-their-schema): every example of each names its schema on its
//! first line, and a draft-07 validator accepts it against the committed schema that URL names - and refuses what
//! rhizoid's types refuse.

use rhizoid_core::assemble::Lists;
use rhizoid_core::Graph;
use std::path::{Path, PathBuf};

const GRAPH: &str = "schema/rhizoid.graph.schema.json";
const LISTS: &str = "schema/rhizoid.lists.schema.json";

fn repo() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn read(path: &str) -> String {
    std::fs::read_to_string(repo().join(path)).unwrap()
}

/// Each error a draft-07 validator finds in the TOML `text` against the committed schema `schema`.
fn errors(schema: &str, text: &str) -> Vec<String> {
    let schema: serde_json::Value = serde_json::from_str(&read(schema)).unwrap();
    let instance: serde_json::Value = toml::from_str(text).unwrap();
    let validator = jsonschema::draft7::new(&schema).unwrap();
    validator.iter_errors(&instance).map(|e| format!("{e} at {}", e.instance_path())).collect()
}

/// What an example names on its first line: the schema at the tag of a release (vX.Y.Z), as raw GitHub serves it.
fn names(example: &str, schema: &str) {
    let text = read(example);
    let line = text.lines().next().unwrap_or_default();
    let url = line.strip_prefix("#:schema ").unwrap_or_else(|| panic!("{example}: {line}"));
    let rest = url
        .strip_prefix("https://raw.githubusercontent.com/git-rhizoid/rhizoid/v")
        .unwrap_or_else(|| panic!("{example}: {url}"));
    let (version, path) = rest.split_once('/').unwrap_or_else(|| panic!("{example}: {url}"));
    assert!(version.split('.').count() == 3, "{example}: {url}");
    assert_eq!(path, schema, "{example}");
}

#[test]
fn every_example_graph_names_its_schema_and_keeps_to_it() {
    for example in ["examples/linux-phone-oco.graph.toml", "examples/kernel.graph.toml"] {
        names(example, GRAPH);
        assert_eq!(errors(GRAPH, &read(example)), Vec::<String>::new(), "{example}");
    }
}

#[test]
fn the_example_list_file_names_its_schema_and_keeps_to_it() {
    let example = "examples/kernel-topics.toml";
    names(example, LISTS);
    assert_eq!(errors(LISTS, &read(example)), Vec::<String>::new());
}

/// A tool edge with its pin read by `read` (a `key = ...` or `line = ...` line, or both, or none).
fn tool(read: &str) -> String {
    format!(
        "[[tool]]\nname = \"t\"\nsource = \"acme/lib\"\ntag_prefix = \"v\"\npin = \"Cargo.toml\"\n{read}\
         followers = [\"acme/app\"]\n"
    )
}

#[test]
fn the_graph_schema_refuses_what_the_graph_types_refuse() {
    let refused = [
        ("a key the types do not know", "revv = \"x\"\n".to_string()),
        ("a clone named as no repository", "[clones]\n\"not-a-repo\" = \"x\"\n".to_string()),
        (
            "a follower named as no repository",
            tool("key = \"dependencies.lib.tag\"\n").replace("acme/app", "-acme/app"),
        ),
        ("a pin read no way", tool("")),
        ("a pin read two ways", tool("key = \"a.b\"\nline = \"v{version}\"\n")),
    ];
    for (what, text) in refused {
        assert!(Graph::parse(&text).is_err(), "{what}: rhizoid refuses it");
        assert!(!errors(GRAPH, &text).is_empty(), "{what}: the schema refuses it too\n{text}");
    }
    let taken = tool("key = \"dependencies.lib.tag\"\n");
    if let Err(e) = Graph::parse(&taken) {
        panic!("{e}\n{taken}");
    }
    assert_eq!(errors(GRAPH, &taken), Vec::<String>::new(), "{taken}");
}

#[test]
fn a_checksum_names_one_place_and_one_origin() {
    let edge = |sums: &str| tool(&format!("key = \"a.b\"\nsha256 = [{sums}]\n"));
    let refused = [
        ("no place", "{ asset = \"x\" }"),
        ("two places", "{ key = \"a.c\", line = \"{sha256}\", asset = \"x\" }"),
        ("no origin", "{ key = \"a.c\" }"),
        ("two origins", "{ key = \"a.c\", asset = \"x\", path = \"y\" }"),
        ("a key the types do not know", "{ key = \"a.c\", asset = \"x\", url = \"y\" }"),
    ];
    for (what, sums) in refused {
        let text = edge(sums);
        assert!(Graph::parse(&text).is_err(), "{what}: rhizoid refuses it");
        assert!(!errors(GRAPH, &text).is_empty(), "{what}: the schema refuses it too\n{text}");
    }
    for sums in
        ["{ key = \"a.c\", asset = \"x\" }", "{ line = \"S={sha256}\", path = \"d/y.toml\" }"]
    {
        let text = edge(sums);
        if let Err(e) = Graph::parse(&text) {
            panic!("{e}\n{text}");
        }
        assert_eq!(errors(GRAPH, &text), Vec::<String>::new(), "{text}");
    }
    // what only rhizoid refuses
    for (what, sums) in [
        ("a line without {sha256}", "{ line = \"S=\", asset = \"x\" }"),
        ("an asset with a slash", "{ key = \"a.c\", asset = \"d/x\" }"),
        ("a path out of the source", "{ key = \"a.c\", path = \"../x\" }"),
        ("the version's own key", "{ key = \"a.b\", asset = \"x\" }"),
        (
            "a place named twice",
            "{ key = \"a.c\", asset = \"x\" }, { key = \"a.c\", asset = \"y\" }",
        ),
    ] {
        assert!(Graph::parse(&edge(sums)).is_err(), "{what}");
    }
}

#[test]
fn the_lists_schema_takes_device_as_files_written_before_do_and_never_both() {
    let before = "device = \"walleye\"\n[lists.a]\nbase = \"v1\"\n\
                  [[lists.a.entries]]\nbranch = \"topic/x\"\nfor = \"x\"\nstate = \"trying\"\n";
    if let Err(e) = Lists::parse(before) {
        panic!("{e}\n{before}");
    }
    assert_eq!(errors(LISTS, before), Vec::<String>::new(), "{before}");
    let both = format!("name = \"walleye\"\n{before}");
    assert!(Lists::parse(&both).is_err());
    assert!(!errors(LISTS, &both).is_empty(), "{both}");
    let unknown = "named = \"walleye\"\n";
    assert!(Lists::parse(unknown).is_err());
    assert!(!errors(LISTS, unknown).is_empty(), "{unknown}");
}
