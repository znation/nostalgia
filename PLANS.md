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

### Move the saved-list one-song append and its mirroring tests out of `save_list_tests.rs` into a focused `saved_list_song_append_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/save_list_tests.rs` (2,431 lines) mixes the save panel, signed-in save
sync, one-song appends, song moves, and renames. The one-song append is one contiguous block of
four tests: an append to a mirrored saved list posts the one song after the local append and
panel close, an unmirrored or signed-out append stays local, the failure report names the song
and list, and a failed mirrored append repairs the list's Apple Music copy through the same
create-then-delete resync. Move them verbatim into a focused module beside `save_list_tests.rs`,
paired with the existing `saved_list_song_removal_tests.rs`, so the append subject reads in one
place. No production code and no test-body changes.

**Approach and files.**

- `src/ui/tests/save_list_tests.rs`: cut the one contiguous block from the comment that begins
  "An append to a signed-in list with a recorded Apple Music id also adds the" immediately above
  `fn a_signed_in_append_to_a_mirrored_list_posts_the_song` through the closing brace of
  `a_failed_append_replaces_the_mirrored_lists_apple_music_copy`, which is immediately followed
  by the comment that begins "A move in a signed-out saved list's songs, shown in stored order,"
  above `moving_a_saved_lists_song_rewrites_its_stored_order`. The block holds these four tests
  in source order: `a_signed_in_append_to_a_mirrored_list_posts_the_song`,
  `an_append_to_an_unmirrored_or_signed_out_list_sends_no_request`,
  `append_failure_report_names_the_song_list_and_cause`, and
  `a_failed_append_replaces_the_mirrored_lists_apple_music_copy`. Nothing from the block stays
  behind, and it calls no helper defined in `save_list_tests.rs`: `signed_in_player_showing_songs`
  lives in `src/ui/tests/support.rs`.
- New `src/ui/tests/saved_list_song_append_tests.rs`: a `//!` doc naming the `ADD TO LIST` panel's
  one-song append to a saved list, its one mirrored request when the list has a recorded Apple
  Music id, and the failure repair, then `use super::*;`, followed by the moved block in source
  order. Every name the block uses — `StubTransport`, `signed_in_player_showing_songs`, `Message`,
  `update`, `task_output`, `assert_no_task`, `AppleMusicService`, `AppState`, `WinampPlayer`,
  `numbered_songs`, `CurrentView`, `Arc`, `Mutex`, and `handlers` — reaches it through
  `ui::tests`' own imports as it does in `saved_list_bulk_append_tests.rs`; the block's
  `crate::settings::SavedPlaylist`, `std::collections::BTreeMap`, and
  `crate::apple_music::AppleMusicError` paths are already fully qualified. The new file needs no
  further import.
- `src/ui/tests/mod.rs`: register `mod saved_list_song_append_tests;` between
  `mod saved_list_resolution_tests;` and `mod saved_list_song_removal_tests;`.
- `docs/invariants.md`: retarget the four pinned-by lines naming a moved test from
  `(in `src/ui/tests/save_list_tests.rs`)` to
  `(in `src/ui/tests/saved_list_song_append_tests.rs`)`:
  `a_signed_in_append_to_a_mirrored_list_posts_the_song`,
  `an_append_to_an_unmirrored_or_signed_out_list_sends_no_request`,
  `append_failure_report_names_the_song_list_and_cause`, and
  `a_failed_append_replaces_the_mirrored_lists_apple_music_copy`. The append guarantee prose
  names functions, not this file, so no prose changes.

**Files touched.** `src/ui/tests/save_list_tests.rs`, `src/ui/tests/saved_list_song_append_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/save_list_tests.rs` defines none of the four listed tests, and
  `src/ui/tests/saved_list_song_append_tests.rs` defines all four with their comments, `#[test]`
  attributes, names, inputs, and assertions unchanged; the diff removes nothing else from
  `save_list_tests.rs`.
- Test discovery lists the four tests under `ui::tests::saved_list_song_append_tests`;
  `make test-one TEST=saved_list_song_append` runs all four and passes; the suite stays green.
- Behavior is unchanged: with a signed-in player showing songs and a saved list `Mix` holding
  `song-9` with remote id `p.7`, selecting row 0 and submitting `mIX` closes the panel, appends
  `song-0` to `Mix` before the request, schedules `SavedListAppendSynced` naming `Mix` and
  `song-0`, and sends exactly one POST to
  `https://api.music.apple.com/v1/me/library/playlists/p.7/tracks` whose body is
  `{"data":[{"id":"song-0","type":"songs"}]}`; an unmirrored or signed-out append sends no
  POST; `append_failure_report("Mix", "song-0", auth error)` returns
  `appending song "song-0" to saved playlist "Mix" failed: HTTP 403: Forbidden`; and a failed
  mirrored append creates replacement `p.9` with the stored ids, records the new id before the
  cleanup removes old copy `p.7`.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/saved_list_song_append_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for the four test names, `saved_list_song_append`, and
