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

_None yet._

### Play a genre, year, or composer from its browse row's `Play genre`/`Play year`/`Play composer` row (planned 2026-12-12 by the plan role)

**Goal.** The album and artist levels can play their row directly, but a Genres, Years, or
Composers row only opens into `Songs`, so playing a whole group takes an extra press. Add a row
directly after `Open` on those three levels — labelled `Play genre` on `Genres`, `Play year` on
`Years`, and `Play composer` on `Composers` — that loads that row's songs into the shared `Songs`
view exactly as opening the row does (same rows, same origin for Back) and starts the first song,
so the Now Playing bar names it. A row with no selected index or a group with no songs changes
nothing and starts nothing (an empty group shows an empty `Songs` list). Back returns to the group
level with that row still selected. The three levels already hold each group's songs in memory, so
no service read, saved-list change, or other playback change is added.

**Approach.**

- `src/ui/message/context.rs`: add `BrowseContextAction::PlayGroup`, documented as loading the
  selected group's songs into `Songs` and starting the first, drawn only on `CurrentView::Genres`,
  `CurrentView::Years`, and `CurrentView::Composers`, and publishing
  `Message::PlayGroupSelected`.
- `src/ui/handlers/browse/context.rs`: add a small pure helper beside `rows_are_albums` — e.g.
  `rows_are_groups(view)` plus `play_group_label(view)` returning `"Play genre"`, `"Play year"`, or
  `"Play composer"` — and, in `context_rows_for`, push the labelled `PlayGroup` row directly after
  `Open` for those three views. Map the action to `Message::PlayGroupSelected` in
  `browse_context_action`. The rest of the menu order is unchanged: row moves still precede `Sort`
  and `Reload`.
- `src/ui/message.rs`: add `PlayGroupSelected` beside `PlayAlbumSelected`.
- `src/ui/handlers/browse/selection.rs`: add `play_selected_group(player) -> Task<Message>` beside
  `play_selected_album`. It reads the showing group list (`player.genres`, `player.years`, or
  `player.composers`) for its `epoch` and `selected()`, resolves that row through the list's
  `select`, clones its songs, and stores them through the same `show_group_songs` body the open
  path uses — which bumps the songs generation, sets `SongsOrigin::Genre`/`Year`/`Composer`, and
  switches to `Songs` — then, when the stored list is non-empty, starts row 0 through
  `handlers::playback::track_selected(player, player.songs.epoch, 0)`, the same call
  `album_playback_loaded` makes. No selected row, a different view, or a group with no songs stores
  nothing and starts nothing.
- `src/ui/mod.rs`: dispatch `Message::PlayGroupSelected` to that handler.
- Tests. `src/ui/tests/browse_context_tests.rs`: separate Genres/Years/Composers from `other_levels`
  in `context_rows_for_lists_each_levels_actions` and expect `[Open, PlayGroup, Sort, Reload]`,
  assert `PlayGroup` is absent from every other level, and add a test that choosing the row closes
  the menu and publishes `Message::PlayGroupSelected`. `src/ui/tests/flat_lists_tests.rs`
  (Genres), `src/ui/tests/years_tests.rs`, and `src/ui/tests/composers_tests.rs`: for each level,
  selecting a row and dispatching `Message::PlayGroupSelected` shows that group's songs under
  `Songs` with the matching `SongsOrigin`, and starts row 0 (drive the returned task to its
  `TrackPlayed` commit as `a_track_selected_in_a_genre_plays_it` does); Back returns to the group
  level with the row still selected; no selected row, an empty group, and a non-group view are
  no-ops that store no rows and start nothing.
- Docs. `docs/usage.md`'s browse context-menu paragraph names `Play genre`/`Play year`/`Play
  composer` directly after `Open` on those levels, what each loads and starts, and its no-ops; the
  Genres, Years, and Composers description says the row plays the group from its context menu.
  `docs/invariants.md` `## Browse row context menu` adds the three rows, their group-only gate, and
  the handler and test names.

