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

### Move the digit and keypad key-mapping tests out of `src/ui/shortcuts/tests.rs` into a focused `digit_keys_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/shortcuts/tests.rs` (1,017 lines) still mixes the default binding table with
several subjects; the panel-opening and saved-keymap splits already gave two of them their own
modules. The digit bindings are one adjacent subject: the top-row digits that seek by percent, the
numpad transport digits and arrows, and the digit chords that must stay unbound. Move its five
tests and the `numpad_pressed` event helper verbatim into
`src/ui/shortcuts/tests/digit_keys_tests.rs`, beside `panel_shortcuts_tests.rs` and
`saved_keymap_tests.rs`, so the digit and keypad bindings read in one place. No production code and
no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]`
immediately above `message_for_maps_the_numpad_transport_digits` (after the closing brace of
`message_for_maps_alt_arrows_to_move_the_selected_row`) and ends at the closing brace of
`message_for_maps_numpad_arrows_like_the_arrow_keys`, immediately before the `/// The iced key a
keysym names …` doc comment above `key_for_chord` — 78 lines. In source order the five tests are
`message_for_maps_the_numpad_transport_digits`,
`message_for_maps_top_row_digits_to_percent_seeks`, `message_for_leaves_other_digits_unbound`,
`message_for_ignores_numpad_chords`, and `message_for_maps_numpad_arrows_like_the_arrow_keys`. The
block declares no helper and no local `use`. It calls `message_for`, `key_pressed`,
`numpad_pressed`, `Key`, `Modifiers`, `Message`, and `key::Named`, which stay in `tests.rs` or move
with it and reach a child module through `use super::*;`. `numpad_pressed` (with its `/// Like
key_pressed, but at Location::Numpad` doc) is used only by these five tests: a `src` grep finds its
definition and those call sites, nothing else. `digit_pressed` and `key_pressed` stay in
`tests.rs`, where other tests use them.

**Approach and files.**

1. `src/ui/shortcuts/tests.rs`: cut the contiguous block from the `#[test]` above
   `message_for_maps_the_numpad_transport_digits` through the closing brace of
   `message_for_maps_numpad_arrows_like_the_arrow_keys`, keeping every `#[test]` attribute and
   comment, and leave the blank line before the `key_for_chord` doc comment.
2. `src/ui/shortcuts/tests.rs`: cut `numpad_pressed` and its doc comment, leaving `key_pressed`
   followed by `digit_pressed` as they are today.
3. Create `src/ui/shortcuts/tests/digit_keys_tests.rs`: a `//!` doc naming the subject (top-row
   percent seeks, numpad transport digits and arrows, and the unbound digit chords), a blank line,
   `use super::*;`, the moved `numpad_pressed` helper, then the five tests verbatim in source order.
4. `src/ui/shortcuts/tests.rs`: insert `mod digit_keys_tests;` immediately before
   `mod panel_shortcuts_tests;`, keeping the declarations alphabetical.
5. `docs/invariants.md`: retarget the six Pinned-by bullets that name a moved test and cite
   `src/ui/shortcuts/tests.rs` to cite `src/ui/shortcuts/tests/digit_keys_tests.rs`:
   `message_for_maps_the_numpad_transport_digits` (pinned in both `## Ten-song jumps` and `##
   Numpad keys`), `message_for_leaves_other_digits_unbound`,
   `message_for_ignores_numpad_chords`, `message_for_maps_numpad_arrows_like_the_arrow_keys` (both
   in `## Numpad keys`), and `message_for_maps_top_row_digits_to_percent_seeks` (in `## Percent
   seek keys`). No guarantee wording changes, and no other Pinned-by line names a moved test. The
   prose of those three sections names no moved test either.

**Acceptance criteria.**

- `src/ui/shortcuts/tests/digit_keys_tests.rs` defines exactly those five tests and
  `numpad_pressed`, with their `#[test]` attributes, doc comments, names, inputs, and assertions
  unchanged; `src/ui/shortcuts/tests.rs` defines none of the five and no `numpad_pressed`, and its
  diff removes nothing beyond the block, the helper, and their separating blank lines.
- `src/ui/shortcuts/tests.rs` declares `mod digit_keys_tests;` immediately before
  `mod panel_shortcuts_tests;`.
- Behavior is unchanged: top-row `1`–`9` and `0` publish `SeekToPercent` at 10%–100% and stay
  unbound with Ctrl, Alt, or Logo; keypad 4, 5, 6, 7, 9, 8, 2, 1, and 3 publish the transport and
  ten-song-jump messages (plain or Shift), while keypad 0 and `+`, and keypad chords with Ctrl,
  Alt, or Logo, publish nothing; keypad ArrowLeft and ArrowUp publish `SeekBackward` and
  `VolumeUp`.
- Test discovery lists each moved test once under `ui::shortcuts::tests::digit_keys_tests` with its
  original leaf name; `make test-one TEST=digit_keys` runs and passes; the tests that stay,
  including `message_for_maps_alt_arrows_to_move_the_selected_row` and
  `every_configurable_default_chord_publishes_its_action`, still run.
- The six moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/shortcuts/tests/digit_keys_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/ui/shortcuts/` for the five test names, `digit_keys_tests`, and `numpad_pressed`: no Planned
entry and no Done entry moves this block. The landed `panel_shortcuts_tests.rs` and
`saved_keymap_tests.rs` splits moved different blocks and left these digit tests in `tests.rs`. No
pending change edits `src/ui/shortcuts/tests.rs` or the `## Ten-song jumps`, `## Numpad keys`, and
`## Percent seek keys` sections: the pending changes touch `src/ipc/tests.rs`,
`src/apple_music/rest/tests/library.rs`, `src/settings/file_store/tests.rs`,
`src/cli/tests.rs`, and the IPC, offline-cache, and Settings-persistence invariant sections. Out of
scope: production code, the remaining shortcut tests and their helpers, and the guarantee wording.

