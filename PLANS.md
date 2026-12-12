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

### Bulk-append split, part 1/2: Move the bulk-append panel and failure tests out of `save_list_tests.rs` into `saved_list_bulk_append_tests.rs` (planned 2026-12-12 by the plan role)

**Needs review 2026-12-12 by feature: plan defect — already implemented in merged commit 46330ae8: all six named tests are defined in `src/ui/tests/saved_list_bulk_append_tests.rs`, `signed_in_player_showing_songs` is defined in `src/ui/tests/support.rs`, the module is registered in `src/ui/tests/mod.rs`, and the five `docs/invariants.md` pins name the new file, so there is nothing left to build.**

**Goal.** `src/ui/tests/save_list_tests.rs` still mixes the whole-list append to a saved list —
the `ADD TO LIST` panel's bulk submit, its Apple Music mirror, and the failure repair — with the
save panel, one-song appends, removals, renames, and reorders. Six tests pin one subject: the
bulk submit from the Songs list, its local-only cases, the album- and group-level panel submits,
the failure report, and the failure resync. Move them verbatim so bulk appends read in one
module. The eight album- and artist-append remote-reply tests stay for the sibling part 2/2,
planned next run into this same module. No production code and no test-body changes.

**Approach and files.**

- `src/ui/tests/save_list_tests.rs`: cut the one contiguous block from the comment immediately
  above `a_signed_in_bulk_append_posts_every_id_in_one_request` through the closing brace of
  `a_failed_bulk_append_resyncs_the_mirrored_lists_copy_once`, immediately before the comment
  above `an_album_append_remote_reply_appends_every_album_id_in_order`. It holds these
  six tests in source order: `a_signed_in_bulk_append_posts_every_id_in_one_request`,
  `a_bulk_append_to_an_unmirrored_or_signed_out_list_sends_no_request`,
  `an_album_append_panel_submits_every_album_id_in_order`,
  `a_group_append_panel_submits_every_group_id_in_order`,
  `bulk_append_failure_report_names_the_list_count_and_cause`, and
  `a_failed_bulk_append_resyncs_the_mirrored_lists_copy_once`.
- `src/ui/tests/support.rs`: move `signed_in_player_showing_songs` here from
  `save_list_tests.rs`, with its `///` doc and signature, marked `pub(super)` and placed beside
  `player_showing_songs`. Tests that stay in `save_list_tests.rs` already call it as well as the
  moved six. It calls `signed_in_player_with`: if that fixture is still defined in
  `save_list_tests.rs` (the mirrored-removal split may still be in flight), move it here too,
  with its comment block and `///` doc, marked `pub(super)`; if it already lives here, leave it.
  Either way it is defined once, in `support.rs`. `support::*` is glob-imported, so call sites
  keep their unqualified names.
- New `src/ui/tests/saved_list_bulk_append_tests.rs`: a one-line `//!` doc naming the panel's
  whole-list submit, its one mirrored request, and the failure repair, then `use super::*;`
  followed by the moved block in source order. Every name the block uses (`StubTransport`,
  `group_by_genre`, `CurrentView`, `Message`, `update`, `handlers::save_list`, `task_output`,
  and `futures::executor::block_on`) resolves through it.
- `src/ui/tests/mod.rs`: register `mod saved_list_bulk_append_tests;` before
  `mod saved_list_delete_tests;`.
- `docs/invariants.md`: retarget the five `(in `src/ui/tests/save_list_tests.rs`)` pin lines
  naming a moved test — `an_album_append_panel_submits_every_album_id_in_order` and the four
  bulk-append pins in `## Saved playlists` — to
  `(in `src/ui/tests/saved_list_bulk_append_tests.rs`)`. The prose mention of
  `a_group_append_panel_submits_every_group_id_in_order` names no file and stays.

**Files touched.** `src/ui/tests/save_list_tests.rs`, `src/ui/tests/support.rs`,
`src/ui/tests/saved_list_bulk_append_tests.rs`, `src/ui/tests/mod.rs`, `docs/invariants.md`,
and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/save_list_tests.rs` defines none of the six listed tests, and
  `src/ui/tests/saved_list_bulk_append_tests.rs` defines all six with their comments, `#[test]`
  attributes, inputs, and assertions unchanged; the diff removes nothing else from
  `save_list_tests.rs` beyond the moved helper fixture(s).
