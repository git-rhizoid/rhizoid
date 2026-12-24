use crate::{made_pin, World};

/// test-follow's own: a second source, its marker part, an own file.
#[test]
fn a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own() {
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
                ],
            ),
        ],
        &[
            (
                "AGENTS.md",
                concat!(
                    "own\n",
                    "<!-- template:begin -->\n",
                    "the template says v1\n",
                    "<!-- template:end -->\n",
                    "mine\n"
                ),
            ),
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
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: the base's own\n",
            "AGENTS.md: its generic part is src 0.2.0's\n",
            "src 0.2.0: 0.1.0 -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        (
            "AGENTS.md",
            concat!(
                "own\n",
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n",
                "mine\n"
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

/// a first follow: the pin made, a part added to a file without markers, a file made.
#[test]
fn a_first_follow_adds_the_part_at_the_end_of_a_file_without_markers() {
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
                ],
            ),
        ],
        &[("AGENTS.md", "the base's own AGENTS, no markers")],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: src 0.2.0's\n",
            "AGENTS.md: src 0.2.0's generic part added at its end\n",
            "src 0.2.0: not followed before -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        (
            "AGENTS.md",
            concat!(
                "the base's own AGENTS, no markers\n",
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n"
            ),
        ),
        ("devicebase.toml", &made_pin("src", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
    ]);
}

/// tables.toml's marked part under the default marker.
#[test]
fn the_default_marker_is_idealkb_and_lines_outside_it_are_kept() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    ("generic", "queries/phone.sql\ntables.toml\n"),
                    ("queries/phone.sql", "-- phone v1\n"),
                    (
                        "tables.toml",
                        concat!(
                            "# the source's\n",
                            "# idealkb:begin\n",
                            "rows = \"v1\"\n",
                            "# idealkb:end\n"
                        ),
                    ),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("queries/phone.sql", "-- phone v2\n"),
                    (
                        "tables.toml",
                        concat!(
                            "# the source's\n",
                            "# idealkb:begin\n",
                            "rows = \"v2\"\n",
                            "# idealkb:end\n"
                        ),
                    ),
                ],
            ),
        ],
        &[
            (
                "tables.toml",
                concat!(
                    "# the base's own tables\n",
                    "# idealkb:begin\n",
                    "rows = \"v1\"\n",
                    "# idealkb:end\n"
                ),
            ),
            (
                "idealkb.toml",
                concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "tables.toml: its generic part is src 0.2.0's\n",
            "src 0.2.0: 0.1.0 -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.2.0\"\n", "own = []\n")),
        ("queries/phone.sql", "-- phone v2\n"),
        (
            "tables.toml",
            concat!(
                "# the base's own tables\n",
                "# idealkb:begin\n",
                "rows = \"v2\"\n",
                "# idealkb:end\n"
            ),
        ),
    ]);
}
