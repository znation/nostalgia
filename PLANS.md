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

### Split the valued remote extra-argument cases out of `src/cli/tests/extra_arguments.rs` into a focused `extra_arguments_valued.rs` test (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests/extra_arguments.rs` is one 707-line `#[test]` holding exactly 100
`assert_eq!` blocks, each pinning that a trailing token after a remote flag is `CliAction::ExtraArgument`
and not `Unrecognized`. The 100 flags divide by the parser's own shape: 69 are valueless flags whose
top-level match arm reaches `extra_or` immediately, and 31 are flags whose arm returns a dedicated
value parser that reads its own argument first and then applies `extra_or`. Move the 31 valued cases
into a new sibling module so one test pins each parse path, leaving the 69 valueless cases in place.
No production code and no assertion changes.

**Ground truth verified this run.** The file holds one `#[test]`,
`an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, above it only a `//!` doc and
`use super::*;`; inside it are 100 `assert_eq!` blocks with no comment, `let`, helper, or loop, each
`run(&[…])` against a `CliAction::ExtraArgument { flag, extra }` literal. `src/cli/parse.rs`'s
top-level match handles the 69 valueless flags and ends in `extra_or`, while the 31 valued flags
leave the match through a builder (`--rename-preset`, `--eq-preset`, `--volume`, `--seek`,
`--select-row`, `--fade-out`, `--play-url`, `--bookmark`, `--open-list`, `--play-list`,
`--rename-list`, `--delete-preset`, the seven `--add-*-to-list` flags, `--search`,
`--catalog-search`, `--visualizer`, `--view`, `--balance`, `--save-list-as`, `--save-preset-as`,
`--set-note`, `--set-title-format`, `--set-output-device`, `--set-skin`, and `--delete-bookmark`)
that consumes one value and then calls `extra_or`. In source order those 31 cases are:
`--rename-preset`, `--volume`, `--seek`, `--select-row`, `--fade-out`, `--play-url`, `--bookmark`,
`--open-list`, `--play-list`, `--rename-list`, `--delete-preset`, `--eq-preset`, `--add-to-list`,
`--add-current-to-list`, `--add-all-to-list`, `--add-album-to-list`, `--add-artist-to-list`,
`--add-list-to-list`, `--add-group-to-list`, `--search`, `--catalog-search`, `--visualizer`,
`--view`, `--balance`, `--save-list-as`, `--save-preset-as`, `--set-note`,
`--set-title-format`, `--set-output-device`, `--set-skin`, `--delete-bookmark`. The other 69
in source order are: `--playlist-window-shade`, `--visualization-fullscreen`,
`--visualization-windowed`, `--eq-processing`, `--eq-auto`, `--reverse-browse`,
`--randomize-browse`, the four `--move-row-*` flags, the four `--move-list-*` flags,
`--delete-list`, `--move-selection-up`, `--move-selection-down`, `--open-selected`,
`--open-browse-context`, `--scroll-top`, `--scroll-bottom`, `--scroll-page-up`,
`--scroll-page-down`, `--volume-up`, `--volume-down`, `--balance-left`, `--balance-right`,
`--next`, `--seek-back`, `--seek-forward`, `--back-10`, `--back`, `--clear-search`,
`--reload-library`, `--repeat`, `--fade-stop`, `--first-track`, `--last-track`, `--equalizer`,
`--library`, `--options`, `--sort-menu`, `--save-list`, `--save-preset`, `--clear-note`,
`--clear-title-format`, `--clear-output-device`, `--clear-skin`, `--remove-selected`,
`--play-album`, `--play-artist`, `--play-group`, `--play-next`, `--remove-all`,
`--remove-duplicates`, `--crop`, `--file-info`, `--preferences`, `--jump-time`, `--jump-file`,
`--about`, `--bookmarks`, `--clear-bookmarks`, `--stop-after-current`, `--time-display`,
`--autoscroll`, `--quit`, and `--dismiss`. `docs/invariants.md` names this file and no test in
it (grepped); its only cli extra-argument pin is `a_second_argument_is_extra_not_unrecognized`
(in `src/cli/tests.rs`), which stays.

**Approach and files.**

