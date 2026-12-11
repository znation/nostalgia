# Plans

## Planned

_None yet._

### Skins: paint the playlist well with the pack's `NormalBG` (planned 2026-12-11 by the plan role)

**Why:** A `.wsz` pack's `pledit.txt` carries `NormalBG`, the playlist editor's list background, and
`PlaylistColors::normal_bg` already parses it, but no view reads it: a pack recolors the row text
(`Normal`), the selection bar (`SelectedBG`), and the playing row (`Current`) while the browse /
playlist well stays pure black. Map `NormalBG` to the playlist well so a pack completes its own
palette, while the base skin and a pack without that key keep today's pure black.

**Approach:**

- `src/ui/theme.rs`: add `playlist_background: Color` to `Colors` beside `lcd_inset_black`, set
  `Colors::base().playlist_background` to pure black (`Color::from_rgb8(0, 0, 0)`), and add a
  `pub fn playlist_background()` accessor. `lcd_inset_black` stays the LCD recesses' pure black.
- `src/ui/theme/skin.rs`: in `Colors::from_skin`, set
  `playlist_background: skin.playlist.normal_bg.map(color).unwrap_or(base.playlist_background)`,
  and extend the doc comment: `NormalBG` becomes the playlist well; an absent key keeps the base
  black (the absent `MbFG`/`MbBG` rows stay unmapped because no view draws a minibrowser).
- `src/ui/style.rs`: `playlist_scrollable_style`'s `container.background` and
  `auto_scroll.background` read `theme::playlist_background()` instead of
  `theme::lcd_inset_black()`; the well's border and shadow and the scrollbar rails stay unchanged.
  Update the style's doc comment, which currently promises a pure-black well.
- Tests: in `src/ui/theme/tests.rs`, add `normal_bg` to the `from_skin_maps_the_pack_colors_and_derives_the_chrome`
  fixture and assert the mapped `playlist_background` while `lcd_inset_black` stays black; assert
  `Colors::base().playlist_background` is black in
  `panel_recess_and_row_highlight_keep_their_base_skin_colors`; assert a pack with no `NormalBG`
  keeps black in `from_skin_with_only_main_bmp_keeps_the_base_fallbacks`. In
  `src/ui/style/tests.rs`, update `playlist_scrollable_style_sinks_the_well_and_raises_the_scroller`
  to expect `theme::playlist_background()` for the container and the overlay.
- Docs: `docs/usage.md`'s Preferences `Skin file:` paragraph names `NormalBG` among the
  `pledit.txt` colors a pack supplies, saying it paints the list well. `docs/invariants.md`
  `## Skin packs` adds `NormalBG` to its mapped-key list and `## Display well` states that the
  browse / playlist well paints the installed `theme::playlist_background()` (base-skin black, a
  pack's `NormalBG`), each with the new or updated tests in its `Pinned by.` list.

**Files touched:** `src/ui/theme.rs`, `src/ui/theme/skin.rs`, `src/ui/style.rs`,
`src/ui/theme/tests.rs`, `src/ui/style/tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- A launch with a pack whose `pledit.txt` holds `NormalBG=#102030` paints the browse list / playlist
  editor well, and the Jump to File match list that shares the style, `#102030`; its `Normal`,
  `Current`, and `SelectedBG` row colors, the scrollbar rails, and the LCD's black inset blocks are
  unchanged.
- With no pack installed, or a pack whose `pledit.txt` has no `NormalBG`, the well is exactly
  today's pure black and every other base-skin color is unchanged.
- `docs/usage.md` names `NormalBG`; `docs/invariants.md` records the playlist-well guarantee with
  the new tests in `Pinned by.`; `make check` passes.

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
