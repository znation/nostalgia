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

### Move the Edit note and remote note tests out of `src/ui/tests/file_info_tests.rs` into a focused `note_editing_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/file_info_tests.rs` (862 lines) mixes the File info panel and current-track
resolution with the note flows. Nine tests and the one constant they import share one subject — the
Edit note box's open/type/submit/close flow and the remote set-note/clear-note commands — so move
them verbatim into a new sibling `src/ui/tests/note_editing_tests.rs`. The artwork retry test and the
panel/resolution tests stay in `file_info_tests.rs`. No production code and no test body changes.

**Ground truth verified this run.** The tests move as two blocks with a source-order gap where the
artwork test stays. Block A starts at the comment "// The Edit note flow saves the typed note for
the File info panel's track and" above `edit_note_saves_and_draws_the_note` and ends at the closing
brace of `note_remote_commands_are_noops_without_a_target`, immediately before the comment "// A
network blip while the cover is being fetched must not suppress it for the". In source order its
tests are `edit_note_saves_and_draws_the_note`,
`note_edit_submit_refuses_a_line_break_and_saves_nothing`,
`edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it`,
`closing_the_note_edit_box_returns_to_the_file_info_panel`,
`set_note_remote_saves_the_selected_rows_note_without_opening_the_panel`,
`set_note_remote_falls_back_to_the_current_track`,
`clear_note_remote_removes_only_the_targets_note_and_is_idempotent`, and
`note_remote_commands_are_noops_without_a_target`. Block B starts at the comment "// The box is
bound to the song it opened for: the current track ending (a new" above
`a_note_saved_after_a_track_advance_stays_with_the_song_the_box_named` and runs to the end of the
file; it is the last test in the file. `a_transient_artwork_failure_is_retried_on_a_reopen_and_a_permanent_one_is_not`
stays between the blocks.

The file's only non-`super` import, `use crate::ui::views::NOTE_EDIT_LINE_BREAK_NOTE;`, is used only
inside `note_edit_submit_refuses_a_line_break_and_saves_nothing` (in its expected submit and in its
rendered refusal text), so it moves to the new file. Every fixture the moved tests call —
`test_player`, `seed_current_title`, `update`, `assert_no_task`, the row/state helpers — comes from
`src/ui/tests/mod.rs` through `use super::*;`, exactly as the remaining `file_info_tests.rs` tests
resolve theirs. `file_info_tests.rs` defines no local helper function.

**Approach and files.**

1. Create `src/ui/tests/note_editing_tests.rs`: a `//!` doc naming the subject (the Edit note box's
   open, prefill, line-break refusal, save, delete, and close flow, and the remote set-note and
   clear-note commands including the selected-row fallback and the no-target no-op), then
   `use super::*;`, then `use crate::ui::views::NOTE_EDIT_LINE_BREAK_NOTE;`, then block A and block B
   with every comment, `#[test]`, and body unchanged.
2. `src/ui/tests/file_info_tests.rs`: cut both blocks and the moved import, leaving the artwork
   retry test and the panel, overlay, resolution, marquee, and skip-work tests in place; the file
   keeps its `use super::*;`.
3. `src/ui/tests/mod.rs`: register `mod note_editing_tests;` between `mod named_preset_tests;` and
   `mod options_menu_tests;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the Pinned-by bullets that name a moved test and cite
   `src/ui/tests/file_info_tests.rs` to cite `src/ui/tests/note_editing_tests.rs`:
   `note_edit_submit_refuses_a_line_break_and_saves_nothing` (cited twice — once in the note/settings
   section and once in the File info section), `edit_note_saves_and_draws_the_note`,
   `edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it`,
   `closing_the_note_edit_box_returns_to_the_file_info_panel`,
   `set_note_remote_saves_the_selected_rows_note_without_opening_the_panel`,
   `set_note_remote_falls_back_to_the_current_track`,
   `clear_note_remote_removes_only_the_targets_note_and_is_idempotent`,
   `note_remote_commands_are_noops_without_a_target`, and
   `a_note_saved_after_a_track_advance_stays_with_the_song_the_box_named`.
   `a_transient_artwork_failure_is_retried_on_a_reopen_and_a_permanent_one_is_not` keeps its
   `file_info_tests.rs` pin, and the prose that names
   `current_track_resolved_resets_the_marquee_and_drops_a_title_drag` is unchanged. The comment in
   `src/ui/views/tests/file_info.rs` that names
   `edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it` names only the test, not a
   path, so it needs no edit.

**Acceptance criteria.**

- `src/ui/tests/note_editing_tests.rs` defines exactly the tests above with their comments,
  attributes, inputs, and assertions unchanged; `src/ui/tests/file_info_tests.rs` defines none of
  them and still defines
  `a_transient_artwork_failure_is_retried_on_a_reopen_and_a_permanent_one_is_not` and every other
  test it has today.
- Test discovery lists each moved test once under `ui::tests::note_editing_tests` with its original
  leaf name; `make test-one TEST=note_editing_tests` runs them and passes; the tests that stay in
  `file_info_tests.rs` still run and pass under `make test-one TEST=file_info_tests`.
- Every Pinned-by bullet for a moved test cites `src/ui/tests/note_editing_tests.rs`, and no
  remaining pin cites `src/ui/tests/file_info_tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, fixtures, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/ui/tests/` for the moved test names and for `note_editing_tests`: no Planned or Done entry
moves them, no `note_editing_tests.rs` exists, and the earlier `file_info_tests` moves only pulled
in the root-view wiring and panel rendering tests. The pending `stale_replies_tests` plan also
adds a declaration to `src/ui/tests/mod.rs`, but between `mod spectrum_tests;` and
`mod stepping_tests;`, far from this insertion; the in-flight `browse_rest_search` and
`preview_queries` splits touch `src/apple_music/tests/` and `src/audio/tests/`, not this file. Out
of scope: the artwork retry test, the panel/overlay/resolution/marquee tests, and all production
code.

**Size.** About 340 lines of tests moved verbatim, one module doc, one moved import, one module
declaration, and ten Pinned-by paths — no production code, no test logic, and no fixture change.

### Move the request-generation stale-reply tests out of `src/ui/tests/loading_tests.rs` into a focused `stale_replies_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/loading_tests.rs` (741 lines) still mixes the `await_or_timeout` bound,
the request-generation stale-reply guards, the boot/load/retry tests, and the
`fetch_into`/`play_into` mapping tests. Seven contiguous tests share one subject: a reply that
completes after a newer request has replaced its list or track must be dropped, at whichever
check catches it. Move them verbatim into a new sibling `src/ui/tests/stale_replies_tests.rs`,
so that guarantee reads in one place. No production code and no test-body changes; the
`await_or_timeout` pair above the block, the boot/load/retry group, and the
`fetch_into`/`play_into` tests below it all stay in the parent.

**Ground truth verified this run.** The block is contiguous. It starts at the comment beginning
"// A browse reply can complete out of order: the user picks artist-1, then" above
`a_slow_stale_browse_reply_does_not_overwrite_the_newer_list` and ends at the closing brace of
`a_slow_stale_play_does_not_overwrite_the_newer_track`, immediately before the `#[tokio::test]`
attribute of `boot_schedules_loading_the_artist_list` (about 327 lines). In source order the
seven tests are `a_slow_stale_browse_reply_does_not_overwrite_the_newer_list`,
`a_slow_stale_browse_failure_does_not_overwrite_the_newer_list_or_error`,
`a_reply_superseded_between_the_mapper_and_update_is_not_stored`,
`a_stale_songs_reply_superseded_before_update_is_not_stored`,
`a_stale_albums_reply_superseded_before_update_is_not_stored`,
`stale_flat_list_replies_superseded_before_update_are_not_stored` (which defines the local
`assert_list_rechecks_its_generation!` macro), and
`a_slow_stale_play_does_not_overwrite_the_newer_track`. The block defines no other helper or
fixture. Its two browse tests call `assert_stale_album_reply_is_dropped`, a
`pub(super)` helper in `src/ui/tests/support.rs`; every other name — `test_player`, `update`,
`Message`, `task_output`, `drive_task`, `fetch_into`, `sample_library`, `sample_artist`,
`sample_playlist`, `stepping_songs`, `Artist` — resolves through the parent's `use super::*;`,
which re-exports the support glob. The block carries no `use` statement of its own. The
parent's `use crate::apple_music::AppleMusicError;` line is used only by the `fetch_into`
failure tests that stay, so it stays too.

**Approach.**
1. Create `src/ui/tests/stale_replies_tests.rs`: a `//!` doc naming the subject (a browse or
   play reply that outlives the request that issued it is dropped — on the executor thread, at
   the UI-thread store, or by the playback counter — so it cannot overwrite a newer list or
   track), then `use super::*;`, then the seven tests in source order with every comment,
   attribute, input, and assertion unchanged.
2. `src/ui/tests/loading_tests.rs`: cut from the comment above
   `a_slow_stale_browse_reply_does_not_overwrite_the_newer_list` through the closing brace of
   `a_slow_stale_play_does_not_overwrite_the_newer_track`. Keep the `await_or_timeout` tests
   above, `boot_schedules_loading_the_artist_list` and everything below it, and both `use`
   lines.
3. `src/ui/tests/mod.rs`: register `mod stale_replies_tests;` between
   `mod spectrum_tests;` and `mod stepping_tests;`, keeping the one-per-line module list
   alphabetical.
4. `docs/invariants.md`: retarget the seven Pinned-by lines that name a moved test. Six are in
   `## Browse reply freshness`:
   `a_slow_stale_browse_reply_does_not_overwrite_the_newer_list`,
   `a_slow_stale_browse_failure_does_not_overwrite_the_newer_list_or_error`,
   `a_reply_superseded_between_the_mapper_and_update_is_not_stored`,
   `a_stale_songs_reply_superseded_before_update_is_not_stored`,
   `a_stale_albums_reply_superseded_before_update_is_not_stored`, and
   `stale_flat_list_replies_superseded_before_update_are_not_stored`. The seventh is the second
   pin for `stale_flat_list_replies_superseded_before_update_are_not_stored` in
   `## Browse hierarchy`, where the flat-list levels' stale-press behavior is described. All
   seven now cite `src/ui/tests/stale_replies_tests.rs`.
   `a_slow_stale_play_does_not_overwrite_the_newer_track` has no Pinned-by line. The three other
   `loading_tests.rs` pins — `retry_browse_list_refetches_the_failed_flat_list_in_place`,
   `play_into_maps_a_hanging_play_to_a_completed_message`, and
   `play_into_reports_a_failed_play_and_still_completes` — name tests that stay, so they keep
   citing `src/ui/tests/loading_tests.rs`. The guarantee prose names functions and messages,
   not this file, so no prose changes.

**Acceptance criteria.**
- `src/ui/tests/stale_replies_tests.rs` defines exactly the seven tests above with their
  comments, `#[test]`/`#[tokio::test]` attributes, inputs, and assertions unchanged, in source
  order; `src/ui/tests/loading_tests.rs` defines none of them and its diff removes nothing
  beyond the moved block and adds no import.
- Test discovery lists each moved test once under `ui::tests::stale_replies_tests` with its
  original leaf name; `make test-one TEST=stale_replies_tests` runs them and passes, and the
  tests that stay — including the `await_or_timeout` pair,
  `boot_schedules_loading_the_artist_list`, `retry_browse_list_refetches_the_failed_flat_list_in_place`,
  and the `fetch_into`/`play_into` group — still run and pass under
  `make test-one TEST=loading_tests`.
- All seven Pinned-by lines for the moved tests cite `src/ui/tests/stale_replies_tests.rs`; no
  Pinned-by line cites `src/ui/tests/loading_tests.rs` for a moved test, and the three pins for
  tests that stay still cite it, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes.
- `make check` exits 0; production code, `src/ui/tests/support.rs`, `docs/usage.md`, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for each of the seven test names and for
`stale_replies_tests`: no Planned or Done entry moves these tests, no such module exists, and
the landed `loading_tests.rs` split took the session-changed reply guards, not this group. The
pending changes (`preview_queries` in `src/audio/tests/`, `resume_and_notes` in
`src/settings/tests.rs`, and the in-flight `browse_rest_search` in `src/apple_music/tests/`)
touch other files; none edits `src/ui/tests/`. Out of scope: the `await_or_timeout`, boot/load,
retry, and `fetch_into`/`play_into` tests that stay in `loading_tests.rs`, and all production
code.

**Size.** About 327 lines of tests moved verbatim, one module doc and declaration, and seven
Pinned-by paths — no production code, no test logic, and no fixture change.

## Done
