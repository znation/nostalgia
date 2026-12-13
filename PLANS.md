# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Split the Jump to File match-row builders out of `src/ui/views/jump_file.rs` into a focused `jump_file/rows.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/jump_file.rs` (357 lines) holds the overlay view and its constants, the
small highlight/label/style helpers, and the cached match-row builders that draw one row per
matching title. Move the row builders into a new child `src/ui/views/jump_file/rows.rs`, leaving
the parent focused on the panel's view and its small pure helpers. No behavior, signature, test,
or docs file changes; only doc-comment link targets in the parent are retargeted so rustdoc still
resolves.

**Ground truth verified this run.** In source order the row machinery is `RowLabel` and its
`text` impl, `MatchRowKey`, `match_row`, and `match_rows`. `match_row` is called only by
`match_rows`; `RowLabel` is used only inside `match_rows`; `MatchRowKey` is built and read by
them. `match_rows` is the only moved item the parent calls (from `view_jump_file_overlay`'s
`LazyRow` closure). The parent keeps `MatchListKey` and `query_hash` because the view builds the
list key and fills its private fields; the child may read those fields and the parent-private
`MATCH_LIST_BUILDS`/`MATCH_ROW_BUILDS` statics because a descendant can reach an ancestor's
private items. `jump_file_row_label` stays in the parent and keeps bumping `LABEL_BUILDS`, so
that counter and `label_build_count` do not move.

Two parent doc comments name items whose path changes. `jump_file_row_style`'s doc links
`theme::row_highlight()` and `theme::playing_row_text()`, and the parent no longer uses `theme`
in code once `match_rows` moves, so those links become `crate::ui::theme::row_highlight()` and
`crate::ui::theme::playing_row_text()`. `view_jump_file_overlay`'s doc links `[`MatchRowKey`]`,
which moves, so it becomes `[`MatchRowKey`](rows::MatchRowKey)`; the sibling `rows` module is
reachable from the parent for path resolution. The matching module's
`[`MatchListKey`](super::MatchListKey)` link needs no change because `MatchListKey` stays in the
parent.

**Callers that must keep resolving unchanged.** `src/ui/views/tests/jump_file.rs` imports
`match_list_build_count` and `match_row_build_count` from `super::super::jump_file::` and drives
the rows only through `view_jump_file_overlay`; both stay in the parent. `src/ui/views/mod.rs`
re-exports `view_jump_file_overlay`, `jump_file_row_label`, and `jump_file_row_style` from
`jump_file`, and `src/ui/views/jump_file/matching.rs` doc-links
`[`MatchListKey`](super::MatchListKey)`, which stays in the parent, so that link needs no edit.
`docs/invariants.md` names `MatchListKey`, `MatchRowKey`, and `view_jump_file_overlay` in prose,
never the source path, and `git grep -F 'src/ui/views/jump_file.rs' -- ':!PLANS*' ':!BUGS*'`
returns no hit.

**Approach.**

1. Create `src/ui/views/jump_file/rows.rs` with a `//!` doc naming its subject (the cached match
   rows: their labels, keys, and builders). Give it the imports the moved block needs: `Cell`,
   `Rc`, `Arc`, iced's `Element`, `Length`, `Button`, `Column`, and `Text`,
   `crate::ui::{Message, theme}`, `super::super::browse::rows::LazyRow`, and from the parent
   `super::{JUMP_FILE_LIST_PADDING, JUMP_FILE_ROW_HEIGHT, JUMP_FILE_ROW_SPACING, MatchListKey,
   PANEL_TEXT_SIZE, jump_file_highlighted, jump_file_matches, jump_file_row_label,
   jump_file_row_style}`; under `#[cfg(test)]` also `use super::{MATCH_LIST_BUILDS,
   MATCH_ROW_BUILDS};`. Move `RowLabel` and its impl, `MatchRowKey`, `match_row`, and `match_rows`
   verbatim with their doc comments and bodies. Make `match_rows` `pub(super)` so the parent can
   call it; leave `RowLabel`, `MatchRowKey`, and `match_row` private.
