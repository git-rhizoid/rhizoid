//! `follow`: lay a release of a source into a base, the slice format docs/slice.md specifies - the files its
//! `generic` list names, as that release has them; the part of a file between the marker lines; the base's own files
//! left as they are; the pin moved. What it prints and the files it writes are those ideal-knowledge-base's
//! `bin/follow.sh` 0.46.6 did, byte for byte, except where rhizoid is stricter (rhizoid-cli's tests/follow/).
//!
//! The shell's ways are kept where they show: a comparison of two texts ignores their trailing newlines (a shell
//! command substitution drops them); `generic` lines
//! split on whitespace; marker lines are found by `MARK:begin` and `MARK:end`; a file the list names that the
//! release lacks ends it there, with git's exit code 128, as `set -e` ends the shell.

mod places;

use crate::ports::{CommandPort, GitPort, PortError};
use places::Repository;
use std::path::Path;

/// What one follow said and how it ended: 0 when the base had no change of its own to a generic file, 3 when it
/// had (the change shows in the diff, the signal to send it upstream), 2 when it could not run, 1 when the pin did
/// not move.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Followed {
    /// What it printed on stdout.
    pub said: String,
    /// What it printed on stderr.
    pub complained: String,
    /// Its exit code.
    pub code: i32,
}

/// Why follow could not run: the shell's stderr and exit code.
fn refused(said: String, complaint: impl Into<String>, code: i32) -> Followed {
    Followed { said, complained: complaint.into() + "\n", code }
}

