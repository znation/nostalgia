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

### Move the Apple Music service's search tests out of `src/apple_music/tests/browse_rest.rs` into a focused `browse_rest_search.rs` module (planned 2026-12-12 by the plan role)

**Goal.** After the recently-added, playlist-write, and song-resolution splits,
`src/apple_music/tests/browse_rest.rs` (1,000 lines) still mixes the service's browse queries by
subject. Six contiguous tests cover one subject: the service-level library search and catalog
search — their REST routing, term trimming, no-sample-fallback behavior, and the catalog's
session and storefront guards. Move them verbatim into a new sibling
`src/apple_music/tests/browse_rest_search.rs`. Everything else in the parent stays put, including
the shared fixtures in `src/apple_music/tests/mod.rs`; no production code and no test body
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment beginning
"// The search box's backend routes through the REST client when a session is stored" above
`search_songs_uses_the_rest_library_when_signed_in` and ends at the closing brace of
`search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim`, followed by the blank
line before the comment above `get_all_songs_uses_the_rest_library_when_signed_in` (about 133
lines). In source order the six tests are `search_songs_uses_the_rest_library_when_signed_in`,
`search_songs_fails_when_the_rest_search_fails`,
`search_songs_returns_no_songs_for_an_empty_signed_in_result`,
`search_catalog_songs_queries_the_storefront_the_user_token_names`,
`search_catalog_songs_fails_without_a_session_and_never_touches_the_transport`, and
`search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim`. They define no fixture
or helper. Everything they call — `rest_search_song_data`, `rest_song_json`, `rest_song`,
`signed_in_service`, `signed_in_service_with_session`, `catalog_session`,
`user_token_without_storefront`, `StubTransport`, `EMPTY_DATA_BODY`, `assert_single_call`,
`assert_single_call_with_session`, `MusicKitSession`, `AppleMusicService`, `AppState`, `Arc`, and
`Mutex` — resolves through the parent's `use super::*;`, exactly as the tests use it from
`browse_rest.rs`, whose only import is that single line.

**Approach.**
1. Create `src/apple_music/tests/browse_rest_search.rs`: a `//!` doc saying it pins the signed-in
   service's library and catalog search — the REST endpoint each query uses, the trimmed term it
   carries, the empty-result and failure behavior that never falls back to the sample library,
   and the catalog's sign-in and storefront-claim guards — then `use super::*;`, then the six
   tests in source order with every comment, attribute, input, and assertion unchanged.
2. `src/apple_music/tests/browse_rest.rs`: cut from the comment above
   `search_songs_uses_the_rest_library_when_signed_in` through the blank line after
   `search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim`'s closing brace. Keep
   `use super::*;` and every other test and comment. In particular
   `a_signed_in_service_rejects_bad_input_without_sending_a_request` stays: its blank-query line
   exercises the caller guard, not the search queries, so the parent still mentions `search`
   there.
3. `src/apple_music/tests/mod.rs`: register `mod browse_rest_search;` after
   `mod browse_rest_playlist_writes;`, keeping the existing one-per-line declaration order.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that cite these tests in
   `src/apple_music/tests/browse_rest.rs` — `search_songs_uses_the_rest_library_when_signed_in`
   in `## Library search`, and
   `search_catalog_songs_queries_the_storefront_the_user_token_names`,
   `search_catalog_songs_fails_without_a_session_and_never_touches_the_transport`, and
   `search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim` in
   `## Catalog search` — to cite `src/apple_music/tests/browse_rest_search.rs`. No other pin or
   prose names a moved test.

**Acceptance criteria.**
- `src/apple_music/tests/browse_rest_search.rs` defines exactly the six tests above with their
  comments, attributes, inputs, and assertions unchanged, in source order;
  `src/apple_music/tests/browse_rest.rs` defines none of them and its diff removes nothing
  beyond the moved block.
- Test discovery lists each moved test once under `apple_music::tests::browse_rest_search` with
  its original leaf name; `make test-one TEST=browse_rest_search` runs them and passes, and the
  tests that stay in `src/apple_music/tests/browse_rest.rs` still run and pass under
  `make test-one TEST=browse_rest`.
- All four Pinned-by bullets for the moved tests cite
  `src/apple_music/tests/browse_rest_search.rs`, and no remaining pin cites
  `src/apple_music/tests/browse_rest.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, fixtures, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/tests/` for the six test names and for `browse_rest_search`: no Planned or Done
entry moves these tests, no `browse_rest_search.rs` exists, and the landed recently-added,
playlist-writes, song-resolution, and rest-client search splits took other subjects. The pending
whole_library, command_mapping, and resume_and_notes entries edit
`src/apple_music/rest/tests/library.rs`, `src/ipc/tests.rs`, and `src/settings/tests.rs`; none
edits `src/apple_music/tests/`. Out of scope: the sample-library search tests in
`browse_sample.rs`, the blank-input guard test, the rest-client search tests in
`src/apple_music/rest/tests/search.rs`, and all production code.

**Size.** About 133 lines of tests moved verbatim, one module doc and declaration, and four
Pinned-by paths — no production code, no test logic, and no fixture change.

## Done
