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

### Playlist editor window: window-shade mode (requires Playlist editor window part 4/4 landed) (planned 2026-12-11 by the plan role)

**Why:** The playlist editor window has no rolled-up state. The base skin's
windowshade capture (`winamp-screenshots/winamp-2.05-windowshade.gif`) shows it
as a single 14px strip beside the main window's strip, carrying the current
track and its length. The main window already rolls up to `views::SHADED_HEIGHT`
(14px); the playlist window should roll up the same way instead of staying a
550×320 list.

**Approach:**

- `src/ui/player.rs`: add `playlist_window_shaded: bool` (default `false`)
  beside `playlist_window_visible`, initialized in the constructor; document
  that it is layout state only and is not persisted, like the open flag.
- `src/ui/message.rs`: add `TogglePlaylistWindowShade` beside
  `PlaylistWindowDragged`/`ClosePlaylistWindow`; `src/ui/mod.rs` dispatches it
  to `handlers::window::toggle_playlist_window_shade`.
- `src/ui/handlers/window.rs`: add
  `PLAYLIST_WINDOW_SIZE: iced::Size = iced::Size::new(550.0, 320.0)` and use it
  in `playlist_window_settings`; add pure
  `playlist_window_target_size(shaded: bool) -> iced::Size` returning
  `PLAYLIST_WINDOW_SIZE` or
  `iced::Size::new(PLAYLIST_WINDOW_SIZE.width, views::SHADED_HEIGHT)`.
  `toggle_playlist_window_shade` flips the flag and, when `playlist_window`
  holds an id, returns `iced::window::resize(id, playlist_window_target_size(
  shaded))`; without an id it only flips the flag. Opening in
  `toggle_playlist_window` and `window_closed`'s playlist arm reset the flag to
  `false`, so a reopened window starts unshaded.
- `src/ui/views/playlist.rs`: `view_playlist_title_bar` gains a `□` button left
  of `✕` publishing `Message::TogglePlaylistWindowShade`, and its drag region
  gains `.on_double_click(Message::TogglePlaylistWindowShade)`. New
  `view_playlist_shade_strip(number, artist, label, time)` builds the 14px
  raised bar: a drag `MouseArea` (press → `PlaylistWindowDragged`, double click
  → `TogglePlaylistWindowShade`) carrying the number/artist/title text and the
  track's total time in `theme::lcd_green()` at the title bar's 8px text size,
  with `□` (restore) and `✕` (close) glyph buttons. Export it from
  `src/ui/views/mod.rs`.
- `src/ui/screen/playlist.rs`: when `player.playlist_window_shaded`, draw only
  `views::view_playlist_shade_strip(...)`, resolving the strings under one
  state lock through `now_playing_number`, `now_playing_artist`,
  `now_playing_label`, and `now_playing_time`; otherwise keep the existing
  title bar plus shared library column.
- Tests: `src/ui/views/tests/playlist.rs` for the title bar's shade button and
  the strip's drawn number/artist/title/time and its three published messages;
  `src/ui/tests/playlist_window_tests.rs` for the shaded playlist view drawing
  the strip and no browse rows while the unshaded view is unchanged;
  `src/ui/tests/window_tests.rs` for `playlist_window_target_size` and for the
  toggle flipping the flag and scheduling a resize only with an open playlist
  id, plus the reset on close.
- `docs/usage.md`: add the playlist window's shade behavior, its `□` and
  double-click, and that a reopened window starts unshaded. `docs/invariants.md`
  `## Playlist window`: add the strip's guarantee and its new test pins.

**Files touched:** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/window.rs`, `src/ui/views/playlist.rs`, `src/ui/views/mod.rs`,
`src/ui/screen/playlist.rs`, `src/ui/views/tests/playlist.rs`,
`src/ui/tests/{playlist_window_tests,window_tests}.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- With a track current and the playlist window open, pressing its title bar's
  `□` (or double-clicking the band) resizes the window to 550×14 and the strip
  shows the track's number/artist/title and its total length in LCD green; the
  browse list is gone.
- The shaded strip's `□` (or a double click) restores the 550×320 window with
  its rows and selection unchanged.
- The strip's `✕` closes the playlist window and raises the PL button; closing
  while shaded and reopening shows the unshaded window.
- `make check` passes.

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
