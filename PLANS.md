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

### Move the display and window preference round-trip tests out of `src/settings/tests.rs` into a focused `display_and_window_fields.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` still mixes the per-line preference round trips with the
snapshot, preset, list, and token tests. Five adjacent tests pin one subject: the display choices
(the elapsed/remaining time readout and the visualizer mode with its legacy boolean) and the
window choices (autoscroll, panel visibility, and always-on-top), including how each falls back
when its saved word is malformed or unknown. Move them verbatim into a new sibling
`src/settings/tests/display_and_window_fields.rs`. No production code and no test-body changes;
`to_text_round_trips_every_field`, `from_text_ignores_a_leading_utf8_bom`, `shade_*`, and every
other test stay where they are.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]`
attribute above `time_display_round_trips_both_words_and_ignores_unknown_values`, immediately
after the closing brace of `to_text_round_trips_every_field`, and ends at the closing brace of
`always_on_top_round_trips_and_ignores_malformed_values`, immediately before the `#[test]` above
`from_text_ignores_a_leading_utf8_bom`. In source order the five tests are
`time_display_round_trips_both_words_and_ignores_unknown_values`,
`visualizer_mode_round_trips_and_reads_the_legacy_boolean`,
`autoscroll_round_trips_and_ignores_malformed_values`,
`panel_visibility_round_trips_and_ignores_malformed_values`, and
`always_on_top_round_trips_and_ignores_malformed_values`. The block defines no helper, fixture,
or constant of its own; the tests call only `Settings` and `VisualizerMode`, both of which reach
a sibling through `use super::*;` exactly as `src/settings/tests/bookmarks.rs` does. They do not
use `state_with_every_field_set` or the parent's `saved_playlist` import, which stay in
`src/settings/tests.rs` for the tests that remain.

`docs/invariants.md` names four of the five in `**Pinned by.**` bullets that cite
`src/settings/tests.rs` — `time_display_round_trips_both_words_and_ignores_unknown_values`,
`visualizer_mode_round_trips_and_reads_the_legacy_boolean`,
`panel_visibility_round_trips_and_ignores_malformed_values`, and
`always_on_top_round_trips_and_ignores_malformed_values` — and names the fifth,
`autoscroll_round_trips_and_ignores_malformed_values`, only in the settings persistence prose
that says where the autoscroll choice pinning lives, also citing `src/settings/tests.rs`. No
guarantee wording depends on this file.

**Approach and files.**

1. Create `src/settings/tests/display_and_window_fields.rs`: a `//!` doc naming the subject (the
time readout, visualizer mode, autoscroll, panel visibility, and always-on-top settings fields
and their malformed-value fallbacks), then `use super::*;`, then the five cut tests in source
order with their `#[test]` attributes, inputs, and assertions unchanged.
2. `src/settings/tests.rs`: cut the block, leaving `to_text_round_trips_every_field`,
`from_text_ignores_a_leading_utf8_bom`, `shade_round_trips_and_ignores_malformed_values`,
`state_with_every_field_set`, and every other test and helper in place; remove nothing else from
the file.
3. `src/settings/tests.rs`: register `mod display_and_window_fields;` between `mod bookmarks;` and
`mod line_breaks;`, keeping the one-per-line alphabetical declarations.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that cite `src/settings/tests.rs` for
these tests, and the autoscroll prose mention, to cite
`src/settings/tests/display_and_window_fields.rs`. No guarantee wording changes, and nothing
visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do not
apply.

**Acceptance criteria.**

- `src/settings/tests/display_and_window_fields.rs` defines exactly the five tests above with their
`#[test]` attributes, inputs, and assertions unchanged, in source order;
`src/settings/tests.rs` defines none of them and still defines
`to_text_round_trips_every_field`, `from_text_ignores_a_leading_utf8_bom`,
`shade_round_trips_and_ignores_malformed_values`, `state_with_every_field_set`, and the existing
sibling `mod` declarations, and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under
`settings::tests::display_and_window_fields` with its original leaf name;
`make test-one TEST=display_and_window_fields` runs them and passes, and the tests that stay still
run and pass under `make test-one TEST=from_text_ignores_a_leading_utf8_bom`.
- Every `Pinned by` bullet for a moved test and the autoscroll prose mention cite
`src/settings/tests/display_and_window_fields.rs`, and no remaining bullet cites
`src/settings/tests.rs` for a moved test, so
`every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic,
fixtures, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/` for each of the five test names and for
`display_and_window_fields`: no Planned or Done entry moves these tests, and no such module
exists. The landed `bookmarks`, `line_breaks`, `parse_reports`, `resume_and_notes`, `saved_lists`,
and `window_state` splits took other blocks; the `window_state` entry left panel visibility and
always-on-top explicitly in place, and those five tests have stayed since. The pending
`eq_arguments` and `api_error_cause` feature changes edit `src/cli/tests.rs` and
`src/apple_music/rest/tests/`, and the two in-flight EQ branches edit only the `## Command line`
section of `docs/invariants.md`; the pending `remove_rows` plan adds a browse-tests entry and
edits no settings file. None edits `src/settings/tests.rs` or the settings persistence sections.
Out of scope: production code, the tests that stay, and every other `src/settings/tests.rs`
subject.

**Size.** About 135 lines of tests moved verbatim, one module doc and declaration, and five path
retargets in `docs/invariants.md` — no production code, no test logic, and no fixture change.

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

## Done