**Files touched.** `src/ui/message/context.rs`, `src/ui/message.rs`,
`src/ui/handlers/browse/{context,selection}.rs`, `src/ui/mod.rs`,
`src/ui/tests/{browse_context_tests,flat_lists_tests,years_tests,composers_tests}.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `Genres` showing and a two-song genre row right-clicked, the menu reads `Open`, `Play
  genre` (then any row-move rows), `Sort`, `Reload`. Choosing `Play genre` closes the menu,
  switches to `Songs`, lists that genre's songs in the group's order, starts the first, and the Now
  Playing bar names it. `Back` returns to `Genres` with that row still selected. The `Years` and
  `Composers` levels do the same with `Play year` and `Play composer`.
- The row is reached by keyboard the same way as the other context rows (Shift+F10, Down to it,
  Enter) and does the same.
- With no selected row, on any other view, or for a group holding no songs, the action changes no
  view, list, selection, or playback; an empty group shows an empty `Songs` list and starts
  nothing.
- The group play rows are absent from the `Artists`, `Albums`, `All Albums`, `Recently Added`,
  `Songs`, `All Songs`, `Recently Played`, and `Playlists` menus.
- `docs/usage.md` and `docs/invariants.md` name the rows and their behavior; `make check` passes.

**Dedupe and scope.** Checked `PLANS.md` `## Planned` (the `Play artist` entry and the pending
saved/library `Play list` entry), a grep of `PLANS.md` and `PLANS-DONE.md` for "play genre", "play
year", "play composer", and "PlayGroup" (the only hit is the `Play artist` plan naming a group
row as out of scope), and `handlers/browse/context.rs`: none covers playing a group. This plan
adds one action and one handler that touch no saved-list code and no service read, so it runs
alongside the queued play plans even where it adds a branch to the same context/selection files.
Out of scope: adding a group's songs to a saved list, a `--play-group` remote flag (opening the
row and pressing Play already covers the command line), and any change to `Open` or `Play album`.

**Size.** One context action and its message, one level-labelled row drawn on three views, one
selection handler reusing the existing in-memory open path and the album play's start call,
four focused test modules, and the doc updates — roughly two hundred changed lines including
tests.

### Play a saved or library list from its Playlists row's `Play list` context row (planned 2026-12-12 by the plan role)

**Goal.** Playlists is the one browse level whose context menu cannot start a row: `Open` replaces
the view with the list's songs and leaves playback alone, so playing a whole list is two steps, and
its rows (unlike albums) draw no direct-play row. Add a `Play list` row directly after `Open` on the
Playlists level that does what `Open` does and then starts the loaded list's first song — for a
library playlist through the same fetched rows `Open` uses, and for a saved list through the same
saved-order id resolution its row uses. Empty lists load their empty Songs view and start nothing,
and `Open` keeps its current no-playback behavior.

**Approach.**

- `src/ui/message/context.rs`: add `BrowseContextAction::PlayList` beside `PlayAlbum`, documented as
  the Playlists level's direct play of the menu's row.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, push `Play list` directly after the
  `Open` row when `view == CurrentView::Playlists` (both a library playlist row and a saved-list
  sentinel row); update the function's doc comment, and map the action in `browse_context_action` to
  `Message::PlaySelectedPlaylist`.
- `src/ui/message.rs`: add `PlaySelectedPlaylist`, `PlaylistPlaybackLoaded(Vec<Song>)`, and
  `UserPlaylistPlaybackLoaded(Vec<Song>)`, each documented like their open/album twins.
