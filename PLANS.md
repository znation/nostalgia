# Plans

## Planned

### Playlist editor window, part 2/4: the independent window (requires part 1/4 landed) (planned 2026-12-11 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** `PL` currently toggles the docked library instead of opening the
separate playlist editor surface the reference shows. Part 1's daemon shell
makes a per-window `view` and `iced::window::{open, close}` usable, so this
part opens, routes, and closes the second window; part 3 fills it with the
browse list, and part 4 remembers it. It also supplies the multi-window
plumbing the Visualization window plan builds on.

**Approach:**

- `WinampPlayer`: add `playlist_window: Option<iced::window::Id>` and
  `playlist_window_visible: bool` (default `false`), with doc comments.
- Messages (`src/ui/message.rs` + `update`): `TogglePlaylistWindow`,
  `WindowOpened(iced::window::Id)`, `WindowClosed(iced::window::Id)`; change
  `WindowMoved(iced::Point)` to `WindowMoved(iced::window::Id, iced::Point)`.
- `handlers::window`: `toggle_playlist_window` closes the window through
  `iced::window::close(id)` when `playlist_window` holds one (clear
  `playlist_window_visible` at once), and otherwise calls
  `iced::window::open(playlist_window_settings())`, stores the returned id
  immediately, sets `playlist_window_visible = true`, and maps the open task
  to `WindowOpened`. `playlist_window_settings()` returns
  `window::Settings { size: Size::new(550.0, 320.0), decorations: false,
  resizable: false, ..Default::default() }`. `window_opened` confirms the
  stored id; `window_closed` clears that id and the flag when the closed
  window is the playlist (a main-window close exits); `window_close_requested`
  exits for the main id and closes the playlist for its id; `window_moved(player, id, point)`
  stores `window_position` only when `id == window_id`.
- `screen`: add `screen::view_for(player, window)`, which the daemon view
  closure calls. It returns `screen::playlist::view_playlist(player)` when
  `player.playlist_window == Some(window)` and `screen::view(player)`
  otherwise. New `src/ui/screen/playlist.rs` holds a placeholder
  `view_playlist`: `views::view_title_band("NOSTALGIA PLAYLIST")` over an empty
  panel. Keep `screen::view` as the main tree so the existing view tests are
  unchanged.
- `src/ui/views/transport.rs`: the PL toggle publishes
  `Message::TogglePlaylistWindow` and is built from
  `playlist_window_visible` for its sunken state (rename the helper/parameter
  from `library_panel_toggle`/`library_panel_visible`).
  `src/ui/shortcuts.rs`: Alt+E maps to `TogglePlaylistWindow`. The Options
  menu's `Library: Shown/Hidden` row keeps `Message::ToggleLibraryPanel` and
  the docked panel.
- `subscriptions`: add `iced::window::close_events()` → `Message::WindowClosed`,
  and pass the window id through `window_moved_message`.
- The `.title` closure names the playlist id `NOSTALGIA PLAYLIST` and the main
  id `player.window_title()`.
- `docs/usage.md`: the PL paragraph and the Alt+E sentence;
  `docs/invariants.md` `## UI layout`'s PL bullet.

**Files touched:** `src/ui/mod.rs`, `src/ui/message.rs`, `src/ui/player.rs`,
`src/ui/handlers/window.rs`, `src/ui/screen/{mod,playlist}.rs`,
`src/ui/subscriptions/{mod,listeners}.rs`, `src/ui/views/transport.rs`,
`src/ui/shortcuts.rs`, `docs/usage.md`, `docs/invariants.md`, and the window,
subscriptions, transport, and shortcut tests.

**Acceptance:**

- `PL` or Alt+E opens a second undecorated window titled `NOSTALGIA PLAYLIST`;
  doing it again closes it and the PL button stops looking pressed.
- The Options menu's `Library: Shown/Hidden` row still shows and hides the
  docked library column in the main window, whether or not the playlist
  window is open.
- The main window's close button ends the process; closing the playlist window
  through the window manager leaves the main window running and clears the PL
  pressed state.
- Moving the playlist window leaves the saved main-window position unchanged.
- `make check` passes.

