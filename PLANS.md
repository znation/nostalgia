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

### Move the `pledit.txt` and `viscolor.txt` color-table parsing tests out of `src/skin/tests.rs` into a focused `color_tables.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/skin/tests.rs` mixes pack loading, bounded loads, path canonicalization, pack
limits, and the color-table parsers. One contiguous run of six tests pins a single subject: how
`PlaylistColors::parse` scopes the `pledit.txt` `[Text]` section and reads its keys and color
grammar, and how `parse_viscolor` keeps each well-formed `viscolor.txt` row. Move the run verbatim
into a new `src/skin/tests/color_tables.rs`, beside `bmp_validation.rs`. No production code and no
test logic changes.

**Ground truth verified this run.** The run is contiguous. It starts at the subject comment
`The color tables are only reached through a pack load in the tests above, so` / `these call the
parsers directly to pin section scoping and the color grammar.` immediately after the closing
brace of `a_pack_with_only_main_bmp_has_empty_optional_tables`, and ends at the closing brace of
`viscolor_keeps_each_color_line_and_skips_the_rest`, immediately before the `#[test]` above
`reads_a_pack_from_the_path_it_is_given`. In source order the six tests are
`playlist_colors_stop_at_a_section_other_than_text`,
`playlist_colors_read_a_later_text_section_after_another`,
`playlist_colors_match_the_text_header_and_keys_without_case`,
`playlist_colors_leave_a_malformed_color_none`,
`playlist_colors_refuse_a_non_ascii_hex_color_without_panicking`, and
`viscolor_keeps_each_color_line_and_skips_the_rest`. The run's only `fn` items are those six
tests: it defines no helper, fixture, constant, or macro, and it takes no fixture from
`bmp_8`/`zip_of`. `PlaylistColors` (re-exported from `src/skin/colors.rs`) reaches the new child
module through `use super::*;`, exactly as `bmp_validation.rs` reaches `Skin`. The one path that
changes depth is the viscolor test's `super::colors::parse_viscolor` call: inside `tests` its
first `super` is the `skin` module, but inside `tests::color_tables` it must become
`super::super::colors::parse_viscolor` (or the equivalent `crate::skin::colors` path) to address
the private `colors` module. That path is the only test-source change.

No `docs/invariants.md` `Pinned by` bullet and no guarantee prose names any of the six (grepped
`docs/invariants.md`). The tests change nothing visible to the player, so `docs/usage.md` and the
screenshot comparison do not apply.

**Approach and files.**

1. Create `src/skin/tests/color_tables.rs`: a `//!` doc naming the subject (parsing the
   `pledit.txt` and `viscolor.txt` color tables), then `use super::*;`, then the subject comment
   and the six tests in source order with their `#[test]` attributes, inputs, and assertions
   unchanged apart from the viscolor path above.
2. `src/skin/tests.rs`: cut the subject comment and the run, leaving one blank line between
   `a_pack_with_only_main_bmp_has_empty_optional_tables` and
   `reads_a_pack_from_the_path_it_is_given`; keep every other test, helper, constant, and import
   otherwise untouched.
3. `src/skin/tests.rs`: register `mod color_tables;` immediately after `mod bmp_validation;`,
   keeping the one-per-line declarations.

**Acceptance criteria.**

- `src/skin/tests/color_tables.rs` defines exactly the six tests above, in source order, with
  their `#[test]` attributes, comments, inputs, and assertions unchanged apart from the viscolor
  path; `src/skin/tests.rs` defines none of them and still defines
  `a_pack_with_only_main_bmp_has_empty_optional_tables`,
  `reads_a_pack_from_the_path_it_is_given`, and every other test, helper, and constant it defines
  today.
- Test discovery lists each moved test once under `skin::tests::color_tables` with its original
  leaf name, and `make test-one TEST=color_tables` runs them and passes.
- Staying tests still run and pass, e.g.
  `make test-one TEST=loads_a_pack_with_bmp_images_and_color_tables` and
  `make test-one TEST=bmp_validation`.
- `make check` exits 0; production code, `docs/invariants.md`, `docs/usage.md`, the other test
  modules, test logic, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `color_tables` and each of the six test names: no Planned or Done entry
moves these tests, and no such module exists. The landed `bmp_validation` split took the BMP
header, pixel-store, and palette validation tests and left these six in place. The Planned
flag-argument-text and tolerant-parsing entries edit `src/cli/tests.rs` and
`src/settings/tests.rs`, and the pending browse-row-text and sorted-parent changes edit
`src/ui/views/tests/browse.rs` and `src/ui/tests/`; none edits `src/skin/`. Out of scope:
production code, the pack-load, bounded-load, path, and pack-limit tests that stay, and every
other `src/skin/tests.rs` subject.

**Size.** About 70 lines of tests and one subject comment moved verbatim, one `super`-path
retarget, one module doc and declaration — no production code, no test logic, and no fixture
change.

### Move the iced `Task`-driving and scheduling-assertion helpers out of `src/ui/tests/support.rs` into a focused `task.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/support.rs` is the UI suite's shared harness: player fixtures, settings
stores, snapshot asserts, task drivers, and more. One subject inside it is self-contained: the
helpers that drive an iced `Task` to its completion, and those that assert whether an update arm
schedules follow-up work. Move that subject verbatim into a new child module
`src/ui/tests/support/task.rs`, beside the existing `scroll.rs`, keeping every existing
`use support::*;` call site compiling through the parent's re-export. No production code or test
body changes; each moved `pub(super)` is written `pub(in crate::ui::tests)` because `pub(super)`
inside `support::task` would be visible only to `support` and could not be re-exported to
`ui::tests`.