- `src/ui/handlers/browse/selection.rs`: refactor `playlist_selected` into a private
  `playlist_songs(player, epoch, index, outcome)` with `enum PlaylistOutcome { Open, Play }`; `Open`
  keeps the `SongsLoaded` reply and `Play` uses `Message::PlaylistPlaybackLoaded`. Add
  `play_selected_playlist(player)`: require `CurrentView::Playlists`, read the selected
  `(epoch, index)`, route a `SAVED_PLAYLIST_ROW_ID` row to the saved-list play path below, and route
  every other row to `playlist_songs(..., PlaylistOutcome::Play)`.
- `src/ui/handlers/save_list/open.rs`: keep `user_playlist_selected` and `resolve_into` as the open
  wrappers and add a private `user_playlist_selected_with(player, name, play)` plus a private
  `resolve_into_with(..., play)`; a `play` resolution maps its success to
  `Message::UserPlaylistPlaybackLoaded` (timeouts still map to `SongsLoadFailed`). Add
  `play_saved_list(player, name)` as the saved-list entry point (matches the stored name ignoring
  ASCII case like `open_saved_list`, then resolves with `play = true`). Add
  `user_playlist_playback_loaded`: take `resolving_saved_list`, require `CurrentView::Songs`, store
  the songs through `show_group_songs` under `SongsOrigin::UserPlaylist(name)`, and start row 0
  through `handlers::playback::track_selected` when the list is non-empty.
- `src/ui/handlers/browse/fetch.rs`: extract the store-then-play body of `album_playback_loaded`
  into `songs_playback_loaded` and add `playlist_playback_loaded` calling it; in `browse_reply`, add
  guards for `PlaylistPlaybackLoaded` and `UserPlaylistPlaybackLoaded` that require the songs
  generation to be current and `CurrentView::Songs` to still be showing.
- `src/ui/mod.rs`: dispatch the three new messages to those handlers.
- `src/ui/tests/browse_context_tests.rs`: extend `context_rows_for_lists_each_levels_actions` and
  `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist` with `Play list`
  directly after `Open`, and assert it is absent on every other level.
- `src/ui/tests/browse_tests.rs`: library-playlist play loads the fetched ids in order and starts
  the first (a `PlaylistPlaybackLoaded` browse reply, then the play completion committing
  `state.current_track`); `Open` still starts nothing.
- `src/ui/tests/save_list_tests.rs`: saved-list play resolves `song-2, song-1` in that order, then
  starts `song-2` under `SongsOrigin::UserPlaylist("Commute")`; an empty saved list loads the
  empty Songs view and starts nothing; a playback reply after `Back` stores and plays nothing.
  Update the direct `resolve_into` call in
  `a_hung_saved_list_resolution_reports_a_failed_songs_list` only if its signature changes.
- Docs: `docs/usage.md`'s Playlists/context-menu paragraphs describe `Play list` for library and
  saved list rows, that it starts the first song after loading, and that `Open` still does not
  start playback. `docs/invariants.md` `## Browse row context menu` gains the row and its guards,
  and `## Saved playlists` records the saved-list play resolution and its reply guard.

**Files touched.** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/message.rs`, `src/ui/handlers/browse/selection.rs`, `src/ui/handlers/save_list/open.rs`,
`src/ui/handlers/browse/fetch.rs`, `src/ui/mod.rs`, `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/browse_tests.rs`, `src/ui/tests/save_list_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With the Playlists view showing a library playlist whose fetched songs are `song-1, song-2`,
  right-clicking it lists `Play list` directly after `Open`; choosing it loads both songs into the
  Songs view in that order, starts `song-1`, and makes it the playing current track. Selecting
  `Open` instead still loads the songs with playback unchanged.
- With a saved list `Commute` storing `song-2, song-1`, the same row resolves those ids in that
  order, starts `song-2`, and records `SongsOrigin::UserPlaylist("Commute")`, so `Back` returns to
  Playlists.
- An empty saved list (and a library playlist that returns no songs) shows the empty Songs view and
  starts nothing; a failed resolution still reports the failed Songs list and plays nothing.
- A play reply that lands after `Back` or after another level replaced the songs list stores no rows
  and starts no song.