### Playlist editor window, part 3/4: the playlist surface (requires part 2/4 landed) (planned 2026-12-11 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** part 2 opens an empty shell. The playlist window should show the same
playlist the docked panel shows, with its own title bar so it can be moved and
closed, matching the reference's playlist editor window.

**Approach:**

- `screen/player_panels.rs`: extract the footer block into
  `view_library_footer(player) -> Element` and have `view_player_panels` call
  it; `screen/playlist.rs` uses it too.
- `screen/playlist.rs`: `view_playlist` becomes a `Column` of
  `views::view_playlist_title_bar()` and
  `screen::library::view_library(player, footer)`, so the playlist window draws
  the current browse level's band, Back/Retry/nav/search controls, rows, and
  footer transport from the same `WinampPlayer` state as the main window.
- New `src/ui/views/playlist.rs`: `view_playlist_title_bar()` reuses
  `title_bar::title_band_content` (made `pub(super)`) inside a raised 12px
  band, wraps the band in a `MouseArea` publishing
  `Message::PlaylistWindowDragged`, and places a
  `title_bar::title_bar_glyph_button("✕", …)` publishing
  `Message::ClosePlaylistWindow` at the right; export both from
  `views/mod.rs`.
- Messages/handlers: `PlaylistWindowDragged` → `iced::window::drag(id)` when
  `playlist_window` holds an id; `ClosePlaylistWindow` →
  `iced::window::close(id)` (the `WindowClosed` arm from part 2 clears the
  state).
- `docs/usage.md`: describe the playlist window's title bar, close button, and
  drag. `docs/invariants.md`: add a `## Playlist window` section pinning the
  shared-list and footer guarantee and the new tests.
- Tests: `src/ui/views/tests/playlist.rs` for the title bar's label, close
  message, and drag message; `src/ui/tests/playlist_window_tests.rs` for
  `view_for` returning the playlist tree (with the loaded browse rows and
  footer text) for the playlist id and the main tree for the main id, and for
  both handlers scheduling work only with an open playlist id.

**Files touched:** `src/ui/screen/{playlist,player_panels,mod}.rs`,
`src/ui/views/{playlist,mod,title_bar}.rs`, `src/ui/views/tests/mod.rs`,
`src/ui/handlers/window.rs`, `src/ui/message.rs`,
`src/ui/tests/{playlist_window_tests,mod}.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- With the sample library loaded and a playlist window open, the window shows
  the same browse rows, search box, and footer transport as the docked panel;
  a selection or playback made there appears in the main window and vice
  versa.
- The title bar's `✕` closes the window; pressing and dragging the title bar
  moves it.
- `make check` passes.

### Playlist editor window, part 4/4: remembering the window (requires part 3/4 landed) (planned 2026-12-11 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** Winamp remembers whether the playlist editor was open and where it
sat; part 3's window forgets both on relaunch, while the main window already
saves `window_position=` and the shade/panel flags.

**Approach:**

- `src/settings.rs`: add `playlist_window_visible: bool` (default `false`) and
  `playlist_window_position: Option<(f32, f32)>`, with
  `playlist_window_visible()`/`set_playlist_window_visible` and
  `playlist_window_position()`/`set_playlist_window_position`, included in the
  derived equality.
- `src/settings/text/{encode,mod}.rs`: write
  `playlist_window_visible=<bool>` beside `library_panel_visible=` and a
  conditional `playlist_window_position=<x>,<y>` beside `window_position=` (no
  line when unset); parse it with `parse_into` and the existing
  `parse_window_position`, reporting an unusable value like the neighbouring
  keys.
- `src/ui/player/persist.rs`: `persist_settings_if_changed` snapshots
  `self.playlist_window_visible` and `self.playlist_window_position`;
  `adopt_saved_settings` restores both.
- `src/ui/mod.rs` boot: after `adopt_saved_settings`, batch
  `handlers::window::restore_playlist_window(&mut player)`, which opens the
  window (through `playlist_window_settings`) when the restored flag holds, at
  `playlist_launch_position(player.playlist_window_position)`, and stores its
  id.
- `src/ui/handlers/window.rs`: `playlist_window_settings` takes the launch
  `Position`; add `playlist_launch_position(saved)` with its own
  `PLAYLIST_LAUNCH_POSITION: OnceLock<(f32, f32)>` and a
  `clamped_playlist_position` counterpart to `clamped_saved_position`, sharing
  `clamp_into_monitor`; `window_moved` stores `playlist_window_position` when
  the moved id is `playlist_window` and `window_position` when it is
  `window_id`; `toggle_playlist_window` and the `WindowClosed` arm keep
  `playlist_window_visible` in sync.
- Tests: `src/settings/tests.rs` and the text parse/encode tests for the two
  lines and a bad position; `src/ui/tests/window_tests.rs` for boot restore
  (true opens, false does not), a playlist move storing its own position, and
  independence from the main position; the clamp test for the playlist launch
  position.
- `docs/usage.md`: add the playlist window's open state and position to the
  persisted-settings paragraph. `docs/invariants.md`: extend `## Settings
  persistence` and `## Playlist window`.

