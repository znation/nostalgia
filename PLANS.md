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

## Done
