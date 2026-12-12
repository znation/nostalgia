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

### Move the IPC connection I/O tests out of `src/ipc/tests.rs` into a focused `connection_io.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` still mixes the wire round-trip, command mapping, and parser tests with
the listener and client connection tests. The eleven `#[cfg(unix)]` tests that exercise a real socket —
the acceptance round trip, accept-failure backoff, the client's send/read deadlines, the reply cap,
reply and refusal reporting, and the stale-socket launch race — form one subject: connection I/O.
Move them verbatim into `src/ipc/tests/connection_io.rs` and leave every other test, import, and
helper in `src/ipc/tests.rs`.

**Ground truth verified this run.** The eleven tests are one contiguous block. It starts at the
`#[cfg(unix)]` immediately above `a_socket_round_trip_delivers_the_mapped_message`, right after the
closing brace of `fn test_socket_path_with_dir_mode`, and ends at the closing brace of
`two_launches_replacing_the_same_stale_socket_leave_one_live_listener` at end of file. In source
order they are `a_socket_round_trip_delivers_the_mapped_message`,
`an_accept_failure_reports_once_per_streak_and_pauses_before_retrying`,
`a_slow_client_is_bounded_by_one_deadline_for_the_whole_line`,
`a_byte_dripping_reply_is_bounded_by_one_client_deadline`,
`an_unreadable_reply_is_reported_as_unanswered_not_as_no_player`,
`a_reply_that_fills_the_cap_without_a_newline_is_unanswered`,
`a_client_refuses_a_socket_in_a_directory_another_account_can_control`,
`a_garbled_line_gets_an_error_reply_and_delivers_nothing`,
`a_refusal_from_a_running_player_is_not_reported_as_no_player`,
`sending_with_no_listener_is_an_error`, and
`two_launches_replacing_the_same_stale_socket_leave_one_live_listener` (about 369 lines), each with
its leading comment. The block defines no helper. It calls `test_socket_path`,
`test_socket_path_with_dir_mode`, `spawn_listener`, `send`, `SendFailure`, `Command`, `Message`, and
`SOCKET_FILE_NAME`; all resolve through the parent's `use super::*;`. The two `test_socket_path*`
helpers stay in `tests.rs`: `a_command_line_over_the_cap_is_refused`,
`a_command_line_over_the_cap_is_refused_before_connecting`,
`a_long_play_url_round_trips_through_the_listener`, and
`a_quit_command_is_acknowledged_and_reaches_the_player` still call them, as does
`src/ipc/tests/socket_path.rs`.

**Approach and files.**

1. `src/ipc/tests.rs`: cut the block verbatim, keeping every comment, `#[cfg(unix)]`, `#[test]`,
   and body. Leave the two helpers and every other test and import in place.
2. Create `src/ipc/tests/connection_io.rs`: a `//!` doc naming the subject (the listener's accept
   loop and the client's send/read deadlines, framing, and failure reports), then `use super::*;`,
   then the cut block in source order.
3. `src/ipc/tests.rs`: register `mod connection_io;` before `mod failure_reports;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the Pinned-by bullets that name moved tests from
   `src/ipc/tests.rs` to `src/ipc/tests/connection_io.rs` —
   `a_client_refuses_a_socket_in_a_directory_another_account_can_control` (both its bullet and the
   prose reference in the `## Settings persistence` section that names it),
   `two_launches_replacing_the_same_stale_socket_leave_one_live_listener`,
   `a_refusal_from_a_running_player_is_not_reported_as_no_player`,
   `sending_with_no_listener_is_an_error`,
   `an_accept_failure_reports_once_per_streak_and_pauses_before_retrying`,
   `a_slow_client_is_bounded_by_one_deadline_for_the_whole_line`,
   `a_byte_dripping_reply_is_bounded_by_one_client_deadline`,
   `an_unreadable_reply_is_reported_as_unanswered_not_as_no_player`, and
   `a_reply_that_fills_the_cap_without_a_newline_is_unanswered`. The
   `an_accepted_reply_is_not_a_refusal` bullet, which stays in `src/ipc/tests.rs`, keeps its path.

**Acceptance criteria.**

- `src/ipc/tests/connection_io.rs` defines exactly the eleven tests above with their comments,
  attributes, inputs, and assertions unchanged; `src/ipc/tests.rs` defines none of them, and its
  diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `ipc::tests::connection_io` with its original leaf
  name; `make test-one TEST=connection_io` runs them and passes; the tests that stay in
  `src/ipc/tests.rs` and `src/ipc/tests/socket_path.rs` still run and pass.
- Every Pinned-by bullet naming a moved test cites `src/ipc/tests/connection_io.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the section prose names the new
  file for the moved client refusal; the unmoved `an_accepted_reply_is_not_a_refusal` pin keeps
  `src/ipc/tests.rs`.
- `make check` exits 0; no production code, `docs/usage.md`, or test logic changes.

**Size.** 369 lines of tests moved verbatim, one module doc and declaration, and ten documentation
retargets — no production code, no test logic, and no fixture change.

## Done