2. In `src/ui/views/jump_file.rs`, delete those four items. Add `mod rows;` beside `mod
   matching;` and `use self::rows::match_rows;`. Narrow the now-unused imports: iced to
   `{Element, Length, widget::Scrollable}`, `crate::ui` to `{Message, style}`, and the sibling
   import to `{chrome_text_input, labeled_button}`. Retarget the parent's doc links as described
   above: `jump_file_row_style`'s two `theme` links to `crate::ui::theme::…` and
   `view_jump_file_overlay`'s `MatchRowKey` link to `rows::MatchRowKey`. Keep `MatchListKey`,
   `query_hash`, the three counter statics and their accessors, `jump_file_highlighted`,
   `jump_file_row_label`, `jump_file_row_style`, the constants, and `view_jump_file_overlay`.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/views/jump_file/rows.rs` (new), `src/ui/views/jump_file.rs`, `PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/jump_file/rows.rs` defines exactly `RowLabel` with its impl, `MatchRowKey`,
  `match_row`, and `match_rows`; the parent defines none of them, declares `mod rows;`, and
  imports `match_rows`. `MatchListKey`, `query_hash`, the three counters and their accessors, the
  label/style helpers, and `view_jump_file_overlay` stay in the parent. No `rows/mod.rs` is
  created.
- `match_rows` is `pub(super)`; `RowLabel`, `MatchRowKey`, and `match_row` stay private to the
  child. The parent has no unused import (the `theme` and `PANEL_TEXT_SIZE` imports are gone from
  it and present in the child), and every existing path in `src/ui/views/mod.rs` and
  `src/ui/views/tests/jump_file.rs` resolves without an edit.
- `make test-one TEST=jump_file` runs the Jump to File view tests and passes, including
  `the_match_list_reuses_its_rows_until_the_filter_or_highlight_changes`,
  `a_moved_highlight_rebuilds_only_the_rows_whose_highlight_changed`,
  `a_shared_highlight_reuses_every_row_on_a_highlight_move`, and
  `empty_and_no_match_lists_have_their_own_wording`.
- `make check` exits 0, including clippy and the rustdoc build; the moved doc links to
  `LazyRow`, `MatchRowKey`, `jump_file_highlighted`, and `jump_file_row_style` resolve from the
  child, and the parent's retargeted `crate::ui::theme::…` and `rows::MatchRowKey` links resolve.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, or other production file
  changes beyond the two parent doc-comment links; `git grep -n -F 'src/ui/views/jump_file.rs' --
  ':!PLANS*' ':!BUGS*'` still returns no hit.

**Dedupe and scope.** The finished matching split moved the title filter into
`jump_file/matching.rs` and explicitly left this row machinery in the parent; no planned or
pending entry moves it now. Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `jump_file/rows`, `rows.rs`, `MatchRowKey`, `RowLabel`, `match_row`, and `match_rows`:
the only hits are that finished entry's out-of-scope list. The pending mapping-fields split
touches `src/apple_music/rest/wire/`, and the waiting protocol-values and docking plans touch
`src/ipc/protocol/` and `src/ui/handlers/window/`, so this split is independent of all of them.
Out of scope: moving `MatchListKey`, `query_hash`, the build counters, the label/style helpers,
the view, or any test, and editing docs files.

**Size.** About 125 lines (four items with doc comments) move unchanged into the child. The
parent loses that block and three narrow imports, and gains one `mod` line and one `use` line; it
drops from 357 to roughly 235 lines. No production logic, test body, or docs claim changes.

### Split `src/repo_hygiene.rs` into focused `repo_hygiene/artifacts.rs`, `repo_hygiene/cli_docs.rs`, and `repo_hygiene/invariants.rs` test modules (planned 2026-12-12 by the plan role)

**Goal.** `src/repo_hygiene.rs` (665 lines) has no production items at all: after a short module
doc it is one inline `#[cfg(test)] mod tests` holding three unrelated guards — a filesystem walk
for committed backup artifacts, scans that keep the CLI flags in step across README, `--help`,
and `docs/usage.md`, and scans that keep `docs/invariants.md`'s pins resolvable. Give each subject
its own child test module and leave the parent as the module doc plus three declarations. No test
assertion, helper body, fixture, or comment changes; only each item's file, its indentation, and
the per-file imports it needs.