**Size.** About 78 lines of tests plus the 17-line helper moved verbatim, one module doc and
declaration, and six documentation retargets — no production code, no test logic, and no fixture
change.

### Move the add-to-list command-line tests out of `src/cli/tests.rs` into a focused `add_to_list_commands.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests.rs` (1,418 lines) still mixes the argument dispatcher, the transport,
equalizer, seek, and volume flags, the list and preset name flags, URL commands, search and view
flags, and the argument-text rules. The seven `--add-*-to-list` flags are one subject: every one
takes a single non-blank saved-list name, and each has a matching argument-text rule. Their fourteen
parse and text tests sit next to each other. Move them verbatim into a sibling module so that
subject reads in one place. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` immediately
before `add_to_list_takes_one_non_blank_name` (after the closing brace of
`play_list_argument_text_names_the_rule_and_the_typed_value`) and ends at the closing brace of
`add_group_to_list_argument_text_names_the_rule_and_the_typed_value`, immediately before the
`#[test]` of `rename_list_takes_one_non_blank_name` — 235 lines. In source order:
`add_to_list_takes_one_non_blank_name`, `add_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_current_to_list_takes_one_non_blank_name`,
`add_current_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_all_to_list_takes_one_non_blank_name`,
`add_all_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_album_to_list_takes_one_non_blank_name`,
`add_album_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_artist_to_list_takes_one_non_blank_name`,
`add_artist_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_list_to_list_takes_one_non_blank_name`,
`add_list_to_list_argument_text_names_the_rule_and_the_typed_value`,
`add_group_to_list_takes_one_non_blank_name`, and
`add_group_to_list_argument_text_names_the_rule_and_the_typed_value`. The block declares no helper,
no `use`, and no constant; it calls `run` and the `*_argument_text` functions, which the child
reaches through `use super::*;` like `extra_arguments.rs` does.

**Approach and files.**

1. `src/cli/tests.rs`: cut the block from that `#[test]` through the closing brace of
   `add_group_to_list_argument_text_names_the_rule_and_the_typed_value`, including the blank line
   that follows it, so one blank line remains between `play_list_argument_text_names_the_rule_and_the_typed_value`
   and the `#[test]` of `rename_list_takes_one_non_blank_name`. Keep every comment, `#[test]`
   attribute, name, input, and assertion inside the block unchanged.
2. Create `src/cli/tests/add_to_list_commands.rs`: a `//!` doc naming the seven `--add-*-to-list`
   flags and their single non-blank saved-list name, a blank line, `use super::*;`, a blank line,
   then the cut block verbatim in source order.
3. `src/cli/tests.rs`: register `mod add_to_list_commands;` among the declarations at the top,
   before `mod extra_arguments;`, keeping the list alphabetical.
4. `docs/invariants.md`: no edit. A grep of the file finds no `Pinned by` bullet naming any of the
   fourteen tests, so no pin moves and `every_pinned_by_entry_names_a_test_its_file_defines` is
   unaffected. Nothing visible to the player changes, so `docs/usage.md` and the
   `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/cli/tests/add_to_list_commands.rs` defines exactly the fourteen tests above with their
  comments, `#[test]` attributes, names, inputs, and assertions unchanged, and `src/cli/tests.rs`
  defines none of them; the parent's diff removes nothing beyond the moved block and its trailing
  blank line.
- `src/cli/tests.rs` declares `mod add_to_list_commands;` before `mod extra_arguments;`.
- Test discovery lists each moved test once under `cli::tests::add_to_list_commands` with its
  original leaf name; `make test-one TEST=add_to_list_commands` runs them and passes; the tests
  that stay, including `play_list_takes_one_non_blank_name` and
  `rename_list_takes_one_non_blank_name`, still run.
- Behavior is unchanged: each `--add-*-to-list` flag parses a trimmed, non-blank saved-list name
  into its matching `Command` variant and refuses an empty, whitespace-only, or control-carrying
  value with its two-line argument text naming the flag and the typed value.
- `every_pinned_by_entry_names_a_test_its_file_defines` still passes with `docs/invariants.md`
  unchanged; `make check` exits 0; production code, `docs/usage.md`, the other test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/cli/tests/add_to_list_commands.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, `docs/`, and `src/` for the fourteen test names and
`add_to_list_commands`: the only hits are the tests themselves and `PLANS-DONE.md` prose from when
those commands were added; no plan moves them. The merged `remote_flags.rs` and
`extra_arguments.rs` splits moved different blocks of `src/cli/tests.rs`; the
`src/ui/tests/add_to_list*_tests.rs` modules cover the UI handlers, not the command-line parsing.
No pending change edits `src/cli/tests.rs`: the pending feature splits edit `src/ipc/tests.rs` and
`src/apple_music/rest/tests/`, and the pending plan edits `src/settings/file_store/tests.rs` and
`docs/invariants.md`'s Settings persistence section. Out of scope: production code, the test
bodies, the `open_list`/`play_list`/`rename_list`/`save_list_as`/`save_preset_as` flags, `run`, and
the file's imports.

**Size.** About 235 lines moved verbatim, one module doc and one declaration, and no documentation
retargets — no production code, no test logic, and no fixture or helper change.

## Done
