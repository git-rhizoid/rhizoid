use crate::{made_pin, World};

/// a source with an origin: its name said, and the pin made names it.
#[test]
fn a_made_pin_names_the_sources_owner_and_repository() {
    let world = World::new(
        Some("https://github.com/grenudi/ideal-knowledge-base.git"),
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
        &[],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: ideal-knowledge-base 0.2.0's\n",
            "records/part.sql: ideal-knowledge-base 0.2.0's\n",
            "AGENTS.md: made, from ideal-knowledge-base 0.2.0's generic part\n",
            "ideal-knowledge-base 0.2.0: not followed before -> 0.2.0\n"
        ),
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
        ("devicebase.toml", &made_pin("grenudi/ideal-knowledge-base", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
    ]);
}

/// the pin is a generic file: laid, then moved.
#[test]
fn a_pin_file_that_is_also_listed_is_laid_then_moved() {
    let world = World::new(
        None,
        &[(
            "0.1.0",
            &[
                (
                    "generic",
                    concat!(
                        "#! pin = devicebase.toml\n",
                        "devicebase.toml\n",
                        "queries/phone.sql\n"
                    ),
                ),
                (
                    "devicebase.toml",
                    concat!("# laid by the source\n", "source = \"y/src\"\n", "version = \"9\"\n"),
                ),
                ("queries/phone.sql", "-- phone\n"),
            ],
        )],
        &[("devicebase.toml", "source = \"x/src\"\nversion = \"0.0.1\"\n")],
    );
    world.follow("0.1.0").ended(3, concat!("devicebase.toml: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"devicebase.toml: src 0.1.0's\n",
"queries/phone.sql: src 0.1.0's\n",
"src 0.1.0: 0.0.1 -> 0.1.0\n"), "");
    world.holds(&[
        (
            "devicebase.toml",
            concat!("# laid by the source\n", "source = \"y/src\"\n", "version = \"0.1.0\"\n"),
        ),
        ("queries/phone.sql", "-- phone\n"),
    ]);
}

/// a CRLF pin: sed sees no version nor own.
#[test]
fn a_crlf_pin_has_no_version_nor_own_and_the_pin_does_not_move() {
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
            ("records/part.sql", "-- the base's own part\n"),
            (
                "devicebase.toml",
                concat!(
                    "source = \"x/src\"\r\n",
                    "version = \"0.1.0\"\r\n",
                    "own = [\"records/part.sql\"]\r\n"
                ),
            ),
        ],
    );
    world.follow("0.2.0").ended(1, concat!("queries/phone.sql: src 0.2.0's\n",
"records/part.sql: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"records/part.sql: src 0.2.0's\n",
"AGENTS.md: made, from src 0.2.0's generic part\n"), "follow: the pin did not move\n");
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
                "source = \"x/src\"\r\n",
                "version = \"0.1.0\"\r\n",
                "own = [\"records/part.sql\"]\r\n"
            ),
        ),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
    ]);
}

/// a remote with a trailing slash names the pin it makes as sed reads it.
#[test]
fn a_remote_with_a_trailing_slash_names_the_source_by_its_last_part() {
    let world = World::new(
        Some("https://h/a/b/"),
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
        &[],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: b 0.2.0's\n",
            "records/part.sql: b 0.2.0's\n",
            "AGENTS.md: made, from b 0.2.0's generic part\n",
            "b 0.2.0: not followed before -> 0.2.0\n"
        ),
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
        ("devicebase.toml", &made_pin("b/", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
    ]);
}

/// an idealkb.toml with schema lines, first and further down: both go, the release's put first.
#[test]
fn every_schema_line_goes_and_the_releases_is_put_first() {
    let world = World::new(Some("https://github.com/x/src.git"), &[("0.1.0", &[("generic", "queries/phone.sql\n"),
("queries/phone.sql", "-- phone v1\n")]),
("0.2.0", &[("queries/phone.sql", "-- phone v2\n")])], &[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.1.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"#:schema elsewhere\n",
"version = \"0.1.0\"\n",
"own = []\n"))]);
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// an scp-style GitHub origin: an idealkb.toml without a schema line gets one.
#[test]
fn an_scp_style_github_origin_gets_the_schema_line() {
    let world = World::new(
        Some("git@github.com:x/src.git"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"))],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// a host that only starts like GitHub's (an enterprise or a mirror): no schema line.
#[test]
fn a_host_that_only_starts_like_github_gets_no_schema_line() {
    let world = World::new(
        Some("https://github.example.org/x/src.git"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"))],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.2.0\"\n", "own = []\n")),
        ("queries/phone.sql", "-- phone v2\n"),
    ]);
}

/// the dot in github.com is a dot, not any character: no schema line.
#[test]
fn the_dot_in_github_com_is_a_dot() {
    let world = World::new(
        Some("https://githubXcom/x/src.git"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"))],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.2.0\"\n", "own = []\n")),
        ("queries/phone.sql", "-- phone v2\n"),
    ]);
}

