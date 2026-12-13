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

### Move the per-flag argument-refusal usage texts out of `src/cli/tests.rs` into a focused `flag_argument_text.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests.rs` (1,033 lines) still mixes the player-launch, version, and help tests
and the per-flag parse tests with one shared subject scattered between them: the two-line usage
text each remote flag returns when its value is missing or refused, and the escaping and line
count of that text. Twenty-four tests pin that subject. Move them verbatim into a new sibling
`src/cli/tests/flag_argument_text.rs`, beside `add_to_list_commands.rs`, `eq_arguments.rs`,
`extra_arguments.rs`, and `remote_flags.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The file holds 25 test functions whose names contain
`argument_text`; the twenty-four named below pin a flag's own refusal text. They are not
contiguous: each sits directly after the parse test for the same flag, with `#[test]` immediately
above and no comment of its own (checked by walking back from each `fn` line to the previous
non-blank line). In source order the block to move is
`sort_argument_text_names_the_flag_rule_and_the_typed_value`,
`rename_preset_argument_text_names_the_rule_and_the_typed_value`,
`eq_preset_argument_text_names_the_rule_and_the_typed_value`,
`delete_preset_argument_text_names_the_rule_and_the_typed_value`,
`play_list_argument_text_names_the_rule_and_the_typed_value`,
`rename_list_argument_text_names_the_rule_and_the_typed_value`,
`open_list_argument_text_names_the_rule_and_the_typed_value`,
`save_list_as_argument_text_names_the_rule_and_the_typed_value`,
`save_preset_as_argument_text_names_the_rule_and_the_typed_value`,
`set_note_argument_text_names_the_rule_and_the_typed_value`,
`set_title_format_argument_text_names_the_rule_and_the_typed_value`,
`set_output_device_argument_text_names_the_rule_and_the_typed_value`,
`set_skin_argument_text_names_the_rule_and_the_typed_value`,
`search_argument_text_names_the_flag_and_the_typed_value`,
`view_argument_text_names_the_rule_and_the_typed_value`,
`play_url_argument_text_names_the_rule_and_the_typed_value`,
`bookmark_argument_text_names_the_rule_and_the_typed_value`,
`delete_bookmark_argument_text_names_the_rule_and_the_typed_value`,
`volume_argument_text_names_the_rule_and_the_typed_value`,
`balance_argument_text_names_the_rule_and_the_typed_value`,
`seek_argument_text_names_the_rule_and_the_typed_value`,
`select_row_argument_text_names_the_rule_and_the_typed_value`,
`fade_out_argument_text_names_the_rule_and_the_typed_value`, and
`visualizer_argument_text_names_the_rule_and_the_typed_value`.

Each moved test calls only `run` or its own `*_argument_text` function. The `run` helper stays in
`src/cli/tests.rs`; the text functions live in `src/cli/errors.rs` and are already reachable there
through the parent's imports, as the existing sibling modules reach them with `use super::*;`.
The tests that stay between the moved ones — every `*_takes_*` parse test, plus
`set_skin_pack_text_names_the_typed_path_and_the_reason` (a runtime failure text, not an argument
refusal), `extra_argument_text_names_the_extra_argument_and_the_flag` (a trailing token, not a
missing or refused value), and the `unrecognized_text_*` and help-text tests — are out of scope.

`docs/invariants.md`'s Remote control `**Pinned by.**` list names thirteen of the moved tests with
(in `src/cli/tests.rs`): `balance_argument_text_…`, `seek_argument_text_…`,
`set_title_format_argument_text_…`, `set_output_device_argument_text_…`, `view_argument_text_…`,
`visualizer_argument_text_…`, `play_url_argument_text_…`, `bookmark_argument_text_…`,
`open_list_argument_text_…`, `play_list_argument_text_…`, `rename_list_argument_text_…`,
`search_argument_text_…`, and `set_skin_argument_text_…`. The other eleven have no bullet
(grepped). No guarantee prose names a moved test. `docs/usage.md` quotes no usage line for a moved
test: its only `needs a` refusal line is `--eq-band`'s, whose tests already live in
`eq_arguments.rs`.

**Approach and files.**

1. Create `src/cli/tests/flag_argument_text.rs`: a `//!` doc naming the subject (the two-line usage
text each flag returns when its value is missing or refused), then `use super::*;`, then the
twenty-four tests in source order with their `#[test]` attributes, inputs, and assertions
unchanged.
2. `src/cli/tests.rs`: cut each of the twenty-four `#[test]` items, leaving one blank line between
the tests that surrounded it; keep every other test, `run`, and the module list's existing
declarations otherwise untouched.
3. `src/cli/tests.rs`: register `mod flag_argument_text;` between `mod extra_arguments;` and
`mod remote_flags;`.
4. `docs/invariants.md`: retarget those thirteen bullets from (in `src/cli/tests.rs`) to
(in `src/cli/tests/flag_argument_text.rs`); change nothing else in the file.

**Acceptance criteria.**

- `src/cli/tests/flag_argument_text.rs` defines exactly the twenty-four tests above, in source
order, with their `#[test]` attributes, inputs, and assertions unchanged; `src/cli/tests.rs`
defines none of them and still defines `run`, every staying `*_takes_*` test, and the staying text
and help tests named above.
- Test discovery lists each moved test once under `cli::tests::flag_argument_text` with its
original leaf name, and `make test-one TEST=flag_argument_text` runs them and passes.
- The staying tests still pass, including
`make test-one TEST=set_skin_pack_text_names_the_typed_path_and_the_reason` and
`make test-one TEST=add_to_list_commands` (a sibling module that calls the same `*_argument_text`
functions).
- Every `Pinned by` bullet naming a moved test cites
`src/cli/tests/flag_argument_text.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines`
passes; the thirteen bullets' other text is unchanged.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic, and
screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `flag_argument_text` and each of the twenty-four names: no Planned or
Done entry moves these tests, no such module exists, and the queued `jump_file_and_alt_panels`,
`bmp_validation`, and `sort_back_restore` plans edit `src/ui/shortcuts/tests.rs`,
`src/skin/tests.rs`, and `src/ui/tests/sort_tests.rs` instead. The landed `eq_arguments` and
`add_to_list_commands` splits moved only their own commands' parse and text tests; the
`extra_arguments` split moved the trailing-token test. The twenty-four above are what stayed.
Out of scope: production code, every staying test, and the `unrecognized_text_*` and help tests.

**Size.** About 280 lines of tests moved verbatim, one module doc and declaration, and thirteen
documentation retargets — no production code, no test logic, and no fixture change.

## Done
