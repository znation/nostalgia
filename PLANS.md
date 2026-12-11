# Plans

## Planned

_None yet._

### Keyboard: Ctrl+S opens and closes the Save list panel (planned 2026-12-11 by the plan role)

**Why:** Winamp's Ctrl+S opens its Save playlist dialog, but Nostalgia's Save
list naming panel (`SAVE LIST`, `Message::ToggleSaveList`) opens only from the
browse button row and the row context menu. The configurable keymap's `ACTIONS`
table holds the classic chords, but `save-list` is absent from it, so Ctrl+S
publishes nothing and the action cannot be rebound. Ctrl+S is free: plain `S`
(and Shift+S) toggle Shuffle, and `shortcut()` leaves the Control chord
unbound.

**Approach:**

- `src/settings/keymap.rs`: add an `ActionDef` for `save-list` with
  `defaults: &[controlled(character('s'))]` to `ACTIONS`, after the `play-url`
  entry, so the chord is configurable as `key-save-list=<keysym>` like the
  other classic actions.
- `src/ui/shortcuts.rs`: add `"save-list" => Some(Message::ToggleSaveList)` to
  `action_message`. No new arm is needed in `shortcut()`: `message_for_with`
  checks `ACTIONS` defaults through `bound_action` before the classic table,
  so the default chord and its saved override both resolve there. Extend the
  module doc comment's binding list (and `shortcut()`'s Control-chord list) to
  name Ctrl+S beside Ctrl+P and Ctrl+L.
- `src/ui/shortcuts/tests.rs`: add `message_for_maps_ctrl_s_to_save_list`
  (Ctrl+S maps to `Message::ToggleSaveList`; Ctrl+Shift+S, Alt+S, Logo+S,
  Ctrl+Alt+S, and Ctrl+Logo+S map nothing, while plain S and Shift+S still map
  to `Message::ToggleShuffle`) and `a_saved_save_list_chord_replaces_ctrl_s`
  (`keymap.set("save-list", "ctrl+shift+y")` succeeds, that chord maps,
  Ctrl+S stops, and an empty value unbinds it).
- `src/ui/tests/save_list_tests.rs`: add
  `ctrl_s_opens_and_closes_the_save_list_panel` using the existing
  `player_showing_songs()` helper — map Ctrl+S through
  `shortcuts::message_for`, dispatch it, and see the empty `SAVE LIST` panel
  open and a second press close it; a shaded player restores before the panel
  opens. Also pin that on a player with no saveable `CurrentView::Songs` list
  the mapped press schedules no work and opens no panel.
- `docs/usage.md`: in the keyboard paragraph, say Ctrl+S opens and closes the
  Save list naming panel exactly like the browse row's `Save list` button (and
  restores a shaded window first), and add `save-list` to the
  `key-<action>=` action-name list.
- `docs/invariants.md`: add `save-list` to `## Configurable keymap`'s action
  list; in `## Saved playlists` record Ctrl+S as the `Save list` panel's
  keyboard route with the new tests as its pins; and add Ctrl+S to
  `## Search focus`'s list of the player's own Control chords.

**Files touched:** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/save_list_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With no keyboard overrides, Ctrl+S (Control held, no Alt or Logo) maps to
  `Message::ToggleSaveList`; dispatch opens the `SAVE LIST` panel with an empty
  box on a loaded, non-empty shared Songs list, and dispatch again closes it.
- While shaded, Ctrl+S restores the window first and then opens the panel.
- On a view or list with nothing saveable (no shared Songs list, or an empty,
  loading, or failed one), Ctrl+S opens no panel and schedules no work.
- Ctrl+Shift+S, Alt+S, Logo+S, Ctrl+Alt+S, and Ctrl+Logo+S leave the panel
  state unchanged; plain S and Shift+S still toggle Shuffle.
- `key-save-list=ctrl+shift+y` moves the binding: Ctrl+Shift+Y opens the panel
  and Ctrl+S no longer does; `key-save-list=` unbinds it.
