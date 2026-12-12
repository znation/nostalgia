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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

### Play an album from its browse row's context menu with a `Play album` row (planned 2026-12-12 by the plan role)

**Goal.** The album lists (`Albums`, `All Albums`, and `Recently Added`) can only open an album
and then require selecting and opening its first song; the browse context menu offers no direct
play. Add a `Play album` row directly after `Open` on those three album levels. Choosing it
loads the clicked album's songs into the shared `Songs` view and starts the album's first song,
exactly as opening the album and opening its first row do: the first song becomes current and
plays, the Now Playing bar names it, and Back returns to the album list the play came from. The
row appears on no other level, adds no remote command or key binding, and changes no setting or
other list. An album whose fetch answers no songs opens the empty Songs view and plays nothing; a
failed fetch shows the same report or cached rows as `Open` and plays nothing; a reply that
arrives after the user has left the Songs view is dropped and plays nothing.

**Approach.**

- `src/ui/message/context.rs`: add `BrowseContextAction::PlayAlbum`, documented as the album
  levels' direct play that dispatches `Message::PlayAlbumSelected` and is never drawn elsewhere.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, push a `Play album` row directly
  after `Open` when `view` is `Albums`, `AllAlbums`, or `RecentlyAdded`; in
  `browse_context_action`, map `BrowseContextAction::PlayAlbum` to
  `Message::PlayAlbumSelected`.
- `src/ui/message.rs`: add `PlayAlbumSelected` and `AlbumPlaybackLoaded(Vec<Song>)` beside
  `AlbumSelected` and `SongsLoaded`, each documented as the album play's request and reply.
- `src/ui/handlers/browse/selection.rs`: extract the album fetch shared by `album_selected` into
  an `album_songs(player, epoch, index, play_first)` helper that keeps today's three-way
  `all_albums`/`recently_added`/`albums` resolution, sets `songs_origin`, switches to `Songs`,
  and calls `fetch_level_at_top` with `Message::AlbumPlaybackLoaded` when `play_first` and
  `Message::SongsLoaded` otherwise. `album_selected` calls it with `false`. Add
  `play_selected_album(player)`: read the showing album list's selected row and epoch (a
  non-album view or no selection schedules nothing), then call the helper with `true`.
- `src/ui/handlers/browse/fetch.rs`: add `album_playback_loaded(player, songs)`; store the rows
  through the same `store_songs` and browse-cache path `songs_loaded` uses, then, while the list
  is non-empty, dispatch the existing `handlers::playback::track_selected` for the songs list's
  current epoch and row 0, so playback, the preview URL, and the Now Playing recording stay on
  the same path as a row press. An empty list returns no task. Add
  `Message::AlbumPlaybackLoaded(_)` to `browse_reply_current` with the guard
  `player.songs.is_current(issued) && player.current_view == CurrentView::Songs`, so a reply
  after Back or after another view is showing is dropped instead of storing or playing.
- `src/ui/mod.rs`: dispatch `Message::PlayAlbumSelected` to
  `handlers::browse::selection::play_selected_album` and `Message::AlbumPlaybackLoaded(songs)` to
  `handlers::browse::fetch::album_playback_loaded`.
- Tests: `src/ui/tests/browse_context_tests.rs` updates
  `context_rows_for_lists_each_levels_actions` to expect `Open`, `Play album`, `Sort`, `Reload`
  on `Albums`, `AllAlbums`, and `RecentlyAdded` and keeps every other non-song level at `Open`,
  `Sort`, `Reload`; it adds a test that the `Play album` row closes the menu and switches to
  `Songs`, and a test that the action is absent from every other level.
  `src/ui/tests/browse_tests.rs` adds
  `play_album_loads_the_albums_songs_and_plays_the_first` (drive `Message::PlayAlbumSelected`
  through the fetch task with `sample_album`, feed `AlbumPlaybackLoaded`, drive the play task,
  and assert the first song is current and playing),
  `play_album_with_no_songs_plays_nothing` (feed `AlbumPlaybackLoaded(vec![])` and assert no
  task and no current track), and `a_play_album_reply_after_leaving_songs_is_dropped` (feed the
  reply through `BrowseReply` while another view is showing and assert no play). The existing
  `album_selected` tests keep passing through the shared helper.
  `src/ui/views/tests/browse_context.rs` updates the album-level label counts and expected rows
  in `context_menu_draws_the_heading_and_the_levels_rows`.
