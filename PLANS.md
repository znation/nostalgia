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

### Move the worker's loaded-preview query tests out of `src/audio/tests/worker.rs` into a focused `preview_queries.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (1,589 lines) still mixes the worker's command loop with the
answers it gives about a loaded preview. Fifteen tests and their two helpers share one subject —
what a loaded `RecordingPlayer` reports for Position, Duration, PlaybackFormat, Spectrum, and
Finished (and `None` when nothing is loaded), and that Stop drops the player — so move them
verbatim into a new sibling `src/audio/tests/preview_queries.rs`. The production-player meter and
finished tests (`loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing`,
`append_records_the_appended_source_through_the_players_meter`,
`rodio_player_reports_finished_only_after_its_appended_preview_drains`,
`a_paused_preview_reports_unfinished`) stay in `worker.rs`; they drive `RodioPlayer` directly rather
than the worker's query dispatch. No production code and no test body changes.

**Ground truth verified this run.** The tests move as two blocks with a source-order gap where the
four production-player tests stay. Block A starts at the comment "// A position query with a player
installed must answer from that player." above `position_query_returns_the_loaded_players_position`
and ends at the closing brace of `playback_format_query_reports_none_when_nothing_is_loaded`,
immediately before the comment above
`loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing`. Block B starts at the comment
"// A spectrum query with a player installed must answer from that player, the" above
`spectrum_query_returns_the_loaded_players_spectrum` and ends at the closing brace of
`stop_removes_the_player_so_a_finished_query_reports_none`, immediately before the comment above
`a_failed_preview_leaves_no_position_to_report`. In source order the fifteen tests are the nine in
block A — `position_query_returns_the_loaded_players_position`,
`a_seek_is_reflected_by_the_next_position_query`, `seek_to_command_reaches_the_loaded_player`,
`duration_query_returns_the_loaded_players_duration`,
`duration_query_reports_none_when_nothing_is_loaded`,
`a_pause_keeps_the_loaded_player_reporting_its_position`,
`position_query_reports_none_when_nothing_is_loaded`,
`playback_format_query_returns_the_loaded_players_format`,
`playback_format_query_reports_none_when_nothing_is_loaded` — then the six in block B:
`spectrum_query_returns_the_loaded_players_spectrum`,
`finished_query_returns_the_loaded_players_finished_state`,
`finished_query_reports_none_when_nothing_is_loaded`,
`spectrum_query_reports_none_when_nothing_is_loaded`,
`stop_removes_the_player_so_a_spectrum_query_reports_none`, and
`stop_removes_the_player_so_a_finished_query_reports_none`. Both blocks call
`assert_unloaded_query_reports_none` and `query_after_play`, the two helpers defined at the top of
`worker.rs` (their only call sites are inside these two blocks), so those helpers move too. Every
other name — `serve_commands`, `recording_players_without_queue`, `RecordingPlayer`, `test_spectrum`,
`SpectrumMeter`, `PlaybackFormat`, `AppleMusicError`, and the rest — comes from
`src/audio/tests/mod.rs` through `use super::*;`, exactly as `failed_fetch.rs` and `preload.rs`
resolve theirs.

**Approach and files.**

1. Create `src/audio/tests/preview_queries.rs`: a `//!` doc naming the subject (the worker's
   answers about a loaded preview — its position, duration, format, spectrum, and finished state,
   the `None` answer with nothing loaded, and Stop dropping the player), then `use super::*;`, then
   the two helper comment blocks and definitions in their current order, then block A and block B
   with every comment, `#[test]`, and body unchanged.
2. `src/audio/tests/worker.rs`: cut both blocks and the two helpers, leaving the four
   production-player tests, `a_failed_preview_stops_the_previous_player`,
   `a_new_preview_replaces_the_previous_player_at_the_remembered_volume`,
   `transport_volume_and_balance_commands_drive_the_installed_player`,
   `a_seek_while_stopped_reaches_no_player`, and every remaining test in place.
3. `src/audio/tests/mod.rs`: register `mod preview_queries;` between `mod preview_download;` and
   `mod preview_stream;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the fourteen Pinned-by bullets that name a moved test and cite
   `src/audio/tests/worker.rs` to cite `src/audio/tests/preview_queries.rs`:
   `position_query_reports_none_when_nothing_is_loaded`,
   `a_seek_is_reflected_by_the_next_position_query`,
   `a_pause_keeps_the_loaded_player_reporting_its_position`,
   `playback_format_query_returns_the_loaded_players_format`,
   `playback_format_query_reports_none_when_nothing_is_loaded`,
   `seek_to_command_reaches_the_loaded_player`,
   `duration_query_returns_the_loaded_players_duration`,
   `duration_query_reports_none_when_nothing_is_loaded`,
   `spectrum_query_returns_the_loaded_players_spectrum`,
   `spectrum_query_reports_none_when_nothing_is_loaded`,
   `stop_removes_the_player_so_a_spectrum_query_reports_none`,
   `finished_query_returns_the_loaded_players_finished_state`,
   `finished_query_reports_none_when_nothing_is_loaded`, and
   `stop_removes_the_player_so_a_finished_query_reports_none`.
   `position_query_returns_the_loaded_players_position` has no pin. Every other
   `src/audio/tests/worker.rs` bullet in that file still names a test that stays.

**Acceptance criteria.**

- `src/audio/tests/preview_queries.rs` defines exactly the fifteen tests and the two helpers above
  with their comments, attributes, inputs, and assertions unchanged; `src/audio/tests/worker.rs`
  defines none of them and still defines the four production-player tests, the failed-preview,
  remembered-volume, transport-command, and seek-while-stopped tests, and its remaining tests.
- Test discovery lists each moved test once under `audio::tests::preview_queries` with its original
  leaf name; `make test-one TEST=preview_queries` runs them and passes; the tests that stay in
  `worker.rs` still run and pass.
- Every Pinned-by bullet for a moved test cites `src/audio/tests/preview_queries.rs`, and no
  remaining pin cites `src/audio/tests/worker.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/audio/tests/` for the fifteen test names and for `preview_queries`: no Planned or Done entry
moves these tests, no `preview_queries.rs` exists, and the landed `failed_fetch`, `preload`, and
`device_switch` splits took other subjects from `worker.rs`. The pending plans and changes touch
`src/apple_music/rest/tests/library.rs`, `src/settings/tests.rs`, and
`src/apple_music/tests/browse_rest.rs`; none edits `src/audio/tests/worker.rs` or its `mod.rs`. Out
of scope: the four production-player meter/finished tests, `a_failed_preview_leaves_no_position_to_report`
and the later download/supersession group, and all production code.

**Size.** About 330 lines of tests and helpers moved verbatim, one module doc and declaration, and
fourteen Pinned-by paths — no production code, no test logic, and no fixture change.

## Done
