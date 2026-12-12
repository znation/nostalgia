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

### Rename a mirrored list, part 1/2: Apple Music REST rename a library playlist (planned 2026-12-11 by the plan role)

**Goal.** The REST client and service can rename a signed-in user's Apple Music library playlist by
its recorded id. This part changes no UI: a caller holding a session and a playlist id gets
`Ok(())` when the edit request succeeds and a classified `AppleMusicError` when it does not, and
the request is never retried. It is the seam the next part's saved-list rename uses.

**Approach.**

- `src/apple_music/rest/wire.rs`: add `pub(super) fn rename_playlist_body(name: &str) -> String`
  returning `serde_json::json!({ "attributes": { "name": name } }).to_string()` — the edit-library-playlist
  endpoint's body. `serde_json` escapes the name, so a quote, backslash, newline, or other control
  character in the box cannot make invalid JSON or add another attribute. Update the module doc
  that calls the create body "the one request body the client builds" so it names every write, not
  just create.
- `src/apple_music/rest/transport.rs`: add `fn patch(&self, url: &str, body: &str, session:
  &MusicKitSession) -> Result<String, AppleMusicError>` to `HttpTransport` beside
  `post`/`delete`, with the same signing headers, `Content-Type: application/json`, response cap,
  and status classification, and no retry. Add `Verb::Patch(&'a str)` and its arm to
  `UreqTransport::request`, calling `self.agent.patch(url)` with the same per-request timeout build
  and the same header chain `Verb::Post` uses, so response handling stays in one place.
- Implement the new trait method on the five test stubs: `StubTransport` in
  `src/test_support/transport.rs` (record `(url, body, session)` in a `patches` list with a
  `patches()` accessor beside `posts()`), `DeadlineRecordingTransport` in
  `src/apple_music/rest/tests/paging.rs`, `OverlapTransport` and `BoundedTransport` in
  `src/apple_music/tests/browse_rest.rs`, and `StalledTransport` in
  `src/ui/tests/save_list_tests.rs`, each returning its canned/default reply so the suite still
  compiles.
- `src/apple_music/rest.rs`: add `pub fn rename_playlist(&self, session: &MusicKitSession,
  playlist_id: &str, name: &str) -> Result<(), AppleMusicError>`. It PATCHes
  `{API_BASE}/me/library/playlists/{encode_path_segment(playlist_id)}` with
  `rename_playlist_body(name)` and ignores the reply body, like `delete_playlist`. Document the
  endpoint, that a 401/403 reply is `Auth` and a 429 `Throttled`, and that the request is never
  retried.
- `src/apple_music.rs`: add `pub async fn rename_playlist(&self, playlist_id: &str, name: &str) ->
  Result<(), AppleMusicError>` beside `create_playlist`/`delete_playlist`: return the same
  no-session `Auth` error when `self.session()` is `None`, clone the rest handle and arguments, and
  run `RestLibrary::rename_playlist` through `threads::off_thread`.
- Tests. `src/apple_music/rest/tests/library.rs`: `rename_playlist_body_carries_only_the_name_attribute`
  (parses the body and checks the exact value for a name carrying a quote and a newline);
  `rename_playlist_patches_the_encoded_library_playlist_endpoint` (one stub PATCH, the
  percent-encoded id in the path, the parsed name in the body, an empty reply maps to `Ok(())`);
  `rename_playlist_reports_an_auth_failure_without_retrying`;
  `rename_playlist_surfaces_a_transport_failure_verbatim`. `src/apple_music/tests/browse_rest.rs`:
  `rename_playlist_patches_through_the_rest_library_when_signed_in` and
  `rename_playlist_without_a_session_is_an_auth_error_and_issues_no_request`, mirroring the
  create/delete pairs beside them.
- `docs/invariants.md` `## REST transport`: extend the paragraph that names the POST verb as the
  create-playlist write so it also names the PATCH verb and the rename request, and add the new
  transport test names to `**Pinned by.**` where the POST pins sit.

**Files touched.** `src/apple_music/rest/wire.rs`, `src/apple_music/rest/transport.rs`,
`src/apple_music/rest.rs`, `src/apple_music.rs`, `src/test_support/transport.rs`,
`src/apple_music/rest/tests/paging.rs`, `src/apple_music/tests/browse_rest.rs`,
`src/ui/tests/save_list_tests.rs`, `src/apple_music/rest/tests/library.rs`, `docs/invariants.md`.

**Acceptance criteria.**

- With a stored session, renaming playlist `a/b c?d#e` to `Drive "Mix"\nTwo` sends exactly one
  PATCH to `https://api.music.apple.com/v1/me/library/playlists/a%2Fb%20c%3Fd%23e` with
  `Content-Type: application/json`; the parsed body is exactly
  `{"attributes":{"name":"Drive \"Mix\"\nTwo"}}`, and an empty reply returns `Ok(())`.
- A 401 or 403 reply is the `Auth` kind, a 429 the `Throttled` kind, and any other failure surfaces
  with the transport's message unchanged; each case sends exactly one request.
