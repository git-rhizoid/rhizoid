use crate::{World, DELETED};

/// an own file the release changed: its diff shown.
#[test]
fn an_own_file_the_release_changed_is_left_and_the_change_shown() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    (
                        "generic",
                        concat!(
                            "#! pin = devicebase.toml\n",
                            "#! marker = template\n",
                            "# a second source\n",
                            "queries/phone.sql\n",
                            "records/part.sql\n",
                            "AGENTS.md\n"
                        ),
                    ),
                    ("queries/phone.sql", "-- phone v1\n"),
                    ("records/part.sql", "-- part v1\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v1\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("queries/phone.sql", "-- phone v2\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v2\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                    ("records/part.sql", "-- part v2\n"),
                ],
            ),
        ],
        &[
            ("records/part.sql", "-- the base's own part\n"),
            (
                "devicebase.toml",
                concat!(
                    "source = \"x/src\"\n",
                    "version = \"0.1.0\"\n",
                    "own = [\"records/part.sql\"]\n"
                ),
            ),
        ],
    );
    world.follow("0.2.0").ended(
        0,
        concat!("queries/phone.sql: src 0.2.0's\n",
"records/part.sql: the base's own; src 0.2.0 changed it - look at whether the base takes it:\n",
"    --- the base's records/part.sql\n",
"    +++ src 0.2.0's\n",
"    @@ -1 +1 @@\n",
"    --- the base's own part\n",
"    +-- part v2\n",
"AGENTS.md: made, from src 0.2.0's generic part\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"),
        "",
    );
    world.holds(&[
        (
            "AGENTS.md",
            concat!(
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n"
            ),
        ),
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.2.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- the base's own part\n"),
    ]);
}

/// an own file the release deleted: the shell stops after its header.
#[test]
fn an_own_file_the_release_no_longer_has_ends_128_after_its_header() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    (
                        "generic",
                        concat!(
                            "#! pin = devicebase.toml\n",
                            "#! marker = template\n",
                            "# a second source\n",
                            "queries/phone.sql\n",
                            "records/part.sql\n",
                            "AGENTS.md\n"
                        ),
                    ),
                    ("queries/phone.sql", "-- phone v1\n"),
                    ("records/part.sql", "-- part v1\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v1\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("queries/phone.sql", "-- phone v2\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v2\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                    ("records/part.sql", DELETED),
                ],
            ),
        ],
        &[
            ("records/part.sql", "-- the base's own part\n"),
            (
                "devicebase.toml",
                concat!(
                    "source = \"x/src\"\n",
                    "version = \"0.1.0\"\n",
                    "own = [\"records/part.sql\"]\n"
                ),
            ),
        ],
    );
    world.follow("0.2.0").ended(128, "queries/phone.sql: src 0.2.0's\nrecords/part.sql: the base's own; src 0.2.0 changed it - look at whether the base takes it:\n", "");
    world.holds(&[
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- the base's own part\n"),
    ]);
}

/// own on two lines and with a tab: only entries between spaces are own.
#[test]
fn only_entries_between_spaces_of_a_one_line_list_are_own() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    (
                        "generic",
                        concat!(
                            "#! pin = devicebase.toml\n",
                            "#! marker = template\n",
                            "# a second source\n",
                            "queries/phone.sql\n",
                            "records/part.sql\n",
                            "AGENTS.md\n"
                        ),
                    ),
                    ("queries/phone.sql", "-- phone v1\n"),
                    ("records/part.sql", "-- part v1\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v1\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("queries/phone.sql", "-- phone v2\n"),
                    (
                        "AGENTS.md",
                        concat!(
                            "top\n",
                            "<!-- template:begin -->\n",
                            "the template says v2\n",
                            "<!-- template:end -->\n",
                            "bottom\n"
                        ),
                    ),
                    ("records/part.sql", "-- part v2\n"),
                ],
            ),
        ],
        &[
            ("records/part.sql", "-- the base's own part\n"),
            ("queries/phone.sql", "-- the base's phone\n"),
            (
                "devicebase.toml",
                concat!(
                    "version = \"0.1.0\"\n",
                    "own = [\"records/part.sql\"]\n",
                    "own = [\"queries/phone.sql\",\t\"AGENTS.md\"]\n"
                ),
            ),
        ],
    );
    world.follow("0.2.0").ended(3, concat!("queries/phone.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"queries/phone.sql: src 0.2.0's\n",
"records/part.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"records/part.sql: src 0.2.0's\n",
"AGENTS.md: made, from src 0.2.0's generic part\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"), "");
    world.holds(&[
        (
            "AGENTS.md",
            concat!(
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n"
            ),
        ),
        (
            "devicebase.toml",
            concat!(
                "version = \"0.2.0\"\n",
                "own = [\"records/part.sql\"]\n",
                "own = [\"queries/phone.sql\",\t\"AGENTS.md\"]\n"
            ),
        ),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v2\n"),
    ]);
}
