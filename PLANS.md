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

### Move the browse mapping tests out of `src/apple_music/rest/tests/library.rs` into a focused `browse_mappings.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (686 lines) still mixes the three browse
mappings with the whole-library reads, their caches, the single-song read, and the path encoder.
The three response mappings and their two id-encoding tests form one subject — what
`get_favorite_artists`, `get_albums_by_artist`, and `get_songs_from_album` request and how they
map the answer — so move their five tests verbatim into a new sibling
`src/apple_music/rest/tests/browse_mappings.rs`. No production code and no test-body changes; the
whole-library tests, `get_library_song_*`, `encode_path_segment_*`, and the shared
`assert_follows_next_page` helper stay in the parent.

**Ground truth verified this run.** The five tests are one contiguous block at the top of the
file. It starts at the `#[test]` above `fn favorite_artists_map_library_json` (line 3, right after
the parent's `use super::*;`) and ends at the closing brace of
`fn songs_from_album_percent_encodes_the_id` (line 108), followed by the blank line at line 109.
In source order the tests are `favorite_artists_map_library_json`,
`albums_by_artist_map_library_json_and_set_the_artist_id`,
`songs_from_album_map_library_json_and_set_the_album_id`,
`albums_by_artist_percent_encodes_the_id`, and `songs_from_album_percent_encodes_the_id`. Line 110
begins the `/// A two-page query is read in full` doc above `pub(super) fn
assert_follows_next_page`. The five tests define no fixture, helper, or constant of their own; they
use `library_over`, `StubTransport`, `rest_session`, `assert_single_call`, `EMPTY_DATA_BODY`,
`sample_artist`, `sample_album`, `sample_song`, `Artist`, `Album`, and `Song`, all reachable
through the parent's `use super::*;` as in `search.rs` and `all_albums.rs`.

**Approach.**
1. New `src/apple_music/rest/tests/browse_mappings.rs`: a `//!` doc saying it pins how the browse
   queries read the library artists, albums, and songs, map them, and percent-encode the
   artist/album id in the path; then `use super::*;`; then the five cut tests in their original
   order with their comments, attributes, inputs, and assertions unchanged.
2. `src/apple_music/rest/tests/library.rs`: cut from the `#[test]` above
   `favorite_artists_map_library_json` through the blank line after
   `songs_from_album_percent_encodes_the_id`'s closing brace. Keep the parent's `use super::*;`
   line, the blank line after it, and the `assert_follows_next_page` doc and function; nothing
   else in the parent changes.
3. `src/apple_music/rest/tests/mod.rs`: declare `mod browse_mappings;` between `mod all_albums;`
   and `mod error_reports;`.

**Acceptance criteria.**

- `src/apple_music/rest/tests/browse_mappings.rs` defines exactly the five tests above with their
  comments, attributes, inputs, and assertions unchanged; `src/apple_music/rest/tests/library.rs`
  defines none of them, and its diff removes nothing beyond the five tests and their separator
  blank line.
- Test discovery lists each moved test once under
  `apple_music::rest::tests::browse_mappings` with its original leaf name; `make test-one
  TEST=browse_mappings` runs them and passes; the tests that stay in `library.rs`, including
  `get_all_songs_follows_a_next_page`, `get_library_song_maps_the_single_resource`, and
  `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`, still run and pass.
- `make check` exits 0; no production code, `docs/usage.md`, or guarantee wording changes. No
  `docs/invariants.md` pin names any of the five tests (its `src/apple_music/rest/tests/library.rs`
  pins name only the whole-library and album-duration tests), so `docs/invariants.md` is unchanged
  and `every_pinned_by_entry_names_a_test_its_file_defines` still passes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/apple_music/rest/tests/` for each of the five test names and for `browse_mappings`: no Planned
entry and no Done entry moves this block, no `browse_mappings.rs` exists, and the landed search
split names "the favourite-artist/album/song mapping" only as out of scope. The in-flight
report_text change edits `src/settings/cache/tests.rs`, and the landed connection_io change edited
`src/ipc/tests.rs`; neither touches `src/apple_music/rest/tests/library.rs` or its `mod.rs`. Out of
scope: production code,
`assert_follows_next_page`, the whole-library songs/durations read-and-cache tests,
`get_library_song_*`, and `encode_path_segment_*`.

**Size.** 106 lines of tests moved verbatim, one module doc and declaration, and no documentation
retargets — no production code, no test logic, and no fixture change.

### Move the replay tests out of `src/ui/tests/transport_tests.rs` into a focused `replay_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/transport_tests.rs` mixes the transport-button and playback-start tests with
a second subject: replaying a track the transport has no loaded preview for. Seven tests plus one
local fixture cover that subject — the remembered URL after Stop, the boot-restored id, the
media-key variant, the playlist number a replay keeps, and the superseded, stale, and failed
replies. Move them verbatim into a new `src/ui/tests/replay_tests.rs` and leave every other test,
import, and helper in `transport_tests.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the `// Play after Stop
still restarts the URL …` comment immediately above
`play_after_stop_restarts_the_remembered_preview` (right after the closing brace of
`play_with_an_empty_loading_or_failed_song_list_starts_nothing`) and ends at the closing brace of
`a_failed_signed_in_replay_lookup_leaves_the_transport_stopped` (right before the `// The transport
row draws both Play and Pause …` comment above
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`), about 423 lines. In
source order the seven tests are `play_after_stop_restarts_the_remembered_preview`,
`play_replays_the_track_restored_at_boot`, `a_replay_after_stop_keeps_the_rows_playlist_number`,
`play_pause_toggles_start_of_a_replay_from_stopped`,
`a_replay_reply_a_newer_selection_superseded_is_dropped`,
`a_replay_of_a_stale_unresolvable_id_leaves_the_transport_stopped`, and
`a_failed_signed_in_replay_lookup_leaves_the_transport_stopped`. The block carries one helper,
`signed_in_failing_player`, with its `///` doc comment, used only by the last test. Everything the
block calls — `player_with_recording`, `player_playing_preview`, `assert_transport_settled`,
`assert_no_task`, `drive_task`, `assert_preview_calls`, `sample_song`, `sign_in_session`,
`RecordingAudio`, `StubTransport`, `AppState`, `WinampPlayer`, `AppleMusicService`, `update`,
`Message`, `ReplayLookup`, `AudioCall`, `Song` — resolves through the parent's `use super::*;`,
including the `use support::*;` names.

**Approach and files.**

1. `src/ui/tests/transport_tests.rs`: cut the block verbatim, keeping every comment, `#[tokio::test]`,
   `#[test]`, doc comment, and body. Leave every other test and the top-of-file `use super::*;` in
   place.
2. Create `src/ui/tests/replay_tests.rs`: a `//!` doc naming the subject (replaying a track with no
   loaded preview — the URL remembered after Stop, the id restored at boot, and the superseded,
   stale, and failed replies), then `use super::*;`, then the cut block in source order with
   `signed_in_failing_player` where it stood.
3. `src/ui/tests/mod.rs`: register `mod replay_tests;` between `mod rename_preset_tests;` and
   `mod resume_position_tests;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the Pinned-by bullet for
   `a_replay_after_stop_keeps_the_rows_playlist_number`, which cites
   `src/ui/tests/transport_tests.rs`, to the new file, and update the section prose that names
   `src/ui/tests/transport_tests.rs` for the replay list (`play_replays_the_track_restored_at_boot`
   and its siblings) to name `src/ui/tests/replay_tests.rs`. No other pin names a moved test; the
   remaining `transport_tests.rs` pins stay as they are.

**Acceptance criteria.**

- `src/ui/tests/replay_tests.rs` defines exactly the seven tests and the `signed_in_failing_player`
  helper above with their comments, attributes, inputs, and assertions unchanged;
  `src/ui/tests/transport_tests.rs` defines none of them, and its diff removes nothing beyond the
  moved block.
- Test discovery lists each moved test once under `ui::tests::replay_tests` with its original leaf
  name; `make test-one TEST=replay_tests` runs them and passes, and the tests that stay in
  `src/ui/tests/transport_tests.rs` still run and pass.
- The Pinned-by bullet for `a_replay_after_stop_keeps_the_rows_playlist_number` cites
  `src/ui/tests/replay_tests.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines` passes;
  no remaining pin cites `transport_tests.rs` for a moved test.
- `make check` exits 0; no production code, `docs/usage.md`, or test logic changes.

**Size.** About 423 lines of tests moved verbatim, one module doc and declaration, and two
documentation updates — no production code, no test logic, and no fixture change.

## Done
