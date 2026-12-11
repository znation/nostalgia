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

## Done
