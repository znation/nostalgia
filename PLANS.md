# Plans

## Planned

_None yet._

### Preferences: open and close the panel with Ctrl+P (planned 2026-12-11 by the plan role)

**Why:** Winamp 2.x's Ctrl+P opens Preferences, but Nostalgia's Preferences
panel has no keyboard route: it opens only from the OPTIONS menu's
`Preferences...` row. `Message::TogglePreferences` already carries the behavior,
and the configurable keymap's `ACTIONS` table holds every classic chord, but
`preferences` is absent from it, so Ctrl+P publishes nothing and the action
cannot be rebound. Ctrl+P is free in the classic table: no other action claims
it and `shortcut()` leaves it unbound.

**Approach:**

- `src/settings/keymap.rs`: add an `ActionDef` for `preferences` with
  `defaults: &[controlled(character('p'))]` to `ACTIONS`, after the
  `equalizer-panel` entry, so the chord is configurable as
  `key-preferences=<keysym>` like the other classic actions.
- `src/ui/shortcuts.rs`: add `"preferences" => Some(Message::TogglePreferences)`
  to `action_message`. No new arm is needed in `shortcut()`: `message_for_with`
  checks `ACTIONS` defaults through `bound_action` before the classic table, so
  the default chord and its saved override both resolve there. Extend the module
  doc comment's binding list (and `shortcut()`'s Control-chord list) to name
  Ctrl+P beside Ctrl+W and Ctrl+J.
- `src/ui/shortcuts/tests.rs`: add
  `message_for_maps_ctrl_p_to_preferences` (Ctrl+P maps; Ctrl+Shift+P, Alt+P,
  Logo+P, Ctrl+Alt+P, Ctrl+Logo+P, and plain P map nothing) and
  `a_saved_preferences_chord_replaces_ctrl_p` (`keymap.set("preferences",
  "ctrl+shift+k")` succeeds, that chord maps, Ctrl+P stops, and an empty value
  unbinds it).
- `src/ui/tests/shortcuts_tests.rs`: add
  `ctrl_p_opens_and_closes_the_preferences_panel` — map Ctrl+P through
  `shortcuts::message_for`, dispatch it, and see the panel open and then close;
  a shaded player restores before the panel opens.
- `docs/usage.md`: in the keyboard paragraph, say Ctrl+P opens and closes the
  Preferences panel exactly like the OPTIONS menu's `Preferences...` row (and
  restores a shaded window first), and add `preferences` to the
  `key-<action>=` action-name list.
- `docs/invariants.md`: add `preferences` to `## Configurable keymap`'s action
  list, and in `## Options panel` record Ctrl+P as the Preferences row's
  keyboard route with the new tests as its pins.

**Files touched:** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/shortcuts_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With no keyboard overrides, Ctrl+P (Control held, no Alt or Logo) maps to
  `Message::TogglePreferences`; dispatching it opens the `PREFERENCES` panel and
  dispatching it again closes it — the same panel and the same toggle as the
  OPTIONS menu's `Preferences...` row.
- While shaded, Ctrl+P restores the window first and then opens the panel.
- Ctrl+Shift+P, Alt+P, Logo+P, Ctrl+Alt+P, Ctrl+Logo+P, and plain P leave the
  panel state unchanged.
- `key-preferences=ctrl+shift+k` moves the binding: Ctrl+Shift+K opens the
  panel and Ctrl+P no longer does; `key-preferences=` unbinds it.
- `docs/usage.md` and `docs/invariants.md` list `preferences` among the
  rebindable action names and describe the Ctrl+P route.
- `make check` passes.

## Done
