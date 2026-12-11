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

### Remote control: play a URL with `--play-url <url>` (planned 2026-12-11 by the plan role)

**Why:** The Play URL panel plays a stream the library does not name, and remote control drives every
other local action, but a second invocation cannot start a URL. `src/cli.rs` and `src/ipc.rs` have no
URL command, and the socket's 64-byte line cap cannot carry one. Add `--play-url <url>` so the running
player opens its Play URL panel seeded with the URL and plays it through the same
`AppleMusicService::play_url` path, keeping the panel's inline failure report.

**Approach:**

- `src/ipc.rs`: add `Command::PlayUrl(String)`; drop `Copy` (keep `Clone`) and make `line(&self)` and
  `message(&self)` borrow, so `reply_for` can map the command and still echo `command.line()` and
  `refusal` still compares it. `line` is `play-url <url>`; `message` is `Message::PlayUrlRemote(url)`.
  In `parse_line`, handle `play-url` before the whitespace split: after trimming the line, a
  `play-url` followed by whitespace takes the whole remainder (trimmed) as the URL, and a bare or
  blank one is refused; any other name falls through unchanged. Raise `MAX_COMMAND_BYTES` from 64 to
  4096 and make `MAX_REPLY_BYTES` `MAX_COMMAND_BYTES as u64 + 16`, because `reply_for` echoes the
  whole command line in `ok <line>` and the client compares that reply; both stay bounded.
- `src/cli.rs`: add `--play-url` to `HELP_TEXT`; parse it through a `play_url_action` helper (missing
  or whitespace-only value -> `CliAction::PlayUrlArgument(None|Some)`; a non-blank argv value ->
  `Remote(Command::PlayUrl(value))`; a following argv value -> `ExtraArgument`). Add
  `play_url_argument_text` in the existing two-line error shape. `src/main.rs` prints it and exits 2
  for the new action.
- `src/ui/message.rs`: add `Message::PlayUrlRemote(String)`. `src/ui/handlers/play_url.rs`: add
  `play_url_remote(player, url)`: close every other transient panel, set `play_url_open`, seed
  `play_url_url` with the URL, clear `play_url_note`, bump `play_url_epoch`, call
  `play_url_submitted`, and first restore a shaded window through `toggle_window_shade` exactly as
  `toggle_play_url` does. `src/ui/mod.rs` dispatches the message to it.
- Tests: in `src/cli.rs` add `play_url_takes_one_non_empty_url` and
  `play_url_argument_text_names_the_rule_and_the_typed_value`, and add `--play-url` to
  `help_text_names_every_flag_and_variable`; in `src/repo_hygiene.rs` add it to
  `the_readme_documents_the_cli_flags`'s list. In `src/ipc.rs` add a `Command::PlayUrl` with `?`, `&`,
  `%`, and more than 64 bytes to `every_command_parses_back_from_its_wire_line` and to
  `each_command_maps_to_its_player_message`, and add `a_play_url_line_without_a_url_is_refused`,
  `a_command_line_over_the_cap_is_refused`, and `a_long_play_url_round_trips_through_the_listener`
  (the last proves the client's reply cap fits the echoed line). In
  `src/ui/tests/play_url_tests.rs` add `remote_play_url_opens_the_panel_and_plays_it` (closes another
  panel, seeds the box, the backend records the URL, the settled success closes it) and
  `remote_play_url_with_an_invalid_scheme_keeps_the_panel_open_with_the_report`.
- Docs: `README.md`'s remote-flag list and `docs/usage.md` `## Remote control` add
  `--play-url <url>` and state that it behaves like typing the URL into the Play URL panel — the
  panel opens seeded, success closes it, failure leaves it open with the report. `docs/usage.md`'s
  Play URL panel paragraph names the remote route. `docs/invariants.md` `## Command line` records the
  command, the whole-remainder URL grammar, both size bounds, and the new Pinned-by tests;
  `## Play URL panel` records `Message::PlayUrlRemote` / `play_url_remote` and pins the new UI test.

**Files touched:** `src/ipc.rs`, `src/cli.rs`, `src/main.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/play_url.rs`, `src/ui/tests/play_url_tests.rs`, `src/repo_hygiene.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With a player running, `nostalgia --play-url https://example.com/live.mp3` exits 0; the player's
  `PLAY URL` panel opens seeded with that URL, closing any other transient panel and restoring a
  shaded window first, the backend is asked to play it, and a successful settle closes the panel with
  an empty box.
- A URL longer than the old 64-byte cap but within the new 4096-byte cap (for example one carrying a
  100-character query) is accepted and plays; a line over 4096 bytes is refused by the listener, and
  the client prints that refusal and exits 1.
- A URL the service refuses (non-https, an internal host, or a backend that cannot start it) leaves
  the panel open with the same inline report a typed URL gets; the command exits 0 because the player
  accepted it before the play resolved, like the other remote commands.
- `nostalgia --play-url` with no value or a whitespace-only value exits 2 with the two-line usage
  error naming `--play-url`, and a value followed by another argument exits 2 as an extra argument,
  neither contacting a player.
- `--help`, README's remote list, and `docs/usage.md` name `--play-url <url>`; `docs/invariants.md`
  records the command and the panel behavior with the new tests; `make check` passes.

## Done
