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

## Done