/// Lay release `version` of the source clone `git` (whose folder is `source`) into the base of the repository
/// `root`: its pin file at the root, its files in the folder the root's tad.toml names (`base_folder`).
pub fn follow(
    git: &impl GitPort,
    cmd: &impl CommandPort,
    source: &Path,
    root: &Path,
    version: &str,
) -> Result<Followed, PortError> {
    let tag = format!("v{version}");
    if git.commit(&tag)?.is_none() {
        return Ok(refused(
            String::new(),
            format!("follow: no release {tag} in {}", source.display()),
            2,
        ));
    }
    let at = |v: &str, path: &str| -> Result<Vec<u8>, PortError> {
        Ok(git.show(&format!("v{v}"), path)?.unwrap_or_default())
    };
    let origin_url = git.remote_url("origin")?;
    let origin = origin_url.as_deref().map(owner_repo).unwrap_or_default();
    let who = Path::new(if origin.is_empty() { source.as_os_str() } else { origin.as_ref() })
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    // sed reads lines split on newlines only: a carriage return stays part of its line
    let generic = String::from_utf8_lossy(&at(version, "generic")?).into_owned();
    let header = |key: &str| -> Option<String> {
        let prefix = format!("#! {key} = ");
        raw_lines(&generic).find_map(|l| l.strip_prefix(prefix.as_str()).map(str::to_string))
    };
    let pin_name =
        header("pin").filter(|s| !s.is_empty()).unwrap_or_else(|| "idealkb.toml".to_string());
    let mark = header("marker").filter(|s| !s.is_empty()).unwrap_or_else(|| "idealkb".to_string());
    if mark.contains(|c: char| ".*^$[]\\+?(){}|".contains(c)) {
        return Ok(refused(String::new(), format!("follow: the marker {mark:?} is a regular expression to the shell; rhizoid takes a plain word"), 2));
    }
    let from = header("from").unwrap_or_default();
    // the shell's "$root/$pinname": an absolute name (refused below) is never read where it points
    let pin = root.join(pin_name.trim_start_matches('/'));
    let base = match base_folder(root) {
        Ok(dir) => dir,
        Err(complaint) => return Ok(refused(String::new(), complaint, 2)),
    };
    let base = base.as_path();
    // a pin that is there and cannot be read ends the shell at its `sed`: never taken for one to make anew
    let pin_text = match std::fs::read(&pin) {
        Ok(bytes) => Some(String::from_utf8_lossy(&bytes).into_owned()),
        Err(e) if pin.is_file() => {
            let e = e.to_string();
            let why = e.split(" (os error").next().unwrap_or_default();
            let complaint = format!("sed: can't read {}: {why}", pin.display());
            return Ok(refused(String::new(), complaint, 2));
        }
        Err(_) => None,
    };
    let old = pin_text
        .as_deref()
        .map(|t| captured(t, "version = \"", "\"").join("\n"))
        .unwrap_or_default();
    let is_own = |f: &str| pin_text.as_deref().is_some_and(|t| reads_as_own(t, f));
    // refused before anything is laid or removed, an own file's name too, in follow.sh's order: the names `generic`
    // lists and removes, the pin's name and place, the folder served from, then each file's place
    let named = |why: String| format!("{version}'s generic {why}");
    let why = match refusal(&generic).or_else(|| bad_path(&pin_name)) {
        Some(why) => Some(named(why)),
        None => {
            let repository = Repository::at(root)?;
            match repository.refuses(root, &pin_name)? {
                Some(why) => Some(why),
                None => match bad_path(from.strip_suffix('/').unwrap_or(&from)) {
                    Some(why) => Some(named(why)),
                    None => refused_place(&repository, root, base, &generic)?,
                },
            }
        }
    };
    if let Some(why) = why {
        return Ok(refused(String::new(), format!("follow.sh: {why} - refused"), 2));
    }

    let begin = format!("{mark}:begin");
    let io = |e: std::io::Error, p: &Path| PortError(format!("{}: {e}", p.display()));
    let mut said = String::new();
    let mut complained = String::new();
    let mut drift = false;
    for f in listed(&generic) {
        let here = lands_in(root, base, f);
        let src_path = format!("{from}{f}");
        if is_own(f) {
            if !old.is_empty() && !same(&at(&old, &src_path)?, &at(version, &src_path)?) {
                said.push_str(&format!("{f}: the base's own; {who} {version} changed it - look at whether the base takes it:\n"));
                // the shell writes the release's file before it diffs: one the release lacks ends it there
                let Some(new) = git.show(&tag, &src_path)? else {
                    return Ok(Followed { said, complained, code: 128 });
                };
                let (out, err) = diff_u(
                    cmd,
                    &here,
                    &new,
                    &format!("the base's {f}"),
                    &format!("{who} {version}'s"),
                )?;
                for line in raw_lines(&out) {
                    said.push_str(&format!("    {line}\n"));
                }
                complained.push_str(&err);
            } else {
                said.push_str(&format!("{f}: the base's own\n"));
            }
            continue;
        }
        // a file the list names that the release lacks ends the shell there (set -e, git show's 128): what was
        // laid stays, the pin is not moved
        let Some(new) = git.show(&tag, &src_path)? else {
            return Ok(Followed { said, complained, code: 128 });
        };
        if let Some(dir) = here.parent() {
            std::fs::create_dir_all(dir).map_err(|e| io(e, dir))?;
        }
        let had_file = std::fs::read(&here).ok();
        if contains(&new, &begin) {
            let part = marked(&new, &mark);
            match &had_file {
                Some(had) if contains(had, &begin) => {
                    let was = if old.is_empty() {
                        part.clone()
                    } else {
                        marked(&at(&old, &src_path)?, &mark)
                    };
                    if marked(had, &mark) != was {
                        drift = true;
                        said.push_str(&format!("{f}: the base changed its generic part - replaced; the diff shows the change to send upstream\n"));
                    }
                    let out = replace_part(had, &part, &mark);
                    if &out != had {
                        std::fs::write(&here, &out).map_err(|e| io(e, &here))?;
                        said.push_str(&format!("{f}: its generic part is {who} {version}'s\n"));
                    }
                }
                Some(had) => {
                    let mut out = had.clone();
                    out.push(b'\n');
                    out.extend_from_slice(&part);
                    std::fs::write(&here, &out).map_err(|e| io(e, &here))?;
                    said.push_str(&format!(
                        "{f}: {who} {version}'s generic part added at its end\n"
                    ));
                }
                None => {
                    std::fs::write(&here, &part).map_err(|e| io(e, &here))?;
                    said.push_str(&format!("{f}: made, from {who} {version}'s generic part\n"));
                }
            }
        } else {
            if let Some(had) = &had_file {
                if had != &new && (old.is_empty() || !same(&at(&old, &src_path)?, had)) {
                    drift = true;
                    said.push_str(&format!("{f}: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)\n"));
                }
            }
            if had_file.as_ref() != Some(&new) {
                std::fs::write(&here, &new).map_err(|e| io(e, &here))?;
                said.push_str(&format!("{f}: {who} {version}'s\n"));
            }
        }
    }

    // a file the release no longer carries is deleted from the base, its own or not, and said; once it is gone nothing
    // is said
    for f in removals(&generic) {
        let here = lands_in(root, base, f);
        if !here.exists() {
            continue;
        }
        // `rm -f` refuses a folder, and `set -e` ends the shell there
        if here.is_dir() && !here.is_symlink() {
            complained
                .push_str(&format!("rm: cannot remove '{}': Is a directory\n", here.display()));
            return Ok(Followed { said, complained, code: 1 });
        }
        std::fs::remove_file(&here).map_err(|e| io(e, &here))?;
        said.push_str(&format!("{f}: removed - {who} {version} no longer carries it\n"));
    }

    let source_name = if origin.is_empty() { who.clone() } else { origin.clone() };
    // the pin as it stands now: a generic file the release laid may be the pin itself
    let moved: Vec<u8> = match std::fs::read(&pin).ok() {
        Some(bytes) => move_version(&bytes, version),
        None => format!(
            "# This base follows {source_name} at the release named here: the files its generic list names, and the part of\n\
             # AGENTS.md and tables.toml between its marker lines. The pin job (ideal-knowledge-base bin/update-pins.sh) moves it;\n\
             # own names the files this base keeps as its own; source is where the job finds its releases.\n\
             source = \"{source_name}\"\nversion = \"{version}\"\nown = []\n"
        )
        .into_bytes(),
    };
    replace_pin(&pin, &moved).map_err(|e| io(e, &pin))?;
    let want = format!("version = \"{version}\"");
    if !moved.split(|c| *c == b'\n').any(|l| l == want.as_bytes()) {
        return Ok(Followed {
            said,
            complained: complained + "follow: the pin did not move\n",
            code: 1,
        });
    }
    // as follow.sh since idealkb 0.36.2: the pin's first line names the schema of the release it names (`sed
    // '/^#:schema /d'`, then `sed '1i #:schema URL'`) only when the pin file is idealkb.toml and the origin's URL
    // holds `github.com` (`grep -q 'github\.com'`): no other file has such a schema, no other host serves that URL
    let on_github = origin_url.as_deref().is_some_and(|u| u.contains("github.com"));
    if !origin.is_empty() && pin_name == "idealkb.toml" && on_github {
        let named = name_schema(&moved, &origin, version);
        replace_pin(&pin, &named).map_err(|e| io(e, &pin))?;
    }
    let before = if old.is_empty() { "not followed before" } else { old.as_str() };
    said.push_str(&format!("{who} {version}: {before} -> {version}\n"));
    Ok(Followed { said, complained, code: if drift { 3 } else { 0 } })
}

