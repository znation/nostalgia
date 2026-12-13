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

### Move the browse-scroll capture and assertion helpers out of `src/ui/tests/support.rs` into a focused `scroll.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/support.rs` (1628 lines) is the UI test suite's shared harness: player
fixtures, settings stores, snapshot asserts, task drivers, and, in one contiguous run, the
browse-list scroll capture with the assertions built on it. Move that run verbatim into a new
child module `src/ui/tests/support/scroll.rs`, keeping every existing `use super::*` call site
compiling through the parent's re-export. No production code, test body, or helper signature
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the doc comment
"The browse-list scroll operations a task emitted: ..." above `#[derive(Default)] pub(super)
struct BrowseScrollEffects`, immediately after the closing brace of `task_outputs`, and ends at
the closing brace of `assert_task_scrolls_nothing`, immediately before the doc comment
"Unwraps the [`Message::BrowseReply`] stamp ..." above `browse_reply`. In source order the twelve
items are `BrowseScrollEffects` (with its `any` impl), `browse_scroll_effects_by`,
`browse_scroll_effects`, `browse_scroll_effects_at`, `browse_scroll_effects_in`,
`assert_task_snaps_browse_list_to`, `assert_task_snaps_browse_list_to_top`,
`assert_task_snaps_browse_list_to_end`, `assert_task_reveals_browse_row`,
`assert_task_scrolls_browse_list_by`, `widget_operation`, and `assert_task_scrolls_nothing`.

The block's only cross-block dependencies stay in the parent: `await_or_timeout` and
`TASK_TIMEOUT` (defined above `task_outputs`), and `BROWSE_LIST_ID`, which reaches `support.rs`
today through `src/ui/tests/mod.rs`'s `use super::views::{BROWSE_LIST_ID, ...}` plus
`support.rs`'s `use super::*;`. Callers reach the moved items through
`src/ui/tests/mod.rs`'s `use support::*;`: `src/ui/tests/scroll_tests.rs` calls the
`assert_task_*` helpers, and `src/ui/tests/jump_file_tests.rs` calls `browse_scroll_effects_by`
directly. No bullet in `docs/invariants.md` names any of the twelve (they are helpers, not
tests; grepped).

**Approach and files.**

1. Create `src/ui/tests/support/scroll.rs`: a `//!` doc naming the subject (capturing which iced
scroll operation a task emits, and asserting it scrolls only the browse list id), then
`use super::super::*;` for the test module's `Task`, `Message`, `iced`, `iced_runtime`, and
`BROWSE_LIST_ID`, then `use super::{TASK_TIMEOUT, await_or_timeout};`, then the twelve cut items
in source order with their doc comments, visibility, signatures, and bodies unchanged.
2. `src/ui/tests/support.rs`: cut the block; add `mod scroll;` and `pub(super) use scroll::*;`
directly after its opening `use super::*;`, so the parent's `use support::*;` keeps exporting
the same names. Leave `await_or_timeout`, `TASK_TIMEOUT`, `drive_task`, `task_output`,
`task_outputs`, `browse_reply`, and every other helper in place.
3. Nothing else: no production code, no test logic, and no `docs/invariants.md`, `docs/usage.md`,
or screenshot changes.

**Acceptance criteria.**