1. Create `src/cli/tests/extra_arguments_valued.rs`: a `//!` doc naming the subject (a trailing
token after a value-taking remote flag, after the flag's own argument is read, is an extra
argument), then `use super::*;`, then a new `#[test]`
`an_extra_argument_after_a_valued_remote_flag_is_extra` holding the 31 blocks above in source
order, with each `run(&[…])` input and `CliAction::ExtraArgument` expectation unchanged.
2. `src/cli/tests/extra_arguments.rs`: cut those 31 blocks, keep the 69 valueless blocks in source
order with one blank line between neighbours, and rename the test to
`an_extra_argument_after_a_valueless_remote_flag_is_extra`; keep the `//!` doc (correct its
subject if it still claims every remote flag) and `use super::*;`.
3. `src/cli/tests.rs`: register `mod extra_arguments_valued;` immediately after
`mod extra_arguments;` and before `mod flag_argument_text;`, keeping the one-per-line
alphabetical list.
4. Nothing else: no `docs/invariants.md`, `docs/usage.md`, screenshot, production, or other test
test-module change.

**Files touched.** `src/cli/tests/extra_arguments.rs`,
`src/cli/tests/extra_arguments_valued.rs`, `src/cli/tests.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/cli/tests/extra_arguments_valued.rs` defines one test holding exactly the 31 valued
assertions in source order; `src/cli/tests/extra_arguments.rs` defines one test holding exactly
the 69 valueless assertions and none of the valued flags; together they hold every one of the
original 100 blocks once, with unchanged inputs and expected `flag`/`extra` values and no added
or dropped case.
- Test discovery lists each test once under `cli::tests::extra_arguments_valued` and
`cli::tests::extra_arguments`; `make test-one TEST=extra_arguments_valued` and
`make test-one TEST=extra_arguments` each run and pass.
- Behavior is unchanged: `run(&["--rename-preset", "Fuzz Supreme", "extra"])`,
`run(&["--volume", "50", "60"])`, and
`run(&["--delete-bookmark", "https://radio.example/live", "extra"])` each yield
`ExtraArgument` naming that flag and the trailing token, as do
`run(&["--playlist-window-shade", "extra"])` and `run(&["--dismiss", "now"])`, and every
other listed flag still yields `ExtraArgument` rather than `Unrecognized`.
- `make check` exits 0; production code, `docs/`, screenshots, and the other `src/cli/tests/`
modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/cli/` for `extra_arguments_valued`, `extra_arguments`, and the
test name: no Planned or pending entry splits this test, and no such module exists. The entry
that created `extra_arguments.rs` moved the whole test verbatim and listed "splitting the test
into per-flag tests" as out of scope, so this split is the deferred restructure, not a repeated
move. The pending favorite-artists plan edits `src/apple_music/` and the pending capture plan
edits `src/ui/tests/support.rs`; neither touches `src/cli/`. Out of scope: production parse
code, the other `src/cli/tests.rs` tests and `run` helper, and every case not in the two lists
above.

**Size.** About 220 lines of assertions moved to the new module and the remaining 480 left in
place, one test split into two, one renamed test, one module doc, and one declaration — no
production code and no assertion change.

### Move the album and whole-library REST browse tests out of `src/apple_music/tests/browse_rest.rs` into a focused `browse_rest_albums.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_rest.rs` (572 lines, 25 `#[tokio::test]` functions) still
mixes two subjects: the signed-in album queries with the whole-library reads and cache they share,
and the playlist, song, and transport/fallback tests. Move the album and whole-library subject
verbatim into a new sibling module `src/apple_music/tests/browse_rest_albums.rs`, leaving the rest
of the file in place. No production code and no test-body changes.

**Ground truth verified this run.** The twelve tests moving, in source order, are
`get_all_albums_reuses_the_artists_loads_whole_library_read`,
`get_albums_by_artist_uses_the_rest_library_when_signed_in`,
`get_albums_by_artist_fails_when_the_albums_request_fails`,
`get_albums_by_artist_fails_when_the_album_durations_request_fails`,
`storing_a_new_session_drops_the_previous_whole_library_cache`,
`get_all_albums_uses_the_rest_library_when_signed_in`,
`get_all_albums_fails_when_the_album_durations_request_fails`,
`get_all_albums_fails_when_the_albums_request_fails`,
`get_all_albums_leaves_an_album_without_matching_songs_at_zero_duration`,
`get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list`,
`get_all_albums_skips_the_songs_request_for_an_empty_album_list`, and
`get_recently_added_albums_skips_the_songs_request_for_an_empty_album_list`. They are exactly the
tests `docs/invariants.md` pins for the `## Browse album running times` and `## Whole-library
reads` guarantees, which is why they move together: the album loads and the whole-library cache
they share are one subject. They are interleaved with the staying tests in six separate runs, so
cut each test's doc comment through its closing brace as its own block, in the order listed, not a
contiguous range.

