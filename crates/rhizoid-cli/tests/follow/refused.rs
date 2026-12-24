//! Generic lists refused for what they name, before anything is laid or removed: exit 2, nothing on stdout, one line
//! on stderr. The listed names are checked first, then every removal, the pin's name, the folder served from.

use crate::World;

/// A base with a file to remove and an own name that is refused too, and a source whose one release has `generic`.
fn world(generic: &str) -> World {
    World::new(
        None,
        &[("0.1.0", &[("generic", generic), ("q.sql", "-- q\n")])],
        &[
            ("old.sh", "old\n"),
            ("idealkb.toml", "version = \"0.0.1\"\nown = [\"/a/../own.sql\"]\n"),
        ],
    )
}

/// Each `(generic, what is said of it)` refused, the base left as it was.
#[track_caller]
fn refused(cases: &[(&str, &str)]) {
    for (generic, why) in cases {
        let world = world(generic);
        let before = world.tree();
        world.follow("0.1.0").ended(
            2,
            "",
            &format!("follow.sh: 0.1.0's generic {why} - refused\n"),
        );
        assert_eq!(world.tree(), before, "{generic:?}: nothing laid or removed");
    }
}

#[test]
fn a_name_that_climbs_out_of_the_repository_is_refused() {
    refused(&[
        ("q.sql\n../outside.sh\n", "names '../outside.sh', which climbs out of the repository"),
        ("q.sql a/../q.sql\n", "names 'a/../q.sql', which climbs out of the repository"),
        ("q.sql\na/..\n", "names 'a/..', which climbs out of the repository"),
        (
            "#! remove = /bin/rhizoid-test-old.sh\n../q.sql\n",
            "names '../q.sql', which climbs out of the repository",
        ),
        (
            "q.sql\n#! remove = old.sh\n#! remove = ../out/file\n",
            "names '../out/file', which climbs out of the repository",
        ),
        (
            "q.sql\n#! remove = ../out/file",
            "names '../out/file', which climbs out of the repository",
        ),
        ("q.sql\n/a/../own.sql\n", "names '/a/../own.sql', which climbs out of the repository"),
        ("#! pin = ../p.toml\nq.sql\n", "names '../p.toml', which climbs out of the repository"),
        ("#! from = ../x/\nq.sql\n", "names '../x', which climbs out of the repository"),
    ]);
}

#[test]
fn an_absolute_name_is_refused() {
    refused(&[
        ("q.sql\n/rhizoid-test.sql\n", "names '/rhizoid-test.sql', an absolute path"),
        (
            "q.sql\n#! remove = /bin/rhizoid-test-old.sh\n",
            "names '/bin/rhizoid-test-old.sh', an absolute path",
        ),
        (
            "#! pin = /tmp/rhizoid-test-pin.toml\nq.sql\n",
            "names '/tmp/rhizoid-test-pin.toml', an absolute path",
        ),
        ("#! from = /x/\nq.sql\n", "names '/x', an absolute path"),
    ]);
}

#[test]
fn a_name_inside_git_is_refused() {
    refused(&[
        ("#! from = d/\nq.sql\n.git/config\n", "names '.git/config' inside .git"),
        ("a/.git/hooks/x\n", "names 'a/.git/hooks/x' inside .git"),
        (".git\n", "names '.git' inside .git"),
        ("q.sql\n#! remove = .git/index\n", "names '.git/index' inside .git"),
        ("#! pin = .git/config\nq.sql\n", "names '.git/config' inside .git"),
    ]);
}

#[test]
fn a_removal_that_does_not_name_one_path_is_refused() {
    refused(&[
        (
            "q.sql\n#! remove = # x ../out/file\n",
            "has the removal '# x ../out/file': a removal names one path",
        ),
        (
            "q.sql\n#! remove = # x ../out/file",
            "has the removal '# x ../out/file': a removal names one path",
        ),
        (
            "q.sql\n#! remove = fine.sh ../out/file\n",
            "has the removal 'fine.sh ../out/file': a removal names one path",
        ),
        (
            "q.sql\n#! remove = old.sh q.sql\n",
            "has the removal 'old.sh q.sql': a removal names one path",
        ),
        ("q.sql\n#! remove = \n", "has the removal '': a removal names one path"),
        ("q.sql\n#! remove = old.sh\t\n", "has the removal 'old.sh\t': a removal names one path"),
        ("q.sql\n#! remove = old.sh\r\n", "has the removal 'old.sh\r': a removal names one path"),
    ]);
}

/// follow.sh's loop took it for the end of its input and went on: rhizoid refuses it as any empty removal.
#[test]
fn an_empty_removal_on_a_last_line_without_a_newline_is_refused() {
    refused(&[("q.sql\n#! remove = ", "has the removal '': a removal names one path")]);
}
