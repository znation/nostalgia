# Plans

## Planned

### Visualization window, part 2/4: the analyzer and waveform (requires part 1/4 landed) (planned 2026-12-04 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** part 1/4 opens a window with an empty black field. The window should
show the same fine analyzer the LCD draws (78 `ANALYZER_BINS` columns) or the
oscilloscope waveform at the window's own size, so the visualization can be
larger than the 24 px LCD row. The drawing math in
`src/ui/views/now_playing/visualizer.rs` is fixed to `LCD_VISUALIZER_HEIGHT`
(24), so it needs a field-height parameter before the window can reuse it.

**Approach:**

- `src/ui/views/now_playing/visualizer.rs`: split the height-dependent pure
  helpers into parameterized forms and keep the LCD's wrappers unchanged:
  `bar_heights_for(levels, field_height)` (the body of
  `visualizer_bar_heights`), `bar_segments_for(height, field_height)` (the 12
  ramp colors divided into `field_height / 12` steps, which at 24 is exactly
  the current 2 px step), and `scope_marker_top_for(sample, field_height)`
  (the body of `scope_marker_top`); the existing `visualizer_bar_heights`,
  `visualizer_bar_segments`, and `scope_marker_top` delegate with
  `LCD_VISUALIZER_HEIGHT`. Generalize the peak helper to
  `visualizer_peak_marker_bottom_for(height, peak_height, field_height,
  marker_height)` with the LCD wrapper passing 24 and 1, and expose the peak
  color to the views tree (`pub(in crate::ui::views)` or a
  `peak_marker_color()` accessor).
- New `src/ui/views/visualization.rs`: `view_visualization_field(spectrum,
  peaks, mode)` builds one bottom-aligned column per analyzer bin across the
  field (`VISUALIZATION_COLUMN_WIDTH = 480.0 / ANALYZER_BINS as f32`) in a
  `VISUALIZATION_FIELD_HEIGHT`-tall field. In `VisualizerMode::Spectrum` each
  column shades its `bar_segments_for` steps and draws the gray peak marker
  from `visualizer_peak_marker_bottom_for`; in `VisualizerMode::Scope` each
  column is a 1 px `theme::LCD_GREEN` marker at
  `scope_marker_top_for(sample, VISUALIZATION_FIELD_HEIGHT)`; in
  `VisualizerMode::Off` the field stays black at the same size. The field
  keeps a black background and the LCD's ramp colors, matching the analyzer in
  `winamp-screenshots/winamp-2.05-main.jpg` (no capture shows a separate
  visualization window).
- `src/ui/screen/visualization.rs`: replace the placeholder with
  `views::view_visualization_field(player.spectrum, player.spectrum_peaks,
  player.visualizer_mode())`, keeping the part 1/4 title bar.
- `docs/usage.md`: what the window draws and how its mode follows the LCD's.
  `docs/invariants.md`: extend `## Visualization window` with the drawing and
  the shared-spectrum guarantee.

**Files touched:** `src/ui/views/now_playing/visualizer.rs` (+ its tests),
`src/ui/views/visualization.rs`, `src/ui/views/mod.rs`,
`src/ui/screen/visualization.rs`,
`src/ui/views/tests/{mod,visualizer,visualization}.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- With a preview playing and the visualization window open in Spectrum mode,
  the window draws `ANALYZER_BINS` columns spanning the field, each as tall as
  its band's level times the field height, with the same green→yellow→orange
  ramp and gray peak markers as the main window's analyzer.
- Switching the LCD to Scope (its row's click) makes the visualization window
  draw the waveform as one 1 px marker per column around the field's midline;
  Off leaves the field black at the same size.
- A missing spectrum draws the empty field at full size without moving the
  title bar.
- The LCD visualizer row keeps its 24 px geometry and its existing tests.
- `make check` passes.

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

### Visualization window, part 4/4: remembering the open state (requires part 1/4 landed) (planned 2026-12-04 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** the main window already persists `window_position=` and
`library_panel_visible=`, and the playlist series' part 4/4 plans its own
window's persistence, but the visualization window forgets whether it was
open. Winamp reopens it on the next launch when it was open.

**Approach:**

- `src/settings.rs`: add `visualization_window_visible: bool` (default
  `false`) with `visualization_window_visible()` and
  `set_visualization_window_visible`, added to the `Default` and `from_state`
  literals; the derived `PartialEq` covers it. Update the struct's doc comment
  that lists the player-owned flags.
- `src/settings/text/{encode,mod}.rs`: write
  `visualization_window_visible=<bool>` beside `library_panel_visible=` and
  parse it with `parse_into`, reporting an unusable value like the
  neighbouring keys.
- `src/ui/player/persist.rs`: `persist_settings_if_changed` snapshots
  `snapshot.set_visualization_window_visible(self.visualization_window.is_some())`.
- `src/ui/mod.rs` init closure: after `adopt_saved_settings`, call
  `handlers::window::restore_visualization_window(&mut player,
  saved.visualization_window_visible())` and batch its task with the other
  boot tasks. It opens the window through `visualization_window_settings()`
  only when the saved value is true, stores the id, and returns `Task::none()`
  otherwise; running before the first update keeps the restored id in place
  before any settings snapshot is written.
- `docs/usage.md`: add the window's open state to the persisted-settings
  paragraph. `docs/invariants.md`: extend `## Settings persistence` and
  `## Visualization window`.

**Files touched:** `src/settings.rs`, `src/settings/text/{encode,mod}.rs`,
`src/settings/tests.rs`, `src/ui/player/persist.rs`, `src/ui/mod.rs`,
`src/ui/handlers/window.rs`,
`src/ui/tests/{visualization_window_tests,window_tests}.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Opening or closing the visualization window writes
  `visualization_window_visible=true`/`false`; the next launch opens it exactly
  when the saved value is true.
- A settings file with `visualization_window_visible=maybe` falls back to
  `false` and reports the unusable value the way the neighbouring keys do.
- The saved value changes only with the visualization window's own open or
  close, not with the main window's or the playlist window's.
- `make check` passes.

## Done
