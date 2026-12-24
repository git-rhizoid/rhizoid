use crate::{made_pin, World};

/// a folder slice, laid at the root; a listed file the release lacks ends it, as set -e does.
#[test]
fn a_slice_from_a_folder_is_laid_at_the_root_and_a_file_the_release_lacks_ends_128() {
    let world = World::new(
        None,
        &[(
            "1.0.0",
            &[
                (
                    "generic",
                    concat!(
                        "#! pin = layer.toml\n",
                        "#! from = layer/\n",
                        "queries/slice.sql\n",
                        "bin/tool.sh missing.txt\n"
                    ),
                ),
                ("layer/queries/slice.sql", "-- slice v1\n"),
                ("layer/bin/tool.sh", "tool v1"),
                ("queries/slice.sql", "-- not in the slice\n"),
            ],
        )],
        &[],
    );
    world.follow("1.0.0").ended(
        128,
        "queries/slice.sql: src 1.0.0's\nbin/tool.sh: src 1.0.0's\n",
        "",
    );
    world.holds(&[("bin/tool.sh", "tool v1"), ("queries/slice.sql", "-- slice v1\n")]);
}

/// a CRLF generic: a name with its carriage return.
#[test]
fn a_crlf_generic_names_files_with_their_carriage_return() {
    let world = World::new(
        None,
        &[("0.1.0", &[("generic", "#! pin = p.toml\r\nA.md\r\n"), ("A.md", "a\n")])],
        &[],
    );
    world.follow("0.1.0").ended(128, "", "");
    world.holds(&[]);
}

/// a release that does not exist.
#[test]
fn a_release_that_does_not_exist_ends_2() {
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
        &[(
            "devicebase.toml",
            concat!(
                "source = \"x/src\"\n",
                "version = \"0.1.0\"\n",
                "own = [\"records/part.sql\"]\n"
            ),
        )],
    );
    world.follow("9.9.9").ended(2, "", "follow: no release v9.9.9 in SOURCE\n");
    world.holds(&[(
        "devicebase.toml",
        concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = [\"records/part.sql\"]\n"),
    )]);
}

/// a folder slice followed release by release.
#[test]
fn a_slice_from_a_folder_is_followed_release_by_release() {
    let world = World::new(
        Some("https://github.com/own/slice.git"),
        &[
            (
                "1.0.0",
                &[
                    (
                        "generic",
                        concat!(
                            "#! pin = layer.toml\n",
                            "#! from = layer/\n",
                            "queries/slice.sql\n",
                            "bin/tool.sh\n"
                        ),
                    ),
                    ("layer/queries/slice.sql", "-- slice v1\n"),
                    ("layer/bin/tool.sh", "tool v1\n"),
                    ("queries/slice.sql", "-- the source's own, not in the slice\n"),
                ],
            ),
            ("1.1.0", &[("layer/queries/slice.sql", "-- slice v2\n")]),
        ],
        &[],
    );
    world.follow("1.0.0").ended(
        0,
        concat!(
            "queries/slice.sql: slice 1.0.0's\n",
            "bin/tool.sh: slice 1.0.0's\n",
            "slice 1.0.0: not followed before -> 1.0.0\n"
        ),
        "",
    );
    world.follow("1.1.0").ended(
        0,
        "queries/slice.sql: slice 1.1.0's\nslice 1.1.0: 1.0.0 -> 1.1.0\n",
        "",
    );
    world.holds(&[
        ("bin/tool.sh", "tool v1\n"),
        ("layer.toml", &made_pin("own/slice", "1.1.0")),
        ("queries/slice.sql", "-- slice v2\n"),
    ]);
}
