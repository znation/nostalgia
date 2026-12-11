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

### Remote control: step back or reload the library with `--back` and `--reload-library` (planned 2026-12-11 by the plan role)

**Goal.** The browse panel's `Back` and `Reload` buttons, Backspace, and F5 change which list
shows, but no remote command reaches either control, so a script cannot navigate or refresh the
library. Add `--back` and `--reload-library`, two no-argument commands that map to the existing
`Message::Back` and `Message::ReloadLibrary`, so a remote press behaves exactly like the local
one. Back steps up one browse level (a search's Songs list returns to Artists and clears the
active search) and is a no-op at Artists. Reload refetches the artists list, switches to the
Artists view, and clears an active search while leaving the typed search query, the other browse
buffers, and playback alone. Neither is saved and neither changes a setting. The wire names reuse
the rebindable actions' names (`back`, `reload-library`), and the flag matches the wire line.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::Back` and `Command::ReloadLibrary` after
  `Command::ForwardTen` (a stable neighbour away from the in-flight remove-selected/remove-all
  additions). `line()` returns `"back"` and `"reload-library"`; `message()` returns the existing
  `Message::Back` and `Message::ReloadLibrary`. `src/ui/mod.rs` already routes those messages to
  `handlers::browse::lists::back` and `handlers::browse::lists::reload_library`. `parse_line` gets
  one-word `"back"` and `"reload-library"` arms taking no value; the existing trailing
  extra-argument check refuses an argument after either. Update the enum, `line`, `message`, and
  `parse_line` doc comments to name both commands.
- No new message, handler, settings, or persistence change: the buttons' existing path is the
  whole behavior.
- `src/cli.rs`: map `--back` and `--reload-library` to those commands in `parse`, beside
  `--next`/`--prev`; add both to `HELP_TEXT`'s remote block beside the transport and navigation
  flags.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message`, adds `"back now"` and
  `"reload-library now"` to `an_unknown_or_malformed_line_is_refused`, and adds `"ok back\n"` and
  `"ok reload-library\n"` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds both to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--back", "artists"]`
  and `["--reload-library", "now"]`), and to `help_text_names_every_flag_and_variable`.
  `src/repo_hygiene.rs` adds both to `the_readme_documents_the_cli_flags`'s flag list.
  `src/ui/tests/browse_tests.rs` adds `remote_back_steps_up_like_the_back_button`: from
  `player_in_albums`, dispatch `crate::ipc::Command::Back.message()` and assert the Artists view;
  at Artists assert `assert_message_schedules_no_work` holds and the view stays Artists.
  `src/ui/tests/flat_lists_tests.rs` adds
  `remote_reload_library_returns_to_artists_and_refetches`: the same state and assertions as
  `reload_library_returns_to_artists_and_refetches_them`, but triggered by
  `crate::ipc::Command::ReloadLibrary.message()` and driving the resulting fetch to the sample
  artists.
- `docs/usage.md` `## Remote control`: add both to the opening command list and to the paragraph
  that describes command behavior, saying `back` steps up one browse level exactly like the
  `Back` button and Backspace (a search's results return to Artists and clear the active search,
  and Artists is a no-op), and `reload-library` refetches the artists list and returns to Artists
  exactly like the `Reload` button and F5, clearing the active search but keeping the typed query
  and leaving the other lists and playback untouched. Both take no argument and refuse one.
- `docs/invariants.md` `## Command line`: after the `back-10`/`forward-10` paragraph, record that
  `back` and `reload-library` take no argument, parse back from their wire lines, and map to
  `Message::Back` and `Message::ReloadLibrary`, so each runs the same handler as the browse
  buttons; add
  `remote_back_steps_up_like_the_back_button` and
  `remote_reload_library_returns_to_artists_and_refetches` to `Pinned by`. `README.md`'s Usage
  remote-flag list gets both flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/browse_tests.rs`, `src/ui/tests/flat_lists_tests.rs`,
`docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the Albums view showing, `nostalgia --back` exits 0 and leaves the Artists view showing;
  with a search's Songs list showing, it returns to Artists and clears the active search. At
  Artists it exits 0 and changes nothing (no fetch, no view change).
- With All Songs showing, an active search, and a typed query, `nostalgia --reload-library` exits
  0 and shows the Artists view while the artists list refetches; the active search is cleared, the
  typed query and other browse lists survive, and the current track and playback state are
  unchanged.
- `--back` or `--reload-library` followed by another argument prints the usual two-line usage
  error and exits 2 without contacting the player; the wire lines `back now` and
  `reload-library now` are refused by the listener with the unexpected-argument error, while
  `back` and `reload-library` alone are accepted and echoed.
- `docs/usage.md` lists both flags and their navigation behavior, `--help` and `README.md` name
  both, and `make check` passes.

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
