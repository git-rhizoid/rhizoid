# rhizoid

Fork, own, and sync git dependencies instead of relying on a package manager. Each dependency
becomes a real, independently-owned GitHub fork (a **rhizoid-cutting**, or **rhizcut** for short) -
pinned, patchable without waiting on an upstream PR, and able to send clean patches back upstream
when you want to. See [`git-rhizoid/git-rhizoid.github.io`](https://github.com/git-rhizoid/git-rhizoid.github.io)
for the design log and current status.

**Status: `rhizoid status`, `assemble`, `send-back`, `bump`, `follow` and the cutting verbs work** - status is the first step of the follow tool for every edge a
repository has (a slice, a tool pin, a fork, an integration); assemble merges a named list of branches onto a base into
a tag, in any repository; send-back drafts the next series version of a branch for its upstream; bump lists every pin in one place and bumps
tool pins on branches; follow lays a slice (docs/slice.md); `add`, `import`, `update`, `refresh` and `remove`
take and keep cuttings, recorded in the graph. The rest of the repo is
the devenv and CI/release scaffolding (from [rustnix](https://github.com/grenudi/rustnix)).

## rhizoid check

```
rhizoid check [--graph FILE] [--json]
```

Whether this rhizoid can read a graph file: every edge parsed and checked as status and bump read it (`moved_by`,
`[[pins]]`, `[bump]` included), with no clones and no network. It ends 0 and prints `readable=yes` and how many edges
of each kind the graph holds; it ends 2 when this version cannot read it, naming a field it does not know. Unknown
fields are refused, never ignored: an old rhizoid that skipped one could move a pin it does not own. A follower's CI
runs it with the rhizoid version its host pins (`lab.toml`), so a graph never lands ahead of the host.

### The edges, for another program

`rhizoid check --json` prints every edge the graph states, so a program that wants to know who follows what never
reads `rhizoid.graph.toml` itself, whose form is rhizoid's. It takes the graph alone - no clone, no network - so it
says where a pin is written and what moves it, never what the pin holds today (that is `status --json`). A graph it
cannot read ends 2 with nothing on stdout.

```
$ rhizoid check --graph rhizoid.graph.toml --json
{
  "$schema": "https://raw.githubusercontent.com/git-rhizoid/rhizoid/vX.Y.Z/schema/rhizoid.edges.schema.json",
  "rhizoid": "X.Y.Z",
  "edges": [
    {
      "kind": "tool",
      "name": "lpoco",
      "source": "linux-phone-oco/lab-tools",
      "followers": ["grenudi/lab-machine"],
      "pin": { "file": "lab.toml", "key": "tools.lpoco" },
      "moved_by": "rhizoid-bump",
      "tag_prefix": "lpoco-v",
      "also": [],
      "copies": [],
      "sha256": []
    }
  ]
}
```

The output's schema is [`schema/rhizoid.edges.schema.json`](schema/rhizoid.edges.schema.json), generated from the
types that print it and named in `$schema` at the release's tag. `kind` is the graph's table: `slice`, `layer`,
`tool`, `fork`, `integration`, `pins`, `reference`. Every edge has `kind`, `name` and `followers`, and by its kind:

| kind | `name` | `source` | `followers` | `pin` | `moved_by` |
|---|---|---|---|---|---|
| `slice` | its source | the source | the followers | `file` | yes |
| `layer` | its marker | `owner` (what a follower does pin is in its pin file) | the followers | `file` | - |
| `tool` | its name | the source | the followers | `file`, and `key` or `line` | yes |
| `fork` | the fork | `upstream` | the fork | - | - |
| `integration` | the repository | `releases`, when given | the repository | - | - |
| `pins` | the table | - | the repository | `file` | - |
| `reference` | its name | `url` | the clone's repository | - | - |

The other fields are the graph's, under its names (`rev_key`, `copies`, `sha256`, ...). A field left to its default is
printed with the default (a cutting that names no patch branch says `rhizoid/patch`); an optional one not given is left
out, `gate`, `listed_in` and `scheme` among them; `also`, `copies`, `sha256`, `topics` and `unpinned` are always there.
`pin.key` is a TOML dotted key (a part that is not bare is quoted), `pin.line` the whole line with `{version}` in it.
A `name` is not unique (two followers' tables of pins may both be `tools`), so key on the followers too. A tool's
`moved_by` job moves only the followers on its `listed_in` list, when it has one; which they are is not in the graph.

A later release may add fields and kinds, so a reader skips what it does not know, and validates an output only against
the schema that output's `$schema` names. Renaming or removing a field or kind is a breaking change, said as such in
the changelog.

## rhizoid status

```
rhizoid status [--graph FILE] [--root DIR] [--fetch] [--json]
```

One read-only report over the edges a graph file names (`examples/linux-phone-oco.graph.toml` is one): which
repositories follow which source, and what a source's tags look like. Each follower's own pin files, read at
`origin/main` of its clone under `--root` (`~/Projects`), say the rest. Every check is `current`, `behind`,
`moved-by-hand`, `local-only` (see `branch-origin` and `tag-origin` below), `held` (a tag held back as a candidate, see assemble; never drift) or `patched-to-worktree` (a tool pin whose follower builds against a worktree: see use-worktree), and
how; it ends 0 when nothing is drift, 1 when something is, 2 when a clone or remote could not be
read. `tests/agree-with-graph-drift.sh` runs it against the shell it replaces, `graph-drift.sh` of
`linux-phone-oco/docs`, on the real graph and compares them edge by edge.

It reads the clones as they are, and asks remotes only for their refs (`git ls-remote`: no objects - a fork's
upstream, an integration's `origin` and `releases`) (`--fetch` first fetches each clone's branches from `origin`, pruning the ones `origin`
no longer has, then its tags without pruning and never forced, so a tag made locally stays, and a tag `origin` moved that the clone holds as it was is kept and becomes a `tag-origin` finding while the rest of the fetch and the report go on; `--fetch` needs git 2.41 or newer, for `fetch --porcelain`), and pin files as TOML, not as lines. Where it answers differently from the shell on purpose: a file named in `own` that neither side has is
`behind` (a typo), a pin that names a release its source never made is `behind`, a fork ahead of its upstream is
`moved-by-hand` and not behind, a pin file that is not what it should be stops the report. A cutting is a `[[fork]]` edge
of the graph (see the cutting verbs below); rhizoid.toml, its manifest and `init` are gone (decision
2026-11-23-cuttings-live-in-the-graph).

**A slice follower's own files are read as declared** (idealkb decision 2026-11-23-own-files-read-as-declared).
The follower's pin file names them in a list and says why each is kept in a table; the `[[slice]]` edge gives both
names (`own_key`, default `own`; `why_key`, default `why`). An own file that differs from the source's at the pin is
`current` when `[why]` gives it a reason, printed with it (and a release since the pin that changed it, as follow says); `moved-by-hand` when the reason is `upstream:ITEM` (on its
way up, carried when the follower's upstream items name it) or when there is none - the reason is required. An own
file that holds the source's marked part (`part_file`) reads the same way: `follow` leaves an own file whole, its
part too, so a part that differs or is missing in a file with a reason is the follower's, declared. Status says
what `follow` would do: follow reads own as follow.sh does, from a one-line `own = [...]`, and a part file it does
not read as own is `behind` (follow again lays its part), whatever its reason.

**An integration edge** (`[[integration]]`) reads one repository whose branches `rhizoid assemble` merges into
tags, against what the graph gives it - every name is the graph's, none is rhizoid's:

```toml
[[integration]]
repo = "acme/app"
release_prefix = "v"                     # release tags: this, then a digit (v1.4, v1.5-rc2); always in the scheme
releases = "acme/upstream"               # where releases come from: its tags, read with git ls-remote (no objects)
topics = ["feature/ITEM", "fix/ITEM/BASE"]   # the branches lists merge; BASE says what one is based on
assembled = "candidate/LIST/N"           # the shape of the tags assemble makes here
scheme = { branches = ["main", "feature/ITEM", "fix/ITEM/BASE"], tags = ["candidate/LIST/N"] }
```

A pattern is `/`-separated parts, each a literal with a CAPITAL placeholder at its end (`N`: digits; any other: one
part's text). [`examples/kernel.graph.toml`](examples/kernel.graph.toml) is linux-phone-oco's kernel clone as one
example. Each check runs only when the edge gives what it needs:

| check | needs | current | otherwise |
|---|---|---|---|
| `name-scheme` | `scheme` | every local branch and tag fits it | `moved-by-hand`: one finding for the branches outside it and one for the tags, the first ten named and the rest counted |
| `topic-base` | `topics`, and `releases` for the newest | a topic is on the newest release of `releases` (a stable point release counts, a release candidate does not), or on the BASE its name says | `behind` (the release it is on; the newest may not be in the clone yet), `moved-by-hand` (off its BASE); `not-known-yet` when no `releases` is named |
| `branch-origin` | `topics`, or an assembled tag | every local topic branch, and every branch the newest tags' lists name, is `origin`'s, asked of `origin` itself (`git ls-remote`), so a clone that tracks only some branches still gets an answer | `behind`: assemble would take the stale local one (or `origin`'s commit is not fetched yet); `local-only`: a branch a newest tag's list names that `origin` lacks, with the `git push` that shares it; `moved-by-hand`: commits `origin` lacks, diverged, a listed branch `origin` holds at another commit or no longer has; `not-known-yet` when `origin` cannot be asked |
| `tag-origin` | an assembled tag; `--fetch` for the rest | each newest assembled tag (and its base, when that is a tag other than a release) is on `origin` as the same tag object; with `--fetch`, every tag the clone holds is `origin`'s, where `origin` has it: git refuses to clobber a tag `origin` moved, and rhizoid never forces it - local tags are kept on purpose (assembled `int/` tags are made here) | `local-only`: `origin` lacks it, with the `git push` that shares it; `moved-by-hand`: the tag, its object here and `origin`'s; nothing changes, move one of them on purpose; `not-known-yet` when `origin` cannot be asked |
| `recipe` | - | the newest tag of each assembled list and base: its recipe, read back from its message, names every branch where it is now; a known-good entry's branch may be past its tested commit, but still holds it | `behind`: a trying branch moved, a known-good one lost its tested commit, a branch is gone, or an older tag took a known-good branch past its test, so assemble again; `moved-by-hand`: a tag of the `assembled` shape with no recipe (made by hand) |
| `worktree-tag` | - | each worktree assemble locked has its tag's tree and no change | `moved-by-hand`: a different tree, a change, or a tag that was never made; `behind`: an unlocked worktree in a `rhizoid` home, left at a conflict |

**A reference** (`[[reference]]`, decision 2026-11-23-reference-edge) is a source kept as it was at a build - a vendor
kernel, busybox, an AOSP piece - under a local tag in a clone, checked by its exact commit. `reference` is `current`
when the tag peels to `commit`, `behind` when it is missing (printing the fetch that makes it), `moved-by-hand` for any
other commit. `status --fetch` makes a missing tag from `url` and `ref` (`depth` when given: the clone then becomes partly
shallow) only when what they give is `commit`, and never moves an existing tag; it fetches over https, ssh, git or a
local path only, and no submodule. `ref` and `tag` are plain ref names (never a refspec), `commit` a whole lowercase
sha. It is no pin and no fork: bump, update and send-back never read it; assemble refuses a list whose base or entry
is a reference tag (of the graph `--graph` names, or `rhizoid.graph.toml` here when there is one); name-scheme accepts the reference tags
the graph names.

```toml
[[reference]]
repo = "acme/linux"                         # the clone it lives in
name = "android-walleye"
url = "https://android.googlesource.com/kernel/msm"
ref = "android-msm-wahoo-4.4"               # the upstream tag or branch at the build
commit = "0123...89ab"                       # the exact sha: the check
tag = "reference/android-walleye/BUILD"      # the local tag
why = "the kernel the phone shipped with"
depth = 1                                    # optional
```

**A table of pins** (`[[pins]]`) is covered whole (decision 2026-11-23-every-pin-one-pushed-mover (3)): every key of a
follower's TOML table is a `[[tool]]` edge's (its `key` at or under the table, in that file, for that follower) or
named `unpinned` with why it is not pinned (a `line` tool covers no key: name it unpinned); `pin-coverage` is `moved-by-hand` for a key that is neither (a pin no
mover moves), for an unpinned key the table no longer has and for one an edge covers, every problem in one line. An unpinned key with no why is refused when the graph
is read.

```toml
[[pins]]
follower = "acme/lab"
file = "lab.toml"
table = "tools"                            # the table's dotted path
git_only = false                           # true: only entries with a `git` source count (a Cargo.toml's dependencies)
unpinned = { land = "pins a git rev", oco-work = "not known yet: no repository to pin it to" }
```

A fork and its upstream stay a `[[fork]]` edge. What the clone cannot say (no release tag in it, a topic with no
release under it, a worktree folder that cannot be read) is `not-known-yet`, which is not drift. Worktrees are read
with `git worktree list -z` (git 2.36 or later), and only the ones assemble locked are read for changes, without
taking a lock.

## rhizoid assemble

```
rhizoid assemble LIST --lists FILE [--repo DIR] [--worktree DIR] [--reproduces COMMIT] [--graph FILE] [--fetch] [--push] [--json]
rhizoid assemble --done TAG [--repo DIR] [--force]
```

Merges a named list of branches, in order, onto a base in a fresh worktree, and tags the result - in any
repository (`--repo`, else here). The list file (`--lists`, or `RHIZOID_LISTS`; there is no default) is rhizoid's
format, and each user keeps its own: every name in it is the file's.

```toml
name = "app"                        # optional: {name} in the tag (`device` is read as name, from files written before)
tag = "candidate/{list}/{n}"        # optional: {name}, {list}, {base} and one {n}; default int/{name}/{list}/{base}/{n}
                                    #   (int/{list}/{base}/{n} without a name)
branches = ["feature/ITEM", "fix/ITEM/BASE"]   # optional: the branches a list may name; with none, any branch

[lists.release]                     # named lists: one tag each
base = "v1.4"                       # a tag, or a commit

[[lists.release.entries]]           # merged in this order
branch = "feature/login"
for = "the new login"               # what it is for
state = "known-good"                # known-good (with test_run and tested_commit) or trying
test_run = "ci-2026-11-20"
tested_commit = "29d92793b"         # a commit's sha (or a prefix of one): never HEAD, a branch or a tag, which move
```

A list with `entries = []` is its base alone: the tag points at the base's commit and its recipe names no entry. A
list without the `entries` key is refused.

[`examples/kernel-topics.toml`](examples/kernel-topics.toml) is linux-phone-oco's kernel lists as one example. A
branch is the local one, else `origin`'s (`entry.N.source=local|origin`); a local branch wins even when `origin`'s has
moved on, and `rhizoid status` flags it (`branch-origin`). The name, the list name and the base must each fit in one
part of a tag name; anything else in the file is refused before anything is made.

**Which commit goes in**: a `trying` entry its branch's tip; a `known-good` entry its `tested_commit`, whatever the
branch has added since - a tag holds what was tested. The branch must still hold that commit (it is the tip or an
ancestor of it); else nothing is assembled, and the refusal names the entry, the commit and the tip. This is said of
each entry's own merge: another entry stacked on a later commit of the same branch brings that in with it, and a
`tested_commit` the base already holds merges nothing (`already-in`).

**What it does**, in order: reads the base, every branch, each known-good entry's tested commit (resolved, as a sha,
to its full sha) and the `--reproduces` commit, and stops if one is missing. When the base and every entry (its
commit to merge, what it is for, its state) equal an existing tag's recipe, that tag is the result: it prints it with
`unchanged=yes`, makes no tag, and reuses the tag's worktree if one is left (`--worktree` is then refused: it asks for
a fresh one). Otherwise it numbers the tag one past the highest of its shape, makes a fresh worktree detached at the
base in `${AGENT_WORKTREES:-~/.local/share/agent-worktrees}/REPO/rhizoid/` (REPO is the main clone's folder name; the
tag with `-` for `/`, or `--worktree`, which must be inside that folder - anywhere else is refused), turns on the
clone's shared rerere memory (`rerere.enabled` in its config: a person's resolution is recorded too), and merges each
entry's commit with `git merge --no-ff`, rerere replaying what it knows. How each entry went in is `entry.N.merged`: `merged`,
`rerere-resolved` (its conflict replayed from a recorded resolution) or `already-in` (the base or an earlier entry held
it; nothing merged). Any other conflict stops the run: it names the entry and the earlier entries that changed the
same paths, and leaves the worktree mid-merge and unlocked. Resolve it there and commit, and rerere remembers the
resolution, so the next run gets through; then `git worktree remove` it. When every entry is merged, it writes an
annotated tag whose message carries the recipe (the base and its sha, every entry with its sha), and locks the
worktree (`git worktree lock --reason`), so several stay alive until each is ended. `--reproduces COMMIT` then compares
the tag's tree with the commit's and says `equal`, or lists the paths that differ. `--fetch` first fetches every
remote, pruning branches they no longer have (never tags: an assembled tag is made locally).

**Sharing it** - `--push`: a list is only as shared as what it names, so after the tag (also when the list is unchanged and
the tag already exists) it pushes to the clone's `origin` the tag, each entry's branch and, when the base is the fork's own tag or
branch, the base (a base given as a sha travels with the tag, whose history holds it; a release tag - the clone's edge's
`release_prefix`, else `v`, then a digit - is upstream's and is not pushed: who assembles fetches it from there). Create-only: a ref `origin`
already holds at the same object is `held`; one it holds at any other object, ahead or behind, is never moved
(`refused`, `push.finding` naming both shas), and then nothing at all is pushed (`not-pushed`), so `origin` never has a
tag without the branches it names. A branch the clone knows only as `origin`'s and `origin` has since deleted is refused,
not made again. The push is one `git push --atomic`. The report adds, per ref, `push.N.ref`, `push.N.sha`, `push.N`
(`pushed`, `held`, `refused` or `not-pushed`) and `push.N.origin` when `origin` holds another, then `push=done` or
`push=refused`, which ends 1. Nothing is pushed after a conflict or a `--reproduces` that differs; when `origin` cannot
be asked or the push fails, the report is printed and it ends 2.

**Worktrees end** with `rhizoid assemble --done TAG`: it removes the worktree assemble locked for TAG, refused when the
worktree has changes (or cannot be read) unless `--force`. The tag stays. A large tree is gigabytes checked out, so end
one as soon as what was built from it is built.

**A candidate is held back** - a tag being tried, not to be shared until it passed. `--hold --why TEXT` holds the tag
this run results in from the moment it is made; `--hold --tag TAG --why TEXT` holds one already there. A held tag is
`held` in `rhizoid status` (since when and why; never drift, and so is a branch only it names, also while ahead of
`origin`'s), and `--push` refuses it, pushing nothing of its list - and so it refuses whatever would take the held
tag's content out with it: a ref whose history holds its commit, or a tag of the same tree (a held tag that is its base
alone holds nothing of its own). A hold that cannot be made (no reason, or `origin` already has a tag of the name the
run would make) makes no tag. When it passed, `--release TAG [--why TEXT]` lets it go - the next `--push` shares it, and
status and the report keep since when it was held, when it was let go and why (`held.since`, `held.why`,
`held.released`, `held.released_why`). When it did not, `--drop TAG` removes its worktree, its tag and its hold, so the
number is free again (`--force` for a worktree with changes). A tag `origin` already has as that object cannot be held,
and a held tag that is on `origin` all the same, or whose name `origin` has another tag of, is `moved-by-hand`. These
verbs take none of an assembling run's arguments.

```
rhizoid assemble --hold --tag TAG --why TEXT [--repo DIR]
rhizoid assemble --release TAG [--why TEXT] [--repo DIR]
rhizoid assemble --drop TAG [--force] [--repo DIR]
```

The hold is a ref of the clone, `refs/rhizoid/hold/TAG`: a commit saying why (its date says since when), naming the tag
object it holds. It is never pushed by rhizoid, so it holds only in the clone it was set in, and a `git push` of the tag
by hand is not stopped (status says it). A tag deleted by hand takes no hold to the next tag of its name; the next
`rhizoid assemble` removes the ref left behind. (The `held` of a `--push` report is another thing: `origin` already
holds that ref.)

**Its report** is `key=value` lines, or the same as JSON with `--json`; a field added later is a new key:

```
name=app
list=release
base=v1.4
base_sha=...
n=1
entry.1.branch=feature/login
entry.1.sha=...                     (the commit merged; known-good: the tested commit)
entry.1.source=local
entry.1.for=the new login
entry.1.state=known-good
entry.1.test_run=ci-2026-11-20
entry.1.tested_commit=29d92793b...  (the full sha)
entry.1.merged=merged
feature.login=...                   (one per entry: its branch with . for /, = the commit merged)
tested=...                          (the known-good entries' tested commits, space-separated)
worktree=/home/you/.local/share/agent-worktrees/app/rhizoid/candidate-release-1
tag=candidate/release/1
tag_sha=...
commit=...
```

`unchanged=yes` when an existing tag was the result. At a conflict: `conflict.entry`, `conflict.with`
(space-separated) and `conflict.path.N`, and no tag. With `--reproduces`: `reproduces.commit`,
`reproduces=equal|differs` and `reproduces.path.N`. `--done` prints `done=TAG` and `removed=PATH`. It ends 0 when tagged
(or unchanged) and equal, 1 at a conflict or a difference, 2 when it could not run. rhizoid knows nothing of its
users' records: a caller reads the report (`base_sha`, `tag`, `tag_sha`, the per-branch lines and `tested` are what a
test-run record takes) and keeps its own record checks.

## rhizoid send-back

```
rhizoid send-back BRANCH --onto REF --out DIR [--config FILE] [--tested SHA] [--fork ID] [--repo DIR] [--json]
```

Drafts the next series version of a branch for its upstream, in any repository. It never signs, re-authors, sends
or pushes, and claims nothing in the cover letter: the author reads the draft, signs and sends.

**Versions and drafts.** A version exists once it is sent. Numbering counts only the versions sent - the tags
`{branch}/v{n}` - and a draft is one past them. A draft has its own tag (`{branch}/vN-draft`) and send branch
(`send/{leaf}/vN`); running it again for the same N, after a fix, replaces that tag, that branch and that draft's files in
`--out` (`replaced=yes`), because none of them was ever pushed. The new draft is cut beside the earlier one and
swapped in only when ready, so a re-run that fails leaves the earlier draft as it was; only the draft's own files
(SEND-NOTES and its `vN-*.patch`) are replaced, and a send branch someone worked on, a tag rhizoid did not make or a
worktree in use is refused, never replaced. **The one manual step**: once the author has
sent version N from his signed branch, he marks it sent:

```
git tag topic/ITEM/vN <signed tip>
```

and the next draft is vN+1, its range-diff against vN.

**What it does**, in order: reads the branch (local, else `origin`'s), the target (`--onto`, any ref of the tree the
series is for: a maintainer's `for-next`, a `next-YYYYMMDD` tag), the tested commit (`--tested`, a commit's sha, printed
in full; never HEAD or a branch), and refuses an `--out` folder that is neither empty nor this same draft's. It
refuses, before writing anything, when the clone's history cannot hold what the draft needs - where the branch and the
target meet, the version last sent - naming what is missing and how to get it (a shallow clone: `git fetch
--deepen=N` or `--shallow-since=DATE`, or fetching the ref): a draft never carries a wrong base-commit. It rebases the
branch onto the target in a fresh worktree on the send branch, authorship kept, nothing signed, no other branch moved
(`--no-update-refs`), merges flattened. A conflict stops it: it names the commit it could not replay and the paths, and
keeps nothing; a branch the target already holds is nothing to send, and commits the target already has are counted
(`dropped=N`). Then `git format-patch --cover-letter -vN --base` cuts the series into `--out`, with `--range-diff`
against the version last sent, and under the cover letter's blurb a changelog skeleton (`Changes since vN-1:`) and the
testing line - a marked blank (`Testing: <to fill>`, or the config's), never filled from commit messages. The
configured checks run in order in the rebased tree, then the recipients command (its stdout lines are the recipients;
a failing one fails the run). A person's `format.*` config (signature, to, cc, headers, from, suffix, notes) does not
reach the series. `SEND-NOTES` beside the patches holds the draft, the base, the tested commit and every check's exit
code and output. When every counted check passes, the draft is tagged and its send branch kept; when one fails, the
series stays to be read, and nothing else. The worktree always goes, and a run that cannot finish keeps nothing.

**The config** (`--config`, or `RHIZOID_CONFIG`; none: the default names and no checks) is rhizoid's own file. Its
`[send]` section names everything ([`examples/kernel-send.toml`](examples/kernel-send.toml) is a Linux kernel tree's,
as one example, its draft's expected checkpatch findings reported and not counted):

```toml
[send]
branch = "send/{leaf}/v{n}"         # the send branch: {branch}, {leaf} (its last part), one {n}; the default
draft_tag = "{branch}/v{n}-draft"   # a draft's tag; the default
tag = "{branch}/v{n}"               # a version sent - the author tags it; drafts are numbered past it; the default
testing = "Testing: <to fill>"      # the cover letter's testing line, a marked blank; the default

[[send.check]]                      # in order; an exit but 0 fails the draft
name = "lint"
run = ["tools/lint", "--strict"]    # argv, never a shell; its exceptions are its own arguments
patches = true                      # append the patch files (the cover letter left out)

[[send.check]]
name = "lint-all"
run = ["tools/lint"]
patches = true
fails = false                       # its findings are reported in SEND-NOTES and count for nothing

[send.recipients]                   # each line it prints is a recipient
name = "owners"
run = ["tools/owners"]
patches = true
```

**Its report** is `key=value` lines, or the same as JSON with `--json`. `carried-in=ID/BRANCH` (with `--fork ID`),
`local-ref` (the branch) and `file` (the `--out` folder, as given) are an upstream item's fields as they are; a draft
prints no `version` - it is `draft=vN`, with `draft_tag` once made. Beside them `branch`, `branch_sha`, `base`,
`base_sha`, `tested`, `send_branch`, `replaced`, `patch.N`, `dropped`, `range_diff` (the version sent it is compared
with, or `none`), `check.N.name`, `check.N.exit` and `check.N.counts=no` for a reported-only check, `recipient.N`, and at
a conflict `conflict.commit`, `conflict.subject` and `conflict.path.N`. It ends 0 when the draft is tagged, 1 at a
conflict or a failed check, 2 when it could not run.

## rhizoid bump

```
rhizoid bump [now] [--graph FILE] [--root DIR] [--only REPO] [--fetch] [--push] [--pr] [--land] [--json]
```

Every pin of a graph in one place - each pin where its own reader reads it, listed here together: each `[[tool]]` and `[[slice]]` follower, the file and value that pins it, and the
newest release of its source, and `pin.N.moved_by`: the one job that moves it, named on its edge (`moved_by` on a `[[tool]]` or
`[[slice]]`, default `rhizoid-bump`; decision 2026-11-23-every-pin-one-pushed-mover). Without `now` it lists them and
changes nothing (it ends 1 when one is behind). With `now`, it moves only the pins naming `rhizoid-bump` - another
job's pin is listed and left, and its exit says only how its own pins stand. A tool pin whose tag name (its prefix and the release it pins) is
also written in the follower outside its pin file, its `also` files and the lines its `copies` declare (below) is
`refused`, each copy named (`pin.N.copies`, `FILE:LINE`): bump never moves one copy of several, and status says the same as `pin-copies`
(`moved-by-hand`; `current` when the pin file holds the only copy). A file the follower marks as a record in its own
`.gitattributes` - history that names a version, not config (`data/** rhizoid-records`) - is never a copy; the
attribute is read at the graph's revision (`git check-attr --source`, git 2.40 or newer; the clone's
`info/attributes` counts too, a global attributes file does not), so no list lives in rhizoid or the graph. Each tool pin of its own that is behind is bumped in its follower's clone: a branch `rhizoid/bump/TOOL-VERSION` from the
graph's revision, in a fresh worktree; only the pinned value edited, the rest of the file as it was, and the edit read
back before it is committed (a value that appears twice, or does not read back, is `refused`, left to a hand); the
tool's `gate`, when it has one, passed before the commit (`gated-out`: nothing committed - but with `--pr` or `--land` the failed bump is committed on
its branch, pushed and opened as a draft pull request carrying the gate's argv, exit and what it printed (all of it, or its
head and tail and how many lines were left out between when GitHub's body limit cuts),
never landed, so the follower's people see the one check that failed; a later run finds the branch and opens
nothing, and a newer release's pull request for the same pin closes the earlier one with a comment naming it,
`pin.N.replaced`; one it could not close ends the run 1 with `pin.N.replace_error`, and a branch pushed whose pull
request could not be opened (`pin.N.pr_error`) waits for a hand, as a later run says `branch-exists`); `--push` pushes the branch to
the follower's `origin`, `--pr` also opens its pull request (`gh pr create --fill`). A branch already there is
`branch-exists`. A slice pin of its own that is behind is moved through `follow` the same way: a branch
`rhizoid/bump/OWNER-REPO-VERSION`, the release laid into the fresh worktree as idealkb's follow.sh lays it (the pin moved
with it), the slice's `gate` passed, and every file follow laid committed, the commit naming each followed file it
changes or deletes (the list's, the `#! remove` ones and the pin) on a `Takes-out: PATH` line, as update-pins does and
`land`'s stale-tree guard reads it; a follower that changed a generic file
(follow's 3) is `refused` - left for a hand, as update-pins leaves it; so is a release whose list (or `#! remove = FILE` line: follow
deletes that file) names a path outside the follower, one whose pin file is not the graph's, and a gate that changed more than follow laid. The
follower's own checkout is never touched, and the worktree always goes. The commit is the pin and the files the tool names in `also`: a gate that changes any other
file is refused (`refused`, with why), and a bump commit is never signed. A tool bump whose gate took entries out of
a `Cargo.lock` among `also` names that lock on a `Takes-out: PATH` line only when the removals are the bump's own,
read from the lock's `[[package]]` entries before and after: the pinned package from the old tag (the Cargo git
dependency the pin's `key` is under, not the edge's `name`) at another version than the one bumped to, and what only
it brought along; every staying entry as it was, but for a dependency that moved from the old pin to the new. Any
other removal, one beside the bump's own included, gets no line, so `land`'s stale-tree guard refuses it as before;
so does a pin that names no Cargo dependency taken by a git tag, and an `also` file that is no `Cargo.lock`. `--fetch` fetches each clone first, as status does - a tag `origin` moved is kept and said as a `finding.N` line after the pins (on stderr with `--json`, whose stdout stays the pins; the exit still says only how the pins stand) - and a
branch already on `origin` counts as `branch-exists`. Every failed git call names the command and what git said, never an empty error. When the pull request command fails after the push, the branch
stays, pushed, and `pin.N.pr_error` says why. `--land` pushes, opens the pull request and runs the graph's `[bump]`
`land` command (argv, e.g. `land = ["land"]`) in the bump's worktree on its branch: `pin.N.landed=yes` when it
landed through the follower's checks; when a check or the gate refused, the pull request stays open,
`pin.N.landed=no` and `pin.N.land_error` says why, and the run ends 1. A later run finds the branch and says
`held` (below) - with no record in an open pull request, `branch-exists`, never landing it again. A landed bump
leaves no local branch. `--push`, `--pr` and `--land` go only with
`now`. A `gate` and the land command are argv from the graph file, run with `now`: run `bump now` only on a graph
you trust.

**Held pins.** A failed bump (`--pr` or `--land`: the gate, the land command, or making a retried draft ready) is
written into its pull request's body: why, in one line, the commit rhizoid pushed, and the main it was tried on. That
pull request is the one open item - rhizoid keeps no state of its own, and drops the clone's copy of the branch. The
line is `land:`, `gate exit N:` or `pull request:` and the lines that name the failure (those starting `error` or
`FAIL`, or ending `FAILED`), else the last line that is not make's `make: *** [..] Error N`. A failure new for the pin
ends the run 1. A later one alike (numbers apart) - a newer release failing as the earlier did, or a retry - is
`pin.N.state=held`, with `pin.N.why`, and no failure of the run; the same release a round later is `held` too, with
`pin.N.pr`. A newer release's pull request replaces the earlier one as ever, so one stays open. The same release is
tried again only with `--land` and once the follower's `origin/main` moved past the one it was tried on: the same
branch, written over with `--force-with-lease`, and the same pull request (a draft whose gate passes is made ready and
loses its title's "(its gate failed)"; one whose gate now fails is made a draft). A retry that is refused is recorded the
same way. A branch a commit was added to, or one checked out or changed in the clone, is left to whoever did
(`branch-exists`), and its pull request is never closed. Once the pin is current however it got there, the other open
pull requests of its bumps are closed, naming the release (`pin.N.replaced`).

**On a timer.** [`packaging/systemd/rhizoid-bump.service`](packaging/systemd/rhizoid-bump.service) and its `.timer`
run `bump now --fetch --land` hourly as a user unit, on idealkb-update-pins' pattern: the graph read from
`origin/main` of the clone `RHIZOID_GRAPH_CLONE` names in `~/.config/rhizoid/bump.env` (`RHIZOID_GRAPH_FILE` when it
is not `rhizoid.graph.toml`), the token from the lab's private file at run time. A gate runs with the unit's PATH, not a login
shell's: `~/.cargo/bin`, `~/.local/bin`, then the system's - a gate that needs another tool on PATH sets it in
`bump.env`. Install: copy both to
`~/.config/systemd/user/`, write the env file (absolute paths: it expands no `~`), `systemctl --user enable --now rhizoid-bump.timer`.

A tool pin is a TOML `key` or a `line` (as for `status`); a key whose value carries more than the version says how,
and an attended pin names the check a bump must pass:

```toml
[[tool]]
name = "lpoco-attended"
source = "linux-phone-oco/lab-tools"
tag_prefix = "lpoco-attended-v"
pin = "procedures/steps/Cargo.toml"
key = "dependencies.lpoco-attended.tag"
value = "lpoco-attended-v{version}"           # a Cargo git dependency's tag
                                             # tag_suffix = "-cut.N": a cutting's cuts, newest by release then N
                                             # a key part in quotes is kept whole: patch."https://github.com/o/r".pkg.tag
gate = ["cargo", "check", "--manifest-path", "procedures/steps/Cargo.toml"]   # argv, in the bumped worktree;
                                             #   any exit but 0 commits nothing
also = ["procedures/steps/Cargo.lock"]       # what the gate may change: committed with the pin
moved_by = "rhizoid-bump"                  # the one job that moves this pin (the default); bump now leaves any other's
followers = ["linux-phone-oco/google-walleye-lab"]
```

A tool pinned by a version and by the commit under the same tag (lab-machine's `[tools.land]`: `rev` and `version`
of one annotated tag) names the second key as `rev_key`; `key` stays the version's:

```toml
[[tool]]
name = "land"
source = "grenudi/ideal-agent"
tag_prefix = "v"
pin = "lab.toml"
key = "tools.land.version"
rev_key = "tools.land.rev"                   # the commit the tag peels to (not the tag object), a string of the same file
followers = ["grenudi/lab-machine"]
```

`status` and `bump` read both: the pin is behind when either differs from the newest tag and its commit, and `bump now`
moves both in one commit (`pin.N.pinned_rev` and `pin.N.latest_rev` in the report). `rev_key` goes with `key`, never
with `line`, and is not the `key`.
The commit is compared as the exact string the tag peels to (a short or upper-case sha is always behind, and `bump now`
writes the full commit). A pin file that names the version but no `rev_key` value is listed behind and `bump now`
refuses it, naming the key: write the commit there once by hand. A commit the file holds twice is refused as a version
held twice is. A pin whose version is current and whose commit is behind moves the commit alone, on
`rhizoid/bump/NAME-VERSION-rev`.

A data file that names its producer's schema on a `#:schema` line holds the producer's tag too, and a tool's release
that is written in more than its pin file has to be moved together. The edge says where, as `copies`:

```toml
[[tool]]
name = "osfact"
source = "linux-phone-oco/lab-tools"
tag_prefix = "osfact-v"
pin = "device.toml"
key = "procedures.surya-pack-root.osfact"
copies = [{ file = "parts/**/*.toml", line = '#:schema https://raw.githubusercontent.com/linux-phone-oco/lab-tools/osfact-v{version}/osfact/schema/part.schema.json' }]
followers = ["linux-phone-oco/surya-lab"]
```

`file` is a git glob, read by git itself at the graph's revision (`*` stays in one folder, `**/` is any depth, none
included); `line` is the whole line, with one `{version}`, which names one word. Each file the glob matches holds a
line of that shape (every such line is moved), and none of them is the pin file or one of `also`; a file marked
`rhizoid-records` is passed over. `status` reads them
all: the pin is behind when any differs from the newest release, and `bump now` moves the pin and every copy in one
commit (`rhizoid/bump/NAME-VERSION-copies` when only copies were behind). The report has one `pin.N.declared_copy` per
line, `FILE:LINE VERSION`. A matched file without the line, or a glob matching no file, is behind and `bump now`
refuses it, naming it. A mention of the pinned tag, or of an older one a declared line still names, outside the declared
lines - in those files too - still refuses, as above.
**Move every host to the release that reads `copies` before a graph uses it**: a graph's unknown fields are refused,
so an older rhizoid cannot read the whole graph.

A tool pinned with the sha256 of what it downloads names each sum as `sha256`, so the sums move with the version:

```toml
[[tool]]
name = "osfact"
source = "linux-phone-oco/lab-tools"
tag_prefix = "osfact-v"
pin = "device.toml"
key = "procedures.surya-pack-root.osfact"
sha256 = [
  { key = "procedures.surya-pack-root.osfact_sha256", asset = "osfact-x86_64" },
  { key = "procedures.surya-pack-root.distribution_sha256", path = "osfact/distributions/debian/distribution.toml" },
]
followers = ["linux-phone-oco/surya-lab"]
```

Each entry says where the pin file holds the sum, as `key` or as `line` (the whole line, with one `{sha256}`), and
what it is the sum of, as `asset` (an asset of the source's GitHub release of that tag: the digest GitHub computed of
the bytes it holds, asked with `gh api` - the release's own `.sha256` asset is not read) or `path` (a file of the
source as the tag holds it, hashed from the clone). `bump now` moves the version and every sum in one commit; the pull
request's checks and review are what trusts the new sums. `status` compares each with the **pinned** release's
(`pin-sha256`): one that differs, is not named, or is on two lines of its shape is `moved-by-hand`; one that cannot be
checked, or a newest release that gives none, is `behind`, saying why. `bump now` refuses, as a standing reason, a
release that gives no sum (assets attached after the release: the next run moves it; a renamed asset shows in
`status`), and a sum that is wrong for the newest version already pinned - a hand's change, or a file replaced under
the release, is never written over. A release that cannot be asked (`gh` fails), or a `path` that is no regular file
at the tag, is that pin's error: the other pins go on. So `status` and `bump` need `gh`, signed in, for an edge with
an `asset`. The report has `pin.N.sha256.M.at`, `.of`, `.pinned` and `.latest`. As with `copies`: every host reads
`sha256` before a graph uses it.

Its report is `pin.N.follower`, `pin.N.kind` (`tool` or `slice`), `pin.N.name`, `pin.N.file`, `pin.N.pinned`,
`pin.N.latest`, `pin.N.state` (`current`, `behind`, `bumped`, `branch-exists`, `held`, `gated-out`, `refused`), and as it goes
`pin.N.branch`, `pin.N.pushed`, `pin.N.pr`, `pin.N.gate.exit` and `pin.N.gate.output` (all of it: the key repeated, one line each, in order), `pin.N.why`,
`pin.N.moved_by` - or the same as JSON. With `now` it ends 0 when every pin it moves is current, held, bumped (and landed
with `--land`), or refused only for a standing reason status already reports as drift (`pin-copies`, a declared
copy with no line to read, or a sum that cannot be moved): such a pin is
still listed, `pin.N.state=refused` with `pin.N.why`, and status and patrol carry it - an hourly unit stays green for
a known finding. It ends 1 when this run failed at something: a gate that said no (`gated-out`), any other refusal,
a land, push or pull request that failed, a git or read error for one pin. 2 is "could not run". What installs a bumped pin on a machine (`lpoco-host follow` for
`lab.toml`'s `lpoco`) is the follower's, not rhizoid's.

## rhizoid use-worktree, rhizoid use-tag

```
rhizoid use-worktree MODULE DIR [--repo DIR] [--graph FILE]
rhizoid use-tag MODULE [--repo DIR]
```

A consumer that pins a cutting by a Cargo git tag (a `[[tool]]` edge whose source is MODULE) builds against a
worktree DIR of that cutting before any cut tag holds the change. `use-worktree` reads which packages the consumer
takes from MODULE by git (the edges' pin files in the checkout `--repo`, the current folder by default), finds each
package's folder in DIR with `cargo metadata --no-deps`, and writes one marked part to the checkout's own
`.cargo/config.toml` - `[patch."URL"]`, each package `{ path = ... }` (Cargo reads `[patch]` from its config since
1.56). The file is kept out of the checkout's commits: ignored already, or named in the clone's `info/exclude`; a
checkout that tracks its `.cargo/config.toml` is refused. It prints `config=`, `patch.N=URL PACKAGE -> FOLDER` and
`kept-out=`. A build against the patch rewrites the checkout's `Cargo.lock` to take the patched packages from their
folders. So `use-worktree` keeps the workspace's lock as it found it, and the text of the pin files, under the clone's
git folder (`rhizoid/use-worktree/OWNER__NAME.json`, `lock-kept=`); a second `use-worktree` while the override is in
keeps what the first found. `use-tag` takes out only the part rhizoid wrote (the file goes when nothing else was in
it), then gives the lock back whole (`lock=given back: ...`) when no pin of MODULE moved and the lock changed in
nothing but the patched packages. Otherwise it relocks only those packages (`lock=relocked: ...`): it takes their
folder entries out of the lock as it is now, and cargo resolves them again from their pins, keeping every other entry.
Either way `cargo build --locked` passes right after, against the pinned tag. A `use-tag` that failed at the lock is
run again for the lock alone.

While a checkout of a follower (its clone or any of the clone's worktrees) patches a source, `status` says
`patched-to-worktree` on that tool pin - drift, never current - and `bump now` moves none of its pins on that source
(`pin.N.state=refused`, a standing reason, as `pin-copies` is). A build against the patch rewrites `Cargo.lock`
too; that is why nothing lands while the override is in place. A checkout with no override in place whose root
`Cargo.lock` still takes the pin's packages from a folder (the override taken out by hand, say) is named in a
`tool-lock` finding, `patched-to-worktree`: `cargo --locked` refuses there until a build without `--locked` relocks it.
The loop: `use-worktree`, build and change in the worktree, cut (`rhizoid update MODULE now` tags the patch branch RELEASE-cut.N), `use-tag`, then `bump now` moves the
Cargo tag to the new cut.

## rhizoid follow

```
rhizoid follow --source DIR BASE VERSION
```

Lays release `vVERSION` of a source (a clone at `--source`) into a base repository: the files the source's `generic`
list names, the marked part of a file, the pin file moved to the release, the base's `own` files left as they are.
It ends 0, 3 when the base had changed a generic file (send it upstream), 2 when it could not run or refused, 1 when
the pin did not move, 128 when a listed file is not in the release. [`docs/slice.md`](docs/slice.md) specifies the
slice format - every line of `generic`, every refusal, what is printed - and names the test that proves each rule.
ideal-knowledge-base is one user: its `bin/follow.sh` hands over to a pinned rhizoid.

## Cuttings: add, import, update, refresh, remove

```
rhizoid add SOURCE [now] [--org ORG] [--tracked-ref REF] [--upstream-branch B] [--patches BRANCH|integration]
rhizoid import FORK [now] [--upstream REMOTE] [--upstream-branch B] [--tracked-ref REF] [--patches BRANCH|integration]
rhizoid update MODULE [now]
rhizoid refresh
rhizoid remove MODULE [now]
```

A cutting is a dependency taken as an owned fork. Its **tracking** branch is its upstream's, moved only as a
fast-forward and never committed to by hand. Its changes live on its **patch side**, which is either one branch
(`rhizoid/patch` unless named), merged from tracking and carrying `.rhizoid/module.toml`, or `integration`: the topic
branches the repository's `[[integration]]` edge assembles, with no patch branch at all (a kernel's way).

**The graph is the record.** A cutting is a `[[fork]]` edge that also says `patches` and `added` (`add` or `import`);
the graph may name `fork_org`, where `add` forks to. Every graph of v0.2.x still reads; its `[[fork]]` edges are forks,
not yet cuttings.

```toml
[[fork]]
fork = "grenudi/linux"
upstream = "sm7150-mainline/linux"
tracks = "torvalds/linux"         # an integration cutting tracks its releases source, not a branch
patches = "integration"           # or a branch: "rhizoid/patch"
added = "import"
```

**Every verb prints its plan and changes nothing; `now` carries it out.** Each step says whether it is outward -
writing to GitHub or to the fork. `import FORK` adopts an existing fork: its upstream is its GitHub parent (or
`--upstream`, a URL for one off GitHub), its tracking branch the fork's default; in branch mode it makes the patch
branch from tracking with `.rhizoid/module.toml` and pushes it (a patch branch already on the fork is adopted), in
integration mode it needs the `[[integration]]` edge and pushes nothing; it records the cutting in the graph. `add
SOURCE` forks SOURCE on GitHub into `--org` or `fork_org`, then does what import does. `update MODULE`
fast-forwards tracking - GitHub's merge-upstream when the upstream is the fork's GitHub parent, else a fetch from the
upstream and a push that must be a fast-forward (a tracking branch changed by hand is refused) - and merges tracking
into the patch branch in a fresh worktree (a conflict stops it, nothing pushed). For an integration cutting that tracks
releases it merges and pushes nothing: it says what `status`'s topic-base says - each topic not on the newest
release, to be rebased onto it, which is the lane's work. `refresh` reads each fork against
GitHub and changes nothing. `remove MODULE` takes the cutting out of the graph; the fork stays on GitHub - deleting a
repository is a person's act.

**Cut tags: a cutting's releases.** A one-branch cutting whose consumers pin its releases (a Cargo git tag) names the
prefix of its upstream's release tags: `cut_tags = "lpoco-v"` on its `[[fork]]`. `update ... now` then tags the patch
tip `RELEASE-cut.N` and pushes the tag - RELEASE the upstream release under it (`lpoco-v0.43.0`), N one past that
release's cuts - but only when the patch tip differs from the newest cut tag's commit: a new upstream release merged
in, or new patch commits on the same release (N+1). An update that changes nothing tags nothing. A consumer's
`[[tool]]` says `tag_suffix = "-cut.N"`, and `bump` moves its pin to the newest cut, never to a plain upstream tag the
fork also carries (that would drop the patches). **Read the order as rhizoid does, not as semver**: cuts are ordered
by release, then N, so `v0.43.0-cut.1` is newer than `v0.43.0` and `v0.42.9-cut.7`, and `v0.44.0-cut.1` newer than
`v0.43.0-cut.9` - while semver would read `v0.43.0-cut.1` as a pre-release, older than `v0.43.0`. Cargo resolves a git
`tag` exactly as written, so the pin means the cut it names. A release is whole numbers with one separator through
it: dots, or dashes for a release named by its date. A source that tags its releases `2026-12-07` with no prefix is a
cutting with `cut_tags = ""`; its cut is `2026-12-07-cut.1`, ordered as the numbers 2026, 12, 7, and its consumers'
`[[tool]]` says `tag_prefix = ""`. A mix (`1.1-rc1`) is no release.

GitHub is asked only through gh, signed in as the person (rhizoid keeps no token). The fork's clone is where the graph
says (`[clones]`, else `ROOT/owner/repo`); branch mode needs it, integration mode does not. In the clone, the fork is
the remote whose URL is `github.com/OWNER/REPO` - not `origin` by name: a clone whose `origin` is the upstream and
whose fork is another remote is fetched and pushed through that one. merge-upstream is asked only when the fork has
nothing its GitHub parent lacks (so it can only fast-forward), and a plan whose record would contradict the graph is
blocked before any step.

Install at a release: the x86_64 Linux binary is attached to every release, with its sha256 beside it
(`.github/workflows/assets.yml`):

```
curl -fsSLO https://github.com/git-rhizoid/rhizoid/releases/download/vX.Y.Z/rhizoid-x86_64-unknown-linux-gnu.sha256
curl -fsSLO https://github.com/git-rhizoid/rhizoid/releases/download/vX.Y.Z/rhizoid-x86_64-unknown-linux-gnu
sha256sum -c rhizoid-x86_64-unknown-linux-gnu.sha256 && install -m 755 rhizoid-x86_64-unknown-linux-gnu ~/.local/bin/rhizoid
```

or from source: `cargo install --git https://github.com/git-rhizoid/rhizoid --tag vX.Y.Z rhizoid-cli`.

## The files' schemas

The graph file and the list file each have a draft-07 JSON Schema generated from the Rust types that read them
(`schema/rhizoid.graph.schema.json`, `schema/rhizoid.lists.schema.json`; schemars through
[schema-from-types](https://github.com/grenudi/schema-from-types)). A test fails when a committed schema is not what
the types generate; `UPDATE_SCHEMAS=1 cargo test` renews it, committed with the change to the types. A file names its
schema on its first line, at the tag of a release, as raw GitHub serves it - an editor (Taplo, Even Better TOML) and
`ideal-agent schemas` check the file against it:

```toml
#:schema https://raw.githubusercontent.com/git-rhizoid/rhizoid/vX.Y.Z/schema/rhizoid.graph.schema.json
```

Where rhizoid writes a graph (`import`, `add` and `remove` record a cutting in it), it writes that line naming its own
release's schema, replacing one that names another, and keeps the rest of the file as it was. rhizoid writes no list
file: each user owns its own, and names the schema itself (`examples/kernel-topics.toml` does).

The rest of this README documents the devenv this project is built with - Nix + direnv giving a
full Rust toolchain and an isolated, pre-configured VSCodium automatically, every time you `cd`
into the directory.

## Get started

```bash
git clone <this-repo> my-project
cd my-project
./init_devenv.sh
vscodium .
```

`init_devenv.sh` is the only thing you ever run by hand, and only
once. It trusts `.envrc` (`direnv allow`) and forces an immediate
build/load (`direnv reload`) so the environment is ready the moment
the script finishes — you don't have to `cd` out and back in first.

After that, direnv keeps it loaded automatically. Every time you `cd`
into this directory (in any terminal, forever, no re-running anything):
`rustc`, `cargo`, `clippy`, `rustfmt`, and `vscodium`/`codium` (the
isolated instance) are just... on PATH. Leave the directory and they're
gone again — nothing leaks into your global environment.

## CI, releases, and tests

Inherited from [rustnix](https://github.com/grenudi/rustnix), which this repo was generated from -
see that template's own README/AGENTS.md for the full rationale. In short: PR titles are linted as
Conventional Commits, `release-plz` maintains a release PR (changelog + version bump) on every push
to `main`, and tests live under `tests/`, one file per concern.

## No `dev` command

Earlier drafts of this had a separate `./dev` launcher script. It's
gone — direnv makes `vscodium` ambient on PATH the moment you `cd`
into the directory, so there's nothing left for a wrapper script to
do. Once `init_devenv.sh` has run once, just:

```bash
vscodium .
```

If you see `command not found`, you're in a shell where direnv's hook
hasn't fired yet for this directory — see the subprocess note in
`init_devenv.sh`'s own output: run `cd .` once, or open a new terminal.

## What "isolated" means

`pkgs.vscode-with-extensions` wraps `codium` with `--extensions-dir`
already pointed at an immutable Nix store path containing exactly the
extensions declared in `nix/extensions.nix` — nothing more, nothing
less, and nothing installed by hand. That path is read-only by design:
**extensions are added by editing `nix/extensions.nix` and reloading,
not via the GUI Install button.** Trying to install something through
the Extensions panel will fail — that's expected, not a bug; it means
your extension set stays fully reproducible from the repo alone.

On top of that, `--user-data-dir` points at `./.devenv/vscodium/user-data`
— project-local and gitignored — so settings, recently-opened, and
workspace state stay per-project without polluting any global
VSCodium/VS Code profile you may have, and without being baked into
the Nix store (unlike the extensions themselves, this needs to stay
writable). Delete `.devenv/` any time to reset that part to a clean
slate; the extension set is unaffected since it was never stored there.

A system-wide `vscodium`/`codium`, if you have one, is shadowed the
moment direnv loads this directory's environment — never the other
way around.

## What's preinstalled

| Extension | Publisher | What it's for |
|---|---|---|
| rust-analyzer | rust-lang | language server: completion, inlay hints, refactors |
| CodeLLDB | vadimcn | debugging — breakpoints, watches, disassembly |
| crates | serayuzgur | inline crate version / upgrade hints in Cargo.toml |
| Even Better TOML | tamasfe | Cargo.toml syntax + formatting |
| **Nix IDE** | **jnoortheen** | **`.nix` language support — wired to nixd + alejandra below** |
| Error Lens | usernamehw | inline diagnostics at the point of error |
| GitLens | eamodio | blame, history, compare |
| Code Spell Checker | streetsidesoftware | catches typos in code/comments |
| direnv | mkhl | makes the editor's integrated terminal direnv-aware too |
| EditorConfig | editorconfig | honours `.editorconfig` if present |

The `.nix` files are the actual backbone of this boilerplate, not an
afterthought — they get the same tier of IDE support as the Rust code:

- **nixd** — the language server. Eval-based, so completions and
  go-to-definition work against the *real* nixpkgs, not just static
  analysis of your own files.
- **alejandra** — the formatter, wired to both `nix.formatterPath`
  (editor's own "Format Document") and `nixd`'s own formatting command
  (so it matches when triggered through the LSP too). Format-on-save
  is on for `.nix` files.
- **statix** / **deadnix** — linting and dead-code detection, on PATH
  for manual runs (`statix check .`, `deadnix .`) — not yet wired to
  inline diagnostics; the nix-ide extension doesn't surface them
  automatically, only nixd's own built-in checks show inline.

`rust-analyzer.server.path` and `nix.serverPath` are both pinned to
the Nix-provided binaries — neither tries to download its own server,
so everything works fully offline once the environment has loaded once.

Toolchain on PATH: `rustc`, `cargo`, `clippy`, `rustfmt`, `cargo-edit`,
`cargo-watch`, `cargo-nextest`, `cargo-audit`, `cargo-outdated`,
`lldb`, `mold` (Linux — faster linking, wired up in
`.cargo/config.toml`), plus `nixd`, `alejandra`, `statix`, `deadnix`.

## Prerequisites (one-time, per machine — not per project)

You need Nix and direnv installed, and direnv's shell hook added to
your shell's rc file. `init_devenv.sh` checks for both and prints
exact install/setup commands if either is missing — you don't need to
hunt for them separately.

## Forcing a reload after changing shell.nix

```bash
./init_devenv.sh
```

Safe and correct to re-run any time — `direnv allow` re-confirms trust
if `.envrc`'s content changed, and `direnv reload` forces the
environment to recompute right now rather than waiting for the next
`cd`. This is exactly what "reevaluate if already enabled" means:
without the explicit `reload`, an already-trusted, unchanged `.envrc`
is served from direnv's cache and nothing happens until you leave and
re-enter the directory.

## Pinning for full reproducibility

Out of the box, `nix/nixpkgs-pin.nix` fetches the current tip of
nixpkgs' `nixos-24.05` branch — zero setup, always works, but not
byte-for-byte reproducible since the branch moves. To freeze to an
exact commit + verified hash:

```bash
./nix/update-pins.sh
```

Paste the printed values into `nix/nixpkgs-pin.nix`. If
`nix/extensions.nix` has any `lib.fakeHash` placeholders left (a
marketplace extension not yet resolved), run:

```bash
nix-shell --run true
```

It fails on the first unresolved extension and prints the correct
hash in the error message — standard Nix behaviour, not a bug. Paste
it in, re-run, repeat until it succeeds.

## Adding or changing extensions

Edit `nix/extensions.nix`. Anything in nixpkgs' own curated set
(`pkgs.vscode-extensions.<publisher>.<name>`) needs no hash — just add
the line. Anything else goes in the `extensionsFromVscodeMarketplace`
block with `lib.fakeHash` as a placeholder; see "Pinning" above for
how the real hash gets filled in.

## Licence

[0BSD](LICENSE).