/// an idealkb.toml already naming this release's schema: the line is not doubled.
#[test]
fn the_releases_schema_line_is_not_doubled() {
    let world = World::new(Some("https://github.com/x/src.git"), &[("0.1.0", &[("generic", "queries/phone.sql\n"),
("queries/phone.sql", "-- phone v1\n")]),
("0.2.0", &[("queries/phone.sql", "-- phone v2\n")])], &[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n"))]);
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.2.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// an idealkb.toml with no newline at its end: the schema line put first, the end left without one.
#[test]
fn a_pin_without_a_last_newline_keeps_it_so() {
    let world = World::new(
        Some("https://github.com/x/src"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[("idealkb.toml", "source = \"x/src\"\nversion = \"0.1.0\"")],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// a first follow from GitHub: the idealkb.toml made names the schema.
#[test]
fn a_first_follow_from_github_makes_a_pin_naming_the_schema() {
    let world = World::new(
        Some("https://github.com/x/src.git"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: not followed before -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.2.0/schema/idealkb.schema.json\n",
"# This base follows x/src at the release named here: the files its generic list names, and the part of\n",
"# AGENTS.md and tables.toml between its marker lines. The pin job (ideal-knowledge-base bin/update-pins.sh) moves it;\n",
"# own names the files this base keeps as its own; source is where the job finds its releases.\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// a pin file other than idealkb.toml: its schema line is left as it is, none added.
#[test]
fn a_pin_file_of_another_name_keeps_its_schema_line() {
    let world = World::new(
        Some("https://github.com/x/src.git"),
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
        &[(
            "devicebase.toml",
            concat!(
                "#:schema https://example.org/devicebase.json\n",
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = []\n"
            ),
        )],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: src 0.2.0's\n",
            "AGENTS.md: made, from src 0.2.0's generic part\n",
            "src 0.2.0: 0.1.0 -> 0.2.0\n"
        ),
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
                "#:schema https://example.org/devicebase.json\n",
                "source = \"x/src\"\n",
                "version = \"0.2.0\"\n",
                "own = []\n"
            ),
        ),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
    ]);
}

/// an origin not on GitHub: the idealkb.toml's schema line is left as it is, none added.
#[test]
fn an_origin_off_github_leaves_the_schema_line() {
    let world = World::new(Some("https://codeberg.org/x/src.git"), &[("0.1.0", &[("generic", "queries/phone.sql\n"),
("queries/phone.sql", "-- phone v1\n")]),
("0.2.0", &[("queries/phone.sql", "-- phone v2\n")])], &[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.1.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.1.0\"\n",
"own = []\n"))]);
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: 0.1.0 -> 0.2.0\n",
        "",
    );
    world.holds(&[("idealkb.toml", concat!("#:schema https://raw.githubusercontent.com/x/src/v0.1.0/schema/idealkb.schema.json\n",
"source = \"x/src\"\n",
"version = \"0.2.0\"\n",
"own = []\n")),
("queries/phone.sql", "-- phone v2\n")]);
}

/// a first follow from a host not GitHub: the idealkb.toml made names no schema.
#[test]
fn a_first_follow_off_github_makes_a_pin_without_a_schema() {
    let world = World::new(
        Some("https://codeberg.org/x/src.git"),
        &[
            (
                "0.1.0",
                &[("generic", "queries/phone.sql\n"), ("queries/phone.sql", "-- phone v1\n")],
            ),
            ("0.2.0", &[("queries/phone.sql", "-- phone v2\n")]),
        ],
        &[],
    );
    world.follow("0.2.0").ended(
        0,
        "queries/phone.sql: src 0.2.0's\nsrc 0.2.0: not followed before -> 0.2.0\n",
        "",
    );
    world.holds(&[
        ("idealkb.toml", &made_pin("x/src", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
    ]);
}
