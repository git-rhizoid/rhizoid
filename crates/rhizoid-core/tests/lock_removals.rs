//! Which lock lines a tool bump may name as taken out on purpose. The locks are captured text:
//! linux-phone-oco/surya-lab's tests/write-on-virtual-disks/Cargo.lock at the parent and at the merge of its #829
//! (ba1467e, 47f4d2b: lpoco-manifest 0.72.1 -> 0.74.1) and of its #789 (d32849f, c4d15e5: lpoco-attended
//! 0.47.66 -> 0.47.67), the two bumps land refused. Each case that must be refused is one of them, changed by one thing.

use rhizoid_core::graph::PinRead;
use rhizoid_core::lock_removals::{only_the_bumps, Moved};

const BEFORE_829: &str = include_str!("fixtures/locks/surya-829-before.lock");
const AFTER_829: &str = include_str!("fixtures/locks/surya-829-after.lock");
const BEFORE_789: &str = include_str!("fixtures/locks/surya-789-before.lock");
const AFTER_789: &str = include_str!("fixtures/locks/surya-789-after.lock");

/// What the bump of surya's `package` pin from `old` to `new` moved: lab-tools tags `PACKAGE-vVERSION`.
fn moved(package: &str, old: &str, new: &str) -> Moved {
    let tag =
        |v: &str| format!("git+https://github.com/linux-phone-oco/lab-tools?tag={package}-v{v}");
    Moved { package: package.into(), from: tag(old), to: tag(new), version: new.into() }
}

/// `lock` with the one place that reads `from` reading `to`.
fn changed(lock: &str, from: &str, to: &str) -> String {
    assert_eq!(lock.matches(from).count(), 1, "{from:?} is in the lock once");
    lock.replacen(from, to, 1)
}

/// `lock` without the package `name` that no bump here touches: its entry and every mention of it.
fn without(lock: &str, name: &str) -> String {
    let start = lock.find(&format!("[[package]]\nname = \"{name}\"\n")).unwrap();
    let end = start + lock[start + 1..].find("[[package]]").unwrap() + 1;
    let mention = format!(" \"{name}\",\n");
    assert!(lock.contains(&mention), "{name} is needed by another entry");
    format!("{}{}", &lock[..start], &lock[end..]).replace(&mention, "")
}

fn manifest_bump(before: &str, after: &str) -> bool {
    only_the_bumps(before, after, &moved("lpoco-manifest", "0.72.1", "0.74.1"))
}

#[test]
fn the_old_version_of_the_pinned_package_and_what_only_it_brought_are_the_bumps_own() {
    // lpoco-manifest 0.72.1 (the pinned package) and the image-install, image-set and osfact of its tag
    assert!(manifest_bump(BEFORE_829, AFTER_829));
}

#[test]
fn what_the_old_release_of_the_pinned_package_brought_under_another_name_is_the_bumps_own() {
    // lpoco-attended 0.47.66 goes, and the lpoco-manifest 0.71.18 only it needed, with that tag's three
    let attended = moved("lpoco-attended", "0.47.66", "0.47.67");
    assert!(only_the_bumps(BEFORE_789, AFTER_789, &attended));
}

#[test]
fn removals_of_another_packages_pin_are_not_the_bumps() {
    let attended = moved("lpoco-attended", "0.48.1", "0.48.2");
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &attended));
    let finder = moved("lpoco-root-finder", "0.1.0", "0.1.1");
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &finder));
}

#[test]
fn the_pinned_packages_name_from_another_source_is_not_the_old_pin() {
    // the lpoco-manifest that went was tagged 0.72.1; a bump of a pin at another tag, or another repository, did
    // not move it
    let other_tag = moved("lpoco-manifest", "0.71.18", "0.74.1");
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &other_tag));
    let mut fork = moved("lpoco-manifest", "0.72.1", "0.74.1");
    fork.from = fork.from.replace("linux-phone-oco", "a-fork");
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &fork));
}

#[test]
fn a_staying_package_moved_to_another_source_than_the_new_pin_is_not_the_bumps() {
    let mut elsewhere = moved("lpoco-manifest", "0.72.1", "0.74.1");
    elsewhere.to = elsewhere.to.replace("0.74.1", "0.75.0");
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &elsewhere));
}

#[test]
fn an_unrelated_removal_alone_is_not_the_bumps() {
    // only surya-steps needs base64
    assert!(!manifest_bump(BEFORE_829, &without(BEFORE_829, "base64")));
}

