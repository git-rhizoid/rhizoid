//! `rhizoid check --json`: every edge a graph states, as another program reads it - held to a fixture with one edge
//! of each kind, and to the committed schema of that output. Run with no environment at all, so no git, no clone and
//! no network can have answered.

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const SCHEMA: &str = "schema/rhizoid.edges.schema.json";

fn repo(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..").join(path)
}

fn json(path: PathBuf) -> Value {
    serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
}

fn check(graph: &Path, more: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_rhizoid"))
        .env_clear()
        .args(["check", "--graph"])
        .arg(graph)
        .args(more)
        .output()
        .unwrap()
}

fn edges(graph: &Path) -> Value {
    let out = check(graph, &["--json"]);
    assert_eq!(out.status.code(), Some(0), "{out:?}");
    serde_json::from_slice(&out.stdout).unwrap()
}

/// Each error a draft-07 validator finds in `instance` against the committed schema.
fn errors(instance: &Value) -> Vec<String> {
    let schema = json(repo(SCHEMA));
    let validator = jsonschema::draft7::new(&schema).unwrap();
    validator.iter_errors(instance).map(|e| format!("{e} at {}", e.instance_path())).collect()
}

fn every_edge() -> PathBuf {
    repo("crates/rhizoid-cli/tests/check/every-edge.graph.toml")
}

#[test]
fn every_edge_is_printed_with_what_the_graph_says_of_it() {
    let mut said = edges(&every_edge());
    let mut want = json(repo("crates/rhizoid-cli/tests/check/every-edge.edges.json"));
    // what each release says of itself
    let version = env!("CARGO_PKG_VERSION");
    assert_eq!(said["rhizoid"], version);
    assert_eq!(
        said["$schema"],
        format!("https://raw.githubusercontent.com/git-rhizoid/rhizoid/v{version}/{SCHEMA}")
    );
    for of_release in ["$schema", "rhizoid"] {
        said[of_release] = want[of_release].take();
        want[of_release] = said[of_release].clone();
    }
    assert_eq!(said, want);
}

#[test]
fn the_output_keeps_to_its_committed_schema() {
    for graph in [
        every_edge(),
        repo("examples/linux-phone-oco.graph.toml"),
        repo("examples/kernel.graph.toml"),
    ] {
        assert_eq!(errors(&edges(&graph)), Vec::<String>::new(), "{}", graph.display());
    }
    let fixture = json(repo("crates/rhizoid-cli/tests/check/every-edge.edges.json"));
    assert_eq!(errors(&fixture), Vec::<String>::new());
}

#[test]
fn the_schema_refuses_an_edge_of_no_kind_and_one_missing_its_fields() {
    let mut said = edges(&every_edge());
    said["edges"][0]["kind"] = "later".into();
    assert!(!errors(&said).is_empty(), "an unknown kind");
    let mut said = edges(&every_edge());
    said["edges"][2].as_object_mut().unwrap().remove("pin");
    assert!(!errors(&said).is_empty(), "a tool with no pin");
    let mut said = edges(&every_edge());
    said["edges"][2]["pin"].as_object_mut().unwrap().remove("key");
    assert!(!errors(&said).is_empty(), "a tool pin read no way");
    let mut said = edges(&every_edge());
    said["edges"][2]["sha256"][0].as_object_mut().unwrap().remove("asset");
    assert!(!errors(&said).is_empty(), "a sum of nothing");
}

#[test]
fn without_json_check_prints_the_counts_as_before() {
    let graph = every_edge();
    let out = check(&graph, &[]);
    assert_eq!(
        String::from_utf8_lossy(&out.stdout),
        format!(
            "graph={}\nrhizoid={}\nreadable=yes\nslices=1\nlayers=1\ntools=2\nforks=2\nintegrations=1\npins=1\nreferences=1\n",
            graph.display(),
            env!("CARGO_PKG_VERSION")
        )
    );
}

#[test]
fn a_graph_that_cannot_be_read_prints_no_json() {
    let out = check(Path::new("/nonexistent/graph.toml"), &["--json"]);
    assert_eq!(out.status.code(), Some(2), "{out:?}");
    assert!(out.stdout.is_empty(), "{out:?}");
}