- Docs: `docs/usage.md`'s context-menu paragraph adds `Play album` to the album levels and the
  choosing-a-row sentence; `docs/invariants.md` `## Browse row context menu` names the row, its
  message, the `browse_reply_current` guard, and the new tests.

**Files touched.** `src/ui/message/context.rs`, `src/ui/message.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/handlers/browse/selection.rs`,
`src/ui/handlers/browse/fetch.rs`, `src/ui/mod.rs`, `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/browse_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With `Albums` showing and a row selected, its right-click menu reads `Open`, `Play album`,
  `Sort`, `Reload`; choosing `Play album` closes the menu, switches to `Songs`, loads that
  album's songs, and the first song is current and playing with the Now Playing bar naming it;
  Back returns to `Albums`.
- On `All Albums` and `Recently Added` the same row appears and the same play happens, with Back
  returning to that list.
- Artists, the song lists, Playlists, Genres, Years, and Composers draw no `Play album` row, and
  dispatching its action there changes no view, fetches nothing, and plays nothing.
- An album with no songs switches to the empty `Songs` view and starts nothing; a failed fetch
  leaves the usual failure report or cached rows and starts nothing; a reply that lands after
  Back or after another view is showing plays nothing.
- `docs/usage.md` and `docs/invariants.md` name the row and its behavior; `make check` passes.

**Size.** One context action and row, two message variants, one shared album-fetch helper plus
one selection handler, one playback-loaded handler and freshness guard, dispatch arms, tests, and
docs — under a couple hundred changed lines plus tests.

### Clear every saved stream bookmark from the BOOKMARKS panel with a `Clear all` button (planned 2026-12-12 by the plan role)

**Goal.** The BOOKMARKS panel lists saved stream URLs and removes one per row, so emptying a
long list means pressing `Delete` row by row. Add a `Clear all` button beside `Close` that empties
the saved list in one press. It leaves the panel open reading `No bookmarks`, writes no
`bookmark=` rows on the next save, and changes nothing else: playback, the current track, the Play
URL panel and its box, the last-played URL, and every other transient panel stay as they were.
While the panel is closed the same message changes nothing, mirroring the panel-only delete, and
an already-empty list clears to the same empty note. After a clear, saving a URL that was just
cleared is accepted again because the duplicate check reads the now-empty list, and a cleared
list never returns on relaunch.

**Approach.**

- `src/ui/message.rs`: add `ClearBookmarks` beside `DeleteBookmark`, documented as the panel's
  clear-all that empties `WinampPlayer::bookmarks` only while the panel is open.
- `src/ui/handlers/bookmarks.rs`: add `pub(in crate::ui) fn clear_bookmarks(player: &mut
  WinampPlayer) -> Task<Message>`: return `Task::none()` when `!player.bookmarks_open`, otherwise
  call `player.bookmarks.clear()` and return `Task::none()`. Leave `remove_bookmark`,
  `delete_bookmark`, and `delete_bookmark_remote` unchanged so a single-row delete keeps its
  behavior.
- `src/ui/mod.rs`: dispatch `Message::ClearBookmarks` to
  `handlers::bookmarks::clear_bookmarks`.
- `src/ui/views/bookmarks.rs`: draw the panel's buttons as a `Row` (spacing 8) holding
  `labeled_button("Clear all", Message::ClearBookmarks)` then `labeled_button("Close",
  Message::ToggleBookmarks)`, pushed where `Close` is pushed today. Draw the button whether or
  not rows remain; pressing it on an empty list is the no-op above. Update the function and
  module docs to name it.
- Tests: `src/ui/tests/bookmarks_tests.rs` adds
  `clearing_bookmarks_empties_the_list_stays_open_and_persists` (three saved URLs, open panel,
  dispatch `ClearBookmarks`, assert the panel stays open and the list is empty and
  `last_play_url`/`play_url_open` are untouched, then trigger a save with
  `Message::ToggleTimeDisplay` and assert the last `MemorySettingsStore` snapshot's `bookmarks()`
  is empty), `clear_bookmarks_is_a_no_op_while_the_panel_is_closed` (the saved URLs survive and no
  panel opens), `clearing_an_empty_bookmarks_list_keeps_the_panel_open_on_the_empty_note`, and
  `clear_bookmarks_accepts_a_previously_saved_url_again` (after a clear,
  `Message::BookmarkStreamUrl` on a cleared URL appends it). Update
  `the_bookmarks_panel_lists_every_saved_url_and_an_empty_note` to expect `Clear all` in both
  states, and add a view click test that pressing `Clear all` publishes
  `Message::ClearBookmarks`, reusing the `layout_capture::click_at` pattern of
  `playing_a_bookmark_row_publishes_play_url_remote`.
- Docs: `docs/usage.md`'s Bookmarks paragraph adds the `Clear all` button, its one-press effect,
  and that the panel stays open on `No bookmarks`; `docs/invariants.md` `## Stream bookmarks`
  adds the handler and message to **Enforced by.**, names the button in the view bullet, and
  lists the new tests under **Pinned by.**.

