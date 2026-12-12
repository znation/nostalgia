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

### Move the startup browser-flow tests out of `src/apple_music/tests/threads_and_session.rs` into a focused `startup_browser_flow.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/threads_and_session.rs` (870 lines) mixes session storage,
re-authentication, and the launch's browser flow. The browser flow is one subject: what the
startup does with the cached rows and a saved sign-in, and which line it reports when it skips or
reuses one. Give that group a focused sibling module and leave the session and re-sign-in tests
where they are. No production code and no test-body changes.

**Ground truth verified this run.** The five tests form one contiguous block. It starts at the
module-level `use crate::test_support::scratch_dir as startup_cache_scratch;` immediately after
the closing brace of `a_sign_in_thread_that_cannot_start_is_reported_through_the_reporter_seam`,
and ends at the closing brace of
`an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs`, immediately before the
comment above `sign_in_again_with_stores_the_fresh_session_over_the_stale_one`. The tests, in
source order, are `the_startup_browser_flow_drops_the_cached_rows_before_it_starts`,
`a_reused_saved_sign_in_keeps_the_cached_rows`,
`a_skipped_startup_sign_in_names_its_reason_through_the_reporter_seam`,
`a_reused_saved_sign_in_is_reported_through_the_reporter_seam`, and
`an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs` (about 197 lines with
their comments). The block defines no helper function; the `scratch_dir` alias is its only
module-level `use`, and both tests that call it are inside the block. Every other `fn` in the
file is a test, so nothing else moves. The names it uses — `init_service_with`, `AppState`,
`AudioOutput`, `SilentOutput`, `RecordingReporter`, `ReportChannel`, `rest_session`, and
`crate::settings::cache::BrowseCache` — arrive through `src/apple_music/tests/mod.rs`'s globs,
exactly as they do in the sibling test modules.

**Approach and files.**

1. `src/apple_music/tests/threads_and_session.rs`: cut the block from the `scratch_dir` alias
   through the closing brace of `an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs`,
   keeping every leading comment, doc comment, and `#[test]` attribute. Leave every other test,
   comment, and import in place; no visibility changes.
2. Create `src/apple_music/tests/startup_browser_flow.rs`: a `//!` doc naming the subject (what
   the startup browser flow does to the cached rows and the saved sign-in, and which line it
   reports), then `use super::*;`, then
   `use crate::test_support::scratch_dir as startup_cache_scratch;`, then the cut block verbatim.
3. `src/apple_music/tests/mod.rs`: register `mod startup_browser_flow;` after
   `mod threads_and_session;`, matching the sibling modules' one-per-line style.
4. `docs/invariants.md`: retarget the five Pinned-by bullets that name a moved test from
   `src/apple_music/tests/threads_and_session.rs` to
   `src/apple_music/tests/startup_browser_flow.rs`: in `## Offline browse cache` the bullets for
   `the_startup_browser_flow_drops_the_cached_rows_before_it_starts` and
   `a_reused_saved_sign_in_keeps_the_cached_rows`; in `## Service failure reporting` the bullets
   for `a_skipped_startup_sign_in_names_its_reason_through_the_reporter_seam`,
   `a_reused_saved_sign_in_is_reported_through_the_reporter_seam`, and
   `an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs`. Only those five
   `(in <file>)` bullets change; prose citations and archive history are untouched.

**Acceptance criteria.**

- `src/apple_music/tests/startup_browser_flow.rs` defines exactly the five tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/apple_music/tests/threads_and_session.rs` defines none of them; the parent's diff removes
  nothing else beyond the moved block and the alias it no longer uses.
- Test discovery lists each moved test once under
  `apple_music::tests::startup_browser_flow` with its original leaf name; `make test-one
  TEST=startup_browser_flow` runs them and passes; the tests that stay, including
  `a_sign_in_thread_that_cannot_start_is_reported_through_the_reporter_seam` and the
  `sign_in_again_*` group, still run.
- Behavior is unchanged: before the startup browser flow starts, the previous account's cache
  file is cleared to an empty object and the injected starter sees that from inside the flow; a
  reused saved sign-in leaves the cached rows intact; a skipped startup sign-in names its reason
  through the reporter; a reused saved sign-in is reported through the reporter; a malformed
  saved token is reported and the browser flow still runs without storing a session.
- Every Pinned-by bullet naming a moved test cites
  `src/apple_music/tests/startup_browser_flow.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `threads_and_session.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/tests/` for the five test names and `startup_browser_flow`: no such module
exists and no plan moves these tests. The finished `song_resolution.rs` split took the song-id
lookup tests out of `browse_rest.rs`, a different file, and no finished entry names
`threads_and_session.rs` as a split subject. No pending plan edits this file this run. Out of
scope: production code, the session-storage and re-authentication tests, the startup-token and
`init_service` tests, the shared helpers in `src/apple_music/tests/mod.rs`, and any assertion or
wording change.

**Size.** Five adjacent tests plus their comments (about 197 lines) moved verbatim, one module
doc, one registration, one moved `use` alias, and five documentation retargets — no production
code, no test logic, and no helper visibility change.

## Done
