# Plans

## Planned

_None yet._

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
