use crate::{made_pin, World};

/// a base in a folder (base = in the root tad.toml): laid there, an own file diffed there, the pin at the root.
#[test]
fn a_base_in_a_folder_is_laid_there_with_the_pin_at_the_root() {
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
            (
                "tad.toml",
                concat!("name = \"x\"\n", "base = \"knowledge-base\"\n", "base = \"second\"\n"),
            ),
            (
                "knowledge-base/AGENTS.md",
                concat!(
                    "own\n",
                    "<!-- template:begin -->\n",
                    "the template says v1\n",
                    "<!-- template:end -->\n",
                    "mine\n"
                ),
            ),
            ("knowledge-base/records/part.sql", "-- the base's own part\n"),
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
"AGENTS.md: its generic part is src 0.2.0's\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"),
        "",
    );
    world.holds(&[
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.2.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        (
            "knowledge-base/AGENTS.md",
            concat!(
                "own\n",
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n",
                "mine\n"
            ),
        ),
        ("knowledge-base/queries/phone.sql", "-- phone v2\n"),
        ("knowledge-base/records/part.sql", "-- the base's own part\n"),
        (
            "tad.toml",
            concat!("name = \"x\"\n", "base = \"knowledge-base\"\n", "base = \"second\"\n"),
        ),
    ]);
}

/// a base folder written ./kb/: laid in kb.
#[test]
fn a_base_folder_written_with_dot_and_slash_is_that_folder() {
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
        &[("tad.toml", "base = \"./kb/\"\n"), ("kb/.keep", "")],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: src 0.2.0's\n",
            "AGENTS.md: made, from src 0.2.0's generic part\n",
            "src 0.2.0: not followed before -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        ("devicebase.toml", &made_pin("src", "0.2.0")),
        ("kb/.keep", ""),
        (
            "kb/AGENTS.md",
            concat!(
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n"
            ),
        ),
        ("kb/queries/phone.sql", "-- phone v2\n"),
        ("kb/records/part.sql", "-- part v1\n"),
        ("tad.toml", "base = \"./kb/\"\n"),
    ]);
}

/// odd tad.toml lines: a CRLF, an indented and a commented base line are not read; a..b is refused.
#[test]
fn only_a_plain_base_line_is_read_and_one_holding_two_dots_is_refused() {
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
                "tad.toml",
                concat!(
                    "base = \"crlf\"\r\n",
                    "  base = \"indented\"\n",
                    "base = \"c\" # a comment\n",
                    "base = \"a..b\"\n"
                ),
            ),
            ("a..b/.keep", ""),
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
        2,
        "",
        "base-dir: base = \"a..b\" must be a folder inside the repository\n",
    );
    world.holds(&[
        ("a..b/.keep", ""),
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        (
            "tad.toml",
            concat!(
                "base = \"crlf\"\r\n",
                "  base = \"indented\"\n",
                "base = \"c\" # a comment\n",
                "base = \"a..b\"\n"
            ),
        ),
    ]);
}

/// a base folder name beyond ASCII is found.
#[test]
fn a_base_folder_named_beyond_ascii_is_found() {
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
        &[("tad.toml", "base = \"ké\"\n"), ("ké/.keep", "")],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: src 0.2.0's\n",
            "AGENTS.md: made, from src 0.2.0's generic part\n",
            "src 0.2.0: not followed before -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        ("devicebase.toml", &made_pin("src", "0.2.0")),
        ("ké/.keep", ""),
        (
            "ké/AGENTS.md",
            concat!(
                "<!-- template:begin -->\n",
                "the template says v2\n",
                "<!-- template:end -->\n"
            ),
        ),
        ("ké/queries/phone.sql", "-- phone v2\n"),
        ("ké/records/part.sql", "-- part v1\n"),
        ("tad.toml", "base = \"ké\"\n"),
    ]);
}

/// base = "" is the root.
#[test]
fn an_empty_base_is_the_root() {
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
        &[("tad.toml", "base = \"\"\n")],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "records/part.sql: src 0.2.0's\n",
            "AGENTS.md: made, from src 0.2.0's generic part\n",
            "src 0.2.0: not followed before -> 0.2.0\n"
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
        ("devicebase.toml", &made_pin("src", "0.2.0")),
        ("queries/phone.sql", "-- phone v2\n"),
        ("records/part.sql", "-- part v1\n"),
        ("tad.toml", "base = \"\"\n"),
    ]);
}

