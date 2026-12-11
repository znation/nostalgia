# Plans

## Planned

_None yet._

### Always On Top: pin the playlist editor and visualization windows too (planned 2026-12-11 by the plan role)

**Why:** Always On Top is a Winamp-wide choice, but `handlers::window::toggle_always_on_top` calls
`iced::window::set_level` only for `WinampPlayer::window_id`. A pinned player with its playlist
editor open still lets that window fall behind other applications, and a secondary window opened
while the flag is on starts unpinned. Extend the one saved flag to every open player window, without
adding a setting or changing the OPTIONS row's meaning.

**Approach:**

- `src/ui/handlers/window.rs`: add one small helper (for example
  `set_always_on_top_levels(player: &WinampPlayer, level: iced::window::Level) -> Task<Message>`)
  that batches one `iced::window::set_level(id, level)` for each open window: the main id while
  `player.window_id` is `Some`; the playlist id while `player.playlist_window_visible` holds and
  `player.playlist_window` is `Some` (skip an id that is only waiting for its close confirmation);
  and the visualization id while `player.visualization_window` is `Some`. With no ids it returns
  `Task::none()`.
- `toggle_always_on_top`: keep flipping `player.always_on_top`, then return that batch for
  `window_level(player.always_on_top)` instead of only the main `with_window_id` call. The existing
  no-main-id behaviour stays: the flag flips and no task runs when nothing is open.
- `window_opened` (the playlist open confirmation): when the id matches the stored window and
  `playlist_window_visible` holds, return `iced::window::set_level(id, window_level(true))` while
  `player.always_on_top` holds; otherwise keep the current `Task::none()`, so a stale id is still
  left alone.
- `visualization_window_opened`: the same for the stored visualization id, so a visualization
  window opened or restored while the flag is on is pinned as soon as its open resolves.
- `window_id_resolved` keeps its existing saved-level call for the main window; boot adopts the
  saved flag before the secondary restore tasks run, so their confirmations apply it there.

**Files touched:** `src/ui/handlers/window.rs`, `src/ui/tests/window_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With only the main window open, one Always On Top toggle still pins it and a second returns it to
  normal; before the main window id resolves the flag still flips and no window task runs.
- With the playlist editor and visualization windows open too, one toggle pins all three, and a
  second returns all three to normal.
- A playlist editor or visualization window opened while Always On Top is on is pinned as soon as it
  opens; one opened while the flag is off stays normal, and toggling the flag afterward updates it
  with the others.
- A stale open confirmation, or a playlist id whose window is already waiting for close
  confirmation, is not pinned or unpinned by this change.
- `docs/usage.md` says Always On Top pins the main, playlist editor, and visualization windows, and
  `docs/invariants.md` records the batch and the open-confirmation path with the new tests in its
  `Pinned by.` lists; `make check` passes.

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

## Done
