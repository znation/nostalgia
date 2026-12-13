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

### Move the per-id resume-position and note-line tests out of `src/settings/tests.rs` into a focused `resume_and_notes.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,286 lines) still mixes the per-song settings lines with the
scalar settings, the equalizer presets, the render cache, and the remaining one-off round trips.
Four adjacent tests share one subject: the `resume-<id>=<seconds>` and `note-<id>=<text>` lines —
how each round-trips, which unusable forms are skipped and reported, and that a repeated id takes
the file's later row — so move them verbatim into a new sibling
`src/settings/tests/resume_and_notes.rs`. No production code and no test-body changes; the
`current_track` test above the block, the render-cache test below it, `state_with_every_field_set`,
the parent's imports, and the other submodule declarations all stay in `src/settings/tests.rs`.

**Ground truth verified this run.** The four tests are one contiguous block of 120 lines. It
starts at the comment "// The resume rows round-trip like the id rows around them, …"
immediately after the closing brace of `current_track_round_trips_and_defaults_to_none`, and ends
at the closing brace of `a_later_resume_line_replaces_an_earlier_one_for_the_same_id`,
immediately before the blank line and the comment above
`repeated_renders_reuse_the_saved_list_and_note_segments`. In source order the tests are
`resume_position_lines_round_trip_and_skip_the_malformed_values`,
`note_lines_round_trip_and_skip_the_malformed_values`,
`a_later_note_line_replaces_an_earlier_one_for_the_same_id`, and
`a_later_resume_line_replaces_an_earlier_one_for_the_same_id`. The block defines no helper,
fixture, or constant and uses neither `saved_playlist` nor `state_with_every_field_set`.
Everything they call — `Settings`, `BTreeMap`, `from_text_with_reports`, `to_text`,
`resume_positions`, `notes`, `set_notes` — resolves through the parent's `use super::*;`, exactly
as it does for `src/settings/tests/saved_lists.rs` and
`src/settings/tests/bookmarks.rs`.

**Approach and files.**

1. Create `src/settings/tests/resume_and_notes.rs`: a `//!` doc naming the subject (the per-song
   `resume-<id>` and `note-<id>` lines: their round trip, the unusable forms they report, and the
   later row winning for a repeated id), then `use super::*;`, then the four cut tests in source
   order with their comments, attributes, inputs, and assertions unchanged.
2. `src/settings/tests.rs`: cut from the comment above
   `resume_position_lines_round_trip_and_skip_the_malformed_values` through the closing brace of
   `a_later_resume_line_replaces_an_earlier_one_for_the_same_id`. Keep
   `current_track_round_trips_and_defaults_to_none` above and
   `repeated_renders_reuse_the_saved_list_and_note_segments` below, along with every other test,
   helper, import, and `mod` declaration.
3. `src/settings/tests.rs`: register `mod resume_and_notes;` between `mod parse_reports;` and
   `mod saved_lists;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the four Pinned-by bullets in `## Settings persistence` that
   name the moved tests — currently citing `src/settings/tests.rs` — to cite
   `src/settings/tests/resume_and_notes.rs`. The bullet for
   `repeated_renders_reuse_the_saved_list_and_note_segments` stays on `src/settings/tests.rs`.

**Acceptance criteria.**

- `src/settings/tests/resume_and_notes.rs` defines exactly the four tests above with their
  comments, attributes, inputs, and assertions unchanged; `src/settings/tests.rs` defines none of
  them, and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `settings::tests::resume_and_notes` with its
  original leaf name; `make test-one TEST=resume_and_notes` runs them and passes; the tests that
  stay, including `current_track_round_trips_and_defaults_to_none` and
  `repeated_renders_reuse_the_saved_list_and_note_segments`, still run and pass.
- All four Pinned-by bullets for the moved tests cite `src/settings/tests/resume_and_notes.rs`,
  and no remaining pin cites `src/settings/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other settings test modules, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for each of the four test names and for `resume_and_notes`: no Planned or
Done entry moves this block, no `resume_and_notes.rs` exists, and the landed settings splits
(bookmarks, line_breaks, parse_reports, saved_lists, window_state) took other subjects. The
pending changes touch `src/audio/tests/worker.rs`, `src/ipc/tests.rs`, and
`src/apple_music/rest/tests/library.rs`; none edits `src/settings/tests.rs`. Out of scope:
production code, the recent-played and saved-list id rows elsewhere in the parent, and the
render-cache test and code below the block.

**Size.** About 120 lines of tests moved verbatim, one module doc and declaration, and four
Pinned-by paths — no production code, no test logic, no fixture, and no helper change.

## Done
