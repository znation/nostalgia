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

### Move the command-inventory tests out of `src/ipc/tests.rs` into a focused `command_mapping.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` (1,164 lines) still mixes the two command-inventory tests with the
socket-path helpers and the smaller parser, reply, and listener tests. The pair — every `Command`
round-tripping through its wire line, and every `Command` mapping to its player `Message` — is one
subject: the command inventory's two directions. Move them verbatim into a new
`src/ipc/tests/command_mapping.rs` and leave every other test, import, submodule split, and
helper in `src/ipc/tests.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` above
`fn every_command_parses_back_from_its_wire_line` (right after the parent's `mod` declarations)
and ends at the closing brace of `fn each_command_maps_to_its_player_message`, followed by the
blank line before the `#[test]` above `fn sort_fields_round_trip_and_refuse_unknown_words`. In
source order the two tests are `every_command_parses_back_from_its_wire_line` and
`each_command_maps_to_its_player_message`. They define no fixture or helper and neither starts a
listener, so neither uses `test_socket_path`, `test_socket_path_with_dir_mode`, or any
`#[cfg(unix)]` helper. Everything they call — `parse_line`, `Command`, `ViewName`, `Message`,
`SortField`, `UiSortField`, `UiSortOrder`, `VisualizerMode` — resolves through the parent's
`use super::*;`, as it does for `src/ipc/tests/value_validation.rs`.

**Approach.**
1. Create `src/ipc/tests/command_mapping.rs`: a `//!` doc saying it pins the command inventory in
   both directions — each command's wire line parsing back to it and each command's player
   message — then `use super::*;`, then the two cut tests in source order with their inputs and
   assertions unchanged.
2. `src/ipc/tests.rs`: cut from the `#[test]` above `every_command_parses_back_from_its_wire_line`
   through the blank line after `each_command_maps_to_its_player_message`'s closing brace. Keep
   the parent's `use` lines and `mod` declarations, and the `#[test]` above
   `sort_fields_round_trip_and_refuse_unknown_words`; nothing else in the parent changes.
3. `src/ipc/tests.rs`: register `mod command_mapping;` before `mod connection_io;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that cite these tests in
   `src/ipc/tests.rs` — the pair in `## Browse row removal` and the pair in `## Command line` — to
   cite `src/ipc/tests/command_mapping.rs`. No other pin names either test.

**Acceptance criteria.**
- `src/ipc/tests/command_mapping.rs` defines exactly the two tests above with their inputs and
  assertions unchanged; `src/ipc/tests.rs` defines neither, and its diff removes nothing beyond
  the moved block.
- Test discovery lists each moved test once under `ipc::tests::command_mapping` with its original
  leaf name; `make test-one TEST=command_mapping` runs them and passes, and the tests that stay in
  `src/ipc/tests.rs` still run and pass.
- All four Pinned-by bullets for the two moved tests cite `src/ipc/tests/command_mapping.rs`, and
  no remaining pin cites `src/ipc/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; no production code, `docs/usage.md`, or test logic changes.

**Size.** About 653 lines of tests moved verbatim, one module doc and declaration, and four
Pinned-by paths — no production code, no test logic, no fixture, and no helper change.

### Move the whole-library songs and album-duration tests out of `src/apple_music/rest/tests/library.rs` into a focused `whole_library.rs` module (planned 2026-12-12 by the plan role)

**Goal.** After the browse-mapping and search splits, `src/apple_music/rest/tests/library.rs`
(579 lines) still mixes four subjects. Fourteen tests cover one of them: the whole-library
`library-songs` collection and the album running times derived from it, including how both caches
fill, clear on an artists refresh, and refuse a pre-refresh reply. Move them verbatim into a new
sibling `src/apple_music/rest/tests/whole_library.rs`. The `get_library_song_*` tests, the
`encode_path_segment_*` tests, and the shared `assert_follows_next_page` helper stay in
`library.rs`; no production code and no test body changes.

**Ground truth verified this run.** The tests move as two blocks. The first starts at the comment
"// The flat whole-library list reads the library-songs collection directly:" above
`get_all_songs_maps_the_library_songs_collection` and ends at the closing brace of
`a_songs_read_in_flight_when_the_artists_load_refreshes_is_not_cached` (right before the comment
above `get_library_song_maps_the_single_resource`), about 226 lines. The second starts at the
comment "// The album running times are grouped from the whole-library songs collection" above
`get_album_durations_groups_and_sums_library_songs` and ends at the closing brace of
`get_album_durations_reports_a_transport_error_bare` (right before the `#[test]` of
`encode_path_segment_leaves_unreserved_bytes_and_encodes_the_rest`), about 240 lines. In source
order the fourteen tests are `get_all_songs_maps_the_library_songs_collection`,
`all_songs_are_cached_until_the_artists_load_refreshes_them`,
`a_failed_all_songs_read_is_not_cached`,
`a_songs_read_in_flight_when_the_artists_load_refreshes_is_not_cached`,
`get_album_durations_groups_and_sums_library_songs`,
`album_durations_are_cached_until_the_artists_load_refreshes_them`,
`an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached`,
`album_durations_and_all_songs_share_one_whole_library_read`,
`get_album_durations_counts_an_unusable_duration_as_zero`,
`get_all_songs_follows_a_next_page`, `get_all_songs_reports_a_transport_error_bare`,
`get_all_songs_rejects_a_nameless_song`, `get_album_durations_sums_an_album_across_pages`, and
`get_album_durations_reports_a_transport_error_bare`. The first block also defines
`GatedSongsTransport` and its `HttpTransport` impl, which the album-duration in-flight test in the
second block constructs, so both blocks move together. The blocks call `library_over`,
`error_over`, and `transport_error_over` from the parent `src/apple_music/rest/tests/mod.rs` and
`StubTransport`, `EMPTY_DATA_BODY`, `rest_session`, `assert_ids`, and the other
`crate::test_support` names it re-exports, all of which `use super::*;` reaches. Only
`get_all_songs_follows_a_next_page` uses `assert_follows_next_page`, so the moved module needs
`use super::library::assert_follows_next_page;` as `search.rs` and `all_albums.rs` already do.

