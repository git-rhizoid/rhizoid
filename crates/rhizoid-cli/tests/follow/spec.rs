//! docs/slice.md names, for each rule, the tests that prove it: every one it names is here.

const SPEC: &str = include_str!("../../../../docs/slice.md");

/// Each module a rule may name, and its source.
const SOURCES: [(&str, &str); 12] = [
    ("calls", include_str!("calls.rs")),
    ("edges", include_str!("edges.rs")),
    ("folder", include_str!("folder.rs")),
    ("generic", include_str!("generic.rs")),
    ("laid", include_str!("laid.rs")),
    ("marked", include_str!("marked.rs")),
    ("own", include_str!("own.rs")),
    ("pin", include_str!("pin.rs")),
    ("places", include_str!("places.rs")),
    ("refused", include_str!("refused.rs")),
    ("remove", include_str!("remove.rs")),
    ("core", include_str!("../../../rhizoid-core/src/follow.rs")),
];

/// The `module::test` names in backticks.
fn named(text: &str) -> impl Iterator<Item = (&str, &str)> {
    text.split('`').skip(1).step_by(2).filter_map(|code| code.split_once("::"))
}

#[test]
fn every_rule_names_a_test_that_exists() {
    let rules = SPEC.split("\n- ").skip(1).map(|r| r.split("\n\n").next().unwrap_or(r));
    let mut count = 0;
    for rule in rules {
        assert!(named(rule).next().is_some(), "a rule names no test: {rule}");
        count += 1;
    }
    assert!(count > 0, "no rule read");
    for (module, test) in named(SPEC) {
        let source = SOURCES.iter().find(|(m, _)| *m == module);
        let source = source.unwrap_or_else(|| panic!("no module {module}")).1;
        assert!(source.contains(&format!("fn {test}()")), "no test {module}::{test}");
    }
}

/// Every test here is one a rule names.
#[test]
fn every_test_is_named_by_a_rule() {
    let named: Vec<(&str, &str)> = named(SPEC).collect();
    for (module, source) in SOURCES.iter().filter(|(m, _)| *m != "core") {
        for part in source.split("#[test]\nfn ").skip(1) {
            let test = part.split('(').next().unwrap_or_default();
            assert!(
                named.contains(&(*module, test)),
                "docs/slice.md does not name {module}::{test}"
            );
        }
    }
}
