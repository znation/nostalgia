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

### Move the worker's loaded-preview query tests out of `src/audio/tests/worker.rs` into a focused `preview_queries.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (1,589 lines) still mixes the worker's command loop with the
answers it gives about a loaded preview. Fifteen tests and their two helpers share one subject —
what a loaded `RecordingPlayer` reports for Position, Duration, PlaybackFormat, Spectrum, and
Finished (and `None` when nothing is loaded), and that Stop drops the player — so move them
verbatim into a new sibling `src/audio/tests/preview_queries.rs`. The production-player meter and
finished tests (`loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing`,
`append_records_the_appended_source_through_the_players_meter`,
`rodio_player_reports_finished_only_after_its_appended_preview_drains`,
`a_paused_preview_reports_unfinished`) stay in `worker.rs`; they drive `RodioPlayer` directly rather
than the worker's query dispatch. No production code and no test body changes.

**Ground truth verified this run.** The tests move as two blocks with a source-order gap where the
four production-player tests stay. Block A starts at the comment "// A position query with a player
installed must answer from that player." above `position_query_returns_the_loaded_players_position`
and ends at the closing brace of `playback_format_query_reports_none_when_nothing_is_loaded`,
immediately before the comment above
`loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing`. Block B starts at the comment
"// A spectrum query with a player installed must answer from that player, the" above
`spectrum_query_returns_the_loaded_players_spectrum` and ends at the closing brace of
`stop_removes_the_player_so_a_finished_query_reports_none`, immediately before the comment above
`a_failed_preview_leaves_no_position_to_report`. In source order the fifteen tests are the nine in
block A — `position_query_returns_the_loaded_players_position`,
`a_seek_is_reflected_by_the_next_position_query`, `seek_to_command_reaches_the_loaded_player`,
`duration_query_returns_the_loaded_players_duration`,
`duration_query_reports_none_when_nothing_is_loaded`,
`a_pause_keeps_the_loaded_player_reporting_its_position`,
`position_query_reports_none_when_nothing_is_loaded`,
`playback_format_query_returns_the_loaded_players_format`,
`playback_format_query_reports_none_when_nothing_is_loaded` — then the six in block B:
`spectrum_query_returns_the_loaded_players_spectrum`,
`finished_query_returns_the_loaded_players_finished_state`,
`finished_query_reports_none_when_nothing_is_loaded`,
`spectrum_query_reports_none_when_nothing_is_loaded`,
`stop_removes_the_player_so_a_spectrum_query_reports_none`, and
`stop_removes_the_player_so_a_finished_query_reports_none`. Both blocks call
`assert_unloaded_query_reports_none` and `query_after_play`, the two helpers defined at the top of
`worker.rs` (their only call sites are inside these two blocks), so those helpers move too. Every
other name — `serve_commands`, `recording_players_without_queue`, `RecordingPlayer`, `test_spectrum`,
`SpectrumMeter`, `PlaybackFormat`, `AppleMusicError`, and the rest — comes from
`src/audio/tests/mod.rs` through `use super::*;`, exactly as `failed_fetch.rs` and `preload.rs`
resolve theirs.

**Approach and files.**

1. Create `src/audio/tests/preview_queries.rs`: a `//!` doc naming the subject (the worker's
   answers about a loaded preview — its position, duration, format, spectrum, and finished state,
   the `None` answer with nothing loaded, and Stop dropping the player), then `use super::*;`, then
   the two helper comment blocks and definitions in their current order, then block A and block B
   with every comment, `#[test]`, and body unchanged.
2. `src/audio/tests/worker.rs`: cut both blocks and the two helpers, leaving the four
   production-player tests, `a_failed_preview_stops_the_previous_player`,
   `a_new_preview_replaces_the_previous_player_at_the_remembered_volume`,
   `transport_volume_and_balance_commands_drive_the_installed_player`,
   `a_seek_while_stopped_reaches_no_player`, and every remaining test in place.
3. `src/audio/tests/mod.rs`: register `mod preview_queries;` between `mod preview_download;` and
   `mod preview_stream;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the fourteen Pinned-by bullets that name a moved test and cite
   `src/audio/tests/worker.rs` to cite `src/audio/tests/preview_queries.rs`:
   `position_query_reports_none_when_nothing_is_loaded`,
   `a_seek_is_reflected_by_the_next_position_query`,
   `a_pause_keeps_the_loaded_player_reporting_its_position`,
   `playback_format_query_returns_the_loaded_players_format`,
   `playback_format_query_reports_none_when_nothing_is_loaded`,
   `seek_to_command_reaches_the_loaded_player`,
   `duration_query_returns_the_loaded_players_duration`,
   `duration_query_reports_none_when_nothing_is_loaded`,
   `spectrum_query_returns_the_loaded_players_spectrum`,
   `spectrum_query_reports_none_when_nothing_is_loaded`,
   `stop_removes_the_player_so_a_spectrum_query_reports_none`,
   `finished_query_returns_the_loaded_players_finished_state`,
   `finished_query_reports_none_when_nothing_is_loaded`, and
   `stop_removes_the_player_so_a_finished_query_reports_none`.
   `position_query_returns_the_loaded_players_position` has no pin. Every other
   `src/audio/tests/worker.rs` bullet in that file still names a test that stays.

**Acceptance criteria.**

- `src/audio/tests/preview_queries.rs` defines exactly the fifteen tests and the two helpers above
  with their comments, attributes, inputs, and assertions unchanged; `src/audio/tests/worker.rs`
  defines none of them and still defines the four production-player tests, the failed-preview,
  remembered-volume, transport-command, and seek-while-stopped tests, and its remaining tests.
- Test discovery lists each moved test once under `audio::tests::preview_queries` with its original
  leaf name; `make test-one TEST=preview_queries` runs them and passes; the tests that stay in
  `worker.rs` still run and pass.
- Every Pinned-by bullet for a moved test cites `src/audio/tests/preview_queries.rs`, and no
  remaining pin cites `src/audio/tests/worker.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/audio/tests/` for the fifteen test names and for `preview_queries`: no Planned or Done entry
moves these tests, no `preview_queries.rs` exists, and the landed `failed_fetch`, `preload`, and
`device_switch` splits took other subjects from `worker.rs`. The pending plans and changes touch
`src/apple_music/rest/tests/library.rs`, `src/settings/tests.rs`, and
`src/apple_music/tests/browse_rest.rs`; none edits `src/audio/tests/worker.rs` or its `mod.rs`. Out
of scope: the four production-player meter/finished tests, `a_failed_preview_leaves_no_position_to_report`
and the later download/supersession group, and all production code.

**Size.** About 330 lines of tests and helpers moved verbatim, one module doc and declaration, and
fourteen Pinned-by paths — no production code, no test logic, and no fixture change.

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
