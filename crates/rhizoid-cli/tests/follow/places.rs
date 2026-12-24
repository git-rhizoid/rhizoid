//! Where a file would be written or deleted: never outside the repository or into `.git`, whatever symlinks the
//! follower has. Every refusal is exit 2 before anything is laid or removed, and nothing outside is touched.

use crate::World;

const PIN: (&str, &str) = ("idealkb.toml", "version = \"0.0.1\"\nown = []\n");
const LAID_OUTSIDE: &str = "would be laid outside the repository through a symlink";
const IS_A_LINK: &str = "is a symlink in this base";

/// A source of one release whose list is `generic`, and a follower holding `files` and the symlinks `links`.
fn world(generic: &str, files: &[(&str, &str)], links: &[(&str, &str)]) -> World {
    let world = World::new(
        None,
        &[(
            "0.1.0",
            &[
                ("generic", generic),
                ("q.sql", "-- q\n"),
                ("first.sql", "-- first\n"),
                ("d/q.sql", "-- d q\n"),
                ("newdir/a", "a\n"),
                ("link/b", "b\n"),
                ("cfg/config", "[core]\n"),
                ("meta/config", "[core]\n"),
                ("bin/install-ikb.sh", "# ikb\n"),
            ],
        )],
        files,
    );
    world.with_outside();
    for (link, to) in links {
        world.link(link, to);
    }
    world
}

/// The follow refuses `f` for `why`, and leaves the follower and what is outside it as they were.
#[track_caller]
fn refused(world: &World, f: &str, why: &str) {
    let before = world.tree();
    world.follow("0.1.0").ended(2, "", &format!("follow.sh: '{f}' {why} - refused\n"));
    assert_eq!(world.tree(), before, "{f}: nothing laid or removed");
    world.outside_untouched();
}

#[test]
fn a_listed_removed_pin_or_own_file_that_is_a_symlink_is_refused() {
    refused(
        &world("first.sql\nq.sql\n", &[PIN], &[("q.sql", "../outside/q.sql")]),
        "q.sql",
        IS_A_LINK,
    );
    // one that stays inside too, and one that leads nowhere
    refused(&world("q.sql\n", &[PIN, ("real", "r\n")], &[("q.sql", "real")]), "q.sql", IS_A_LINK);
    refused(&world("q.sql\n", &[PIN], &[("q.sql", "../outside/made")]), "q.sql", IS_A_LINK);
    refused(
        &world("q.sql\n#! remove = old\n", &[PIN], &[("old", "../outside/victim")]),
        "old",
        IS_A_LINK,
    );
    refused(
        &world("q.sql\n", &[], &[("idealkb.toml", "../outside/victim")]),
        "idealkb.toml",
        IS_A_LINK,
    );
    let own = ("idealkb.toml", "version = \"0.0.1\"\nown = [\"q.sql\"]\n");
    refused(&world("q.sql\n", &[own], &[("q.sql", "../outside/q.sql")]), "q.sql", IS_A_LINK);
}

#[test]
fn a_place_under_a_folder_that_leads_outside_is_refused() {
    let out = [("d", "../outside")];
    refused(&world("first.sql\nd/q.sql\n", &[PIN], &out), "d/q.sql", LAID_OUTSIDE);
    refused(&world("q.sql\n#! remove = d/victim\n", &[PIN], &out), "d/victim", LAID_OUTSIDE);
    refused(&world("#! pin = d/p.toml\nq.sql\n", &[], &out), "d/p.toml", LAID_OUTSIDE);
    let folder_base = [PIN, ("tad.toml", "base = \"kb\"\n"), ("kb/.keep", "")];
    refused(
        &world("bin/install-ikb.sh\n", &folder_base, &[("bin", "../outside")]),
        "bin/install-ikb.sh",
        LAID_OUTSIDE,
    );
    let base_is_a_link = [PIN, ("tad.toml", "base = \"kb\"\n")];
    refused(&world("q.sql\n", &base_is_a_link, &[("kb", "../outside")]), "q.sql", LAID_OUTSIDE);
}

#[test]
fn a_symlinked_folder_that_stays_inside_is_laid_through() {
    let world = world("d/q.sql\n", &[PIN, ("real/.keep", "")], &[("d", "real")]);
    world.follow("0.1.0").ended(0, "d/q.sql: src 0.1.0's\nsrc 0.1.0: 0.0.1 -> 0.1.0\n", "");
    world.holds(&[
        ("d", "-> real"),
        ("idealkb.toml", "version = \"0.1.0\"\nown = []\n"),
        ("real/.keep", ""),
        ("real/q.sql", "-- d q\n"),
    ]);
    world.outside_untouched();
}

