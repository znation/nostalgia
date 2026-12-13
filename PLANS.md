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

### Move the worker's failed-fetch-run tests out of `src/audio/tests/worker.rs` into a focused `failed_fetch.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/worker.rs` (1,774 lines) still mixes the worker's command loop, its
player queries, its download races, and its failure paths. Four adjacent tests share one subject:
the bounded run of consecutive failed preview downloads — how a failure without a loaded player is
reported as ended, when the run stops reporting it, how a successful load resets it, and how an
abandoned download ends it — so move them verbatim into a new sibling
`src/audio/tests/failed_fetch.rs`. No production code and no test-body changes; the query tests
either side of the block and every helper stay in `worker.rs`.

**Ground truth verified this run.** The four tests are one contiguous block. It starts at the
comment "// A failed download leaves no player for a selection the UI already shows as playing …"
immediately after the closing brace of `finished_query_reports_none_when_nothing_is_loaded`, and
ends at the closing brace of `an_abandoned_download_ends_the_failed_fetch_run` (about 185 lines),
immediately before the comment above `spectrum_query_reports_none_when_nothing_is_loaded`. In
source order the tests are `finished_query_reports_true_after_a_failed_download_until_stop`,
`finished_query_stops_reporting_failures_after_a_bounded_run`,
`a_successful_play_resets_the_failed_fetch_count`, and
`an_abandoned_download_ends_the_failed_fetch_run`. The block defines no helper, fixture, or
constant; it uses `mpsc`, `Arc`, `Mutex`, `AtomicUsize`, `Ordering`, `Duration`,
`std::thread::spawn`, `Command`, `RecordingPlayer`, `AppleMusicError`, and `serve_commands`, all of
which the parent `src/audio/tests/mod.rs` already resolves through its `use super::*;`, exactly as
`src/audio/tests/preload.rs`, `device_switch.rs`, and `seeking.rs` do.

**Approach and files.**

1. Create `src/audio/tests/failed_fetch.rs`: a `//!` doc naming the subject (the worker's bounded
   run of consecutive failed preview downloads and the replies it produces), then
   `use super::*;`, then the four cut tests in source order with their comments, attributes,
   inputs, and assertions unchanged.
2. `src/audio/tests/worker.rs`: cut the block from the comment above
   `finished_query_reports_true_after_a_failed_download_until_stop` through the closing brace of
   `an_abandoned_download_ends_the_failed_fetch_run`, keeping every leading comment, `#[test]`,
   and body. Leave both `finished_query_reports_none_when_nothing_is_loaded` and
   `spectrum_query_reports_none_when_nothing_is_loaded`, the helpers, and every other test in
   place.
3. `src/audio/tests/mod.rs`: register `mod failed_fetch;` between `mod device_switch;` and
   `mod preload;`, keeping the one-per-line declarations alphabetical.
4. `docs/invariants.md`: retarget the Pinned-by bullets naming the moved tests — in
   `## Play download`, the bullets for `finished_query_reports_true_after_a_failed_download_until_stop`,
   `a_successful_play_resets_the_failed_fetch_count`, and
   `an_abandoned_download_ends_the_failed_fetch_run`; in `## Preview end`, the bullets for
   `finished_query_reports_true_after_a_failed_download_until_stop`,
   `finished_query_stops_reporting_failures_after_a_bounded_run`, and
   `a_successful_play_resets_the_failed_fetch_count` — from `src/audio/tests/worker.rs` to
   `src/audio/tests/failed_fetch.rs`. The other bullets in both sections keep their paths.

**Acceptance criteria.**

- `src/audio/tests/failed_fetch.rs` defines exactly the four tests above with their comments,
  attributes, inputs, and assertions unchanged; `src/audio/tests/worker.rs` defines none of them,
  and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `audio::tests::failed_fetch` with its original
  leaf name; `make test-one TEST=failed_fetch` runs them and passes; the tests that stay, including
  `finished_query_reports_none_when_nothing_is_loaded`,
  `spectrum_query_reports_none_when_nothing_is_loaded`, and
  `a_play_whose_download_thread_ends_without_a_result_reports_the_selection_as_ended`, still run.
- Every Pinned-by bullet naming a moved test cites `src/audio/tests/failed_fetch.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; pins for tests that stay keep
  `src/audio/tests/worker.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/audio/tests/` for each of the four test names and for `failed_fetch`: no Planned entry and no
Done entry moves this block, no `failed_fetch.rs` exists, and the landed preload and device-switch
splits took other subjects from `worker.rs`. The pending connection_io, browse_mappings, and
replay_tests changes touch `src/ipc/tests.rs`, `src/apple_music/rest/tests/library.rs`, and
`src/ui/tests/transport_tests.rs`; none edits `src/audio/tests/worker.rs` or `mod.rs`. Out of
scope: production code, the query tests on either side of the block, the download-thread-ended
tests, and every helper in `worker.rs`.

**Size.** About 185 lines of tests moved verbatim, one module doc and declaration, and six
documentation retargets — no production code, no test logic, and no fixture change.

## Done
