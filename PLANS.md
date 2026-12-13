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

### Move the empty signed-in library tests out of `src/apple_music/tests/browse_rest.rs` into a focused `browse_rest_empty_library.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_rest.rs` (871 lines) still mixes the service's signed-in
browse queries: playlist reads, artist and album reads, failure propagation, session caching, and
the empty library. Seven adjacent tests pin one subject: a signed-in account whose library is
empty gets an ordinary empty result from each browse query, never the sample library, and never
an error. Move them verbatim into a new sibling
`src/apple_music/tests/browse_rest_empty_library.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the comment "A
signed-in account with an empty library is an ordinary empty result…" above
`get_favorite_artists_returns_no_artists_for_an_empty_signed_in_library`, immediately after the
closing brace of `get_all_albums_reuses_the_artists_loads_whole_library_read`, and ends at the
closing brace of `get_songs_from_playlist_returns_no_songs_for_an_empty_signed_in_result`,
immediately before the `#[tokio::test]` above
`get_albums_by_artist_uses_the_rest_library_when_signed_in`. In source order the seven tests are
`get_favorite_artists_returns_no_artists_for_an_empty_signed_in_library`,
`get_playlists_returns_no_playlists_for_an_empty_signed_in_library`,
`get_all_songs_returns_no_songs_for_an_empty_signed_in_library`,
`get_all_albums_returns_no_albums_for_an_empty_signed_in_library`,
`get_albums_by_artist_returns_no_albums_for_an_empty_signed_in_result`,
`get_songs_from_album_returns_no_songs_for_an_empty_signed_in_result`, and
`get_songs_from_playlist_returns_no_songs_for_an_empty_signed_in_result`. The block defines no
helper, fixture, or constant of its own; the file's only top-level import is `use super::*;`, and
every name the block uses (`StubTransport`, `EMPTY_DATA_BODY`, `signed_in_service`,
`assert_call_urls`, `assert_single_call`, `tokio`) resolves through it, with `signed_in_service`
defined in `src/apple_music/tests/mod.rs`. No `docs/invariants.md` bullet names any of the seven
tests (grepped), so no pin moves with them.

**Approach and files.**

1. Create `src/apple_music/tests/browse_rest_empty_library.rs`: a `//!` doc naming the subject
   (a signed-in account with an empty library gets an empty result from each browse query, never
   the sample fallback or an error), then `use super::*;`, then the seven cut tests in source
   order with their comments, attributes, inputs, and assertions unchanged.
2. `src/apple_music/tests/browse_rest.rs`: cut the block. Leave the signed-in playlist, artist,
   album, song, failure, and session-cache tests in place, including
   `get_all_albums_reuses_the_artists_loads_whole_library_read`,
   `get_albums_by_artist_uses_the_rest_library_when_signed_in`, and
   `storing_a_new_session_drops_the_previous_whole_library_cache`.
3. `src/apple_music/tests/mod.rs`: register `mod browse_rest_empty_library;` after
   `mod browse_rest;`, keeping the browse_rest group alphabetical ahead of
   `mod browse_rest_playlist_writes;`.

**Acceptance criteria.**

- `src/apple_music/tests/browse_rest_empty_library.rs` defines exactly the seven tests above with
  their comments, `#[tokio::test]` attributes, inputs, and assertions unchanged;
  `src/apple_music/tests/browse_rest.rs` defines none of them and its diff removes nothing
  beyond the moved block.
- Test discovery lists each moved test once under
  `apple_music::tests::browse_rest_empty_library` with its original leaf name;
  `make test-one TEST=browse_rest_empty_library` runs them and passes; the tests that stay still
  run and pass under `make test-one TEST=browse_rest`.
- `every_pinned_by_entry_names_a_test_its_file_defines` passes; since no pin names a moved test,
  its path citations stay as they are.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md`, the other test
  modules, test logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/apple_music/tests/` for each of the seven test names and for
`browse_rest_empty_library`: no Planned or Done entry moves these tests, and no such module
exists. The landed `browse_rest_search`, `browse_rest_playlist_writes`, and
`recently_added_and_played` splits took other subjects from `browse_rest.rs`. The pending
recently-played browse change edits `src/ui/tests/`, and the in-flight visualizer field-scaling
and window shade plans edit `src/ui/views/tests/` and `src/ui/tests/`; none edits
`src/apple_music/tests/`. Out of scope: production code, and the sample-fallback-on-failure and
empty-result-skips-songs tests that stay.

**Size.** About 145 lines of tests and comments moved verbatim, one module doc and declaration,
and no Pinned-by retargets — no production code, no test logic, and no fixture change.