- `signed_in_player_showing_songs` is defined once, in `support.rs`, and the tests that stay in
  `save_list_tests.rs` still compile and pass using it.
- Test discovery lists the six tests under `ui::tests::saved_list_bulk_append_tests`; the two
  panel tests run and pass with `make test-one TEST=append_panel_submits`, and the four
  bulk-append tests run and pass with `make test-one TEST=bulk_append`; the suite stays green.
- Behavior is unchanged: submitting the panel for a signed-in mirrored list sends exactly one
  POST to the list's tracks endpoint carrying the appended ids in showing order and records no
  new id on success; an unmirrored list or signed-out player sends no request; album- and
  group-level adds open the panel and submit the same bulk path in order; the failure report
  still reads `appending 3 songs to saved playlist "Mix" failed: HTTP 403: Forbidden`; and a
  failed bulk append resyncs the mirrored copy once, keeping the stored ids and old id.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/saved_list_bulk_append_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`src/ui/tests/`, and `docs/invariants.md` for the six test names and
`saved_list_bulk_append_tests`: the original bulk-append feature plan in `PLANS-DONE.md` added
these tests but no plan moves them; the two in-flight saved-list splits list the bulk-append
tests as out of scope; no module named `saved_list_bulk_append_tests` exists. Out of scope:
production code, the eight album- and artist-append remote-reply tests (part 2/2), the
one-song append tests, and the save-panel tests.

**Size.** Six tests (about 335 lines) moved verbatim, one helper fixture (about 8 lines) relocated
to `support.rs`, one module registration, and five documentation pins — no production code and
no test logic.

### Move the remote-control failure-report tests out of `src/ipc/tests.rs` into `failure_reports.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` (2,922 lines) mixes the wire protocol, the socket path resolver, the
client's failure reports, and the listener's transport and socket-directory guards. Ten tests pin
one subject: the messages remote control prints when a command is refused, unanswered,
unreachable, unsafe, oversized, or cannot resolve a socket path, and when a second listener
refuses a path. Move them verbatim into `src/ipc/tests/failure_reports.rs` so the failure text
reads in one place. No production code and no test-body changes.

**Approach and files.**

- `src/ipc/tests.rs`: cut the one contiguous block from the `#[test]` immediately above
  `a_reply_other_than_acceptance_is_reported_as_refused` through the closing brace of
  `the_listener_unresolved_socket_path_report_names_the_same_variables`, immediately before the
  `#[test]` above `the_runtime_directory_wins_when_it_is_absolute`. It holds these ten tests in
  source order: `a_reply_other_than_acceptance_is_reported_as_refused`,
  `a_refusal_reason_escapes_terminal_controls`,
  `a_refusal_report_does_not_claim_no_player_answered`,
  `an_unsafe_destination_report_does_not_claim_no_player_answered`,
  `an_unreachable_report_names_the_socket_and_the_io_error`,
  `an_unanswered_report_names_the_socket_and_says_the_command_may_have_run`,
  `a_client_failure_report_escapes_terminal_controls_in_the_socket_path`,
  `a_duplicate_listener_error_escapes_terminal_controls_in_the_socket_path`,
  `the_unresolved_socket_path_report_names_the_variables_that_resolve_one`, and
  `the_listener_unresolved_socket_path_report_names_the_same_variables`. Add `mod failure_reports;`
  beside the existing imports and change the module's first `//!` line to "Tests for the
  remote-control protocol, socket path, client transport, and listener transport." The three
  `socket_path` resolution tests (`the_runtime_directory_wins_when_it_is_absolute`,
  `a_relative_or_empty_runtime_directory_falls_back_to_the_settings_file`, and
  `no_runtime_directory_and_no_settings_path_resolve_no_socket`) and every listener-transport,
  socket-directory security, client-transport, and parsing test stay in `tests.rs`.
- New `src/ipc/tests/failure_reports.rs`: a `//!` doc naming the refused, unanswered, unreachable,
  unsafe, oversized, unresolved-path, and duplicate-listener reports, then `use super::*;`
  followed by the moved block in source order. Every name the block uses (`refusal`, `SendFailure`,
  `MAX_COMMAND_BYTES`, `socket_path`, `spawn_listener`, `unresolved_socket_path_report`,
  `listener_unresolved_socket_path_report`, `test_socket_path`, and `Path`) resolves through the
  parent's imports, so the module needs no other import.
