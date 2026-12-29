//! Pins: where a follower writes the release of a tool it uses, read and moved in one place - the file and the
//! key or line the graph names, and only the pinned value changed, proven by reading it back.

use crate::graph::{PinRead, RepoName, Tool};
use crate::lock_removals::{only_the_bumps, Moved};
use crate::repos::RepoError;
use std::collections::BTreeMap;

/// The value at a dotted key of a TOML table.
pub(crate) fn at_path<'a>(table: &'a toml::Table, path: &[String]) -> Option<&'a toml::Value> {
    let mut v = table.get(&path[0]);
    for k in &path[1..] {
        v = v.and_then(|x| x.get(k));
    }
    v
}

fn parse_pin_file(file: &str, follower: &RepoName, text: &str) -> Result<toml::Table, RepoError> {
    text.parse::<toml::Table>()
        .map_err(|e| RepoError::Failed(format!("{follower}: {file} is not valid TOML: {e}")))
}

/// The commit a pin file names for `tool` at its `rev_key`; `None` when the edge has none or the file names none.
pub fn read_rev(tool: &Tool, follower: &RepoName, text: &str) -> Result<Option<String>, RepoError> {
    let Some(path) = &tool.rev_key else { return Ok(None) };
    let table = parse_pin_file(&tool.pin, follower, text)?;
    match at_path(&table, path) {
        None => Ok(None),
        Some(toml::Value::String(s)) => Ok(Some(s.clone())),
        Some(_) => Err(RepoError::Failed(format!(
            "{follower}: {}: `{}` is not a string",
            tool.pin,
            path.join(".")
        ))),
    }
}

/// The version a pin file names for `tool`: its key's value (the `value` template stripped) or its line's;
/// `None` when the file names none.
pub fn read_pin(tool: &Tool, follower: &RepoName, text: &str) -> Result<Option<String>, RepoError> {
    read_value(&tool.read, &tool.value, &tool.pin, follower, text)
}

/// The value the file `file` holds where `read` says, `template`'s two texts stripped from a key's; `None` when it
/// holds none.
fn read_value(
    read: &PinRead,
    template: &(String, String),
    file: &str,
    follower: &RepoName,
    text: &str,
) -> Result<Option<String>, RepoError> {
    match read {
        PinRead::Key(path) => {
            let table = parse_pin_file(file, follower, text)?;
            match at_path(&table, path) {
                None => Ok(None),
                Some(toml::Value::String(s)) => {
                    let (before, after) = template;
                    s.strip_prefix(before.as_str())
                        .and_then(|rest| rest.strip_suffix(after.as_str()))
                        .map(|value| Some(value.to_string()))
                        .ok_or_else(|| {
                            RepoError::Failed(format!(
                                "{follower}: {file}: `{}` is {s:?}, not {before}VERSION{after}",
                                path.join(".")
                            ))
                        })
                }
                Some(_) => Err(RepoError::Failed(format!(
                    "{follower}: {file}: `{}` is not a string",
                    path.join(".")
                ))),
            }
        }
        PinRead::Line { before, after } => Ok(text.lines().find_map(|l| {
            let inner = l.strip_prefix(before.as_str())?.strip_suffix(after.as_str())?;
            Some(inner.to_string())
        })),
    }
}

/// The pin file's text with `tool`'s version moved from `old` to `new`: only the pinned value changes, the rest
/// of the file as it was, and the edit is read back before it is given.
pub fn edit_pin(tool: &Tool, text: &str, old: &str, new: &str) -> Result<String, String> {
    move_value(&tool.read, &tool.value, &tool.pin, text, old, new)
}

/// [`edit_pin`] for any value of the pin file `file`.
fn move_value(
    read: &PinRead,
    template: &(String, String),
    file: &str,
    text: &str,
    old: &str,
    new: &str,
) -> Result<String, String> {
    let follower = RepoName::try_from("pin/edit".to_string()).expect("a placeholder name");
    let (before, after) = match read {
        PinRead::Key(_) => (&template.0, &template.1),
        PinRead::Line { before, after } => (before, after),
    };
    let (from, to) = (format!("{before}{old}{after}"), format!("{before}{new}{after}"));
    let edited = match read {
        PinRead::Key(_) => replace_quoted(file, text, &from, &to)?,
        PinRead::Line { .. } => {
            let hits: Vec<usize> =
                text.lines().enumerate().filter(|(_, l)| *l == from).map(|(i, _)| i).collect();
            let [at] = hits.as_slice() else {
                return Err(format!(
                    "{file} has the line {from:?} {} times, not once: move it by hand",
                    hits.len()
                ));
            };
            replace_line(text, *at, |_| to.clone())
        }
    };
    let read_back =
        matches!(read_value(read, template, file, &follower, &edited), Ok(Some(v)) if v == new);
    let alone = match read {
        PinRead::Key(path) => only_the_key_moved(path, text, &edited, &to),
        PinRead::Line { .. } => true,
    };
    if !read_back || !alone {
        return Err(format!("{file}: the edit did not read back as {new} alone: move it by hand"));
    }
    Ok(edited)
}

/// The pin file's text with the commit at `tool`'s `rev_key` moved from `old` to `new`, as [`edit_pin`] moves the
/// version: only that value changes, and the edit is read back before it is given.
pub fn edit_rev(tool: &Tool, text: &str, old: &str, new: &str) -> Result<String, String> {
    let Some(path) = &tool.rev_key else { return Ok(text.to_string()) };
    let edited = replace_quoted(&tool.pin, text, old, new)?;
    if !only_the_key_moved(path, text, &edited, new) {
        return Err(format!(
            "{}: the edit did not read back as {new} alone: move it by hand",
            tool.pin
        ));
    }
    Ok(edited)
}

/// `text` with the quoted TOML value `from` (in either kind of quotes) replaced by `to`; it must appear once.
fn replace_quoted(pin: &str, text: &str, from: &str, to: &str) -> Result<String, String> {
    let quoted = [format!("\"{from}\""), format!("'{from}'")];
    let hits: Vec<usize> = text
        .lines()
        .enumerate()
        .filter(|(_, l)| quoted.iter().any(|q| code_part(l).contains(q.as_str())))
        .map(|(i, _)| i)
        .collect();
    let [at] = hits.as_slice() else {
        return Err(format!(
            "{pin} holds {from:?} {} times, not once: move it by hand",
            hits.len()
        ));
    };
    Ok(replace_line(text, *at, |l| {
        l.replacen(&quoted[0], &format!("\"{to}\""), 1).replacen(&quoted[1], &format!("'{to}'"), 1)
    }))
}

/// The edited file parses as the original with the key at `path` set to `to`: nothing else moved.
fn only_the_key_moved(path: &[String], original: &str, edited: &str, to: &str) -> bool {
    let (Ok(mut want), Ok(got)) = (original.parse::<toml::Table>(), edited.parse::<toml::Table>())
    else {
        return false;
    };
    let mut at: &mut toml::Table = &mut want;
    for k in &path[..path.len() - 1] {
        match at.get_mut(k) {
            Some(toml::Value::Table(t)) => at = t,
            _ => return false,
        }
    }
    at.insert(path[path.len() - 1].clone(), toml::Value::String(to.to_string()));
    want == got
}

/// A TOML line without its comment: cut at the first `#` outside quotes.
fn code_part(line: &str) -> &str {
    let mut quote: Option<char> = None;
    for (i, c) in line.char_indices() {
        match (quote, c) {
            (None, '"' | '\'') => quote = Some(c),
            (Some(q), _) if c == q => quote = None,
            (None, '#') => return &line[..i],
            _ => {}
        }
    }
    line
}

fn replace_line(text: &str, at: usize, f: impl Fn(&str) -> String) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for (i, line) in text.split_inclusive('\n').enumerate() {
        if i == at {
            let (body, end) = match line.strip_suffix("\r\n") {
                Some(b) => (b, "\r\n"),
                None => match line.strip_suffix('\n') {
                    Some(b) => (b, "\n"),
                    None => (line, ""),
                },
            };
            out.push_str(&f(body));
            out.push_str(end);
        } else {
            out.push_str(line);
        }
    }
    out
}

