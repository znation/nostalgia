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

### Move the all-albums REST tests out of `src/apple_music/rest/tests/library.rs` into a focused `all_albums.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` still mixes several REST read subjects. The flat
whole-library album list is one subject — how `get_all_albums` maps the library-albums collection
onto `Album`, sorts it, caches it, and reports its failures — so give that group its own sibling
module and leave the search, song, duration, playlist-read, and validation tests where they are.
No production code and no test-body changes.

**Ground truth verified this run.** The eleven tests form one contiguous block. It starts at the
comment "// The flat whole-library album list reads the library-albums collection …" immediately
after the closing brace of `get_all_songs_rejects_a_nameless_song`, and ends at the closing brace
of `a_failed_all_albums_read_is_not_cached`, immediately before `#[test] fn
get_all_playlists_maps_the_library_playlists_collection`. The tests, in source order, are
`get_all_albums_maps_the_library_albums_collection`,
`get_all_albums_sorts_out_of_order_albums_by_title_then_artist`,
`get_all_albums_maps_the_release_year`,
`get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size`,
`get_all_albums_leaves_a_missing_album_artist_empty`,
`get_all_albums_leaves_a_blank_album_artist_empty`, `get_all_albums_follows_a_next_page`,
`get_all_albums_reports_a_transport_error_bare`, `get_all_albums_rejects_a_nameless_album`,
`all_albums_are_cached_until_the_artists_load_refreshes_them`, and
`a_failed_all_albums_read_is_not_cached` (about 197 lines with their comments). The block
declares no helper and no local `use`; every `fn` in it is one of those eleven tests. It calls
`library_over`, `error_over`, `transport_error_over`, `StubTransport`, `rest_session`,
`assert_single_call`, `assert_ids`, and `EMPTY_DATA_BODY`, which the parent `tests` module
supplies through its own `use super::*;`, plus `assert_follows_next_page` from `library.rs`. That
paginator scaffold is shared with the staying search, all-songs, all-playlists, and
playlist-track pagination tests, so it stays in `library.rs` and becomes visible to the sibling as
`pub(super)`.

**Approach and files.**

1. `src/apple_music/rest/tests/library.rs`: cut the block from the comment through the closing
   brace of `a_failed_all_albums_read_is_not_cached`, keeping every leading comment, doc comment,
   and `#[test]` attribute. Mark `assert_follows_next_page` `pub(super)` (its doc comment stays);
   leave every other test and import in place.
2. Create `src/apple_music/rest/tests/all_albums.rs`: a `//!` doc naming the subject (what the
   flat whole-library album list maps, sorts, caches, and reports), then `use super::*;`, then
   `use super::library::assert_follows_next_page;`, then the cut block verbatim.
3. `src/apple_music/rest/tests/mod.rs`: register `mod all_albums;` before `mod library;`, matching
   the sibling modules' alphabetical one-per-line style.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that name a moved test from
   `src/apple_music/rest/tests/library.rs` to `src/apple_music/rest/tests/all_albums.rs`: in
   `## Browse album running times` the bullet for `get_all_albums_maps_the_release_year`; in
   `## Whole-library reads` the bullets for
   `all_albums_are_cached_until_the_artists_load_refreshes_them` and
   `a_failed_all_albums_read_is_not_cached`; in `## File info panel` the bullet for
   `get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size`. Only those four
   `(in <file>)` bullets change; prose citations and archive history are untouched.

**Acceptance criteria.**

- `src/apple_music/rest/tests/all_albums.rs` defines exactly the eleven tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/apple_music/rest/tests/library.rs` defines none of them; the parent's diff removes nothing
  beyond the moved block.
- Test discovery lists each moved test once under `apple_music::rest::tests::all_albums` with its
  original leaf name; `make test-one TEST=all_albums` runs them and passes; the tests that stay,
  including `get_all_songs_rejects_a_nameless_song` and
  `get_all_playlists_maps_the_library_playlists_collection`, still run.
- Behavior is unchanged: `get_all_albums` reads `/v1/me/library/albums`; it sorts albums by title
  then artist, ignoring case; a `releaseDate` maps to the release year and a missing one to
  `None`; the artwork template resolves to `300x300`; a missing or blank artist maps to `""`;
  a next link is followed; a transport failure reports its bare cause; a nameless album is
  rejected naming its id; the collection is reused until `clear_library_caches`, and a failed
  read leaves it uncached.
- Every Pinned-by bullet naming a moved test in `docs/invariants.md` cites
  `src/apple_music/rest/tests/all_albums.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `library.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/rest/tests/` for the eleven test names, `all_albums`, and `all_albums.rs`: no
such module exists and no plan moves these tests. The finished `playlist_writes.rs` and
`song_attributes.rs` splits took other subjects out of `library.rs`; no finished entry names the
all-albums tests or plans an `all_albums` module. Neither pending change edits
`src/apple_music/rest/tests/library.rs`. Out of scope: production code, the search, song,
duration, playlist-read, and validation tests that stay, the shared helpers in
`src/apple_music/rest/tests/mod.rs`, and any assertion or wording change.

**Size.** Eleven adjacent tests plus their comments (about 197 lines) moved verbatim, one module
doc, one registration, one helper visibility change plus one import, and four documentation
retargets — no production code and no test logic.

## Done
