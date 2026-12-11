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

### Keep a saved list's Apple Music copy in sync, part 2/2: re-saving replaces the remote playlist instead of making another (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

**Goal.** Part 1/2 records the id of the playlist a signed-in save creates, but saving the same
list again still POSTs a new playlist and leaves the old one behind, so every save stacks another
copy of the list in the user's Apple Music library. After part 2/2, a signed-in save over a list
that already has a stored remote id creates the replacement playlist first, then deletes the
playlist that id named only after the create succeeds, and records the replacement's id. So
re-saving updates a list's single Apple Music copy instead of making another. A failed create
deletes nothing and leaves the old id and old remote playlist in place; a failed cleanup is
logged and leaves the new id recorded. No control, panel note, or setting is added: the panel
still shows the existing `Saving to Apple Music…`, `Saved to Apple Music`, and failure notes.
Deleting or renaming a saved list locally still does not touch its remote playlist.

**Approach.**

- `src/apple_music/rest/transport.rs`: extend `HttpTransport` with
  `fn delete(&self, url: &str, session: &MusicKitSession) -> Result<String, AppleMusicError>` —
  the same signing headers, response cap, and error classification as `get`, with no request
  body and the shared agent's timeout. `UreqTransport::request` currently selects GET vs POST by
  its `body: Option<&str>` parameter; replace that parameter with a private verb enum (`Get`,
  `Delete`, `Post(&str)`), add a DELETE branch (`self.agent.delete(url)` with the same
  timeout/header chain as GET), and route the trait's `get`, `post`, and `delete` through it.
  `DeadlineRecordingTransport` in `src/apple_music/rest/tests/paging.rs` gets a `delete` that is
  `unreachable!` like its `post`, since its paginated tests never write. `StubTransport` in
  `src/test_support/transport.rs` records deletes as `(url, session)` in a new `deletes` vector
  with a `deletes()` accessor, and its `delete` pops the shared response queue like `post`.
- `src/apple_music/rest.rs`: add
  `pub fn delete_playlist(&self, session, playlist_id) -> Result<(), AppleMusicError>` building
  `{API_BASE}/me/library/playlists/{}` through `encode_path_segment`, calling
  `self.transport.delete(...)`, and returning `Ok(())`; its doc says the reply body is ignored, a
  401 arrives as `Auth`, and the request is never retried.
- `src/apple_music.rs`: add `pub async fn delete_playlist(&self, playlist_id: &str)` mirroring
  `create_playlist` — no stored session is the same auth error, and `threads::off_thread` runs
  `RestLibrary::delete_playlist`.
- `src/ui/handlers/save_list.rs`: in `save_list_synced`, for an `Ok(new_id)` in the current epoch
  whose `saved_playlist_index(player, name)` finds the list, capture
  `player.saved_playlist_remotes.get(name).cloned()` before inserting the new id as part 1/2 does.
  When the captured id is `Some(old)` and `old != new_id`, return a task that calls
  `player.apple_music_service.clone().delete_playlist(&old)` and maps its outcome to
  `Message::SaveListOldCopyRemoved { name, old_id, result }`. A stale epoch, a failed create, or a
  saved list gone by reply time schedules no delete. Add `save_list_old_copy_removed` (no player
  state) that logs `remote_copy_removal_report(...)` on `Err` and returns `Task::none()`, and add
  that pure formatter beside `sync_failure_report`, naming the list, the old id, and the cause.
- `src/ui/message.rs` and `src/ui/mod.rs`: add and route
  `SaveListOldCopyRemoved { name: String, old_id: String, result: Result<(), AppleMusicError> }`,
  documented as the cleanup half of the save.
- `docs/usage.md`: in the signed-in save paragraph, say a save over a list that already has an
  Apple Music copy creates the replacement and then removes the old copy, so re-saving keeps one
  playlist; a failed create leaves the old copy and shows the failure note, and a failed removal
  is reported on the terminal while the new copy stays recorded.
- `docs/invariants.md` `## Saved playlists`: in the signed-in-save bullet, record the
  create-before-delete order, the current-epoch and list-still-exists guards, the new id being
  stored before cleanup runs, the failed-create and failed-cleanup outcomes, and that a local
  rename or delete still leaves the remote playlist alone; extend `**Enforced by.**` with the new
  symbols and `**Pinned by.**` with the new test names.
- No `README.md` change: nothing the player shows changes.