/// What kind of pin: a tool's version, which `bump` moves, or a slice's release, which `follow` moves.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    /// A tool pinned at a release of its source.
    Tool,
    /// A slice of files taken at a release of its source.
    Slice,
}

/// One sha256 of a tool pin: what the file holds, and what the pinned and the newest release give.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SumPin {
    /// Where the pin file holds it: the dotted key, or the line with `{sha256}`.
    pub at: String,
    /// What it is the sum of: `asset NAME` or `path PATH`.
    pub of: String,
    /// The sum the file holds (`None`: it names none).
    pub pinned: Option<String>,
    /// The pinned release's (`None`: it gives none, it could not be read, or the file names no version).
    pub of_pinned: Option<String>,
    /// The newest release's (`None`: it gives none, or it could not be read).
    pub latest: Option<String>,
    /// Why the pinned release's could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub of_pinned_error: Option<String>,
    /// Why the newest release's could not be read.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub latest_error: Option<String>,
    /// For a sum read by line: how many lines of the file have its shape.
    #[serde(skip)]
    lines: usize,
    /// The edge's own, to edit by.
    #[serde(skip)]
    read: Option<PinRead>,
}

impl SumPin {
    /// Each sum `tool`'s edge names, read from the pin file's `text` and from the releases `pinned` and `latest`.
    /// A release that cannot be asked is that sum's error, not the run's.
    pub fn read(
        tool: &Tool,
        follower: &RepoName,
        text: &str,
        pinned: Option<&str>,
        latest: &str,
        repos: &dyn crate::Repos,
    ) -> Result<Vec<SumPin>, RepoError> {
        tool.sha256
            .iter()
            .map(|sum| {
                let ask = |version: &str| {
                    let tag = format!("{}{version}", tool.tag_prefix);
                    match repos.release_sha256(&tool.source, &tag, &sum.of) {
                        Ok(found) => (found, None),
                        Err(e) => (None, Some(e.to_string())),
                    }
                };
                let (latest_of, latest_error) = ask(latest);
                // one release is asked once: two answers could disagree, and a pinned one that failed would hide a
                // wrong sum from the refusal that keeps it
                let (of_pinned, of_pinned_error) = match pinned {
                    Some(p) if p == latest => (latest_of.clone(), latest_error.clone()),
                    Some(p) => ask(p),
                    None => (None, None),
                };
                let latest = latest_of;
                let lines = match &sum.read {
                    PinRead::Key(_) => 0,
                    PinRead::Line { before, after } => text
                        .lines()
                        .filter(|l| {
                            l.strip_prefix(before.as_str())
                                .is_some_and(|rest| rest.ends_with(after.as_str()))
                        })
                        .count(),
                };
                Ok(SumPin {
                    at: sum.at(),
                    of: sum.of.to_string(),
                    pinned: read_value(&sum.read, &Default::default(), &tool.pin, follower, text)?,
                    of_pinned,
                    latest,
                    of_pinned_error,
                    latest_error,
                    lines,
                    read: Some(sum.read.clone()),
                })
            })
            .collect()
    }

    /// Whether the file holds the newest release's, in one place.
    pub fn current(&self) -> bool {
        self.lines <= 1 && self.pinned.is_some() && self.pinned == self.latest
    }

    /// Why the file's sum is not the pinned release's `tag`, if it is not. Not for a release that could not be read
    /// ([`SumPin::of_pinned_error`]).
    pub fn by_hand(&self, tag: &str) -> Option<String> {
        if self.lines > 1 {
            return Some(format!("{} lines {}, not one", self.lines, self.at));
        }
        match (&self.pinned, &self.of_pinned) {
            (None, _) => Some(format!("names no `{}`", self.at)),
            (_, None) if self.of_pinned_error.is_some() => None,
            (_, None) => Some(format!("{tag} gives no sha256 for {}", self.of)),
            (Some(here), Some(there)) if here != there => Some(format!(
                "`{}` is {}, not {tag}'s {} of {}",
                self.at,
                short(here),
                short(there),
                self.of
            )),
            _ => None,
        }
    }
}

/// One pin of the graph: who pins what, where, at which release, and the newest.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct Pin {
    /// The repository that pins.
    pub follower: RepoName,
    /// What it is.
    pub kind: Kind,
    /// The tool's name, or the slice's source.
    pub name: String,
    /// The file that holds the pin.
    pub file: String,
    /// The release it names (`None`: the file names none).
    pub pinned: Option<String>,
    /// The newest release of its source.
    pub latest: String,
    /// For a tool whose edge names a `rev_key`: the commit its file holds and the commit the newest release's tag
    /// peels to. The pin is current only when both the release and the commit are.
    #[serde(flatten)]
    pub rev: Option<RevPin>,
    /// For a tool whose edge names `sha256`: each sum beside its version. The pin is current only when every one is
    /// the newest release's.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub sha256: Vec<SumPin>,
    /// The one job that moves it, as its edge names it.
    pub moved_by: String,
    /// For a tool pin: each other place (`FILE:LINE`) its tag name is written, outside its pin file, its `also`
    /// files and its declared copies - a pin bump would move only one copy of.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub copies: Vec<String>,
    /// For a tool pin whose edge declares `copies`: each line they hold, which a bump moves with the pin.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub declared: Vec<Declared>,
    /// The tool, for a tool pin: where to find it in the graph.
    #[serde(skip)]
    pub tool: Option<usize>,
    /// The slice, for a slice pin: where to find it in the graph.
    #[serde(skip)]
    pub slice: Option<usize>,
}

/// The commit of a pin that holds one beside its version.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct RevPin {
    /// The commit the file names (`None`: it names none).
    pub pinned_rev: Option<String>,
    /// The commit the newest release's tag peels to.
    pub latest_rev: String,
}

impl RevPin {
    /// The commit `tool`'s pin file names beside its version, and the one `latest`'s tag peels to in its source;
    /// `None` for an edge without a `rev_key`.
    pub fn read(
        tool: &Tool,
        follower: &RepoName,
        text: &str,
        latest: &str,
        repos: &dyn crate::Repos,
    ) -> Result<Option<RevPin>, RepoError> {
        if tool.rev_key.is_none() {
            return Ok(None);
        }
        Ok(Some(RevPin {
            pinned_rev: read_rev(tool, follower, text)?,
            latest_rev: repos.tag_commit(&tool.source, &format!("{}{latest}", tool.tag_prefix))?,
        }))
    }

    /// Whether the file names the commit the newest tag peels to.
    pub fn current(&self) -> bool {
        self.pinned_rev.as_deref() == Some(self.latest_rev.as_str())
    }
}

impl Pin {
    /// Whether it names the newest release, the commit under its tag when it holds one, and so does every declared copy.
    pub fn current(&self) -> bool {
        self.pinned.as_deref() == Some(self.latest.as_str())
            && self.rev.as_ref().map_or(true, RevPin::current)
            && self.declared.iter().all(|d| d.names(&self.latest))
            && self.sha256.iter().all(SumPin::current)
    }

    /// Why bump cannot move its sums, if it cannot: the newest release gives none (yet), the file names none or
    /// names one twice, or the version is the newest and a sum is not that release's - a hand's change, or the
    /// release's file changed under it, never written over. `tag_prefix` is the edge's.
    pub fn sum_refusal(&self, tag_prefix: &str) -> Option<String> {
        let version_current = self.pinned.as_deref() == Some(self.latest.as_str());
        let latest = format!("{tag_prefix}{}", self.latest);
        self.sha256.iter().find_map(|s| {
            if s.lines > 1 {
                Some(format!(
                    "{} has {} lines {}, not one: keep one by hand",
                    self.file, s.lines, s.at
                ))
            } else if s.latest.is_none() {
                Some(format!(
                    "{latest} gives no sha256 for {}: not attached yet, or the release has none by that name",
                    s.of
                ))
            } else if s.pinned.is_none() {
                Some(format!("{} names no `{}`: write it there once by hand", self.file, s.at))
            } else if version_current && !s.current() {
                // refused whether or not there are words for it: a wrong sum at this version is never written over
                let why = s.by_hand(&latest).unwrap_or_else(|| format!("`{}` was not checked", s.at));
                Some(format!(
                    "{why}: changed by hand, or the release's file changed - look, and write it by hand"
                ))
            } else {
                None
            }
        })
    }