- `Play list` is drawn only on the Playlists level; every other level's menu and a library or saved
  list's other rows are unchanged, and the saved-list edits (`Rename list`, `Move list up`, `Move
  list down`, `Delete list`) keep their positions relative to `Open` and `Sort`.
- `docs/usage.md` and `docs/invariants.md` describe the row and its no-ops; `make check` passes.

**Dedupe and scope.** Checked `PLANS.md` `## Planned` (the pending artist-wide `Play artist` entry),
and grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for "play list", "play
saved", "PlayList", and "playlist play": no entry covers playing a Playlists row directly. This
plan adds no remote command (`open-list` followed by `--play` already covers the command line) and
no saved-list write or Apple Music request, so it runs alongside the artist play work; both add a
context row, but at different levels and through different handlers.

**Size.** One enum action and message mapping, one handler route with a saved-list twin, two reply
variants and their guarded handlers, focused context/UI/saved-list tests, and the two doc updates —
roughly two hundred and fifty changed lines including tests.

### Keep only the selected song with a `Crop` row in the Songs list's context menu (planned 2026-12-12 by the plan role)

**Goal.** The shared `Songs` list's context menu can drop the selected row, empty the whole list, or drop
repeated songs, but it cannot keep just the row you want — Winamp's playlist editor's `Crop`. Add a `Crop`
row directly after `Remove` on the shared `Songs` buffer only. Choosing it drops every other row, leaves the
chosen song as the list's first row and keeps it selected, and leaves the view, search state, playback, the
played history, and every other browse list alone. When those songs came from a saved list
(`SongsOrigin::UserPlaylist`, with no search active), the same choice also shortens that saved list to the
kept song and resyncs its recorded Apple Music copy, exactly as `Remove` shortens and resyncs one. With no
selection, on a one-row list, on a loading or failed list, or on any view other than `Songs`, nothing changes.

**Approach.**

- `src/ui/browse/ordering.rs`: add `pub(in crate::ui) fn retain_selected_row(&mut self) -> bool` beside
  `remove_selected_row`. Require a selection, a list that is not loading or failed, and at least two rows;
  build the ascending indices of every row but the selection and drop them in one pass through the existing
  `remove_rows_at`, so the cached titles and labels, the `library_positions` permutation, and the per-row
  epoch bump keep that helper's documented rules (a press rendered before the crop is rejected). Set
  `self.selected = Some(0)` so the surviving row stays selected at the top, and return whether anything
  changed. Document that a one-row list, the no-selection case, and a loading or failed list return `false`
  with the epoch untouched.
- `src/ui/message/context.rs`: add `BrowseContextAction::Crop`, documented like `RemoveDuplicates`: keeps only
  the menu's row from the showing songs list, publishes `super::Message::CropBrowse`, and is drawn only on the
  shared `Songs` buffer.
- `src/ui/handlers/browse/context.rs`: insert `("Crop", BrowseContextAction::Crop)` directly after `Remove` in
  the `songs_level` row list (before `Clear`), and map the action to `Message::CropBrowse` in
  `browse_context_action`; extend the `context_rows_for` doc comment with the row and its saved-list rule.
- `src/ui/message.rs`: add `Message::CropBrowse` beside `RemoveDuplicatesBrowse`, documented with the same
  `CurrentView::Songs` guard, the selection that survives, the epoch bump, and the saved-list persistence.
- `src/ui/handlers/browse/ordering.rs`: add `pub(in crate::ui) fn crop_to_selected(player: &mut WinampPlayer)
  -> Task<Message>`. Guard on `CurrentView::Songs`; read the showing saved-list name exactly as `remove_selected`
  does (a `SongsOrigin::UserPlaylist` name, suppressed while `search_active`) and the selected song id before the
  rows change; call `retain_selected_row`, and when it changed rows and a saved list and id were read, call
  `save_list::retain_saved_list_song` and, when that shortened the list, return
  `save_list::resync_saved_list_copy(player, &name)`; otherwise return `Task::none()`.
