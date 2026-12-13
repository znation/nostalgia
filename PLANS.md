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

### Split the saved-preset store operations out of `src/ui/handlers/save_preset.rs` into a focused `save_preset/store.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/handlers/save_preset.rs` (407 lines, no `docs/` full-path pin, no inline
`#[cfg(test)]` module) mixes two subjects: the Save/Rename/Delete preset naming panel's state
and submissions, and the saved-custom-preset list operations those submissions and the remote
`--save-preset`, `--rename-preset`, and `--delete-preset` commands share. Move the list
operations and the three remote entry points into a new child
`src/ui/handlers/save_preset/store.rs`, leaving the panel handlers in the parent. No behavior,
note text, signature, doc comment, or test changes.

**Ground truth verified this run.** By symbol, `store.rs` gets `is_built_in_name`,
`store_custom_preset`, `save_preset_by_name`, `RenameRefusal` with its `BuiltIn` and `Taken`
variants, `rename_saved_preset`, `rename_applied_preset`, `remove_custom_preset`, and
`delete_preset_by_name`. The parent keeps `toggle_save_preset`, `open_naming_panel`,
`open_rename_preset`, `open_delete_preset`, `save_preset_name_changed`, `save_preset_submitted`,
`rename_preset_submitted`, and `delete_preset_submitted`. The source order is interleaved: the
save helpers sit before the panel-open handlers, `save_preset_by_name` sits between the save and
rename submissions, `RenameRefusal` and `rename_saved_preset` sit between the rename and delete
submissions, and `rename_applied_preset` and `delete_preset_by_name` follow the delete submission,
so move items by symbol, not by one contiguous range. The three remote entry points keep
`pub(in crate::ui)`; the five helpers and the enum become `pub(super)` so the parent panel
handlers can still call them. `delete_preset_submitted` keeps using `is_built_in_name`,
`remove_custom_preset`, and the two note constants; `save_preset_submitted` keeps using
`store_custom_preset`; `rename_preset_submitted` keeps matching `RenameRefusal`.

**Callers that must keep resolving unchanged.** `src/ui/mod.rs` reaches
`handlers::save_preset::{toggle_save_preset, save_preset_by_name, save_preset_name_changed,
save_preset_submitted, delete_preset_submitted, delete_preset_by_name, rename_preset_submitted,
rename_applied_preset}`, and `src/ui/handlers/mixer.rs` reaches
`super::save_preset::{toggle_save_preset, open_rename_preset, open_delete_preset}`. The parent
re-exports the three moved remote handlers at `pub(in crate::ui)`, so every `handlers::save_preset::`
path stays intact. `docs/invariants.md`'s Save preset panel `Enforced by` list names these
functions under `handlers::save_preset::`; it needs no edit because every name still resolves
there. Every test under `src/ui/tests/` drives the handlers through messages and uses no module
path into this file.

**Approach.**

1. Keep `src/ui/handlers/save_preset.rs` as the parent. Rewrite its `//!` doc to name the panel
   subject it keeps (open/close, typed name, and the Save/Rename/Delete submissions) and point at
   `store` for the saved-list operations and remote entry points. Add `mod store;`, a private
   `use self::store::{is_built_in_name, remove_custom_preset, rename_saved_preset,
   store_custom_preset, RenameRefusal};`, and a `pub(in crate::ui) use self::store::{
   delete_preset_by_name, rename_applied_preset, save_preset_by_name};`. Drop the `CustomPreset`
   import that only the moved `store_custom_preset` used; keep `iced::Task`, `naming`, the four
   view constants, `crate::ui::{Message, WinampPlayer}`, `focus_input`, and
   `restore_window_before`.
2. Create `src/ui/handlers/save_preset/store.rs` with a `//!` doc naming its subject (the
   `WinampPlayer::custom_eq_presets` list mutations and the remote save/rename/delete entry
   points that share them), its imports (`iced::Task`, `crate::equalizer::CustomPreset`,
   `crate::ui::naming`, `crate::ui::{Message, WinampPlayer}`), then the eight items in their
   current relative order, doc comments and bodies unchanged.
