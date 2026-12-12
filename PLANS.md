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