/// Write the pin as `sed -i` does: a new file put under its name, its mode kept, so a pin that is also a file
/// elsewhere is not written through and a read-only one moves.
fn replace_pin(pin: &Path, text: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let mut new = pin.as_os_str().to_owned();
    new.push(format!(".rhizoid-{}", std::process::id()));
    let new = std::path::PathBuf::from(new);
    // create_new: never a file or a link already there
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(&new)?;
    let written = file
        .write_all(text)
        .and_then(|()| match std::fs::metadata(pin) {
            Ok(old) => file.set_permissions(old.permissions()),
            Err(_) => Ok(()),
        })
        .and_then(|()| std::fs::rename(&new, pin));
    if written.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    written
}

/// Why the place of a listed or removed file is refused: each as follow.sh takes them, in `generic`'s order.
fn refused_place(
    repository: &Repository,
    root: &Path,
    base: &Path,
    generic: &str,
) -> Result<Option<String>, PortError> {
    for f in places_named(generic) {
        if let Some(why) = repository.refuses(folder_of(root, base, f), f)? {
            return Ok(Some(why));
        }
    }
    Ok(None)
}

/// The files a source's `generic` lays or removes, in its order. A removal starting with `#` is one too: follow.sh's
/// check reads it as a comment, its removal does not.
fn places_named(generic: &str) -> impl Iterator<Item = &str> {
    raw_lines(generic).flat_map(|line| {
        let removal = line.strip_prefix("#! remove = ");
        removal.or_else(|| is_entry(line).then_some(line)).into_iter().flat_map(words)
    })
}