3. Leave every caller, test body, docs file, message enum, and other production module unchanged;
   update `PLANS.md` to move this entry to Done when the change is built.

**Files touched.** `src/ui/handlers/save_preset.rs` (edited),
`src/ui/handlers/save_preset/store.rs` (new), `PLANS.md`.

**Acceptance criteria.**

- `src/ui/handlers/save_preset/store.rs` defines exactly the eight items named above;
  `src/ui/handlers/save_preset.rs` defines the eight panel handlers, declares `mod store;`, and
  re-exports the three remote entry points at `pub(in crate::ui)`. No `store/mod.rs` is created.
- Every caller compiles without edits: `src/ui/mod.rs`'s eight `handlers::save_preset::…` paths
  and `src/ui/handlers/mixer.rs`'s three `super::save_preset::…` paths still resolve.
- `make test-one TEST=preset` passes, including
  `save_preset_submitted_saves_the_applied_curve_under_the_typed_name`,
  `save_preset_submitted_refuses_empty_builtin_and_colon_names`,
  `rename_preset_submitted_renames_in_place_keeping_curve_and_order`,
  `rename_applied_preset_is_a_no_op_for_every_refused_case`,
  `delete_preset_submitted_removes_the_named_custom_preset`,
  `delete_named_preset_removes_the_matching_custom_in_place`, and
  `remote_save_preset_opens_and_closes_the_naming_panel`.
- `make check` exits 0, including clippy and the rustdoc build.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, message enum, or other
  production code changes; `git grep -F 'src/ui/handlers/save_preset.rs' -- docs` still returns
  no hit, and the invariants' `handlers::save_preset::{…}` names stay correct through the
  re-exports.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `save_preset`, `store_custom_preset`, `rename_saved_preset`, `remove_custom_preset`,
and `save_preset_by_name`: the finished entries add these functions, move the preset *view* tests
into `views/tests/save_preset.rs`, and move persistence tests; none splits this production
handler module. The pending audio-device split and equalizer-filter test move touch `src/audio/`
and `src/equalizer/`, so this split is independent of them. Out of scope: changing any refused
name, note text, case-insensitive matching, panel field, stored order, or message behavior, and
moving tests.

**Size.** About 170 lines move unchanged into `store.rs`; the parent keeps roughly 240 lines of
module doc, imports, wiring, and the eight panel handlers. The only new lines are the child
`//!` doc, its imports, `mod store;`, and the two `use` lines. No production logic, test body, or
docs claim changes.

### Split the remote protocol's sort-field and view-name value enums out of `src/ipc/protocol/mod.rs` into a focused `values.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/protocol/mod.rs` (645 lines, no `docs/` full-path pin, no inline test module)
holds the `Command` vocabulary and its limits, then ends with two keyed value enums — `SortField`
and `ViewName` — and their impls. Move both enums and their impls into a new child
`src/ipc/protocol/values.rs`, leaving the parent focused on the command vocabulary and the module
wiring. No wire word, variant, ordering, visibility, signature, doc comment, test, or behavior
changes.

**Ground truth verified this run.** The file's scan cuts by the next module, in file order; the
last reading of the file confirms the only content below `Command` is the whole `SortField`
block followed by the whole `ViewName` block. `SortField` declares `Name`, `Artist`, `Album`,
`TrackNumber`, `Length`, and `Year`, with `ALL: [Self; 6]`, `key`, and `from_key`. `ViewName`
declares `AllSongs`, `AllAlbums`, `RecentlyAdded`, `RecentlyPlayed`, `Playlists`, `Genres`,
`Years`, and `Composers`, with `ALL: [Self; 8]`, `key`, and `from_key`. Both keep their `pub`
visibility, `#[derive(Debug, Clone, Copy, PartialEq, Eq)]`, doc comments, and `#[must_use]`
attributes. Neither block imports anything, so the child needs no `use` lines.

