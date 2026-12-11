# Plans

## Planned

### Visualization window resize, part 1/2: a corner grip that resizes the window (planned 2026-12-11 by the plan role)

**Why:** The separate visualization window opens at a fixed 480×270 with
`resizable: false`, while the playlist editor window already resizes from a
bottom-right grip. Winamp's visualization window is resizable, and the field
is already built to scale (`view_visualization_field_filling` divides its own
width and height), so the missing pieces are the grip and the window plumbing.
Part 2/2 will persist the size across relaunches; this part keeps it for the
run, exactly like the playlist resize part 1.

**Approach:**

- `src/ui/views/resize_grip.rs` (new): move `grip_pixel`, `grip_stroke`, and
  the grip width from `views/playlist.rs` (as `RESIZE_GRIP_WIDTH`), and add
  `pub fn view_resize_grip(on_press: Message) -> Element<'static, Message>`
  building the same 12px × `MINI_TRANSPORT_HEIGHT` raised-face `MouseArea`
  with the base skin's three diagonal light/dark strokes. Export it from
  `views/mod.rs`.
- `src/ui/views/playlist.rs`: replace the grip builder with a thin
  `view_playlist_resize_grip()` that calls
  `views::view_resize_grip(Message::PlaylistWindowResizeDragged)`; keep its
  base-skin doc comment and the existing grip test passing.
- `src/ui/views/visualization.rs`: add `view_visualization_resize_grip()`
  returning `views::view_resize_grip(Message::VisualizationWindowResizeDragged)`;
  export it from `views/mod.rs`.
- `src/ui/screen/visualization.rs`: wrap the title-bar + field `Column` in a
  `Stack` and overlay the grip at the bottom right with a `Fill`/`Fill`
  container aligned end/end, only while `!player.visualization_fullscreen`;
  the field's double-click `MouseArea` stays underneath.
- `src/ui/message.rs`: add `VisualizationWindowResizeDragged` beside
  `VisualizationWindowDragged`; `src/ui/mod.rs` routes it to
  `handlers::window::visualization_window_resize_dragged`.
- `src/ui/handlers/window.rs`: add
  `pub(in crate::ui) const VISUALIZATION_WINDOW_SIZE: iced::Size =
  iced::Size::new(480.0, 270.0)` and `VISUALIZATION_WINDOW_MIN_SIZE` (240×135).
  `visualization_window_settings(position, size)` takes the stored size, opens
  `resizable: true` with `min_size: Some(VISUALIZATION_WINDOW_MIN_SIZE)`, and
  `open_visualization_window` passes `player.visualization_window_size`. Add
  `visualization_window_resize_dragged` publishing
  `iced::window::drag_resize(id, iced::window::Direction::SouthEast)` only for
  a stored id while `!visualization_fullscreen` (otherwise `Task::none()`).
  Extend `window_resized`: a report from the visualization id while not
  fullscreen stores `visualization_window_size`, leaving the playlist and main
  sizes alone; a fullscreen report is ignored like a fullscreen move.
- `src/ui/player.rs`: add
  `pub(in crate::ui) visualization_window_size: iced::Size`, initialized to
  `VISUALIZATION_WINDOW_SIZE`, with a doc comment saying part 2 persists it.
- Tests: `src/ui/views/tests/visualization.rs` adds
  `visualization_resize_grip_press_publishes_the_resize_drag` (layout-capture:
  12 × `MINI_TRANSPORT_HEIGHT`, one press publishes exactly one
  `VisualizationWindowResizeDragged`); register it in `views/tests/mod.rs`.
  `src/ui/tests/window_tests.rs` updates
  `playlist_window_settings_size_to_the_saved_window_while_the_visualization_stays_fixed`
  to assert the visualization settings use the passed size, are resizable,
  and carry the minimum; extends
  `window_resized_stores_only_the_unshaded_playlist_size` with a windowed
  visualization resize storing the size and a fullscreen one leaving it; and
  adds `visualization_window_resize_dragged_schedules_work_only_for_an_open_windowed_id`.
  `src/ui/tests/visualization_window_tests.rs` replaces
  `visualization_window_settings_are_undecorated_and_fixed_size` with the
  resizable expectation.
- `docs/usage.md`: describe the visualization window's bottom-right grip, that
  the field reflows, the 240×135 minimum, that closing and reopening in the
  run keeps the size, and that fullscreen shows no grip and returns to the
  windowed size.
- `docs/invariants.md` `## Visualization window`: change "unresizable 480×270"
  to the resizable window with its minimum, add the grip and `window_resized`
  guarantee, and pin the new and renamed tests.
- The grip reuses the base skin's corner strokes from
  `winamp-screenshots/winamp-2.95-stack.png`.

**Files touched:** new `src/ui/views/resize_grip.rs`;
`src/ui/views/{playlist,visualization,mod}.rs`;
`src/ui/screen/visualization.rs`; `src/ui/{message,mod}.rs`;
`src/ui/handlers/window.rs`; `src/ui/player.rs`;
`src/ui/views/tests/{visualization,mod}.rs`;
`src/ui/tests/{window_tests,visualization_window_tests}.rs`;
`docs/usage.md`; `docs/invariants.md`.

**Acceptance:**

- With the visualization window open windowed, pressing and dragging its
  bottom-right grip resizes it, and the analyzer or waveform field reflows to
  the new bounds instead of staying at 480×258. It never shrinks below
  240×135.
- Closing the window and reopening it (through the OPTIONS row, Ctrl+Shift+E,
  or the `visualization-window` command) in the same run reopens it at the
  resized size.
- Double-clicking the field still enters fullscreen; no grip is drawn while
  fullscreen, a resize report from the fullscreen window does not replace the
  windowed size, and leaving fullscreen returns the window to its resized
  size.
- The playlist window's grip still publishes exactly
  `PlaylistWindowResizeDragged` and resizes only that window; the playlist and
  visualization sizes do not overwrite each other.
- The grip's three light/dark diagonal strokes match the base skin corner in
  `winamp-screenshots/winamp-2.95-stack.png`.
- `make check` passes.

## Done
