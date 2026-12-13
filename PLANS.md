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

### Move the headless-render capture helpers out of `src/ui/tests/support.rs` into a focused `capture.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** The player and task splits left `src/ui/tests/support.rs` holding the suite's shared
harness plus one self-contained subject: the helpers that lay the root `view` out with the
headless renderer, publish mouse input into it, and read what it drew or published. Move that
subject verbatim into a new child module `src/ui/tests/support/capture.rs`, beside `player.rs`,
`scroll.rs`, and `task.rs`, keeping every existing `use support::*;` call site and the two
`support::captured_root_view_text_bounds` qualified calls compiling through the parent's
re-export. No production code and no test-body changes.

**Ground truth verified this run.** The subject is two blocks in `src/ui/tests/support.rs`
(854 lines). The first starts at the doc comment "Lays the root `view` out with the headless
tiny-skia renderer" above `captured_root_view_text_bounds`, immediately after the closing brace of
`construct_view_in_every_browse_view`, and ends at the closing brace of `root_right_press_messages`,
immediately before the doc comment above `known_track`. In source order it holds
`captured_root_view_text_bounds`, `captured_root_view_text_bounds_in_window`,
`captured_root_view_container`, `captured_root_view_volume_slider`, `root_wheel_messages`, and
`root_right_press_messages`. The second is the file's tail: the doc comment above
`root_view_draws` through its closing brace. `construct_view_in_every_browse_view`, `known_track`,
and `seed_current_title` stay between and around them.

The group is closed under its own dependencies: `root_view_draws` calls
`captured_root_view_text_bounds`, and `captured_root_view_volume_slider` calls
`captured_root_view_container`, and all three move together. Every moved function reaches
`WinampPlayer`, `view`, `layout_capture`, `views`, `Message`, and `iced` through the parent's
`use super::*;`, the same scope `player.rs` uses. No staying helper in `support.rs` or in
`player.rs`/`scroll.rs`/`task.rs` calls a moved name (grepped). Twenty-six sibling test modules
call the helpers unqualified through `use super::*;`, and `browse_cache_tests.rs` calls
`support::captured_root_view_text_bounds` at two sites; the parent re-export below keeps all of
them resolving without edits.

**Approach and files.**

1. Create `src/ui/tests/support/capture.rs`: a `//!` doc naming the subject (laying the root view
   out with the headless renderer, publishing mouse input, and reading what it drew or published),
   then `use super::*;`, then the two blocks in source order with their doc comments, signatures,
   and bodies unchanged. Write each `pub(super)` as `pub(in crate::ui::tests)`, the same effective
   scope it had in `support.rs`, so the parent re-export reaches `ui::tests`.
2. `src/ui/tests/support.rs`: cut the two blocks, leaving `construct_view_in_every_browse_view`,
   `known_track`, and `seed_current_title` in place. Before the existing `mod player;` add
   `mod capture;` and `pub(super) use capture::*;`, keeping the one-module-per-line alphabetical
   order (`capture`, `player`, `scroll`, `task`).
3. Nothing else: no production code, no test logic, and no `docs/invariants.md`, `docs/usage.md`,
   or screenshot changes.

**Files touched.** `src/ui/tests/support.rs`, `src/ui/tests/support/capture.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/capture.rs` defines exactly the seven functions listed above, with their
  doc comments, signatures, and bodies unchanged, and each keeps its old effective visibility,
  written `pub(in crate::ui::tests)`.
- `src/ui/tests/support.rs` defines none of the seven, still defines
  `construct_view_in_every_browse_view`, `known_track`, and `seed_current_title`, and declares
  `mod capture;`/`pub(super) use capture::*;` before the `player`, `scroll`, and `task` pairs; its
  diff removes nothing beyond the two moved blocks.
- Every test module and submodule that calls a moved helper compiles without being edited:
  `make check` exits 0, and `make test-one TEST=overlay_tests`, `make test-one
  TEST=volume_flash_tests`, `make test-one TEST=browse_cache_tests`, and `make test-one
  TEST=screen_tests` each run their tests and pass.
- Production code, `docs/invariants.md`, `docs/usage.md`, screenshots, `player.rs`, `scroll.rs`,
  `task.rs`, and `src/ui/tests/mod.rs` are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, `docs/usage.md`, and `src/ui/tests/` for each of the seven names, for
`support/capture`, and for `capture.rs`: no Planned or pending entry moves these helpers. The
landed player and task splits name "the capture helpers" only as what they deliberately left in
place, and `docs/` names no `src/ui/tests/support.rs` path and none of the helpers (grepped). The
pending favorite-artists split edits `src/apple_music/tests/` and `docs/invariants.md`, the
pending play-url split edits `src/ui/tests/play_url_tests.rs`, `src/ui/tests/mod.rs`, and
`docs/invariants.md`, and the in-flight save-merge split edits `src/settings/file_store/` — none
edits `src/ui/tests/support.rs` or `src/ui/tests/support/`. Out of scope:
`construct_view_in_every_browse_view`, `known_track`, `seed_current_title`, the
browse-list/snapshot/assert helpers, `MemorySettingsStore`, `browse_reply`, and the
`player.rs`/`scroll.rs`/`task.rs` helpers.

**Size.** About 100 lines of helper and doc-comment code moved verbatim, one module doc, one
`use` line, one declaration plus re-export, and a textual visibility rewrite that preserves the
moved items' old scope — no production code, no test logic, and no fixture change.

## Done
