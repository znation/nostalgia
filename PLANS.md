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

### Move the remaining save-merge and render-reuse tests out of `src/settings/file_store/tests.rs` into the existing `save_merge.rs` module (planned 2026-12-12 by the plan role)

**Goal.** The finished `save_merge.rs` split moved nine tests about two stores changing one file,
but deliberately left the five tests that finish that subject in the parent
`src/settings/file_store/tests.rs`: the last-played URL merging as another field, reusing the
unchanged render, skipping the merge when the file still holds this store's own write, merging
again after another store rewrites it, and rendering the merged snapshot when a real merge
happens. Move those five into `src/settings/file_store/tests/save_merge.rs` so every save-merge
guarantee reads in one module. No production code and no test-body changes beyond the
module-relative path below.

**Ground truth verified this run.** The five tests are the file's tail. The block starts at the
comment "// The last-played URL is one of the fields a save merges with the file, like"
immediately after the closing brace of
`file_store_recovers_when_the_settings_directory_cannot_be_created`, and runs to the end of the
file. In source order it holds
`a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded`,
`a_save_with_nothing_to_merge_renders_the_snapshot_once`,
`a_save_whose_file_still_holds_this_stores_write_skips_the_merge`,
`a_save_after_another_store_rewrote_the_file_merges_again`, and
`a_save_that_merges_another_store_renders_the_merged_snapshot`. The block defines no helper and
has no module-level or body-local `use`. `Settings`, `FileStore`, and `scratch_dir` reach a child
module through `use super::*;`, which `save_merge.rs` already has. The two tests
`a_save_whose_file_still_holds_this_stores_write_skips_the_merge` and
`a_save_after_another_store_rewrote_the_file_merges_again` each call `super::merge_count()`
twice; in `src/settings/file_store/tests.rs` that names the `pub(super)` `merge_count` defined in
`src/settings/file_store.rs`, while from `tests::save_merge` the same item is
`super::super::merge_count()`. `crate::settings::text::render_count()` is absolute and needs no
change. `src/settings/file_store/tests/save_merge.rs` currently ends with the closing brace of
`a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone`.

**Approach and files.**

1. `src/settings/file_store/tests/save_merge.rs`: append the five tests after the closing brace
   of `a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone`, with their comments,
   `#[test]` attributes, signatures, and bodies unchanged except that the four
   `super::merge_count()` calls become `super::super::merge_count()`. Extend the `//!` doc so it
   also names the last-played URL field, reusing an unchanged render, and skipping the merge for
   this store's own last write.
2. `src/settings/file_store/tests.rs`: cut the block from the comment above
   `a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded` through the end
   of the file, so the file ends after the closing brace of
   `file_store_recovers_when_the_settings_directory_cannot_be_created`. No `mod` declaration
   changes; `mod save_merge;` already exists.
3. `docs/invariants.md`: in the merge paragraph, retarget the sentence citing
   `a_save_with_nothing_to_merge_renders_the_snapshot_once` and
   `a_save_that_merges_another_store_renders_the_merged_snapshot` from
   `src/settings/file_store/tests.rs` to `src/settings/file_store/tests/save_merge.rs`, and
   retarget the sentence citing `a_save_whose_file_still_holds_this_stores_write_skips_the_merge`
   and `a_save_after_another_store_rewrote_the_file_merges_again` the same way. The
   last-played-URL sentence cites its test without a path; leave it and the guarantee wording
   unchanged. No Pinned-by bullet names any of the five tests, so none needs a new path.

**Files touched.** `src/settings/file_store/tests.rs`,
`src/settings/file_store/tests/save_merge.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/settings/file_store/tests/save_merge.rs` defines the five tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged apart from the four
  `super::super::merge_count()` paths, and `src/settings/file_store/tests.rs` defines none of
  them and now ends after `file_store_recovers_when_the_settings_directory_cannot_be_created`;
  its diff removes nothing else.
- Test discovery lists each moved test once under `settings::file_store::tests::save_merge` with
  its original leaf name; `make test-one TEST=save_merge` runs them and passes, and the tests
  left in `src/settings/file_store/tests.rs` still run under `make test-one TEST=file_store`.
- Behavior is unchanged: a last-played URL one store records survives another store's later
  save beside that store's balance change; a second identical save renders the snapshot once;
  a save over the store's own unchanged file skips the merge and still writes a changed volume;
  after another store rewrites the file, the next save merges and keeps both players' changes;
  and a save merging a newer value renders first and merged snapshots and keeps both values.