**Ground truth verified this run.** The inline module holds the 13 helpers and the tests listed
below, contiguous in file order: the artifact guards first, the CLI/README/usage prose scans next,
the invariant-pin scans last. The file contains no nested `mod`, no `include_str!` or
`include_bytes!` (every test reads repository text through `env!("CARGO_MANIFEST_DIR")`), and no
item outside the tests module, so no relative-path rewrite travels with a moved block.
`src/main.rs` declares `pub mod repo_hygiene;`. `docs/invariants.md` names `src/repo_hygiene.rs`
nine times — six `Pinned by` bullets and three prose paths — and every item those paths name moves
in this change, so all nine must be repointed in the same commit: the scan
`every_pinned_by_entry_names_a_test_its_file_defines` resolves each pin's path against the tree,
so a stale path fails `make check`. The `src/repo_hygiene.rs` mentions in `BUGS-FIXED.md` are
archive text and stay untouched.

**Approach.**

1. Create `src/repo_hygiene/artifacts.rs` with a `//!` line naming its subject (committed backup
   artifacts) and, cut from the inline module and dedented one level, the tests
   `no_backup_artifacts_ship_in_the_repository` and
   `collect_backup_artifacts_reports_artifacts_and_skips_git_and_target`, plus the helpers
   `scratch_dir`, `collect_backup_artifacts`, and `is_backup_artifact`; give it
   `use std::path::{Path, PathBuf};`.
2. Create `src/repo_hygiene/cli_docs.rs` with a `//!` line naming its subject (the CLI flag and
   README/usage prose scans) and, cut the same way, the tests
   `the_stale_cli_claim_scan_catches_a_no_flags_sentence`, `the_readme_documents_the_cli_flags`,
   `the_help_text_documents_the_cli_flags`,
   `the_undocumented_flag_scan_names_a_flag_only_the_parser_accepts`,
   `the_usage_reference_documents_the_cli_flags`,
   `the_readme_stays_a_summary_of_the_usage_reference`,
   `the_usage_prose_scan_ignores_a_cli_flag_name`, and
   `the_usage_prose_scan_flags_a_control_reference_in_the_readme`, plus the helpers
   `stale_cli_doc_claims`, `undocumented_flags`, `flag_set`, and `control_reference_prose`; give it
   `use std::path::Path;` (`flag_set` spells its set type as `std::collections::BTreeSet` in full,
   so no extra import).
3. Create `src/repo_hygiene/invariants.rs` with a `//!` line naming its subject (the
   `docs/invariants.md` pin scans) and, cut the same way, the tests
   `every_pinned_by_entry_names_a_test_its_file_defines`,
   `every_invariant_section_has_a_pinned_by_list`,
   `the_section_scan_flags_a_section_with_no_pinned_by_list`,
   `the_pinned_by_scan_fails_on_a_name_no_file_defines`,
   `the_pinned_by_scan_fails_on_a_function_that_is_not_a_test`,
   `the_pinned_by_scan_fails_on_a_path_that_does_not_define_the_name`,
   `the_pinned_by_scan_accepts_a_resolvable_entry`, and
   `the_pinned_by_scan_rejects_trailing_text_in_an_entry`, plus the helpers
   `sections_without_pinned_by_list`, `pinned_by_violations`, `stale_pin_violation`,
   `defines_test`, `has_test_attribute`, and `parse_pinned_entry`; give it
   `use std::path::Path;`.
