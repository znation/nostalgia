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

### Move the Jump to File and Alt panel key tests out of `src/ui/shortcuts/tests.rs` into a focused `jump_file_and_alt_panels_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/shortcuts/tests.rs` still mixes the default binding table with several
subjects. The Jump to File panel's own keys and the Alt panel/file-info chords are one contiguous
block of four tests: the `message_for_jump_file` navigation mapper (Up/Down/Page Up/Page Down and
its fallback to `message_for`), `J` opening that panel, `Alt+E`/`Alt+G` toggling the playlist and
equalizer panels, and `Alt+3` opening File info. Move them verbatim into a new sibling
`src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`, beside `digit_keys_tests.rs`,
`panel_shortcuts_tests.rs`, and `saved_keymap_tests.rs`. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` attribute
above `message_for_jump_file_maps_up_and_down_and_falls_back`, immediately after the closing brace
of `ctrl_shift_1_needs_exactly_control_and_shift`, and ends at the closing brace of
`message_for_maps_alt_3_to_file_info`, immediately before the `#[test]` above
`message_for_maps_ctrl_r_to_reverse_the_list`. In source order the four tests are
`message_for_jump_file_maps_up_and_down_and_falls_back`, `message_for_maps_j_to_jump_file`,
`message_for_maps_alt_e_and_alt_g_to_the_panel_toggles`, and `message_for_maps_alt_3_to_file_info`
(about 142 lines). The block defines no helper, fixture, or constant of its own; its only `fn`
items are the four tests. The names it uses — `key_pressed`, `digit_pressed`, the `assert_maps!`
macro, `Key`, `Modifiers`, `Location`, `Message`, `key`, `message_for`, and
`message_for_jump_file` — all stay in `tests.rs` or `src/ui/shortcuts.rs` and reach a child module
through `use super::*;`.

`docs/invariants.md` names three of the four in `**Pinned by.**` bullets that cite
`src/ui/shortcuts/tests.rs`: `message_for_maps_alt_3_to_file_info` (the File info section),
`message_for_maps_j_to_jump_file`, and `message_for_jump_file_maps_up_and_down_and_falls_back`
(the Jump to File section). `message_for_maps_alt_e_and_alt_g_to_the_panel_toggles` has no pin
(grepped); the only `alt_e` names in the file belong to different tests in
`src/ui/tests/shortcuts_tests.rs`. No guarantee wording depends on this file.

**Approach and files.**

1. Create `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`: a `//!` doc naming the
   subject (the Jump to File panel's open and navigation keys, and the Alt+E, Alt+G, and Alt+3
   panel and file-info chords), then `use super::*;`, then the four cut tests in source order with
   their `#[test]` attributes, comments, inputs, and assertions unchanged.
2. `src/ui/shortcuts/tests.rs`: cut the block, leaving
   `ctrl_shift_1_needs_exactly_control_and_shift`, `message_for_maps_ctrl_r_to_reverse_the_list`,
   and every other test and helper in place; remove nothing else from the file.
3. `src/ui/shortcuts/tests.rs`: insert `mod jump_file_and_alt_panels_tests;` between
   `mod digit_keys_tests;` and `mod panel_shortcuts_tests;`, keeping the one-per-line alphabetical
   declarations.
4. `docs/invariants.md`: retarget the three Pinned-by bullets that cite
   `src/ui/shortcuts/tests.rs` for these tests to cite
   `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`. No guarantee wording changes, and
   nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
   comparison do not apply.

**Acceptance criteria.**

- `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs` defines exactly the four tests above
  with their `#[test]` attributes, comments, inputs, and assertions unchanged, in source order;
  `src/ui/shortcuts/tests.rs` defines none of them, still defines `key_pressed`, `digit_pressed`,
  `assert_letter_bindings`, and the existing sibling `mod` declarations, and its diff removes
  nothing beyond the moved block.
- Test discovery lists each moved test once under
  `ui::shortcuts::tests::jump_file_and_alt_panels_tests` with its original leaf name;
  `make test-one TEST=jump_file_and_alt_panels_tests` runs them and passes, and a test that stays
  still runs and passes under `make test-one TEST=message_for_maps_ctrl_r_to_reverse_the_list`.
- Every `Pinned by` bullet for a moved test cites
  `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`, and no remaining bullet cites
  `src/ui/shortcuts/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/shortcuts/` for each of the four test names and for
`jump_file_and_alt_panels`: no Planned or pending entry moves these tests, and no such module
exists. The landed `digit_keys_tests`, `panel_shortcuts_tests`, and `saved_keymap_tests` splits
took other blocks; the `panel_shortcuts_tests` plan ends immediately before
`message_for_jump_file_maps_up_and_down_and_falls_back` and left that test and the Alt chords in
place. The pending `response_handling` plan edits `src/apple_music/rest/tests/transport.rs`, and
the pending display/window feature change edits `src/settings/tests.rs`; neither edits
`src/ui/shortcuts/`. Out of scope: production code, the tests that stay, and every other
`src/ui/shortcuts/tests.rs` subject.

**Size.** About 142 lines of tests moved verbatim, one module doc, one `mod` declaration, and
three path retargets in `docs/invariants.md` — no production code, no test logic, and no fixture
change.

