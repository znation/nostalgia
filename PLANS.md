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

### Move the Apple Music save tests out of `src/ui/tests/save_list_tests.rs` into a focused `save_list_remote_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** Years of splits have cut `src/ui/tests/save_list_tests.rs` (992 lines) down to the Save
list button, its naming panel, the local saved-list rows, and one last big group: the save's Apple
Music half. Eleven adjacent tests at the end of the file cover the create POST, the created
playlist id it records, boot adoption of saved remote ids, the auth and throttle notes, the stale
reply guard, the failure report, and the remote `save-list` command. Move them verbatim into a
sibling module so the remote-save contract reads in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous and runs to end of file. It starts at
the comment `// Signed out there is no library to write to:` immediately above
`a_signed_out_save_closes_the_panel_and_issues_no_post` (line 657) and ends at the closing brace of
`remote_save_list_toggles_like_ctrl_s` on the file's last line — 336 lines, 11 tests. In source
order: `a_signed_out_save_closes_the_panel_and_issues_no_post`,
`a_signed_in_save_posts_once_and_reports_the_created_playlist`,
`a_signed_in_save_list_as_posts_once_and_records_the_created_playlist`,
`adopting_saved_settings_restores_the_remote_ids`,
`adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own`,
`a_401_save_reports_the_auth_failure_and_keeps_the_local_save`,
`a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save`,
`a_superseded_sync_reply_is_dropped`, `a_sync_reply_after_reopening_the_panel_is_dropped`,
`the_sync_failure_report_names_the_playlist_and_carries_the_error`, and
`remote_save_list_toggles_like_ctrl_s`. The block defines no module-level helper, `use`, or
constant; its only `use` is the body-local `use crate::ipc::Command;` inside the last test. It
calls `signed_in_player_showing_songs` (defined in `src/ui/tests/support.rs` and re-exported by
`src/ui/tests/mod.rs`), `StubTransport::returning_results`, `task_output`, `update`, `Message`,
`handlers`, `views`, `test_player`, `player_showing_songs`, and the fully qualified
`crate::test_support` paths — all in scope in the parent `tests` module, which the sibling
`src/ui/tests/save_sync_replies_tests.rs` reaches through `use super::*;`. The
`player_showing_flat_songs` helper at the top of the parent is used only by tests that stay (lines
105, 115, 130, 419), so it stays.

**Approach and files.**

1. `src/ui/tests/save_list_tests.rs`: cut lines 657-992 — every comment, `#[test]` attribute, and
   body — verbatim. The file then ends with the closing brace of
   `the_save_list_button_lays_out_in_the_nav_row` and one trailing newline.
2. Create `src/ui/tests/save_list_remote_tests.rs`: a `//!` doc naming the subject (the save's
   Apple Music create and recorded id, boot adoption of remote ids, the auth and throttle notes,
   the stale-reply guard, the failure report, and the remote save-list command), a blank line,
   `use super::*;`, a blank line, then the cut block in source order.
3. `src/ui/tests/mod.rs`: register `mod save_list_remote_tests;` immediately before
   `mod save_list_tests;`, keeping the list alphabetical.
4. `docs/invariants.md`: retarget the twelve `Pinned by` bullets that name a moved test from
   `src/ui/tests/save_list_tests.rs` to `src/ui/tests/save_list_remote_tests.rs`. Under
   `## Saved playlists`: `a_signed_in_save_list_as_posts_once_and_records_the_created_playlist`,
   `adopting_saved_settings_restores_the_remote_ids` (two bullets, one in the mirroring list and
   one in the remote-id list), `adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own`,
   `a_signed_out_save_closes_the_panel_and_issues_no_post`,
   `a_signed_in_save_posts_once_and_reports_the_created_playlist`,
   `a_401_save_reports_the_auth_failure_and_keeps_the_local_save`,
   `a_superseded_sync_reply_is_dropped`, `a_sync_reply_after_reopening_the_panel_is_dropped`, and
   `the_sync_failure_report_names_the_playlist_and_carries_the_error`. Under `## Command line`:
   `remote_save_list_toggles_like_ctrl_s`. Under `## REST rate limiting`:
   `a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save`. No prose sentence in
   `docs/invariants.md` cites a moved test by path or name outside those bullets (grep of `docs/`
   for the eleven names finds only these bullets). Nothing visible to the player changes, so
   `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/ui/tests/save_list_remote_tests.rs` defines exactly the eleven tests above with their
  comments, `#[test]` attributes, names, inputs, and assertions unchanged, and
  `src/ui/tests/save_list_tests.rs` defines none of them; the parent's diff removes nothing
  beyond lines 657-992.