- `docs/usage.md` and `docs/invariants.md` list `save-list` among the
  rebindable action names and describe the Ctrl+S route.
- `make check` passes.

### Remote control: set the balance with `--balance <0-100>` (planned 2026-12-11 by the plan role)

**Why:** The player's balance slider is a saved, visible control, and a second
invocation can already set the volume, but not the balance. `--volume` maps a
0–100 percentage onto `Message::VolumeChange`; the balance has no remote
counterpart even though `Message::BalanceChange` is already the slider's own
message and `AppState::set_balance` clamps the value. Scripts and desktop
shortcuts need the same parity the other mixer and transport controls have.

**Approach:**

- `src/ipc.rs`: add `Command::Balance(u8)` beside `Command::Volume`, with
  `line()` returning `balance <level>` and `message()` mapping the percentage
  to the slider's `[-1.0, 1.0]` range as `f32::from(level) / 50.0 - 1.0`
  (0 = hard left, 50 = center, 100 = hard right) and returning
  `Message::BalanceChange`. Add a `"balance"` arm to `parse_line` mirroring
  the volume arm's whole-number 0–100 checks and its missing/above-range/
  extra-argument refusals, and extend the parser's doc comment with the new
  argument.
- `src/cli.rs`: recognize `--balance` as `CliAction::Remote` when it carries a
  valid level; add a `BalanceArgument(Option<String>)` variant and a
  `balance_action` parser mirroring `volume_action`, plus `balance_argument_text`
  naming `--balance` and the 0–100 range; add `--balance <0-100>` to
  `HELP_TEXT` under the remote-control flags.
- `src/main.rs`: print `balance_argument_text` for `BalanceArgument` and exit 2,
  beside the existing volume and seek argument arms.
- Tests: in `src/ipc.rs`, add `Balance(0)`, `Balance(50)`, and `Balance(100)`
  to `every_command_parses_back_from_its_wire_line`, map those three to
  `-1.0`, `0.0`, and `1.0` in `each_command_maps_to_its_player_message`, and
  extend `an_out_of_range_or_malformed_volume_is_refused` (or a sibling
  balance case) with missing, 101, 255, -1, fractional, and extra-argument
  lines plus `ok balance 50` in `an_accepted_reply_is_not_a_refusal`. In
  `src/cli.rs`, extend the remote-flag parse test with `--balance 0`, `50`,
  and `100`, the malformed-argument cases, and `help_text_names_every_flag_and_variable`.
- `src/repo_hygiene.rs`: add `--balance` to the README flag list checked by
  `the_readme_documents_the_cli_flags`.
- `README.md`: add `--balance <0-100>` to the remote-control sentence in
  `## Usage`.
- `docs/usage.md`: add `--balance <0-100>` to the `## Remote control` command
  list, saying 0 is hard left, 50 is center, 100 is hard right, and the
  command sets the same balance the slider shows.
- `docs/invariants.md`: extend `## Command line`'s remote-control guarantee
  with the balance command's range and mapping, its round-trip and
  no-argument rule, and add the new tests to its `Pinned by.` list.

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/main.rs`,
`src/repo_hygiene.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With the player running at a centered balance, `nostalgia --balance 100`
  exits 0 and the balance slider and playback move to hard right; a second
  invocation with `--balance 0` moves them to hard left, and `--balance 50`
  restores exact center. The change reaches the audio backend through the same
  `Message::BalanceChange` path as a slider drag and is saved like any other
  balance change.
- The socket accepts `balance 0`, `balance 50`, and `balance 100` as whole
  command lines and answers `ok balance 0` / `ok balance 50` / `ok balance
  100`; each command parses back from its `line()`. A missing level, `101`,
  `255`, `-1`, a fractional level, or a value followed by another argument is
  refused, and `nostalgia --balance now` reports the bad level and exits 2
  without contacting the player.
- `--help` lists `--balance <0-100>`, `README.md` names the flag, and
  `docs/usage.md` plus `docs/invariants.md` describe the same range and
  mapping.
- `make check` passes.

## Done
