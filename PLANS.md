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

### Move the cache-clear tests out of `src/settings/cache/tests.rs` into a focused `clear.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` (1,158 lines) still mixes the level round-trip, clearing the
cache, the write cap and unreadable-file guards, the warm-cache skip, and the snapshot merge. Three
adjacent tests pin one subject — clearing the cache: the published empty file and the dropped
in-memory snapshot, another player's stale snapshot being invalidated, and the clear waiting for a
writer's cross-process lock before it publishes. Move them verbatim into a sibling module so the
clear contract reads in one place. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// A clear
publishes an empty file and drops this process's in-memory snapshot:" above
`clear_empties_the_file_and_the_in_memory_levels`, the paragraph that follows the closing brace of
`a_written_level_reads_back_through_the_same_key`. It ends at the closing brace of
`a_clear_waits_for_the_cache_lock_before_publishing`, immediately before the `#[test]` for
`the_cache_file_sits_beside_the_settings_file_and_carries_every_level`. The three tests in source
order are `clear_empties_the_file_and_the_in_memory_levels`,
`a_clear_invalidates_another_players_in_memory_snapshot`, and
`a_clear_waits_for_the_cache_lock_before_publishing` (about 130 lines with their comments; the last
carries `#[cfg(unix)]` and imports `super::lock::CacheLock`, `mpsc`, and `Duration`/`Instant` inside
its body). They use `BrowseCache`, `CACHE_FILE_NAME`, `LEVEL_ARTISTS`, `LEVEL_SONGS`, `artists`,
`songs`, `sample_album`, and `scratch_dir`, all of which the parent reaches through its own imports
and fixtures and a child reaches through `use super::*;`, as the sibling `read_guards.rs` and
`writer_queue.rs` already do.

**Approach and files.**

1. `src/settings/cache/tests.rs`: cut that contiguous block, comments, `#[cfg(unix)]`, `#[test]`,
   and bodies verbatim. The file then goes from the closing brace of
   `a_written_level_reads_back_through_the_same_key` straight to the `#[test]` for
   `the_cache_file_sits_beside_the_settings_file_and_carries_every_level`.
2. Create `src/settings/cache/tests/clear.rs`: a `//!` doc naming the subject (the empty file and
   dropped snapshot, the other player's invalidated snapshot, and the wait for the writer's lock),
   then `use super::*;`, then the cut block in source order — the same shape as the sibling
   modules.
3. `src/settings/cache/tests.rs`: register `mod clear;` among the declarations at the top, before
   `mod read_guards;`, keeping the list alphabetical.
4. `docs/invariants.md`: retarget the three `(in `src/settings/cache/tests.rs`)` Pinned-by bullets
   naming these tests, under the `## Offline browse cache` section, to
   `src/settings/cache/tests/clear.rs`. They are the bullets for the three tests above; the
   `cache_clear_lock_failure_report_*` and other report pins keep `src/settings/cache/tests.rs`,
   and no prose citation in that section names a moved test. No guarantee wording changes, and
   nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
   comparison do not apply.

**Acceptance criteria.**

- `src/settings/cache/tests/clear.rs` defines exactly the three tests above with their comments,
  `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged; `src/settings/cache/tests.rs`
  defines none of them, and its diff removes nothing beyond the block and a separating blank line.
- `src/settings/cache/tests.rs` declares `mod clear;` before `mod read_guards;`.
- Test discovery lists the three under `settings::cache::tests::clear` with their original leaf
  names; `make test-one TEST=clear` runs and passes; the tests that stay, including
  `a_written_level_reads_back_through_the_same_key` and
  `the_cache_file_sits_beside_the_settings_file_and_carries_every_level`, still run.
- Behavior is unchanged: a clear publishes `{}` and a subsequent read of the cleared level returns
  nothing, and a later write publishes only its own level; a second cache holding the level from
  before the clear does not restore it on its next write; while a writer holds the cache lock the
  clear publishes nothing, and it publishes `{}` once the lock is released.
- Each of the three Pinned-by bullets cites `src/settings/cache/tests/clear.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/settings/cache/tests/clear.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, and `docs/` for the three test names and `cache/tests/clear`: the only hits are
`docs/invariants.md`'s three pins and the finished `writer_queue.rs` entry, which moves the queued
clear and write tests and explicitly leaves
`a_clear_waits_for_the_cache_lock_before_publishing` in `src/settings/cache/tests.rs`. The Planned
entries split `src/audio/tests/sources.rs` and `src/settings/tests.rs`, and the unmerged launch
plan splits `src/ui/tests/window_tests.rs`; none edits `src/settings/cache/tests.rs`. Out of scope:
production code, the queued-clear and queued-write tests in `tests/writer_queue.rs`, the read-guard
tests, the warm-cache and unchanged-level tests, the write-cap and unreadable-file tests, the
report tests, and the snapshot merge tests that follow.

**Size.** About 130 lines moved verbatim, one module doc and declaration, and three documentation
path retargets — no production code, no test logic, and no fixture or helper change.