    /// Why the newest release's sums could not be read, if one could not: this pin's error, no other's.
    pub fn sum_error(&self) -> Option<&str> {
        self.sha256.iter().find_map(|s| s.latest_error.as_deref())
    }

    /// Whether `rhizoid bump` is the one that moves it.
    pub fn moved_by_bump(&self) -> bool {
        self.moved_by == crate::graph::BUMP_MOVER
    }
}

/// A line of a follower that one of its tool's declared copies holds, at the graph's revision.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(untagged)]
pub enum Declared {
    /// The line, and the release it names.
    At {
        /// The file.
        file: String,
        /// Its line, from 1.
        line: u64,
        /// The release the line names.
        version: String,
        /// Which of the edge's `copies` it is.
        #[serde(skip)]
        copy: usize,
    },
    /// A file of the copy's glob holds no line of its shape, or the glob names no file.
    Missing {
        /// The file, or the glob that names none.
        file: String,
        /// The shape asked for.
        shape: String,
    },
}

impl Declared {
    /// Whether it names `version`.
    pub fn names(&self, version: &str) -> bool {
        matches!(self, Declared::At { version: v, .. } if v == version)
    }

    /// Whether there is no line to read.
    pub fn missing(&self) -> bool {
        matches!(self, Declared::Missing { .. })
    }
}

impl std::fmt::Display for Declared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Declared::At { file, line, version, .. } => write!(f, "{file}:{line} {version}"),
            Declared::Missing { file, shape } => write!(f, "{file} has no line {shape}"),
        }
    }
}

fn plain(path: &str) -> &str {
    path.strip_prefix("./").unwrap_or(path)
}

/// Every line `tool`'s declared copies name in the follower at `rev`, and each file of theirs that holds none.
pub fn declared(
    tool: &Tool,
    follower: &RepoName,
    repos: &dyn crate::Repos,
    rev: &str,
) -> Result<Vec<Declared>, RepoError> {
    let mut found = Vec::new();
    for (copy, shape) in tool.copies.iter().enumerate() {
        let missing = |file: String| Declared::Missing { file, shape: shape.line_at("{version}") };
        let mut files = repos.files(follower, rev, &shape.file)?;
        // a record is history that names a version, never a copy
        let records = repos.marked(follower, rev, RECORDS, &files)?;
        files.retain(|f| !records.contains(f));
        if files.is_empty() {
            found.push(missing(shape.file.clone()));
        }
        for file in files {
            if file == plain(&tool.pin) || tool.also.iter().any(|a| plain(a) == file) {
                return Err(RepoError::Failed(format!(
                    "{follower}: {}: copies {:?} names {file}, the pin file or one of its `also`",
                    tool.name, shape.file
                )));
            }
            let text = repos.file(follower, rev, &file)?.unwrap_or_default();
            let before = found.len();
            found.extend((1u64..).zip(text.lines()).filter_map(|(line, l)| {
                let version = shape.version(l)?.to_string();
                Some(Declared::At { file: file.clone(), line, version, copy })
            }));
            if found.len() == before {
                found.push(missing(file));
            }
        }
    }
    Ok(found)
}

/// The tag names a pin has in the follower: the pinned release's, and each older one a declared copy still names.
pub fn tags_held(tool: &Tool, pinned: &str, declared: &[Declared], latest: &str) -> Vec<String> {
    let mut versions = vec![pinned];
    for d in declared {
        if let Declared::At { version, .. } = d {
            if version != latest && !versions.contains(&version.as_str()) {
                versions.push(version);
            }
        }
    }
    versions.into_iter().map(|v| format!("{}{v}", tool.tag_prefix)).collect()
}

/// Each other place (`FILE:LINE`) one of a tool pin's tag names ([`tags_held`]) is written in the follower at `rev`,
/// outside the pin file, the files bump commits with it (`also`) and the lines its declared copies hold: one pin, one
/// place or declared places (decision 2026-11-23-every-pin-one-pushed-mover, google-walleye-lab #790).
pub fn copies(
    t: &crate::graph::Tool,
    follower: &RepoName,
    tags: &[String],
    declared: &[Declared],
    repos: &dyn crate::Repos,
    rev: &str,
) -> Result<Vec<String>, RepoError> {
    // a bare version is no tag name: it would be found in every lock file
    if t.tag_prefix.is_empty() {
        return Ok(Vec::new());
    }
    let held = |path: &str, at: u64| {
        declared
            .iter()
            .any(|d| matches!(d, Declared::At { file, line, .. } if file == path && *line == at))
    };
    let (pin, also): (&str, Vec<&str>) = (plain(&t.pin), t.also.iter().map(|a| plain(a)).collect());
    let mut hits = std::collections::BTreeSet::new();
    for tag in tags {
        hits.extend(
            repos
                .grep(follower, rev, tag)?
                .into_iter()
                .filter(|(path, line, text)| {
                    path != pin
                        && !also.contains(&path.as_str())
                        && !held(path, *line)
                        && names_tag(text, tag)
                })
                .map(|(path, line, _)| (path, line)),
        );
    }
    // a file the follower marks as a record (history that names a version) is no second pin
    let mut files: Vec<String> = hits.iter().map(|(p, _)| p.clone()).collect();
    files.dedup();
    let records = repos.marked(follower, rev, RECORDS, &files)?;
    Ok(hits
        .into_iter()
        .filter(|(path, _)| !records.contains(path))
        .map(|(path, line)| format!("{path}:{line}"))
        .collect())
}

/// The git attribute a follower sets in its own .gitattributes on the files that are records, not config: history
/// that names a version (`data/** rhizoid-records`). pin-copies never counts them.
pub const RECORDS: &str = "rhizoid-records";

/// Whether `text` names the tag `tag` itself, not a longer one that starts or ends with it: `lpoco-v0.17.1` is not
/// in `lpoco-v0.17.10`, `lpoco-v0.17.1-cut.2`, `lpoco-v0.17.1.1` or `xlpoco-v0.17.1`.
fn names_tag(text: &str, tag: &str) -> bool {
    let word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    text.match_indices(tag).any(|(at, _)| {
        let before = text[..at].chars().next_back();
        let mut after = text[at + tag.len()..].chars();
        let (next, then) = (after.next(), after.next());
        let starts = !before.is_some_and(|c| word(c) || c == '-' || c == '.');
        let ends = match (next, then) {
            (None, _) => true,
            (Some(c), _) if word(c) => false,
            (Some('-' | '.' | '+'), Some(c)) => !word(c),
            _ => true,
        };
        starts && ends
    })
}

#[cfg(test)]
mod copy_tests {
    use super::names_tag;

    #[test]
    fn a_tag_name_is_found_whole_never_inside_a_longer_one() {
        let tag = "lpoco-v0.17.1";
        for yes in [
            "lpoco-v0.17.1",
            "uses: lpoco-v0.17.1\n",
            "\"lpoco-v0.17.1\"",
            "at lpoco-v0.17.1.",
            "(lpoco-v0.17.1)",
        ] {
            assert!(names_tag(yes, tag), "{yes}");
        }
        for no in [
            "lpoco-v0.17.10",
            "lpoco-v0.17.1-cut.2",
            "lpoco-v0.17.1.1",
            "xlpoco-v0.17.1",
            "a-lpoco-v0.17.1",
            "lpoco-v0.17.1+build",
        ] {
            assert!(!names_tag(no, tag), "{no}");
        }
        assert!(names_tag("lpoco-v0.17.10 then lpoco-v0.17.1", tag), "any of its places");
    }
}