**Files touched.** `src/apple_music/rest/transport.rs`, `src/apple_music/rest.rs`,
`src/apple_music.rs`, `src/test_support/transport.rs`,
`src/apple_music/rest/tests/paging.rs`, `src/apple_music/rest/tests/transport.rs`,
`src/apple_music/rest/tests/library.rs`, `src/apple_music/tests/browse_rest.rs`,
`src/ui/handlers/save_list.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/tests/save_list_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- Given a saved list `Mix` whose stored remote id is `p.1`, a signed-in save over it whose create
  reply carries `p.2` sends exactly one POST to `/v1/me/library/playlists` and then exactly one
  `DELETE /v1/me/library/playlists/p.1`; after the replies settle the panel shows
  `Saved to Apple Music`, the saved list holds the newly saved ids, `saved_playlist_remotes` maps
  `Mix` to `p.2`, and the next persist writes `user_playlist_remote=Mix:p.2`.
- A save whose name has no stored remote id sends no DELETE, and a save whose create fails sends
  no DELETE: the old id stays in the map and in the file, the panel shows the existing failure
  note with the verbatim report on stderr, and the local list still holds the newly saved ids.
- A reply that arrives after the sync epoch moved on (a closed-and-reopened panel or a newer
  save) changes no remote id and schedules no DELETE.
- When the old playlist's delete fails, the new id stays recorded, the panel note stays
  `Saved to Apple Music`, and one terminal line names the saved list and the old id; neither the
  local save nor the new remote copy is rolled back.
- `RestLibrary::delete_playlist` sends a DELETE carrying `Authorization: Bearer <developer
  token>` and `Music-User-Token: <user token>`, with no body and the id percent-encoded as one
  path segment (`a/b c?d#e` reaches `a%2Fb%20c%3Fd%23e`); success maps to `Ok`, a 401 is the
  `Auth` kind and is not retried, and a transport failure surfaces verbatim.
  `AppleMusicService::delete_playlist` with no session is the same auth error and issues no
  request.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the
  create-before-delete update and its failure outcomes.

### Play a chosen song next from the browse context menu (planned 2026-12-11 by the plan role)

**Goal.** The three song lists' right-click menu can open File info, save the list, and append to a
saved list, but it cannot say "play this one next": the Next button and key and the end-of-preview
advance always follow the list's Shuffle/Repeat arithmetic. Add a `Play next` row to the song
lists' context menu (`Songs`, `All Songs`, `Recently Played`) that queues exactly one song, and
make the next forward step play that row instead of the arithmetic's choice. Opening the menu
again on the queued row labels the row `Cancel play next`; choosing it clears the queue. The
queue belongs to the list revision that queued it, is never persisted, and is discarded unplayed
once that list or the queued row no longer matches.

**Approach.**

- `src/ui/player.rs`: add a crate-visible `struct PlayNext { view: CurrentView, epoch: u64,
  index: usize, song_id: String }` and a `play_next: Option<PlayNext>` field on `WinampPlayer`,
  initialized `None` in the constructor beside `browse_context_open` and left out of settings
  (nothing is saved or restored).
- `src/ui/message/context.rs`: add `BrowseContextAction::PlayNext`, documented as the song levels'
  one-row queue toggle. `src/ui/message.rs`: add `Message::PlayNextSelected` beside
  `AddToListSelected` and route it in `src/ui/mod.rs` beside the other `handlers::browse::context`
  arms.
- `src/ui/handlers/save_list.rs`: widen `saveable_songs` to `pub(in crate::ui)` so the context
  handler and the overlay reuse the one definition of the three song views instead of repeating
  the match.
- `src/ui/handlers/browse/context.rs`: `context_rows_for` gains a `queued_here: bool` parameter
  and inserts the row immediately after `File info` on the song levels, labelled `Play next`
  (`queued_here` false) or `Cancel play next` (true). Dispatch `BrowseContextAction::PlayNext` to
  `Message::PlayNextSelected`. Add `play_next_matches_selection(player) -> bool` (the pending's
  view, the showing list's epoch, the selected index, and that index's song id all match) and
  `play_next_selected(player)`: when `play_next_matches_selection` holds, clear `play_next`;
  otherwise capture the selected row's view, epoch, index, and id into `play_next`. Both are
  no-ops when the showing view is not one of the three song views or no row is selected. Choosing
  the row changes no selection, view, playback, or settings.
- `src/ui/screen/overlay.rs`: pass
  `handlers::browse::context::play_next_matches_selection(player)` as the new argument;
  `src/ui/views/browse_context.rs` threads it to `context_rows_for` (and its test helper follows).
- `src/ui/handlers/playback/stepping.rs`: add `take_play_next(player) -> Option<(u64, usize)>`: take
  the pending queue, and return its `(epoch, index)` only when its view equals
  `current_view`, its epoch equals that showing list's epoch, and the song at `index` still has the
  stored id; otherwise return `None`, so the stale pending is dropped. In `step_track`, after the
  Previous restart branch and only when `forward`, call it and, on `Some`, return
  `super::select_landed_track(player, epoch, index)` before the state lock and the Shuffle/Repeat
  arithmetic. Previous never consumes it.
