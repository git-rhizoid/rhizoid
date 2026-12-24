# The slice format

A **source** is a git repository whose releases are tags `vVERSION`. A **base** is a repository that follows it: it
takes the files the source lists, as one release has them, and records which release in its **pin file**.

```
rhizoid follow --source DIR BASE VERSION
```

DIR is a clone of the source holding the tag; BASE is the base repository's root. A source holds what its slice is
(which files, which markers); this document holds how a slice is laid. ideal-knowledge-base is one user.

Every rule below names the tests that prove it: a module of `crates/rhizoid-cli/tests/follow/` and the test `fn` in
it, joined by two colons (module `core`: the unit tests of `crates/rhizoid-core/src/follow.rs`).
The expected output, exit and tree are written in each test. They were taken from ideal-knowledge-base's
`bin/follow.sh` 0.46.6, which follow reproduces byte for byte except where [rhizoid is
stricter](#where-rhizoid-is-stricter-than-the-shell-it-replaced).

## `generic`, the source's list

The release's file `generic` says what the slice is. A line that is empty or starts with `#` (after any space) is a
comment; every other line names files, split on spaces and tabs.

- Each listed file is laid as the release has it, under the same path, in the base folder; folders are made as
  needed. A file the base does not have is made, one it has is replaced, one already equal is left and not
  mentioned. Proven by: `marked::a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own`,
  `laid::a_file_as_the_pinned_release_had_it_is_replaced_quietly_and_again_nothing_changes`.
- `generic` lines split on newlines only: a carriage return is part of the name it ends. Proven by:
  `generic::a_crlf_generic_names_files_with_their_carriage_return`.
- `#! pin = FILE` names the base's pin file (default `idealkb.toml`). Proven by:
  `marked::a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own`.
- `#! marker = WORD` names the marker of a [marked part](#the-marked-part) (default `idealkb`). A marker that is a
  regular expression (any of `.*^$[]\+?(){}|`) is refused. Proven by:
  `marked::the_default_marker_is_idealkb_and_lines_outside_it_are_kept`,
  `marked::a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own`,
  `calls::a_marker_that_is_a_regular_expression_is_refused`.
- `#! from = DIR/` serves the files from that folder of the source; they are laid without it. It is put before each
  name as text, so it needs its trailing `/`. Proven by: `edges::the_from_folder_is_put_before_each_name_as_text`,
  `generic::a_slice_from_a_folder_is_laid_at_the_root_and_a_file_the_release_lacks_ends_128`,
  `generic::a_slice_from_a_folder_is_followed_release_by_release`.
- `#! remove = PATH` deletes PATH from the base, the base's own file too, and says so
  (`PATH: removed - SOURCE VERSION no longer carries it`); once it is gone nothing is said. One line, one path, never
  a pattern. A removal that is a folder ends it with `rm`'s words and 1, the pin not moved. Proven by:
  `remove::removed_files_are_deleted_and_said_own_ones_and_install_scripts_too`, `remove::a_removal_is_said_once`,
  `remove::removing_a_folder_ends_1_and_the_pin_is_not_moved`, `calls::a_removal_is_never_a_pattern`.

## The base's own files

The pin file's `own = ["PATH", ...]`, on one line, names listed files the base keeps as its own.

- An own file is never written. It is said (`PATH: the base's own`). Proven by:
  `marked::a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own`.
- When the release changed an own file since the pinned one, that is said and followed by `diff -u` of the base's
  file against the release's, indented by four spaces. Proven by:
  `own::an_own_file_the_release_changed_is_left_and_the_change_shown`.
- An own file the pinned release had and this one does not ends it with 128 after that line; with nothing pinned it
  is only said. Proven by: `edges::an_own_file_the_release_lacks_is_only_said_when_nothing_is_pinned`,
  `own::an_own_file_the_release_no_longer_has_ends_128_after_its_header`.
- A release without a `generic` lays nothing and moves the pin. Proven by:
  `edges::a_release_without_generic_lays_nothing_and_moves_the_pin`.
- `own = [...]` and `version = "..."` are read only as a whole line from its first column: with anything before or
  after (a comment), they name nothing and the own files are replaced. Proven by:
  `edges::an_own_line_that_is_not_the_whole_line_names_nothing_own`.
- Only the one-line form is read, its entries separated by commas and spaces: what a tab or a second line makes part
  of an entry is not own. Proven by: `own::only_entries_between_spaces_of_a_one_line_list_are_own`.

## The marked part

A listed file that has a `MARKER:begin` line in the release (`AGENTS.md`, `tables.toml`) is not replaced whole: only
the lines from a `MARKER:begin` line through its `MARKER:end` line are the source's.

- The base's marked part is replaced by the release's; every line outside it stays. Proven by:
  `marked::the_default_marker_is_idealkb_and_lines_outside_it_are_kept`,
  `marked::a_second_source_is_laid_by_its_pin_and_marker_and_the_base_keeps_its_own`,
  `core::a_marked_part_is_found_and_replaced_as_awk_does`.
- A base file without the marker gets the part added at its end; a file the base lacks is made of the part alone.
  Proven by: `marked::a_first_follow_adds_the_part_at_the_end_of_a_file_without_markers`,
  `laid::a_file_as_the_pinned_release_had_it_is_replaced_quietly_and_again_nothing_changes`.
- A marker counts anywhere in a line: a file that only mentions `MARKER:begin` is a marked one. A base part with a
  begin line and no end line is replaced to the end of the file. Proven by:
  `edges::a_marker_anywhere_in_a_line_makes_a_marked_file`,
  `edges::a_part_without_an_end_line_is_replaced_to_the_end_of_the_file`.

## Where files are laid

- The base folder is the one the base's root `tad.toml` names on its first `base = "FOLDER"` line, the root when it
  names none or `""`. The pin file stays at the root. `./` and a trailing `/` mean the same folder. Proven by:
  `folder::a_base_in_a_folder_is_laid_there_with_the_pin_at_the_root`,
  `folder::a_base_folder_written_with_dot_and_slash_is_that_folder`, `folder::an_empty_base_is_the_root`,
  `folder::a_base_folder_named_beyond_ascii_is_found`.
- The line is read exactly: an indented one, one with a comment after it or a CRLF one names no folder. Proven by:
  `folder::only_a_plain_base_line_is_read_and_one_holding_two_dots_is_refused`.
- `bin/install-ikb.sh` and `bin/install-tad.sh`, the install scripts, are the repository's tooling: laid, compared
  and removed at the repository root, never in the base folder. Proven by:
  `folder::the_install_scripts_of_a_folder_base_are_laid_at_the_repository_root`,
  `folder::an_own_install_script_is_compared_at_the_repository_root`.

## The pin file

```toml
source = "OWNER/REPO"
version = "1.2.0"
own = ["records/part.sql"]
```

- The pin's `version = "..."` line is moved to the release after everything is laid; the rest of the file stays, and
  the new file takes the old one's name and mode (a hard link elsewhere is not written through). Proven by:
  `pin::a_pin_file_that_is_also_listed_is_laid_then_moved`, `places::the_pin_is_replaced_never_written_through`,
  `pin::a_pin_without_a_last_newline_keeps_it_so`.
- A base without a pin file gets one: a comment, `source`, `version`, `own = []`. `source` is the `OWNER/REPO` of the
  source's `origin` (the text after the last `:` or `/` that has one `/`), else the source folder's name. Proven by:
  `pin::a_made_pin_names_the_sources_owner_and_repository`,
  `pin::a_remote_with_a_trailing_slash_names_the_source_by_its_last_part`,
  `calls::a_source_named_through_a_link_is_said_by_the_links_name`.
- A pin file whose version line cannot be moved (CRLF line ends: no version and no own are read either) ends it with
  1, `follow: the pin did not move`; the files stay laid. Proven by:
  `pin::a_crlf_pin_has_no_version_nor_own_and_the_pin_does_not_move`.
- A pin file that is there and cannot be read ends it with 2 before anything is laid. Proven by:
  `places::a_pin_that_cannot_be_read_stops_it`.
- When the pin file is `idealkb.toml` and the source's `origin` URL holds `github.com`, its first line names the schema
  of the release (`#:schema https://raw.githubusercontent.com/OWNER/REPO/vVERSION/schema/idealkb.schema.json`), any
  other `#:schema` line taken out. Any other pin file or host: no line is added or changed. Proven by:
  `pin::every_schema_line_goes_and_the_releases_is_put_first`,
  `pin::a_first_follow_from_github_makes_a_pin_naming_the_schema`,
  `pin::an_scp_style_github_origin_gets_the_schema_line`, `pin::the_releases_schema_line_is_not_doubled`,
  `pin::a_host_that_only_starts_like_github_gets_no_schema_line`, `pin::the_dot_in_github_com_is_a_dot`,
  `pin::a_pin_file_of_another_name_keeps_its_schema_line`, `pin::an_origin_off_github_leaves_the_schema_line`,
  `pin::a_first_follow_off_github_makes_a_pin_without_a_schema`,
  `core::the_pin_names_the_schema_of_its_release_once_and_first`.

## What is said, and how it ends

Lines on stdout: the listed files in `generic`'s order, then the removals in theirs, then the last line. `SOURCE` is the source's repository name, `OLD` the pinned release before.
A caller may parse the two lines marked **parsed**: their words do not change.

| line | when |
|---|---|
| `PATH: SOURCE VERSION's` | a whole file laid or replaced |
| `PATH: its generic part is SOURCE VERSION's` | a marked part replaced |
| `PATH: SOURCE VERSION's generic part added at its end` | the base's file had no marker |
| `PATH: made, from SOURCE VERSION's generic part` | the base lacked the file |
| `PATH: the base changed its generic part - replaced; the diff shows the change to send upstream` | **parsed** |
| `PATH: the base had its own version - replaced; the diff shows it (send it upstream, or name it own)` | **parsed** |
| `PATH: the base's own` | an own file, unchanged since the pin |
| `PATH: the base's own; SOURCE VERSION changed it - look at whether the base takes it:` | then the diff |
| `PATH: removed - SOURCE VERSION no longer carries it` | a removal |
| `SOURCE VERSION: OLD -> VERSION` | the last line; `OLD` is `not followed before` for none |

- `the base changed its generic part` is said when the base's marked part differs from the pinned release's (from
  the new one's when nothing is pinned); `the base had its own version` when a whole file differs from both the
  release's and the pinned release's. Against the pinned release a whole file is compared without trailing
  newlines, against the new one's exactly (as is a marked part). Both are replaced all the same,
  and the follow ends 3. Proven by: `edges::trailing_newlines_are_ignored_against_the_pinned_release_only`, `laid::a_generic_file_and_part_the_base_changed_are_replaced_said_and_end_3`,
  `laid::a_first_follow_over_a_different_file_of_the_bases_ends_3`,
  `pin::a_pin_file_that_is_also_listed_is_laid_then_moved`.
- Exit **0**: followed, the base had no change of its own to a generic file. Proven by:
  `laid::a_file_as_the_pinned_release_had_it_is_replaced_quietly_and_again_nothing_changes`.
- Exit **3**: followed, the base had such a change - the diff is the signal to send it upstream. Proven by:
  `laid::a_generic_file_and_part_the_base_changed_are_replaced_said_and_end_3`.
- Exit **2**: it could not run, or refused; the reason is on stderr. A release the source has no tag for says
  `follow: no release vVERSION in SOURCE`; anything after VERSION is refused. Proven by:
  `generic::a_release_that_does_not_exist_ends_2`, `calls::anything_after_the_version_is_refused`.
- Exit **1**: the pin did not move, a removal was a folder, or `--source` or BASE is no folder. Proven by:
  `pin::a_crlf_pin_has_no_version_nor_own_and_the_pin_does_not_move`,
  `remove::removing_a_folder_ends_1_and_the_pin_is_not_moved`, `calls::a_source_or_base_that_is_no_folder_ends_1`.
- Exit **128**: a listed file the release lacks. What was laid before it stays, nothing is removed, the pin is not
  moved. Proven by: `generic::a_slice_from_a_folder_is_laid_at_the_root_and_a_file_the_release_lacks_ends_128`,
  `remove::a_listed_file_the_release_lacks_ends_128_before_any_removal`.

## Refusals

Each ends with 2 and one line on stderr before anything is laid or removed; an own file's name is checked too.
The words keep the shell's prefix (`follow.sh: ...`, `base-dir: ...`), since callers may know them.

- A name `generic` lists or removes, the pin file's name or the `from` folder that holds a `..` component. Proven
  by: `refused::a_name_that_climbs_out_of_the_repository_is_refused`.
- Such a name that is absolute. Proven by: `refused::an_absolute_name_is_refused`.
- Such a name inside `.git`. Proven by: `refused::a_name_inside_git_is_refused`.
- A `#! remove =` value that is empty or holds a space, a tab or a carriage return: a removal names one path.
  Proven by: `refused::a_removal_that_does_not_name_one_path_is_refused`,
  `refused::an_empty_removal_on_a_last_line_without_a_newline_is_refused`,
  `remove::a_removal_that_reads_as_a_comment_is_checked_and_refused`.
- A base folder in `tad.toml` that is absolute, holds `..` anywhere or is not there. Proven by:
  `folder::a_base_folder_outside_the_repository_is_refused`, `folder::an_absolute_base_folder_is_refused`,
  `folder::a_base_folder_that_is_not_there_is_refused`.
- A listed, removed or pin file that is a symlink in the base, wherever it points. Proven by:
  `places::a_listed_removed_pin_or_own_file_that_is_a_symlink_is_refused`.
- A file under a folder that leads outside the repository through a symlink; a symlinked folder that stays inside
  is laid through. Proven by: `places::a_place_under_a_folder_that_leads_outside_is_refused`,
  `places::a_symlinked_folder_that_stays_inside_is_laid_through`.
- A file that would land in the git folder, under whatever name: a `.git` link, or the folder a `.git` file names.
  Proven by: `places::the_git_folder_a_git_file_names_is_refused`,
  `places::the_git_folder_under_another_name_is_refused`.

## Where rhizoid is stricter than the shell it replaced

- What follow.sh's own check let through: a folder symlink that leads nowhere (a file laid before it may make it
  lead outside), one that leads into `.git`, a listed name ending in `/` whose folder is a symlink, and a removal
  starting with `#` under a symlink. Proven by: `places::what_the_shell_let_through_a_symlink_is_refused`.
- A file that lands in the git folder through a `.git` link or a `.git` file's folder is refused (the shell laid it).
  Proven by: `places::the_git_folder_a_git_file_names_is_refused`,
  `places::the_git_folder_under_another_name_is_refused`.
- A folder where a listed file goes is not written into (the shell's `cp` went into it, through a link there too);
  the write fails with rhizoid's message and 2, as does any write that fails. Proven by: `places::a_folder_where_a_file_goes_is_not_written_into`.
- An empty removal on a last line without a newline is refused. Proven by:
  `refused::an_empty_removal_on_a_last_line_without_a_newline_is_refused`.
- A marker that is a regular expression is refused. Proven by:
  `calls::a_marker_that_is_a_regular_expression_is_refused`.

A usage error and a `--source` or BASE that is no folder are said in rhizoid's words, not the shell's (same exit).
bash's warning about a NUL byte in a compared file is not printed (the comparison, NULs dropped, is the same).