- `src/ui/tests/support/scroll.rs` defines exactly the twelve items above in source order, with
their doc comments, `pub(super)` visibility, signatures, and bodies unchanged;
`src/ui/tests/support.rs` defines none of them, still defines `await_or_timeout`,
`TASK_TIMEOUT`, `drive_task`, `task_output`, `task_outputs`, and `browse_reply`, and its diff
removes nothing beyond the moved block.
- Every test module that calls a moved helper compiles without being edited: `make check` exits
0, and `make test-one TEST=ui::tests::scroll_tests` plus
`make test-one TEST=ui::tests::jump_file_tests` each run and pass.
- `docs/invariants.md`, `docs/usage.md`, production code, the other test modules, the other
support helpers, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for `BrowseScrollEffects`, each
`browse_scroll_effects*`/`assert_task_*`/`widget_operation` name, and `support/scroll`: no
Planned or pending entry splits `support.rs`, and no such submodule exists; the archive's
mentions of `src/ui/tests/support.rs` are earlier moves of fixtures *into* it. The in-flight
row-removal split edits `src/ui/browse/tests.rs`, the API error-cause split edits
`src/apple_music/rest/tests/`, and the pending display/window split edits
`src/settings/tests.rs`; none edits `src/ui/tests/support.rs` or `src/ui/tests/mod.rs`. Out of
scope: the fixtures, snapshot asserts, task drivers, and settings stores that stay.

**Size.** About 265 lines of helpers and doc comments moved verbatim, one module doc, two
`use` lines, and one declaration plus re-export — no production code, no test logic, and no
fixture change.

