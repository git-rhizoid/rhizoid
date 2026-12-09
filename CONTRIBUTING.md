# Contributing

## PR titles: Conventional Commits

PR titles are checked by `land`, which refuses one that is not [Conventional Commits](https://www.conventionalcommits.org/):
`type(scope): subject`, lowercase, imperative mood. `release-plz` reads the squash-merged commit
(the PR title) to decide the next version and write the changelog entry, so the type you pick has
a real effect - the same mapping as [argenv](https://github.com/argenv-opencommons/argenv):

| Type | Use for | Version bump |
|---|---|---|
| `feat` | New functionality | minor |
| `fix` | A bug fix | patch |
| `perf` | A performance improvement with no behavior change | patch |
| `refactor` | Internal reshaping, no functional or behavior change | patch, no changelog entry |
| `docs` | Documentation only | patch, no changelog entry |
| `style` | Formatting only, no code meaning change | no bump |
| `test` | Test-only changes | no bump |
| `build` | Build system or dependency changes | no bump |
| `ci` | Workflow changes | no bump |
| `chore` | Housekeeping | no bump |

A breaking change adds `!` after the type/scope (`feat!: ...`) or a `BREAKING CHANGE:` footer, and
bumps major.

Scope is optional, from no fixed list.

## Changelog wording

release-plz writes `crates/rhizoid-cli/CHANGELOG.md` from the squash-merged PR titles, in its own
built-in form - no template, no footer: the PR title is the changelog line, so word it as one.

## Workflow

See [`AGENTS.md`](AGENTS.md) for setup and the day-to-day conventions (test layout, MSRV,
lint/doc requirements). In short: `cargo fmt` and `cargo clippy --all-targets` clean, tests added
under `tests/` per concern, and a properly typed PR title - everything else is what CI checks.