- `docs/invariants.md`: retarget the nine `(in `src/ipc/tests.rs`)` pin lines naming a moved test —
  `a_client_failure_report_escapes_terminal_controls_in_the_socket_path`,
  `a_duplicate_listener_error_escapes_terminal_controls_in_the_socket_path`,
  `a_reply_other_than_acceptance_is_reported_as_refused`,
  `a_refusal_reason_escapes_terminal_controls`,
  `a_refusal_report_does_not_claim_no_player_answered`,
  `an_unreachable_report_names_the_socket_and_the_io_error`,
  `the_unresolved_socket_path_report_names_the_variables_that_resolve_one`,
  `the_listener_unresolved_socket_path_report_names_the_same_variables`, and
  `an_unanswered_report_names_the_socket_and_says_the_command_may_have_run` — to
  `(in `src/ipc/tests/failure_reports.rs`)`. `an_unsafe_destination_report_does_not_claim_no_player_answered`
  has no pin. Leave every pin naming a test that stays.

**Files touched.** `src/ipc/tests.rs`, new `src/ipc/tests/failure_reports.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ipc/tests.rs` defines none of the ten listed test functions, and
  `src/ipc/tests/failure_reports.rs` defines all ten with their comments, `#[test]` and
  `#[cfg(unix)]` attributes, inputs, and assertions unchanged; the diff removes nothing else from
  `tests.rs` beyond that block.
- Test discovery lists the ten tests under `ipc::tests::failure_reports`;
  `make test-one TEST=unresolved_socket_path_report` runs and passes both unresolved-path tests;
  `make test-one TEST=escapes_terminal_controls_in_the_socket_path` runs and passes both escape
  tests; the suite stays green.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ipc/tests/failure_reports.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- Behavior is unchanged: a reply other than `ok …` is reported as refused; an unreachable player
  reports that no running player answered, an unanswered command reports that it may still have
  been applied, and an unsafe destination reports that the send was refused; control and
  direction-override characters in a reply or socket path are escaped rather than printed raw,
  including in the oversized failure variant; and both unresolved-path reports name
  `XDG_RUNTIME_DIR`, `NOSTALGIA_SETTINGS_PATH`, `XDG_CONFIG_HOME`, and `HOME`.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, `src/ipc/`,
and `docs/invariants.md` for the ten test names, `failure_reports`, and `src/ipc/tests`: no
planned, finished, or in-flight change moves these tests; the two in-flight plans are saved-list
test splits in other files and the in-flight bug is audio. No `src/ipc/tests/` directory or
`failure_reports` module exists. Out of scope: production code, the socket-path resolution tests
that stay, and the listener-transport, socket-directory security, client-transport, protocol
parsing, and UI tests.

**Size.** Ten tests (about 173 lines) moved verbatim, one module registration, one module doc,
and nine documentation pins — no production code and no test logic.

### Bulk-append split, part 2/2: Move the album- and artist-append remote-reply tests out of `save_list_tests.rs` into `saved_list_bulk_append_tests.rs` (planned 2026-12-12 by the plan role, "requires part 1/2 landed")

**Goal.** The last subject still mixed into `src/ui/tests/save_list_tests.rs` is the remote
reply half of adding an album's or an artist's songs to a saved list: what happens when the
fetched ids arrive. Eight tests pin it — four for album replies and four for artist replies.
Move them verbatim into `src/ui/tests/saved_list_bulk_append_tests.rs`, the module part 1/2
creates for the bulk append, so the whole append subject reads in one place. No production
code and no test-body changes.

**Approach and files.**

