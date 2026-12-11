# Plans

## Planned

### Visualization window, part 3/4: fullscreen (requires part 2/4 landed) (planned 2026-12-04 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** Winamp 2.x's visualization goes fullscreen on a double click of the
window and leaves fullscreen on Escape. In iced 0.14 the call is
`iced::window::set_mode(id, iced::window::Mode::Fullscreen)` and `Mode::Windowed`
(`iced_runtime-0.14.0/src/window.rs`), not the `change_mode` /
`Fullscreen { transparent: false }` shape an earlier draft named.

**Approach:**

- `WinampPlayer`: add `visualization_fullscreen: bool` (default `false`).
- Messages: `ToggleVisualizationFullscreen`, `ExitVisualizationFullscreen`.
- `handlers::window`: `toggle_visualization_fullscreen` flips the flag and,
  when `visualization_window` holds an id, returns `iced::window::set_mode(id,
  if full { Mode::Fullscreen } else { Mode::Windowed })`; without an id it
  only flips the flag, the same guard shape as the other window actions.
  `exit_visualization_fullscreen` clears the flag and restores
  `Mode::Windowed` when the window is open. `toggle_visualization_window`,
  `close_visualization_window`, and `window_closed` reset the flag when the
  window closes, so the next open starts windowed.
- `src/ui/screen/visualization.rs`: wrap the field in a `MouseArea` whose
  `on_double_click` publishes `ToggleVisualizationFullscreen`.
- `src/ui/subscriptions/listeners.rs`: add `visualization_escape_message`, an
  Escape-press filter (same modifier rule as `escape_key_message`) mapping to
  `ExitVisualizationFullscreen`. `subscriptions` gains a
  `visualization_fullscreen: bool` argument and pushes the listener only while
  it holds, so Escape outside fullscreen rebuilds nothing; `src/ui/mod.rs`
  passes `player.visualization_fullscreen`.
- `docs/usage.md`: the double click and Escape. `docs/invariants.md`: extend
  `## Visualization window`.

**Files touched:** `src/ui/player.rs`, `src/ui/message.rs`,
`src/ui/handlers/window.rs`, `src/ui/screen/visualization.rs`,
`src/ui/subscriptions/{mod,listeners}.rs`, `src/ui/mod.rs`,
`src/ui/tests/{visualization_window_tests,subscriptions_tests,window_tests}.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- A double click in the visualization field switches the window to
  `Mode::Fullscreen` and sets the stored flag; a second double click restores
  `Mode::Windowed` and clears it.
- Escape while fullscreen restores `Mode::Windowed` and clears the flag; while
  the window is not fullscreen the Escape listener is not part of the
  subscription batch.
- Closing the window while fullscreen clears the flag, so the next open starts
  windowed.
- `make check` passes.

## Done
