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

### Split the window docking geometry out of `src/ui/handlers/window/mod.rs` into a focused `window/docking.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/handlers/window/mod.rs` (387 lines) mixes the window message routing, the
main-window title/move/resize/close handlers, always-on-top levels, and the geometry that docks a
dragged secondary window to the main window. Move the docking geometry into a new child
`src/ui/handlers/window/docking.rs`, leaving the parent focused on the window events and their
routing. No behavior, signature, visibility, doc comment, test, or docs change.

**Ground truth verified this run.** The block is one contiguous run, from the
`/// Snap a dragged secondary window to the main window:` doc through the closing brace of
`snap_to_main`, immediately before the `/// The window system resized a window:` doc. In source
order it holds `snap_secondary_window`, `main_window_visible_size`, `move_secondary_window`, and
`snap_to_main`. `window_move_checked` (which stays in the parent) calls `snap_secondary_window`
twice and `move_secondary_window` twice. The two `pub(in crate::ui)` helpers keep that visibility
(so the parent and the crate still call them); `main_window_visible_size` and
`move_secondary_window` stay private because only `snap_secondary_window` calls them.
`WINDOW_SNAP_DISTANCE` and `MAIN_WINDOW_SIZE` stay in the parent: `src/ui/mod.rs` reads
`handlers::window::MAIN_WINDOW_SIZE`, and the parent's constant docs and the tests keep their paths.
The parent's `use crate::ui::views;` serves only `views::SHADED_HEIGHT` in
`main_window_visible_size`, so that import moves with the block; `Task`, `Message`, and
`WinampPlayer` stay because the remaining handlers use them.

**Callers that must keep resolving unchanged.** `src/ui/tests/window_dock_tests.rs` imports
`crate::ui::handlers::window::{WINDOW_SNAP_DISTANCE, snap_to_main}` in two tests and schedules the
snap through `window_move_checked`; `src/ui/mod.rs` reads
`handlers::window::MAIN_WINDOW_SIZE`. `docs/invariants.md`'s `## Window docking` section names
`handlers::window::snap_to_main`, `handlers::window::snap_secondary_window`, and
`handlers::window::window_move_checked` in prose, never the source file path, so parent re-exports
keep those names true. `git grep -F 'src/ui/handlers/window/mod.rs' -- docs` already returns no hit.

**Approach.**

1. Create `src/ui/handlers/window/docking.rs` with a `//!` doc naming its subject (the snap
   geometry that docks a dragged playlist or windowed visualization window to the main window, and
the flush move it schedules). Its imports are `use iced::Task;`, `use crate::ui::views;`,
   `use crate::ui::{Message, WinampPlayer};`, and `use super::{MAIN_WINDOW_SIZE,
   WINDOW_SNAP_DISTANCE};`. Move the four items verbatim in their current order, with their doc
   comments, bodies, and the same visibilities.
2. In `src/ui/handlers/window/mod.rs`, delete that block and its now-unused `use crate::ui::views;`.
   Add `mod docking;` beside the other child-module declarations,
   `use self::docking::move_secondary_window;` for `window_move_checked`, and
   `pub(in crate::ui) use self::docking::{snap_secondary_window, snap_to_main};` so every existing
   path keeps resolving. Extend the
   module `//!` doc's list of children to name `docking` for the snap geometry.
3. Leave every other handler, constant, test, `docs/usage.md`, and `docs/invariants.md` unchanged;
   update `PLANS.md` to move this entry to Done when the change is built.

**Files touched.** `src/ui/handlers/window/mod.rs` (edited),
`src/ui/handlers/window/docking.rs` (new), `PLANS.md`.

**Acceptance criteria.**

- `src/ui/handlers/window/docking.rs` defines exactly `snap_secondary_window`,
  `main_window_visible_size`, `move_secondary_window`, and `snap_to_main`; the parent defines none
  of them, declares `mod docking;`, and re-exports `snap_secondary_window` and `snap_to_main` at
  `pub(in crate::ui)`. No `docking/mod.rs` is created.
- Every existing path resolves without an edit: `crate::ui::handlers::window::{snap_to_main,
  snap_secondary_window, WINDOW_SNAP_DISTANCE, MAIN_WINDOW_SIZE}` and the two full-path test
  imports compile, and the parent has no unused import (the `views` import is gone from it).
- `make test-one TEST=window_dock` runs all eight docking tests and passes, including
  `a_near_playlist_window_docks_and_schedules_a_move` and
  `a_shaded_main_window_is_a_14px_strip_for_docking`; `make test-one
  TEST=window_moved_stores_the_playlist_and_main_positions_independently` and `make test-one
  TEST=main_window_position_resolved_adopts_only_the_current_epoch` still pass.
- `make check` exits 0, including clippy and the rustdoc build; the moved `[`WINDOW_SNAP_DISTANCE`]`
  intra-doc link resolves from the child.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, or other production file
  changes; the invariants' `handlers::window::snap_*` and `handlers::window::window_move_checked`
  names stay correct through the re-exports.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and `docs/`
for `docking.rs`, `window/docking`, `snap_secondary_window`, and `move_secondary_window`: the only
finished entry in this area moved the docking *tests* into `window_dock_tests.rs`, and no planned
or open entry moves these production helpers. The waiting save-preset split touches
`src/ui/handlers/save_preset.rs` and the protocol-values plan touches `src/ipc/protocol/`, so this
split is independent of both. Out of scope: moving `WINDOW_SNAP_DISTANCE` or `MAIN_WINDOW_SIZE`,
changing the 12-pixel boundary or inclusive-edge rule, moving `window_moved`,
`window_move_checked`, `window_resized`, or any test, and editing docs.

**Size.** About 85 lines (four doc comments and four functions) move unchanged into the child. The
parent loses that block and the `views` import, and gains one `mod` line, two `use` lines, and the
module-doc sentence; it drops from 387 to roughly 300 lines. No production logic, test body, or
docs claim changes.

## Done