### Move the BMP header and palette validation tests out of `src/skin/tests.rs` into a focused `bmp_validation.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/skin/tests.rs` still mixes pack loading, bounded loads, path canonicalization, pack
caps, color-table parsing, and BMP decoding with the helpers that build packs. One contiguous run
of fifteen tests pins a single subject: what the decoder accepts and refuses in a `main.bmp` or
other image entry — depth, compression, dimensions and their cap, header and pixel-store
lengths, the `BM` signature, palette overlap and extent, an 8-bit index past the palette, and a
declared palette count over 256 or zero (meaning the full 256). Move that run verbatim into a new
sibling `src/skin/tests/bmp_validation.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` attribute
above `rejects_an_unsupported_bmp_depth_naming_the_entry`, immediately after the closing brace of
`rejects_a_pack_without_main_bmp`, and ends at the closing brace of
`an_8bit_palette_with_a_zero_color_count_defaults_to_256`, immediately before the `#[test]` above
`rejects_a_pack_over_the_entry_cap`. In source order the fifteen tests are
`rejects_an_unsupported_bmp_depth_naming_the_entry`,
`rejects_a_compressed_bmp_naming_the_entry`, `rejects_a_bmp_whose_width_is_not_positive`,
`rejects_a_bmp_wider_than_the_dimension_cap`,
`rejects_a_bottom_up_bmp_taller_than_the_dimension_cap`,
`accepts_bmp_dimensions_at_the_dimension_cap`,
`rejects_a_bmp_entry_shorter_than_its_file_header`,
`rejects_a_bmp_missing_its_bm_signature`,
`rejects_a_bmp_with_an_info_header_shorter_than_40_bytes`,
`rejects_a_bmp_whose_pixel_data_is_truncated`,
`rejects_a_palette_that_overlaps_its_pixel_data`,
`rejects_a_palette_that_extends_past_its_entry`,
`rejects_an_8bit_pixel_index_outside_its_palette`,
`rejects_a_palette_declaring_more_than_256_colors`, and
`an_8bit_palette_with_a_zero_color_count_defaults_to_256`. The explanatory comments directly
above individual tests (`biClrUsed` zero, the dimension-bound rationale, the 8-bit ceiling) travel
with their tests. The block reads only `Skin`, `FACE`, `GLYPH`, `MAX_DIMENSION`, `zip_of`,
`bmp_file`, `bmp_8`, `bmp_24`, and `bmp_32`, all defined in `src/skin/tests.rs`; the new child
reaches them through `use super::*;`, as the sibling test modules elsewhere do. The pack-level
`rejects_bytes_that_are_not_a_zip`, `rejects_a_pack_without_main_bmp`, and the three pack-cap
tests stay in the parent.

No `docs/invariants.md` retarget is needed: a grep of that file for the moved test names and the
BMP field names shows only the generic "BMP decode" prose in the Skin packs guarantee and the
`Pinned by` bullets for pack reading, path, and bounded-load tests, all of which stay. No
player-visible behavior changes, so `docs/usage.md` and the screenshot comparison do not apply.

**Approach and files.**

1. Create `src/skin/tests/bmp_validation.rs`: a `//!` doc naming the subject (BMP header,
dimension, pixel-store, and palette validation), then `use super::*;`, then the fifteen cut tests
in source order with their preceding comments, `#[test]` attributes, inputs, and assertions
unchanged.
2. `src/skin/tests.rs`: cut the block, leaving every other test, `zip_of`, `zip_of_names`,
`bmp_file`, `bmp_8`, `bmp_24`, `bmp_32`, the `FACE`/`OTHER`/`GLYPH` constants, and the
`temp_path` import in place; remove nothing else from the file.
3. `src/skin/tests.rs`: register `mod bmp_validation;` after the `use` lines and before the first
constant.

**Acceptance criteria.**

- `src/skin/tests/bmp_validation.rs` defines exactly the fifteen tests above, in source order,
with their preceding comments, `#[test]` attributes, inputs, and assertions unchanged;
`src/skin/tests.rs` defines none of them and still defines the other tests plus every helper and
constant named above.
- Test discovery lists each moved test once under `skin::tests::bmp_validation` with its original
leaf name, and `make test-one TEST=bmp_validation` runs them and passes.
- The staying tests that share the moved block's fixtures still pass, including
`make test-one TEST=loads_a_pack_with_bmp_images_and_color_tables` (it builds packs with
`bmp_8`/`bmp_24`/`zip_of`) and `make test-one TEST=rejects_a_pack_over_the_entry_cap`.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md`, the other test
modules, test logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/skin/` for each moved test name and for `bmp_validation`: no
Planned or Done entry moves these tests, and no such module exists. The pending `support-scroll`,
`response_handling`, and `jump-file` changes edit `src/ui/tests/support.rs`,
`src/apple_music/rest/tests/transport.rs`, and `src/ui/shortcuts/tests.rs`; none edits
`src/skin/tests.rs`. Out of scope: production code, the tests that stay, and every other
`src/skin/tests.rs` subject.

**Size.** About 225 lines of tests moved verbatim, one module doc and declaration — no production
code, no test logic, and no fixture change.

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
