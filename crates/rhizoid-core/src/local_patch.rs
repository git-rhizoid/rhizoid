//! A consumer built against a cutting's worktree before a cut tag holds the change: Cargo's `[patch."URL"]` in the
//! consumer's own `.cargo/config.toml` (Cargo reads `[patch]` from its config since 1.56), each package of the
//! cutting it takes by git pointed at its folder in the worktree. rhizoid writes it as one marked part and takes out
//! only that part; the file is kept out of the consumer's commits. While a consumer's config patches a source,
//! status says `patched-to-worktree` and bump moves none of its pins on that source.

use crate::graph::RepoName;

/// Where Cargo reads a checkout's own config.
pub const CONFIG: &str = ".cargo/config.toml";

/// Whether a git URL is the GitHub repository `repo`: https or ssh, with or without `.git` or a trailing slash, in
/// any case - as Cargo, which compares GitHub URLs this way, takes them to be one source.
pub fn names_repo(url: &str, repo: &RepoName) -> bool {
    let url = url.trim_end_matches('/').trim_end_matches(".git").to_ascii_lowercase();
    let want = repo.as_str().to_ascii_lowercase();
    ["https://github.com/", "http://github.com/", "ssh://git@github.com/", "git@github.com:"]
        .iter()
        .any(|host| url.strip_prefix(host) == Some(want.as_str()))
}

/// One package a consumer takes from a source by git: the URL its manifest writes, and the package's name.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct GitDependency {
    /// The `git` URL, as the manifest writes it.
    pub url: String,
    /// The package's name in its own manifest (`package = ...` when the dependency is renamed).
    pub package: String,
}

/// The packages a Cargo manifest takes by git from `repo`: in its dependencies, dev- and build-dependencies, its
/// workspace's and its targets' - each once.
pub fn git_dependencies(manifest: &str, repo: &RepoName) -> Result<Vec<GitDependency>, String> {
    let table: toml::Table = manifest.parse().map_err(|e| format!("not valid TOML: {e}"))?;
    let mut tables: Vec<&toml::Table> = vec![&table];
    if let Some(w) = table.get("workspace").and_then(toml::Value::as_table) {
        tables.push(w);
    }
    if let Some(targets) = table.get("target").and_then(toml::Value::as_table) {
        tables.extend(targets.values().filter_map(toml::Value::as_table));
    }
    let mut out = Vec::new();
    for t in tables {
        for kind in ["dependencies", "dev-dependencies", "build-dependencies"] {
            let Some(deps) = t.get(kind).and_then(toml::Value::as_table) else { continue };
            for (name, dep) in deps {
                let Some(url) = dep.get("git").and_then(toml::Value::as_str) else { continue };
                if !names_repo(url, repo) {
                    continue;
                }
                let package = dep.get("package").and_then(toml::Value::as_str).unwrap_or(name);
                out.push(GitDependency { url: url.to_string(), package: package.to_string() });
            }
        }
    }
    out.sort();
    out.dedup();
    Ok(out)
}

/// One package a config patches to a local folder.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Patched {
    /// The source URL the `[patch."URL"]` table names.
    pub url: String,
    /// The package.
    pub package: String,
    /// The folder it is taken from (`path`); `None` when the entry is not a path (a git branch, say).
    pub path: Option<String>,
}

/// What a Cargo config patches of `repo`: each package of each `[patch."URL"]` table whose URL is the repository.
pub fn patched(config: &str, repo: &RepoName) -> Result<Vec<Patched>, String> {
    let table: toml::Table = config.parse().map_err(|e| format!("not valid TOML: {e}"))?;
    let Some(patch) = table.get("patch").and_then(toml::Value::as_table) else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for (url, packages) in patch.iter().filter(|(url, _)| names_repo(url, repo)) {
        for (package, entry) in packages.as_table().into_iter().flatten() {
            out.push(Patched {
                url: url.clone(),
                package: package.clone(),
                path: entry.get("path").and_then(toml::Value::as_str).map(str::to_string),
            });
        }
    }
    Ok(out)
}

/// A checkout that builds against a local folder of a source: where, and what its config patches.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Override {
    /// The checkout's folder.
    pub checkout: String,
    /// The packages its config patches.
    pub patched: Vec<Patched>,
    /// Whether rhizoid wrote it (its marked part is there): `use-tag` takes out only what rhizoid wrote.
    pub by_rhizoid: bool,
}

impl Override {
    /// How the report says it: the config, each package and the folder it is taken from, and what takes it out.
    pub fn describe(&self, source: &RepoName) -> String {
        let packages: Vec<String> = self
            .patched
            .iter()
            .map(|p| format!("{} -> {}", p.package, p.path.as_deref().unwrap_or("(not a path)")))
            .collect();
        let out = if self.by_rhizoid {
            format!("`rhizoid use-tag {source} --repo {}` takes it out", self.checkout)
        } else {
            "written by hand, not by rhizoid: taken out by hand".to_string()
        };
        format!("{}/{CONFIG} patches {source}: {}; {out}", self.checkout, packages.join(", "))
    }
}