- `src/ui/handlers/playback/preview.rs` `playback_finished`: after the `stop_after_current` and
  `manual_advance` early stops and before the Shuffle-round-end and `url:` checks, drop the state
  lock and call `take_play_next`; on `Some`, set `player.playback_position = None` and return
  `super::select_landed_track` exactly as the normal advance path does. A stale queue falls
  through to the existing arithmetic. This makes the queued row win over Shuffle, Repeat, the
  shuffle round's end, and the end of the list, while those two explicit stop settings still stop
  a natural end and leave the pending for a later Next.
- Tests: add `src/ui/tests/play_next_tests.rs` (register it in `src/ui/tests/mod.rs`) using the
  suite's `update`/`assert_track_selected`/`assert_no_task` helpers and `preview_end_tests.rs`'s
  finished-preview setup. Cover: the row appears only on the three song views; choosing it plays
  nothing and the next `Message::NextTrack` selects the queued index even on the last row with
  Repeat off and Shuffle on; the following Next steps normally; a finished preview selects it;
  reopening the menu on it labels the row `Cancel play next` and choosing that row clears it so
  the next step is normal; queueing another row replaces it; a view change and a changed epoch
  discard it unplayed; Stop after current and Manual advance still stop a natural end and leave it
  for the next Next; Previous ignores it and it is absent after `test_player`. Extend
  `src/ui/views/tests/browse_context.rs` for the four-argument helper and the two labels.
- `docs/usage.md`: in the browse context-menu paragraph, add `Play next` to the song levels' rows
  (why only those levels offer it), the `Cancel play next` label, what the next forward step then
  plays, its precedence over Shuffle/Repeat/the list's end, that the two stop settings still stop
  a natural end, and that a view/list change drops it. `docs/invariants.md`: extend `## Browse row
  context menu` with the row and add a `## Play next queue` section recording the view/epoch/index/
  id binding, the consume-before-arithmetic rule, the stale drop, and that it is not persisted,
  with the new test names under `Pinned by`.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/message/context.rs`,
`src/ui/mod.rs`, `src/ui/handlers/save_list.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/playback/stepping.rs`, `src/ui/handlers/playback/preview.rs`,
`src/ui/screen/overlay.rs`, `src/ui/views/browse_context.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/play_next_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- Right-pressing a row on `Songs`, `All Songs`, or `Recently Played` draws `Play next` immediately
  after `File info`; `Artists`, `Albums`, `All Albums`, `Playlists`, `Genres`, `Years`,
  `Composers`, and `Recently Added` draw no such row. Choosing it closes the menu and leaves the
  view, selected row, current track, playback, and saved settings byte-for-byte unchanged.
- With no pending queue, choosing `Play next` on row 2 and then pressing Next selects and plays row
  2 instead of the row after the current track — also when row 2 is the list's last row with
  Repeat off, and when Shuffle would have picked another song. The following Next follows the
  ordinary Shuffle/Repeat rule (with Shuffle off, the row after row 2), and a preview that
  finishes on its own likewise selects row 2.
- Reopening the menu on the queued row draws `Cancel play next`; choosing it clears the queue and
  the next Next selects the normal successor, with nothing else changed. Choosing `Play next` on a
  different row replaces the pending one, so only the later row plays next.
- After the queued song's view changes (for example Artists), after a reload, sort, reverse, or
  delete changes that list's epoch, or after the row at the queued index no longer carries the
  queued id, the next forward step follows the normal Shuffle/Repeat arithmetic and never plays
  the stale row or reports an error.
- With Stop after current armed or Manual playlist advance on, a finished preview still stops and
  the pending row stays queued; a later Next plays it. Previous always follows its normal rule and
  never consumes the queue. A relaunch has no pending row.
- `docs/usage.md` and `docs/invariants.md` describe the row, its labels, and the drop/stop rules,
  and `make check` passes.

### Re-list the output devices from the Preferences panel with a `Refresh` button (planned 2026-12-11 by the plan role)

**Goal.** The Preferences panel fills its `Output device:` row only while it opens, so a device
plugged in or removed after that press does not appear or disappear until the panel is closed and
reopened, and a failed enumeration has no in-place retry. Add a `Refresh` button beside the
row's `Output device:` label: pressing it asks the audio backend for the names again and redraws
the row. A successful refresh replaces the names and clears the row's enumeration-failure note,
while leaving the saved pick, a pending device switch, a refused pick's note, playback, and every
other panel row untouched. A failed refresh clears the row and shows the same
`Could not list output devices: <error>` note the open path shows. Nothing else about the panel
changes.

