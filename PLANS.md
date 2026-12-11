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

### Keep a saved list's Apple Music copy in sync, part 1/2: remember the playlist a signed-in save creates (planned 2026-12-11 by the plan role)

**Goal.** A signed-in `Save list` creates an Apple Music playlist through
`AppleMusicService::create_playlist`, but the write's reply is discarded, so nothing names the
playlist it created; saving the same list again creates another remote copy. Record the created
playlist's id against the saved list that was saved and persist it, so part 2/2 can update that
playlist instead of creating a second one. Nothing visible changes: no control, note, panel, or
request is added, and the local save still stands whether the write succeeds or fails.

**Approach.**

- `src/apple_music/rest/wire.rs`: add
  `pub(super) fn parse_created_playlist_id(body: &str) -> Result<String, AppleMusicError>`.
  Decode the documented create reply (`{"data":[{"id":"p.1"}]}`) through a private
  `CreatedPlaylistEnvelope { data: Vec<CreatedPlaylist> }` / `CreatedPlaylist { id: String }`;
  a JSON-shape failure uses `describe_parse_failure` with envelope name `"created playlist"`,
  and a reply with no `data` entry or a blank id returns
  `AppleMusicError::new("created playlist reply carried no playlist id")`.
- `src/apple_music/rest.rs`: `RestLibrary::create_playlist` returns
  `Result<String, AppleMusicError>`; it keeps the existing POST, then passes the response body to
  `parse_created_playlist_id`. Update its doc from "the reply is not parsed" to the id contract.
- `src/apple_music.rs`: `AppleMusicService::create_playlist` returns
  `Result<String, AppleMusicError>` through the existing `threads::off_thread` call, and its
  `# Errors` doc keeps the signed-out/session and transport cases.
- `src/settings.rs`: add `saved_playlist_remotes: BTreeMap<String, String>` — saved-list name to
  the Apple Music playlist id that list created. Use the existing `BTreeMap` import; initialize
  it empty in `Default` and `from_state_with_maps`, merge it in `merged_with` beside
  `saved_playlists`, and add `saved_playlist_remotes()` / `set_saved_playlist_remotes()` beside
  the saved-playlist getter/setter. Keep it separate from `SavedPlaylist`: the map is keyed by the
  list's current stored name, so renaming moves the entry and deleting removes it rather than
  changing every `SavedPlaylist` literal in the tree.
- `src/settings/text/encode.rs`: after the existing `user_playlist=` loop, emit one
  `user_playlist_remote=<name>:<remote-id>` line per map entry (names and ids through
  `one_line`), in the map's sorted order, only for non-empty values.
- `src/settings/text/mod.rs`: dispatch the new key to
  `settings.parse_user_playlist_remote(value)` beside `"user_playlist"`.
- `src/settings/text/keys.rs`: add `parse_user_playlist_remote`: split the value at its first
  `:`; a line without one, a blank name, or a blank id is skipped and reports `false` like the
  other malformed-value lines. A valid line whose name matches a saved list already parsed from a
  `user_playlist=` line inserts `name` → `id`, a later line for the same name replacing an earlier
  one; a name no parsed saved list carries is skipped, and the writer's order (all `user_playlist=`
  lines, then the remote lines) keeps a file it wrote readable.
- `src/ui/player.rs`: add `pub(in crate::ui) saved_playlist_remotes: BTreeMap<String, String>`
  beside `saved_playlists`, documented as the remote ids of lists a signed-in save created, and
  initialize it empty in the constructor.
- `src/ui/player/persist.rs`: include the map in the `lists_match` check (so an unchanged message
  still writes nothing), copy it onto the snapshot with `set_saved_playlist_remotes`, and restore
  it from `saved.saved_playlist_remotes()` at boot beside `saved_playlists`.
- `src/ui/message.rs`: change `SaveListSynced`'s `result` to
  `Result<String, crate::apple_music::AppleMusicError>` and document `Ok` as carrying the created
  playlist's id. `sync_into` keeps its shape.
- `src/ui/handlers/save_list.rs`: in `save_list_synced`, on `Ok(id)` while `epoch` is still
  current, set the note exactly as today and, when `saved_playlist_index(player, name)` finds the
  saved list, insert `name` → `id` in `saved_playlist_remotes`; a reply whose list was deleted or
  renamed away changes no remote id. A failed create leaves any existing entry alone, so saving
  over a list keeps its previous id until a new create succeeds and then replaces it. In
  `delete_list_submitted` and `delete_selected_saved_list`, remove the deleted name's map entry.
  In `rename_list_submitted`, move the entry from the old name to the new name (keeping its id)
  when one exists.
- `docs/usage.md`: in the settings-file paragraph beside `user_playlist=`, name the new
  `user_playlist_remote=<name>:<playlist-id>` line and say it is written only after a signed-in
  save created that list's Apple Music playlist.
- `docs/invariants.md` `## Saved playlists`: record the map, the new line's per-line parse/merge
  rules, the reply-epoch guard that stores an id, and the rename/delete bookkeeping; extend
  `**Enforced by.**` with the new symbols and `**Pinned by.**` with the new test names. No
  `README.md` change: nothing the player shows changes.

**Files touched.** `src/apple_music/rest/wire.rs`, `src/apple_music/rest.rs`,
`src/apple_music.rs`, `src/settings.rs`, `src/settings/text/encode.rs`,
`src/settings/text/mod.rs`, `src/settings/text/keys.rs`, `src/ui/player.rs`,
`src/ui/player/persist.rs`, `src/ui/message.rs`, `src/ui/handlers/save_list.rs`,
`src/apple_music/rest/tests/library.rs`, `src/apple_music/tests/browse_rest.rs`,
`src/settings/tests.rs`, `src/ui/tests/save_list_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- A signed-in save whose create reply is `{"data":[{"id":"p.1"}]}` leaves the saved list `Mix`
  unchanged locally and stores `Mix` → `p.1`; after the next persist the settings file contains
  `user_playlist=…` for `Mix` and a `user_playlist_remote=Mix:p.1` line, and parsing that text
  back returns the same map entry. A signed-out save and an old file with no remote line load an
  empty map; a malformed or unmatched remote line is skipped and leaves every other settings line
  intact.
- `RestLibrary::create_playlist` and `AppleMusicService::create_playlist` return `p.1` from that
  reply; a reply with an empty `data` array, a blank id, or bytes that are not JSON is an
  `AppleMusicError` and does not panic; a 401 or transport failure still surfaces verbatim, is
  never retried, and leaves the local list saved.
- A create reply applied while its `epoch` is still current stores the id and keeps the existing
  `Saved to Apple Music` note. A reply from a closed-and-reopened panel, a superseded older save,
  or a list deleted or renamed before the reply landed stores no id and changes no note beyond
  today's epoch rule.
- Saving over an existing list with a new successful create replaces its id with the new one; a
  failed create leaves the prior id in place. Renaming a list moves its entry to the new name;
  deleting either through the Save list panel or the Playlists context menu removes its entry, so
  no remote-id line survives for a list that is gone.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` carry the new line and its
  rules.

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
