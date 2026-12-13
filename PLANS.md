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

### Move the last-played-URL tests out of `src/ui/tests/play_url_tests.rs` into a focused `play_url_last_played_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/play_url_tests.rs` (786 lines) covers the OPTIONS `Play URL...` row and the
panel's submit path. One subject sits at its tail: the last-played URL a successful submit records
and a reopened panel seeds its box with — seeded on open, recorded on success, and left alone by a
refusal, a stale session, or a superseded play. Move that contiguous block verbatim into a new
sibling `src/ui/tests/play_url_last_played_tests.rs`, leaving the panel, submit, settle, readout,
and remote-URL tests behind. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous at the file's tail: it starts at the
comment `// Opening the panel seeds the box with the last URL a successful play` above
`opening_the_play_url_panel_seeds_the_last_played_url`, immediately after the closing brace of
`a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`, and runs through the
closing brace of `a_url_superseded_by_a_newer_play_records_nothing`, the file's last item. In source
order it holds five tests: `opening_the_play_url_panel_seeds_the_last_played_url`,
`a_successful_submit_records_the_last_played_url`,
`a_failed_submit_keeps_the_previous_last_played_url`,
`a_stale_success_does_not_record_the_last_played_url`, and
`a_url_superseded_by_a_newer_play_records_nothing`. The block holds no `use`, `const`, `static`,
`macro_rules!`, or helper of its own; it keeps the comments and `#[test]` attributes above each
test. Four of the five call the file's local helper `player_with_play_url_open` (only
`opening_the_play_url_panel_seeds_the_last_played_url` uses `test_player` instead), and that helper
stays in `play_url_tests.rs` because the remaining tests use it too. Every other name the block
uses — `test_player`, `update`, `Message`, `task_output`, `futures`, and `RequestGeneration` —
arrives through `use super::*;` from `src/ui/tests/mod.rs`; `Ordering` is a file-scope import in
`play_url_tests.rs`, used by `a_stale_success_does_not_record_the_last_played_url`.
`docs/invariants.md` names the five in the Play URL section's Pinned-by list and names
`a_url_superseded_by_a_newer_play_records_nothing` again in that section's guarantee prose; no
other section cites them (grepped).

**Approach and files.**

1. `src/ui/tests/play_url_tests.rs`: cut the block from the comment above
   `opening_the_play_url_panel_seeds_the_last_played_url` through EOF, plus the blank line before
   that comment. Change the local helper's signature from `fn player_with_play_url_open` to
   `pub(super) fn player_with_play_url_open` so the sibling module can import it; keep its body and
the file's `//!` doc unchanged.
2. Create `src/ui/tests/play_url_last_played_tests.rs`: a `//!` doc naming the subject (the
   last-played URL recorded by a successful submit and seeded into a reopened panel, including the
   refusal, stale-session, and superseded-play cases), then `use std::sync::atomic::Ordering;`,
   `use super::*;`, `use super::play_url_tests::player_with_play_url_open;`, then the five tests
   with their comments, attributes, and bodies unchanged.
3. `src/ui/tests/mod.rs`: add `mod play_url_last_played_tests;` immediately before
   `mod play_url_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the five Pinned-by bullets above the moved tests and the one
   prose parenthetical naming `a_url_superseded_by_a_newer_play_records_nothing` from
   `src/ui/tests/play_url_tests.rs` to `src/ui/tests/play_url_last_played_tests.rs`. No guarantee
   wording changes.

**Files touched.** `src/ui/tests/play_url_tests.rs`, `src/ui/tests/play_url_last_played_tests.rs`,
`src/ui/tests/mod.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/play_url_last_played_tests.rs` defines exactly the five named tests in source order,
  with their comments, `#[test]` attributes, inputs, and assertions unchanged.
- `src/ui/tests/play_url_tests.rs` defines none of the five; its diff removes nothing beyond the
  moved block and changes only the helper's visibility; it still defines
  `player_with_play_url_open`, the OPTIONS-row and panel tests, the submit and readout tests, the
  settle/session tests, the remote-URL tests, and
  `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`.