- With no stored session the service returns the `Auth` kind without issuing a request.
- `make check` passes.

### Rename a mirrored list, part 2/2: Rename a mirrored saved list's Apple Music playlist (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

**Goal.** Renaming a saved list is local only, so a mirrored list keeps its old name in Apple
Music. After this change, when the player is signed in and the renamed list has a recorded remote
id, a successful local rename also renames that Apple Music playlist to the new name; signed out,
unmirrored, refused, and unchanged renames stay local and send nothing. The local rename and panel
close happen before the request, and a failed request never rolls them back.

**Approach.**

- `src/ui/message.rs`: add `SavedListRenamed { name: String, result:
  Result<(), crate::apple_music::AppleMusicError> }` beside `SaveListOldCopyRemoved`. Document it
  as the settled background rename of the saved list `name`'s Apple Music copy; the local rename
  already happened, success changes no state, and a failure is logged. It carries no epoch because
  no state is applied.
- `src/ui/handlers/save_list.rs`: in `rename_list_submitted`, after the target is resolved and
  before the remote-id map entry moves, capture the new name, the old stored name, and the remote
  id recorded under the old name. Keep the existing local mutations (entry, remote map, pending
  resolution, row, panel close) in the same order. Return a task only when the new name differs
  exactly from the target's stored name, `player.apple_music_service.session().is_some()`, and a
  remote id was captured; otherwise return `Task::none()`. Add `pub(in crate::ui) fn
  rename_remote(service: &AppleMusicService, name: String, playlist_id: String, new_name: String)
  -> Task<Message>` that calls `AppleMusicService::rename_playlist` and maps the outcome onto
  `SavedListRenamed`, `pub(in crate::ui) fn saved_list_renamed(name: &str, result:
  Result<(), AppleMusicError>) -> Task<Message>` that logs `rename_failure_report` on `Err` and
  schedules nothing either way, and `pub(in crate::ui) fn rename_failure_report(name: &str, err:
  &AppleMusicError) -> String` returning
  `format!("renaming the Apple Music copy of saved playlist {name:?} failed: {err}")`.
- `src/ui/mod.rs`: route `Message::SavedListRenamed` to
  `handlers::save_list::saved_list_renamed` beside the other save-list sync arms.
- Tests in `src/ui/tests/save_list_tests.rs`, using the existing `signed_in_player_with` and the
  shared `StubTransport`: `a_signed_in_rename_of_a_mirrored_list_patches_the_remote_playlist`
  seeds `saved_playlist_remotes` under the stored name, opens and submits the rename (through
  `RenameSelectedSavedList` and `RenameListSubmitted`), and asserts the local list and its
  remote-map entry carry the new name, the panel is closed, the returned task yields one
  `SavedListRenamed`, exactly one PATCH to the recorded id's endpoint with the new name, and
  applying the message schedules no work. `a_rename_to_the_same_name_sends_no_request`,
  `a_rename_of_an_unmirrored_or_signed_out_list_sends_no_request`, and
  `a_refused_rename_sends_no_request` cover the unchanged name, the unmirrored and signed-out
  cases, and a taken/blank name, each leaving the remote map and request log untouched.
  `rename_failure_report_names_the_list_and_cause` pins the exact report shape. A failed rename
  reply is applied with the local rename intact and logs the report.
- `docs/usage.md`: in the `RENAME LIST` paragraph, replace "Renaming is local: it sends nothing to
  Apple Music, so a playlist previously mirrored to the library keeps its old name there" with the
  mirrored case — signed in and the list has an Apple Music copy, the same rename also renames
  that playlist, without creating a second playlist or moving its songs; a failure is logged and
  keeps the old remote name while the local rename stands; signed out or never mirrored sends
  nothing. `docs/invariants.md` `## Saved playlists`: extend the rename guarantee and its
  `**Enforced by.**`/`**Pinned by.**` lists to name `rename_playlist`, `rename_remote`,
  `saved_list_renamed`, `rename_failure_report`, and the new tests, keeping the local rename's
  no-rollback and no-fetch guarantees explicit.