The thirteen tests staying are `get_playlists_uses_the_rest_library_when_signed_in`,
`get_playlists_fails_when_the_playlists_request_fails`,
`get_songs_from_playlist_uses_the_rest_library_when_signed_in`,
`get_songs_from_playlist_fails_when_the_tracks_request_fails`,
`get_songs_from_album_uses_the_rest_library_when_signed_in`,
`get_songs_from_album_fails_when_the_tracks_request_fails`,
`get_songs_by_artist_concatenates_each_albums_tracks_in_album_order`,
`get_songs_by_artist_fails_when_an_albums_tracks_request_fails`,
`get_all_songs_uses_the_rest_library_when_signed_in`,
`get_all_songs_fails_when_the_songs_request_fails`,
`a_transport_error_propagates_from_a_signed_in_browse_query`,
`a_signed_out_service_ignores_the_transport_and_returns_sample_data`, and
`a_signed_in_service_rejects_bad_input_without_sending_a_request`.

Every moved test reaches `StubTransport`, `signed_in_service`, `assert_single_call`,
`rest_song`, `rest_song_data`, and `EMPTY_DATA_BODY` through the parent `tests/mod.rs`'s
`use super::*;` (each helper is defined there or re-exported from `crate::test_support`), so the
new file needs only `use super::*;` and no helper moves. Each moved name appears as an `async fn`
only in `browse_rest.rs` and in no other source file (grepped), and no `docs/invariants.md` bullet
names a staying test (grepped each name: zero hits).

**Approach and files.**

1. Create `src/apple_music/tests/browse_rest_albums.rs`: a `//!` doc naming the subject (the
   signed-in album queries and the whole-library reads and cache they share), then `use super::*;`,
   then the twelve blocks in source order with their doc comments, signatures, and bodies
   unchanged.
2. `src/apple_music/tests/browse_rest.rs`: cut those twelve blocks, leaving the other thirteen
   tests, the `use super::*;`, and their comments untouched. Its diff removes nothing beyond the
   moved blocks.
3. `src/apple_music/tests/mod.rs`: add `mod browse_rest_albums;` after `mod browse_rest;` and
   before `mod browse_rest_empty_library;`, keeping the one-declaration-per-line group.
4. `docs/invariants.md`: retarget the twelve `Pinned by` bullets that name a moved test from
   `src/apple_music/tests/browse_rest.rs` to `src/apple_music/tests/browse_rest_albums.rs`. No
   other invariant text changes: after this edit the old path has no remaining mention in `src/`
   or `docs/` (verified by `git grep -F 'src/apple_music/tests/browse_rest.rs' -- src docs` before
   the change: exactly the twelve bullets), so the staged-tree moved-source check has nothing
   stale to flag.

No production code, `docs/usage.md`, screenshots, or other test modules change.

**Files touched.** `src/apple_music/tests/browse_rest.rs`,
`src/apple_music/tests/browse_rest_albums.rs`, `src/apple_music/tests/mod.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/tests/browse_rest_albums.rs` defines exactly the twelve tests listed above,
  each with its doc comment, signature, and body unchanged.
- `src/apple_music/tests/browse_rest.rs` defines none of the twelve and still defines all thirteen
  staying tests, unchanged; its diff removes only the twelve blocks.
- `git grep -F 'src/apple_music/tests/browse_rest.rs' -- src docs` returns no hit, and the twelve
  moved `Pinned by` bullets name `src/apple_music/tests/browse_rest_albums.rs`.
- `make check` exits 0, and `make test-one TEST=browse_rest_albums` and `make test-one
  TEST=browse_rest` each run their tests and pass; discovery lists the moved leaf names under
  `apple_music::tests::browse_rest_albums`.
- Production code, `docs/usage.md`, screenshots, the parent `tests/mod.rs` helpers, and every
  other test module are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`browse_rest_albums`, the twelve names, and this subject: no Planned, pending, or finished entry
moves these album and whole-library tests. The earlier `browse_rest` splits took the favorite
artists, empty library, search, recently added/played, playlist writes, and song resolution
subjects, none of which overlaps. The pending capture plan edits `src/ui/tests/support*` and the
pending extra-arguments plan edits `src/cli/tests/extra_arguments.rs`, so neither edits
`src/apple_music/`. Out of scope: the playlist, playlist-song, album-song, artist-song, all-songs,
and transport/fallback tests, which stay in `browse_rest.rs`.

**Size.** About 300 lines of test code and comments moved verbatim, one module doc, one `use`
line, one declaration, and twelve one-line doc retargets — no production code, no test logic, and
no helper change.

## Done
