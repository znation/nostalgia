# Plans

## Planned

_None yet._

### Playlist window resize, part 1/2: a corner grip that resizes the window (planned 2026-12-11 by the plan role)

**Why:** The base skin's playlist editor is resizable — the reference
`winamp-screenshots/winamp-2.95-stack.png` carries the classic diagonal
resize grip in the window's bottom-right corner — while Nostalgia's separate
playlist window is pinned to 550×320 (`PLAYLIST_WINDOW_SIZE`, with
`secondary_window_settings` setting `resizable: false`). A long list cannot
use a taller window, even though the reference gives this window a resize
grip. iced 0.14 already exposes
`iced::window::drag_resize(id, Direction::SouthEast)`, which runs the OS
resize from a pressed corner exactly as `window::drag` runs the title-bar
move, so this needs no pointer-delta resizing code.

**Approach:**

- `src/ui/message.rs`: add `PlaylistWindowResizeDragged` (the grip's press)
  and `WindowResized(iced::window::Id, iced::Size)` (the window system's
  report), each with a doc comment naming the only publisher and what it
  changes.
- `src/ui/subscriptions/listeners.rs`: rename `window_moved_message` to
  `window_event_message` and map both `iced::window::Event::Moved(point)` to
  `Message::WindowMoved` and `Event::Resized(size)` to
  `Message::WindowResized`; update the import and doc in
  `src/ui/subscriptions/mod.rs`.
- `src/ui/mod.rs`: route `Message::WindowResized` to
  `handlers::window::window_resized` and
  `Message::PlaylistWindowResizeDragged` to
  `handlers::window::playlist_window_resize_dragged`.
- `src/ui/player.rs`: add `playlist_window_size: iced::Size`, initialized to
  `PLAYLIST_WINDOW_SIZE`, with a doc comment saying it is the unshaded size
  and that a resize event refreshes it. Part 2 persists it.
- `src/ui/handlers/window.rs`:
  - `window_resized(player, id, size)` stores `size` only when `id` is the
    stored playlist window and `playlist_window_shaded` is false; a resize
    of the main or visualization window, or the strip the shade toggle
    requests, is ignored.
  - `playlist_window_resize_dragged(player)` returns
    `iced::window::drag_resize(id, iced::window::Direction::SouthEast)` when
    the playlist id is stored and the window is unshaded, else
    `Task::none()`.
  - `playlist_window_target_size(shaded, size)` returns `size` clamped to at
    least `PLAYLIST_WINDOW_SIZE` when unshaded, and that width ×
    `views::SHADED_HEIGHT` when shaded. Update every caller and the existing
    size test.
  - `playlist_window_settings(position, shaded, size)` opens the unshaded
    window `resizable: true` with `min_size: Some(PLAYLIST_WINDOW_SIZE)`, and
    the shaded strip `resizable: false` with `min_size: None`; keep
    `decorations: false` and `exit_on_close_request: false`. Pass the stored
    size from `restore_playlist_window` and `toggle_playlist_window`.
  - `toggle_playlist_window_shade` targets the stored size (so a resized
    window keeps its width through a shade), and batches
    `window::set_min_size`/`window::set_resizable` with the resize so a
    restored shaded window becomes resizable when it unshades and a shaded
    one cannot be edge-resized. Order the shade batch minimum-cleared →
    resize → non-resizable, and the unshade batch resize → minimum-restored
    → resizable, so the old minimum cannot clamp the strip to 320px tall.
- `src/ui/views/mod.rs`: re-export `MINI_TRANSPORT_HEIGHT` beside
  `view_library_strip`.
- `src/ui/views/playlist.rs`: add
  `pub fn view_playlist_resize_grip() -> Element<'static, Message>`, a
  12px-wide, `MINI_TRANSPORT_HEIGHT`-tall `MouseArea` over the raised window
  face whose press publishes `Message::PlaylistWindowResizeDragged`. Draw the
  base skin's three short diagonal light/dark strokes in its bottom-right
  corner with 1px `Container`s, matching the reference capture.
- `src/ui/screen/playlist.rs`: build the footer as a `Row` of
  `player_panels::view_library_footer(player)` followed by
  `views::view_playlist_resize_grip()`, so the grip sits at the window's
  bottom-right and the footer's volume slider ends just left of it.
- Tests: in `src/ui/tests/window_tests.rs`, extend
  `playlist_window_target_size_keeps_the_width_and_shades_to_14px` for a
  resized width and the minimum clamp, assert `playlist_window_settings` is
  resizable with the saved size and minimum while the visualization window
  stays unresizable, add `window_resized_stores_only_the_unshaded_playlist_size`
  (main, visualization, and shaded playlist reports change nothing), and
  `playlist_window_resize_dragged_schedules_work_only_for_an_open_unshaded_id`.
  In `src/ui/views/tests/playlist.rs`, add a layout-capture case that lays
  out `view_playlist_resize_grip` and its press at the grip publishes exactly
  `PlaylistWindowResizeDragged`. Keep the existing view test proving the
  playlist window still draws the shared browse list and footer.
- `docs/usage.md`: after the playlist window's size paragraph, say the
  bottom-right corner carries the base skin's resize grip, that dragging it
  makes the window larger (never smaller than 550×320), that the rows and
  footer reflow to fill it, and that shading a wider window keeps its width.
- `docs/invariants.md` `## Playlist window`: add the grip, the
  `drag_resize` handler, the `window_resized` rule, the minimum size, and the
  shade-mode resizability tasks; add the new tests to its `Pinned by` list.

**Files touched:** `src/ui/message.rs`, `src/ui/subscriptions/listeners.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/player.rs`,
`src/ui/handlers/window.rs`, `src/ui/views/mod.rs`,
`src/ui/views/playlist.rs`, `src/ui/screen/playlist.rs`,
`src/ui/tests/window_tests.rs`, `src/ui/views/tests/playlist.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- The playlist editor window's bottom-right corner shows the reference's
  diagonal resize grip; pressing and dragging it enlarges the window, and
  the browse rows and footer reflow so a list longer than 320px shows more
  rows while the footer stays at the bottom and the volume slider stays at
  its right edge.
- The window cannot be resized below 550×320; the main window and the
  visualization window keep no grip and stay fixed-size.
- Shading a resized window rolls it to the resized width × 14px; unshading
  restores the resized height, and closing and reopening the playlist window
  in the same run keeps that size.
- A press on the grip with no playlist window open, or on a shaded playlist
  window (which draws no grip), schedules nothing.
- `docs/usage.md` and `docs/invariants.md` describe the grip, minimum, and
  shade behavior and name the new tests; `make check` passes.

### Playlist window resize, part 2/2: remember the size across relaunches (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

**Why:** Part 1 lets the playlist editor window grow but the size is lost at
relaunch, while the window's open state, position, and shade are all
remembered. A user who stretched the window for a long list should not have
to stretch it again on the next launch.

**Approach:**

- `src/settings.rs`: add `playlist_window_size: Option<(f32, f32)>` beside
  `playlist_window_position`, `None` until the window is resized from its
  default; add it to `Default`, `from_state_with_maps`, the getter/setter
  pair (`playlist_window_size`, `set_playlist_window_size`), and `PartialEq`.
- `src/settings/text/encode.rs`: after the `playlist_window_position=` line,
  write `playlist_window_size=<w>,<h>` when a size is saved.
- `src/settings/text/mod.rs`: add a `playlist_window_size` arm that parses
  the same `w,h` shape as `parse_window_position` but requires both values
  positive and finite, leaving the size unset and reporting the line when it
  is malformed (a `0`, a negative, a non-number, or a missing half).
- `src/ui/player/persist.rs`: in `persist_settings_if_changed`, set the
  snapshot's size to `Some((width, height))` only when
  `playlist_window_size` differs from `PLAYLIST_WINDOW_SIZE`, so an
  un-resized window writes no line; in `adopt_saved_settings`, set
  `playlist_window_size` from the saved pair when one exists, leaving the
  default otherwise (the target-size clamp keeps a too-small saved value on
  screen).
- Tests: in `src/settings/tests.rs`, add a round-trip case for
  `playlist_window_size=700,420`, an absent-line case, and a malformed-value
  case that reports the line and leaves the size unset. In
  `src/ui/tests/window_tests.rs`, extend
  `saved_playlist_window_state_is_adopted_at_boot` to adopt and clear a saved
  size, and assert `playlist_window_settings` opens at the adopted size. In
  `src/ui/tests/toggle_persist_tests.rs`, add a case that a
  `Message::WindowResized` for the playlist id writes the new size into the
  saved snapshot and a second identical report writes nothing.
- `docs/usage.md`: add the playlist window's saved size to the settings-list
  sentence and say a resized window reopens at that size, clamped on screen.
- `docs/invariants.md` `## Playlist window`: extend the saved-state bullet
  with `playlist_window_size=<w>,<h>`, the `None` default, the clamp, and the
  boot restore; name the new tests in `Pinned by`.

**Files touched:** `src/settings.rs`, `src/settings/text/encode.rs`,
`src/settings/text/mod.rs`, `src/settings/tests.rs`,
`src/ui/player/persist.rs`, `src/ui/tests/window_tests.rs`,
`src/ui/tests/toggle_persist_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- After dragging the playlist window to 700×420 and relaunching, the window
  opens at 700×420 (or the on-screen clamped size when the monitor is
  smaller), and `settings.ini` carries a `playlist_window_size=700,420` line.
- An untouched playlist window writes no `playlist_window_size=` line and
  reopens at 550×320; deleting the line from the file also reopens at
  550×320, and a malformed line is reported and ignored rather than opening a
  zero or negative window.
- A saved size below 550×320 reopens at the 550×320 minimum.
- `docs/usage.md` and `docs/invariants.md` name the saved size and the new
  tests; `make check` passes.

### Remote control: toggle Repeat, Shuffle, and always-on-top (planned 2026-12-11 by the plan role)

**Why:** A second invocation can already drive playback, shade, volume, seek, and
the two separate windows, but not the three on/off transport and window toggles
the transport row, LCD strip, OPTIONS menu, and keyboard expose. `R`, `S`, and
`A` already flip Repeat, Shuffle, and always-on-top through
`Message::ToggleRepeat`, `Message::ToggleShuffle`, and
`Message::ToggleAlwaysOnTop`, so a remote command would run the same message
path as the local control. Scripts and desktop shortcuts need that parity, and
the socket's `Command` already mirrors the transport and window controls.

**Approach:**

- `src/ipc.rs`: add `Command::Repeat`, `Command::Shuffle`, and
  `Command::AlwaysOnTop` beside `PlaylistWindow`/`VisualizationWindow`. Their
  `line()` forms are `repeat`, `shuffle`, and `always-on-top`; `message()`
  returns `Message::ToggleRepeat`, `Message::ToggleShuffle`, and
  `Message::ToggleAlwaysOnTop`. Add the three arms to `parse_line` (they take no
  argument, so the existing extra-argument check refuses one), and say in the
  enum docs that they toggle.
- `src/cli.rs`: recognize `--repeat`, `--shuffle`, and `--always-on-top` as
  `CliAction::Remote` with those commands, add them to `HELP_TEXT` under the
  remote-control flags, and extend `remote_flags_parse_to_their_commands` and
  `help_text_names_every_flag_and_variable`.
- `src/main.rs`: no change; `CliAction::Remote` already sends any command.
- Tests: extend `every_command_parses_back_from_its_wire_line` and
  `each_command_maps_to_its_player_message` in `src/ipc.rs`. In
  `src/ui/tests/transport_tests.rs`, drive `Command::Repeat.message()` and
  `Command::Shuffle.message()` through `assert_toggles_shared_state` so each
  flips its shared flag. In `src/ui/tests/window_tests.rs`, a
  `player_with_window_id` case sends `Command::AlwaysOnTop.message()` through
  `update` and sees the always-on-top flag flip with the window-level task
  scheduled, then flip back.
- `src/repo_hygiene.rs`: add all three flags to the README flag list checked by
  `the_readme_documents_the_cli_flags`.
- `README.md`: add the three flags to the remote-control sentence in `## Usage`.
- `docs/usage.md`: add them to the `## Remote control` command list and say
  they toggle the same flags as the `R`/`S`/`A` keys and the OPTIONS rows
  (`Repeat: On/Off`, `Shuffle: On/Off`, `Always on Top: On/Off`), take no
  argument, and are saved like the local toggles.
- `docs/invariants.md`: extend `## Command line`'s remote-control guarantee with
  the three commands, their round-trip and no-argument rules, and add the new
  tests to its `Pinned by.` list.

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/ui/tests/transport_tests.rs`,
`src/ui/tests/window_tests.rs`, `src/repo_hygiene.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With the player running and Repeat off, `nostalgia --repeat` exits 0 and
  Repeat is on (the transport button's LED lights); a second invocation turns
  it off. `nostalgia --shuffle` does the same for Shuffle.
- `nostalgia --always-on-top` exits 0 and flips the always-on-top flag (the LCD
  strip's `A` lights and the window is pinned above others); a second
  invocation restores the normal level.
- Each command maps to the exact toggle message its local control sends
  (`Message::ToggleRepeat`, `Message::ToggleShuffle`,
  `Message::ToggleAlwaysOnTop`), so a remote toggle redraws and persists
  through the same path as the `R`/`S`/`A` keys and the OPTIONS rows.
- The socket accepts `repeat`, `shuffle`, and `always-on-top` as whole command
  lines and answers `ok repeat` / `ok shuffle` / `ok always-on-top`; each
  command parses back from its `line()`, and `nostalgia --repeat now` (or the
  same for the other two) reports the extra argument and exits 2 without
  contacting the player. `--help` lists all three flags.
- `README.md` names all three flags, and `docs/usage.md` plus
  `docs/invariants.md` describe the same toggle behavior and tests.
- `make check` passes.

## Done
