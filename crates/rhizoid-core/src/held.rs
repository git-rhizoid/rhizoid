//! A held pin: one whose bump failed and failed again for the same reason. The record is the bump's open pull
//! request itself, on the follower: its body ends with the reason, the commit pushed and the main it was tried on.
//! Nothing is kept on a machine - no state file, no second item - and the record is gone when the pull request is.

use crate::pins::{shown_lines, Bumped};

/// Where the section rhizoid writes into a pull request's body begins.
const SECTION: &str = "**rhizoid holds this pin**";
/// The marker line a later round reads: `<!-- rhizoid-held TIP BASE REASON -->`.
const MARK: &str = "<!-- rhizoid-held ";

/// What a pull request's body says of its bump's failure.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Mark {
    /// The bump's commit rhizoid pushed: a branch at another commit was touched by a hand.
    pub tip: String,
    /// The follower's main the bump was tried on: it is tried again once that moved.
    pub base: String,
    /// Why it did not land, one line.
    pub reason: String,
}

/// Why this bump did not land, one line, when its pull request is open to say it in: what the gate or the land
/// command named as failing, or what kept the pull request from being landed. `None` when it did not fail.
pub fn reason(outcome: &Bumped) -> Option<String> {
    match outcome {
        Bumped::Bumped { pr: Some(_), land_error: Some(said), .. } => {
            Some(format!("land: {}", named(said)))
        }
        Bumped::Bumped { pr: Some(_), pr_error: Some(said), .. } => {
            Some(format!("pull request: {}", named(said)))
        }
        Bumped::GatedOut { pr: Some(_), exit, output, .. } => {
            let code = exit.map_or("signal".to_string(), |c| c.to_string());
            Some(format!("gate exit {code}: {}", named(output)))
        }
        _ => None,
    }
}

/// The lines of an output that name what failed - errors and failed tests, sorted, as tests run in any order - or,
/// when none does, its last line that is not make's own (`make: *** [..] Error N` says only that something failed).
fn named(said: &str) -> String {
    let lines: Vec<String> =
        shown_lines(said).iter().map(|l| l.trim().to_string()).filter(|l| !l.is_empty()).collect();
    let mut failed: Vec<&str> = lines
        .iter()
        .map(String::as_str)
        .filter(|l| l.starts_with("error") || l.starts_with("FAIL") || l.ends_with("FAILED"))
        .filter(|l| !l.starts_with("test result:"))
        .collect();
    failed.sort_unstable();
    failed.dedup();
    let line = if failed.is_empty() {
        let own = lines.iter().rev().find(|l| !l.starts_with("make"));
        own.or(lines.last()).map_or(String::new(), String::clone)
    } else {
        failed.join("; ")
    };
    reasoned(&line)
}

/// A line fit to be a record's reason: nothing in it ends the marker, and it is not endless.
pub fn reasoned(line: &str) -> String {
    line.replace("-->", "->").replace(['\n', '\r'], " ").chars().take(600).collect()
}

/// Whether two reasons are the same failure: alike but for their numbers (a time taken, a pull request's number, a
/// line in a file).
pub fn same_reason(a: &str, b: &str) -> bool {
    let shape = |s: &str| {
        let mut out = String::new();
        for c in s.chars() {
            let c = if c.is_ascii_digit() { '#' } else { c };
            if c != '#' || !out.ends_with('#') {
                out.push(c);
            }
        }
        out
    };
    shape(a) == shape(b)
}

/// The record a body holds; `None` when rhizoid wrote none.
pub fn read(body: &str) -> Option<Mark> {
    let line = body.lines().rev().find_map(|l| l.trim().strip_prefix(MARK))?;
    let mut fields = line.strip_suffix(" -->")?.splitn(3, ' ');
    let (tip, base, reason) = (fields.next()?, fields.next()?, fields.next()?);
    Some(Mark { tip: tip.to_string(), base: base.to_string(), reason: reason.to_string() })
}

/// `body` with the record of this failure at its end, in place of an earlier one; what a person wrote before or
/// after the earlier one stays.
pub fn write(body: &str, mark: &Mark) -> String {
    let (before, after) = match body.find(SECTION) {
        Some(at) => {
            let rest = &body[at..];
            let end = rest.find(MARK).and_then(|m| rest[m..].find('\n').map(|n| m + n + 1));
            (&body[..at], end.map_or("", |end| &rest[end..]))
        }
        None => (body, ""),
    };
    let own = format!("{}\n\n{}", before.trim_end(), after.trim());
    let own = own.trim();
    let gap = if own.is_empty() { "" } else { "\n\n" };
    let Mark { tip, base, reason } = mark;
    format!(
        "{own}{gap}{SECTION}: it did not land: `{}`. It is tried again when the source releases or the follower's \
         main moves; a branch a commit was added to is left alone. This pull request closes when the pin lands.\n\
         {MARK}{tip} {base} {reason} -->\n",
        reason.replace('`', "'")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mark(tip: &str, reason: &str) -> Mark {
        Mark { tip: tip.into(), base: "base".into(), reason: reason.into() }
    }

    #[test]
    fn a_record_is_read_back_and_written_once() {
        let first = mark("abc", "land: make: *** Error 101");
        let body = write("the pin", &first);
        assert_eq!(read(&body), Some(first));
        let again = mark("def", "land: x");
        let body = write(&format!("{body}\na person's note").replace('\n', "\r\n"), &again);
        assert_eq!(read(&body), Some(again));
        assert_eq!(body.matches(SECTION).count(), 1, "{body}");
        assert!(body.starts_with("the pin\n"), "{body}");
        assert!(body.contains("a person's note"), "{body}");
        assert_eq!(read("a body of a person's"), None);
    }

    #[test]
    fn numbers_do_not_make_another_reason() {
        assert!(same_reason("land: a check failed on 2066", "land: a check failed on 9"));
        assert!(same_reason("gate exit 101: in 20.78s", "gate exit 101: in 3.1s"));
        assert!(!same_reason("land: Cargo.lock", "land: a check failed"));
    }

    // cargo's and make's lines as this repository's red test run printed them, 2026-12-24
    #[test]
    fn a_failure_is_named_by_what_failed_never_by_makes_trailer() {
        let said = |test: &str| {
            format!(
                "test b_passes ... ok\ntest {test} ... FAILED\ntest result: FAILED. 48 passed; 1 failed\n\
                 error: test failed, to rerun pass `-p rhizoid-cli --test bump`\n\
                 make: *** [Makefile:19: land-check] Error 101\n"
            )
        };
        let (one, other) = (named(&said("a_fails")), named(&said("another_fails")));
        assert!(one.contains("test a_fails ... FAILED"), "{one}");
        assert!(!same_reason(&one, &other), "{one} / {other}");
        assert_eq!(named("land: refused\nmake: *** [x] Error 2"), "land: refused");
        assert_eq!(named("make: *** [x] Error 2"), "make: *** [x] Error 2");
    }
}