**Files touched.** `src/ui/message.rs`, `src/ui/handlers/save_list.rs`, `src/ui/mod.rs`,
`src/ui/tests/save_list_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a signed-in player and a saved list whose stored name has a recorded remote id, renaming it
  to a new name renames the local entry and moves the remote id to the new name exactly as today,
  closes the panel, and sends exactly one PATCH to that id's encoded `me/library/playlists/<id>`
  endpoint whose body carries the new name; the returned `SavedListRenamed` schedules no further
  work.
- A failed PATCH leaves the local rename, the moved remote id, and the closed panel unchanged and
  prints `renaming the Apple Music copy of saved playlist "<name>" failed: <cause>` to stderr;
  applying the message changes no state.
- Renaming to the identical stored name, a refused rename (blank, colon, line break, or a name
  another list carries), a signed-out rename, and a rename of an unmirrored list each send no
  request and leave the remote map and request log untouched.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the mirrored rename
  and its failure rule.

### Remote control: move the selected row with `--move-row-up`, `--move-row-down`, `--move-row-to-top`, and `--move-row-to-bottom` (planned 2026-12-11 by the plan role)

**Goal.** Alt+Up and Alt+Down move the showing list's selected row one place, and Alt+Shift+Up and
Alt+Shift+Down carry it to the first or last row, but no remote command reaches any of those four
edits, so a script cannot arrange the list it is showing. Add four no-argument commands that map to
the existing `Message::MoveSelectedRowUp`, `MoveSelectedRowDown`, `MoveSelectedRowToTop`, and
`Message::MoveSelectedRowToBottom`, so a remote press behaves exactly like the chord and the
rebindable `move-row-up`, `move-row-down`, `move-row-to-top`, and `move-row-to-bottom` actions.
Each move is one-shot and local to the showing list: it reorders only that list's loaded rows,
bumps its epoch, keeps the moved row selected, reveals it only as far as needed, and leaves the
current view, the search state, the other lists, playback, and settings alone; no selection, the
edge a one-place move would pass, a loading or failed list, and a repeat at an edge are no-ops.
No new message, handler, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::MoveRowUp`, `Command::MoveRowDown`, `Command::MoveRowToTop`,
  and `Command::MoveRowToBottom` after `Command::RandomizeBrowse`, the enum's current last
  variant, each documented as the remote twin of its chord and rebindable action. `line()` returns
  `"move-row-up"`, `"move-row-down"`, `"move-row-to-top"`, and `"move-row-to-bottom"`;
  `message()` returns the four existing `Message::MoveSelectedRow*` values. `parse_line` gets
  one-word arms for those names taking no value, so the existing trailing extra-argument check
  refuses `move-row-up now` and its siblings. Extend the enum, `line`, `message`, and
  `parse_line` doc comments to name all four.
- `src/cli.rs`: map `--move-row-up`, `--move-row-down`, `--move-row-to-top`, and
  `--move-row-to-bottom` to those commands in `parse`'s flag match beside the other list edits,
  and add them to `HELP_TEXT`'s remote block.
- Tests: `src/ipc/tests.rs` adds all four to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message`, adds `"move-row-up now"`
  and its three siblings to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok move-row-up\n"` and its three siblings to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds all four to `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds all four to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/move_row_tests.rs` adds
  `remote_row_moves_run_the_same_handlers`: load three artists, select the last, dispatch
  `crate::ipc::Command::MoveRowUp.message()`, assert it swaps up one place and stays selected, then
  dispatch `MoveRowDown`, `MoveRowToTop`, and `MoveRowToBottom` and assert each lands and keeps the
  selection; assert the view, search, other lists, and current track are unchanged, and that a
  no-selection press and a repeat at an edge change nothing.
- `docs/usage.md` `## Remote control`: add all four to the command list and describe them beside
  the local Alt+Up/Alt+Down and Alt+Shift+Up/Alt+Shift+Down behavior: each moves the showing list's
  selected row one place or to an edge, one-shot and local like the chord, keeping the row selected
  and revealed, leaving the view, search, other lists, playback, and settings unchanged, and doing
  nothing without a selection, at the target edge, or on a loading or failed list. All four take no
  argument and refuse one; add them to the no-argument list.
- `docs/invariants.md` `## Command line`: after the `reverse-browse`/`randomize-browse` paragraph,
  record that the four `move-row-*` commands take no argument, parse back from their wire lines,
  and map to the four `Message::MoveSelectedRow*` values, so each runs the same one-shot handler as
  its chord and rebindable action; add the new UI test name to that section's `Pinned by`.
  `## Browse row order`'s `**Enforced by.**` names the remote routes beside the four messages.
- `README.md`'s Usage remote-flag list gets all four flags.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/move_row_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the Artists view showing `a`, `b`, `c` in that order and `c` selected, `nostalgia
  --move-row-up` exits 0 and the list shows `a`, `c`, `b` with `c` still selected; `--move-row-down`
  puts it back, `--move-row-to-top` shows `c`, `a`, `b`, and `--move-row-to-bottom` restores the
  library order. Each press leaves the current view, search query, other lists, current track, and
  playback unchanged.
- With no selected row, on a loading or failed list, or with the selected row already at the edge a
  one-place move would pass, the matching command exits 0 and changes no row, selection, or epoch.
  A move of a saved list's songs stays one-shot exactly like Alt+Up/Alt+Down: reopening the list
  restores its stored order, and no saved-list id or setting changes.
- `--move-row-up`, `--move-row-down`, `--move-row-to-top`, or `--move-row-to-bottom` followed by
  another argument prints the usual two-line usage error and exits 2 without contacting the player;
  the listener refuses the wire lines `move-row-up now` and its siblings with the
  unexpected-argument error, while the four bare lines are accepted and echoed.
- `docs/usage.md` lists all four flags and their one-shot behavior, `--help` and `README.md` name all
  four, `docs/invariants.md` records the mapping, and `make check` passes.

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