- `src/ui/handlers/save_list/manage.rs`: add `pub(in crate::ui) fn retain_saved_list_song(player: &mut
  WinampPlayer, name: &str, song_id: &str) -> bool` beside `remove_saved_list_song`. Find the list through
  `saved_playlist_index` (case-insensitive, like the other saved-list edits); require that it holds the id and
  stores more than that one id; replace its `song_ids` with just the id, refresh its Playlists row count
  through `sync_saved_playlist_row_count`, and return `true`, otherwise `false`. The shared persist sweep
  writes the shortened `user_playlist=` line, so a reopen and the next launch show the one song.
- `src/ui/mod.rs`: dispatch `Message::CropBrowse` to `handlers::browse::ordering::crop_to_selected`.
- `src/ui/tests/mod.rs` and a new `src/ui/tests/crop_tests.rs`: cover the cases in the acceptance criteria below.
- `src/ui/tests/browse_context_tests.rs`: extend the expected `Songs` action lists with
  `BrowseContextAction::Crop` directly after `Remove`, and assert it is absent on every other view.
- Docs: `docs/usage.md`'s Songs context-menu paragraph and its `Remove duplicates` paragraph describe `Crop`,
  what it keeps, and its saved-list shortening; `docs/invariants.md`'s `## Browse row removal` gains the `Crop`
  sibling paragraph, and `## Browse row context menu` lists the row where it is drawn.

**Files touched.** `src/ui/browse/ordering.rs`, `src/ui/message/context.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/message.rs`, `src/ui/handlers/browse/ordering.rs`,
`src/ui/handlers/save_list/manage.rs`, `src/ui/mod.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/crop_tests.rs`, `src/ui/tests/browse_context_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the `Songs` view showing `song-1, song-2, song-3` and row 2 selected, the context menu lists `Crop`
  directly after `Remove`; choosing it leaves only `song-2` as row 1, still selected, in the same view, with
  playback, the playing-track marker, and the played history unchanged. A row press carrying the pre-crop
  epoch selects nothing.
- On a saved list `Morning Drive` storing `song-1, song-2, song-3` and shown from its Playlists row, cropping
  to `song-2` stores exactly `song-2`, its Playlists row reads `1 song`, and every other saved list's ids are
  untouched; a list storing a duplicated id (`song-1, song-1`) cropped to one of them stores a single id.
  Reopening that list shows the one song.
- A search result over a saved list, an album's songs, a library playlist's songs, `All Songs`, and
  `Recently Played` all crop only the showing rows and leave every `saved_playlists` entry unchanged.
- `Crop` with no selection, on a one-row list, on a loading or failed list, and on every view other than
  `Songs` leaves the rows, the selection, and the epoch as they were.
- Every other level's context menu is unchanged and the `Remove`, `Clear`, and `Remove duplicates` rows keep
  their relative order.
- `docs/usage.md` and `docs/invariants.md` describe the row, what survives it, and its no-ops; `make check`
  passes.

**Dedupe and scope.** Grepped `src`, `docs`, `PLANS.md`, `BUGS.md`, `PLANS-DONE.md`, and `BUGS-FIXED.md` for
"crop": no entry or code covers keeping only a selected song. The pending artist-wide `Play artist`, `Play
list`, and group-play plans add rows on the artist, Playlists, and group levels, not on the shared `Songs`
buffer, so this runs alongside them. Out of scope: a `--crop` remote command, cropping from any view other
than `Songs`, and any change to `Remove`, `Clear`, or `Remove duplicates` behavior.

**Size.** One row-list helper, one context action with its message and dispatch, one handler with one
saved-list helper, a new focused test module plus the context-row assertions, and two doc updates — roughly
one hundred and eighty changed lines including tests.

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