`saved_list_append_tests`: no plan moves these tests, and no such module exists. `PLANS-DONE.md`'s
bulk-append split explicitly lists "the one-song append tests" as out of scope, and the
song-removal split moved removal tests, not these. The pending plans (saved-keymap in
`src/ui/shortcuts/tests.rs`, read-refusal guards in `src/settings/file_store/tests.rs`, and
add-group in `add_to_list_tests.rs`) touch other files. Out of scope: production code, the
save-panel, signed-in save-sync, song-move, and rename blocks, and the shared
`signed_in_player_showing_songs` helper, which stays in `support.rs`.

**Size.** Four tests (about 203 lines) moved verbatim, one module registration, one module doc,
and four documentation retargets — no production code and no test logic.

### Move the remote album and artist append tests out of `browse_context_tests.rs` into a focused `browse_context_remote_append_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/browse_context_tests.rs` (2,679 lines) mixes the menu's right-press and
epoch rules, the rows each level offers, what each row does, and the remote album/artist append
flow. The remote append flow is one contiguous block: `AddAlbumToListRemote` and
`AddArtistToListRemote` fetch the selected album or artist into the `ADD TO LIST` panel without
changing the view, report a failed or timed-out fetch instead of looking like an empty result,
no-op off the level, with no selection, or for an unknown name, and drop a reply that lands
after Back or another view. Move the block verbatim into a new module beside
`browse_context_tests.rs` so the remote fetch, its failure reports, and its epoch guard read in
one place. No production code and no test-body changes.

**Approach and files.**

- `src/ui/tests/browse_context_tests.rs`: cut the one contiguous block from the `#[test]`
  attribute immediately above `fn a_remote_album_append_fetches_the_selected_album_without_changing_the_view`
  through the closing brace of `an_album_append_reply_after_back_or_another_view_opens_no_panel`,
  which is immediately followed by the `#[test]` attribute above
  `fn an_open_row_plays_the_selected_song_and_closes_the_menu`. The block is immediately
  preceded by the end of `an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection`.
  It holds the `signed_in_failing_player` fixture between the two fetch tests and the failure
  tests, and these eight tests in source order:
  `a_remote_album_append_fetches_the_selected_album_without_changing_the_view`,
  `a_remote_artist_append_fetches_the_selected_artist_without_changing_the_view`,
  `a_failed_remote_album_append_fetch_is_reported_not_an_empty_album`,
  `a_failed_remote_artist_append_fetch_is_reported_not_an_empty_artist`,
  `a_remote_songs_to_add_reply_maps_an_error_and_a_timeout_to_the_report`,
  `a_remote_album_append_is_a_no_op_off_the_album_levels_with_no_row_or_an_unknown_name`,
  `a_remote_artist_append_is_a_no_op_off_artists_with_no_row_or_an_unknown_name`, and
  `an_album_append_reply_after_back_or_another_view_opens_no_panel`. The fixture is called only
  by the two failure tests, so nothing from the block stays behind.
- `src/ui/tests/browse_context_tests.rs`: change `fn songs_view(` and `fn album_list_mut(` to
  `pub(super) fn songs_view(` and `pub(super) fn album_list_mut(` because the moved block calls
  both and a sibling module cannot name them through the glob. Both stay in this file and keep
  serving the tests that remain; their bodies and signatures do not change.
- `src/ui/tests/mod.rs`: register `mod browse_context_remote_append_tests;` between
  `mod browse_context_tests;` and `mod browse_tests;`, keeping the declarations alphabetical.
- New `src/ui/tests/browse_context_remote_append_tests.rs`: a `//!` doc naming the coverage (the
  remote `add-album-to-list` and `add-artist-to-list` commands fetch the selected row's songs
  without changing the view, report a failed or timed-out fetch, no-op off the level or without
  a usable row or name, and drop a reply after Back or another view), then
  `use super::browse_context_tests::{album_list_mut, songs_view};` followed by `use super::*;`,
  then the moved fixture and tests verbatim in source order. Every other name the block uses
  (`test_player`, `update`, `Message`, `CurrentView`, `task_output`, `assert_ids`,
  `assert_no_task`, `sample_album`, `sample_artist`, `second_album_songs`, `stepping_songs`,
  `sign_in_session`, `StubTransport`, `AppleMusicService`, `AppState`, `Arc`, `Mutex`) resolves
  through `use super::*;`, because `src/ui/tests`' own imports and its `support::*` and
  `crate::test_support` globs are visible to its child modules. The new file needs no further
  import.
