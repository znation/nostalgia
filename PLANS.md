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

### Move the headless-render capture helpers out of `src/ui/tests/support.rs` into a focused `capture.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** The player and task splits left `src/ui/tests/support.rs` holding the suite's shared
harness plus one self-contained subject: the helpers that lay the root `view` out with the
headless renderer, publish mouse input into it, and read what it drew or published. Move that
subject verbatim into a new child module `src/ui/tests/support/capture.rs`, beside `player.rs`,
`scroll.rs`, and `task.rs`, keeping every existing `use support::*;` call site and the two
`support::captured_root_view_text_bounds` qualified calls compiling through the parent's
re-export. No production code and no test-body changes.

**Ground truth verified this run.** The subject is two blocks in `src/ui/tests/support.rs`
(854 lines). The first starts at the doc comment "Lays the root `view` out with the headless
tiny-skia renderer" above `captured_root_view_text_bounds`, immediately after the closing brace of
`construct_view_in_every_browse_view`, and ends at the closing brace of `root_right_press_messages`,
immediately before the doc comment above `known_track`. In source order it holds
`captured_root_view_text_bounds`, `captured_root_view_text_bounds_in_window`,
`captured_root_view_container`, `captured_root_view_volume_slider`, `root_wheel_messages`, and
`root_right_press_messages`. The second is the file's tail: the doc comment above
`root_view_draws` through its closing brace. `construct_view_in_every_browse_view`, `known_track`,
and `seed_current_title` stay between and around them.

The group is closed under its own dependencies: `root_view_draws` calls
`captured_root_view_text_bounds`, and `captured_root_view_volume_slider` calls
`captured_root_view_container`, and all three move together. Every moved function reaches
`WinampPlayer`, `view`, `layout_capture`, `views`, `Message`, and `iced` through the parent's
`use super::*;`, the same scope `player.rs` uses. No staying helper in `support.rs` or in
`player.rs`/`scroll.rs`/`task.rs` calls a moved name (grepped). Twenty-six sibling test modules
call the helpers unqualified through `use super::*;`, and `browse_cache_tests.rs` calls
`support::captured_root_view_text_bounds` at two sites; the parent re-export below keeps all of
them resolving without edits.

**Approach and files.**

1. Create `src/ui/tests/support/capture.rs`: a `//!` doc naming the subject (laying the root view
   out with the headless renderer, publishing mouse input, and reading what it drew or published),
   then `use super::*;`, then the two blocks in source order with their doc comments, signatures,
   and bodies unchanged. Write each `pub(super)` as `pub(in crate::ui::tests)`, the same effective
   scope it had in `support.rs`, so the parent re-export reaches `ui::tests`.
2. `src/ui/tests/support.rs`: cut the two blocks, leaving `construct_view_in_every_browse_view`,
   `known_track`, and `seed_current_title` in place. Before the existing `mod player;` add
   `mod capture;` and `pub(super) use capture::*;`, keeping the one-module-per-line alphabetical
   order (`capture`, `player`, `scroll`, `task`).
3. Nothing else: no production code, no test logic, and no `docs/invariants.md`, `docs/usage.md`,
   or screenshot changes.

**Files touched.** `src/ui/tests/support.rs`, `src/ui/tests/support/capture.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/capture.rs` defines exactly the seven functions listed above, with their
  doc comments, signatures, and bodies unchanged, and each keeps its old effective visibility,
  written `pub(in crate::ui::tests)`.
- `src/ui/tests/support.rs` defines none of the seven, still defines
  `construct_view_in_every_browse_view`, `known_track`, and `seed_current_title`, and declares
  `mod capture;`/`pub(super) use capture::*;` before the `player`, `scroll`, and `task` pairs; its
  diff removes nothing beyond the two moved blocks.
- Every test module and submodule that calls a moved helper compiles without being edited:
  `make check` exits 0, and `make test-one TEST=overlay_tests`, `make test-one
  TEST=volume_flash_tests`, `make test-one TEST=browse_cache_tests`, and `make test-one
  TEST=screen_tests` each run their tests and pass.
- Production code, `docs/invariants.md`, `docs/usage.md`, screenshots, `player.rs`, `scroll.rs`,
  `task.rs`, and `src/ui/tests/mod.rs` are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, `docs/usage.md`, and `src/ui/tests/` for each of the seven names, for
`support/capture`, and for `capture.rs`: no Planned or pending entry moves these helpers. The
landed player and task splits name "the capture helpers" only as what they deliberately left in
place, and `docs/` names no `src/ui/tests/support.rs` path and none of the helpers (grepped). The
pending favorite-artists split edits `src/apple_music/tests/` and `docs/invariants.md`, the
pending play-url split edits `src/ui/tests/play_url_tests.rs`, `src/ui/tests/mod.rs`, and
`docs/invariants.md`, and the in-flight save-merge split edits `src/settings/file_store/` — none
edits `src/ui/tests/support.rs` or `src/ui/tests/support/`. Out of scope:
`construct_view_in_every_browse_view`, `known_track`, `seed_current_title`, the
browse-list/snapshot/assert helpers, `MemorySettingsStore`, `browse_reply`, and the
`player.rs`/`scroll.rs`/`task.rs` helpers.

**Size.** About 100 lines of helper and doc-comment code moved verbatim, one module doc, one
`use` line, one declaration plus re-export, and a textual visibility rewrite that preserves the
moved items' old scope — no production code, no test logic, and no fixture change.

## Done