**Approach and files.**

1. Create `src/apple_music/rest/tests/whole_library.rs`: a `//!` doc naming the subject (the
   whole-library songs collection, the album running times derived from it, and their caches and
   refresh races), then `use super::library::assert_follows_next_page;`, then `use super::*;`,
   then the two blocks in source order with every comment, `#[test]`, helper, and body unchanged.
2. `src/apple_music/rest/tests/library.rs`: cut both blocks, leaving `assert_follows_next_page`,
   the `get_library_song_*` tests, and the `encode_path_segment_*` tests in place.
3. `src/apple_music/rest/tests/mod.rs`: register `mod whole_library;` after `mod transport;`,
   keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget nine Pinned-by bullets from
   `src/apple_music/rest/tests/library.rs` to `src/apple_music/rest/tests/whole_library.rs`: in
   `## Browse album running times`, the bullets for
   `get_album_durations_groups_and_sums_library_songs`,
   `get_album_durations_counts_an_unusable_duration_as_zero`,
   `album_durations_are_cached_until_the_artists_load_refreshes_them`, and
   `an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached`; in
   `## Whole-library reads`, the bullets for
   `all_songs_are_cached_until_the_artists_load_refreshes_them`,
   `a_failed_all_songs_read_is_not_cached`,
   `album_durations_and_all_songs_share_one_whole_library_read`,
   `a_songs_read_in_flight_when_the_artists_load_refreshes_is_not_cached`, and
   `an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached`. No other pin
   or prose names a moved test or the file.

**Acceptance criteria.**

- `src/apple_music/rest/tests/whole_library.rs` defines exactly the fourteen tests and
  `GatedSongsTransport` above with their comments, attributes, inputs, and assertions unchanged;
  `src/apple_music/rest/tests/library.rs` defines none of them and still defines
  `assert_follows_next_page`, the two `get_library_song_*` tests, and the two
  `encode_path_segment_*` tests.
- Test discovery lists each moved test once under
  `apple_music::rest::tests::whole_library` with its original leaf name; `make test-one
  TEST=whole_library` runs them and passes; the tests that stay in `library.rs` still run and pass.
- Every Pinned-by bullet naming a moved test cites
  `src/apple_music/rest/tests/whole_library.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; no remaining pin cites
  `library.rs` for a moved test.
- `make check` exits 0; production code, `docs/usage.md`, test logic, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/rest/tests/` for the fourteen test names and for `whole_library`: no Planned or
Done entry moves these tests, no `whole_library.rs` exists, and the landed browse-mapping, search,
all-albums, playlist, and error-report splits took other subjects from `library.rs`. The pending
replay_tests and command_mapping changes touch `src/ui/tests/transport_tests.rs` and
`src/ipc/tests.rs`; neither edits `src/apple_music/rest/tests/library.rs` or its `mod.rs`. Out of
scope: the `get_library_song_*` and `encode_path_segment_*` tests, the shared helper, and all
production code.

**Size.** About 466 lines of tests moved verbatim, one module doc and declaration, one test-support
import, and nine documentation retargets — no production code, no test logic, and no fixture
change.

## Done
