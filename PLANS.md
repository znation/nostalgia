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

### Options menu: fit every row and add the Playlist window toggle (planned 2026-12-11 by the plan role)

**Why:** The OPTIONS overlay lists 25 rows at 8px spacing with the default 5px
button padding, which is taller than the 1024×768 main window. A layout capture
of the current overlay at that window size reports `Jump to time`, `Play URL...`,
`About Nostalgia`, and `Close` with a drawn text height of `0.0`, and `Close`
lands at y=752, so the menu's lower rows are squeezed to nothing instead of
being readable. Winamp's menus show one compact row per choice. The menu also
has a `Visualization window` row but none for the separate playlist window,
although `Message::TogglePlaylistWindow` already exists and the PL button and
Alt+E publish it.

**Approach:**

- `src/ui/views/options.rs`: add `OPTIONS_ROW_SPACING: f32 = 1.0` and
  `OPTIONS_ROW_PADDING: [f32; 2] = [2.0, 10.0]` (vertical, horizontal),
  documented as the compact chrome the 26 rows need to fit the main window.
  Build every row through `labeled_button(...).padding(OPTIONS_ROW_PADDING)` and
  use `OPTIONS_ROW_SPACING` for the `Column`, keeping the tape heading and
  `PANEL_MAX_WIDTH`. Add `playlist_window_label(bool)` returning
  `Playlist window: Shown` / `Playlist window: Hidden`, and
  `OptionsState::playlist_window_visible`; add its arm to `options_row_label`.
- `src/ui/message/options.rs`: add
  `OptionsChoice::PlaylistWindow` (reusing `Message::TogglePlaylistWindow`) and
  `OptionsRow::PlaylistWindow` directly after `VisualizationWindow`, in both
  `OptionsRow::ALL` (now `[Self; 26]`) and `OptionsRow::message`.
- `src/ui/screen/overlay.rs`: pass
  `playlist_window_visible: player.playlist_window.is_some()` into
  `OptionsState`, the same id test the visualization row uses.
- `src/ui/handlers/window.rs`: in `options_choice`, add
  `OptionsChoice::PlaylistWindow => crate::ui::update(player,
  Message::TogglePlaylistWindow)`, with the same note as the visualization arm
  that the menu row is another publisher of the shared toggle.
- `src/ui/layout_capture.rs`: add `window_limits() -> Limits` for
  `Size::new(1024.0, 768.0)` and `capture_text_in_window`, which lays a tree out
  under those limits. Thread the limits through the existing
  `layout_and_capture`/`layout_tree` internals so `capture_text` keeps its
  current `limits()` behavior.
- Tests: `src/ui/views/tests/options.rs` gains `Playlist window: Hidden/Shown`
  in both state arrays and a fit test using `capture_text_in_window`: the root
  is 1024×768, every captured fragment (the heading included) has
  `y >= 0.0`, `height > 0.0`, and `y + height <= 768.0`, and `Close` is found.
  `src/ui/views/options.rs` gets a `playlist_window_label` unit test;
  `src/ui/message/options/tests.rs` adds the new message pair in draw order;
  `src/ui/tests/options_menu_tests.rs` gains
  `options_playlist_window_row_opens_and_closes_the_window`, mirroring the
  visualization-window test (choose the row, the menu closes and
  `player.playlist_window` is `Some`; the shared toggle closes it again).
- `docs/usage.md`: add `Playlist window: Shown/Hidden` to the menu row list and
  say the row opens and closes the window exactly like PL and Alt+E.
  `docs/invariants.md`: the `## Options menu` section gains the new row, label,
  dispatch, and the fit guarantee with its pin; `## Playlist window` gains the
  menu route beside its other toggles.

**Files touched:** `src/ui/views/options.rs`, `src/ui/message/options.rs`,
`src/ui/screen/overlay.rs`, `src/ui/handlers/window.rs`,
`src/ui/layout_capture.rs`, `src/ui/views/tests/options.rs`,
`src/ui/message/options/tests.rs`, `src/ui/tests/options_menu_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With the playlist window closed, opening OPTIONS shows
  `Playlist window: Hidden`; choosing the row closes the menu and opens the
  550×320 playlist window. With it open the row reads `Shown`, and choosing it
  closes the window — the same result as the PL button, Alt+E, and the window's
  `✕`.
- Laid out at 1024×768, every OPTIONS label from `OPTIONS` through `Close` is
  fully inside the window with nonzero drawn height; no row is squeezed away.
- The keyboard highlight reaches the last row and Enter invokes it, as before.
- `make check` passes.

## Done
