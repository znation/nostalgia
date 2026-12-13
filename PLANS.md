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

### Move the opener reaping tests out of `src/music_kit_auth/tests/opener.rs` into a focused `reaper.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/music_kit_auth/tests/opener.rs` is a 321-line test module covering two subjects: the
reaper that waits on the spawned browser opener, and `spawn_opener` plus its `AUTH_TIMEOUT` value.
Move the reaping subject — the two shared helpers `assert_child_is_reaped` and `reap_exit_code` and
the eight reaping tests — into a new sibling `reaper.rs`, leaving the three spawn/timeout tests in
`opener.rs`. No production code and no assertion changes.

**Ground truth verified this run.** `src/music_kit_auth/tests/opener.rs` starts with
`use super::*;`, then `assert_child_is_reaped` (`#[cfg(target_os = "linux")]`), the reaping test
`reap_in_background_reaps_the_child`, `reap_exit_code` (`#[cfg(unix)]`), and the reaping tests
`a_nonzero_opener_exit_is_reported`, `a_successful_opener_exit_is_not_reported`,
`a_hung_opener_is_killed_and_reported`, `a_reaper_thread_spawn_failure_kills_the_opener_and_is_reported`,
`a_failed_reap_poll_kills_the_opener_and_reports_the_cause`,
`a_failed_opener_kill_is_reported_before_waiting_for_the_child`, and
`spawn_reaper_names_its_work_thread`, each with its preceding rationale comment and `#[cfg]`
attribute. The remaining tests are `auth_timeout_is_the_documented_five_minutes`,
`spawn_opener_names_the_missing_program_in_its_error`, and
`spawn_opener_runs_the_program_with_each_argument_intact`. `src/music_kit_auth/tests/mod.rs`
declares `mod opener;` between `mod http_request;` and `mod server;`, and no other test module
uses `assert_child_is_reaped` or `reap_exit_code` (grepped). `docs/invariants.md` names no test in
this file, and no file outside PLANS.md/BUGS.md record prose contains the full path
`src/music_kit_auth/tests/opener.rs` (grepped with `git grep -n -F`).

**Approach and files.**

1. Create `src/music_kit_auth/tests/reaper.rs`: `use super::*;`, then move
   `assert_child_is_reaped`, `reap_exit_code`, and the eight reaping tests above in source order,
   keeping each test's preceding comment, its `#[cfg]`/`#[test]` attributes, its body, and its
   assertions unchanged, with one blank line between items.
2. `src/music_kit_auth/tests/opener.rs`: keep `use super::*;` and the three spawn/timeout tests
   above with their comments and attributes unchanged; remove the two helpers and the eight
   reaping tests. Nothing else in the file changes.
3. `src/music_kit_auth/tests/mod.rs`: add `mod reaper;` immediately after `mod opener;` and before
   `mod server;`, keeping the one-per-line alphabetical list.
4. Nothing else: no production `src/music_kit_auth/` module, no `docs/invariants.md`, no
   `docs/usage.md`, no screenshot, and no other test module changes.

**Files touched.** `src/music_kit_auth/tests/opener.rs`,
`src/music_kit_auth/tests/reaper.rs`, `src/music_kit_auth/tests/mod.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/music_kit_auth/tests/reaper.rs` defines the eight reaping tests and the two helpers, and
  `src/music_kit_auth/tests/opener.rs` defines only the three spawn/timeout tests; every moved
  test keeps its `#[cfg]`/`#[test]` gating, rationale comment, body, and assertions exactly, with
  no test, helper, or assertion added or dropped.
- `make test-one TEST=reaper` lists and passes `reap_in_background_reaps_the_child`,
  `a_nonzero_opener_exit_is_reported`, `a_successful_opener_exit_is_not_reported`,
  `a_hung_opener_is_killed_and_reported`,
  `a_reaper_thread_spawn_failure_kills_the_opener_and_is_reported`,
  `a_failed_reap_poll_kills_the_opener_and_reports_the_cause`,
  `a_failed_opener_kill_is_reported_before_waiting_for_the_child`, and
  `spawn_reaper_names_its_work_thread`; `make test-one TEST=spawn_opener` lists and passes
  `spawn_opener_names_the_missing_program_in_its_error` and
  `spawn_opener_runs_the_program_with_each_argument_intact`; `make test-one TEST=auth_timeout`
  passes `auth_timeout_is_the_documented_five_minutes`.
- Behavior is unchanged: `a_nonzero_opener_exit_is_reported` still receives a report naming the
  opener and the exit status `3`, `a_hung_opener_is_killed_and_reported` still receives a report
  containing `did not exit` and leaves no `/proc` entry for the child, and
  `spawn_opener_names_the_missing_program_in_its_error` still names the missing program.
- `make check` exits 0; production code, `docs/`, screenshots, and the other
  `src/music_kit_auth/tests/` modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/music_kit_auth/` for `opener.rs`, `reaper`, and the moved test
names: no Planned or pending entry splits this module and no `reaper.rs` exists. The pending
album/whole-library plan edits `src/apple_music/tests/browse_rest.rs` and the waiting
`extra_arguments_valued` plan edits `src/cli/tests/`, so neither touches this file. Out of scope:
the production opener in `src/music_kit_auth/opener.rs`, moving `auth_timeout_is_the_documented_five_minutes`
to `authorize.rs`, and every other test module.

**Size.** About 260 lines (two helpers and eight tests) move to the new module, about 60 lines
remain in `opener.rs`, plus one module declaration — no production code and no assertion change.

## Done