/// Every pin of the graph, read at the graph's revision of each follower's clone: its tools' and its slices'.
pub fn plan(graph: &crate::Graph, repos: &dyn crate::Repos) -> Result<Vec<Pin>, RepoError> {
    let rev: &str = &graph.rev;
    let latest = |source: &RepoName, prefix: &str| -> Result<String, RepoError> {
        crate::text::latest_release(&repos.tags(source)?, prefix).ok_or_else(|| {
            RepoError::Failed(format!(
                "{source} has no release tagged {prefix}N.N.N or {prefix}YYYY-MM-DD"
            ))
        })
    };
    let mut pins = Vec::new();
    for (i, t) in graph.tools.iter().enumerate() {
        let newest = match &t.tag_suffix {
            Some(s) => crate::text::latest_cut(&repos.tags(&t.source)?, &t.tag_prefix, s)
                .ok_or_else(|| {
                    RepoError::Failed(format!(
                        "{} has no cut tagged {}VERSION{s}",
                        t.source, t.tag_prefix
                    ))
                })?,
            None => latest(&t.source, &t.tag_prefix)?,
        };
        for f in &t.followers {
            let text = repos.file(f, rev, &t.pin)?.unwrap_or_default();
            let pinned = read_pin(t, f, &text)?;
            let declared = declared(t, f, repos, rev)?;
            let copies = match &pinned {
                Some(p) => {
                    let tags = tags_held(t, p, &declared, &newest);
                    copies(t, f, &tags, &declared, repos, rev)?
                }
                None => Vec::new(),
            };
            let rev = RevPin::read(t, f, &text, &newest, repos)?;
            let sha256 = SumPin::read(t, f, &text, pinned.as_deref(), &newest, repos)?;
            pins.push(Pin {
                sha256,
                follower: f.clone(),
                kind: Kind::Tool,
                name: t.name.clone(),
                file: t.pin.clone(),
                pinned,
                copies,
                declared,
                rev,
                latest: newest.clone(),
                moved_by: t.moved_by.clone(),
                tool: Some(i),
                slice: None,
            });
        }
    }
    for (i, s) in graph.slices.iter().enumerate() {
        let newest = latest(&s.source, &s.tag_prefix)?;
        for f in &s.followers {
            let text = repos.file(f, rev, &s.pin)?.unwrap_or_default();
            let table = text
                .parse::<toml::Table>()
                .map_err(|e| RepoError::Failed(format!("{f}: {} is not valid TOML: {e}", s.pin)))?;
            pins.push(Pin {
                follower: f.clone(),
                kind: Kind::Slice,
                name: s.source.to_string(),
                file: s.pin.clone(),
                pinned: table.get("version").and_then(|v| v.as_str()).map(str::to_string),
                latest: newest.clone(),
                moved_by: s.moved_by.clone(),
                copies: Vec::new(),
                declared: Vec::new(),
                rev: None,
                sha256: Vec::new(),
                tool: None,
                slice: Some(i),
            });
        }
    }
    Ok(pins)
}

/// How a tool pin's bump ended.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "kebab-case", tag = "state")]
pub enum Bumped {
    /// Committed on its branch (and pushed, and its pull request opened, when asked).
    Bumped {
        /// The branch.
        branch: String,
        /// The commit rhizoid made and pushed there.
        #[serde(skip)]
        tip: String,

        /// Pushed to `origin`.
        pushed: bool,
        /// What the pull request command printed (its address).
        pr: Option<String>,
        /// The pull request command failed, the branch pushed: open it by hand.
        pr_error: Option<String>,
        /// Landed through the follower's checks (`--land`).
        #[serde(skip_serializing_if = "std::ops::Not::not")]
        landed: bool,
        /// The land command failed - a check or the gate refused: the pull request stays open, and this says why.
        #[serde(skip_serializing_if = "Option::is_none")]
        land_error: Option<String>,
    },
    /// Its branch exists already: an earlier bump, not merged yet.
    BranchExists {
        /// The branch.
        branch: String,
    },
    /// The gate failed: never landed. With a pull request asked for, the bump is committed on its branch, pushed
    /// and opened as a draft carrying the gate's output, so the follower's people see it; otherwise nothing is
    /// committed.
    GatedOut {
        /// The gate's exit code.
        exit: Option<i32>,
        /// What it printed.
        output: String,
        /// The branch the failed bump was committed on, when a draft was asked for.
        #[serde(skip_serializing_if = "Option::is_none")]
        branch: Option<String>,
        /// The commit pushed there.
        #[serde(skip)]
        tip: Option<String>,

        /// The draft pull request's address.
        #[serde(skip_serializing_if = "Option::is_none")]
        pr: Option<String>,
        /// The draft could not be opened: why.
        #[serde(skip_serializing_if = "Option::is_none")]
        pr_error: Option<String>,
    },
    /// The edit was not certain (the value twice, or not read back): moved by hand.
    Refused {
        /// Why.
        why: String,
    },
}

/// Bump one tool pin to its newest release in the follower's clone: a branch from the graph's revision, in a
/// fresh worktree; only the pinned value edited and read back; the gate, when the tool has one, passed before
/// the commit; pushed and its pull request opened only when asked. The worktree always goes.
pub fn bump(
    git: &impl crate::GitPort,
    cmd: &impl crate::CommandPort,
    tool: &Tool,
    pin: &Pin,
    at: &BumpAt,
) -> Result<Bumped, crate::PortError> {
    if let Some(why) = pin.sum_refusal(&tool.tag_prefix) {
        return Ok(Bumped::Refused { why });
    }
    let old = pin.pinned.clone().unwrap_or_default();
    // a pin whose version is current moves what is behind beside it alone - the commit, or the declared copies - on a
    // branch and under a title of its own: not the earlier bump's
    let version_current = pin.pinned.as_deref() == Some(pin.latest.as_str());
    let (branch, message) = match &pin.rev {
        Some(r) if version_current && !r.current() => (
            format!("rhizoid/bump/{}-{}-rev", tool.name, pin.latest),
            format!(
                "chore(deps): {} {} rev {} -> {}",
                tool.name,
                pin.latest,
                short(r.pinned_rev.as_deref().unwrap_or("none")),
                short(&r.latest_rev)
            ),
        ),
        _ if version_current => (
            format!("rhizoid/bump/{}-{}-copies", tool.name, pin.latest),
            format!("chore(deps): {} {} copies", tool.name, pin.latest),
        ),
        _ => (
            format!("rhizoid/bump/{}-{}", tool.name, pin.latest),
            format!("chore(deps): {} {old} -> {}", tool.name, pin.latest),
        ),
    };
    on_branch(git, at, pin, &branch, |worktree| {
        let path = worktree.join(&pin.file);
        let io = |e: std::io::Error| crate::PortError(format!("{}: {e}", path.display()));
        let text = std::fs::read_to_string(&path).map_err(io)?;
        let copies = match moved_copies(tool, pin, worktree)? {
            Ok(copies) => copies,
            Err(why) => return Ok(Bumped::Refused { why }),
        };
        let moved_version = if version_current {
            Ok(text.clone())
        } else {
            edit_pin(tool, &text, &old, &pin.latest)
        };
        let edited = match (moved_version, &pin.rev) {
            (Ok(t), None) => Ok(t),
            // a commit already the tag's needs no edit
            (Ok(t), Some(r)) if r.current() => Ok(t),
            (Ok(t), Some(RevPin { pinned_rev: Some(from), latest_rev })) => {
                edit_rev(tool, &t, from, latest_rev)
            }
            (Ok(_), Some(_)) => Err(format!(
                "{} names no `{}` to move: write the commit there by hand",
                tool.pin,
                tool.rev_key.as_deref().unwrap_or_default().join(".")
            )),
            (Err(why), _) => Err(why),
        };
        let edited = match edited.and_then(|t| edit_sums(tool, pin, t)) {
            Ok(t) => t,
            Err(why) => return Ok(Bumped::Refused { why }),
        };
        std::fs::write(&path, edited).map_err(io)?;
        for (file, text) in &copies {
            std::fs::write(worktree.join(file), text)
                .map_err(|e| crate::PortError(format!("{file}: {e}")))?;
        }
        // what the bump commits: the pin, its copies, and what the tool names in `also`
        let mut files = vec![pin.file.clone()];
        files.extend(copies.keys().cloned());
        let committed = |files: &mut Vec<String>| {
            files.extend(tool.also.iter().filter(|f| worktree.join(f).exists()).cloned());
        };
        // the branch, not yet committed to, is the base the worktree was cut from
        let base = format!("refs/heads/{branch}");
        if let Some(out) = gated(cmd, tool.gate.as_deref(), worktree)? {
            committed(&mut files);
            let message = with_lock_takes_out(git, &base, worktree, tool, pin, &files, &message)?;
            let failed = Failed { gate: tool.gate.as_deref().unwrap_or_default(), out };
            return draft_gated(git, cmd, at, worktree, &branch, &files, &message, failed);
        }
        // a gate that changed anything else is refused
        let others: Vec<String> = git
            .changed_files(worktree)?
            .into_iter()
            .filter(|f| !files.contains(f) && !tool.also.contains(f))
            .collect();
        if !others.is_empty() {
            return Ok(Bumped::Refused {
                why: format!(
                    "the bump changed more than the pin and its `also`: {}",
                    others.join(", ")
                ),
            });
        }
        committed(&mut files);
        let message = with_lock_takes_out(git, &base, worktree, tool, pin, &files, &message)?;
        commit_push_pr(git, cmd, at, worktree, &branch, &files, &message)
    })
}