/// Where file `f` is laid: under the base folder, except the install scripts - the repository's tooling, at its root
/// `bin/` where `tad init` puts them.
fn lands_in(root: &Path, base: &Path, f: &str) -> std::path::PathBuf {
    folder_of(root, base, f).join(f)
}

/// The folder `f` is laid in.
fn folder_of<'a>(root: &'a Path, base: &'a Path, f: &str) -> &'a Path {
    match f {
        "bin/install-ikb.sh" | "bin/install-tad.sh" => root,
        _ => base,
    }
}

/// What follow.sh since idealkb 0.46.6 refuses a source's `generic` for by name, in its words: first a listed name
/// that would leave the repository or is in `.git`, then each `#! remove = ` value, which names one path and is such a
/// name too.
fn refusal(generic: &str) -> Option<String> {
    listed(generic).find_map(bad_path).or_else(|| {
        removal_values(generic).find_map(|value| {
            if value.is_empty() || value.contains(is_space) {
                Some(format!("has the removal '{value}': a removal names one path"))
            } else {
                bad_path(value)
            }
        })
    })
}

/// Why follow neither writes nor deletes the path `f`, by its name: it would leave the repository, or is in `.git`.
fn bad_path(f: &str) -> Option<String> {
    leaves(f).or_else(|| {
        f.split('/').any(|part| part == ".git").then(|| format!("names '{f}' inside .git"))
    })
}

/// Why the path `f` would leave the repository, if it would: a `..` component is said before a leading `/`.
pub(crate) fn leaves(f: &str) -> Option<String> {
    let why = if f.split('/').any(|part| part == "..") {
        "which climbs out of the repository"
    } else if f.starts_with('/') {
        "an absolute path"
    } else {
        return None;
    };
    Some(format!("names '{f}', {why}"))
}

/// The shell's `[[:space:]]`: ASCII's alone.
fn is_space(c: char) -> bool {
    c.is_ascii_whitespace() || c == '\x0b'
}

/// A line that is neither empty nor a comment (`grep -vE '^[[:space:]]*(#|$)'`).
fn is_entry(line: &str) -> bool {
    let t = line.trim_start_matches(is_space);
    !(t.is_empty() || t.starts_with('#'))
}

/// The files a source's `generic` lists: the words of each entry line, as the shell reads it.
pub(crate) fn listed(generic: &str) -> impl Iterator<Item = &str> {
    raw_lines(generic).filter(|l| is_entry(l)).flat_map(words)
}

/// The files a source's `generic` says its release no longer carries: the words of its `#! remove = ` lines.
pub(crate) fn removals(generic: &str) -> impl Iterator<Item = &str> {
    removal_values(generic).flat_map(words)
}

