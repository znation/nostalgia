# Plans

## Planned

_None yet._

### Preferences: sign in from the panel after a failed launch sign-in (planned 2026-12-11 by the plan role)

**Why:** A launch with `APPLE_MUSIC_DEVELOPER_TOKEN` set starts the browser sign-in once; if the user
closes the browser page or the flow fails, `AppleMusicService::sign_in` reports the failure and drops the
token, and the sample-library browse shows no failure panel, so the `Sign in again` control (which needs
a stored session or a token `sign_out` retained) never appears. The only way back is to relaunch. Keep the
failed launch's developer token in memory and let Preferences start the same flow from a `Sign in` row,
without persisting anything new.

**Approach:**

- `src/apple_music/session.rs`: extract the copy `sign_out` makes into
  `retain_developer_token(&self, token: &str)`; add `has_retained_developer_token(&self) -> bool`; in
  `sign_in`, retain `developer_token` before reporting an `Err` (a stored session's token still wins in
  `sign_in_again_with`). Update the module doc's list of retained-token sites.
- `src/apple_music/threads.rs`: in `start_sign_in_with`, keep a copy of the token and retain it on the
  spawn-refusal path before the existing report, so a refused thread also leaves a retry available.
- `src/ui/views/preferences.rs`: add `PREFERENCES_SIGN_IN_FRESH_LABEL: &str = "Sign in"` and
  `PreferencesState::sign_in_available: bool`; draw exactly one account row — `Sign out` when a session
  is stored, `Sign in again` when the signed-out latch holds, `Sign in` when neither does and
  `sign_in_available` is true, nothing otherwise. The fresh row publishes the existing
  `Message::SignInAgain`.
- `src/ui/screen/overlay.rs`: pass
  `sign_in_available: player.apple_music_service.has_retained_developer_token() && !player.sign_in_pending`,
  so the row never draws while a retry runs.
- Tests: in `src/apple_music/tests/threads_and_session.rs`, add a test that a failed `sign_in` leaves
  `has_retained_developer_token` true and that `sign_in_again_with` then runs with the same token and
  stores the fresh session; extend the spawn-refusal test the same way. In
  `src/ui/views/tests/chrome.rs`, update the `PreferencesState` literals and add a test that the `Sign in`
  row draws, publishes `SignInAgain`, and is omitted when `sign_in_available` is false or a session/latch
  draws its own row.
- Docs: in `docs/usage.md`'s Preferences paragraph, state that a launch sign-in that fails (or cannot
  start) keeps its developer token in memory and draws a `Sign in` row that reruns the flow; a success
  restores the signed-in library and a failure keeps the row, and the browse panel's `Sign in again` now
  also works in that run. Update `docs/invariants.md` `## Sign out` guarantee, Enforced by, Pinned by, and
  History for the third row and the failed-startup retention.

**Files touched:** `src/apple_music/session.rs`, `src/apple_music/threads.rs`, `src/ui/views/preferences.rs`,
`src/ui/screen/overlay.rs`, `src/apple_music/tests/threads_and_session.rs`,
`src/ui/views/tests/chrome.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With `APPLE_MUSIC_DEVELOPER_TOKEN` set and the startup browser flow failing (a flow that returns an
  error, or a refused sign-in thread), opening Preferences shows a `Sign in` row; pressing it reruns the
  browser flow with the same developer token, and a successful flow stores the session, swaps the row for
  `Sign out`, and refetches the library, while a failed flow keeps the `Sign in` row.
- A launch whose startup sign-in succeeds, or a launch with no developer token, shows no `Sign in` row;
  a sign-out still shows `Sign in again`, and the panel never draws two account rows at once.
- While a retry is pending the `Sign in` row is not drawn; a second press schedules nothing through the
  existing pending guard.
- No new settings line or persisted field appears: the developer token stays in memory only, and a retry
  leaves the settings file unchanged.
- `docs/usage.md` describes the row and the failed-launch case, and `docs/invariants.md` `## Sign out`
  records the third row and the failed-startup retention with the new tests pinned.

## Done