**Ground truth verified this run.** The eleven items sit in two blocks. The first starts at the
doc comment "The longest a driven `Task` is allowed to take before its test fails." above
`TASK_TIMEOUT`, immediately after the closing brace of the
`impl SettingsWriter for MemorySettingsStore` block, and ends at the closing brace of
`task_outputs`, immediately before the doc comment above `browse_reply`. In source order it holds
`TASK_TIMEOUT`, `await_or_timeout`, `drive_task`, `task_output`, and `task_outputs`. The second
starts at the standalone comment "The Previous/Next buttons read the player's songs buffer…"
above `assert_track_selected`, immediately after the closing brace of `await_boot_artist_loads`,
and ends at the closing brace of `assert_message_schedules_work`, immediately before the doc
comment above `TITLE_BAR_WINDOW_ACTIONS`. In source order it holds `assert_track_selected` (with
that comment), `assert_track_played`, `assert_transport_settled`, `assert_no_task`,
`assert_message_schedules_no_work`, and `assert_message_schedules_work`.

The group is closed under its own dependencies: `drive_task`, `task_output`, and `task_outputs`
call `TASK_TIMEOUT` and `await_or_timeout`; `assert_track_selected`, `assert_track_played`, and
`assert_transport_settled` call `drive_task`; `assert_message_schedules_no_work` calls
`assert_no_task`; and `assert_message_schedules_work` calls `update`. No moved item calls an item
that stays. The staying helpers that use moved names — `await_boot_artist_loads`
(`TASK_TIMEOUT`, `await_or_timeout`), `assert_repeat_wraps_at_the_edge`
(`assert_track_selected`), and any other helper in `support.rs` — reach them through the parent's
new re-export. `src/ui/tests/support/scroll.rs` imports `TASK_TIMEOUT` and `await_or_timeout`
through `use super::{…}`, which keeps resolving through that re-export, so it needs no edit.
`TITLE_BAR_WINDOW_ACTIONS` sits between the two blocks but is test data for scheduling tests,
not a task driver, so it stays. No `docs/invariants.md` `Pinned by` bullet names any of the
eleven (they are helpers, not tests; grepped), and no `docs/usage.md` prose does either.

**Approach and files.**

1. Create `src/ui/tests/support/task.rs`: a `//!` doc naming the subject (driving an iced `Task`
to its completion and asserting whether an update arm schedules follow-up work), then
`use super::super::*;` for `Task`, `Message`, `WinampPlayer`, `update`, `iced_runtime`, and
`futures`, then the eleven cut items in the source order above with their doc comments,
signatures, and bodies unchanged, the standalone comment above `assert_track_selected` moved with
it. Write each item's `pub(super)` as `pub(in crate::ui::tests)`, the same scope it had in
`support.rs`, so the parent re-export reaches `ui::tests`.
2. `src/ui/tests/support.rs`: cut both blocks; beside the existing `mod scroll;` and
`pub(super) use scroll::*;` add `mod task;` and `pub(super) use task::*;`, so the parent's
`use support::*;` keeps exporting the same names. Leave `browse_reply`, `await_boot_artist_loads`,
`TITLE_BAR_WINDOW_ACTIONS`, `assert_repeat_wraps_at_the_edge`, `MemorySettingsStore`, and every
other helper in place.
3. Nothing else: no production code, no test logic, and no `docs/invariants.md`, `docs/usage.md`,
or screenshot changes.

**Acceptance criteria.**

- `src/ui/tests/support/task.rs` defines exactly the eleven items above in source order, with
their doc comments, signatures, and bodies unchanged, and each item keeps its old effective
visibility, written `pub(in crate::ui::tests)`; `src/ui/tests/support.rs` defines none of them,
still defines `mod scroll;`/`pub(super) use scroll::*;`, `browse_reply`,
`await_boot_artist_loads`, `TITLE_BAR_WINDOW_ACTIONS`, `assert_repeat_wraps_at_the_edge`, and
`MemorySettingsStore`, and its diff removes nothing beyond the two moved blocks.
- Every test module that calls a moved helper compiles without being edited: `make check` exits
0, and `make test-one TEST=stepping_tests`, `make test-one TEST=visualization_window_tests`, and
`make test-one TEST=scroll_tests` each run their tests and pass.
- `src/ui/tests/support/scroll.rs`, `docs/invariants.md`, `docs/usage.md`, production code, the
other test modules, the other support helpers, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for each of the eleven names and for `support/task`:
no Planned or pending entry splits `support.rs`, and no such submodule exists. `PLANS-DONE.md`
mentions these names only in other plans' prose and in the landed scroll split, which moved the
scroll helpers and left these in place. The pending flag-argument-text, tolerant-parsing, and
color-table plans edit `src/cli/tests.rs`, `src/settings/tests.rs`, and `src/skin/tests.rs`; the
in-flight browse-row-text split edits `src/ui/views/tests/browse.rs`; none edits
`src/ui/tests/support.rs` or `src/ui/tests/support/scroll.rs`. Out of scope: the fixtures,
snapshot asserts, settings store, `browse_reply`, and the other helpers that stay.

**Size.** About 210 lines of helpers and doc comments moved verbatim, one module doc, one
`use` line, one declaration plus re-export, and a textual visibility rewrite that preserves the
moved items' old scope — no production code, no test logic, and no fixture change.

## Done
