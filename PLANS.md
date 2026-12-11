# Plans

## Planned

_None yet._

### Visualization window: remembering its position (requires Visualization window part 4/4 landed) (planned 2026-12-11 by the plan role)

**Why:** part 4/4 remembers whether the visualization window was open, but not
where it sat. The main and playlist windows each save their own screen
position (`window_position=`, `playlist_window_position=`), and Winamp reopens
each window where it was left. Today `window_moved` ignores the visualization
window's id and `visualization_window_settings` has no launch position, so a
moved visualization window reopens at the window system's default.

**Approach:**

- `src/settings.rs`: add `visualization_window_position: Option<(f32, f32)>`
  (default `None`) beside `visualization_window_visible`, with
  `visualization_window_position()`/`set_visualization_window_position`, the
  `Default` and `from_state` literals, and the destructuring plus comparison in
  the hand-written `PartialEq`; extend the struct's doc lists.
- `src/settings/text/{encode,mod}.rs`: write a conditional
  `visualization_window_position=<x>,<y>` after `visualization_window_visible=`
  when one is saved, and parse it with `parse_window_position`, reporting an
  unusable value like the neighbouring position keys.
- `src/ui/player.rs`: add `visualization_window_position: Option<(f32, f32)>`
  beside `playlist_window_position`, initialized `None`; update the
  `visualization_window` doc comment, which still says the open state is not
  persisted.
- `src/ui/player/persist.rs`: `persist_settings_if_changed` copies the field
  onto the snapshot; `adopt_saved_settings` restores it from
  `saved.visualization_window_position()`.
- `src/ui/handlers/window.rs`: `visualization_window_settings(position:
  iced::window::Position)` takes the launch position; add
  `visualization_launch_position(saved)` with its own
  `VISUALIZATION_LAUNCH_POSITION: Mutex<Option<(f32, f32)>>` and a
  `clamped_visualization_position` counterpart to the playlist pair, sharing
  `clamp_into_monitor`; `toggle_visualization_window` and
  `restore_visualization_window` open through it with
  `player.visualization_window_position`; `window_moved` stores the point when
  the moved id is `visualization_window`, keeping the main, playlist, and
  visualization positions independent.
- Tests: `src/settings/tests.rs` for the new line (unset writes none, a set
  pair round-trips, malformed pairs fall back to unset) and the all-fields
  round trip; `src/ui/tests/window_tests.rs` for adoption, a visualization move
  storing its own position independently of the main and playlist windows, and
  the launch-position clamp; `src/ui/tests/visualization_window_tests.rs` for
  the updated settings signature and opening at the saved point (the
  boot-restore test extends to assert the saved point).
- `docs/usage.md`: add the visualization window's position to the
  persisted-settings paragraph. `docs/invariants.md`: extend `## Settings
  persistence`'s loaded and adopted values and `## Visualization window` with
  the position's guarantee and its pins.

**Files touched:** `src/settings.rs`, `src/settings/text/{encode,mod}.rs`,
`src/settings/tests.rs`, `src/ui/player.rs`, `src/ui/player/persist.rs`,
`src/ui/handlers/window.rs`,
`src/ui/tests/{window_tests,visualization_window_tests}.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Moving the visualization window writes
  `visualization_window_position=<x>,<y>`; the next launch reopens it there,
  clamped on screen where the main and playlist windows are clamped, while its
  open state still follows `visualization_window_visible=`.
- Closing and reopening the window during the run uses its last saved position
  instead of the window system's default.
- Moving the visualization window changes neither `window_position=` nor
  `playlist_window_position=`, and moving either of those leaves the
  visualization position alone.
- A settings file with `visualization_window_position=abc` leaves the point
  unset and reports the line the way the neighbouring position keys do.
- `make check` passes.

## Done