/// a base folder outside the repository is refused.
#[test]
fn a_base_folder_outside_the_repository_is_refused() {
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
            ("tad.toml", "base = \"../out\"\n"),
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
        2,
        "",
        "base-dir: base = \"../out\" must be a folder inside the repository\n",
    );
    world.holds(&[
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        ("tad.toml", "base = \"../out\"\n"),
    ]);
}

/// an absolute base folder is refused.
#[test]
fn an_absolute_base_folder_is_refused() {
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
            ("tad.toml", "base = \"/tmp\"\n"),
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
        2,
        "",
        "base-dir: base = \"/tmp\" must be a folder inside the repository\n",
    );
    world.holds(&[
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        ("tad.toml", "base = \"/tmp\"\n"),
    ]);
}

/// a base folder that is not there is refused.
#[test]
fn a_base_folder_that_is_not_there_is_refused() {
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
            ("tad.toml", "base = \"nothere\"\n"),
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
    world.follow("0.2.0").ended(2, "", "base-dir: the base folder BASE/nothere does not exist\n");
    world.holds(&[
        (
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        ),
        ("tad.toml", "base = \"nothere\"\n"),
    ]);
}

/// a folder base: the install scripts laid at the repository root, a changed one said there.
#[test]
fn the_install_scripts_of_a_folder_base_are_laid_at_the_repository_root() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    ("generic", "queries/phone.sql\nbin/install-ikb.sh bin/install-tad.sh\n"),
                    ("queries/phone.sql", "-- phone v1\n"),
                    ("bin/install-ikb.sh", "# ikb v1\n"),
                    ("bin/install-tad.sh", "# tad v1\n"),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("generic", "queries/phone.sql\nbin/install-ikb.sh bin/install-tad.sh\n"),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("tad.toml", "base = \"kb\"\n"),
            ("kb/.keep", ""),
            ("bin/install-tad.sh", "# the base's tad\n"),
            (
                "idealkb.toml",
                concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.2.0").ended(3, concat!("queries/phone.sql: src 0.2.0's\n",
"bin/install-ikb.sh: src 0.2.0's\n",
"bin/install-tad.sh: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n",
"bin/install-tad.sh: src 0.2.0's\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"), "");
    world.holds(&[
        ("bin/install-ikb.sh", "# ikb v2\n"),
        ("bin/install-tad.sh", "# tad v2\n"),
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.2.0\"\n", "own = []\n")),
        ("kb/.keep", ""),
        ("kb/queries/phone.sql", "-- phone v1\n"),
        ("tad.toml", "base = \"kb\"\n"),
    ]);
}

/// a folder base: an own install script is diffed at the repository root.
#[test]
fn an_own_install_script_is_compared_at_the_repository_root() {
    let world = World::new(
        None,
        &[
            (
                "0.1.0",
                &[
                    ("generic", "queries/phone.sql\nbin/install-ikb.sh bin/install-tad.sh\n"),
                    ("queries/phone.sql", "-- phone v1\n"),
                    ("bin/install-ikb.sh", "# ikb v1\n"),
                    ("bin/install-tad.sh", "# tad v1\n"),
                ],
            ),
            (
                "0.2.0",
                &[
                    ("generic", "queries/phone.sql\nbin/install-ikb.sh bin/install-tad.sh\n"),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("tad.toml", "base = \"kb\"\n"),
            ("kb/.keep", ""),
            ("bin/install-ikb.sh", "# the base's ikb\n"),
            ("idealkb.toml", "version = \"0.1.0\"\nown = [\"bin/install-ikb.sh\"]\n"),
        ],
    );
    world.follow("0.2.0").ended(
        0,
        concat!("queries/phone.sql: src 0.2.0's\n",
"bin/install-ikb.sh: the base's own; src 0.2.0 changed it - look at whether the base takes it:\n",
"    --- the base's bin/install-ikb.sh\n",
"    +++ src 0.2.0's\n",
"    @@ -1 +1 @@\n",
"    -# the base's ikb\n",
"    +# ikb v2\n",
"bin/install-tad.sh: src 0.2.0's\n",
"src 0.2.0: 0.1.0 -> 0.2.0\n"),
        "",
    );
    world.holds(&[
        ("bin/install-ikb.sh", "# the base's ikb\n"),
        ("bin/install-tad.sh", "# tad v2\n"),
        ("idealkb.toml", "version = \"0.2.0\"\nown = [\"bin/install-ikb.sh\"]\n"),
        ("kb/.keep", ""),
        ("kb/queries/phone.sql", "-- phone v1\n"),
        ("tad.toml", "base = \"kb\"\n"),
    ]);
}