- `src/ui/tests/mod.rs` declares `mod save_list_remote_tests;` immediately before
  `mod save_list_tests;`.
- Test discovery lists each moved test once under `ui::tests::save_list_remote_tests` with its
  original leaf name; `make test-one TEST=save_list_remote` runs them and passes; the tests that
  stay in `save_list_tests.rs`, including `the_save_list_button_lays_out_in_the_nav_row`,
  `saved_playlist_rows_show_and_keep_their_song_counts`, and
  `save_showing_list_as_saves_the_flat_song_lists_ids`, still run.
- Behavior is unchanged: a signed-out save commits the local list, closes the panel, and posts
  nothing; a signed-in save posts the trimmed name and showing ids once, records the created id,
  and reports success; a remote save-as does the same without opening the panel; boot adoption
  restores saved remote ids only for the stored session's account; a 401 and a 429 put their
  panel notes up while keeping the local save; replies from a superseded save or a reopened panel
  write no note; the failure report names the list and the verbatim error; and the remote
  `save-list` command toggles the panel like Ctrl+S.
- Every `Pinned by` bullet naming a moved test cites
  `src/ui/tests/save_list_remote_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `src/ui/tests/save_list_tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other save-list test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/ui/tests/save_list_remote_tests.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, `docs/`, and `src/ui/tests/` for the eleven test names and
`save_list_remote`: the only hits are the tests themselves, their `docs/invariants.md` bullets, and
`PLANS-DONE.md` history; no plan moves them. The finished `save_sync_replies_tests.rs` split moved
five different reply tests (the `sync_into`-driven freshness guards) and kept these; the finished
`saved_list_remote_copy_tests.rs`, `saved_list_remote_rename_tests.rs`, `saved_list_song_append_tests.rs`,
and `saved_list_bulk_append_tests.rs` splits moved mirrored-list operations, not the save path.
The pending feature replaces `src/settings/file_store/tests.rs`, the pending plan adds
`src/ui/shortcuts/tests/digit_keys_tests.rs`, and the waiting add-to-list plan edits
`src/cli/tests.rs`; none touches `src/ui/tests/` or the Saved playlists, Command line, and REST
rate limiting sections. Out of scope: production code, the staying local save-list tests, the
`player_showing_flat_songs` helper, and any assertion or wording change.

**Size.** About 336 lines moved verbatim, one module doc and one declaration, and twelve
invariant-bullet retargets — no production code, no test logic, and no fixture or helper change.

### Move the REST error-report tests out of `src/apple_music/rest/tests/library.rs` into a focused `error_reports.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (1,030 lines) still mixes browse and search
mapping, whole-library reads with their caching, and the client's error reporting. The error
reports are one contiguous tail subject — a transport failure surfacing as its bare cause, a
malformed or wrong-envelope body, and a nameless or blank-id resource being rejected — so move
that block verbatim into a sibling `src/apple_music/rest/tests/error_reports.rs` beside the
`all_albums.rs`, `playlist_reads.rs`, and `playlist_writes.rs` splits. No production code and no
test-body changes.