**Files touched:** `src/settings.rs`, `src/settings/text/{encode,mod}.rs`,
`src/settings/tests.rs`, `src/ui/player/persist.rs`, `src/ui/mod.rs`,
`src/ui/handlers/window.rs`, `src/ui/tests/window_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Opening or closing the playlist window writes
  `playlist_window_visible=true`/`false`; the next launch opens it exactly when
  the saved value is true.
- Moving the playlist window writes `playlist_window_position=<x>,<y>`; the next
  launch reopens it there, clamped on-screen like the main window when the
  saved point is off-screen.
- Moving the playlist window does not change `window_position=`, and moving the
  main window does not change `playlist_window_position=`.
- `make check` passes.

### Visualization window, part 1/4: the window shell (requires Playlist editor window part 2/4 landed) (planned 2026-12-04 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** Winamp 2.x runs its visualization in a window of its own, while
Nostalgia's only visualizer is the 24 px LCD row (`LCD_VISUALIZER_HEIGHT` in
`src/ui/views/now_playing/visualizer.rs`), so the analyzer can never be taller
than that row. The playlist-window plan's part 2/4 supplies the daemon's
per-window routing (`screen::view_for`, the `WindowOpened`/`WindowClosed`
messages, and the open/close idiom for a second window); this part adds the
visualization window on that plumbing with a placeholder field, and part 2/4
fills the field with the live analyzer and waveform.

**Approach:**

- `WinampPlayer` (`src/ui/player.rs`): add
  `visualization_window: Option<iced::window::Id>` with a doc comment,
  defaulting to `None`.
- `src/ui/message.rs` + `src/ui/mod.rs` update: add
  `ToggleVisualizationWindow`, `VisualizationWindowOpened(iced::window::Id)`,
  `VisualizationWindowDragged`, and `CloseVisualizationWindow`.
- `src/ui/handlers/window.rs`: `toggle_visualization_window` closes the window
  through `iced::window::close` when `visualization_window` holds an id
  (clearing it at once), and otherwise opens `visualization_window_settings()`
  (`iced::window::Settings { size: Size::new(480.0, 270.0),
  decorations: false, resizable: false, ..Default::default() }`), stores the
  id `iced::window::open` returns, and maps its task to
  `VisualizationWindowOpened`. Add `visualization_window_opened`,
  `visualization_window_dragged` (`iced::window::drag`), and
  `close_visualization_window` (`iced::window::close`). Extend the
  `window_closed`/`window_close_requested` handlers from playlist part 2/4 to
  clear the visualization id when the event names it, keeping the main-window
  exit and the playlist branch as they are.
- `src/ui/screen/mod.rs`: add a `visualization` module and extend `view_for`
  from playlist part 2/4 to return
  `screen::visualization::view_visualization(player)` when
  `player.visualization_window == Some(window)`.
- New `src/ui/screen/visualization.rs`: `view_visualization` stacks
  `views::view_visualization_title_bar()` over a black field that fills the
  rest of the 480×270 body.
- New `src/ui/views/visualization.rs`: `view_visualization_title_bar()` wraps
  `title_bar::title_band_content("NOSTALGIA VISUALIZATION")` (made
  `pub(super)`) in a raised band and a `MouseArea` publishing
  `VisualizationWindowDragged`, with
  `title_bar::title_bar_glyph_button("✕", Message::CloseVisualizationWindow)`
  at the right; export it from `views/mod.rs`.
- OPTIONS: `OptionsChoice::VisualizationWindow` (reusing
  `Message::ToggleVisualizationWindow`) and `OptionsRow::VisualizationWindow`
  in `src/ui/message/options.rs`, placed after `Visualizer`, with
  `OptionsRow::ALL` grown to 25; `visualization_window_label(bool)` in
  `src/ui/views/options.rs` reading `Visualization window: Shown`/`Hidden`;
  `OptionsState` gains `visualization_window_visible`, filled in
  `src/ui/screen/overlay.rs` from `player.visualization_window.is_some()`;
  `handlers::window::options_choice` routes the new choice.
- `src/ui/mod.rs` `.title` closure: name the visualization id
  `NOSTALGIA VISUALIZATION`, leaving the playlist and main names as playlist
  part 2/4 sets them.
- `docs/usage.md`: the new OPTIONS row and the window's title bar and close
  control. `docs/invariants.md`: add `## Visualization window` pinning open,
  close, and the id routing.