#[test]
fn a_mix_of_the_bumps_removals_and_an_unrelated_one_is_not_the_bumps() {
    assert!(!manifest_bump(BEFORE_829, &without(AFTER_829, "base64")));
    // it is that one removal that refuses it: gone from both locks, the bump's own are its own again
    assert!(manifest_bump(&without(BEFORE_829, "base64"), &without(AFTER_829, "base64")));
}

#[test]
fn a_package_the_old_release_needed_and_a_staying_one_needed_too_is_not_the_bumps() {
    // the old tag's osfact 0.65.6 needed abootimg-oxide, and so does the osfact 0.65.8 that stays
    assert!(!manifest_bump(BEFORE_829, &without(AFTER_829, "abootimg-oxide")));
}

#[test]
fn a_staying_package_that_drops_the_pinned_package_is_not_the_bumps() {
    // surya-steps' own dependency on it, gone rather than moved
    let after = changed(
        AFTER_829,
        " \"lpoco-manifest\",\n \"lpoco-root-finder\",\n",
        " \"lpoco-root-finder\",\n",
    );
    assert!(!manifest_bump(BEFORE_829, &after));
}

#[test]
fn another_packages_version_change_beside_the_bump_is_not_the_bumps() {
    let after = changed(
        AFTER_829,
        "name = \"base64\"\nversion = \"0.22.1\"",
        "name = \"base64\"\nversion = \"0.22.0\"",
    );
    assert!(!manifest_bump(BEFORE_829, &after));
}

#[test]
fn a_changed_checksum_beside_the_bump_is_not_the_bumps() {
    let after = changed(AFTER_829, "checksum = \"72b3254f", "checksum = \"00000000");
    assert!(!manifest_bump(BEFORE_829, &after));
}

#[test]
fn a_dependency_a_staying_package_lost_is_not_the_bumps() {
    let after = changed(AFTER_829, " \"base64\",\n", "");
    assert!(!manifest_bump(BEFORE_829, &after));
}

#[test]
fn a_changed_lock_format_is_not_the_bumps() {
    let after = changed(AFTER_829, "\nversion = 4\n", "\nversion = 3\n");
    assert!(!manifest_bump(BEFORE_829, &after));
}

#[test]
fn the_pinned_package_at_the_version_bumped_to_is_never_taken_out() {
    let mut same = moved("lpoco-manifest", "0.72.1", "0.74.1");
    same.version = "0.72.1".into();
    assert!(!only_the_bumps(BEFORE_829, AFTER_829, &same));
}

#[test]
fn a_lock_that_lost_nothing_or_does_not_read_names_nothing() {
    assert!(!manifest_bump(AFTER_829, AFTER_829));
    assert!(!manifest_bump(BEFORE_829, "not a lock ="));
    assert!(!manifest_bump("[[package]]\nname = \"x\"\n", AFTER_829));
}

#[test]
fn what_moved_is_the_git_dependency_the_pins_key_names_at_its_old_and_new_tag() {
    let manifest = |tag: &str| {
        format!(
            "[dependencies]\nosfact = {{ git = \"u\", tag = \"{tag}\" }}\n\
             renamed = {{ package = \"real\", git = \"u\", tag = \"{tag}\" }}\nversioned = \"1\"\n\n\
             [workspace.dependencies.shared]\ngit = \"u\"\ntag = \"{tag}\"\n\n\
             [patch.\"https://x\".patched]\ngit = \"v\"\ntag = \"{tag}\"\n"
        )
    };
    let read = |key: &str| {
        let key = PinRead::Key(key.split('|').map(str::to_string).collect());
        Moved::read(&key, &manifest("v1"), &manifest("v2"), "2")
    };
    let of = |package: &str, git: &str| {
        Some(Moved {
            package: package.into(),
            from: format!("git+{git}?tag=v1"),
            to: format!("git+{git}?tag=v2"),
            version: "2".into(),
        })
    };
    // docs' edge osfact-library pins dependencies.osfact.tag: the package is the key's, not the edge's name
    assert_eq!(read("dependencies|osfact|tag"), of("osfact", "u"));
    assert_eq!(read("dependencies|renamed|tag"), of("real", "u"));
    assert_eq!(read("workspace|dependencies|shared|tag"), of("shared", "u"));
    assert_eq!(read("patch|https://x|patched|tag"), of("patched", "v"));
    // a pin that names no Cargo git dependency by a tag moved nothing a lock can be judged by
    assert_eq!(read("dependencies|versioned"), None);
    assert_eq!(read("procedures|surya-pack-root|osfact"), None);
    let line = PinRead::Line { before: "a".into(), after: "b".into() };
    assert_eq!(Moved::read(&line, &manifest("v1"), &manifest("v2"), "2"), None);
}