**Files touched.** `src/ui/message.rs`, `src/ui/handlers/bookmarks.rs`, `src/ui/mod.rs`,
`src/ui/views/bookmarks.rs`, `src/ui/tests/bookmarks_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With three saved URLs and the BOOKMARKS panel open, pressing `Clear all` empties the list in
  place, leaves the panel open reading `No bookmarks`, and leaves playback, the current track,
  the Play URL panel's open state and box, the last-played URL, and every other panel unchanged.
- After that clear the next settings save carries no `bookmark=` row: a settings file that held
  the three no longer has any, and a relaunch starts with an empty saved list, so opening
  BOOKMARKS reads `No bookmarks` instead of the cleared URLs.
- Pressing `Clear all` on an already-empty list changes nothing; dispatching `ClearBookmarks`
  while the panel is closed leaves the saved URLs untouched and opens no panel.
- After a clear, `Bookmark` and the remote `--bookmark` accept a URL that was just cleared (no
  `Already bookmarked`), and a row's `Delete` still removes exactly one URL.
- `docs/usage.md` and `docs/invariants.md` name the button and its behavior; `make check` passes.

**Size.** One message variant, one handler, one dispatch arm, one button row, four handler tests
plus two view-test updates, and docs — under a hundred changed lines plus tests.

### Dock the secondary windows to the main window when dragged against it (planned 2026-12-12 by the plan role)

**Goal.** Classic Winamp's windows dock: drag the playlist editor or the visualization window
until it meets the main window and it snaps flush, which is how the reference captures'
docked stacks are assembled (`winamp-screenshots/README.md` calls the equalizer and playlist
"dockable"). Nostalgia's two secondary windows float freely — `window_move_checked` only
remembers the point the window system reports — so arranging them edge-to-edge against the main
window means lining them up by eye. Add one-way magnetic docking: dragging the playlist editor
or the visualization window so one of its sides comes within 12 logical pixels of the main
window's opposite side snaps it flush to that side. The snapped point is the one stored for the
next launch. A rolled-up playlist strip docks by its strip size (its saved width at the 14px
shade height) and docks against a rolled-up main window's 14px strip; a fullscreen visualization
window never docks; the main window never moves in response, and the two secondary windows do
not snap to each other. Where the window system reports no moves (Wayland), behavior is
unchanged.

**Approach.**

- `src/ui/handlers/window/mod.rs`: add `MAIN_WINDOW_SIZE` (1024×768, the size the main window has
always opened at) and `WINDOW_SNAP_DISTANCE: f32 = 12.0`. Add a pure
`snap_to_main(position, moving_size, main_position, main_size, distance) -> Point` that, per
axis, moves the window flush to the main window's right/left (x) and bottom/top (y) side when
that window's near edge is within `distance` of the main window's opposite edge; a window
further away keeps its point. Add helpers for the current visible sizes: the main window's
`MAIN_WINDOW_SIZE` with `views::SHADED_HEIGHT` when `player.shaded`, and the moved window's
`playlist_window_target_size(player.playlist_window_shaded, player.playlist_window_size)` or
`visualization_window_size`.
- `src/ui/handlers/window/mod.rs` `window_move_checked`: for a moved playlist or windowed
visualization window whose main-window position is known, compute the snapped point, store it in
that window's position field, and return `iced::window::move_to(id, snapped)` only when it
differs from the reported point. The snap task's own move report is already flush, so it stores
the same point and schedules nothing further. Main-window moves keep their current path and
schedule no move.
- `src/ui/handlers/window/main_window.rs` `window_id_resolved`: bump
`WinampPlayer::window_position_epoch`, capture it, and batch
`iced::window::position(id).map(move |point| Message::MainWindowPositionResolved { epoch, point })`
with the existing level/shade tasks, so the first secondary-window drag has a main-window point
even on a launch with no saved `window_position=` line. `src/ui/message.rs` adds the message
beside `WindowIdResolved`; `handlers::window` adopts its `Some(point)` only while
`epoch == player.window_position_epoch`. A main-window move (`window_move_checked`) also bumps
that epoch, so a boot reply that lands after the user already moved the main window is dropped
instead of overwriting the newer point.
- `src/ui/player.rs` gains `window_position_epoch: u64` (zero at boot), beside
`window_position`.
- `src/ui/mod.rs` sets the main window `Settings`' `size` to `MAIN_WINDOW_SIZE` explicitly, so
the snap geometry is the real window size rather than iced's undocumented default, with no
visible change.
- `src/ui/tests/window_tests.rs`: pure `snap_to_main` pins for each of the four sides at the
distance boundary and just beyond it; handler pins that a near playlist window is stored at the
snapped point and schedules a move, a far one is stored where it was put and schedules nothing,
a shaded strip docks by its 14px height, a fullscreen visualization move is not snapped, and
`MainWindowPositionResolved` adopts `Some` at its own epoch while ignoring `None` and a reply
whose epoch a later main-window move superseded. Update
`window_id_resolved_applies_a_saved_always_on_top_level` because the id arm now also schedules
the position query.
- Docs: `docs/usage.md` adds the snap behavior to the playlist and visualization window
paragraphs (distance, the four sides, shade sizes, one-way, fullscreen excluded).
`docs/invariants.md` adds a `## Window docking` section naming the guarantee, the helpers and
message, and the new tests.

