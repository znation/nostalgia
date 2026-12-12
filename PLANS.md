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

### Move the cache failure-report tests out of `src/settings/cache/tests.rs` into a focused `report_text.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` still mixes the cache's behavioural tests with the
report-text tests for its failure paths. The report-text tests form one contiguous block with no
fixtures or helpers of their own, so move them verbatim into a new sibling
`src/settings/cache/tests/report_text.rs`. No production code and no test-body changes; the
shared fixtures (`artists`, `uncached_artist_count`, `songs`) and the behavioural tests stay in
the parent.

**Ground truth verified this run.** The block is the `#[test]` above
`fn cache_clear_lock_failure_report_names_the_file_the_cost_and_the_still_clear` through the
closing brace of `fn foreign_cache_symlink_report_names_the_link_and_the_recovery` — 175 lines,
immediately followed by `fn a_disabled_cache_reads_and_writes_nothing`. In source order it
contains `cache_clear_lock_failure_report_names_the_file_the_cost_and_the_still_clear`,
`cache_lock_failure_report_names_the_file_the_level_and_the_loss`,
`cache_serialize_failure_report_names_the_level_the_cause_and_the_loss`,
`cache_write_failure_report_names_the_level_the_error_and_the_loss`,
`cache_write_failure_report_escapes_terminal_controls_in_the_path`,
`oversized_cache_error_names_the_reported_size_and_the_cap`,
`cache_oversized_write_report_names_the_size_the_cap_and_the_loss`,
`cache_writer_spawn_failure_report_names_the_cause_and_the_calling_thread`,
`cache_writer_close_timeout_report_names_the_bound_and_the_lost_levels`,
`unsafe_cache_dir_report_names_the_directory_and_the_recovery`, and
`foreign_cache_symlink_report_names_the_link_and_the_recovery`, with the comments and attributes
they carry.

The block reads `Path`, `io`, `BTreeMap`, `MAX_CACHE_BYTES`, `LEVEL_ARTISTS`, `LEVEL_SONGS`, and
`serde_json`, plus the report helpers from `super::reports` and `oversized_cache_error` from
`super::read`. Every one of those names except `oversized_cache_error` and `BTreeMap` is still
used elsewhere in `tests.rs`; `oversized_cache_error` is called only by the moved
`oversized_cache_error_names_the_reported_size_and_the_cap`, and `BTreeMap` only by the moved
`cache_serialize_failure_report_names_the_level_the_cause_and_the_loss`. The sibling
`cache_read_failure_report_names_the_file_the_level_and_the_kept_file` sits earlier in the file
and stays.

**Approach and files.**

1. `src/settings/cache/tests.rs`: cut from the `#[test]` above the clear-lock report test through
the closing brace of `foreign_cache_symlink_report_names_the_link_and_the_recovery`, keeping
every comment, attribute, and test body; leave one blank line before the `#[test]` above
`a_disabled_cache_reads_and_writes_nothing`. Add `mod report_text;` between `mod read_guards;`
and `mod writer_queue;`, keeping the declarations alphabetical. Narrow the
`use super::reports::{…}` import to `cache_read_failure_report` alone (still used by the staying
read-report test), and delete `use super::read::oversized_cache_error;` and
`use std::collections::BTreeMap;`.
2. Create `src/settings/cache/tests/report_text.rs`: a `//!` doc naming the cache failure reports
and what they tell the user, then
`use super::super::read::oversized_cache_error;`, then
`use super::super::reports::{…}` naming the nine report helpers, then `use super::*;`, then
`use std::collections::BTreeMap;`, `use std::io;`, and `use std::path::Path;`, then the moved
block verbatim in source order. `BrowseCache`, `LEVEL_ARTISTS`, `LEVEL_SONGS`, and
`MAX_CACHE_BYTES` resolve through `use super::*;` as they do in the sibling modules.
3. `docs/invariants.md`: retarget the eight Pinned-by bullets that name moved tests from
`src/settings/cache/tests.rs` to `src/settings/cache/tests/report_text.rs` — the
`cache_writer_spawn_failure_report_*`, `cache_writer_close_timeout_report_*`,
`cache_clear_lock_failure_report_*`, `cache_oversized_write_report_*`, `unsafe_cache_dir_report_*`,
`foreign_cache_symlink_report_*`, `cache_write_failure_report_*`, and
`cache_write_failure_report_escapes_terminal_controls_in_the_path` bullets. No guarantee wording
changes, and the prose that names the reports without a file path stays.

**Acceptance criteria.**

- `src/settings/cache/tests/report_text.rs` defines every test named above with its `#[test]`
  attribute, comments, name, inputs, and assertions unchanged; `src/settings/cache/tests.rs`
  defines none of them, and still defines
  `cache_read_failure_report_names_the_file_the_level_and_the_kept_file` and
  `a_disabled_cache_reads_and_writes_nothing`.
- `src/settings/cache/tests.rs` declares `mod report_text;` between `mod read_guards;` and
  `mod writer_queue;`.
- Behavior is unchanged: the clear-lock report still contains "still published an empty cache",
  the terminal-control report still contains `\\u{1b}[31m\\n` and no raw ESC or newline, the
  oversized-write report still contains "20000000 bytes" and the `MAX_CACHE_BYTES` value, the
  close-timeout report still contains "after 5s at shutdown", and the spawn-failure report still
  names the calling thread.
- Test discovery lists each moved test once under `settings::cache::tests::report_text` with its
  original leaf name; `make test-one TEST=report_text` runs and passes; the staying tests,
  including the read-report test and `a_disabled_cache_reads_and_writes_nothing`, still run.
- The eight retargeted Pinned-by lines in `docs/invariants.md` resolve to
  `src/settings/cache/tests/report_text.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, `docs/`,
and `src/settings/cache/` for each moved test name, `report_text`, and the report helper names:
no Planned entry moves this block, and the Done cache-clear and writer-queue splits
(`src/settings/cache/tests/clear.rs`, `writer_queue.rs`) left these report pins in `tests.rs`.
Pending changes touch `src/apple_music/rest/tests/library.rs`, `src/settings/tests.rs`, and
`src/ui/tests/flat_lists_tests.rs`; none edits `src/settings/cache/tests.rs`, its module list, or
the `## Offline browse cache` section of `docs/invariants.md`. Out of scope: the staying report
and behavioural tests, the symlink/privacy tests, production report text in
`src/settings/cache/reports.rs`, and `docs/usage.md`.

**Size.** 175 lines moved verbatim, one module declaration, import trims in the parent, and
eight documentation retargets — no production code and no test logic.

## Done
