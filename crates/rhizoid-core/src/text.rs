//! The small readings `status` makes of files: pure functions of text, each pinned by its test.

/// The non-comment lines between `MARKER:begin` and `MARKER:end` lines, the marker lines themselves included
/// when they are not comments. A file may hold the part more than once.
pub fn marked_part<'a>(text: &'a str, marker: &str) -> Vec<&'a str> {
    let begin = format!("{marker}:begin");
    let end = format!("{marker}:end");
    let mut on = false;
    let mut part = Vec::new();
    for line in text.lines() {
        if line.contains(&begin) {
            on = true;
        }
        if on && !line.trim_start().starts_with('#') {
            part.push(line);
        }
        if line.contains(&end) {
            on = false;
        }
    }
    // as the shell reads a part (`$(...)`), blank lines at its end are no part of it
    while part.last() == Some(&"") {
        part.pop();
    }
    part
}

/// Every line from a `MARKER:begin` line to the next `MARKER:end` line, both included, comments as well:
/// what a follower must carry unchanged.
pub fn raw_marked_part<'a>(text: &'a str, marker: &str) -> Vec<&'a str> {
    let begin = format!("{marker}:begin");
    let end = format!("{marker}:end");
    let mut on = false;
    let mut part = Vec::new();
    for line in text.lines() {
        if line.contains(&begin) {
            on = true;
        }
        if on {
            part.push(line);
        }
        if line.contains(&end) {
            on = false;
        }
    }
    part
}

/// The names of the tables a file declares: lines that start `[tables.NAME]`, NAME of `a-z` and `_`.
pub fn table_names<'a>(lines: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    lines
        .into_iter()
        .filter_map(|l| {
            let name = l.strip_prefix("[tables.")?.split_once(']')?.0;
            (!name.is_empty() && name.chars().all(|c| c.is_ascii_lowercase() || c == '_'))
                .then(|| name.to_string())
        })
        .collect()
}

/// How many lines of `want` are not in the longest run of lines `want` and `have` share in order:
/// what `diff want have` would mark as taken away from `want`.
pub fn lines_missing(want: &[&str], have: &[&str]) -> usize {
    let mut row = vec![0usize; have.len() + 1];
    for w in want {
        let mut diag = 0;
        for (j, h) in have.iter().enumerate() {
            let up = row[j + 1];
            row[j + 1] = if w == h { diag + 1 } else { row[j + 1].max(row[j]) };
            diag = up;
        }
    }
    want.len() - row[have.len()]
}

/// Whether two files are the same as a shell's `$(...)` sees them: trailing newlines do not count.
pub fn same_text(a: &str, b: &str) -> bool {
    a.trim_end_matches('\n') == b.trim_end_matches('\n')
}

/// A release number: whole numbers after a prefix, ordered as numbers.
pub fn release_number(tag: &str, prefix: &str) -> Option<Vec<u64>> {
    release_parts(tag.strip_prefix(prefix)?)
}

/// A release's numbers: whole numbers with one separator through it - dots (`0.43.0`), or dashes for a release
/// named by its date (`2026-12-07`, which then orders as the numbers 2026, 12, 7). A mix (`1.1-rc1`) is no release.
fn release_parts(release: &str) -> Option<Vec<u64>> {
    let separator = if release.contains('.') { '.' } else { '-' };
    release.split(separator).map(|p| p.parse::<u64>().ok()).collect()
}

/// The greatest release of `tags` that starts with `prefix`, as its number without the prefix.
pub fn latest_release(tags: &[String], prefix: &str) -> Option<String> {
    tags.iter()
        .filter_map(|t| release_number(t, prefix).map(|n| (n, t)))
        .max()
        .map(|(_, t)| t[prefix.len()..].to_string())
}

/// A cut tag's place in order (`0.43.0-cut.1` with `suffix` `-cut.N`): its release's numbers, then N; a plain release
/// is N = 0. Never semver precedence, under which `0.43.0-cut.1` would be a pre-release of 0.43.0 and sort before it.
pub fn cut_order(version: &str, suffix: &str) -> Option<(Vec<u64>, u64)> {
    let (before, after) = suffix.split_once('N')?;
    let (release, n) = match version.split_once(before).filter(|_| !before.is_empty()) {
        Some((release, rest)) => {
            let n = rest.strip_suffix(after)?;
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            (release, n.parse().ok()?)
        }
        None => (version, 0),
    };
    Some((release_parts(release)?, n))
}

/// The newest cut tag of `tags` (`PREFIX` + release + `suffix`'s text with its number): ordered by release, then N.
/// Only cut tags count - a fork also carries its upstream's plain tags, and pinning one would drop the patches.
pub fn latest_cut(tags: &[String], prefix: &str, suffix: &str) -> Option<String> {
    let (before, _) = suffix.split_once('N')?;
    tags.iter()
        .filter_map(|t| t.strip_prefix(prefix))
        .filter(|v| v.contains(before))
        .filter_map(|v| cut_order(v, suffix).map(|o| (o, v)))
        .max()
        .map(|(_, v)| v.to_string())
}

