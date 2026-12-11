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

## Done
