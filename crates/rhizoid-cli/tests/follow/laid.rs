use crate::{made_pin, World};

/// the base changed a whole generic file and its marked part: both said, exit 3.
#[test]
fn a_generic_file_and_part_the_base_changed_are_replaced_said_and_end_3() {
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
                    "the base's own words\n",
                    "<!-- template:end -->\n",
                    "mine\n"
                ),
            ),
            ("queries/phone.sql", "-- phone, changed by the base\n"),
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
    world.follow("0.2.0").ended(3, concat!("queries/phone.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"queries/phone.sql: src 0.2.0's\n",
"records/part.sql: the base's own\n",
"AGENTS.md: the base changed its generic part - replaced; the diff shows the change to send upstream\n",
"AGENTS.md: its generic part is src 0.2.0's\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"), "");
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
    ]);
}

/// a first follow over a file of the base's own.
#[test]
fn a_first_follow_over_a_different_file_of_the_bases_ends_3() {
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
        &[("queries/phone.sql", "-- the base's phone\n")],
    );
    world.follow("0.2.0").ended(3, concat!("queries/phone.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"queries/phone.sql: src 0.2.0's\n",
"tables.toml: made, from src 0.2.0's generic part\n",
"src 0.2.0: not followed before -> 0.2.0\n"), "");
    world.holds(&[
        ("idealkb.toml", &made_pin("src", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("tables.toml", concat!("# idealkb:begin\n", "rows = \"v2\"\n", "# idealkb:end\n")),
    ]);
}

/// a file as the pinned release had it is replaced without a word, and again changes nothing.
#[test]
fn a_file_as_the_pinned_release_had_it_is_replaced_quietly_and_again_nothing_changes() {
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
            ("queries/phone.sql", "-- phone v1\n"),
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
            "tables.toml: made, from src 0.2.0's generic part\n",
            "src 0.2.0: 0.1.0 -> 0.2.0\n"
        ),
        "",
    );
    world.follow("0.2.0").ended(0, "src 0.2.0: 0.2.0 -> 0.2.0\n", "");
    world.holds(&[
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.2.0\"\n", "own = []\n")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("tables.toml", concat!("# idealkb:begin\n", "rows = \"v2\"\n", "# idealkb:end\n")),
    ]);
}