/// A tool bump's commit message: `subject`, and a `Takes-out: PATH` line for each Cargo.lock of `files` that lost
/// entries since `base` to this bump alone ([`lock_removals`]). Any other removal is left unnamed, for `land`'s
/// stale-tree guard to refuse; so is every other file.
///
/// [`lock_removals`]: crate::lock_removals
fn with_lock_takes_out(
    git: &impl crate::GitPort,
    base: &str,
    worktree: &std::path::Path,
    tool: &Tool,
    pin: &Pin,
    files: &[String],
    subject: &str,
) -> Result<String, crate::PortError> {
    let now = |file: &str| {
        std::fs::read_to_string(worktree.join(file))
            .map_err(|e| crate::PortError(format!("{file}: {e}")))
    };
    let was = |file: &str| {
        Ok::<_, crate::PortError>(
            git.show(base, file)?.map(|text| String::from_utf8_lossy(&text).into_owned()),
        )
    };
    let Some(manifest) = was(&tool.pin)? else { return Ok(subject.to_string()) };
    let after = now(&tool.pin)?;
    let Some(moved) = Moved::read(&tool.read, &manifest, &after, &pin.latest) else {
        return Ok(subject.to_string());
    };
    let mut taken = Vec::new();
    for file in files.iter().filter(|f| std::path::Path::new(f).ends_with("Cargo.lock")) {
        let Some(before) = was(file)? else { continue };
        if only_the_bumps(&before, &now(file)?, &moved) {
            taken.push(file.as_str());
        }
    }
    Ok(takes_out(subject, &taken))
}

/// `subject`, and a `Takes-out: PATH` line for each of `files`: what `land`'s stale-tree guard reads as taken out on
/// purpose.
fn takes_out(subject: &str, files: &[&str]) -> String {
    if files.is_empty() {
        return subject.to_string();
    }
    let lines: String = files.iter().map(|f| format!("\nTakes-out: {f}")).collect();
    format!("{subject}\n{lines}")
}

/// The pin file's text with every sum that is behind moved to the newest release's.
fn edit_sums(tool: &Tool, pin: &Pin, mut text: String) -> Result<String, String> {
    for sum in pin.sha256.iter().filter(|s| !s.current()) {
        let (Some(read), Some(old), Some(new)) = (&sum.read, &sum.pinned, &sum.latest) else {
            return Err(format!("`{}` cannot be moved: move it by hand", sum.at));
        };
        text = match read {
            PinRead::Key(path) => move_key(path, &tool.pin, &text, old, new)?,
            line => move_value(line, &Default::default(), &tool.pin, &text, old, new)?,
        };
    }
    Ok(text)
}

/// The text of the pin file `file` with the value at the key `path` moved from `old` to `new`, on whichever line that
/// moves that key alone: two sums may be equal, so the value need not appear once.
fn move_key(
    path: &[String],
    file: &str,
    text: &str,
    old: &str,
    new: &str,
) -> Result<String, String> {
    let quoted = [format!("\"{old}\""), format!("'{old}'")];
    text.lines()
        .enumerate()
        .filter(|(_, l)| quoted.iter().any(|q| code_part(l).contains(q.as_str())))
        .map(|(at, _)| {
            replace_line(text, at, |l| {
                l.replacen(&quoted[0], &format!("\"{new}\""), 1).replacen(
                    &quoted[1],
                    &format!("'{new}'"),
                    1,
                )
            })
        })
        .find(|edited| only_the_key_moved(path, text, edited, new))
        .ok_or_else(|| format!("{file}: no line holds `{}` alone: move it by hand", path.join(".")))
}

/// Each file of a declared copy that is behind, with its lines moved to the newest release: (file, new text). Or why
/// one cannot be moved, before anything is written.
fn moved_copies(
    tool: &Tool,
    pin: &Pin,
    worktree: &std::path::Path,
) -> Result<Result<BTreeMap<String, String>, String>, crate::PortError> {
    let mut texts = BTreeMap::new();
    for declared in &pin.declared {
        let Declared::At { file, line, version, copy } = declared else {
            return Ok(Err(format!("{declared}: fix the file or the edge's copies")));
        };
        if *version == pin.latest {
            continue;
        }
        let path = worktree.join(file);
        let io = |e: std::io::Error| crate::PortError(format!("{}: {e}", path.display()));
        if !std::fs::symlink_metadata(&path).map_err(io)?.is_file() {
            return Ok(Err(format!("{file} is not a regular file: move it by hand")));
        }
        let text = match texts.remove(file) {
            Some(text) => text,
            None => std::fs::read_to_string(&path).map_err(io)?,
        };
        let at = usize::try_from(*line).unwrap_or(0).saturating_sub(1);
        let shape = &tool.copies[*copy];
        let read = text.lines().nth(at).and_then(|l| shape.version(l));
        if read != Some(version.as_str()) && read != Some(pin.latest.as_str()) {
            return Ok(Err(format!(
                "{file}:{line} no longer names {version}: fetch and bump again"
            )));
        }
        let to = shape.line_at(&pin.latest);
        texts.insert(file.clone(), replace_line(&text, at, |_| to.clone()));
    }
    Ok(Ok(texts))
}

/// A commit as its first eight characters, for a title.
fn short(commit: &str) -> &str {
    commit.get(..8).unwrap_or(commit)
}

