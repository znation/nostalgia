# Plans

## Planned

### Playlist editor window, part 1/4: the daemon shell (planned 2026-12-11 by the plan role; split 2026-12-11 by the plan role after a needs-review sizing)

**Why:** Winamp 2.x's playlist editor is its own window, and iced 0.14 can
open a second one, but Nostalgia is built with `iced::application`, whose
`Instance::view` discards the window id (`iced-0.14.0/src/application.rs`) and
which exits when its single window closes. `iced::daemon`
(`iced-0.14.0/src/daemon.rs`) is the multi-window builder: its view receives
the id and it opens no window itself, so the main window must move into boot.
This part migrates the shell with no visible change; parts 2–4 add the
playlist window.

**Approach:**

- `src/ui/mod.rs`: change `init_ui` from `iced::application(boot, update, view)`
  to `iced::daemon(boot, update, view)`. Drop the builder's `.position`,
  `.decorations`, and `.resizable`; keep `.title`, `.theme`, `.default_font`,
  `.font`, and `.subscription`. The daemon view closure becomes
  `|player, _window| screen::view(player)`, and the title and theme closures
  gain the window-id argument and ignore it.
- Move the main window into `boot`: build
  `iced::window::Settings { decorations: false, resizable: false, position:
  handlers::window::launch_position(saved.window_position()),
  ..Default::default() }`, call `iced::window::open(settings)`, and batch the
  returned `Task<Id>` mapped to `Message::WindowIdResolved(Some(id))` with the
  existing boot tasks. Delete the `iced::window::latest()` task.
- Close behavior: `handlers::window::close_window` returns `iced::exit()`;
  subscribe `iced::window::close_requests()` as
  `Message::WindowCloseRequested(iced::window::Id)` and have that handler exit
  for the main id (this part has one window, so an unresolved id exits too).
- Update the doc comments on `window_id_resolved` and
  `Message::WindowIdResolved` that name `latest()`.

**Files touched:** `src/ui/mod.rs`, `src/ui/handlers/window.rs`,
`src/ui/message.rs`, `src/ui/subscriptions/mod.rs`,
`src/ui/tests/window_tests.rs`, `src/ui/tests/subscriptions_tests.rs`.

**Acceptance:**

- Running the app opens the same main window at the saved position with the
  same title-bar, LCD, and library chrome; the title bar's close button and a
  window-manager close request each end the process.
- The window id still resolves at boot, so a saved always-on-top level and a
  saved shade measurement still apply.
- `make check` passes.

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

### Visualization window (planned 2026-12-04 by the plan role)

**Needs review 2026-12-11 by feature: too large for one run**

**Why:** Winamp 2.x runs its visualization in a separate window (fullscreen on
double-click); Nostalgia's only visualizer is the 15 px LCD strip, so the
analyzer can never be more than ten-ish rows tall. This plan builds directly on
the multi-window plumbing of the playlist-window plan.

**Approach:** Part 1: a third window id on `WinampPlayer`, opened from an
OPTIONS row `Visualization`, sized 480×270, drawing the fine analyzer (from the
analyzer plan) or the oscilloscope waveform (from that plan) scaled to the
field, driven by the same spectrum poll subscription. Part 2: double-click
toggles fullscreen through `iced::window::change_mode`
(`Fullscreen { transparent: false }`); Escape leaves it. Part 3: persist
`visualization_window=on|off`.

**Files touched:** `src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/views/`
(visualization view), `src/ui/message.rs`, `src/settings*`, tests.

**Acceptance:** the OPTIONS row opens the window and its tree draws the
analyzer columns scaled to 480×270; a double press publishes the fullscreen
mode change; the spectrum poll runs only while the window is open;
`make check` passes.

### Skins: load a .wsz skin pack (planned 2026-12-04 by the plan role)

**Needs review 2026-12-11 by feature: too large for one run**

**Why:** skins are Winamp 2.x's defining feature and the one surface where
Nostalgia has nothing: every color and bevel is hardcoded in `src/ui/theme.rs`
and `src/ui/bevel.rs` for the base skin. A `.wsz` is a zip of 8bpp indexed
BMPs (`main.bmp`, `eq.bmp`, `play1_list.bmp`) with a fixed region table.

**Approach:** Part 1 (loader seam): a `src/skin.rs` module that opens a `.wsz`
(zip container — add the `zip` crate, the one new dependency; Winamp's BMPs
are uncompressed 8bpp indexed, so decode them in std) and exposes the named
regions (`c_main`, `c_titlebar`, `c_titleres`, `c_text1`–`c_text3`, `c_button`,
`c_led`, `c_led_bg`, `c_trackbar`, `c_slider`, `c_exbutton`, `c_shade`) as
pixel buffers; a malformed pack reports through the existing error-report
style. Part 2 (theme): map the regions into the `theme.rs`/`bevel.rs` builders
so panel faces, buttons, and text colors paint from the loaded skin, with the
base skin as the fallback when no pack is set. Part 3 (picker): a Preferences
row + settings `skin=<path>`, loaded at boot, one stderr line on failure.

**Files touched:** a new `src/skin.rs` (+ tests), `Cargo.toml`,
`src/ui/theme.rs`, `src/ui/bevel.rs`, `src/ui/views/`, `src/settings*`,
`docs/usage.md`.

**Acceptance:** a fixture `.wsz` (built in-test from raw BMP bytes) parses and
its `c_main` region colors a panel style; a corrupt zip falls back to the base
skin with the report line; the base-skin tests stay green with no `skin=` line;
`make check` passes.

## Done