**Callers that must keep resolving unchanged.** `src/ipc/mod.rs` re-exports
`protocol::{Command, SortField, ViewName, parse_line}`; `src/cli/parse.rs` imports
`crate::ipc::{Command, SortField, ViewName}`; `src/cli/tests.rs` imports the same; and
`src/ipc/protocol/parse.rs` and `src/ipc/protocol/dispatch.rs` both use
`super::{Command, SortField, ViewName}`. Parent re-exports keep every path intact, so no caller,
test, or docs file needs an edit. `docs/invariants.md` names `SortField::Name`, `ViewName::from_key`,
and similar item paths, never the source file path, so its pins stay correct through the
re-exports.

**Approach.**

1. Create `src/ipc/protocol/values.rs` with a `//!` doc naming its subject: the sort field and browse
   view enumerations the remote `sort`, `sort-desc`, and `view` commands name, and the wire-word
   mapping their `key`/`from_key` methods provide. Move the entire `SortField` declaration and its
   `impl` block, then the entire `ViewName` declaration and its `impl` block, into it verbatim,
   keeping each item's doc comments, attributes, variant order, and `pub` visibility.
2. In `src/ipc/protocol/mod.rs`, delete those two enums and their impls, and keep the `Command`
   enum, `MAX_COMMAND_BYTES`, `MAX_REPLY_BYTES`, and the existing `mod` declarations and
   `parse_line` re-export unchanged. Add `mod values;` beside the other `mod` declarations and
   `pub use values::{SortField, ViewName};` beside `pub use parse::parse_line;`. Extend the module
   `//!` doc to say the sort-field and view-name wire values live in [`values`], alongside the
   existing pointer to `line`, `dispatch`, and `parse`.
3. Leave `src/ipc/mod.rs`, `parse.rs`, `dispatch.rs`, `line.rs`, every test, and every docs file
   unchanged. Update `PLANS.md` to move this entry to Done when the change is built.

**Files touched.** `src/ipc/protocol/mod.rs` (edited), `src/ipc/protocol/values.rs` (new),
`PLANS.md`.

**Acceptance criteria.**

- `src/ipc/protocol/mod.rs` defines `Command`, the two byte caps, the child-module declarations,
  and the `SortField`/`ViewName` re-exports; it contains no `enum SortField`, no `enum ViewName`,
  and neither impl.
- `src/ipc/protocol/values.rs` defines exactly those two enums and their impls, with the variant
  lists, `ALL` arrays, `key` words, `from_key` logic, doc comments, derives, and visibilities
  unchanged from today.
- Every existing path resolves without an edit: `crate::ipc::SortField`/`ViewName`,
  `crate::ipc::protocol::SortField`/`ViewName`, the `super::` imports in `parse.rs` and
  `dispatch.rs`, and the CLI and IPC test imports all compile.
- `make test-one TEST=sort_fields_round_trip_and_refuse_unknown_words`,
  `make test-one TEST=a_view_name_is_one_of_the_eight_roots`,
  `make test-one TEST=view_takes_one_of_the_eight_root_names`, and
  `make test-one TEST=sort_flags_carry_the_field_and_direction` each run their test and it passes.
- `make check` exits 0, including clippy and the rustdoc build. `docs/invariants.md`, `docs/usage.md`,
  screenshots, and every other production file are unchanged, and
  `git grep -F 'src/ipc/protocol/mod.rs' -- docs` still returns no hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `protocol/mod.rs`, `protocol/values`, `SortField`, and `ViewName`: the archive mentions
are feature entries that added or changed sort and view commands, and no planned or open entry
moves these enums. The pending save-preset split touches `src/ui/handlers/save_preset.rs`, and the
other waiting plans move the audio device helpers and the equalizer filter tests, so this split is
independent of all of them. Out of scope: changing any wire word or variant, reordering `ALL`,
changing the `Command` enum, and touching `line.rs`, `parse.rs`, or `dispatch.rs`.

**Size.** About 100 lines (two enums and two impls, with doc comments) move unchanged into the
child file. The parent loses that block and gains one `mod` line, one `pub use` line, and the
module-doc sentence. No production logic, test body, or docs claim changes.

## Done