**Files touched:** `src/ui/player.rs`, `src/ui/message.rs`,
`src/ui/message/options.rs` (+ its tests), `src/ui/handlers/window.rs`,
`src/ui/screen/{mod,visualization}.rs`,
`src/ui/views/{mod,visualization,options}.rs`, `src/ui/screen/overlay.rs`,
`src/ui/mod.rs`,
`src/ui/tests/{mod,visualization_window_tests,window_tests,options_menu_tests}.rs`,
`src/ui/views/tests/options.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- Choosing the OPTIONS menu's `Visualization window: Shown` row opens a second
  undecorated 480×270 window titled `NOSTALGIA VISUALIZATION`; choosing it
  again (or its `✕`) closes the window and the row reads `Hidden` again.
- Closing the visualization window through the window manager leaves the main
  window running; the main window's close button still ends the process.
- Pressing and dragging the title band moves the visualization window without
  changing the saved main-window position.
- `make check` passes.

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

### Skins: load a .wsz skin pack, part 1/4: the pack loader (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** skins are Winamp 2.x's defining feature and the one surface where
Nostalgia has nothing: every color is a compile-time constant in
`src/ui/theme.rs`, so nothing can repaint from a pack. A `.wsz` is a zip of
classic-skin bitmaps (`main.bmp`, `titlebar.bmp`, `cbuttons.bmp`, `pledit.bmp`,
…), a `pledit.txt` color list, and a 24-row `viscolor.txt` analyzer
palette. Nothing in the tree reads a zip or an indexed BMP, so this part adds
that seam and touches no UI.

**Approach:**

- New `src/skin.rs`, declared `pub mod skin;` in `src/main.rs`:
  `Skin::load(bytes: &[u8]) -> Result<Skin, SkinError>` reads the zip. Add the
  `zip` crate to `Cargo.toml` (the one new dependency: a `.wsz` is a deflate
  zip and std has no inflate) with its default features.
- Match the pack's entries by file name, ASCII case-insensitively: the images
  `main.bmp`, `titlebar.bmp`, `cbuttons.bmp`, `text.bmp`, `numbers.bmp`,
  `playpaus.bmp`, `shufrep.bmp`, `posbar.bmp`, `volume.bmp`, `balance.bmp`,
  `eqmain.bmp`, `eq_ex.bmp`, `pledit.bmp`, `monoster.bmp`, `video.bmp`, plus
  `pledit.txt` and `viscolor.txt`. Only `main.bmp` is required; an absent
  optional entry stays absent.
- Decode uncompressed (`BI_RGB`) 8-bpp indexed and 24-bpp BMPs in std:
  bottom-up rows or negative-height top-down rows, each row padded to four
  bytes, an 8-bpp palette of up to 256 `[u8; 3]` entries. Any other depth or
  compression is a `SkinError` naming the entry.
- Expose `Skin { images: BTreeMap<String, Image>, playlist: PlaylistColors,
  vis: Vec<[u8; 3]> }`. `Image` carries width/height and offers
  `pixel(x, y) -> Option<[u8; 3]>`, `dominant_color()` and
  `dominant_color_except(excluded)` (frequency over decoded RGB).
  `PlaylistColors` holds the `[Text]` keys `Normal`, `Current`, `NormalBG`,
  `SelectedBG`, `MbFG` and `MbBG` from `pledit.txt` (`#RRGGBB` or decimal
  `r,g,b`), each optional; `vis` is the `r,g,b` rows of `viscolor.txt`.
