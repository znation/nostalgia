# Plans

## Planned

_None yet._

### Keyboard: Ctrl+Shift+E opens and closes the Visualization window (planned 2026-12-11 by the plan role)

**Why:** The separate visualization window has a mouse route (the OPTIONS menu's
`Visualization window: Shown/Hidden` row and its own `✕`) but no keyboard route,
while every other window and panel has one: Ctrl+W rolls the main window up,
Alt+E toggles the playlist editor, Alt+G the equalizer, Ctrl+P Preferences,
Ctrl+L the Play URL panel, and Alt+O the menu. Ctrl+Shift+E is unbound today
(plain E toggles the equalizer, Alt+E the playlist window, and Ctrl+E and
Shift+E map nothing), so it can join the configurable key table and be moved
by a `key-<action>` row like Ctrl+L and Ctrl+P.

**Approach:**

- `src/settings/keymap.rs`: add one `ActionDef` to `ACTIONS`, named
  `visualization-window`, with the single default `controlled_shifted(character('e'))`.
  It sits with the other key-table entries, so a saved `key-visualization-window=`
  row is parsed, reported, and re-emitted like every other override with no new
  parser code.
- `src/ui/shortcuts.rs`: map the action name in `action_message` to the existing
  `Message::ToggleVisualizationWindow`; extend the module doc's list of classic
  bindings. No new arm is needed in `shortcut`, because `bound_action` checks
  the `ACTIONS` defaults before `classic_message_for`.
- `src/ui/handlers/window.rs`: no behavior change. `toggle_visualization_window`
  already opens the window at its remembered windowed position and closes the
  stored id, and `Message::ToggleVisualizationWindow` is the same message the
  OPTIONS row dispatches, so the chord cannot drift from the menu row.
- Tests: in `src/ui/shortcuts/tests.rs`, a `message_for` case that Ctrl+Shift+E
  (with `E` either case) publishes `Message::ToggleVisualizationWindow`, and an
  exact-chord case proving Ctrl+E, Shift+E, Ctrl+Alt+E, Ctrl+Logo+E, and plain E
  do not, while plain E still publishes `Message::ToggleEqualizerPanel` and
  Alt+E still publishes `Message::TogglePlaylistWindow`; extend the saved-override
  test to move `visualization-window` to another chord, prove the old default is
  suppressed, and unbind it with an empty value. In
  `src/ui/tests/shortcuts_tests.rs`, an end-to-end case with `test_player`: the
  chord opens the visualization window (a stored id and a visible window), and
  the same chord again closes it (the id clears).
- `docs/usage.md`: name Ctrl+Shift+E in the keyboard bindings paragraph, mention
  it in the visualization-window paragraph, and add `visualization-window` to
  the configurable action list.
- `docs/invariants.md`: extend `## Visualization window` with the keyboard
  route as a second publisher of `Message::ToggleVisualizationWindow`, extend
  `## Configurable keymap`'s action list with `visualization-window`, and pin
  the new tests by name.

**Files touched:** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/shortcuts_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- On a launch with no key overrides and the visualization window closed,
  Ctrl+Shift+E opens a 480×270 window at its remembered windowed position, and
  pressing the chord again closes it and clears the stored id; this is the same
  open/close path the OPTIONS row runs, including clearing the fullscreen flag.
- Ctrl+E, Shift+E, Ctrl+Alt+E, and Ctrl+Logo+E do not toggle the visualization
  window; plain E still toggles the equalizer panel and Alt+E still toggles the
  playlist editor window.
- A saved `key-visualization-window=ctrl+shift+u` row moves the binding: the new
  chord toggles the window and Ctrl+Shift+E no longer does; an empty value leaves
  both chords without the toggle, and the settings line survives a save and
  reload in canonical form.
- `docs/usage.md` names the chord and the action, and `docs/invariants.md`'s
  visualization-window and configurable-keymap sections name the same route and
  the tests that pin it.
- `make check` passes.

## Done
