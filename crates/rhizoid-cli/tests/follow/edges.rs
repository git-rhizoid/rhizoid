//! Rules a source or a base can trip over: how strictly the pin's lines, the marker, `from` and newlines are read.

use crate::{made_pin, World};

/// A source of releases 0.1.0 (`first`) and 0.2.0 (what it changes), and a follower holding `base`.
fn world(first: &[(&str, &str)], second: &[(&str, &str)], base: &[(&str, &str)]) -> World {
    World::new(None, &[("0.1.0", first), ("0.2.0", second)], base)
}

const PINNED: (&str, &str) = ("idealkb.toml", "version = \"0.1.0\"\nown = []\n");
const MOVED: (&str, &str) = ("idealkb.toml", "version = \"0.2.0\"\nown = []\n");
const HAD_ITS_OWN: &str = "q.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\nq.sql: src 0.2.0's\n";

#[test]
fn an_own_line_that_is_not_the_whole_line_names_nothing_own() {
    for own in ["own = [\"q.sql\"] # why\n", "  own = [\"q.sql\"]\n"] {
        let pin = format!("version = \"0.1.0\"\n{own}");
        let world = world(
            &[("generic", "q.sql\n"), ("q.sql", "v1\n")],
            &[("q.sql", "v2\n")],
            &[("idealkb.toml", &pin), ("q.sql", "mine\n")],
        );
        world.follow("0.2.0").ended(3, &format!("{HAD_ITS_OWN}src 0.2.0: 0.1.0 -> 0.2.0\n"), "");
        world.holds(&[("idealkb.toml", &format!("version = \"0.2.0\"\n{own}")), ("q.sql", "v2\n")]);
    }
}

#[test]
fn an_own_file_the_release_lacks_is_only_said_when_nothing_is_pinned() {
    let world = world(
        &[("generic", "q.sql\n")],
        &[],
        &[("idealkb.toml", "version = \"\"\nown = [\"q.sql\"]\n"), ("q.sql", "mine\n")],
    );
    world.follow("0.2.0").ended(
        0,
        "q.sql: the base's own\nsrc 0.2.0: not followed before -> 0.2.0\n",
        "",
    );
    world.holds(&[
        ("idealkb.toml", "version = \"0.2.0\"\nown = [\"q.sql\"]\n"),
        ("q.sql", "mine\n"),
    ]);
}

#[test]
fn a_part_without_an_end_line_is_replaced_to_the_end_of_the_file() {
    let part = "idealkb:begin\nv\nidealkb:end\n";
    let world = world(
        &[("generic", "A.md\n"), ("A.md", part)],
        &[],
        &[PINNED, ("A.md", "top\nidealkb:begin\nv\nmine, after\n")],
    );
    world.follow("0.2.0").ended(
        3,
        "A.md: the base changed its generic part - replaced; the diff shows the change to send upstream\nA.md: its generic part is src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("A.md", "top\nidealkb:begin\nv\nidealkb:end\n"), MOVED]);
}

#[test]
fn a_marker_anywhere_in_a_line_makes_a_marked_file() {
    let world = world(
        &[("generic", "A.md\n"), ("A.md", "top\nsee idealkb:begin in the docs\nrest\n")],
        &[],
        &[],
    );
    world.follow("0.2.0").ended(
        0,
        "A.md: made, from src 0.2.0's generic part\nsrc 0.2.0: not followed before -> 0.2.0\n",
        "",
    );
    world.holds(&[
        ("A.md", "see idealkb:begin in the docs\nrest\n"),
        ("idealkb.toml", &made_pin("src", "0.2.0")),
    ]);
}

#[test]
fn a_release_without_generic_lays_nothing_and_moves_the_pin() {
    let world = world(&[("q.sql", "v1\n")], &[], &[PINNED]);
    world.follow("0.2.0").ended(0, "src 0.2.0: 0.1.0 -> 0.2.0\n", "");
    world.holds(&[MOVED]);
}

#[test]
fn the_from_folder_is_put_before_each_name_as_text() {
    let world = world(
        &[("generic", "#! from = d\nq.sql\n"), ("dq.sql", "beside\n"), ("d/q.sql", "inside\n")],
        &[],
        &[PINNED],
    );
    world.follow("0.2.0").ended(0, "q.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n", "");
    world.holds(&[MOVED, ("q.sql", "beside\n")]);
}

#[test]
fn trailing_newlines_are_ignored_against_the_pinned_release_only() {
    let releases: [(&str, &str); 2] = [("generic", "q.sql\n"), ("q.sql", "v1\n")];
    let base = [PINNED, ("q.sql", "v1\n\n\n")];
    let pinned = world(&releases, &[("q.sql", "v2\n")], &base);
    pinned.follow("0.2.0").ended(0, "q.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n", "");
    let unpinned = world(&releases, &[], &[("q.sql", "v1\n\n\n")]);
    unpinned.follow("0.2.0").ended(
        3,
        &format!("{HAD_ITS_OWN}src 0.2.0: not followed before -> 0.2.0\n"),
        "",
    );
}