- Treat the pack as untrusted: at most 64 entries, each declared uncompressed
  size ≤ 8 MiB and the total ≤ 32 MiB, BMP dimensions 1..=4096; exceeding a
  limit returns `SkinError` instead of allocating. An unparseable
  `pledit.txt`/`viscolor.txt` row is skipped, leaving the mapping's fallback.
- `SkinError` implements `Display` + `std::error::Error`, naming the entry and
  the reason.

**Files touched:** `src/skin.rs` (new, with `#[cfg(test)]` tests),
`src/main.rs`, `Cargo.toml`, `Cargo.lock`.

**Acceptance:** a fixture `.wsz` built in-test from hand-built 2×2 and 2×1
BMP bytes (zip entries written by the `zip` writer) parses, and `pixel`
returns the color its header and palette placed there, `dominant_color`
returns the color covering more pixels, and the fixture `pledit.txt` and
`viscolor.txt` values are exposed; a non-zip byte string, a pack with no
`main.bmp`, a 32-bpp BMP, and a pack over the entry/size cap each return
`Err` whose message names the entry; `make check` passes.

### Skins: load a .wsz skin pack, part 2/4: a runtime palette for the chrome (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** `src/ui/theme.rs` declares every chrome color as a `pub const`, so
the value is compiled in and no loaded pack can change one. Before a pack can
recolor anything, the color set has to become runtime data behind accessor
functions. This part is a mechanical seam: with no skin installed, every
color stays exactly today's.

**Approach:**

- In `src/ui/theme.rs`, add `Colors`, one field per color constant
  (`window_background`, `text`, `title_blue`, `title_bar_fill`, `title_text`,
  `title_tape`, `title_tape_shadow`, `title_tape_brushed`, `lcd_green`,
  `lcd_green_dim`, `lcd_red`, `row_highlight`, `playing_row_text`,
  `panel_edge_light`, `panel_edge_dark`, `window_edge_outline`,
  `button_face`, `button_face_hovered`, `button_face_pressed`, `button_text`,
  `button_edge_light`, `led_on`, `led_off`, `lcd_background`,
  `lcd_inset_black`, `volume_slider_fill`, `balance_slider_fill`,
  `eq_gain_low`, `eq_gain_mid`, `eq_gain_high`) plus the analyzer colors
  `analyzer_ramp: [Color; 12]` and `analyzer_peak`. `Colors::base()` returns
  today's literals.
- A `static COLORS: OnceLock<Colors>` with `theme::colors() -> &'static Colors`
  (`get_or_init(Colors::base)`); replace each `pub const NAME: Color` with
  `pub fn name() -> Color` reading the field (`TEXT` → `text()`,
  `BUTTON_FACE_PRESSED` → `button_face_pressed()`). No installer yet: part 3/4
  adds one and installs before the first view.
- Move `LCD_VISUALIZER_RAMP` and `LCD_VISUALIZER_PEAK_COLOR` out of
  `src/ui/views/now_playing/visualizer.rs` into that `Colors` value, read by
  `theme::analyzer_ramp()` and `theme::analyzer_peak()` in
  `visualizer_bar_segments` and the peak marker.
- Rewrite every `theme::NAME` use to `theme::name()` across `src/ui` —
  `bevel.rs`, `style.rs`, `style/*`, `screen/mod.rs`, `views/**`, and every
  test that asserts a color value — and rename the `theme::NAME` prose in
  `docs/invariants.md` (its base-skin color section) to the accessors. This is
  a spelling change only: no color value, layout, or branch changes.

**Files touched:** `src/ui/theme.rs`, `src/ui/bevel.rs`, `src/ui/style.rs`,
`src/ui/style/*`, `src/ui/screen/mod.rs`, `src/ui/views/**` (including
`now_playing/visualizer.rs`), `src/ui/tests/*` and `src/ui/views/tests/*`,
`docs/invariants.md`.

**Acceptance:** `theme::colors()` with nothing installed returns a `Colors`
whose every field and ramp step equals today's documented literal (one test
pins them all, including the 12 ramp colors); the old `pub const` color items
are gone, so any unconverted `theme::UPPER_CASE` reference fails the build and
none remains in `src` or `docs/invariants.md`; the existing view/render tests
pass with the same expected colors, spelled through the accessors;
`make check` passes.

