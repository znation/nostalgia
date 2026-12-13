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

### Move the tolerant text-parse and per-field round-trip tests out of `src/settings/tests.rs` into a focused `tolerant_parsing.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,032 lines) still mixes whole-snapshot round trips, apply-to
clamps, printed-snapshot and render-reuse tests with the per-line text parser. One contiguous run
of twelve tests pins a single subject: how tolerant `Settings::from_text` is of what a file (or a
hand edit) carries — a leading BOM, malformed and unknown lines, NaN numbers, missing or unusable
values for `shade`, `manual_advance`, and `eq_auto` — and how each of those lines round-trips back
through `to_text`. Move the run verbatim into a new sibling
`src/settings/tests/tolerant_parsing.rs`, beside `parse_reports.rs` and `line_breaks.rs`. No
production code and no test-body changes.

**Ground truth verified this run.** The run is contiguous. It starts at the `#[test]` attribute
above `from_text_ignores_a_leading_utf8_bom`, immediately after the closing brace of
`to_text_round_trips_every_field`, and ends at the closing brace of
`from_text_reads_the_last_band_and_trims_around_the_equals_sign`, immediately before the `#[test]`
above `apply_to_clamps_out_of_range_values_through_the_state_setters` (320 lines). In source order
the twelve tests are `from_text_ignores_a_leading_utf8_bom`,
`shade_round_trips_and_ignores_malformed_values`,
`manual_advance_round_trips_and_ignores_malformed_values`,
`eq_auto_round_trips_and_ignores_malformed_values`, `from_text_ignores_nan_numbers`,
`from_text_ignores_malformed_and_unknown_lines`,
`a_later_eq_preset_line_clears_or_keeps_an_earlier_one`,
`recently_played_line_round_trips_and_skips_the_malformed_values`,
`a_bloated_recently_played_line_keeps_only_the_newest_ids`,
`a_full_recently_played_list_the_player_wrote_survives_the_parse`,
`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, and
`from_text_reads_the_last_band_and_trims_around_the_equals_sign`. The run's only `fn` items are
those twelve tests: it defines no helper, fixture, constant, or macro. Its names — `Settings`,
`AppState`, `equalizer::PRESETS`, `equalizer::GAIN_MIN_DB`, `equalizer::GAIN_MAX_DB`,
`equalizer::BAND_COUNT`, and `text::RECENTLY_PLAYED_LIMIT` — all reach a child module through
`use super::*;`, exactly as `saved_lists.rs` and `line_breaks.rs` reach `Settings`, `text::`, and
`equalizer::`. `state_with_every_field_set` and the `saved_playlist` import stay in
`src/settings/tests.rs`; no moved test uses either (grepped).

Two standalone subject comments sit between `a_later_eq_preset_line_clears_or_keeps_an_earlier_one`
and `recently_played_line_round_trips_and_skips_the_malformed_values`: the `eq_custom_preset=`
comment describes the later custom-preset test, while the `recently_played=` comment sits directly
above its own test. Move the custom-curve comment to sit directly above
`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, text unchanged, and leave the
recently-played comment where it is relative to its test; test source order stays as it is now.

`docs/invariants.md` pins nine of the twelve to `src/settings/tests.rs`: three in `## Signed-out
Recently Played` (`recently_played_line_round_trips_and_skips_the_malformed_values`,
`a_bloated_recently_played_line_keeps_only_the_newest_ids`,
`a_full_recently_played_list_the_player_wrote_survives_the_parse`), five in `## Settings
persistence` (`shade_round_trips_and_ignores_malformed_values`,
`from_text_ignores_malformed_and_unknown_lines`, `from_text_ignores_nan_numbers`,
`eq_auto_round_trips_and_ignores_malformed_values`,
`manual_advance_round_trips_and_ignores_malformed_values`), and one in `## Save preset panel`
(`eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`).
`from_text_ignores_a_leading_utf8_bom`, `a_later_eq_preset_line_clears_or_keeps_an_earlier_one`,
and `from_text_reads_the_last_band_and_trims_around_the_equals_sign` have no pin (grepped). No
guarantee wording changes.

**Approach and files.**

1. Create `src/settings/tests/tolerant_parsing.rs`: a `//!` doc naming the subject (tolerant
   parsing of a file's text lines and their round trips), then `use super::*;`, then the twelve cut
   tests in source order with their `#[test]` attributes, comments, inputs, and assertions
   unchanged, the custom-curve comment repositioned above its test as described.
2. `src/settings/tests.rs`: cut the run, leaving `to_text_round_trips_every_field`,
   `apply_to_clamps_out_of_range_values_through_the_state_setters`, `state_with_every_field_set`,
   the `saved_playlist` import, and every other test and helper in place; remove nothing else.
3. `src/settings/tests.rs`: register `mod tolerant_parsing;` between `mod saved_lists;` and
   `mod window_state;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the nine Pinned-by bullets that cite `src/settings/tests.rs` for
   these tests to cite `src/settings/tests/tolerant_parsing.rs`. No guarantee wording changes, and
   nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
   comparison do not apply.

**Acceptance criteria.**

- `src/settings/tests/tolerant_parsing.rs` defines exactly the twelve tests above with their
  `#[test]` attributes, comments, inputs, and assertions unchanged, in source order;
  `src/settings/tests.rs` defines none of them, still defines the tests and helpers named above,
  and its diff removes nothing beyond the moved run.
- Test discovery lists each moved test once under `settings::tests::tolerant_parsing` with its
  original leaf name; `make test-one TEST=tolerant_parsing` runs them and passes, and a test that
  stays still runs and passes under `make test-one TEST=to_text_round_trips_every_field`.
- Every `Pinned by` bullet for a moved test cites
  `src/settings/tests/tolerant_parsing.rs`, and no remaining bullet cites
  `src/settings/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md` wording, the other
  test modules, test logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/` for each of the twelve test names and for
`tolerant_parsing`: no Planned or pending entry moves these tests, and no such module exists. The
landed settings splits took other groups — `display_and_window_fields`,
`resume_and_notes`, `bookmarks`, `saved_lists`, `line_breaks`, `window_state`, and
`parse_reports` — and each of the twelve still lives in `src/settings/tests.rs`. The pending
`jump_file_and_alt_panels`, `bmp_validation`, `sort_back_restore`, and flag-argument-text changes
edit `src/ui/shortcuts/tests.rs`, `src/skin/tests.rs`, `src/ui/tests/sort_tests.rs`, and
`src/cli/tests.rs`; none edits `src/settings/tests.rs`. Out of scope: production code, the tests
that stay, and every other `src/settings/tests.rs` subject.

**Size.** About 320 lines of tests and comments moved verbatim (one comment repositioned), one
module doc and declaration, and nine path retargets in `docs/invariants.md` — no production code,
no test logic, and no fixture change.

## Done