/// What follows `#! remove = ` on each line that starts so.
fn removal_values(generic: &str) -> impl Iterator<Item = &str> {
    raw_lines(generic).filter_map(|l| l.strip_prefix("#! remove = "))
}

/// A line's words as the shell splits them.
fn words(line: &str) -> impl Iterator<Item = &str> {
    line.split([' ', '\t']).filter(|w| !w.is_empty())
}

/// The pin with its first line naming the schema of the release `version` of `origin` (`owner/repo`), as follow.sh
/// writes it: every line starting `#:schema ` taken out, then the one line put first. It is called only on a pin
/// that holds its version line, so a line is always left to put it before (`sed 1i` writes nothing into an empty
/// file).
fn name_schema(pin: &[u8], origin: &str, version: &str) -> Vec<u8> {
    let mut out = format!(
        "#:schema https://raw.githubusercontent.com/{origin}/v{version}/schema/idealkb.schema.json\n"
    )
    .into_bytes();
    out.extend(
        pin.split_inclusive(|c| *c == b'\n').filter(|l| !l.starts_with(b"#:schema ")).flatten(),
    );
    out
}

/// Where the base of the repository `root` is, as ideal-knowledge-base's `bin/base-dir.sh` finds it: the folder the
/// root's tad.toml names on its first `base = "FOLDER"` line (sed `s/^base = "\(.*\)"$/\1/p | head -1`), the root
/// itself when it names none; `.` and a trailing `/` worked out as `cd FOLDER && pwd` does. A folder that is absolute,
/// holds `..` anywhere, or is not there is refused with base-dir.sh's words. The name is read as bytes, as sed reads
/// it: a folder whose name is not UTF-8 is still found.
fn base_folder(root: &Path) -> Result<std::path::PathBuf, String> {
    use std::os::unix::ffi::OsStrExt;
    let text = std::fs::read(root.join("tad.toml")).unwrap_or_default();
    let named: &[u8] = lines(&text)
        .find_map(|l| l.strip_prefix(b"base = \"")?.strip_suffix(b"\""))
        .unwrap_or_default();
    let shown = String::from_utf8_lossy(named);
    if named.starts_with(b"/") || named.windows(2).any(|w| w == b"..") {
        return Err(format!("base-dir: base = \"{shown}\" must be a folder inside the repository"));
    }
    if named.is_empty() {
        return Ok(root.to_path_buf());
    }
    let dir = root.join(std::ffi::OsStr::from_bytes(named));
    if !dir.is_dir() {
        return Err(format!("base-dir: the base folder {}/{shown} does not exist", root.display()));
    }
    Ok(dir.components().filter(|c| *c != std::path::Component::CurDir).collect())
}

/// `owner/repo` from a remote URL, as the shell's sed reads it (`s/\.git$//; s|.*[:/]\([^:/]*/[^:/]*\)$|\1|`): the
/// text after the last `:` or `/` from which exactly one `/` and no `:` follow; the URL as it is when none does.
fn owner_repo(url: &str) -> String {
    let url = url.strip_suffix(".git").unwrap_or(url);
    let fits = |rest: &str| !rest.contains(':') && rest.matches('/').count() == 1;
    url.char_indices()
        .rev()
        .filter(|(_, c)| *c == ':' || *c == '/')
        .map(|(i, _)| &url[i + 1..])
        .find(|rest| fits(rest))
        .unwrap_or(url)
        .to_string()
}

/// The middle of each line that starts with `before` and ends with `after` (sed `s/^before\(.*\)after$/\1/p`).
/// Whether follow reads `file` as one of the base's own in its pin file `pin_text`, as the shell does: `case " $own "
/// in *" $f "*`, with `own` the one-line `own = [...]` lists, their quotes and spaces dropped, commas made spaces
/// and the lines joined by newlines - an entry is own only between spaces. Status asks it before it says follow
/// leaves a file whole.
pub fn reads_as_own(pin_text: &str, file: &str) -> bool {
    let own: String = captured(pin_text, "own = [", "]")
        .join("\n")
        .chars()
        .filter(|c| *c != '"' && *c != ' ')
        .collect::<String>()
        .replace(',', " ");
    format!(" {own} ").contains(&format!(" {file} "))
}