- `docs/invariants.md`: retarget every pinned-by line naming a moved test — the
  `an_album_append_reply_after_back_or_another_view_opens_no_panel` line, the
  `a_remote_album_append_fetches_the_selected_album_without_changing_the_view` and
  `a_remote_album_append_is_a_no_op_off_the_album_levels_with_no_row_or_an_unknown_name` lines,
  and the `a_failed_remote_album_append_fetch_is_reported_not_an_empty_album`,
  `a_failed_remote_artist_append_fetch_is_reported_not_an_empty_artist`, and
  `a_remote_songs_to_add_reply_maps_an_error_and_a_timeout_to_the_report` lines — from
  `(in `src/ui/tests/browse_context_tests.rs`)` to
  `(in `src/ui/tests/browse_context_remote_append_tests.rs`)`. The two artist fetch/no-op tests
  have no pinned-by line; the guarantee prose names commands, not this file, so no prose change.

**Files touched.** `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/browse_context_remote_append_tests.rs`, `src/ui/tests/mod.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/browse_context_tests.rs` defines neither `signed_in_failing_player` nor any of
  the eight listed tests, and `src/ui/tests/browse_context_remote_append_tests.rs` defines the
  fixture and all eight tests with their comments, `#[test]` attributes, names, inputs, and
  assertions unchanged; the diff removes nothing else from `browse_context_tests.rs` beyond the
  moved block and the two `pub(super)` markers.
- Test discovery lists the eight tests under `ui::tests::browse_context_remote_append_tests`;
  `make test-one TEST=browse_context_remote_append` runs them and passes; the suite stays green.
- Behavior is unchanged: on each of `Albums`, `AllAlbums`, and `RecentlyAdded` with `Commute`
  and album-1 selected, `AddAlbumToListRemote("commute")` changes no view, selection, showing
  row, songs list, panel state, or playback, and its reply is
  `AlbumSongsToAddRemoteLoaded { name: "commute", session, songs }` with ids
  `song-1`, `song-2`, `song-3`; on `Artists` with `Morning Drive` and artist-1 selected,
  `AddArtistToListRemote("morning drive")` changes nothing and replies with ids
  `song-1` through `song-4`; a failed album fetch reports
  `music-library fetch failed (adding album "First Record" (id "album-1") songs to saved list "Commute"): library lookup down`
  and appends nothing, and the artist twin reports its own context; both a returned error and a
  timeout map to `RemoteSongsToAddFailed`, the timeout naming its bound; each remote command is a
  no-op off its level, with no selected row, and for an unknown name; and a reply after Back or
  another view, or from a superseded generation, opens no panel and stores nothing.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/browse_context_remote_append_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for the eight test names, `signed_in_failing_player`,
and `browse_context_remote_append`: `PLANS-DONE.md` records the features that *added* these
remote append tests; no entry moves them, and no such module exists. `PLANS-DONE.md` also shows a
finished remote album/artist append plan that extended these tests in place. The pending plans
(the read-refusal guard move in `src/settings/file_store/tests.rs`, the saved-list one-song
append move in `save_list_tests.rs`, and the add-all route move in `add_to_list_tests.rs`) touch
other files. Out of scope: production code, the right-press, row-list, plain action-row,
add-album, add-group, and play-list blocks that remain in `browse_context_tests.rs`, and the
shared `songs_view` and `album_list_mut` helpers beyond the two `pub(super)` markers.

**Size.** Eight tests and one fixture (about 496 lines) moved verbatim, two visibility markers,
one module registration, one module doc, and six documentation retargets — no production code
and no test logic.

### Move the window docking tests out of `window_tests.rs` into a focused `window_dock_tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/window_tests.rs` (2,206 lines) mixes window ids and levels, position
save/restore, minimized and fullscreen move handling, launch clamps, title-bar actions, close
and quit waits, and the docking of secondary windows to the main window. The docking subject is
one contiguous block: two pure `snap_to_main` pins and six `window_move_checked` docking tests.
Move it verbatim, with the one helper only it calls, into a focused module beside
`window_tests.rs` so the snap geometry and dock rules read in one place. No production code and
no test-body changes.

**Approach and files.**

