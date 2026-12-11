# Plans

## Planned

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

### Preferences: sign out of the saved Apple Music session (planned 2026-12-11 by the plan role)

**Why:** A successful sign-in is saved as `music_kit_user_token=` and reseeded
at a later launch that sets the developer token, but there is no in-app way to
clear it: a user who wants to stop using Apple Music must edit or delete the
settings file, losing the other saved settings with it. The browse panel
offers `Sign in again` after an auth failure, but never its inverse, so a user
who wants to stop using Apple Music has no control for it.

**Approach:**

- `src/apple_music/session.rs`: add `pub(crate) fn sign_out(&self)` beside
  `store_session`, taking the session mutex with the same poison handling and
  storing `None`; extend the module doc's session-site list to name this the
  clear site, the inverse of `store_session`'s insert site.
- `src/ui/message.rs`: add `SignOut` beside `SignInAgain`, documented as the
  Preferences panel's sign-out press.
- `src/ui/mod.rs`: dispatch `Message::SignOut` to
  `handlers::preferences::sign_out`.
- `src/ui/player.rs`: add `signed_out: bool` (false in the constructor) beside
  `sign_in_pending`, documented as the Preferences panel's sign-out latch: not
  persisted, and read only by the settings snapshot's token choice.
- `src/ui/player/persist.rs`: in `persist_settings_if_changed`, save
  `music_kit_user_token` as `None` when `self.signed_out` holds; otherwise
  keep the existing session-token-with-adopted-fallback expression untouched,
  so a launch that adopted a saved token and did not sign out still keeps it.
- `src/ui/handlers/preferences.rs`: add
  `pub(in crate::ui) fn sign_out(player) -> Task<Message>`. It is a no-op
  unless `player.preferences_open` and `!player.sign_in_pending`; otherwise it
  calls `player.apple_music_service.sign_out()`, sets `player.signed_out`,
  sets `player.preferences_note = Some(PREFERENCES_SIGNED_OUT_NOTE)`, and
  returns `super::browse::lists::reload_library(player)`, which switches the
  browse to Artists and fetches the sample library's artists. It touches no
  transport, volume, equalizer, or current-track state. In
  `handlers/browse/sign_in.rs`, clear `player.signed_out` in
  `sign_in_again_finished`'s `Ok` arm, so a fresh session is always saved.
- `src/ui/views/preferences.rs`: add
  `PREFERENCES_SIGN_OUT_LABEL: &str = "Sign out"` and
  `PREFERENCES_SIGNED_OUT_NOTE: &str = "Signed out; using the sample library"`;
  add `pub signed_in: bool` to `PreferencesState`; when it holds, push a
  `labeled_button(PREFERENCES_SIGN_OUT_LABEL, Message::SignOut)` after the
  device rows; extend the view and struct docs.
- `src/ui/screen/overlay.rs`: pass
  `signed_in: player.apple_music_service.session().is_some() && !player.sign_in_pending`
  into the `PreferencesState` literal.
- Tests: `src/apple_music/tests/threads_and_session.rs` for `sign_out`
  emptying `session()` and `session_user_token()`;
  `src/ui/tests/preferences_tests.rs` for a press with an adopted token and a
  seeded session clearing the session, setting the note and latch, switching
  `current_view` to `Artists`, and the next recorded snapshot carrying no
  token and no `music_kit_user_token=` line, plus no-ops while the panel is
  closed or a sign-in is pending;
  `src/ui/views/tests/chrome.rs` for the overlay drawing `Sign out` and
  publishing `Message::SignOut` only when `signed_in` (fill in that field in
  the four existing `PreferencesState` literals in that file).
- `docs/usage.md`: add the `Sign out` row to the Preferences paragraph and
  qualify the saved-token paragraph so the line is cleared only by that row.
  `docs/invariants.md`: qualify `## Settings persistence`'s "keeps that token
  in every write" sentence with the explicit sign-out exception, and add a
  `## Sign out` section (after `## Output device`) naming the guarantee, the
  enforcing symbols, and the new test pins.

**Files touched:** `src/apple_music/session.rs`,
`src/apple_music/tests/threads_and_session.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/player/persist.rs`,
`src/ui/handlers/preferences.rs`, `src/ui/handlers/browse/sign_in.rs`,
`src/ui/views/preferences.rs`, `src/ui/screen/overlay.rs`,
`src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With an Apple Music session stored, the Preferences panel draws a `Sign out`
  row; pressing it stores no session on the service, leaves the panel open
  with `Signed out; using the sample library`, and leaves the current preview,
  transport, volume, and equalizer exactly as they were.
- After that press, the next settings save carries no
  `music_kit_user_token=` line (a token the launch adopted is removed), and a
  relaunch from that file starts on the sample library with no stored session.
- The browse behind the panel is on the Artists list after the press and
  refetches it from the sample library.
- Signed out, the panel draws no `Sign out` row; a run that never presses it
  still keeps an adopted `music_kit_user_token=` line on every save.
- `Message::SignOut` with the panel closed, or while a `Sign in again` flow is
  pending, changes no session and no latch.
- `make check` passes.

## Done
