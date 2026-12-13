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

### Move the command-inventory tests out of `src/ipc/tests.rs` into a focused `command_mapping.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` (1,164 lines) still mixes the two command-inventory tests with the
socket-path helpers and the smaller parser, reply, and listener tests. The pair — every `Command`
round-tripping through its wire line, and every `Command` mapping to its player `Message` — is one
subject: the command inventory's two directions. Move them verbatim into a new
`src/ipc/tests/command_mapping.rs` and leave every other test, import, submodule split, and
helper in `src/ipc/tests.rs`.

**Ground truth verified this run.** The block is contiguous. It starts at the `#[test]` above
`fn every_command_parses_back_from_its_wire_line` (right after the parent's `mod` declarations)
and ends at the closing brace of `fn each_command_maps_to_its_player_message`, followed by the
blank line before the `#[test]` above `fn sort_fields_round_trip_and_refuse_unknown_words`. In
source order the two tests are `every_command_parses_back_from_its_wire_line` and
`each_command_maps_to_its_player_message`. They define no fixture or helper and neither starts a
listener, so neither uses `test_socket_path`, `test_socket_path_with_dir_mode`, or any
`#[cfg(unix)]` helper. Everything they call — `parse_line`, `Command`, `ViewName`, `Message`,
`SortField`, `UiSortField`, `UiSortOrder`, `VisualizerMode` — resolves through the parent's
`use super::*;`, as it does for `src/ipc/tests/value_validation.rs`.

**Approach.**
1. Create `src/ipc/tests/command_mapping.rs`: a `//!` doc saying it pins the command inventory in
   both directions — each command's wire line parsing back to it and each command's player
   message — then `use super::*;`, then the two cut tests in source order with their inputs and
   assertions unchanged.
2. `src/ipc/tests.rs`: cut from the `#[test]` above `every_command_parses_back_from_its_wire_line`
   through the blank line after `each_command_maps_to_its_player_message`'s closing brace. Keep
   the parent's `use` lines and `mod` declarations, and the `#[test]` above
   `sort_fields_round_trip_and_refuse_unknown_words`; nothing else in the parent changes.
3. `src/ipc/tests.rs`: register `mod command_mapping;` before `mod connection_io;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that cite these tests in
   `src/ipc/tests.rs` — the pair in `## Browse row removal` and the pair in `## Command line` — to
   cite `src/ipc/tests/command_mapping.rs`. No other pin names either test.

**Acceptance criteria.**
- `src/ipc/tests/command_mapping.rs` defines exactly the two tests above with their inputs and
  assertions unchanged; `src/ipc/tests.rs` defines neither, and its diff removes nothing beyond
  the moved block.
- Test discovery lists each moved test once under `ipc::tests::command_mapping` with its original
  leaf name; `make test-one TEST=command_mapping` runs them and passes, and the tests that stay in
  `src/ipc/tests.rs` still run and pass.
- All four Pinned-by bullets for the two moved tests cite `src/ipc/tests/command_mapping.rs`, and
  no remaining pin cites `src/ipc/tests.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; no production code, `docs/usage.md`, or test logic changes.

**Size.** About 653 lines of tests moved verbatim, one module doc and declaration, and four
Pinned-by paths — no production code, no test logic, no fixture, and no helper change.

## Done