**Ground truth verified this run.** The block runs from the `#[test]` immediately above
`transport_error_propagates_the_bare_cause` (the line after the closing brace of
`encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`, separated by one blank line)
through `blank_song_id_is_an_error`'s closing brace, which is the file's last line: 147 lines
holding these twelve tests in source order: `transport_error_propagates_the_bare_cause`,
`albums_by_artist_transport_error_propagates_the_bare_cause`,
`songs_from_album_transport_error_propagates_the_bare_cause`,
`malformed_json_surfaces_the_parse_error`,
`valid_json_that_is_not_the_collection_envelope_names_the_envelope`,
`nameless_artist_is_an_error_naming_its_id`, `blank_album_name_is_an_error`,
`nameless_song_is_an_error`, `a_resource_without_attributes_is_rejected_as_nameless`,
`blank_artist_id_is_an_error`, `blank_album_id_is_an_error`, and `blank_song_id_is_an_error`. The
block declares no helper, `use`, constant, or type. It calls `error_over`,
`transport_error_over`, `rest_session`, `RestLibrary`, and `AppleMusicError`; the three helpers are
defined in the parent `src/apple_music/rest/tests/mod.rs`, and a child module reaches all of them
through `use super::*;` (as `all_albums.rs` and `playlist_reads.rs` already do).

**Approach and files.**

1. `src/apple_music/rest/tests/library.rs`: cut from that `#[test]` through `blank_song_id_is_an_error`'s
   closing brace, keeping every `#[test]` attribute and comment; the file then ends after
   `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`'s closing brace. Leave the
   blank line before it.
2. Create `src/apple_music/rest/tests/error_reports.rs`: a `//!` doc naming the subject (how the
   client reports a transport failure, a malformed or wrong-envelope body, and a nameless or
   blank-id resource), a blank line, `use super::*;`, then the twelve tests verbatim in source
   order.
3. `src/apple_music/rest/tests/mod.rs`: insert `mod error_reports;` between `mod all_albums;` and
   `mod library;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: no change. No Pinned-by bullet and no prose sentence in that file names
   any of the twelve moved tests; its `library.rs` pins name the read and cache tests that stay.

**Acceptance criteria.**

- `src/apple_music/rest/tests/error_reports.rs` defines exactly those twelve tests with their
  `#[test]` attributes, comments, names, inputs, and assertions unchanged;
  `src/apple_music/rest/tests/library.rs` defines none of them and ends after
  `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`; the parent's diff removes
  nothing beyond the block and its separating blank line.
- `src/apple_music/rest/tests/mod.rs` declares `mod error_reports;` between `mod all_albums;` and
  `mod library;`.
- Behavior is unchanged: a transport failure still reports the bare cause (`network down`) for the
  favorite-artists, albums-by-artist, and songs-from-album queries; a non-JSON body still reports
  `response was not valid JSON: …`; a valid body that is not the collection envelope still reports
  `response did not match the Apple Music collection envelope: …`; a resource without a name still
  reports `response carried <kind> "<id>" without a name`; and a blank id still reports
  `response carried <kind> with a blank id (got "<id>")`, with the missing-attributes case probing
  artist, album, and playlist.
- Test discovery lists each moved test once under `apple_music::rest::tests::error_reports` with its
  original leaf name; `make test-one TEST=error_reports` runs and passes; the tests that stay,
  including `get_album_durations_reports_a_transport_error_bare` and the two
  `encode_path_segment_*` tests, still run.
- `docs/invariants.md` is unchanged, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/apple_music/` for `error_reports` and each of the twelve test names: no Planned entry and no
Done entry moves this block. The landed splits of this file (`all_albums.rs`, `playlist_reads.rs`,
`playlist_writes.rs`, `song_attributes.rs`) each moved a different group; the playlist-writes plan
names `blank_song_id_is_an_error` only as the boundary it cut after. No pending change edits
`src/apple_music/rest/tests/library.rs` or the `## Album durations` and whole-library cache
sections: the pending change edits `src/ui/tests/save_list_tests.rs`, `src/ui/tests/mod.rs`, and
the Saved playlists, Command line, and REST rate limiting invariant sections. Out of scope:
production code, the two `encode_path_segment_*` tests and every other test left in
`library.rs`, and all guarantee wording.

**Size.** 147 lines of tests moved verbatim, one module doc and declaration, no documentation
retargets, and no production code.

## Done