- `src/ui/tests/mod.rs` declares `mod play_url_last_played_tests;` immediately before
  `mod play_url_tests;` and adds nothing else.
- `docs/invariants.md`'s diff changes exactly those six test-path references and no other text.
- `make check` exits 0; test discovery lists each moved test once under
  `ui::tests::play_url_last_played_tests` with its original leaf name; `make test-one
  TEST=play_url_last_played_tests` runs the five and passes; `make test-one TEST=play_url_tests`
  runs what remains and passes.
- Production code, `docs/usage.md`, the screenshots, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `play_url_last_played_tests`, `last_played_tests`, and each of the five
moved test names: no Planned entry and no Done entry moves these tests, and no such module exists.
The pending changes edit `src/settings/cache/` (the location split) and add a `file_store`
save-merge plan; neither edits `src/ui/tests/play_url_tests.rs` or `src/ui/tests/mod.rs`. Out of
scope: the panel-open tests, the submit and position-readout tests, the settle and session-epoch
tests, the remote-URL tests, `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song`,
and `last_play_url`'s production path.

**Size.** About 125 lines of tests and comments moved verbatim, one module doc, two `use` lines, one
visibility change, one `mod` declaration, and six path edits in `docs/invariants.md` — no production
code, no test logic, and no fixture change.

### Move the six favorite-artists REST browse tests out of `src/apple_music/tests/browse_rest.rs` into a focused `browse_rest_favorite_artists.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_rest.rs` (727 lines) mixes the signed-in whole-library
browse reads. One subject inside it is self-contained: the favorite-artists read — its
artists-then-albums requests, counting albums by each artist's display name, the empty-albums
and empty-artist paths, and either request failing the whole load. Six tests carry that subject,
scattered across four blocks. Move them verbatim into a new sibling module
`src/apple_music/tests/browse_rest_favorite_artists.rs`. No production code and no test-body
changes.

**Ground truth verified this run.** The four blocks, in source order:

- The first starts at the `#[tokio::test]` above
  `get_favorite_artists_uses_the_rest_library_when_signed_in`, immediately after the closing
  brace of `get_songs_from_playlist_fails_when_the_tracks_request_fails`, and ends at the
  closing brace of `get_favorite_artists_counts_albums_by_artist_name_from_the_rest_library`,
  immediately before the comment above `get_all_albums_reuses_the_artists_loads_whole_library_read`.
  It holds those two tests.
- The second starts at the comment "The signed-in artists load reads the albums collection after
  the artist list so it can count them" above
  `get_favorite_artists_fails_when_the_albums_request_fails` — immediately after the closing
  brace of `a_transport_error_propagates_from_a_signed_in_browse_query` — and ends at the
  closing brace of `get_favorite_artists_fails_when_the_artists_request_fails`, immediately
  before the `#[tokio::test]` above `a_signed_out_service_ignores_the_transport_and_returns_sample_data`.
  It holds those two tests.
- The third is the comment "The documented guarantee is that an artist whose name matches no
  album gets a count of 0" above
  `get_favorite_artists_gives_an_artist_with_no_matching_album_a_count_of_zero`, through that
  test's closing brace, immediately before the comment above
  `get_all_albums_leaves_an_album_without_matching_songs_at_zero_duration`.
- The fourth is the file's tail: the comment "An empty Artists load likewise skips the whole
  albums collection" above
  `get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list`, through the end of
  the file.

Together the four blocks are 151 lines holding exactly those six tests, with no helper function
and no module-level or body-local `use`. Every name they use — `StubTransport`,
`EMPTY_DATA_BODY`, `signed_in_service` (defined in the parent `tests` module),
`sample_artist`, `assert_call_urls`, `AppleMusicError`, and `Artist` — reaches a child module
through `use super::*;` from `src/apple_music/tests/mod.rs`, the pattern the sibling
`browse_rest_empty_library.rs` and `browse_rest_playlist_writes.rs` already use. Two staying
tests also call `get_favorite_artists` but keep another subject:
`a_transport_error_propagates_from_a_signed_in_browse_query` covers the signed-in browse
transport, and `a_signed_out_service_ignores_the_transport_and_returns_sample_data` covers the
sample-library fallback for three queries; both stay in `browse_rest.rs`.