**Approach.**

- `src/ui/handlers/preferences.rs`: move the device enumeration the open path does today into a
  private `fn load_output_devices(player: &mut WinampPlayer)`. On `Ok(names)` it replaces
  `preferences_devices` and clears `preferences_device_note` only when that note starts with
  `PREFERENCES_DEVICE_FAILURE_NOTE`, so a pending-switch or refused-pick note stays; on
  `Err(error)` it clears the list and writes
  `format!("{PREFERENCES_DEVICE_FAILURE_NOTE}: {error}")`. `toggle_preferences` keeps clearing
  every note before calling the helper, so opening behaves as today. Add
  `pub(in crate::ui) fn refresh_preferences_devices(player: &mut WinampPlayer) -> Task<Message>`:
  a no-op that schedules nothing while the panel is closed, otherwise calls the helper and
  returns `Task::none()`.
- `src/ui/message.rs`: add `RefreshPreferencesDevices` beside the other Preferences messages,
  documented as the `Refresh` press re-enumerating the row without changing the saved pick.
- `src/ui/views/preferences.rs`: add
  `pub const PREFERENCES_DEVICE_REFRESH_LABEL: &str = "Refresh";` beside the device constants,
  and draw the label and button in one `Row` (the label `Text` plus
  `labeled_button(PREFERENCES_DEVICE_REFRESH_LABEL, Message::RefreshPreferencesDevices)`) in
  place of the bare label `Text`, so the button uses the same chrome as the panel's `Close` and
  `Sign out` buttons. Extend `view_preferences_overlay`'s doc comment to name the button and the
  message it publishes; `PreferencesState` gains no field.
- `src/ui/mod.rs`: route `Message::RefreshPreferencesDevices` to the new handler beside
  `Message::TogglePreferences`.
- `src/test_support/audio.rs`: make `RecordingAudio::set_output_devices` also clear
  `devices_error`, so a test can model a backend whose enumeration recovers after a failure;
  leave `set_output_devices_error` unchanged.
- Tests: `src/ui/tests/preferences_tests.rs` adds the refresh cases named in the criteria, using
  `set_output_devices`, `set_output_devices_error`, and the existing `pick_device` helper.
  `src/ui/views/tests/chrome.rs` adds `"Refresh"` to
  `preferences_overlay_draws_its_heading_label_and_close`'s expected labels, and adds a press on
  the `Refresh` bounds (the `find`/`click_at` pattern the device-name press uses) asserting it
  publishes `Message::RefreshPreferencesDevices`.
- `docs/usage.md`: in the Preferences `Output device:` paragraph, say a `Refresh` button beside
  the label re-lists the host's devices without closing the panel, picks up a device connected
  or removed since the panel opened, clears a failed-enumeration note, and leaves the saved pick
  and any pending switch alone; a failed refresh shows the same enumeration note.
- `docs/invariants.md` `## Output device`: extend the enumeration sentence to cover the refresh
  press, its note rules, and the closed-panel no-op; extend `**Enforced by.**` with
  `refresh_preferences_devices` and `**Pinned by.**` with the new test names.
- No `README.md` change: the panel's controls are described in `docs/usage.md`, and the README
  does not enumerate them. `winamp-screenshots/README.md` indexes no Preferences capture; the
  button reuses the panel's existing `labeled_button` chrome, so it adds no new style, color, or
  layout vocabulary.

**Files touched.** `src/ui/message.rs`, `src/ui/handlers/preferences.rs`,
`src/ui/views/preferences.rs`, `src/ui/mod.rs`, `src/test_support/audio.rs`,
`src/ui/tests/preferences_tests.rs`, `src/ui/views/tests/chrome.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With the Preferences panel open and the backend reporting `Speakers`, pressing `Refresh` draws
  `Speakers` and no note. After the backend reports `Speakers` and `Headphones`, a second press
  draws both names; the saved device, playback, volume, settings snapshot, and every other panel
  row are unchanged, and no device switch is requested.
- Opening the panel while enumeration fails draws no device rows and
  `Could not list output devices: <error>`; after the backend recovers, pressing `Refresh`
  replaces the empty row with the reported names and clears that note.
- A refresh whose enumeration fails clears the device rows and draws
  `Could not list output devices: <error>`. A refresh after a pick that timed out keeps the
  pending-switch note, and a refresh after a refused pick keeps that pick's note.
- Pressing `Refresh` while the panel is closed changes no device list and no note.
- The panel draws the `Refresh` button beside `Output device:` and pressing it publishes
  `Message::RefreshPreferencesDevices`; the existing device buttons, `Default`, and `Close` still
  draw and publish as before.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the refresh
  behavior and its note rules.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.