### Move the response status, read-error, and body-cap tests out of `src/apple_music/rest/tests/transport.rs` into a focused `response_handling.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/transport.rs` (roughly 770 lines after the
`api_error_cause` split) still mixes the HTTP seam's timeouts, deadlines, redirects, and request
signing with one contiguous run that pins what `UreqTransport::get` does with a reply short of
success: how a non-success status is classified, how `Retry-After` is echoed, how a body-read or
send failure is reported, and how the response-size cap rejects oversize replies. Move that run
verbatim into a new sibling `src/apple_music/rest/tests/response_handling.rs`. No production code
and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment above
`a_non_success_status_surfaces_the_api_error_detail` (the comment beginning "`ureq` turns a 4xx/5xx
into a bare `Error::StatusCode`") immediately after the closing brace of
`the_shared_agent_carries_the_documented_transport_settings`, and ends at the closing brace of
`a_text_response_with_invalid_utf8_keeps_the_lossy_replacement`, immediately before the comment
beginning "The transport's success arm." that belongs to `a_successful_response_returns_its_body`.
In source order the seventeen tests are `a_non_success_status_surfaces_the_api_error_detail`,
`a_non_success_status_with_a_blank_api_error_detail_reports_just_the_status`,
`a_404_without_an_api_error_body_is_classified_as_not_found`,
`an_http_401_reply_is_classified_as_an_auth_error_with_todays_message`,
`an_http_403_reply_is_classified_as_an_auth_error_with_todays_message`,
`an_http_500_reply_classifies_as_other`,
`an_http_429_reply_is_classified_as_throttled_with_the_retry_after`,
`an_http_429_without_a_retry_after_classifies_as_throttled_without_the_parenthetical`,
`a_malformed_retry_after_is_not_echoed_into_the_message`,
`a_truncated_response_body_reports_a_read_error`,
`a_non_utf8_response_body_reports_the_url_in_its_read_error`,
`a_failed_request_names_the_url_it_was_sending_to`,
`a_control_character_in_a_failed_url_is_escaped_not_sent_raw`,
`a_compressed_response_larger_than_the_cap_is_rejected`,
`a_response_with_more_wire_bytes_than_the_cap_is_rejected`,
`a_response_of_exactly_the_cap_is_accepted`, and
`a_text_response_with_invalid_utf8_keeps_the_lossy_replacement`.

The block defines one helper of its own, `http_response_with_retry_after` (used only by the three
429 tests), which moves with it, and it uses the parent's `http_response` helper, which stays in
`transport.rs` for the status, success, and method tests that remain; `http_response` therefore
becomes `pub(super)` so the sibling can reach it. `captured_request` and `assert_signed_request`
stay private in `transport.rs` because only tests that remain use them. `transport.rs`'s
`use crate::music_error::AppleMusicErrorKind;` is used only by the moved status and retry tests,
so it moves to the new module; leaving it behind would make it an unused import. The moved tests'
other names (`UreqTransport`, `rest_session`, `serve_one_response`, `serve_one_response_bytes`,
`gzip_zeros`, `gzip_empty_stored_blocks`, `MAX_RESPONSE_BYTES`, `Duration`) all reach a sibling
through `use super::*;`, exactly as `src/apple_music/rest/tests/api_error_cause.rs` does.

`docs/invariants.md` cites `src/apple_music/rest/tests/transport.rs` for sixteen of these tests in
its `**Pinned by.**` bullets: the eight body-read and cap tests, the 401/403/500 classification
tests, the 404 test, and the three retry-after tests plus the second `an_http_500_reply_classifies_as_other`
citation. `a_non_success_status_surfaces_the_api_error_detail` and
`a_non_success_status_with_a_blank_api_error_detail_reports_just_the_status` are not pinned. No
guarantee wording depends on this file.

**Approach and files.**

1. Create `src/apple_music/rest/tests/response_handling.rs`: a `//!` doc naming the subject (what
   `UreqTransport::get` does with a reply short of success — status classification, `Retry-After`,
   read and send failures, and the response-size cap), then `use super::*;`, then
   `use super::transport::http_response;`, then `use crate::music_error::AppleMusicErrorKind;`, then
   `http_response_with_retry_after` and the seventeen cut tests in source order with their comments,
   `#[test]` attributes, inputs, and assertions unchanged.
2. `src/apple_music/rest/tests/transport.rs`: cut the block, leaving the timeout, deadline,
   redirect, agent-config, success, token-signing, and POST/DELETE/PATCH tests in place; mark
   `http_response` `pub(super)` and remove the now-unused `AppleMusicErrorKind` import; remove
   nothing else.
3. `src/apple_music/rest/tests/mod.rs`: register `mod response_handling;` between `mod
   playlist_writes;` and `mod search;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget each `**Pinned by.**` bullet that cites
   `src/apple_music/rest/tests/transport.rs` for a moved test to cite
   `src/apple_music/rest/tests/response_handling.rs`. No guarantee wording changes, and nothing
   visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do
   not apply.

**Acceptance criteria.**

- `src/apple_music/rest/tests/response_handling.rs` defines exactly the seventeen tests above with
  their comments, `#[test]` attributes, inputs, and assertions unchanged, plus
  `http_response_with_retry_after`; `src/apple_music/rest/tests/transport.rs` defines none of the
  seventeen, still defines `http_response`, and its diff removes nothing beyond the moved block,
  the `pub(super)` visibility, and the moved import.
- Test discovery lists each moved test once under
  `apple_music::rest::tests::response_handling` with its original leaf name;
  `make test-one TEST=response_handling` runs them and passes, and the tests that stay still run and
  pass under `make test-one TEST=a_successful_response_returns_its_body`.
- Every `Pinned by` bullet for a moved test cites
  `src/apple_music/rest/tests/response_handling.rs`, and no remaining bullet cites
  `src/apple_music/rest/tests/transport.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
  fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/apple_music/rest/` for `response_handling` and each of the seventeen
names: no entry moves these tests, and no such module exists. The landed `api_error_cause` split
took only the network-free `wire::api_error_cause` block and left this reply-handling run in place.
The pending `remove_rows`, `display_and_window_fields`, and support-`scroll` plans edit
`src/ui/browse/tests.rs`, `src/settings/tests.rs`, and `src/ui/tests/support.rs`; none touches
`src/apple_music/rest/tests/transport.rs` or the transport sections of `docs/invariants.md`. Out of
scope: production code, the timeout/deadline/redirect/signing/method tests that stay, and every
other `src/apple_music/rest/tests/` module.

**Size.** About 390 lines of tests and comments moved verbatim, one module doc and declaration, one
`pub(super)` visibility, one import moved, and sixteen path retargets in `docs/invariants.md` — no
production code, no test logic, and no fixture change.

## Done