### Move the EQ argument parsing tests out of `src/cli/tests.rs` into a focused `eq_arguments.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests.rs` (1,184 lines) still mixes the command dispatcher's generic
behaviour, the volume/balance/seek/select-row/fade-out value flags, the lists and presets
commands, the view and sort flags, the title, skin, and device rows, and the help texts. Five
adjacent tests pin one subject: how `--eq-preamp`, `--eq-band`, and `--eq-bands` parse their
values, refuse an out-of-range or malformed one, reject a trailing extra, and word their
refusal text. Move them verbatim into a new sibling `src/cli/tests/eq_arguments.rs`. No
production code and no test-body changes; the balance test before them and the seek test after
them stay where they are.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]`
attribute above `eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve`,
immediately after the closing brace of `balance_takes_a_whole_number_from_zero_to_one_hundred`,
and ends at the closing brace of
`eq_argument_texts_name_the_flag_and_the_range_in_two_lines`, immediately before the `#[test]`
above `seek_takes_a_non_negative_whole_number_of_seconds`. In source order the five tests are
`eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve`,
`eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels`,
`eq_bands_flag_takes_one_whole_db_value`,
`eq_bands_argument_text_names_the_rule_and_the_typed_value`, and
`eq_argument_texts_name_the_flag_and_the_range_in_two_lines`. The block defines no helper,
fixture, or constant of its own; the file's only test-local helper is `run`, defined above the
block, and the tests otherwise use `CliAction`, `Command`, `EqBandProblem`,
`eq_preamp_argument_text`, `eq_band_argument_text`, and `eq_bands_argument_text`, all of which
reach a sibling through `use super::*;` exactly as `add_to_list_commands.rs` and the other
sibling modules do. `docs/invariants.md` under `## Command line` pins three of the five —
`eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve`,
`eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels`, and
`eq_argument_texts_name_the_flag_and_the_range_in_two_lines` — with `(in
`src/cli/tests.rs`)` bullets; `eq_bands_flag_takes_one_whole_db_value` and
`eq_bands_argument_text_names_the_rule_and_the_typed_value` have no bullet. The guarantee prose
names the parser and refusal text, not this file.

**Approach and files.**

1. Create `src/cli/tests/eq_arguments.rs`: a `//!` doc naming the subject (the equalizer
   preamp, band, and all-bands flags' accepted values, refusals, extra-argument rejection, and
   refusal text), then `use super::*;`, then the five cut tests in source order with their
   comments, `#[test]` attributes, inputs, and assertions unchanged.
2. `src/cli/tests.rs`: cut the block, leaving `balance_takes_a_whole_number_from_zero_to_one_hundred`,
   `seek_takes_a_non_negative_whole_number_of_seconds`, and every other test in place. No other
   change to the file.
3. `src/cli/tests.rs`: register `mod eq_arguments;` between `mod add_to_list_commands;` and
   `mod extra_arguments;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: in the `## Command line` section, retarget the three Pinned-by bullets
   that cite `src/cli/tests.rs` for these tests to `src/cli/tests/eq_arguments.rs`. No guarantee
   wording changes, and nothing visible to the player changes, so `docs/usage.md` and the
   `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/cli/tests/eq_arguments.rs` defines exactly the five tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged, in source order;
  `src/cli/tests.rs` defines none of them and still defines
  `balance_takes_a_whole_number_from_zero_to_one_hundred`,
  `seek_takes_a_non_negative_whole_number_of_seconds`, its `run` helper, and the existing
  `mod add_to_list_commands;`, `mod extra_arguments;`, and `mod remote_flags;` declarations,
  and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `cli::tests::eq_arguments` with its original
  leaf name; `make test-one TEST=eq_arguments` runs them and passes, and the tests that stay
  still run and pass under `make test-one TEST=seek_takes_a_non_negative_whole_number_of_seconds`.
- Every `Pinned by` bullet for a moved test cites `src/cli/tests/eq_arguments.rs`, and no
  remaining bullet cites `src/cli/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production parsing code, `docs/usage.md`, the other test modules, test
  logic, fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/cli/` for `eq_arguments` and each of the five test names: no
Planned, pending, or Done entry moves these tests, and no such module exists. The landed
`add_to_list_commands`, `extra_arguments`, and `remote_flags` splits moved different blocks of
`src/cli/tests.rs`. The pending `playlist_visualization_shade_tests` branch edits
`src/ui/tests/` and the playlist/visualization sections of `docs/invariants.md`, and the pending
`browse_rest_empty_library` plan edits `src/apple_music/tests/`; neither edits
`src/cli/tests.rs` or the `## Command line` section. Out of scope: production parsing code, the
balance and seek tests that stay, and the other command-line test subjects.

**Size.** About 150 lines of tests and comments moved verbatim, one module doc and declaration,
and three Pinned-by path retargets — no production code, no test logic, and no fixture change.

## Done