/// `1.2.3`: three whole numbers, a release and not a date.
pub fn is_three_part_release(v: &str) -> bool {
    let parts: Vec<&str> = v.split('.').collect();
    parts.len() == 3 && parts.iter().all(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_marked_part_skips_comments_and_stops_at_the_end_marker() {
        let t = "a\n# x:begin note\nb\n  # c\nd\n# x:end\ne\n";
        assert_eq!(marked_part(t, "x"), vec!["b", "d"]);
        assert!(marked_part(t, "y").is_empty());
    }

    #[test]
    fn blank_lines_at_the_end_of_a_part_are_no_part_of_it() {
        let t = "# x:begin\n1\n\n\n# x:end\n";
        assert_eq!(marked_part(t, "x"), vec!["1"]);
    }

    #[test]
    fn the_raw_part_keeps_the_comments_and_both_marker_lines() {
        let t = "a\n# x:begin note\nb\n# c\n# x:end\ne\n";
        assert_eq!(raw_marked_part(t, "x"), vec!["# x:begin note", "b", "# c", "# x:end"]);
    }

    #[test]
    fn a_marked_part_may_come_twice() {
        let t = "# x:begin\n1\n# x:end\n0\n# x:begin\n2\n# x:end\n";
        assert_eq!(marked_part(t, "x"), vec!["1", "2"]);
    }

    #[test]
    fn table_names_are_the_headers_and_nothing_nested() {
        let l = [
            "[tables.devices]",
            "[tables.test_runs]",
            "[[tables.devices.fields]]",
            "[tables.Bad]",
            "x [tables.a]",
        ];
        assert_eq!(table_names(l), vec!["devices", "test_runs"]);
    }

    #[test]
    fn lines_missing_counts_what_diff_would_take_away() {
        assert_eq!(lines_missing(&["a", "b", "c"], &["a", "c"]), 1);
        assert_eq!(lines_missing(&["a", "b", "c"], &["c", "b", "a"]), 2);
        assert_eq!(lines_missing(&["a", "b"], &["a", "b", "extra"]), 0);
        assert_eq!(lines_missing(&["a", "b"], &[]), 2);
    }

    #[test]
    fn trailing_newlines_do_not_make_two_files_differ() {
        assert!(same_text("a\n\n", "a"));
        assert!(!same_text("a\n", "b\n"));
    }

    #[test]
    fn releases_order_as_numbers() {
        let tags: Vec<String> =
            ["v0.9.0", "v0.10.0", "vnext", "w9.9.9", "v0.10"].map(String::from).to_vec();
        assert_eq!(latest_release(&tags, "v").as_deref(), Some("0.10.0"));
        assert_eq!(latest_release(&tags, "x"), None);
    }

    #[test]
    fn a_release_has_three_numbers_and_a_date_does_not() {
        assert!(is_three_part_release("0.17.1"));
        assert!(!is_three_part_release("2026-11-17"));
        assert!(!is_three_part_release("1.2"));
        assert!(!is_three_part_release("1.2.x"));
    }
}

#[cfg(test)]
mod cut_tests {
    use super::*;

    #[test]
    fn cut_tags_order_by_release_then_n_never_by_semver() {
        let o = |v: &str| cut_order(v, "-cut.N").unwrap();
        assert!(o("0.43.0-cut.1") > o("0.43.0"), "a cut of a release beats the release");
        assert!(o("0.43.0-cut.1") > o("0.42.9-cut.7"));
        assert!(o("0.44.0-cut.1") > o("0.43.0-cut.9"));
        assert!(o("0.43.0-cut.10") > o("0.43.0-cut.9"), "N as a number");
        assert_eq!(cut_order("0.43.0-cut.x", "-cut.N"), None);
    }

    #[test]
    fn only_cut_tags_are_a_cuttings_releases() {
        let tags: Vec<String> = [
            "v0.44.0",
            "v0.43.0",
            "v0.43.0-cut.9",
            "v0.43.0-cut.10",
            "v0.42.9-cut.7",
            "w0.99.0-cut.1",
        ]
        .iter()
        .map(|s| s.to_string())
        .collect();
        assert_eq!(latest_cut(&tags, "v", "-cut.N").as_deref(), Some("0.43.0-cut.10"));
        assert_eq!(latest_cut(&["v1.0.0".to_string()], "v", "-cut.N"), None);
    }

    #[test]
    fn a_dated_release_orders_as_its_numbers_read_with_dash_as_the_separator() {
        let o = |v: &str| cut_order(v, "-cut.N").unwrap();
        assert_eq!(o("2026-12-07-cut.1"), (vec![2026, 12, 7], 1));
        assert_eq!(o("2026-12-07"), (vec![2026, 12, 7], 0));
        assert!(o("2026-12-07-cut.1") > o("2026-11-30-cut.9"));
        assert_eq!(cut_order("1.1-rc1", "-cut.N"), None, "one separator through a release");
        assert_eq!(cut_order("nightly", "-cut.N"), None);
        let tags: Vec<String> = ["2026-11-30-cut.2", "2026-12-07-cut.1", "2026-12-07", "nightly"]
            .map(String::from)
            .to_vec();
        assert_eq!(latest_cut(&tags, "", "-cut.N").as_deref(), Some("2026-12-07-cut.1"));
        assert_eq!(release_number("2026-12-07", ""), Some(vec![2026, 12, 7]));
    }
}
