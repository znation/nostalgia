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

### Preferences: sign back in from the panel after signing out (planned 2026-12-11 by the plan role)

**Why:** The Preferences panel's `Sign out` row clears the stored MusicKit
session and latches `WinampPlayer::signed_out`, but it leaves no in-app way
back: the only sign-in is the browser flow at launch, and the browse panel's
`Sign in again` button repeats `AppleMusicService::sign_in_again`, which reads
the developer token from the stored session it has just lost. A user who signs
out to stop using Apple Music therefore cannot sign back in until they relaunch
with `APPLE_MUSIC_DEVELOPER_TOKEN` set again. The usage text already promises
that "signing in again saves a fresh token", but no control offers it.

**Approach:**

- `src/apple_music.rs`: add a `retained_developer_token:
  Arc<std::sync::Mutex<Option<String>>>` field to `AppleMusicService`, set to
  `None` in `with_reporter`. It is only an in-memory copy of the last stored
  session's developer token, never persisted and never logged, so the browser
  flow can run again after the session itself is cleared.
- `src/apple_music/session.rs`: in `sign_out`, copy the stored session's
  `developer_token` into `retained_developer_token` before storing `None`. In
  `sign_in_again_with`, take the token from `self.session()` when one is stored
  and otherwise from `retained_developer_token`; when neither holds one, keep
  the existing `cannot sign in again: no developer token is stored` error and
  run no flow. Update the module doc's session-site list to name the retained
  copy and the docs on both methods.
- `src/ui/views/preferences.rs`: add
  `PREFERENCES_SIGN_IN_LABEL: &str = "Sign in again"`; add a `signed_out: bool`
  field to `PreferencesState` (the latch after a sign-out, not merely "no
  session"); and when it holds, draw a `labeled_button` publishing the
existing `Message::SignInAgain` after the device rows. Extend the view and
  struct docs; the `Sign out` and `Sign in again` rows never draw together.
- `src/ui/screen/overlay.rs`: pass
  `signed_out: player.signed_out && !player.sign_in_pending` into the
  `PreferencesState` literal, so the row disappears while the flow is pending
  and after a success clears the latch.
- `src/ui/handlers/browse/sign_in.rs`: in `sign_in_again_finished`'s `Ok` arm,
  also clear `player.preferences_note`, so the stale `Signed out; using the
  sample library` note does not remain under a freshly signed-in panel. The
  existing `signed_out = false` and `lists::session_ready` refetch stay.
- Tests: `src/apple_music/tests/threads_and_session.rs` for a seeded session,
  `sign_out`, then `sign_in_again_with` receiving the retained developer token
  and storing the fresh session; and for a bare `sign_out` with no session
  leaving the existing missing-token error path intact.
  `src/ui/tests/preferences_tests.rs` for opening Preferences, signing out,
  pressing `Message::SignInAgain` (pending set, one task scheduled), then
  feeding `Message::SignInAgainFinished(Ok(()))` and seeing the latch cleared,
  the signed-out note gone, and the panel still open; a failed reply keeps the
  latch and the row. `src/ui/views/tests/chrome.rs` for the overlay drawing
  `Sign in again` and publishing `Message::SignInAgain` only when
  `signed_out`, and updating the existing `PreferencesState` literals with the
  new field.
- `docs/usage.md`: in the Preferences paragraph, say that after `Sign out` a
  `Sign in again` row draws and reopens the browser sign-in with the same
  developer token, and that a successful flow restores the signed-in library
  and the saved token. `docs/invariants.md`: extend `## Sign out` with the
  recovery row's guarantee, the retained-token rule, and the new test pins.

**Files touched:** `src/apple_music.rs`, `src/apple_music/session.rs`,
`src/apple_music/tests/threads_and_session.rs`, `src/ui/views/preferences.rs`,
`src/ui/screen/overlay.rs`, `src/ui/handlers/browse/sign_in.rs`,
`src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With a session stored, the Preferences panel draws `Sign out` and not `Sign
  in again`; after pressing `Sign out` it draws `Sign in again` and not `Sign
  out`, with the panel still open.
- Pressing `Sign in again` marks a sign-in pending and schedules one browser
  flow that runs with the developer token the cleared session carried; a
  second press while pending schedules nothing.
- When that flow succeeds, a session is stored again, `signed_out` clears,
  the `Signed out; using the sample library` note disappears, the saved
  `music_kit_user_token=` line returns on the next save, and the browse behind
  the panel refetches the signed-in artists list.
- When the flow fails, no session is stored, the latch and the `Sign in
  again` row remain, and the failure is reported through the existing
  sign-in failure line; the row returns once the pending flag clears.
- The retained developer token is never written to the settings file and no
  log line or error message carries it; a relaunch after signing out still
  starts on the sample library with no saved token.
- `make check` passes.

## Done
