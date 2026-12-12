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

### Move the preload and gapless-advance tests out of `src/audio/tests/worker.rs` into a focused `preload.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (2,031 lines) still mixes the worker's preload queue and its
gapless advance into the command-loop, query, and failure tests. Eight adjacent tests share that
subject: a held preload advances into the same player without a download, swaps players while the
previous preview still plays, is dropped by a newer queued play, by a mismatched play, and by a
Stop, lets a Stop, Pause, and volume change through during its download, is dropped after a failed
download with the next play downloading normally, and reports the selection as ended when its
install cannot open a device. Give that subject a focused sibling module; leave the command-loop,
query, supersession, and append tests where they are. No production code and no test-body changes.

**Ground truth verified this run.** The eight tests and their two helpers form one contiguous
block. It starts at the comment "// A gapless advance installs the held preload by appending it to
the live player …" above the first test, immediately after the closing brace of
`a_superseded_queued_play_is_never_downloaded`, and ends at the closing brace of
`spawn_recording_worker`, immediately before the comment above
`a_second_append_updates_the_reported_format_and_duration`. The tests, in source order, are
`a_matching_preload_advances_gaplessly_without_a_stop_or_download`,
`a_matching_preload_still_swaps_players_while_the_previous_plays`,
`a_preload_superseded_by_a_newer_queued_play_is_dropped`,
`a_preload_a_mismatched_play_supersedes_is_dropped`, `a_stop_drops_a_held_preload`,
`a_stop_a_pause_and_a_volume_change_are_served_during_a_preload_download`,
`a_failed_preload_is_dropped_and_the_next_play_downloads_normally`, and
`a_failed_preload_install_reports_the_selection_as_ended`. The block also defines the two helpers
those eight use — `wait_for_preload`, and `type RecordedWorker` with `spawn_recording_worker` —
and nothing else; every reference to them in the file lies inside the moved tests, so the helpers
move with their callers. The block has no module-level `use` and no `super::` path; its names
(`Command`, `RecordingPlayer`, `AppleMusicError`, `serve_commands`, `recording_players_without_queue`,
`mpsc`, `Sender`, `Arc`, `Mutex`, `Ordering`) resolve through the parent's imports exactly as they
do for `src/audio/tests/device_switch.rs`, which opens with `use super::*;`.

**Approach and files.**

1. `src/audio/tests/worker.rs`: cut the block verbatim from the comment above
   `a_matching_preload_advances_gaplessly_without_a_stop_or_download` through the closing brace of
   `spawn_recording_worker`, keeping every leading comment, `#[test]`, and body. Leave
   `a_superseded_queued_play_is_never_downloaded`, `a_preview_superseded_by_stop_during_its_download_is_not_installed`,
   `a_play_superseded_by_a_queued_stop_is_never_downloaded`,
   `a_preload_whose_download_thread_ends_without_a_result_keeps_serving_player_queries`,
   `a_second_append_updates_the_reported_format_and_duration`, and every other test and import in
   place.
2. Create `src/audio/tests/preload.rs`: a `//!` doc naming the subject (the worker's held preload:
   its gapless and swap installs, the plays and Stops that drop it, the commands served while it
   downloads, and its failure paths), then `use super::*;`, then the cut block in source order.
3. `src/audio/tests/mod.rs`: register `mod preload;` before `mod preview_download;`, keeping the
   declarations in their one-per-line alphabetical group.
4. `docs/invariants.md`: in `## Preview preload`, retarget the eight Pinned-by bullets that name a
   moved test from `src/audio/tests/worker.rs` to `src/audio/tests/preload.rs`. They are the
   bullets for the eight tests listed above. The
   `a_preload_whose_download_thread_ends_without_a_result_keeps_serving_player_queries` and
   `a_second_append_updates_the_reported_format_and_duration` bullets keep
   `src/audio/tests/worker.rs`; the other files' bullets in that section are untouched.

**Acceptance criteria.**

- `src/audio/tests/preload.rs` defines exactly the eight tests above plus `wait_for_preload`,
  `RecordedWorker`, and `spawn_recording_worker`, with their comments, attributes, inputs, and
  assertions unchanged; `src/audio/tests/worker.rs` defines none of them, and its diff removes
  nothing beyond the moved block.
- Test discovery lists each moved test once under `audio::tests::preload` with its original leaf
  name; `make test-one TEST=preload` runs them and passes; the tests that stay, including the three
  supersession tests named in the approach, `a_preload_whose_download_thread_ends_without_a_result_keeps_serving_player_queries`,
  and `a_second_append_updates_the_reported_format_and_duration`, still run.
- Behavior is unchanged: a held preload installs by appending to the live player with no second
  download once the previous preview drains, and by a fresh-player swap while it still plays; a
  newer queued play, a mismatched play, and a Stop each drop the held preload; a Stop, Pause, and
  volume change issued during a stalled preload download reach the player at once; a failed
  preload download is dropped so the next play downloads normally; a failed install of a
  preloaded advance stops the previous player and answers the finished query `Some(true)` so the
  UI advances.
- Every Pinned-by bullet naming a moved test in `docs/invariants.md` cites
  `src/audio/tests/preload.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines` passes;
  the thread-ends and second-append pins keep `src/audio/tests/worker.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and `src/audio/`
for the eight test names, `preload.rs`, and `mod preload`: no such module exists and no plan moves
these tests. The finished `device_switch` split took the device-switch and device-open tests out of
this same parent and left the preload tests in place. Neither pending change touches
`src/audio/`. Out of scope: production code (`src/audio/player/worker/`), the two staying tests in
`## Preview preload`, the supersession tests that stay, the shared helpers in
`src/audio/tests/mod.rs`, and any assertion or wording change.

**Size.** Eight adjacent tests plus their two local helpers (about 378 lines) moved verbatim into a
new sibling module, one module doc and registration, and eight pin retargets — no production code
and no test logic.

## Done