/// Bump one slice pin to its source's newest release in the follower's clone: a branch from the graph's
/// revision, in a fresh worktree, the release laid by `follow` (as idealkb's follow.sh lays it, the pin moved
/// with it); a follower that changed a generic file is left for a hand, as update-pins leaves it; the slice's
/// gate, when it has one, passed; every file follow laid committed. The worktree always goes.
#[allow(clippy::too_many_arguments)]
pub fn bump_slice(
    git: &impl crate::GitPort,
    source_git: &impl crate::GitPort,
    cmd: &impl crate::CommandPort,
    slice: &crate::graph::Slice,
    source: &std::path::Path,
    pin: &Pin,
    at: &BumpAt,
) -> Result<Bumped, crate::PortError> {
    let old = pin.pinned.clone().unwrap_or_else(|| "none".to_string());
    let branch = format!("rhizoid/bump/{}-{}", slice.source.as_str().replace('/', "-"), pin.latest);
    if slice.tag_prefix != "v" {
        return Ok(Bumped::Refused {
            why: format!(
                "follow lays releases tagged vVERSION; {} tags {}VERSION",
                slice.source, slice.tag_prefix
            ),
        });
    }
    // what follow would write must stay in the follower: no absolute or climbing path in the release's list
    let generic = String::from_utf8_lossy(
        &source_git.show(&format!("v{}", pin.latest), "generic")?.unwrap_or_default(),
    )
    .into_owned();
    // the pin file and the folder served from, then what follow lays and deletes, read as follow reads them
    let headers = generic
        .lines()
        .filter_map(|l| l.strip_prefix("#! pin = ").or_else(|| l.strip_prefix("#! from = ")));
    let mut named =
        headers.chain(crate::follow::listed(&generic)).chain(crate::follow::removals(&generic));
    if let Some(bad) = named.find(|p| crate::follow::leaves(p).is_some()) {
        return Ok(Bumped::Refused {
            why: format!(
                "{} {}'s generic names {bad}, outside the follower: not laid",
                slice.source, pin.latest
            ),
        });
    }
    on_branch(git, at, pin, &branch, |worktree| {
        let laid = crate::follow::follow(source_git, cmd, source, worktree, &pin.latest)?;
        match laid.code {
            0 => {}
            3 => {
                return Ok(Bumped::Refused {
                    why: format!(
                    "the follower changed a generic file: left for a hand to look at (follow: {})",
                    laid.said.lines().find(|l| l.contains("replaced")).unwrap_or("")
                ),
                })
            }
            code => {
                let why = laid.complained.trim();
                let why = if why.is_empty() { laid.said.lines().last().unwrap_or("") } else { why };
                return Ok(Bumped::Refused { why: format!("follow ended {code}: {why}") });
            }
        }
        // the graph's pin must be the one follow moved
        let moved = std::fs::read_to_string(worktree.join(&slice.pin)).unwrap_or_default();
        if !moved.lines().any(|l| l == format!("version = \"{}\"", pin.latest)) {
            return Ok(Bumped::Refused {
                why: format!(
                    "follow did not move {} to {}: the source's generic names another pin file",
                    slice.pin, pin.latest
                ),
            });
        }
        let files = git.changed_files(worktree)?;
        let subject = format!("chore(deps): follow {} {old} -> {}", slice.source, pin.latest);
        // the branch, not yet committed to, is the base the worktree was cut from
        let message = with_takes_out(git, &format!("refs/heads/{branch}"), &subject, &files)?;
        if let Some(out) = gated(cmd, slice.gate.as_deref(), worktree)? {
            let failed = Failed { gate: slice.gate.as_deref().unwrap_or_default(), out };
            return draft_gated(git, cmd, at, worktree, &branch, &files, &message, failed);
        }
        // the commit is what follow laid: a gate that changed more is refused, not swept in
        let after = git.changed_files(worktree)?;
        let more: Vec<&String> = after.iter().filter(|f| !files.contains(f)).collect();
        if !more.is_empty() {
            return Ok(Bumped::Refused {
                why: format!(
                    "the gate changed more than follow laid: {}",
                    more.iter().map(|s| s.as_str()).collect::<Vec<_>>().join(", ")
                ),
            });
        }
        commit_push_pr(git, cmd, at, worktree, &branch, &files, &message)
    })
}

/// The commit message of a slice bump: `subject`, and a `Takes-out: PATH` line for each file follow laid that `base`
/// already had (so it is modified or deleted), as idealkb's update-pins.sh names them.
fn with_takes_out(
    git: &impl crate::GitPort,
    base: &str,
    subject: &str,
    laid: &[String],
) -> Result<String, crate::PortError> {
    let mut taken = Vec::new();
    for f in laid {
        if git.show(base, f)?.is_some() {
            taken.push(f.as_str());
        }
    }
    Ok(takes_out(subject, &taken))
}

/// Run a change on a fresh branch of the follower's clone, from the graph's revision, in a worktree of its own:
/// refused when the branch is there already (here or on origin); the branch kept once committed, dropped when the
/// change ends otherwise; the worktree always removed.
fn on_branch(
    git: &impl crate::GitPort,
    at: &BumpAt,
    pin: &Pin,
    branch: &str,
    change: impl FnOnce(&std::path::Path) -> Result<Bumped, crate::PortError>,
) -> Result<Bumped, crate::PortError> {
    let here = git.commit(&format!("refs/heads/{branch}"))?.is_some();
    match at.over {
        // a held bump tried again makes its branch anew; origin's is written over only at the commit it was
        Some(_) if here => git.delete_branch(branch)?,
        Some(_) => {}
        None if here || git.commit(&format!("refs/remotes/origin/{branch}"))?.is_some() => {
            return Ok(Bumped::BranchExists { branch: branch.to_string() });
        }
        None => {}
    }
    let base = git.commit(at.rev)?.ok_or_else(|| {
        crate::PortError(format!("{}: no {} in the clone (fetch it)", pin.follower, at.rev))
    })?;
    let worktree = at.home.join(branch.replace('/', "-"));
    git.add_branch_worktree(&worktree, branch, &base)?;
    let outcome = change(&worktree);
    let _ = git.remove_worktree(&worktree);
    match outcome {
        // once landed, the change is on main and the local branch is litter
        Ok(b @ Bumped::Bumped { landed: true, .. }) => {
            let _ = git.delete_branch(branch);
            Ok(b)
        }
        // once committed, the branch is kept: pushed or not, it is the bump
        Ok(b @ Bumped::Bumped { .. }) => Ok(b),
        // a failed gate's draft is the bump a person looks at: kept with it
        Ok(b @ Bumped::GatedOut { branch: Some(_), .. }) => Ok(b),
        Ok(other) => {
            git.delete_branch(branch)?;
            Ok(other)
        }
        Err(e) => {
            let _ = git.delete_branch(branch);
            Err(e)
        }
    }
}

/// A gate's verdict: `None` when it passed (or there is none), the gated-out outcome when it did not.
fn gated(
    cmd: &impl crate::CommandPort,
    gate: Option<&[String]>,
    worktree: &std::path::Path,
) -> Result<Option<Bumped>, crate::PortError> {
    let Some(gate) = gate else { return Ok(None) };
    let (exit, stdout, stderr) = cmd.run(gate, worktree)?;
    Ok((exit != Some(0)).then(|| Bumped::GatedOut {
        exit,
        output: format!("{stdout}{stderr}"),
        branch: None,
        tip: None,

        pr: None,
        pr_error: None,
    }))
}

/// How much of a gate's output a draft's body holds, in bytes: GitHub takes a body of 65536 characters, and the
/// rest of the body is a few lines.
const BODY_OUTPUT: usize = 60_000;

/// The lines a gate printed, as a terminal shows them: a carriage return starts its line over (a progress bar
/// keeps its last state), and a NUL is dropped.
pub fn shown_lines(output: &str) -> Vec<String> {
    output
        .lines()
        .map(|l| l.rsplit('\r').find(|s| !s.is_empty()).unwrap_or("").replace('\0', ""))
        .collect()
}

/// A gate's output for a pull request's body, indented as a code block (no fence or line break its output could
/// slip past). All of it when it fits in `budget` bytes; else its head and its tail - the tail the larger, where
/// cargo's failing tests, panics and summary come - and how many lines were left out between, each line kept then
/// cut at 2000 characters and marked so.
fn gate_excerpt(output: &str, budget: usize) -> String {
    let whole: Vec<String> = shown_lines(output).iter().map(|l| format!("    {l}")).collect();
    let size = |ls: &[String]| ls.iter().map(|l| l.len() + 1).sum::<usize>();
    if size(&whole) <= budget {
        return whole.join("\n");
    }
    let lines: Vec<String> = whole
        .into_iter()
        .map(|l| match l.char_indices().nth(2000) {
            Some((at, _)) => {
                format!("{} [... {} characters cut]", &l[..at], l[at..].chars().count())
            }
            None => l,
        })
        .collect();
    let (mut tail_from, mut used) = (lines.len(), 0);
    while tail_from > 0 && used + lines[tail_from - 1].len() < budget * 2 / 3 {
        tail_from -= 1;
        used += lines[tail_from].len() + 1;
    }
    let (mut head_to, mut used) = (0, 0);
    while head_to < tail_from && used + lines[head_to].len() < (budget / 3).saturating_sub(100) {
        used += lines[head_to].len() + 1;
        head_to += 1;
    }
    format!(
        "{}\n\n[... {} lines left out ...]\n\n{}",
        lines[..head_to].join("\n"),
        tail_from - head_to,
        lines[tail_from..].join("\n")
    )
}

#[cfg(test)]
mod excerpt_tests {
    use super::gate_excerpt;