**Approach and files.**

1. Create `src/apple_music/tests/browse_rest_favorite_artists.rs`: a `//!` doc naming the subject
   (the signed-in favorite-artists read, its album-count mapping, and its failure and
   empty-list behavior), then `use super::*;`, then the four blocks in source order with their
   comments, `#[tokio::test]` attributes, signatures, and bodies unchanged.
2. `src/apple_music/tests/browse_rest.rs`: cut the four blocks, leaving the surviving tests in
   their existing order with one blank line between neighbours; the file then ends after the
   closing brace of `get_recently_added_albums_skips_the_songs_request_for_an_empty_album_list`.
3. `src/apple_music/tests/mod.rs`: register `mod browse_rest_favorite_artists;` immediately
   between `mod browse_rest_empty_library;` and `mod browse_rest_playlist_writes;` in the
   declaration list at the end of the file.
4. `docs/invariants.md`: in the artist-count section's Pinned-by list, retarget the three bullets
   naming `get_favorite_artists_uses_the_rest_library_when_signed_in`,
   `get_favorite_artists_counts_albums_by_artist_name_from_the_rest_library`, and
   `get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list` from
   `src/apple_music/tests/browse_rest.rs` to
   `src/apple_music/tests/browse_rest_favorite_artists.rs`. The other three moved tests are
   pinned nowhere; leave the guarantee prose unchanged.

**Files touched.** `src/apple_music/tests/browse_rest.rs`,
`src/apple_music/tests/browse_rest_favorite_artists.rs`, `src/apple_music/tests/mod.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/tests/browse_rest_favorite_artists.rs` defines exactly the six tests above in
  source order with their comments, `#[tokio::test]` attributes, inputs, and assertions
  unchanged; `src/apple_music/tests/browse_rest.rs` defines none of them, and its diff removes
  nothing beyond the four blocks.
- Test discovery lists each moved test once under
  `apple_music::tests::browse_rest_favorite_artists` with its original leaf name;
  `make test-one TEST=browse_rest_favorite_artists` runs them and passes, and
  `make test-one TEST=browse_rest` still runs the staying tests (including the two transport and
  sample-fallback tests named above).
- Behavior is unchanged: with a session and an empty albums body the artists read requests
  `/v1/me/library/artists` then `/v1/me/library/albums` and returns `sample_artist()`; two
  artists with albums naming them come back in order with album counts 2 and 1, dropping an
  album that names no matching artist; a failed albums body fails the whole call with
  `"albums down"` after both requests; a failed artists body fails with `"artists down"` and
  records only the artists request; an artist matching no album comes back with
  `album_count: 0`; and an empty artists body returns an empty list, requesting only the
  artists URL.
- The three retargeted Pinned-by bullets cite
  `src/apple_music/tests/browse_rest_favorite_artists.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; `make check` exits 0;
  production code, `docs/usage.md`, the other test modules, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, `docs/usage.md`, and `src/apple_music/` for `browse_rest_favorite_artists`
and each of the six test names: no Planned or pending entry moves these tests, and no such
module exists. `PLANS-DONE.md`'s browse_rest splits took the empty-library, search,
Recently Added/Played, playlist-write, and song-resolution subjects, and the playlist-writes
entry records leaving the favorite-artists tests in place. The in-flight changes edit
`src/ui/tests/support.rs`/`support/player.rs`, `src/settings/file_store/tests*`, and (as a
pending plan) `src/ui/tests/play_url_tests.rs`; none edits `src/apple_music/`. Out of scope:
`a_transport_error_propagates_from_a_signed_in_browse_query`,
`a_signed_out_service_ignores_the_transport_and_returns_sample_data`, every other
`browse_rest.rs` test, the parent module's helpers, production code, `docs/usage.md`, and
screenshots.

**Size.** About 151 lines of tests and comments moved verbatim, one module doc and `use
super::*;`, one declaration, and three Pinned-by path swaps — no production code and no test
logic.

## Done
