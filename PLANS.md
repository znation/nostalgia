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

### Move the sorted-parent Back-restore tests out of `src/ui/tests/sort_tests.rs` into a focused `sort_back_restore_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/sort_tests.rs` (820 lines) holds one contiguous run that pins the
Browse-row-order invariant's Back half: after Sort, Back from each in-memory parent (Artists, an
artist's albums, All Albums, Playlists) restores that parent's library order and bumps its epoch.
Move the run verbatim into a new sibling `src/ui/tests/sort_back_restore_tests.rs`. No production
code and no test-body changes.

**Ground truth verified this run.** The run is contiguous: it starts at the `// The reorder is
one-shot: …` comment immediately after the closing brace of
`sort_leaves_other_lists_view_search_and_playback_untouched`, and ends at the closing brace of
`back_from_a_playlists_songs_restores_a_sorted_list_to_library_order`, immediately before the
`#[test]` above `sort_reorders_years_by_name`. In source order the four tests are
`back_restores_a_sorted_artists_list_to_library_order`,
`back_from_songs_restores_a_sorted_albums_list_to_library_order`,
`back_from_all_albums_songs_restores_a_sorted_flat_list_to_library_order`, and
`back_from_a_playlists_songs_restores_a_sorted_list_to_library_order`, each with its own leading
comment and no helper of its own.

The moved tests use one helper defined in `sort_tests.rs`: `album_ids`, which is also used by
tests that stay (`sort_reorders_albums_by_their_display_title`,
`sort_reorders_all_albums_by_their_display_title`, and
`sort_reorders_all_albums_and_keeps_their_cached_text_aligned`). It therefore stays in
`sort_tests.rs` and becomes `pub(super)`; the new module imports it with
`use super::sort_tests::album_ids;`. The moved tests' other names (`test_player`,
`player_in_albums`, `assert_view`, `artist_names`, `update`, `Message`, `Artist`, `Album`,
`CurrentView`, `SongsOrigin`) reach a sibling through `use super::*;`, as they do from
`src/ui/tests/reverse_tests.rs`. `display_title_albums` and `assert_sorted_stepping_songs` stay
private in `sort_tests.rs`; no moved test uses them.

`docs/invariants.md` (`## Browse row order`) pins these four tests to
`src/ui/tests/sort_tests.rs` in its `**Pinned by.**` bullets.
`back_restores_sorted_artists_and_their_cached_album_labels` also covers Back after Sort but
stays: it is the label-cache pin — listed again in the artist-row album-count section beside
`sort_reorders_artists_and_keeps_their_cached_labels_aligned` — not part of this contiguous run.

**Approach and files.**

1. Create `src/ui/tests/sort_back_restore_tests.rs`: `use super::*;`, then
   `use super::sort_tests::album_ids;`, then the four cut tests in source order with their
   comments, `#[test]` attributes, inputs, and assertions unchanged.
2. `src/ui/tests/sort_tests.rs`: cut the run (its four leading comments, four `#[test]`s, and
   their bodies) and change `fn album_ids(` to `pub(super) fn album_ids(`; remove nothing else.
3. `src/ui/tests/mod.rs`: register `mod sort_back_restore_tests;` immediately before
   `mod sort_menu_tests;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget each `**Pinned by.**` bullet that cites
   `src/ui/tests/sort_tests.rs` for one of the four moved tests to cite
   `src/ui/tests/sort_back_restore_tests.rs`. No guarantee wording changes, and nothing visible
   to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do not
   apply.

**Acceptance criteria.**

- `src/ui/tests/sort_back_restore_tests.rs` defines exactly the four tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, plus the two `use` lines;
  `src/ui/tests/sort_tests.rs` defines none of the four, still defines `album_ids` (now
  `pub(super)`), and its diff removes nothing beyond the moved run and the visibility change.
- Test discovery lists each moved test once under
  `ui::tests::sort_back_restore_tests` with its original leaf name;
  `make test-one TEST=sort_back_restore_tests` runs them and passes, and a test that stays still
  runs and passes under `make test-one TEST=sort_reorders_years_by_name`.
- Every `Pinned by` bullet for a moved test cites
  `src/ui/tests/sort_back_restore_tests.rs`; the cached-label and fresh-reply bullets still cite
  `src/ui/tests/sort_tests.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for `sort_back_restore` and each of the four names: no
entry moves these tests and no such module exists. The queued `response_handling` and pending
`jump_file_and_alt_panels`/`bmp_validation` plans edit `src/apple_music/rest/tests/transport.rs`,
`src/ui/shortcuts/tests.rs`, and `src/skin/tests.rs`; none touches `src/ui/tests/sort_tests.rs`
or the Browse-row-order pins. Out of scope: production code, the sort and Back tests that stay,
and `docs/usage.md`.

**Size.** About 175 lines of tests and comments moved verbatim, one module and import line, one
`pub(super)` visibility, and four path retargets in `docs/invariants.md` — no production code, no
test logic, and no fixture change.

## Done
