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

### Split the wire-field normalization helpers out of `src/apple_music/rest/wire/mapping.rs` into a focused `mapping/fields.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/wire/mapping.rs` (334 lines, no inline test module, no `docs/`
full-path pin) mixes two subjects: the six `impl Resource` methods that turn a decoded resource
into a library model value, and the nine private helpers below them that turn one raw wire field
into the model's "source supplied none" sentinel or reject it. Move the helpers into a new child
`src/apple_music/rest/wire/mapping/fields.rs`, leaving the parent focused on the resource-to-model
mapping. No signature, body, doc comment, visibility outside the module tree, or behavior changes.

**Ground truth verified this run.** The helper block is contiguous from `artwork_url` through
`required_name`: `artwork_url`, `content_rating_from`, `positive_position`, `duration_millis`,
`release_year`, `artist_or_empty`, `primary_genre`, `required_id`, and `required_name`. The six
`impl Resource` methods above it are `is_library_album`, `is_song`, `into_artist`, `into_album`,
`into_playlist`, and `into_song`; each helper is called only from those methods, and no caller
outside `mapping.rs` names one. `src/apple_music/rest/wire.rs` declares `mod mapping;` and its
`Artwork` type and field docs mention the helpers by backticked path.

**Callers that must keep resolving unchanged.** Every production caller reaches the helpers only
through `Resource::into_artist`/`into_album`/`into_playlist`/`into_song`, and every test drives
those methods through `RestLibrary`. No test imports a helper directly. `docs/invariants.md` cites
item paths such as `Resource::into_album`, never the source file path, so its pins stay correct.

**Approach.**

1. Create `src/apple_music/rest/wire/mapping/fields.rs` with a `//!` doc naming its subject: how an
   absent, blank, or unusable wire field becomes the model's sentinel, and why a blank id or name
   is rejected. Move the nine helpers into it verbatim — signature, body, doc comment, and
   attributes unchanged — changing only each `fn` to `pub(super) fn` so the parent can call it.
   Give the child the imports it needs: `use super::super::Artwork;` for `artwork_url`,
   `use super::super::super::AppleMusicError;` for the two validators, and
   `use crate::library::ContentRating;`.
2. In `src/apple_music/rest/wire/mapping.rs`, delete the nine helper definitions and add
   `mod fields;` plus `use fields::{artist_or_empty, artwork_url, content_rating_from,
   duration_millis, positive_position, primary_genre, release_year, required_id, required_name};`.
   Keep the six `impl Resource` methods, the `Resource` and `AppleMusicError` imports, and the
   module `//!` doc; narrow the library import to `Album, Artist, Playlist, Song` because
   `ContentRating` is now only named in the child.
3. In `src/apple_music/rest/wire.rs`, update the three field-doc mentions so they name the new
   path: `mapping::fields::primary_genre`, `mapping::fields::release_year`, and
   `mapping::fields::artwork_url`.

**Files touched.** `src/apple_music/rest/wire/mapping/fields.rs` (new),
`src/apple_music/rest/wire/mapping.rs` (edited), `src/apple_music/rest/wire.rs` (three doc lines),
`PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/rest/wire/mapping.rs` defines the six `impl Resource` methods, `mod fields;`, and
  the `use fields::{…}` list; it defines none of the nine helper functions.
- `src/apple_music/rest/wire/mapping/fields.rs` defines exactly those nine helpers as
  `pub(super) fn`, with the signatures, bodies, and doc comments they have today.
- `make test-one TEST=release` runs `release_date_maps_to_the_song_year`,
  `release_date_absent_or_malformed_maps_to_no_year`, and `get_all_albums_maps_the_release_year`,
  and each passes; `make test-one TEST=artwork` runs the four artwork tests and each passes;
  `make test-one TEST=nameless` and `make test-one TEST=blank_artist_id` each run their helper
  rejection tests and pass.
- `make check` exits 0, including clippy and the rustdoc build. No test body, docs file, screenshot,
  or other production file changes; `git grep -n -F 'wire/mapping.rs' -- docs` still returns no
  hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`wire/mapping`, `mapping.rs`, `fallback helper`, and `fields.rs`: the archive mentions
`mapping.rs` only as a file earlier feature entries edited, and no planned or open entry splits
it. The waiting save-preset, protocol-values, and docking splits touch other files, so this split
is independent of all of them. Out of scope: changing any helper's behavior or error text,
touching `Resource` or `Artwork`, and moving any `impl Resource` method.

**Size.** About 125 lines of helpers and their doc comments move unchanged into the child, and the
parent loses that block while gaining one `mod` line and one `use` line. No production logic or
test body changes.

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