- `src/ui/tests/window_tests.rs`: cut the one contiguous block from the `#[test]` immediately
  above `fn snap_to_main_docks_each_side_at_the_distance_boundary` through the closing brace of
  `fn a_fullscreen_visualization_move_is_not_snapped`, which is immediately followed by the
  `#[test]` above `fn main_window_position_resolved_adopts_only_the_current_epoch`. The block
  holds these eight tests in source order:
  `snap_to_main_docks_each_side_at_the_distance_boundary`,
  `snap_to_main_leaves_a_point_just_beyond_the_distance_alone`,
  `a_near_playlist_window_docks_and_schedules_a_move`,
  `a_far_playlist_window_keeps_the_reported_point`,
  `a_shaded_playlist_window_docks_by_its_strip_height`,
  `a_shaded_main_window_is_a_14px_strip_for_docking`,
  `a_windowed_visualization_move_docks_to_the_main_window`, and
  `a_fullscreen_visualization_move_is_not_snapped`.
- Also cut the `window_moves` helper from later in `window_tests.rs` — its doc comment begins
  "The window moves a handler scheduled, drained to the stream's end" — because only four of the
  moved tests call it and no remaining test in `window_tests.rs` does. It uses only
  `await_or_timeout`, `TASK_TIMEOUT`, `iced_runtime`, `Task`, and `Message`, all reached through
  `use super::*;`.
- New `src/ui/tests/window_dock_tests.rs`: a `//!` doc naming the coverage (the pure
  `snap_to_main` boundary on each side, playlist and windowed-visualization docking with the
  scheduled flush move, shaded strip heights, and a fullscreen visualization move staying
  unsnapped and unsaved), then `use super::*;`, the moved `window_moves` helper, then the eight
  tests verbatim in source order. `player_with_window_id`, `update`, `Message`, `Task`, and
  `iced_runtime::task::into_stream` resolve through `use super::*;` exactly as they do in
  `window_tests.rs`; the block's `crate::ui::handlers::window::{WINDOW_SNAP_DISTANCE,
  snap_to_main}` paths are already fully qualified. The new file needs no further import.
- `src/ui/tests/mod.rs`: register `mod window_dock_tests;` immediately before `mod window_tests;`
  in the alphabetical list.
- `docs/invariants.md`: retarget the eight `**Pinned by.**` lines in the `## Window docking`
  section that name a moved test from `(in `src/ui/tests/window_tests.rs`)` to
  `(in `src/ui/tests/window_dock_tests.rs`)`: the two `snap_to_main_…` tests, the three
  playlist-dock tests, and the three visualization-dock tests. The remaining three pins in that
  section (`window_moved_stores_the_playlist_and_main_positions_independently`,
  `main_window_position_resolved_adopts_only_the_current_epoch`, and
  `window_id_resolved_queries_the_main_window_position`) stay and keep citing `window_tests.rs`.
  The guarantee prose names functions, not this file, so no prose changes.

**Files touched.** `src/ui/tests/window_tests.rs`, `src/ui/tests/window_dock_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines none of the eight listed tests and no `window_moves`,
  and `src/ui/tests/window_dock_tests.rs` defines all eight tests and `window_moves` with their
  comments, `#[test]` attributes, names, inputs, and assertions unchanged; the diff removes
  nothing else from `window_tests.rs`.
- Test discovery lists the eight tests under `ui::tests::window_dock_tests`;
  `make test-one TEST=window_dock` runs all eight and passes; the suite stays green.
- Behavior is unchanged: `snap_to_main` docks a 550×320 window flush to the main window's right,
  left, bottom, and top edges when its near edge is exactly `WINDOW_SNAP_DISTANCE` away and
  leaves the point alone one pixel beyond; a near playlist move stores and schedules the flush
  point while a far one stores its reported point and schedules nothing; a shaded playlist docks
  at y=186 against a main window at y=200, a shaded main docks a playlist at y=214 against the
  same point, a windowed visualization docks to the main window, and a fullscreen visualization
  move stores no position and schedules no action.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/window_dock_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for `window_dock`, `window_moves`, and the eight test
names: no such module or split exists. `PLANS-DONE.md` mentions `snap_to_main` only as the
production helper a past feature added, not as a test move. The waiting plans touch
`save_list_tests.rs`, `add_to_list_tests.rs`, and `browse_context_tests.rs`; the read-guards split
that just merged touched `src/settings/file_store/tests.rs`. None touches `window_tests.rs`, so
this split runs alongside them. Out of scope: production code, the position save/restore,
minimized-move, fullscreen-move, launch-clamp, title-bar, and close/quit blocks of
`window_tests.rs`, and the three docking pins that stay behind.

**Size.** Eight tests plus one helper (about 200 lines) moved verbatim, one module registration,
one module doc, and eight documentation retargets — no production code and no test logic.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
