# Plans

## Planned

_None yet._

### Visualization window resize, part 2/2: remember the size across relaunches (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

**Why:** Part 1 lets the separate visualization window be resized and keeps the
size for the run, but a relaunch opens it at 480×270 again, while its open
state and position are already remembered. A user who stretched the window for
a larger analyzer should not have to do it again each launch.

**Approach:**

- `src/settings.rs`: add `visualization_window_size: Option<(f32, f32)>`
  beside `visualization_window_position`, `None` until a resize leaves the size
  different from the default; add it to `Default` and `from_state_with_maps`,
  the getter/setter pair (`visualization_window_size`,
  `set_visualization_window_size`), and the `PartialEq` destructuring and
  comparison.
- `src/settings/text/encode.rs`: after the `visualization_window_position=`
  line, write `visualization_window_size=<w>,<h>` when a size is saved.
- `src/settings/text/mod.rs`: add a `visualization_window_size` arm that calls
  `parse_window_size` — the same positive, finite `w,h` parser the playlist
  size uses — and reports the line when it is malformed (a `0`, a negative, a
  non-number, or a missing half).
- `src/ui/player/persist.rs`: in `persist_settings_if_changed`, set the
  snapshot's visualization size to `Some((width, height))` only when
  `visualization_window_size` differs from `VISUALIZATION_WINDOW_SIZE`, so an
  un-resized window writes no line; in `adopt_saved_settings`, set
  `visualization_window_size` from the saved pair when one exists and
  `VISUALIZATION_WINDOW_SIZE` otherwise.
- `src/ui/handlers/window.rs`: in `visualization_window_settings(position,
  size)`, raise each axis of `size` to `VISUALIZATION_WINDOW_MIN_SIZE` before
  using it, mirroring `playlist_window_target_size`, so a saved size below
  240×135 opens at 240×135 instead of depending on the window system's
  minimum. Keep the existing `resizable` and `min_size` fields.
- Tests: in `src/settings/tests.rs`, add
  `visualization_window_size_round_trips_and_ignores_malformed_values`
  covering a `visualization_window_size=700,420` round trip, an absent line,
  and a malformed (`0`, negative, non-number, or missing half) value that
  reports the line and leaves the size unset. In `src/ui/tests/window_tests.rs`,
  add `saved_visualization_window_size_is_adopted_at_boot` that adopts a saved
  size, clears it back to the default with no saved pair, and asserts
  `visualization_window_settings` opens at the adopted size and raises a
  below-minimum saved size to 240×135. In `src/ui/tests/toggle_persist_tests.rs`,
  add `a_visualization_window_resize_reaches_the_saved_snapshot_once` that
  sends a windowed `Message::WindowResized` for the visualization id and sees
  one snapshot with the new size, then a repeated report and sees no second
  snapshot.
- `docs/usage.md`: add `visualization_window_size=` to the visualization
  window's saved-lines sentence, and say a resized window reopens at that size
  clamped on screen and never below 240×135.
- `docs/invariants.md` `## Visualization window`: extend the saved-state
  paragraph with `visualization_window_size=<w>,<h>`, its `None` default, the
  240×135 floor, and the boot restore, and name the new tests in `Pinned by`.

**Files touched:** `src/settings.rs`, `src/settings/text/encode.rs`,
`src/settings/text/mod.rs`, `src/settings/tests.rs`,
`src/ui/handlers/window.rs`, `src/ui/player/persist.rs`,
`src/ui/tests/window_tests.rs`, `src/ui/tests/toggle_persist_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- After dragging the visualization window to 700×420 and relaunching, the
  window opens at 700×420 (or the on-screen clamped size when the monitor is
  smaller), and `settings.ini` carries a `visualization_window_size=700,420`
  line.
- An untouched visualization window writes no `visualization_window_size=`
  line and reopens at 480×270; deleting the line from the file also reopens it
  at 480×270, and a malformed line is reported and ignored rather than opening
  a zero or negative window.
- A saved size below 240×135 reopens at 240×135.
- A resize reported while the visualization window is fullscreen writes no
  saved size, and closing there reopens the next launch windowed at the last
  saved windowed size.
- The playlist editor window's `playlist_window_size=` line and reopening size
  are unaffected by the visualization size, and vice versa.
- `docs/usage.md` and `docs/invariants.md` name the saved size and the new
  tests; `make check` passes.

### Browse context menu: open File info for a song row (planned 2026-12-11 by the plan role)

**Why:** The browse row's right-click menu is Nostalgia's version of Winamp's playlist context
menu, but it offers no `File info` row: a mouse user must select the row, then reach for Alt+3.
Winamp's playlist right-click opens the file-info dialog for the pressed song. Add the same row to
the context menu on the levels whose rows are songs, reusing the existing File info panel so the
menu gains no state and no fetch of its own.

**Approach:**

- `src/ui/message/context.rs`: add `BrowseContextAction::FileInfo` beside the existing actions.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, add a `File info` row after `Open`
  when the showing level's rows are songs — `CurrentView::Songs`, `CurrentView::AllSongs`, and
  `CurrentView::RecentlyPlayed`, the three levels `WinampPlayer::file_info_track` resolves a
  selected song from. A small predicate (for example `fn rows_are_songs(view: &CurrentView) -> bool`)
  keeps the three-way match in one place. Every other level keeps its current rows unchanged.
- `browse_context_action`: map `BrowseContextAction::FileInfo` to `Message::ToggleFileInfo`, after
  the existing menu-closing step, so the row runs exactly the Alt+3 toggle (which also closes any
  other transient panel and restores a shaded window itself). No new handler or player field.
- `docs/usage.md`'s context-menu paragraph: list `File info` among the rows and say it appears on
  the song lists (`Songs`, `All Songs`, Recently Played) and opens File info for the right-clicked
  row's song, while the album, artist, playlist, genre, year, and composer lists omit it.
- `docs/invariants.md` `## Browse row context menu`: record the row's song-level restriction and
  its `ToggleFileInfo` dispatch, and add the new tests to the `Pinned by.` list.

**Files touched:** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Right-clicking a row on the `Songs`, `All Songs`, or `Recently Played` list draws a `File info`
  row; choosing it closes the menu and opens the File info panel for the row that was
  right-clicked, showing that song's title/artist/album and not the currently playing track, with
  playback unchanged.
- The `Artists`, `Albums`, `All Albums`, `Recently Added`, `Playlists`, `Genres`, `Years`, and
  `Composers` menus draw no `File info` row, and their existing rows are unchanged.
- The new row keeps the menu's existing rules: Escape, `Close`, or the backdrop closes without
  opening File info, and every other row still closes the menu and runs its existing action.
- `docs/usage.md` names the row and its song-list levels, `docs/invariants.md` records the
  guarantee with the new tests in `Pinned by.`, and `make check` passes.

## Done
