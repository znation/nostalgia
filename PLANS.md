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

### Move the socket-path resolution and listener socket-directory tests out of `src/ipc/tests.rs` into a focused `socket_path.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` (1,921 lines) still mixes the resolver's placement rules and the
listener's socket-directory guards with the wire codec and the client and listener transport
tests. Seven adjacent tests share one subject: where the socket path comes from (`socket_path`)
and where `bind` refuses to put it (owner-only creation, a group- or other-writable directory, a
group- or other-searchable directory, and a group-writable ancestor). Give that subject a focused
sibling module and keep shrinking the parent. No production code and no test-body changes.

**Ground truth verified this run.** The seven tests form one contiguous block. It starts at the
`#[test]` immediately above `the_runtime_directory_wins_when_it_is_absolute`, right after the
closing brace of `the_listener_unresolved_socket_path_report_names_the_same_variables`, and ends
at the closing brace of `a_listener_refuses_a_socket_path_through_a_group_writable_ancestor`,
immediately before the `///` doc comment above `fn test_socket_path`. The tests, in source order,
are `the_runtime_directory_wins_when_it_is_absolute`,
`a_relative_or_empty_runtime_directory_falls_back_to_the_settings_file`,
`no_runtime_directory_and_no_settings_path_resolve_no_socket`,
`a_listener_created_socket_directory_is_owner_only`,
`a_listener_refuses_a_socket_directory_other_accounts_can_write`,
`a_listener_refuses_a_socket_directory_other_accounts_can_search`, and
`a_listener_refuses_a_socket_path_through_a_group_writable_ancestor` (about 153 lines), each with
its leading comment; the four listener guards also carry `#[cfg(unix)]`. The block defines no
helper. It calls `socket_path`, `test_socket_path`, `test_socket_path_with_dir_mode`,
`spawn_listener`, `SOCKET_FILE_NAME`, and `crate::test_support::set_mode`, and uses `OsString`,
`Path`, and `PathBuf`; all resolve through the parent's `use super::*;`. The two
`test_socket_path*` helpers stay in `tests.rs` because tests that remain there call them.

**Approach and files.**

1. `src/ipc/tests.rs`: cut the block verbatim from the `#[test]` above
   `the_runtime_directory_wins_when_it_is_absolute` through the closing brace of
   `a_listener_refuses_a_socket_path_through_a_group_writable_ancestor`, keeping every comment,
   `#[cfg(unix)]`, `#[test]`, and body. Leave `test_socket_path`,
   `test_socket_path_with_dir_mode`, and every other test and import in place.
2. Create `src/ipc/tests/socket_path.rs` (a test module, distinct from the production
   `src/ipc/socket_path.rs`): a `//!` doc naming the subject (where the socket path resolves and
   the directory modes `bind` refuses), then `use super::*;`, then the cut block in source order.
3. `src/ipc/tests.rs`: register `mod socket_path;` after `mod remainder_commands;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the four `(in `src/ipc/tests.rs`)` pin bullets naming moved
   tests — `a_listener_created_socket_directory_is_owner_only`,
   `a_listener_refuses_a_socket_directory_other_accounts_can_write`,
   `a_listener_refuses_a_socket_directory_other_accounts_can_search`, and
   `a_listener_refuses_a_socket_path_through_a_group_writable_ancestor` — to
   `src/ipc/tests/socket_path.rs`, and update the three prose "in `src/ipc/tests.rs`" references
   in the same section that name a moved guard test. The
   `a_client_refuses_a_socket_in_a_directory_another_account_can_control` pin, its prose
   reference, and every other pin keep `src/ipc/tests.rs`.

**Acceptance criteria.**

- `src/ipc/tests/socket_path.rs` defines exactly the seven tests above with their comments,
  attributes, inputs, and assertions unchanged; `src/ipc/tests.rs` defines none of them, and its
  diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `ipc::tests::socket_path` with its original leaf
  name; `make test-one TEST=socket_path` runs them and passes; the tests that stay (the client's
  directory refusal, `a_socket_round_trip_delivers_the_mapped_message`, the accept-failure and
  deadline tests, and the parsing tests) still run.
- Behavior is unchanged: an absolute runtime directory places the socket in it; a relative or
  empty runtime directory and a settings-file fallback resolve beside the settings file; `None`
  runtime directory with no absolute settings path resolves no socket; a listener-created socket
  directory is `0700`; and `spawn_listener` refuses a `0o777` directory with
  "writable by group or other accounts", a `0o755` directory with
  "reachable by group or other accounts", and a socket reached through a group-writable ancestor
  with "or a directory above it", leaving no socket behind each time.
- Every Pinned-by bullet naming a moved test cites `src/ipc/tests/socket_path.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the client-refusal pin keeps
  `src/ipc/tests.rs`; the section's prose names the new file for every moved test.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and `src/ipc/`
for these seven test names and `socket_path`: no such module or plan exists. The finished
`failure_reports` split moved the report tests and explicitly left the three resolution tests;
the `remainder_commands` split moved the remainder refusals. The only pending plans touch
`src/ui/tests/window_tests.rs` and `src/apple_music/tests/threads_and_session.rs`. Out of scope:
production code, `a_client_refuses_a_socket_in_a_directory_another_account_can_control`,
`two_launches_replacing_the_same_stale_socket_leave_one_live_listener`, the round-trip and
deadline tests, the parsing tests, and any assertion or wording change.

**Size.** Seven adjacent tests (about 153 lines) moved verbatim into a new sibling module, one
module doc and registration, and four pin retargets plus three prose path updates — no production
code, no test logic, and no helper visibility change.

## Done
