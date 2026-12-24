use crate::World;

/// a removal line that reads as a comment is checked too, and refused.
#[test]
fn a_removal_that_reads_as_a_comment_is_checked_and_refused() {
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
                    (
                        "generic",
                        "#! remove = # gone: /bin/rhizoid-test-old.sh\nqueries/phone.sql\n",
                    ),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("bin/rhizoid-test-old.sh", "old\n"),
            (
                "idealkb.toml",
                concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.2.0").ended(2, "", "follow.sh: 0.2.0's generic has the removal '# gone: /bin/rhizoid-test-old.sh': a removal names one path - refused\n");
    world.holds(&[
        ("bin/rhizoid-test-old.sh", "old\n"),
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n")),
    ]);
}

/// removed files are deleted and said, an own one too, an install script at the root; one not there is silent.
#[test]
fn removed_files_are_deleted_and_said_own_ones_and_install_scripts_too() {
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
                    (
                        "generic",
                        concat!(
                            "#! remove = bin/old.sh\n",
                            "#! remove = queries/old.sql\n",
                            "#! remove = bin/install-tad.sh\n",
                            "#! remove = never/there\n",
                            "queries/phone.sql\n",
                            "bin/install-ikb.sh\n"
                        ),
                    ),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("tad.toml", "base = \"kb\"\n"),
            ("kb/bin/old.sh", "old\n"),
            ("kb/queries/old.sql", "-- the base's own\n"),
            ("kb/bin/install-tad.sh", "# stays: not where it is laid\n"),
            ("bin/install-tad.sh", "# tad v1\n"),
            ("bin/old.sh", "stays: not in the base folder\n"),
            ("idealkb.toml", "version = \"0.1.0\"\nown = [\"queries/old.sql\"]\n"),
        ],
    );
    world.follow("0.2.0").ended(
        0,
        concat!(
            "queries/phone.sql: src 0.2.0's\n",
            "bin/install-ikb.sh: src 0.2.0's\n",
            "bin/old.sh: removed - src 0.2.0 no longer carries it\n",
            "queries/old.sql: removed - src 0.2.0 no longer carries it\n",
            "bin/install-tad.sh: removed - src 0.2.0 no longer carries it\n",
            "src 0.2.0: 0.1.0 -> 0.2.0\n"
        ),
        "",
    );
    world.holds(&[
        ("bin/install-ikb.sh", "# ikb v2\n"),
        ("bin/old.sh", "stays: not in the base folder\n"),
        ("idealkb.toml", "version = \"0.2.0\"\nown = [\"queries/old.sql\"]\n"),
        ("kb/bin/install-tad.sh", "# stays: not where it is laid\n"),
        ("kb/queries/phone.sql", "-- phone v1\n"),
        ("tad.toml", "base = \"kb\"\n"),
    ]);
}

/// removing a folder ends it as rm -f does, what was said kept, the pin not moved.
#[test]
fn removing_a_folder_ends_1_and_the_pin_is_not_moved() {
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
                    ("generic", "#! remove = adir\nqueries/phone.sql\n"),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("adir/.keep", ""),
            (
                "idealkb.toml",
                concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.2.0").ended(
        1,
        "queries/phone.sql: src 0.2.0's\n",
        "rm: cannot remove 'BASE/adir': Is a directory\n",
    );
    world.holds(&[
        ("adir/.keep", ""),
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n")),
        ("queries/phone.sql", "-- phone v1\n"),
    ]);
}

/// a listed file the release lacks ends it before anything is removed.
#[test]
fn a_listed_file_the_release_lacks_ends_128_before_any_removal() {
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
                    ("generic", "#! remove = bin/old.sh\nmissing.txt\n"),
                    ("bin/install-ikb.sh", "# ikb v2\n"),
                    ("bin/install-tad.sh", "# tad v2\n"),
                ],
            ),
        ],
        &[
            ("bin/old.sh", "old\n"),
            (
                "idealkb.toml",
                concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.2.0").ended(128, "", "");
    world.holds(&[
        ("bin/old.sh", "old\n"),
        ("idealkb.toml", concat!("source = \"x/src\"\n", "version = \"0.1.0\"\n", "own = []\n")),
    ]);
}

/// a removal is said once.
#[test]
fn a_removal_is_said_once() {
    let world = World::new(
        None,
        &[(
            "0.1.0",
            &[
                ("generic", "queries/a.sql\n#! remove = bin/old.sh\n"),
                ("queries/a.sql", "-- a v1\n"),
            ],
        )],
        &[
            ("bin/old.sh", "old\n"),
            (
                "idealkb.toml",
                concat!("source = \"x/rsrc\"\n", "version = \"0.0.1\"\n", "own = []\n"),
            ),
        ],
    );
    world.follow("0.1.0").ended(
        0,
        concat!(
            "queries/a.sql: src 0.1.0's\n",
            "bin/old.sh: removed - src 0.1.0 no longer carries it\n",
            "src 0.1.0: 0.0.1 -> 0.1.0\n"
        ),
        "",
    );
    world.follow("0.1.0").ended(0, "src 0.1.0: 0.1.0 -> 0.1.0\n", "");
    // the folder a removal empties stays
    world.holds(&[
        ("bin/", ""),
        ("idealkb.toml", concat!("source = \"x/rsrc\"\n", "version = \"0.1.0\"\n", "own = []\n")),
        ("queries/a.sql", "-- a v1\n"),
    ]);
}
