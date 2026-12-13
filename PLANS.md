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

### Move the in-flight play-download tests out of `src/audio/tests/worker.rs` into a focused `download_in_flight.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (1,256 lines) still mixes the worker's transport and player
queries with its preview-download races. Six adjacent tests share one subject: what the worker
serves while a committed Play's preview download is still in flight — the commands that arrive
mid-download, and the player queries held until the download settles, including the quit case.
Move them verbatim into a new sibling `src/audio/tests/download_in_flight.rs`. No production code
and no test-body changes; the supersession tests before and after the block and every helper stay
in `worker.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// The UI
may quit while a committed Play is still downloading, closing the" immediately after the closing
brace of `controls_sent_during_a_play_download_reach_the_sounding_player`, and ends at the closing
brace of `a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`
(about 525 lines), immediately before the comment above
`a_preview_superseded_by_stop_during_its_download_is_not_installed`. In source order the six tests
are `a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query`,
`a_stop_is_served_during_a_play_download`,
`a_device_switch_during_a_play_download_keeps_the_pending_selection`,
`a_play_behind_a_deferred_query_waits_for_the_pending_download`,
`a_play_drained_when_the_download_settles_still_waits_for_the_deferred_query`, and
`a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`. The
block defines no helper, fixture, or constant of its own; the file's only import is
`use super::*;`, and every helper the block calls (`recording_players_without_queue`,
`serve_commands`/`run_commands`, `serve_commands_with`/`run_commands_with`, `RecordingPlayer`, and
the state types) resolves through the parent `src/audio/tests/mod.rs`, exactly as
`preview_download.rs`, `failed_fetch.rs`, and `device_switch.rs` do.

**Approach and files.**

1. Create `src/audio/tests/download_in_flight.rs`: a `//!` doc naming the subject (what the worker
   serves while a Play's preview download is in flight — the commands that arrive mid-download and
   the deferred player queries answered once it settles), then `use super::*;`, then the six cut
   tests in source order with their comments, attributes, inputs, and assertions unchanged.
2. `src/audio/tests/worker.rs`: cut the block from the comment above
   `a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query`
   through the closing brace of
   `a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped`,
   keeping every leading comment, `#[test]`, and body. Leave
   `controls_sent_during_a_play_download_reach_the_sounding_player`,
   `a_preview_superseded_by_stop_during_its_download_is_not_installed`, the other supersession
   tests, and every helper in place.
3. `src/audio/tests/mod.rs`: register `mod download_in_flight;` between `mod device_switch;` and
   `mod failed_fetch;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the seven Pinned-by bullets that name a moved test — in
   `## Play download`, the bullets for all six moved tests; in `## Output device`, the second
   bullet for `a_device_switch_during_a_play_download_keeps_the_pending_selection` — from
   `src/audio/tests/worker.rs` to `src/audio/tests/download_in_flight.rs`. The guarantee prose
   names functions and state, not this file, so no prose changes; pins for tests that stay keep
   `src/audio/tests/worker.rs`.

**Acceptance criteria.**

- `src/audio/tests/download_in_flight.rs` defines exactly the six tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged, in source order;
  `src/audio/tests/worker.rs` defines none of them, and its diff removes nothing beyond the moved
  block.
- Test discovery lists each moved test once under `audio::tests::download_in_flight` with its
  original leaf name; `make test-one TEST=download_in_flight` runs them and passes; the tests that
  stay, including `controls_sent_during_a_play_download_reach_the_sounding_player` and
  `a_preview_superseded_by_stop_during_its_download_is_not_installed`, still run and pass under
  `make test-one TEST=worker`.
- All seven Pinned-by bullets naming a moved test cite `src/audio/tests/download_in_flight.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; no remaining pin cites
  `src/audio/tests/worker.rs` for a moved test, and pins for tests that stay keep their path.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/audio/tests/` for each of the six test names and for
`download_in_flight`: no Planned or Done entry moves these tests, no such module exists, and the
landed `preview_queries`, `failed_fetch`, `device_switch`, and `preload` splits took other subjects
from `worker.rs`. The pending `stale_replies_tests` change edits `src/ui/tests/mod.rs` and the
`browse_sample_search` plan edits `src/apple_music/tests/mod.rs`; neither touches
`src/audio/tests/worker.rs` or its `mod.rs`. Out of scope: production code, the supersession tests
on either side of the block, the append test, and every helper in `worker.rs`.

**Size.** About 525 lines of tests moved verbatim, one module doc and declaration, and seven
Pinned-by paths — no production code, no test logic, and no fixture change.

## Done