### Skins: load a .wsz skin pack, part 3/4: map a pack to the palette and load it at boot (requires parts 1/4 and 2/4 landed) (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** part 1/4 parses a pack and part 2/4 exposes a runtime `Colors`;
nothing turns the former into the latter, and no launch reads a pack. This
part adds the deterministic mapping and the `skin=<path>` settings line, and
installs the mapped palette before the first view; a bad path falls back to
the base skin with one stderr report.

**Approach:**

- `impl Colors { pub fn from_skin(skin: &Skin) -> Colors }` in
  `src/ui/theme.rs`. Inputs: `face` = `main.bmp`'s `dominant_color` (fall back
  to the base window face); `glyph` = `numbers.bmp`'s
  `dominant_color_except` its most common color; `volume`/`balance` = the same
  rule on those images; `playlist` colors and `vis` rows from part 1/4.
  Derivation:
  - `window_background` = face; `panel_edge_light` = lighten(face, 20%);
    `panel_edge_dark` = darken(face, 12%); `window_edge_outline` =
    darken(face, 25%); `title_bar_fill` = darken(face, 10%); `title_text` =
    contrast(title_bar_fill).
  - `text` = `Normal` else contrast(face); `row_highlight` = `SelectedBG`
    else lighten(face, 30%); `playing_row_text` = `Current` else
    contrast(row_highlight); `title_blue` = `row_highlight`.
  - `button_face` = lighten(face, 35%); `button_face_hovered` =
    lighten(face, 40%); `button_face_pressed` = lighten(face, 26%);
    `button_text` = contrast(button_face); `button_edge_light` =
    lighten(button_face, 25%).
  - `lcd_green` = glyph else base; `lcd_green_dim` = scale(lcd_green, 35%);
    `lcd_background` = darken(face, 35%); `lcd_inset_black` = black;
    `lcd_red` = base red; `led_on` = glyph else base; `led_off` =
    darken(led_on, 80%).
  - `volume_slider_fill`/`balance_slider_fill` = those images' glyph color
    else base.
  - With `vis` holding at least 24 rows, `analyzer_ramp()[i]` = `vis` row
    `2*i` for `i` 0..12 and `analyzer_peak` = the last row; `eq_gain_low`/
    `mid`/`high` = ramp steps 3, 8 and 11. With no `viscolor.txt` (or fewer
    than 24 rows), all keep the base values.
  - `title_tape`, `title_tape_shadow` and `title_tape_brushed` keep the base
    values for every pack: the gold section-label tape is drawn chrome, with
    no reliable color source in the classic pack. Document that in the
    function's doc comment.
  - Private helpers over `Color`: `lighten`/`darken` (scale each channel by a
    documented fraction), `scale`, and `contrast` (white or black by
    luminance).
- `src/settings.rs`: a UI-owned `skin: Option<String>` with `skin()` and
  `set_skin()`, defaulting to `None`, added to the exhaustive `scalars_match`
  destructuring; `apply_to` leaves it alone (it is not `AppState` data) and
  `from_state` starts it `None`.
- `src/settings/text/encode.rs` writes `skin=<path>` through `one_line` when
  set; `src/settings/text/mod.rs` parses `skin` with `non_empty`, like
  `title_format`. Add round-trip cases to `src/settings/tests.rs`.
- `src/skin.rs`: `pub fn load_file(path: &Path) -> Result<Skin, SkinError>`
  (read the bytes, then `Skin::load`) for the boot path and part 4/4's row to
  share.
- `src/ui/theme.rs`: `pub fn install_colors(colors: Colors) -> bool`
  (`COLORS.set`), and `pub fn boot_colors(path: Option<&str>) -> (Colors,
  Option<String>)`: `None` → `(Colors::base(), None)`; `Some` →
  `skin::load_file`, `Colors::from_skin` → `(colors, None)`; a read or parse
  failure → `(Colors::base(), Some(skin_failure_report(path, &error)))`, whose
  text names the path, the reason, and that the base skin is used.
