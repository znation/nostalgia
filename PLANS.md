# Plans

## Planned

_None yet._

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
