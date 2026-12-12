# Plans

Planned features, written by the plan loop and implemented by the feature loop.
Each plan: goal, approach, files touched, acceptance criteria. Move finished plans to Done.

> **Steward drift note (2026-10-06; condensed 2026-10-23 by the steward role).** This note
> tracked the initial prompt's two commitments — a "very close if not pixel-perfect" classic
> Winamp UI and Apple Music as the library — while the build caught up. Both are now reflected
> in the shipped app and the usage reference: the Winamp chrome (base-skin palette,
> bevel layer, custom title bar, title bands, Now Playing LCD, browse selection and row
> styling, compact and mini transport strips) and the Apple Music library (REST browse and
> search behind the `AppleMusicService` seam with the sample library as fallback, and preview
> playback through the audio seam). The per-landing detail this note once carried is retired
> here; `PLANS-DONE.md` holds the individual entries, and no current brief-vs-build drift is
> known. Standing lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

_None yet._

### Edit the classic keyboard bindings from the Preferences panel (planned 2026-12-11 by the plan role)

**Goal.** The configurable keymap exists in the settings file, but its only editor is a hand-edit
of `key-<action>=<keysym>` rows. Give the Preferences panel the matching surface: choose a
configurable action, see its current binding, and type a new keysym with `Set`; `Clear` unbinds
the action, `Default` restores its classic binding(s), and `Reset all` drops every override. The
rows reuse the settings parser's existing rules, so a chord another saved override already
claims is refused with the claiming action named, and a new chord takes precedence over another
action's untouched classic binding exactly as a hand-edited row does. Bindings apply to the
running window as soon as they are accepted and persist through the existing keymap snapshot;
the classic defaults, the physical-key/keypad/media-key/percent-digit bindings, and every
non-keyboard control stay unchanged. No new dependency, window, or setting is added.

**Approach.**

- `src/settings/keymap.rs`: add `Keymap::binding_text(&self, action: &str) -> String` for the
  current label: a saved chord as its canonical keysym, `Unbound` for a saved empty value, and
  `"<chord> (default)"` (multiple defaults joined with ` or `) for an action with no override.
  Add `Keymap::clear_override(&mut self, action: &str)` (remove one action's saved entry, leaving
  the other overrides) and `Keymap::clear_overrides(&mut self)` (empty the override map). Keep
  `Keymap::set` and `KeyBindingProblem` as the one validator; no parser change is needed.
- `src/ui/message.rs`: add `PreferencesKeyActionPicked(&'static str)`,
  `PreferencesKeyBindingChanged(String)`, `PreferencesKeyBindingSubmitted`,
  `PreferencesKeyBindingCleared`, `PreferencesKeyBindingDefaulted`, and
  `PreferencesKeymapReset`, documented beside the other Preferences messages.
- `src/ui/player.rs`: beside `preferences_skin_text`/`preferences_note`, add
  `preferences_key_action: &'static str`, `preferences_key_text: String`, and
  `preferences_key_note: Option<String>`; the defaults are the first `ACTIONS` entry and empty
  text/note. These are layout-only panel fields, not settings.
- `src/ui/handlers/preferences.rs`: `toggle_preferences` seeds the selected action from
  `ACTIONS`, clears the box and note; the new handlers pick an action (known names only, clearing
  the box and note), store the typed text (clearing the note), submit it through `Keymap::set`,
  clear one action's override, restore one action's classic binding, and clear every override.
  A submit whose trimmed box is empty changes nothing and shows the `Type a key` note (the
  `Clear` row is how an action is unbound); `MalformedKeysym` and `AlreadyClaimed { action }`
  become notes naming the rule and, for a claim, the owning action; an accepted submit, clear,
  default, or reset clears the stale note. Every handler is a no-op while the panel is closed and
  none touches playback, browse, window, or device state.
- `src/ui/views/preferences.rs`: after the skin row and before the device row, add a `Key
  action:` row holding a `PickList` over every `ACTIONS` name (styled with
  `style::chrome_pick_list_style` like the equalizer pick list), a `Current: <binding>` line, a
  `New binding:` chrome text box, and a button row `Set`, `Clear`, `Default`, `Reset all`; draw
  the key note under those rows. Add the row labels and the exact notes/`Type a key` wording as
  constants. Extend `PreferencesState` with the selected action, typed text, current binding
  text, and key note, and document the new rows in the overlay's doc comment.