4. In `src/repo_hygiene.rs`, keep the `//!` module doc exactly as it is and replace everything
   from `#[cfg(test)] mod tests {` through the file's final closing brace with the three lines
   `#[cfg(test)] mod artifacts;`, `#[cfg(test)] mod cli_docs;`, and
   `#[cfg(test)] mod invariants;`.
5. In `docs/invariants.md`, repoint each of the nine paths: the six `Pinned by` bullets for
   `the_readme_documents_the_cli_flags` (it appears in two lists),
   `the_usage_reference_documents_the_cli_flags`,
   `the_readme_stays_a_summary_of_the_usage_reference`,
   `the_usage_prose_scan_flags_a_control_reference_in_the_readme`, and
   `the_usage_prose_scan_ignores_a_cli_flag_name` become `src/repo_hygiene/cli_docs.rs`; the prose
   path beside `every_pinned_by_entry_names_a_test_its_file_defines` in the "How to use" section
   becomes `src/repo_hygiene/invariants.rs`; and the prose paths "the CLI-documentation scans in
   …" and "`control_reference_prose` in …" become `src/repo_hygiene/cli_docs.rs`.

**Files touched.** `src/repo_hygiene/artifacts.rs` (new), `src/repo_hygiene/cli_docs.rs` (new),
`src/repo_hygiene/invariants.rs` (new), `src/repo_hygiene.rs` (edited), `docs/invariants.md` (nine
path lines), `PLANS.md`.

**Acceptance criteria.**

- `src/repo_hygiene.rs` defines no `fn`, no `#[test]`, and no `use`; it contains its existing
  `//!` doc and the three `#[cfg(test)] mod` declarations, and nothing else.
- `src/repo_hygiene/artifacts.rs` defines exactly the two artifact tests and `scratch_dir`,
  `collect_backup_artifacts`, and `is_backup_artifact`; `src/repo_hygiene/cli_docs.rs` defines
  exactly the eight CLI/prose tests and `stale_cli_doc_claims`, `undocumented_flags`, `flag_set`,
  and `control_reference_prose`; `src/repo_hygiene/invariants.rs` defines exactly the eight pin
  tests and `sections_without_pinned_by_list`, `pinned_by_violations`, `stale_pin_violation`,
  `defines_test`, `has_test_attribute`, and `parse_pinned_entry`. Every moved test keeps its name
  and its assertions, helpers keep their bodies, and each test still resolves under the same
  module path (`repo_hygiene::tests::…`).
- `make test-one` with `TEST=backup_artifact`, `TEST=documents_the_cli_flags`,
  `TEST=prose_scan`, `TEST=stale_cli_claim`, `TEST=undocumented_flag`,
  `TEST=stays_a_summary`, and `TEST=pinned_by` each runs its tests and every one passes.
- `grep -n 'src/repo_hygiene.rs' docs/invariants.md` returns no hit, and the `Pinned by` bullets
  for the CLI/prose tests named above (with `the_readme_documents_the_cli_flags` appearing in two
  lists) cite `src/repo_hygiene/cli_docs.rs`.
- `make check` exits 0, including clippy, the rustdoc build, and the pin scan itself. No
  production code, test body, or other documentation file changes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`repo_hygiene` and `repo-hygiene`: the archive mentions the module only as the check that guards
earlier test moves, and no planned or open entry splits it. The waiting mapping/fields and
jump_file/rows plans touch other files, so this split is independent of both. Out of scope:
changing the `pub mod repo_hygiene;` declaration in `src/main.rs`, editing any assertion, merging
or renaming a test, adding a new hygiene check, and editing the archive mentions.

**Size.** About 650 lines of tests and helpers move unchanged, dedented one level, into three child
files of roughly 120, 240, and 300 lines; the parent keeps its module doc and gains three
`#[cfg(test)] mod` lines. The only authored lines in the change are the three child `//!` lines,
the three declarations, the per-file `use` lines, and the nine documentation paths — no test logic
is written or altered.

## Done