### Move the parser's value-validation tests out of `src/ipc/tests.rs` into a focused `value_validation.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` (1,771 lines) still mixes the wire round-trip and command-to-message
maps with the parser's value validation. Nine adjacent tests cover that validation: the bounded
`volume` and `balance` values, the one-based `eq-band` mapping and the `eq-preamp`/`eq-band` gain
ranges, `seek` and `fade-out`, the `eq-bands` gain, the three saved `visualizer` words, and an
unknown or malformed line. Move them verbatim into a new sibling module so the parse contract reads
in one place. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` immediately
before `an_out_of_range_or_malformed_volume_is_refused` (after the closing brace of
`a_quit_command_is_acknowledged_and_reaches_the_player`) and ends at the closing brace of
`an_unknown_or_malformed_line_is_refused`, immediately before the `#[test]` of
`an_accepted_reply_is_not_a_refusal` — 238 lines. In source order:
`an_out_of_range_or_malformed_volume_is_refused`, `a_malformed_balance_is_refused`,
`an_eq_band_line_is_one_based`, `an_eq_gain_or_band_out_of_range_or_malformed_is_refused`,
`a_malformed_seek_is_refused`, `a_malformed_fade_out_is_refused`,
`an_eq_bands_gain_outside_or_not_a_whole_number_is_refused`,
`a_visualizer_mode_is_one_of_the_three_saved_words`, and
`an_unknown_or_malformed_line_is_refused`. They use `parse_line`, `Command`, and
`VisualizerMode`, which the child reaches through `use super::*;` like the sibling modules do.

**Approach and files.**

1. `src/ipc/tests.rs`: cut that contiguous block, comments, `#[test]` attributes, and bodies
   verbatim, leaving the blank line after `a_quit_command_is_acknowledged_and_reaches_the_player`
   directly followed by the `#[test]` of `an_accepted_reply_is_not_a_refusal`.
2. New `src/ipc/tests/value_validation.rs`: a `//!` doc naming the coverage (the bounded volume and
   balance, the one-based equalizer band and gain ranges, seek and fade-out, the eq-bands gain, the
   visualizer words, and unknown lines), a blank line, then `use super::*;`, then the moved block
   verbatim in source order — the same shape as `remainder_commands.rs` and `failure_reports.rs`.
3. `src/ipc/tests.rs`: register `mod value_validation;` among the declarations at the top, after
   `mod failure_reports;` and before `mod remainder_commands;`, keeping the list alphabetical.
4. `docs/invariants.md`: retarget the seven `Pinned by` bullets that name moved tests —
   `a_malformed_balance_is_refused`, `an_unknown_or_malformed_line_is_refused`,
   `an_eq_bands_gain_outside_or_not_a_whole_number_is_refused`, `an_eq_band_line_is_one_based`,
   `an_eq_gain_or_band_out_of_range_or_malformed_is_refused`, `a_malformed_seek_is_refused`, and
   `a_visualizer_mode_is_one_of_the_three_saved_words` — from `src/ipc/tests.rs` to
   `src/ipc/tests/value_validation.rs`. `an_out_of_range_or_malformed_volume_is_refused` and
   `a_malformed_fade_out_is_refused` have no invariant bullet. No guarantee wording changes;
   nothing visible to the player changes, so `docs/usage.md` and the screenshots do not apply.

**Acceptance criteria.**

- `src/ipc/tests/value_validation.rs` defines exactly those nine tests with their comments, `#[test]`
  attributes, names, inputs, and assertions unchanged, and `src/ipc/tests.rs` defines none of them;
  the diff removes nothing beyond the block and its separating blank line.
- `src/ipc/tests.rs` declares `mod value_validation;` after `mod failure_reports;` and before
  `mod remainder_commands;`.
- Test discovery lists the nine under `ipc::tests::value_validation::` with their original leaf
  names, and they pass.
- Each of the seven invariant bullets cites `src/ipc/tests/value_validation.rs`, and no bullet still
  points one of those tests at `src/ipc/tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining `src/ipc/tests.rs` tests,
  and screenshots are unchanged.

**Dedupe and scope.** `src/ipc/tests/value_validation.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `docs/`, and `src/ipc/` for the nine test names and `value_validation`: the only
hits are the tests themselves and their `docs/invariants.md` pins; no plan moves them. The merged
ipc splits moved the socket-path tests and the remainder-valued command refusals, different blocks.
No pending change edits `src/ipc/tests.rs`: the pending feature split edits
`src/settings/tests.rs`, the pending plan is a new entry, and the launch-position split edits
`src/ui/tests/window_tests.rs` and `src/ui/tests/mod.rs`. Out of scope: production code, the test
bodies, `an_accepted_reply_is_not_a_refusal` and the other remaining `src/ipc/tests.rs` tests, and
the fixtures and helpers shared through `use super::*;`.

**Size.** About 238 lines moved verbatim, one module doc and declaration, and seven documentation
retargets — no production code, no test logic, and no fixture change.

## Done