/// A `.git` that is a file names the git folder (`gitdir: PATH`): that folder, inside the repository, is `.git` too.
#[test]
fn the_git_folder_a_git_file_names_is_refused() {
    // git drops the line's end, a carriage return with it
    for dot_git in ["gitdir: meta\n", "gitdir: meta\r\n"] {
        let files = [PIN, (".git", dot_git), ("meta/config", "mine\n")];
        refused(&world("meta/config\n", &files, &[]), "meta/config", "would be laid inside .git");
    }
}

/// `.git` under another name - a follower whose `.git` is a link to its git folder - is `.git` all the same.
#[test]
fn the_git_folder_under_another_name_is_refused() {
    let world = world(
        "cfg/config\n",
        &[PIN, ("gitdir/config", "mine\n")],
        &[(".git", "gitdir"), ("cfg", ".git")],
    );
    refused(&world, "cfg/config", "would be laid inside .git");
}

/// follow.sh let these through (rhizoid is stricter): a dangling folder, a folder that leads out once laid into,
/// a folder leading into `.git`, a listed name ending in `/`, a removal starting with `#` under a symlink.
#[test]
fn what_the_shell_let_through_a_symlink_is_refused() {
    let cases = [
        (
            "first.sql\nd/q.sql\n",
            ("d", "../outside/none"),
            "d/q.sql",
            "would be laid through a dangling symlink",
        ),
        // dangling until the file listed first makes `newdir`: then it leads out
        (
            "newdir/a\nlink/b\n",
            ("link", "newdir/../../outside"),
            "link/b",
            "would be laid through a dangling symlink",
        ),
        ("cfg/config\n", ("cfg", ".git"), "cfg/config", "would be laid inside .git"),
        ("d/\n", ("d", "../outside"), "d/", IS_A_LINK),
        ("q.sql\n#! remove = #d/victim\n", ("#d", "../outside"), "#d/victim", LAID_OUTSIDE),
    ];
    for (generic, link, f, why) in cases {
        refused(&world(generic, &[PIN, (".git/config", "mine\n")], &[link]), f, why);
    }
}

/// A folder where a listed file goes, holding a link out under the file's name: follow.sh's `cp` went into the
/// folder and through the link; rhizoid's write fails on the folder.
#[test]
fn a_folder_where_a_file_goes_is_not_written_into() {
    let world = world("q.sql\n", &[PIN], &[("q.sql/new", "../../outside/victim")]);
    world.follow("0.1.0").ended(2, "", "rhizoid: BASE/q.sql: Is a directory (os error 21)\n");
    world.outside_untouched();
}

/// follow.sh moved the pin with `sed -i`, a new file under the name: a pin that is also a file elsewhere (a hard
/// link) leaves that one as it is, and a read-only pin moves, keeping its mode.
#[test]
fn the_pin_is_replaced_never_written_through() {
    use std::os::unix::fs::PermissionsExt;
    let world = world("q.sql\n", &[PIN], &[]);
    let pin = world.repo.join("idealkb.toml");
    let linked = world.repo.parent().unwrap().join("linked");
    std::fs::hard_link(&pin, &linked).unwrap();
    std::fs::set_permissions(&pin, std::fs::Permissions::from_mode(0o444)).unwrap();
    world.follow("0.1.0").ended(0, "q.sql: src 0.1.0's\nsrc 0.1.0: 0.0.1 -> 0.1.0\n", "");
    world.holds(&[("idealkb.toml", "version = \"0.1.0\"\nown = []\n"), ("q.sql", "-- q\n")]);
    assert_eq!(std::fs::read_to_string(&linked).unwrap(), PIN.1, "the file elsewhere");
    assert_eq!(std::fs::metadata(&pin).unwrap().permissions().mode() & 0o777, 0o444);
}

/// A pin that is there and cannot be read is not a pin to be made anew: it ends it before anything is laid.
#[test]
fn a_pin_that_cannot_be_read_stops_it() {
    use std::os::unix::fs::PermissionsExt;
    let world = world("q.sql\n", &[PIN], &[]);
    let pin = world.repo.join("idealkb.toml");
    let mode =
        |mode| std::fs::set_permissions(&pin, std::fs::Permissions::from_mode(mode)).unwrap();
    mode(0o000);
    if std::fs::read(&pin).is_ok() {
        return; // root reads it all the same
    }
    world.follow("0.1.0").ended(2, "", "sed: can't read BASE/idealkb.toml: Permission denied\n");
    mode(0o644);
    world.holds(&[PIN]);
}
