//! Whether what a tool bump's gate took out of a Cargo.lock goes because of that bump alone. `land`'s stale-tree
//! guard refuses a change that removes lines main added recently, unless a `Takes-out: PATH` line names the file; a
//! bump writes that line only when every entry the lock lost is the old pinned package or what only it brought along,
//! so the guard still refuses any other removal. Judged on the locks' entries, not their lines: cargo shortens a
//! dependency's `name version (source)` to `name` once one version is left, which removes a line and changes nothing.

use crate::graph::PinRead;
use std::collections::{BTreeMap, BTreeSet};

/// An entry of a lock: two may share a name, and even a version.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct Id {
    name: String,
    version: String,
    source: Option<String>,
}

impl Id {
    /// Whether its source is `source`, the commit an entry's source has after `#` aside.
    fn is_from(&self, source: &str) -> bool {
        self.source.as_deref().and_then(|own| own.split('#').next()) == Some(source)
    }
}

/// An entry's fields but its dependencies (its checksum among them), and the entries it depends on.
struct Package {
    fields: toml::Table,
    needs: BTreeSet<Id>,
}

struct Lock {
    /// All but the packages: the format's `version`, `[metadata]`, `[[patch.unused]]`.
    rest: toml::Table,
    packages: BTreeMap<Id, Package>,
}

impl Lock {
    /// `None` for a text that cannot be judged: not TOML, no packages, an entry twice, or a dependency that names
    /// no one entry.
    fn parse(text: &str) -> Option<Lock> {
        let mut rest = text.parse::<toml::Table>().ok()?;
        let Some(toml::Value::Array(entries)) = rest.remove("package") else { return None };
        let mut listed = Vec::new();
        for entry in entries {
            let toml::Value::Table(mut fields) = entry else { return None };
            let needs = match fields.remove("dependencies") {
                None => Vec::new(),
                Some(toml::Value::Array(needs)) => needs,
                Some(_) => return None,
            };
            let said = |key| fields.get(key).and_then(toml::Value::as_str).map(str::to_string);
            let id = Id { name: said("name")?, version: said("version")?, source: said("source") };
            listed.push((id, fields, needs));
        }
        let ids: Vec<Id> = listed.iter().map(|(id, _, _)| id.clone()).collect();
        let mut packages = BTreeMap::new();
        for (id, fields, needs) in listed {
            let needs = needs
                .iter()
                .map(|need| entry_named(&ids, need.as_str()?).cloned())
                .collect::<Option<_>>()?;
            if packages.insert(id, Package { fields, needs }).is_some() {
                return None;
            }
        }
        Some(Lock { rest, packages })
    }
}

/// The one entry a dependency names: `name`, `name version` or `name version (source)`, the source written there
/// without the commit an entry's own has after `#`.
fn entry_named<'a>(ids: &'a [Id], said: &str) -> Option<&'a Id> {
    let mut parts = said.splitn(3, ' ');
    let name = parts.next()?;
    let version = parts.next();
    let source = match parts.next() {
        Some(source) => Some(source.strip_prefix('(')?.strip_suffix(')')?),
        None => None,
    };
    let mut hits = ids.iter().filter(|id| {
        id.name == name
            && version.map_or(true, |v| id.version == v)
            && source.map_or(true, |s| id.is_from(s))
    });
    let hit = hits.next()?;
    hits.next().is_none().then_some(hit)
}

/// The Cargo git dependency a tool bump moved: its package, and the source a lock writes for it before and after
/// (`git+URL?tag=TAG`, without the commit). A package of that name from any other source is not it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    /// The package the dependency takes: its key, or its `package` when it renames one.
    pub package: String,
    /// The old pin's source.
    pub from: String,
    /// The new pin's source.
    pub to: String,
    /// The release bumped to.
    pub version: String,
}

impl Moved {
    /// What a pin read by `read` moved between the manifest `before` and `after`, to the release `version`. `None`
    /// for a pin that names no Cargo dependency taken from git by a tag: the edge's own name is only a label.
    pub fn read(read: &PinRead, before: &str, after: &str, version: &str) -> Option<Moved> {
        let PinRead::Key(path) = read else { return None };
        let at = if path.first().is_some_and(|k| k == "patch") {
            2
        } else {
            let tables = ["dependencies", "dev-dependencies", "build-dependencies"];
            path.iter().position(|k| tables.contains(&k.as_str()))? + 1
        };
        let name = path.get(at)?;
        let taken = |manifest: &str| {
            let table = manifest.parse::<toml::Table>().ok()?;
            let dependency = crate::pins::at_path(&table, &path[..=at])?;
            let said = |key| dependency.get(key).and_then(toml::Value::as_str);
            let source = format!("git+{}?tag={}", said("git")?, said("tag")?);
            Some((said("package").unwrap_or(name).to_string(), source))
        };
        let ((package, from), (_, to)) = (taken(before)?, taken(after)?);
        Some(Moved { package, from, to, version: version.to_string() })
    }

    /// Whether `id` is the old pin's entry: the package from the old source, at another version than bumped to.
    fn was(&self, id: &Id) -> bool {
        id.name == self.package && id.is_from(&self.from) && id.version != self.version
    }

    /// Whether `id` is the new pin's entry.
    fn is(&self, id: &Id) -> bool {
        id.name == self.package && id.is_from(&self.to)
    }
}

/// Whether the lock `new` lost entries from `old` and every removal is the bump's, which `moved` a dependency: each
/// removed entry is the old pin's, or one that a removed entry of the bump's depended on and no staying entry did;
/// and each staying entry is as it was, but for a dependency that moved from the old pin to the new. A lock that
/// cannot be judged is not the bump's.
pub fn only_the_bumps(old: &str, new: &str, moved: &Moved) -> bool {
    let (Some(old), Some(new)) = (Lock::parse(old), Lock::parse(new)) else { return false };
    let removed: BTreeSet<&Id> =
        old.packages.keys().filter(|id| !new.packages.contains_key(id)).collect();
    let own = the_bumps(&old, &removed, moved);
    !removed.is_empty()
        && own == removed
        && old.rest == new.rest
        && old
            .packages
            .iter()
            .all(|(id, was)| new.packages.get(id).map_or(true, |is| stayed(was, is, moved)))
}

/// The removed entries that are the bump's own: the old pin's, and what it and what it brought needed. That no
/// staying entry needed them too is [`stayed`]'s to see: such an entry has lost a dependency that did not move.
fn the_bumps<'a>(old: &'a Lock, removed: &BTreeSet<&'a Id>, moved: &Moved) -> BTreeSet<&'a Id> {
    let mut own: BTreeSet<&Id> = removed.iter().copied().filter(|id| moved.was(id)).collect();
    loop {
        let brought: Vec<&Id> = own
            .iter()
            .flat_map(|id| &old.packages[*id].needs)
            .filter(|need| removed.contains(need) && !own.contains(need))
            .collect();
        if brought.is_empty() {
            return own;
        }
        own.extend(brought);
    }
}

/// Whether an entry that stays lost nothing: its fields as they were, and the only dependency it no longer has the
/// old pin's, with the new pin's in its place.
fn stayed(was: &Package, is: &Package, moved: &Moved) -> bool {
    let gained = is.needs.difference(&was.needs).any(|need| moved.is(need));
    was.fields == is.fields && was.needs.difference(&is.needs).all(|lost| gained && moved.was(lost))
}
