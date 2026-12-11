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