fn captured(text: &str, before: &str, after: &str) -> Vec<String> {
    raw_lines(text)
        .filter_map(|l| {
            let rest = l.strip_prefix(before)?;
            (rest.len() >= after.len()).then_some(())?;
            rest.strip_suffix(after).map(str::to_string)
        })
        .collect()
}

/// Two texts the way a shell compares `"$(...)"`: their NUL bytes and trailing newlines dropped.
fn same(a: &[u8], b: &[u8]) -> bool {
    let (a, b): (Vec<u8>, Vec<u8>) = (
        a.iter().copied().filter(|c| *c != 0).collect(),
        b.iter().copied().filter(|c| *c != 0).collect(),
    );
    let (a, b) = (a.as_slice(), b.as_slice());
    let trim =
        |x: &[u8]| -> usize { x.len() - x.iter().rev().take_while(|c| **c == b'\n').count() };
    a[..trim(a)] == b[..trim(b)]
}

fn contains(text: &[u8], needle: &str) -> bool {
    text.windows(needle.len().max(1)).any(|w| w == needle.as_bytes())
}

/// The lines from a `MARK:begin` line through its `MARK:end` line, each block, each line ended by a newline (awk).
fn marked(text: &[u8], mark: &str) -> Vec<u8> {
    let (begin, end) = (format!("{mark}:begin"), format!("{mark}:end"));
    let mut on = false;
    let mut out = Vec::new();
    for line in lines(text) {
        if contains(line, &begin) {
            on = true;
        }
        if on {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
        if contains(line, &end) {
            on = false;
        }
    }
    out
}

/// `had` with its marked part replaced by `part` (the shell's awk): the part's lines at the first begin line, the
/// lines through each end line left out, every line ended by a newline.
fn replace_part(had: &[u8], part: &[u8], mark: &str) -> Vec<u8> {
    let (begin, end) = (format!("{mark}:begin"), format!("{mark}:end"));
    let mut part_lines = Some(lines(part).map(|l| l.to_vec()).collect::<Vec<_>>());
    let mut skip = false;
    let mut out = Vec::new();
    for line in lines(had) {
        if contains(line, &begin) {
            // awk's getline reads the part file once: a second begin line gets nothing
            for l in part_lines.take().unwrap_or_default() {
                out.extend_from_slice(&l);
                out.push(b'\n');
            }
            skip = true;
            continue;
        }
        if contains(line, &end) {
            skip = false;
            continue;
        }
        if !skip {
            out.extend_from_slice(line);
            out.push(b'\n');
        }
    }
    out
}

/// A text's lines as awk reads them: split on newlines, a last line without one still a line.
fn lines(text: &[u8]) -> impl Iterator<Item = &[u8]> {
    let body = text.strip_suffix(b"\n").unwrap_or(text);
    let mut parts = body.split(|c| *c == b'\n');
    let empty = text.is_empty();
    std::iter::from_fn(move || if empty { None } else { parts.next() })
}

/// The version lines of a pin file moved to `version` (sed `s/^version = ".*"$/version = "V"/`).
fn move_version(text: &[u8], version: &str) -> Vec<u8> {
    let want = format!("version = \"{version}\"");
    let mut out = Vec::with_capacity(text.len());
    for line in text.split_inclusive(|c| *c == b'\n') {
        let (body, end): (&[u8], &[u8]) = match line.strip_suffix(b"\n") {
            Some(b) => (b, b"\n"),
            None => (line, b""),
        };
        let is_version =
            body.starts_with(b"version = \"") && body.ends_with(b"\"") && body.len() >= 12;
        out.extend_from_slice(if is_version { want.as_bytes() } else { body });
        out.extend_from_slice(end);
    }
    out
}

/// A text's lines as sed reads them: split on newlines only (a carriage return stays in its line), no empty last
/// line after a final newline.
fn raw_lines(text: &str) -> impl Iterator<Item = &str> {
    let body = text.strip_suffix('\n').unwrap_or(text);
    let empty = text.is_empty();
    body.split('\n').filter(move |_| !empty)
}

/// `diff -u --label A --label B FILE NEW`, as the shell runs it: its stdout and its stderr.
fn diff_u(
    cmd: &impl CommandPort,
    file: &Path,
    new: &[u8],
    label_a: &str,
    label_b: &str,
) -> Result<(String, String), PortError> {
    let scratch = std::env::temp_dir().join(format!(
        "rhizoid-follow-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    std::fs::write(&scratch, new).map_err(|e| PortError(format!("{}: {e}", scratch.display())))?;
    let argv: Vec<String> = [
        "diff",
        "-u",
        "--label",
        label_a,
        "--label",
        label_b,
        &file.display().to_string(),
        &scratch.display().to_string(),
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    let dir = file.parent().unwrap_or(Path::new("/"));
    let dir = if dir.is_dir() { dir.to_path_buf() } else { std::env::temp_dir() };
    let run = cmd.run(&argv, &dir);
    let _ = std::fs::remove_file(&scratch);
    let (_, out, err) = run?;
    Ok((out, err))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As idealkb 0.36.1's bin/test-follow.sh expects of follow.sh: one schema line, first, naming the release.
    #[test]
    fn the_pin_names_the_schema_of_its_release_once_and_first() {
        let line = "#:schema https://raw.githubusercontent.com/own/slice/v1.1.0/schema/idealkb.schema.json\n";
        let pin = b"# comment\nsource = \"own/slice\"\nversion = \"1.1.0\"\n";
        let named = name_schema(pin, "own/slice", "1.1.0");
        assert_eq!(named, [line.as_bytes(), pin].concat());
        let older = [b"#:schema https://example.org/v1.0.0/x.json\n".as_slice(), pin].concat();
        assert_eq!(name_schema(&older, "own/slice", "1.1.0"), named, "an older line goes");
        assert_eq!(name_schema(&named, "own/slice", "1.1.0"), named, "named again: the same");
    }

    #[test]
    fn the_shells_ways_are_kept() {
        assert!(same(b"a\n\n", b"a"));
        assert!(!same(b"a\nb", b"a"));
        assert_eq!(
            owner_repo("https://github.com/grenudi/ideal-knowledge-base.git"),
            "grenudi/ideal-knowledge-base"
        );
        assert_eq!(owner_repo("git@github.com:a/b.git"), "a/b");
        assert_eq!(captured("version = \"0.1.0\"\nx\n", "version = \"", "\""), ["0.1.0"]);
        assert_eq!(
            move_version(b"a\nversion = \"0.1.0\"\nb", "0.2.0"),
            b"a\nversion = \"0.2.0\"\nb"
        );
        assert_eq!(owner_repo("https://h/a/b/"), "b/");
        assert_eq!(owner_repo("https://a"), "/a");
        assert!(same(b"a\0b\n", b"ab"));
    }

    #[test]
    fn a_marked_part_is_found_and_replaced_as_awk_does() {
        let text = b"top\n<!-- m:begin -->\nv1\n<!-- m:end -->\nbottom";
        assert_eq!(marked(text, "m"), b"<!-- m:begin -->\nv1\n<!-- m:end -->\n");
        let part = b"<!-- m:begin -->\nv2\n<!-- m:end -->\n";
        assert_eq!(
            replace_part(text, part, "m"),
            b"top\n<!-- m:begin -->\nv2\n<!-- m:end -->\nbottom\n"
        );
    }
}
