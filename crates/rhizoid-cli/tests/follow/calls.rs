//! What a call is refused for, and what follow does with the names it is given.

use crate::{made_pin, World};
use std::ffi::OsStr;

const BASE: &[(&str, &str)] = &[("idealkb.toml", "version = \"0.0.1\"\nown = []\n")];

fn world(generic: &str) -> World {
    World::new(None, &[("0.1.0", &[("generic", generic), ("q.sql", "-- q\n")])], BASE)
}

#[test]
fn anything_after_the_version_is_refused() {
    let world = world("q.sql\n");
    let (src, repo) = (world.src.as_os_str(), world.repo.as_os_str());
    let args: [&OsStr; 6] =
        ["follow".as_ref(), "--source".as_ref(), src, repo, "0.1.0".as_ref(), "extra".as_ref()];
    world.run(&args).ended(2, "", "rhizoid: usage: rhizoid follow --source DIR BASE VERSION\n");
    world.holds(BASE);
}

#[test]
fn a_source_or_base_that_is_no_folder_ends_1() {
    let world = world("q.sql\n");
    let gone = world.repo.join("none");
    let args: [&OsStr; 5] = [
        "follow".as_ref(),
        "--source".as_ref(),
        world.src.as_os_str(),
        gone.as_os_str(),
        "0.1.0".as_ref(),
    ];
    world.run(&args).ended(1, "", "rhizoid follow: cannot cd to SOURCE or BASE/none\n");
}

/// The shell took the marker as a regular expression; rhizoid takes a plain word.
#[test]
fn a_marker_that_is_a_regular_expression_is_refused() {
    let world = world("#! marker = a.b\nq.sql\n");
    world.follow("0.1.0").ended(
        2,
        "",
        "follow: the marker \"a.b\" is a regular expression to the shell; rhizoid takes a plain word\n",
    );
    world.holds(BASE);
}

/// As the shell's `cd DIR && pwd`: the source is named as it was given.
#[test]
fn a_source_named_through_a_link_is_said_by_the_links_name() {
    let world = World::new(None, &[("0.1.0", &[("generic", "q.sql\n"), ("q.sql", "-- q\n")])], &[]);
    let link = world.src.with_file_name("linkname");
    std::os::unix::fs::symlink(&world.src, &link).unwrap();
    let args: [&OsStr; 5] = [
        "follow".as_ref(),
        "--source".as_ref(),
        link.as_os_str(),
        world.repo.as_os_str(),
        "0.1.0".as_ref(),
    ];
    let said = "q.sql: linkname 0.1.0's\nlinkname 0.1.0: not followed before -> 0.1.0\n";
    world.run(&args).ended(0, said, "");
    world.holds(&[("idealkb.toml", &made_pin("linkname", "0.1.0")), ("q.sql", "-- q\n")]);
}

/// A removal is a path, never a pattern: nothing outside is deleted.
#[test]
fn a_removal_is_never_a_pattern() {
    let world = world("q.sql\n#! remove = .*/out/file");
    world.beside(&[("out/file", "keep\n")]);
    world.follow("0.1.0").ended(0, "q.sql: src 0.1.0's\nsrc 0.1.0: 0.0.1 -> 0.1.0\n", "");
    let kept = world.repo.with_file_name("out").join("file");
    assert_eq!(std::fs::read_to_string(kept).unwrap(), "keep\n");
}