    #[test]
    fn a_short_output_is_whole_and_a_long_one_keeps_its_head_and_tail() {
        assert_eq!(gate_excerpt("a\nb", 1000), "    a\n    b");
        let long: Vec<String> = (1..=10_000).map(|n| format!("line {n}")).collect();
        let cut = gate_excerpt(&long.join("\n"), 6_000);
        assert!(cut.len() <= 6_000, "{}", cut.len());
        assert!(cut.starts_with("    line 1\n    line 2\n"), "the head");
        assert!(cut.ends_with("    line 9999\n    line 10000"), "the tail");
        let left: usize =
            cut.split("[... ").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
        let kept = cut.lines().filter(|l| l.starts_with("    line ")).count();
        assert_eq!(left + kept, 10_000, "every line kept or counted");
    }

    #[test]
    fn a_carriage_return_a_huge_line_and_a_small_budget_stay_in_bounds() {
        assert_eq!(gate_excerpt("10%\r50%\r100%\ndone\r\n", 1000), "    100%\n    done");
        let huge = format!("{}\nend", "'".repeat(9000));
        assert_eq!(gate_excerpt(&huge, 20_000).len(), 9000 + 4 + 8, "whole when it fits");
        let cut = gate_excerpt(&format!("{huge}\n{huge}\n{huge}"), 6_000);
        assert!(cut.contains("characters cut]") && cut.len() <= 6_000, "{}", cut.len());
        let wide = "'é' ".repeat(5000);
        assert!(gate_excerpt(&format!("{wide}\n{wide}\n{wide}"), 6_000).len() <= 6_000);
        assert!(
            gate_excerpt(&"x\n".repeat(1000), 50).len() < 200,
            "a budget under 300 never wraps"
        );
    }
}

/// A gate that failed: its argv and the gated-out outcome it gave.
struct Failed<'a> {
    gate: &'a [String],
    out: Bumped,
}

/// A bump whose gate failed, when a pull request is asked for: committed on its branch, pushed, and opened as a
/// draft carrying the gate's argv, exit and what it printed (head and tail when it is long), so the people of the follower see the one
/// check that failed. Never landed. Without a draft command, nothing is committed.
#[allow(clippy::too_many_arguments)]
fn draft_gated(
    git: &impl crate::GitPort,
    cmd: &impl crate::CommandPort,
    at: &BumpAt,
    worktree: &std::path::Path,
    branch: &str,
    files: &[String],
    message: &str,
    failed: Failed,
) -> Result<Bumped, crate::PortError> {
    let (Some(command), Bumped::GatedOut { exit, output, .. }) = (at.draft, &failed.out) else {
        return Ok(failed.out);
    };
    git.commit_files(worktree, files, message)?;
    let tip = git.head(worktree)?;
    push(git, at, worktree, branch)?;

    let printed = gate_excerpt(output, BODY_OUTPUT);
    let code = exit.map_or("a signal".to_string(), |c| c.to_string());
    let body = format!(
        "rhizoid bump moved this pin, and its gate failed, so it is not landed: a person looks at it.\n\n\
         Gate: `{}`\nExit: {code}\n\nWhat it printed:\n\n{printed}\n\n\
         Only the pin and the files committed with it are here; anything else the gate changed is not.\n",
        failed.gate.join(" ").chars().take(1000).collect::<String>()
    );
    let title = format!("{} (its gate failed)", message.lines().next().unwrap_or_default());
    let argv: Vec<String> = command
        .iter()
        .map(|a| a.replace("{branch}", branch).replace("{title}", &title).replace("{body}", &body))
        .collect();
    let (pr, pr_error) = opened(cmd, at, &argv, worktree);
    Ok(Bumped::GatedOut {
        exit: *exit,
        output: output.clone(),
        branch: Some(branch.to_string()),
        tip: Some(tip),
        pr,
        pr_error,
    })
}

/// Commit these files with `message`; push and open the pull request when asked. A pull request that fails
/// after the push keeps the branch and says why.
fn commit_push_pr(
    git: &impl crate::GitPort,
    cmd: &impl crate::CommandPort,
    at: &BumpAt,
    worktree: &std::path::Path,
    branch: &str,
    files: &[String],
    message: &str,
) -> Result<Bumped, crate::PortError> {
    git.commit_files(worktree, files, message)?;
    // the commit rhizoid pushes: land may rebase the branch after, and a hand may add to it
    let tip = git.head(worktree)?;
    let pushed = at.push || at.pr.is_some();
    if pushed {
        push(git, at, worktree, branch)?;
    }
    let (mut pr, mut pr_error) = (None, None);
    if let Some(command) = at.pr {
        let argv: Vec<String> = command.iter().map(|a| a.replace("{branch}", branch)).collect();
        (pr, pr_error) = opened(cmd, at, &argv, worktree);
    }
    let (mut landed, mut land_error) = (false, None);
    // a draft of a gate that now passes is made ready first: a draft cannot be merged
    if let (Some(over), Some(_)) = (at.over, at.land) {
        for argv in &over.before_land {
            if pr_error.is_none() {
                pr_error = ran(cmd, argv, worktree).err();
            }
        }
    }
    if let (Some(command), Some(_), None) = (at.land, &pr, &pr_error) {
        match cmd.run(command, worktree) {
            Ok((Some(0), _, _)) => landed = true,
            Ok((exit, stdout, stderr)) => {
                let said = format!("{stdout}{stderr}").trim().to_string();
                let code = exit.map_or("a signal".to_string(), |c| format!("exit {c}"));
                land_error = Some(if said.is_empty() {
                    format!("ended with {code}, saying nothing")
                } else {
                    said
                })
            }
            Err(e) => land_error = Some(e.0),
        }
    }
    let branch = branch.to_string();
    Ok(Bumped::Bumped { branch, tip, pushed, pr, pr_error, landed, land_error })
}

/// What a command said, when it did not end 0.
fn ran(
    cmd: &impl crate::CommandPort,
    argv: &[String],
    worktree: &std::path::Path,
) -> Result<(), String> {
    match cmd.run(argv, worktree) {
        Ok((Some(0), _, _)) => Ok(()),
        Ok((_, stdout, stderr)) => Err(format!("{stdout}{stderr}").trim().to_string()),
        Err(e) => Err(e.0),
    }
}

/// Push the bump's branch: new to `origin`, or over the held bump it tries again.
fn push(
    git: &impl crate::GitPort,
    at: &BumpAt,
    worktree: &std::path::Path,
    branch: &str,
) -> Result<(), crate::PortError> {
    match at.over {
        Some(over) => git.push_over(worktree, branch, &over.tip),
        None => git.push(worktree, branch),
    }
}

/// The pull request of the pushed branch: the held one, open already, or what the command opens; else why not.
fn opened(
    cmd: &impl crate::CommandPort,
    at: &BumpAt,
    argv: &[String],
    worktree: &std::path::Path,
) -> (Option<String>, Option<String>) {
    if let Some(over) = at.over {
        return (Some(over.url.clone()), None);
    }
    match cmd.run(argv, worktree) {
        Ok((Some(0), stdout, _)) => (Some(stdout.trim().to_string()), None),
        Ok((_, stdout, stderr)) => (None, Some(format!("{stdout}{stderr}").trim().to_string())),
        Err(e) => (None, Some(e.0)),
    }
}

/// A held bump tried again: its branch made anew and written over `origin`'s, its pull request kept.
pub struct Over {
    /// The commit `origin`'s branch is at, which the push replaces.
    pub tip: String,
    /// The open pull request's address.
    pub url: String,
    /// Commands run once the bump is good and before it is landed (argv each): a draft made ready, its title and
    /// body no longer saying its gate failed.
    pub before_land: Vec<Vec<String>>,
}

