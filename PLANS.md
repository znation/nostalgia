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

### Move the Apple Music search tests out of `src/apple_music/rest/tests/library.rs` into a focused `search.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (881 lines) still mixes the favourite-artist,
album, and song mapping, the library and catalog search, the whole-library flat list, the
single-song read, the album durations, and the path encoder. The two searches are one
contiguous subject — the library envelope, the catalog envelope, their no-match shapes and
malformed-envelope reports, paging, and the bare transport error — so move their ten tests
verbatim into `src/apple_music/rest/tests/search.rs`. The shared `assert_follows_next_page`
scaffold stays in the parent, because `get_all_songs_follows_a_next_page` and `all_albums.rs`
also call it. No test body changes; the module needs no fixture, helper, or constant the parent
does not already expose.

**Approach.**
1. New `src/apple_music/rest/tests/search.rs`: a `//!` doc saying it pins how the client reads
the library and catalog search envelopes, follows their `next` links, and reports a malformed
envelope or a bare transport failure; then `use super::library::assert_follows_next_page;` and
`use super::*;`, matching the header of `all_albums.rs`; then the two cut blocks.
2. `src/apple_music/rest/tests/library.rs`: cut two blocks.
   - Cut 1: from the comment that begins `// The library search wraps its songs in` above
     `search_library_maps_the_search_envelope_and_percent_encodes_the_term` through the closing
     brace of `valid_json_that_is_not_the_search_envelope_names_the_search_envelope`.
   - Leave the `/// A two-page query is read in full` doc and `pub(super) fn
     assert_follows_next_page` where they are.
   - Cut 2: from the comment that begins `// A search matching more than one page is read in
     full` above `search_library_follows_a_next_page` through the closing brace of
     `search_library_rejects_a_nameless_song`, ending just before the comment that begins
     `// The flat whole-library list reads` above
     `get_all_songs_maps_the_library_songs_collection`.
   - No other parent text changes: its `use super::*;` line stays, and it still calls
     `assert_follows_next_page` in `get_all_songs_follows_a_next_page`, so the helper and the
     `assert_ids` import that helper uses stay in use.
3. `src/apple_music/rest/tests/mod.rs`: declare `mod search;` between `mod recently_played;` and
   `mod song_attributes;`.
4. `docs/invariants.md`: in `## Catalog search`, retarget the four `Pinned by` bullets naming
   `search_catalog_names_the_storefront_and_maps_the_catalog_envelope`,
   `search_catalog_returns_no_songs_when_the_results_carry_no_songs`,
   `valid_catalog_json_that_is_not_the_search_envelope_names_the_search_envelope`, and
   `search_catalog_reports_a_transport_error_bare` to
   `(in src/apple_music/rest/tests/search.rs)`. No other bullet or guarantee prose changes; the
   library search tests have no pins in that file.

**Files touched.** `src/apple_music/rest/tests/search.rs` (new),
`src/apple_music/rest/tests/library.rs`, `src/apple_music/rest/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**
- `src/apple_music/rest/tests/search.rs` defines
  `search_library_maps_the_search_envelope_and_percent_encodes_the_term`,
  `search_library_returns_no_songs_when_the_results_carry_no_library_songs`,
  `valid_json_that_is_not_the_search_envelope_names_the_search_envelope`,
  `search_library_follows_a_next_page`, `search_library_reports_a_transport_error_bare`,
  `search_catalog_names_the_storefront_and_maps_the_catalog_envelope`,
  `search_catalog_returns_no_songs_when_the_results_carry_no_songs`,
  `valid_catalog_json_that_is_not_the_search_envelope_names_the_search_envelope`,
  `search_catalog_reports_a_transport_error_bare`, and `search_library_rejects_a_nameless_song`;
  `make test-one TEST=apple_music::rest::tests::search` exits 0.
- `src/apple_music/rest/tests/library.rs` defines none of those ten tests and still defines
  `assert_follows_next_page` (`grep -n "fn assert_follows_next_page"` returns one line there).
- `grep -n "src/apple_music/rest/tests/search.rs" docs/invariants.md` returns exactly four
  lines, the four catalog-search bullets named above.
- `make check` exits 0; `git diff --stat` lists only the four files above, so no production
  source, fixture, or other test file changed.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/rest/tests/` for `search_library`, `search_catalog`, `search.rs`, and
`assert_follows_next_page`: no Planned entry and no Done entry moves these tests (the only
`PLANS-DONE.md` mention of `search_library_maps_the_search_envelope_and_percent_encodes_the_term`
is the original catalog-search feature's test list, not a split), and no `rest/tests/search.rs`
exists. The pending changes touch `src/settings/tests.rs` (bookmarks),
`src/ui/tests/browse_context_tests.rs` and `src/ui/tests/mod.rs` (level rows), and
`src/ui/tests/flat_lists_tests.rs` plus `src/ui/tests/mod.rs` (genres) — none touches
`src/apple_music/rest/`. Out of scope: production code, the favourite-artist/album/song mapping,
the whole-library flat list and album durations, `encode_path_segment`, and the
`assert_follows_next_page` helper that stays behind.

**Size.** 203 lines of tests moved verbatim, one module doc and declaration, and four
documentation retargets — no production code, no test logic, and no fixture change.

## Done