- `src/ui/screen/overlay.rs`: fill the new `PreferencesState` fields from the player's keymap and
  key-panel fields. `src/ui/mod.rs` routes the six new messages to the handlers.
- Tests. In `src/settings/keymap.rs`, test `binding_text` for a saved single chord, a saved
  unbind, a one-chord default, a two-chord default, and an unknown action, and test that
  `clear_override` removes one entry while keeping another and `clear_overrides` empties the map.
  In `src/ui/tests/preferences_tests.rs`, with a `MemorySettingsStore`: opening seeds the first
  action and an empty box/note; picking `next` changes the shown action and clears the box/note;
  submitting `j` for `next` stores the override, shows the saved note, saves `keymap` in the next
  snapshot, and maps `j` to Next through `shortcuts::message_for_with`; an empty submit leaves the
  map alone with `Type a key`; malformed and already-claimed submissions leave the map alone with
  the named notes; `Clear` writes an unbound override; `Default` removes only that action's
  override; `Reset all` empties the override map and the next snapshot carries no `key-` line; an
  adopted saved `key-next=j` snapshot seeds the panel's `Current:` line; every handler is a no-op
  with the panel closed. In `src/ui/views/tests/chrome.rs`, update every `PreferencesState`
  literal for the new fields and add a layout-capture test that the `Key action:`, `Current:`,
  `New binding:`, `Set`, `Clear`, `Default`, and `Reset all` labels are drawn and that the pick
  list, box, and buttons publish their new messages.
- `docs/usage.md`'s Preferences paragraph: say the panel now has five saved settings and describe
  the key rows — the action pick list, the `Current:` line (`z (default)`, `Unbound`, or the saved
  keysym), the new-binding box and its keysym syntax, the four buttons, the refusal notes, and
  that the binding takes effect at once and persists. Replace the keyboard-table paragraph's "a
  hand-edit: there is no menu row for it" with the Preferences route, keeping the settings rows
  documented.
- `docs/invariants.md` `## Configurable keymap`: extend the guarantee to the Preferences rows
  (same parser/refusal rules, changes apply live and persist, `Clear` unbinds, `Default` restores
  the classic table, `Reset all` drops overrides), add the new keymap helpers and handler/message
  names to **Enforced by**, add the new test names to **Pinned by**, and add a History line dated
  2026-12-11 for the panel.

**Files touched.** `src/settings/keymap.rs`, `src/ui/message.rs`, `src/ui/player.rs`,
`src/ui/handlers/preferences.rs`, `src/ui/views/preferences.rs`, `src/ui/screen/overlay.rs`,
`src/ui/mod.rs`, `src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- Opening Preferences shows a `Key action:` pick list of the configurable actions, a `Current:`
  line for the selected action, a `New binding:` box, and the `Set`, `Clear`, `Default`, and
  `Reset all` buttons. An action with no override reads `<classic chord> (default)` (multiple
  classic chords joined with ` or `), an override reads its canonical keysym, and a saved unbind
  reads `Unbound`.
- With `next` selected and `j` typed, `Set` makes `Current:` read `j`, maps `j` to Next instead of
  the untouched classic `j` binding, and stops the old `b` chord from advancing the list. The next
  settings save carries `key-next=j`, and a relaunch with that snapshot shows `j` on the same
  row and keeps the mapping.
- `Clear` on `next` makes `Current:` read `Unbound`, leaves every other action's override alone,
  and makes neither `b` nor `j` advance the list; `Default` on that action restores `b` and the
  `(default)` label; `Reset all` restores every action's classic binding(s) and the next snapshot
  carries no `key-` row.
- A malformed keysym and a chord another saved override already claims keep the panel open, show
  the malformed-keysym note or `Already set to <action>`, and leave the keymap unchanged; an empty
  `Set` shows `Type a key` and also leaves it unchanged. None of these changes playback, the
  browse view, window state, or the saved output device.
- The physical-key chords, keypad digits, media keys, top-row percent digits, and transient
  panels' own Up/Down/Enter keys are unchanged, and closing or reopening the panel touches no
  binding. `docs/usage.md` and `docs/invariants.md` describe the panel, and `make check` passes.

## Done
