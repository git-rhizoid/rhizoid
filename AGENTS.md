# AGENTS.md - how to work in rhizoid

**Owner**: `git-rhizoid-builder` - the role that keeps this repository, whichever session holds it (signing as `git-rhizoid-builder.RUN`); another session sends it the change - a message, or an upstream item naming git-rhizoid/rhizoid - and does not land here itself. The design log and the backlog are in [`git-rhizoid.github.io`](https://github.com/git-rhizoid/git-rhizoid.github.io) (`rank` is the order: since 2026-11-23, assemble, status over integration edges, send-back, pins in one place, then follow and cuttings).

Fork, own, and sync git dependencies instead of relying on a package manager - see the README for
what that means and [`git-rhizoid/git-rhizoid.github.io`](https://github.com/git-rhizoid/git-rhizoid.github.io)
for the design log. Scaffolded from [grenudi/rustnix](https://github.com/grenudi/rustnix): a Nix +
direnv devenv (isolated VSCodium, pinned toolchain - see `README.md`) plus CI, release automation,
and a test convention, all wired up from the first commit.

## Setup (once per session)
```
./init_devenv.sh   # trusts .envrc and loads the Nix devshell; see README.md
cargo test --workspace --all-features
```

## Conventions
1. **Conventional Commits on the PR title**, not necessarily every commit inside it - `land` refuses
   a title that is not one, and `release-plz` reads the squash-merged result to decide the version bump and
   changelog entry. See `CONTRIBUTING.md` for the exact type/scope format.
2. **One test file per concern** under `tests/`, not one large `tests.rs` - see
   [argenv](https://github.com/argenv-opencommons/argenv)'s `crates/argenv/tests/*.rs` for the
   pattern this follows.
3. **`cargo fmt` and `cargo clippy --all-targets -- -D warnings` must both be clean** before a PR -
   the checks are declared once, in the Makefile's `land-check`, which land's local route and CI
   both run (`make land-check` locally first); `--all-targets` means a lint firing only in a test or
   example still counts.
4. **`cargo doc` must build with no warnings** (`RUSTDOCFLAGS=-D warnings`) - undocumented public
   items are a CI failure, not a style nit.
5. **MSRV is 1.75.0** (`Cargo.toml`'s `rust-version`, `clippy.toml`'s `msrv`, and
   `bin/install-msrv.sh`, which `make land-check` builds the workspace with, all need to move
   together if this ever changes). If you ever do want a real MSRV bump, do it by hand in all three
   places, deliberately.
6. **Never edit a `CHANGELOG.md` by hand** - `release-plz` writes `crates/rhizoid-cli/CHANGELOG.md`
   (with rhizoid-core's changes in it) from the squash-merged PR titles, in its own built-in form:
   no template (argenv's decision 2026-12-08-changelog-without-a-template). The PR title is the
   changelog line, so word it as one.

## Releases
Every push to `main` updates one open release PR (version bump + changelog). Merging it cuts the
release: a git tag `vX.Y.Z` and a GitHub Release, nothing on crates.io (`release-plz.toml` has
`publish = false` and `git_only = true`; install with `cargo install --git ... --tag vX.Y.Z rhizoid-cli`).
A `publish = false` in a crate's `Cargo.toml` would make release-plz skip it ("nothing to release"):
found when rhizoid status landed. Nothing else triggers a release - no manual tagging.
## Why it's built this way
This template exists so a new project's *process* (CI, releases, test layout) doesn't need to be
re-derived by hand each time, the same way `rustnix`'s Nix devenv already saves you from re-deriving
the IDE setup. The specific choices (release-plz over release-please, PR-title linting over
per-commit linting, `tests/` layout) mirror what's already proven out in
[argenv](https://github.com/argenv-opencommons/argenv), not invented fresh here.
