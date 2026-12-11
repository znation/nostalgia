# Plans

## Planned

_None yet._

### Keyboard: Ctrl+L opens and closes the Play URL panel (planned 2026-12-11 by the plan role)

**Why:** Winamp's Ctrl+L opens its Open URL dialog, but Nostalgia's Play URL
panel has only the OPTIONS menu's `Play URL...` row: no keyboard route opens
or closes it. The panel's toggle already exists as
`Message::TogglePlayUrl`, and the configurable keymap's `ACTIONS` table holds
the classic chords, but `play-url` is absent from it. Ctrl+L is free: no
action claims it, the classic table maps no letter `l` under Control, and
`shortcut()` leaves it unbound, so the chord publishes nothing today.

**Approach:**

- `src/settings/keymap.rs`: add an `ActionDef` for `play-url` with
  `defaults: &[controlled(character('l'))]` to `ACTIONS`, after the
  `jump-file` entry, so the chord is configurable as
  `key-play-url=<keysym>` like the other classic actions.
- `src/ui/shortcuts.rs`: add `"play-url" => Some(Message::TogglePlayUrl)` to
  `action_message`. No new arm is needed in `shortcut()`: `message_for_with`
  checks `ACTIONS` defaults through `bound_action` before the classic table,
  so the default chord and its saved override both resolve there. Extend the
  module doc comment's binding list (and `shortcut()`'s Control-chord list) to
  name Ctrl+L beside Ctrl+W and Ctrl+J.
- `src/ui/shortcuts/tests.rs`: add `message_for_maps_ctrl_l_to_play_url`
  (Ctrl+L maps; Ctrl+Shift+L, Alt+L, Logo+L, Ctrl+Alt+L, Ctrl+Logo+L, plain L,
  and Shift+L map nothing) and `a_saved_play_url_chord_replaces_ctrl_l`
  (`keymap.set("play-url", "ctrl+shift+u")` succeeds, that chord maps,
  Ctrl+L stops, and an empty value unbinds it).
- `src/ui/tests/shortcuts_tests.rs`: add
  `ctrl_l_opens_and_closes_the_play_url_panel` — map Ctrl+L through
  `shortcuts::message_for`, dispatch it, and see the empty panel open and then
  close; a shaded player restores before the panel opens.
- `docs/usage.md`: in the keyboard paragraph, say Ctrl+L opens and closes the
  Play URL panel exactly like the OPTIONS menu's `Play URL...` row (and
  restores a shaded window first), and add `play-url` to the
  `key-<action>=` action-name list after `jump-file`.
- `docs/invariants.md`: add `play-url` to `## Configurable keymap`'s action
  list, and in `## Play URL panel` record Ctrl+L as the Play URL row's
  keyboard route with the new tests as its pins.

**Files touched:** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/shortcuts_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With no keyboard overrides, Ctrl+L (Control held, no Alt or Logo) maps to
  `Message::TogglePlayUrl`; dispatching it opens the `PLAY URL` panel with an
  empty box and closes any other transient panel, and dispatching it again
  closes the Play URL panel.
- While shaded, Ctrl+L restores the window first and then opens the panel.
- Ctrl+Shift+L, Alt+L, Logo+L, Ctrl+Alt+L, Ctrl+Logo+L, plain L, and Shift+L
  leave the panel state unchanged.
- `key-play-url=ctrl+shift+u` moves the binding: Ctrl+Shift+U opens the panel
  and Ctrl+L no longer does; `key-play-url=` unbinds it.
- `docs/usage.md` and `docs/invariants.md` list `play-url` among the rebindable
  action names and describe the Ctrl+L route.
- `make check` passes.

## Done