- `src/ui/mod.rs` `init_ui`: before `iced::application`, call
  `theme::boot_colors(saved.skin())`, `theme::install_colors(colors)`, and
  `eprintln!` the report when present, so the palette is installed before the
  first `winamp_theme()` call.
- `docs/usage.md`: one sentence in the settings section that `skin=<path>`
  loads a `.wsz` pack at launch and the base skin is used when the path
  cannot be read.
- `docs/invariants.md`: record the new guarantee — no `skin=` line means the
  documented base colors, and an unreadable pack falls back to them — pinned
  by the `from_skin`/`boot_colors` tests.

**Files touched:** `src/skin.rs` (`load_file`), `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/settings.rs`, `src/settings/text/{encode,mod}.rs`,
`src/settings/tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:** with a fixture pack whose `main.bmp` is mostly `#101020`,
whose `numbers.bmp` glyph is `#00cc44`, and whose `pledit.txt`
`SelectedBG=#204080`, `Colors::from_skin` returns those values for
`window_background`, `lcd_green` and `row_highlight`, derives the bevels and
button faces by the stated fractions, and reads the fixture `viscolor.txt`
into the 12-step ramp; a pack with only `main.bmp` still returns a complete
`Colors` (every field populated, tape values at base); `boot_colors(None)` is
the base palette with no report and `boot_colors(Some(missing))` is the base
palette with a report naming the path and reason; the settings file round-trips
`skin=<path>` and omits the line when unset; `make check` passes.

### Skins: load a .wsz skin pack, part 4/4: the Preferences skin row (requires part 3/4 landed) (planned 2026-12-04 by the plan role; re-split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** after part 3/4 a pack can be selected only by hand-editing the
settings file. Winamp picks its skin from Preferences, so this part adds the
row and saves the pick; because the palette is installed once before the
first view, the row says the choice applies at the next launch.

**Approach:**

- `src/ui/message.rs`: `PreferencesSkinChanged(String)` for a keystroke and
  `PreferencesSkinSubmitted` for Enter, beside the existing Preferences
  messages.
- `src/ui/player.rs`: `preferences_skin_text: String`,
  `preferences_skin_note: Option<String>`, and `skin_path: Option<String>`,
  each defaulted in the player constructor.
- `src/ui/player/persist.rs`: `adopt_saved_settings` seeds `skin_path` from
  `saved.skin()`; the snapshot `persist_settings_if_changed` builds calls
  `set_skin(self.skin_path.clone())`.
- `src/ui/handlers/preferences.rs`: `toggle_preferences` seeds
  `preferences_skin_text` from `skin_path` and clears the note;
  `preferences_skin_changed` stores the text and clears the note;
  `preferences_skin_submitted` trims the text — empty clears `skin_path`
  with a restart note, otherwise `skin::load_file`: on success set `skin_path`
  and show `PREFERENCES_SKIN_RESTART_NOTE`, on failure keep the previous path
  and show `PREFERENCES_SKIN_FAILURE_NOTE` followed by the error, as the
  device row does.
- `src/ui/views/preferences.rs`: a `Skin file:` label, a `chrome_text_input`
  with a `PREFERENCES_SKIN_INPUT_ID`, and the note when present, following
  the device row's shape; export the new constants.
- `src/ui/mod.rs`: route both messages to the handlers in `update`.
- `src/ui/tests/preferences_tests.rs`: opening seeds the box from the saved
  path; a valid fixture pack path is accepted, stored, and shows the restart
  note; a missing path keeps the previous value with the failure note and
  keeps the panel open; an empty box clears the saved path.
- `docs/usage.md`: add the row to the Preferences panel description and note
  that the skin applies at the next launch.

**Files touched:** `src/ui/message.rs`, `src/ui/player.rs`,
`src/ui/player/persist.rs`, `src/ui/handlers/preferences.rs`,
`src/ui/views/preferences.rs`, `src/ui/mod.rs`,
`src/ui/tests/preferences_tests.rs`, `docs/usage.md`.

**Acceptance:** opening Preferences shows the saved skin path in a
`Skin file:` box; entering a readable fixture `.wsz` path and pressing Enter
stores that path in the settings file and shows the restart note; entering a
missing path leaves the saved value and the base skin in place, shows the
failure note naming the reason, and leaves the panel open; clearing the box
and pressing Enter removes the `skin=` line; `make check` passes.

## Done