- `src/ui/tests/save_list_tests.rs`: cut the contiguous tail block from the comment immediately
  above `an_album_append_remote_reply_appends_every_album_id_in_order` through the closing brace
  of `an_artist_append_remote_reply_mirrors_one_bulk_request`, which ends the file. It holds
  these eight tests in source order: `an_album_append_remote_reply_appends_every_album_id_in_order`,
  `an_album_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty`,
  `an_album_append_remote_reply_drops_a_renamed_list_or_a_changed_session`,
  `an_album_append_remote_reply_mirrors_one_bulk_request`,
  `an_artist_append_remote_reply_appends_every_artist_id_in_order`,
  `an_artist_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty`,
  `an_artist_append_remote_reply_drops_a_renamed_list_or_a_changed_session`, and
  `an_artist_append_remote_reply_mirrors_one_bulk_request`.
- `src/ui/tests/saved_list_bulk_append_tests.rs`: append the moved block after part 1/2's six
  tests, keeping the existing `use super::*;`; every name the block uses (`test_player`,
  `signed_in_player_with`, `second_album_songs`, `stepping_songs`, `StubTransport`, `Message`,
  `update`, `task_output`, and `futures::executor::block_on`) resolves through it. Widen the
  module's `//!` doc so it names the album- and artist-level remote replies as well as the
  panel's bulk submit and failure repair.
- `docs/invariants.md`: retarget the four `an_album_append_remote_reply_*`
  `(in `src/ui/tests/save_list_tests.rs`)` pin lines under `## Saved playlists` to
  `(in `src/ui/tests/saved_list_bulk_append_tests.rs`)`. The four artist tests carry no pin line,
  and the surrounding guarantee prose stays unchanged.
- No `src/ui/tests/mod.rs` change: part 1/2 registers the module. No fixture moves: all the
  shared helpers the block calls already live in `support.rs` or `crate::test_support`.

**Files touched.** `src/ui/tests/save_list_tests.rs`, `src/ui/tests/saved_list_bulk_append_tests.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/save_list_tests.rs` defines none of the eight listed tests, and
  `src/ui/tests/saved_list_bulk_append_tests.rs` defines all eight with their comments, `#[test]`
  attributes, inputs, and assertions unchanged; the diff removes nothing else from
  `save_list_tests.rs`.
- Test discovery lists the eight tests under `ui::tests::saved_list_bulk_append_tests`;
  `make test-one TEST=album_append_remote_reply` and
  `make test-one TEST=artist_append_remote_reply` each run and pass their four tests; the suite
  stays green.
- Behavior is unchanged: an album reply appends every fetched id, in album order, after the
  list's earlier ids, without opening the panel or touching the view, its rows, or another saved
  list; a duplicate id appends another copy and an empty reply changes nothing; a reply naming a
  list renamed away or carrying a superseded session appends nothing; a signed-in mirrored list
  receives exactly one bulk POST of the album ids in order while a signed-out or unmirrored list
  appends locally and sends no request; and the artist replies do the same for the artist fetch's
  album order.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/ui/tests/saved_list_bulk_append_tests.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`src/ui/tests/`, and `docs/invariants.md` for the eight test names and
`saved_list_bulk_append_tests`: the original bulk-append feature plan in `PLANS-DONE.md` added
all eight but no entry moves them; part 1/2 names these eight as its out-of-scope part 2/2; no
other plan or module covers them. Out of scope: production code, every other saved-list test,
and the module's existing six tests.

**Size.** Eight tests (about 477 lines) moved verbatim, one module-doc line widened, and four
documentation pins — no production code and no test logic.

### Move the file-store report-text tests out of `src/settings/file_store/tests.rs` into a focused `report_text.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/file_store/tests.rs` (2,067 lines) mixes four subjects: where the
settings file lives, the text each failed settings read or write prints, when a save refuses to
destroy a file it could not read, and the lock/merge behaviour. Twelve tests pin the second
subject: the wording of the reports `file_store::reports` builds and the message that accompanies
a failed read. Move them verbatim into a focused module so the diagnostics text reads in one
place. No production code and no test-body changes.

**Approach and files.**