**Files touched.** `src/ui/handlers/window/mod.rs`, `src/ui/handlers/window/main_window.rs`,
`src/ui/player.rs`, `src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/tests/window_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the main window at a known position, dragging the playlist window until its left side is
  5px from the main window's right side makes it land with its left side exactly on the main
  window's right side, and that flush point is what the next settings snapshot stores; a drag
  that leaves it 20px away keeps the reported point. The same holds for its right, top, and
  bottom sides, and for the visualization window's four sides.
- A rolled-up playlist window docks by its 14px strip height (and its saved width), and a
  rolled-up main window is treated as a 14px strip; a fullscreen visualization window that
  reports a move is not snapped and its windowed saved position is untouched.
- Dragging the main window near a secondary window moves nothing else, and the two secondary
  windows never snap to each other.
- On a launch with no saved `window_position=`, the main window's position is adopted from the
  boot query so the first secondary-window drag can dock; when that query answers none, moves
  are stored unsnapped exactly as today, and a boot answer that arrives after a main-window move
  is dropped rather than replacing the newer point.
- `docs/usage.md` and `docs/invariants.md` describe the docking behavior; `make check` passes.

**Size.** Two constants, three small helpers, one message and handler with a position epoch, the
move handler's snap branch, the boot position query, the explicit main-window size, and the new
window tests — a few hundred changed lines including tests.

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