/// The first checkout of `follower` whose Cargo config patches `source`, if one does. A config that is not valid
/// TOML patches nothing: Cargo refuses to build in that checkout at all.
pub fn override_of(
    repos: &dyn crate::Repos,
    follower: &RepoName,
    source: &RepoName,
) -> Result<Option<Override>, crate::RepoError> {
    for (checkout, config) in repos.local_configs(follower)? {
        let Ok(patched) = patched(&config, source) else { continue };
        if !patched.is_empty() {
            let by_rhizoid = config.lines().any(|l| l.trim_end_matches('\r') == markers(source).0);
            return Ok(Some(Override { checkout, patched, by_rhizoid }));
        }
    }
    Ok(None)
}

/// The marked part's first and last lines for `repo`: what rhizoid wrote, and all it takes out.
fn markers(repo: &RepoName) -> (String, String) {
    (
        format!(
            "# rhizoid:begin use-worktree {repo} - local, never committed; `rhizoid use-tag {repo}` takes it out"
        ),
        format!("# rhizoid:end use-worktree {repo}"),
    )
}

/// The marked part that patches each URL's packages to their folders.
pub fn part(repo: &RepoName, patches: &[(String, Vec<(String, String)>)]) -> String {
    let (begin, end) = markers(repo);
    let mut out = format!("{begin}\n");
    for (url, packages) in patches {
        out.push_str(&format!("[patch.{}]\n", toml::Value::String(url.clone())));
        for (package, path) in packages {
            out.push_str(&format!(
                "{} = {{ path = {} }}\n",
                toml::Value::String(package.clone()),
                toml::Value::String(path.clone())
            ));
        }
    }
    out.push_str(&end);
    out.push('\n');
    out
}

/// `text` without `repo`'s marked part, and whether it had one; a part with no end line is refused, so nothing after
/// it is ever taken out with it.
pub fn without_part(text: &str, repo: &RepoName) -> Result<(String, bool), String> {
    let (begin, end) = markers(repo);
    let mut out = String::new();
    let mut inside = false;
    let mut found = false;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\r', '\n']);
        if !inside && bare == begin {
            inside = true;
            found = true;
        } else if inside && bare == end {
            inside = false;
        } else if !inside {
            out.push_str(line);
        }
    }
    if inside {
        return Err(format!(
            "the part rhizoid wrote for {repo} has no end line ({end}): mend it by hand"
        ));
    }
    Ok((out, found))
}

/// `text` with `repo`'s marked part replaced by `part`, or added at its end.
pub fn with_part(text: &str, repo: &RepoName, part: &str) -> Result<String, String> {
    let (mut out, _) = without_part(text, repo)?;
    if !out.is_empty() && !out.ends_with('\n') {
        out.push('\n');
    }
    out.push_str(part);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn repo() -> RepoName {
        RepoName::try_from("Acme/Lib".to_string()).unwrap()
    }

    #[test]
    fn a_github_url_names_its_repository_however_it_is_written() {
        for yes in [
            "https://github.com/acme/lib",
            "https://github.com/acme/lib.git",
            "https://github.com/Acme/Lib/",
            "ssh://git@github.com/acme/lib.git",
            "git@github.com:acme/lib",
        ] {
            assert!(names_repo(yes, &repo()), "{yes}");
        }
        for no in ["https://github.com/acme/lib2", "https://example.org/acme/lib", "acme/lib"] {
            assert!(!names_repo(no, &repo()), "{no}");
        }
    }

    #[test]
    fn git_dependencies_are_found_in_every_dependency_table_once() {
        let manifest = "[dependencies]\na = { git = \"https://github.com/acme/lib\", tag = \"x\" }\n\
             b = { git = \"https://github.com/other/b\" }\nc = \"1\"\n\
             [dev-dependencies]\nren = { git = \"https://github.com/acme/lib.git\", package = \"d\" }\n\
             [workspace.dependencies]\na = { git = \"https://github.com/acme/lib\", tag = \"x\" }\n\
             [target.'cfg(unix)'.build-dependencies]\ne = { git = \"git@github.com:acme/lib\" }\n";
        let mut got: Vec<String> =
            git_dependencies(manifest, &repo()).unwrap().into_iter().map(|d| d.package).collect();
        got.sort();
        assert_eq!(got, ["a", "d", "e"]);
    }

    #[test]
    fn the_part_is_valid_toml_that_patched_reads_back_and_takes_out_whole() {
        let p = part(
            &repo(),
            &[(
                "https://github.com/acme/lib".to_string(),
                vec![("greet".to_string(), "/w/a \"q\"/crates/greet".to_string())],
            )],
        );
        let text = with_part("[build]\njobs = 2", &repo(), &p).unwrap();
        let got = patched(&text, &repo()).unwrap();
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].package, "greet");
        assert_eq!(got[0].path.as_deref(), Some("/w/a \"q\"/crates/greet"));
        assert_eq!(with_part(&text, &repo(), &p).unwrap(), text, "written again: the same");
        let out = |t: &str| without_part(t, &repo()).unwrap();
        assert_eq!(out(&text), ("[build]\njobs = 2\n".to_string(), true));
        assert_eq!(out("[build]\n"), ("[build]\n".to_string(), false));
        assert_eq!(out(&text.replace('\n', "\r\n")), ("[build]\r\njobs = 2\r\n".to_string(), true));
    }

    #[test]
    fn a_part_with_no_end_line_takes_nothing_after_it() {
        let p = part(&repo(), &[]);
        let begin = p.lines().next().unwrap();
        let broken = format!("{begin}\n[build]\njobs = 2\n");
        assert!(without_part(&broken, &repo()).unwrap_err().contains("no end line"));
        assert!(with_part(&broken, &repo(), &p).is_err());
    }
}