- `src/settings/file_store/tests.rs`: cut the one contiguous block from the `#[test]` immediately
  above `read_failure_message_names_the_path_except_for_a_missing_file` through the closing brace
  of `the_disabled_persistence_report_matches_an_unresolvable_environment`, which is immediately
  followed by the comment above `store_after_failed_read`. It holds these twelve tests in source
  order: `read_failure_message_names_the_path_except_for_a_missing_file`,
  `unreadable_settings_save_report_names_the_file_and_the_recovery`,
  `settings_dir_create_report_names_the_directory_and_the_recovery`,
  `unsafe_settings_dir_report_names_the_directory_and_the_recovery`,
  `unsafe_settings_load_report_names_the_directory_and_the_recovery`,
  `foreign_settings_load_report_names_the_link_and_the_recovery`,
  `settings_lock_failure_report_names_the_file_the_cause_and_the_loss`,
  `foreign_settings_symlink_report_names_the_link_and_the_recovery`,
  `settings_write_report_names_the_file_and_the_recovery`,
  `settings_write_report_escapes_terminal_controls_in_the_path`,
  `disabled_persistence_report_names_the_variables_and_the_recovery`, and
  `the_disabled_persistence_report_matches_an_unresolvable_environment`. The block carries no
  helper function; the `store_after_failed_read` fixture stays behind for the tests that use it.
- `src/settings/file_store/tests.rs`: register `mod report_text;` after the file's `//!` doc block,
  before `use super::*;`.
- New `src/settings/file_store/tests/report_text.rs`: a one-line `//!` doc naming the user-facing
  report text and the failed-read path message, then `use super::*;` followed by the moved block
  in source order. Every name the block uses (`Path`, `PathBuf`, `OsString`, `FileStore`,
  `read_failure_message`, `unreadable_settings_save_report`, `settings_dir_create_report`,
  `unsafe_settings_dir_report`, `unsafe_settings_load_report`, `foreign_settings_load_report`,
  `settings_lock_failure_report`, `foreign_settings_symlink_report`, `settings_write_report`, and
  `disabled_persistence_report`) resolves through that glob from the file-store test module's own
  `use super::*;`; no other fixture moves.
- `docs/invariants.md`: retarget the eight pinned-by lines that name a moved test —
  `unreadable_settings_save_report_names_the_file_and_the_recovery`,
  `disabled_persistence_report_names_the_variables_and_the_recovery`,
  `settings_dir_create_report_names_the_directory_and_the_recovery`,
  `unsafe_settings_dir_report_names_the_directory_and_the_recovery`,
  `foreign_settings_symlink_report_names_the_link_and_the_recovery`,
  `settings_write_report_names_the_file_and_the_recovery`,
  `settings_write_report_escapes_terminal_controls_in_the_path`, and
  `the_disabled_persistence_report_matches_an_unresolvable_environment` — from
  `(in `src/settings/file_store/tests.rs`)` to
  `(in `src/settings/file_store/tests/report_text.rs`)`. The prose mentions of
  `unsafe_settings_dir_report_names_the_directory_and_the_recovery` and
  `foreign_settings_symlink_report_names_the_link_and_the_recovery` that name no file stay.

**Files touched.** `src/settings/file_store/tests.rs`,
`src/settings/file_store/tests/report_text.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/settings/file_store/tests.rs` defines none of the twelve listed tests, and
  `src/settings/file_store/tests/report_text.rs` defines all twelve with their comments,
  `#[test]` attributes, inputs, and assertions unchanged; the diff removes nothing else from
  `tests.rs` beyond the moved block.
- Test discovery lists the twelve tests under `settings::file_store::tests::report_text`;
  `make test-one TEST=report` runs them and passes; the suite stays green.
- The text is unchanged: a `StorageFull` save report still names the file, `No space left on
  device`, and `lost at the next launch`; a path carrying terminal controls still reports
  `\u{1b}[31m\n` and neither the raw escape nor a raw newline; and `read_failure_message` still
  returns `None` for a missing file while a permission error yields a message naming the path
  and `using defaults`.
- Every pinned-by line naming a moved test in `docs/invariants.md` cites
  `src/settings/file_store/tests/report_text.rs`, so the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `src/settings/file_store/tests.rs`,
and `docs/invariants.md` for the twelve test names and `report_text`: the settings parse-report
plan in `PLANS-DONE.md` moved different tests out of `src/settings/tests.rs`, no plan moves any
of these twelve, and no `src/settings/file_store/tests/` directory exists. Out of scope:
production code and the path-resolution, overwrite-refusal, lock, and merge tests that stay in
`tests.rs`.

**Size.** Twelve tests (about 190 lines) moved verbatim, one module registration, one module doc,
and eight documentation pins — no production code and no test logic.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
