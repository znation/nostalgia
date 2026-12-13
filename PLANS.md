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