- Both retargeted prose citations in `docs/invariants.md` name
  `src/settings/file_store/tests/save_merge.rs`; the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; `make check` exits 0; production
  code, `docs/usage.md`, the other `file_store` test modules, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/file_store/` for the five test names and `save_merge`:
no Planned or pending entry moves these tests, and the finished `save_merge.rs` plan lists them
only as staying merge tests (its "Out of scope"), so this move continues that subject rather
than repeating it. The in-flight changes edit `src/settings/cache/tests.rs`, `src/ipc/tests/`,
and `src/ui/tests/support.rs`; none edits `src/settings/file_store/tests.rs` or its child
modules. Out of scope: production code, the already-split
`path_resolution.rs`/`privacy.rs`/`read_guards.rs`/`report_text.rs` modules, every other test in
`tests.rs`, `varied_settings`, and any assertion or wording change.

**Size.** About 158 lines of tests and comments moved verbatim, four module-relative path
rewrites, one module-doc sentence, and two prose path swaps in the invariants — no production
code and no test logic.

### Move the last-played-URL tests out of `src/ui/tests/play_url_tests.rs` into a focused `play_url_last_played_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/play_url_tests.rs` (786 lines) covers the OPTIONS `Play URL...` row and the
panel's submit path. One subject sits at its tail: the last-played URL a successful submit records
and a reopened panel seeds its box with — seeded on open, recorded on success, and left alone by a
refusal, a stale session, or a superseded play. Move that contiguous block verbatim into a new
sibling `src/ui/tests/play_url_last_played_tests.rs`, leaving the panel, submit, settle, readout,
and remote-URL tests behind. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous at the file's tail: it starts at the
comment `// Opening the panel seeds the box with the last URL a successful play` above
`opening_the_play_url_panel_seeds_the_last_played_url`, immediately after the closing brace of
`a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`, and runs through the
closing brace of `a_url_superseded_by_a_newer_play_records_nothing`, the file's last item. In source
order it holds five tests: `opening_the_play_url_panel_seeds_the_last_played_url`,
`a_successful_submit_records_the_last_played_url`,
`a_failed_submit_keeps_the_previous_last_played_url`,
`a_stale_success_does_not_record_the_last_played_url`, and
`a_url_superseded_by_a_newer_play_records_nothing`. The block holds no `use`, `const`, `static`,
`macro_rules!`, or helper of its own; it keeps the comments and `#[test]` attributes above each
test. Four of the five call the file's local helper `player_with_play_url_open` (only
`opening_the_play_url_panel_seeds_the_last_played_url` uses `test_player` instead), and that helper
stays in `play_url_tests.rs` because the remaining tests use it too. Every other name the block
uses — `test_player`, `update`, `Message`, `task_output`, `futures`, and `RequestGeneration` —
arrives through `use super::*;` from `src/ui/tests/mod.rs`; `Ordering` is a file-scope import in
`play_url_tests.rs`, used by `a_stale_success_does_not_record_the_last_played_url`.
`docs/invariants.md` names the five in the Play URL section's Pinned-by list and names
`a_url_superseded_by_a_newer_play_records_nothing` again in that section's guarantee prose; no
other section cites them (grepped).

**Approach and files.**

1. `src/ui/tests/play_url_tests.rs`: cut the block from the comment above
   `opening_the_play_url_panel_seeds_the_last_played_url` through EOF, plus the blank line before
   that comment. Change the local helper's signature from `fn player_with_play_url_open` to
   `pub(super) fn player_with_play_url_open` so the sibling module can import it; keep its body and
the file's `//!` doc unchanged.
2. Create `src/ui/tests/play_url_last_played_tests.rs`: a `//!` doc naming the subject (the
   last-played URL recorded by a successful submit and seeded into a reopened panel, including the
   refusal, stale-session, and superseded-play cases), then `use std::sync::atomic::Ordering;`,
   `use super::*;`, `use super::play_url_tests::player_with_play_url_open;`, then the five tests
   with their comments, attributes, and bodies unchanged.
3. `src/ui/tests/mod.rs`: add `mod play_url_last_played_tests;` immediately before
   `mod play_url_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the five Pinned-by bullets above the moved tests and the one
   prose parenthetical naming `a_url_superseded_by_a_newer_play_records_nothing` from
   `src/ui/tests/play_url_tests.rs` to `src/ui/tests/play_url_last_played_tests.rs`. No guarantee
   wording changes.

**Files touched.** `src/ui/tests/play_url_tests.rs`, `src/ui/tests/play_url_last_played_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/play_url_last_played_tests.rs` defines exactly the five named tests in source order,
  with their comments, `#[test]` attributes, inputs, and assertions unchanged.
- `src/ui/tests/play_url_tests.rs` defines none of the five; its diff removes nothing beyond the
  moved block and changes only the helper's visibility; it still defines
  `player_with_play_url_open`, the OPTIONS-row and panel tests, the submit and readout tests, the
  settle/session tests, the remote-URL tests, and
  `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`.
- `src/ui/tests/mod.rs` declares `mod play_url_last_played_tests;` immediately before
  `mod play_url_tests;` and adds nothing else.
- `docs/invariants.md`'s diff changes exactly those six test-path references and no other text.
- `make check` exits 0; test discovery lists each moved test once under
  `ui::tests::play_url_last_played_tests` with its original leaf name; `make test-one
  TEST=play_url_last_played_tests` runs the five and passes; `make test-one TEST=play_url_tests`
  runs what remains and passes.
- Production code, `docs/usage.md`, the screenshots, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `play_url_last_played_tests`, `last_played_tests`, and each of the five
moved test names: no Planned entry and no Done entry moves these tests, and no such module exists.
The pending changes edit `src/settings/cache/` (the location split) and add a `file_store`
save-merge plan; neither edits `src/ui/tests/play_url_tests.rs` or `src/ui/tests/mod.rs`. Out of
scope: the panel-open tests, the submit and position-readout tests, the settle and session-epoch
tests, the remote-URL tests, `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`,
and `last_play_url`'s production path.

**Size.** About 125 lines of tests and comments moved verbatim, one module doc, two `use` lines, one
visibility change, one `mod` declaration, and six path edits in `docs/invariants.md` — no production
code, no test logic, and no fixture change.

## Done