/// Where a bump happens and how far it goes.
pub struct BumpAt<'a> {
    /// The revision the branch starts from (`origin/main`).
    pub rev: &'a str,
    /// rhizoid's worktree home for the follower's clone.
    pub home: &'a std::path::Path,
    /// Push the branch to `origin`.
    pub push: bool,
    /// The pull request command (argv, `{branch}` in it replaced), run once pushed.
    pub pr: Option<&'a [String]>,
    /// The land command (argv), run in the worktree on the branch once its pull request is open.
    pub land: Option<&'a [String]>,
    /// The draft pull request command for a bump whose gate failed (argv; `{branch}`, `{title}` and `{body}` in it
    /// replaced), run once pushed; `None`: a failed gate commits nothing.
    pub draft: Option<&'a [String]>,
    /// The held bump this one tries again; `None`: a branch that exists already is left (`branch-exists`).
    pub over: Option<&'a Over>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Graph;

    fn tool(edge: &str) -> Tool {
        Graph::parse(&format!("[[tool]]\nname = \"t\"\nsource = \"a/b\"\ntag_prefix = \"t-v\"\nfollowers = [\"c/d\"]\n{edge}"))
            .unwrap()
            .tools
            .remove(0)
    }

    fn name() -> RepoName {
        RepoName::try_from("c/d".to_string()).unwrap()
    }

    #[test]
    fn a_key_pin_moves_and_nothing_else_does() {
        let t = tool("pin = \"lab.toml\"\nkey = \"tools.lpoco\"\n");
        let text = "# keep me\n[tools]\nlpoco = \"0.42.2\" # pinned\nother = \"0.42.2-x\"\n";
        assert_eq!(read_pin(&t, &name(), text).unwrap().as_deref(), Some("0.42.2"));
        let moved = edit_pin(&t, text, "0.42.2", "0.43.0").unwrap();
        assert_eq!(
            moved,
            "# keep me\n[tools]\nlpoco = \"0.43.0\" # pinned\nother = \"0.42.2-x\"\n"
        );
    }

    #[test]
    fn a_cargo_git_tag_pin_keeps_its_prefix() {
        let t = tool("pin = \"Cargo.toml\"\nkey = \"dependencies.lpoco-attended.tag\"\nvalue = \"lpoco-attended-v{version}\"\n");
        let text = "[dependencies]\nlpoco-attended = { git = \"https://x/lab-tools\", tag = \"lpoco-attended-v0.34.1\" }\n";
        assert_eq!(read_pin(&t, &name(), text).unwrap().as_deref(), Some("0.34.1"));
        let moved = edit_pin(&t, text, "0.34.1", "0.41.0").unwrap();
        assert!(moved.contains("tag = \"lpoco-attended-v0.41.0\""), "{moved}");
        assert!(moved.contains("git = \"https://x/lab-tools\""));
    }

    #[test]
    fn a_cargo_patch_entry_with_a_url_in_its_key_moves() {
        let t = tool("pin = \"Cargo.toml\"\nkey = 'patch.\"https://github.com/linux-phone-oco/lab-tools\".lpoco-bringup.tag'\nvalue = \"lpoco-v{version}-cut.1\"\n");
        let text = "[dependencies]\nlpoco-bringup = { git = \"https://github.com/linux-phone-oco/lab-tools\", tag = \"lpoco-v0.42.0\" }\n\n[patch.\"https://github.com/linux-phone-oco/lab-tools\"]\nlpoco-bringup = { git = \"https://github.com/grenudi/lab-tools\", tag = \"lpoco-v0.42.0-cut.1\" }\n";
        assert_eq!(read_pin(&t, &name(), text).unwrap().as_deref(), Some("0.42.0"));
        let moved = edit_pin(&t, text, "0.42.0", "0.43.0").unwrap();
        assert!(moved.contains("tag = \"lpoco-v0.43.0-cut.1\""), "{moved}");
        assert!(
            moved.contains("tag = \"lpoco-v0.42.0\" }"),
            "the upstream dependency itself stays: {moved}"
        );
    }

    #[test]
    fn a_line_pin_moves_its_line() {
        let t = tool("pin = \"bin/install.sh\"\nline = 'version=\"${V:-{version}}\"'\n");
        let text = "#!/bin/sh\nversion=\"${V:-0.7.1}\"\necho $version\n";
        assert_eq!(
            edit_pin(&t, text, "0.7.1", "0.8.0").unwrap(),
            "#!/bin/sh\nversion=\"${V:-0.8.0}\"\necho $version\n"
        );
    }

    #[test]
    fn a_comment_or_crlf_does_not_get_in_the_way() {
        let t = tool("pin = \"lab.toml\"\nkey = \"tools.lpoco\"\n");
        let text = "[tools]\n# was \"0.42.2\" before\r\nlpoco = \"0.42.2\"\r\n";
        assert_eq!(
            edit_pin(&t, text, "0.42.2", "0.43.0").unwrap(),
            "[tools]\n# was \"0.42.2\" before\r\nlpoco = \"0.43.0\"\r\n"
        );
        let line = tool("pin = \"i.sh\"\nline = \"v={version}\"\n");
        assert_eq!(edit_pin(&line, "a\r\nv=1\r\nb\r\n", "1", "2").unwrap(), "a\r\nv=2\r\nb\r\n");
    }

    #[test]
    fn an_edit_that_moves_another_key_too_is_refused() {
        let t = tool("pin = \"C.toml\"\nkey = \"d.x.tag\"\nvalue = \"x-v{version}\"\n");
        let text = "[d]\nx = { tag = \"x-v1\", rev = \"x-v1\" }\n";
        let moved = edit_pin(&t, text, "1", "2").unwrap();
        assert!(
            moved.contains("tag = \"x-v2\"") && moved.contains("rev = \"x-v1\""),
            "only the key: {moved}"
        );
    }

    #[test]
    fn a_rev_key_is_read_and_moved_beside_the_version() {
        let t = tool(
            "pin = \"lab.toml\"\nkey = \"tools.land.version\"\nrev_key = \"tools.land.rev\"\n",
        );
        let text = "[tools.land]\nrev = \"aaa111\"\nversion = \"0.3.122\" # tag v0.3.122\n";
        assert_eq!(read_rev(&t, &name(), text).unwrap().as_deref(), Some("aaa111"));
        let both =
            edit_rev(&t, &edit_pin(&t, text, "0.3.122", "0.3.123").unwrap(), "aaa111", "bbb222")
                .unwrap();
        assert_eq!(both, "[tools.land]\nrev = \"bbb222\"\nversion = \"0.3.123\" # tag v0.3.122\n");
        let twice = "[tools.land]\nrev = \"aaa111\"\n[x]\nr = \"aaa111\"\n";
        assert!(edit_rev(&t, twice, "aaa111", "bbb222").unwrap_err().contains("2 times"));
    }

    #[test]
    fn a_rev_key_goes_with_a_key_and_is_not_the_key() {
        let edge = |extra: &str| {
            Graph::parse(&format!("[[tool]]\nname = \"t\"\nsource = \"a/b\"\ntag_prefix = \"v\"\npin = \"p\"\nfollowers = []\n{extra}"))
        };
        assert!(edge("key = \"a.v\"\nrev_key = \"a.r\"\n").is_ok());
        assert!(edge("line = \"v={version}\"\nrev_key = \"a.r\"\n").is_err());
        assert!(edge("key = \"a.v\"\nrev_key = \"a.v\"\n").is_err());
    }

    #[test]
    fn an_edit_that_is_not_certain_is_refused() {
        let t = tool("pin = \"lab.toml\"\nkey = \"tools.lpoco\"\n");
        let twice = "[tools]\nlpoco = \"0.42.2\"\n[other]\nx = \"0.42.2\"\n";
        assert!(edit_pin(&t, twice, "0.42.2", "0.43.0").unwrap_err().contains("2 times"));
        let prefixed = tool("pin = \"C.toml\"\nkey = \"d.x.tag\"\nvalue = \"x-v{version}\"\n");
        assert!(
            read_pin(&prefixed, &name(), "[d]\nx = { tag = \"y-v1\" }\n").is_err(),
            "not the template's shape"
        );
        assert!(Graph::parse("[[tool]]\nname = \"t\"\nsource = \"a/b\"\ntag_prefix = \"v\"\npin = \"p\"\nkey = \"k\"\nvalue = \"no-version\"\nfollowers = []\n").is_err());
    }
}
