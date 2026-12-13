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

### Move the sample-library search tests out of `src/apple_music/tests/browse_sample.rs` into a focused `browse_sample_search.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_sample.rs` (559 lines) mixes the sample fallback's answers
for artists, albums, album songs, artist songs, playlists, the library and catalog search, the
flat All Songs/All Albums lists, Recently Added/Recently Played, and the id lookups. Its seven
search tests are one subject — what the sample library answers for a library or catalog search,
including the blank-query guard — so move them verbatim into a new sibling
`src/apple_music/tests/browse_sample_search.rs`, the sample-side twin of the already-landed
`browse_rest_search.rs`. No production code and no test body changes.

**Ground truth verified this run.** The file's only import is `use super::*;` at the top and it
defines no local helper, so `test_service`, `assert_ids`, `sample_album`, and the rest already
resolve from `src/apple_music/tests/mod.rs` exactly as they do in `song_resolution.rs` and
`browse_rest_search.rs`; nothing moves but the tests and their comments. The tests move as two
blocks, in this source order:

- Block A starts at the comment "// The library search is the UI search box's backend:" above
  `search_songs_matches_the_sample_library_by_title_or_artist` and ends at the closing brace of
  `search_songs_matches_every_word_across_fields`, immediately before the comment "// The All
  Songs backend returns the whole sample library, flat and in". Its five tests are
  `search_songs_matches_the_sample_library_by_title_or_artist`,
  `search_songs_matches_the_sample_library_by_album_title`,
  `search_songs_matches_the_sample_library_by_genre_or_composer`,
  `search_songs_matches_the_sample_library_by_release_year`, and
  `search_songs_matches_every_word_across_fields`.
- Block B starts at the comment "// A blank search has nothing to match;" above
  `search_songs_rejects_a_blank_query` and ends at the closing brace of
  `search_catalog_songs_rejects_a_blank_query`, immediately before the comment "// With no added
  dates in the sample library, Recently Added is the library order reversed." Its two tests are
  `search_songs_rejects_a_blank_query` and `search_catalog_songs_rejects_a_blank_query`.

The two flat-list tests between the blocks — `get_all_songs_returns_every_sample_song_in_library_order`
and `get_all_albums_returns_every_sample_album_in_library_order` — stay in `browse_sample.rs`.

**Approach and files.**

1. Create `src/apple_music/tests/browse_sample_search.rs`: a `//!` doc naming the subject (what the
   sample-library fallback answers for a library search — title, artist, album title, genre,
   composer, and release year matches, every word matching a field — and the blank-query guard on
   both the library and catalog searches), then `use super::*;`, then block A and block B with
   every comment, `#[tokio::test]`, and body unchanged.
2. `src/apple_music/tests/browse_sample.rs`: cut both blocks, leaving the browse, flat-list,
   Recently Added/Recently Played, and id-lookup tests in place.
3. `src/apple_music/tests/mod.rs`: register `mod browse_sample_search;` between `mod browse_sample;`
   and `mod browse_rest;`, keeping the one-per-line declarations.
4. `docs/invariants.md`: retarget the seven Pinned-by bullets that name a moved test and cite
   `src/apple_music/tests/browse_sample.rs` to cite `src/apple_music/tests/browse_sample_search.rs`
   — the five search tests plus `search_songs_rejects_a_blank_query` in `## Library search
   matching`, and `search_catalog_songs_rejects_a_blank_query` in `## Catalog search`. Each
   section's guarantee and enforced-by prose names functions and crate paths, not this test file,
   so no prose changes; the prose mention of `get_song_by_id_rejects_a_blank_id`
   (`src/apple_music/tests/browse_sample.rs`) names a test that stays.

**Acceptance criteria.**

- `src/apple_music/tests/browse_sample_search.rs` defines exactly the seven tests above with their
  comments, `#[tokio::test]` attributes, inputs, and assertions unchanged, in source order;
  `src/apple_music/tests/browse_sample.rs` defines none of them and still defines the artist,
  album, song, and playlist browse tests, the flat-list pair, the Recently Added/Recently Played
  pair, and the `get_song_by_id`/`resolve_songs` tests.
- Test discovery lists each moved test once under `apple_music::tests::browse_sample_search` with
  its original leaf name; `make test-one TEST=browse_sample_search` runs them and passes, and the
  tests that stay still run and pass under `make test-one TEST=browse_sample`.
- Every Pinned-by bullet for a moved test cites `src/apple_music/tests/browse_sample_search.rs`,
  and no remaining pin cites `src/apple_music/tests/browse_sample.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, fixtures, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/tests/` for the seven test names and for `browse_sample_search`: no Planned or Done
entry moves these tests, no such module exists, and the landed `browse_rest_search` split took the
REST-side search tests, not the sample-side ones. The pending and in-flight changes
(`preview_queries` in `src/audio/tests/`, `stale_replies_tests` in `src/ui/tests/`, and
`note_editing_tests` in `src/ui/tests/`) touch other directories; none edits
`src/apple_music/tests/`. Out of scope: the flat-list, Recently Added/Played, id-lookup, and
browse/playlist sample tests that stay, and all production code.

