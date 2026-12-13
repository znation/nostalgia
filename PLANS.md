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

### Move the opener reaping tests out of `src/music_kit_auth/tests/opener.rs` into a focused `reaper.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/music_kit_auth/tests/opener.rs` is a 321-line test module covering two subjects: the
reaper that waits on the spawned browser opener, and `spawn_opener` plus its `AUTH_TIMEOUT` value.
Move the reaping subject — the two shared helpers `assert_child_is_reaped` and `reap_exit_code` and
the eight reaping tests — into a new sibling `reaper.rs`, leaving the three spawn/timeout tests in
`opener.rs`. No production code and no assertion changes.

**Ground truth verified this run.** `src/music_kit_auth/tests/opener.rs` starts with
`use super::*;`, then `assert_child_is_reaped` (`#[cfg(target_os = "linux")]`), the reaping test
`reap_in_background_reaps_the_child`, `reap_exit_code` (`#[cfg(unix)]`), and the reaping tests
`a_nonzero_opener_exit_is_reported`, `a_successful_opener_exit_is_not_reported`,
`a_hung_opener_is_killed_and_reported`, `a_reaper_thread_spawn_failure_kills_the_opener_and_is_reported`,
`a_failed_reap_poll_kills_the_opener_and_reports_the_cause`,
`a_failed_opener_kill_is_reported_before_waiting_for_the_child`, and
`spawn_reaper_names_its_work_thread`, each with its preceding rationale comment and `#[cfg]`
attribute. The remaining tests are `auth_timeout_is_the_documented_five_minutes`,
`spawn_opener_names_the_missing_program_in_its_error`, and
`spawn_opener_runs_the_program_with_each_argument_intact`. `src/music_kit_auth/tests/mod.rs`
declares `mod opener;` between `mod http_request;` and `mod server;`, and no other test module
uses `assert_child_is_reaped` or `reap_exit_code` (grepped). `docs/invariants.md` names no test in
this file, and no file outside PLANS.md/BUGS.md record prose contains the full path
`src/music_kit_auth/tests/opener.rs` (grepped with `git grep -n -F`).

**Approach and files.**

1. Create `src/music_kit_auth/tests/reaper.rs`: `use super::*;`, then move
   `assert_child_is_reaped`, `reap_exit_code`, and the eight reaping tests above in source order,
   keeping each test's preceding comment, its `#[cfg]`/`#[test]` attributes, its body, and its
   assertions unchanged, with one blank line between items.
2. `src/music_kit_auth/tests/opener.rs`: keep `use super::*;` and the three spawn/timeout tests
   above with their comments and attributes unchanged; remove the two helpers and the eight
   reaping tests. Nothing else in the file changes.
3. `src/music_kit_auth/tests/mod.rs`: add `mod reaper;` immediately after `mod opener;` and before
   `mod server;`, keeping the one-per-line alphabetical list.
4. Nothing else: no production `src/music_kit_auth/` module, no `docs/invariants.md`, no
   `docs/usage.md`, no screenshot, and no other test module changes.

**Files touched.** `src/music_kit_auth/tests/opener.rs`,
`src/music_kit_auth/tests/reaper.rs`, `src/music_kit_auth/tests/mod.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/music_kit_auth/tests/reaper.rs` defines the eight reaping tests and the two helpers, and
  `src/music_kit_auth/tests/opener.rs` defines only the three spawn/timeout tests; every moved
  test keeps its `#[cfg]`/`#[test]` gating, rationale comment, body, and assertions exactly, with
  no test, helper, or assertion added or dropped.
- `make test-one TEST=reaper` lists and passes `reap_in_background_reaps_the_child`,
  `a_nonzero_opener_exit_is_reported`, `a_successful_opener_exit_is_not_reported`,
  `a_hung_opener_is_killed_and_reported`,
  `a_reaper_thread_spawn_failure_kills_the_opener_and_is_reported`,
  `a_failed_reap_poll_kills_the_opener_and_reports_the_cause`,
  `a_failed_opener_kill_is_reported_before_waiting_for_the_child`, and
  `spawn_reaper_names_its_work_thread`; `make test-one TEST=spawn_opener` lists and passes
  `spawn_opener_names_the_missing_program_in_its_error` and
  `spawn_opener_runs_the_program_with_each_argument_intact`; `make test-one TEST=auth_timeout`
  passes `auth_timeout_is_the_documented_five_minutes`.
- Behavior is unchanged: `a_nonzero_opener_exit_is_reported` still receives a report naming the
  opener and the exit status `3`, `a_hung_opener_is_killed_and_reported` still receives a report
  containing `did not exit` and leaves no `/proc` entry for the child, and
  `spawn_opener_names_the_missing_program_in_its_error` still names the missing program.
- `make check` exits 0; production code, `docs/`, screenshots, and the other
  `src/music_kit_auth/tests/` modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/music_kit_auth/` for `opener.rs`, `reaper`, and the moved test
names: no Planned or pending entry splits this module and no `reaper.rs` exists. The pending
album/whole-library plan edits `src/apple_music/tests/browse_rest.rs` and the waiting
`extra_arguments_valued` plan edits `src/cli/tests/`, so neither touches this file. Out of scope:
the production opener in `src/music_kit_auth/opener.rs`, moving `auth_timeout_is_the_documented_five_minutes`
to `authorize.rs`, and every other test module.

**Size.** About 260 lines (two helpers and eight tests) move to the new module, about 60 lines
remain in `opener.rs`, plus one module declaration — no production code and no assertion change.

## Done