**Size.** About 168 lines of tests moved verbatim, one module doc and declaration, and seven
Pinned-by paths — no production code, no test logic, and no fixture change.

### Move the in-flight play-download tests out of `src/audio/tests/worker.rs` into a focused `download_in_flight.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (1,256 lines) still mixes the worker's transport and player
queries with its preview-download races. Six adjacent tests share one subject: what the worker
serves while a committed Play's preview download is still in flight — the commands that arrive
mid-download, and the player queries held until the download settles, including the quit case.
Move them verbatim into a new sibling `src/audio/tests/download_in_flight.rs`. No production code
and no test-body changes; the supersession tests before and after the block and every helper stay
in `worker.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// The UI
may quit while a committed Play is still downloading, closing the" immediately after the closing
brace of `controls_sent_during_a_play_download_reach_the_sounding_player`, and ends at the closing
brace of `a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`
(about 525 lines), immediately before the comment above
`a_preview_superseded_by_stop_during_its_download_is_not_installed`. In source order the six tests
are `a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query`,
`a_stop_is_served_during_a_play_download`,
`a_device_switch_during_a_play_download_keeps_the_pending_selection`,
`a_play_behind_a_deferred_query_waits_for_the_pending_download`,
`a_play_drained_when_the_download_settles_still_waits_for_the_deferred_query`, and
`a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`. The
block defines no helper, fixture, or constant of its own; the file's only import is
`use super::*;`, and every helper the block calls (`recording_players_without_queue`,
`serve_commands`/`run_commands`, `serve_commands_with`/`run_commands_with`, `RecordingPlayer`, and
the state types) resolves through the parent `src/audio/tests/mod.rs`, exactly as
`preview_download.rs`, `failed_fetch.rs`, and `device_switch.rs` do.

**Approach and files.**

1. Create `src/audio/tests/download_in_flight.rs`: a `//!` doc naming the subject (what the worker
   serves while a Play's preview download is in flight — the commands that arrive mid-download and
   the deferred player queries answered once it settles), then `use super::*;`, then the six cut
   tests in source order with their comments, attributes, inputs, and assertions unchanged.
2. `src/audio/tests/worker.rs`: cut the block from the comment above
   `a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query`
   through the closing brace of
   `a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`,
   keeping every leading comment, `#[test]`, and body. Leave
   `controls_sent_during_a_play_download_reach_the_sounding_player`,
   `a_preview_superseded_by_stop_during_its_download_is_not_installed`, the other supersession
   tests, and every helper in place.
3. `src/audio/tests/mod.rs`: register `mod download_in_flight;` between `mod device_switch;` and
   `mod failed_fetch;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the seven Pinned-by bullets that name a moved test — in
   `## Play download`, the bullets for all six moved tests; in `## Output device`, the second
   bullet for `a_device_switch_during_a_play_download_keeps_the_pending_selection` — from
   `src/audio/tests/worker.rs` to `src/audio/tests/download_in_flight.rs`. The guarantee prose
   names functions and state, not this file, so no prose changes; pins for tests that stay keep
   `src/audio/tests/worker.rs`.

**Acceptance criteria.**

- `src/audio/tests/download_in_flight.rs` defines exactly the six tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged, in source order;
  `src/audio/tests/worker.rs` defines none of them, and its diff removes nothing beyond the moved
  block.
- Test discovery lists each moved test once under `audio::tests::download_in_flight` with its
  original leaf name; `make test-one TEST=download_in_flight` runs them and passes; the tests that
  stay, including `controls_sent_during_a_play_download_reach_the_sounding_player` and
  `a_preview_superseded_by_stop_during_its_download_is_not_installed`, still run and pass under
  `make test-one TEST=worker`.
- All seven Pinned-by bullets naming a moved test cite `src/audio/tests/download_in_flight.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; no remaining pin cites
  `src/audio/tests/worker.rs` for a moved test, and pins for tests that stay keep their path.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/audio/tests/` for each of the six test names and for
`download_in_flight`: no Planned or Done entry moves these tests, no such module exists, and the
landed `preview_queries`, `failed_fetch`, `device_switch`, and `preload` splits took other subjects
from `worker.rs`. The pending `stale_replies_tests` change edits `src/ui/tests/mod.rs` and the
`browse_sample_search` plan edits `src/apple_music/tests/mod.rs`; neither touches
`src/audio/tests/worker.rs` or its `mod.rs`. Out of scope: production code, the supersession tests
on either side of the block, the append test, and every helper in `worker.rs`.

**Size.** About 525 lines of tests moved verbatim, one module doc and declaration, and seven
Pinned-by paths — no production code, no test logic, and no fixture change.

## Done
