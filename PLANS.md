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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

### Reorder the selected browse row from its context menu (planned 2026-12-11 by the plan role)

**Goal.** The browse context menu can Open a row, queue it, remove it, save it, and sort or reload
the list, but the four row moves already reachable from Alt+Up, Alt+Down, Alt+Shift+Up,
Alt+Shift+Down, and the remote `move-row-*` commands have no menu row. Add `Move row up`, `Move
row down`, `Move row to top`, and `Move row to bottom` for the selected row, publishing the
existing `Message::MoveSelectedRow*` values so a menu press behaves exactly like the chord and the
remote command. No new message, handler, setting, or persisted state is added.

**Approach.**

- `src/ui/handlers/browse/context.rs`: add `RowMoveActions { can_move_up, can_move_down,
  can_move_to_top, can_move_to_bottom }` and a pure `row_move_actions(player: &WinampPlayer) ->
  Option<RowMoveActions>`. It returns `None` when the showing list is loading or failed or has no
  selected row; otherwise it reads that list's selected index and row count and sets `can_move_up
  = index > 0`, `can_move_down = index + 1 < len`, `can_move_to_top = index > 1`, and
  `can_move_to_bottom = index + 2 < len` — a to-edge row is omitted when it would travel only the
  same one place `Move row up`/`Move row down` already covers. Implement the read through a
  `row_move_actions_for<T>(list: &BrowseList<T>)` helper beside `showing_list`'s view-to-list
  match, so no list is cloned. Change `context_rows_for` to take `row_move:
  Option<RowMoveActions>` and push the true rows between `Add to list` and `Sort`: `Move row up`,
  `Move row down`, `Move row to top`, `Move row to bottom`. Map them in `browse_context_action` to
  `Message::MoveSelectedRowUp`, `Message::MoveSelectedRowDown`,
  `Message::MoveSelectedRowToTop`, and `Message::MoveSelectedRowToBottom`.
- `src/ui/message/context.rs`: add `BrowseContextAction::MoveRowUp`, `MoveRowDown`, `MoveRowToTop`,
  and `MoveRowToBottom`, each documented as publishing its existing message. Extend the enum's
  doc comment to name the row moves.
- `src/ui/views/browse_context.rs`: take the new `row_move` argument, pass it to
  `context_rows_for`, and update the function doc to name the four rows.
- `src/ui/screen/overlay.rs`: when the browse context menu is open, pass
  `context::row_move_actions(player)` unless `selected_saved_list` names a saved-list sentinel; a
  sentinel row keeps only its persistent `Move list up`/`Move list down` rows, so the two order
  vocabularies never appear together. Pass the result through
  `views::view_browse_context_overlay`.
- Tests. `src/ui/tests/browse_context_tests.rs`: extend
  `context_rows_for_lists_each_levels_actions` for the four rows and add
  `row_move_rows_follow_the_selection_and_edges`: on a five-row list the middle row offers all
  four, the first row offers only down and to bottom, the second row offers up, down, and to
  bottom, the last row offers only up and to top; no selection, a loading list, and a failed list
  offer none; a saved-list sentinel passes `None` and draws none. Add
  `choosing_a_move_row_moves_the_selected_row_like_the_chord`: select a row, dispatch each new
  `BrowseContextAction` through the menu, and assert the row order, selection, and epoch match the
  corresponding `Message::MoveSelectedRow*`, with the view, search, other lists, current track, and
  settings unchanged. `src/ui/views/tests/browse_context.rs`: update the expected label lists for
  every level and add a layout test that lays the menu out at 1024×768 and asserts every action
  label through `Close` draws with nonzero height inside the window.
- Docs. `docs/usage.md`'s context-menu paragraph gains the four rows: one-place or
  to-edge moves of the selected row, each drawn only when it would change the order, behaving
  exactly like the Alt chords; a saved list's row keeps its `Move list up`/`Move list down` rows
  and draws none of them. `docs/invariants.md` `## Browse row context menu` records the rows, the
  new action variants, `RowMoveActions`/`row_move_actions`, the saved-list suppression, and the new
  test names under **Pinned by**; `## Browse row order`'s **Enforced by** names the context-menu
  route beside the four messages.

**Files touched.** `src/ui/handlers/browse/context.rs`, `src/ui/message/context.rs`,
`src/ui/views/browse_context.rs`, `src/ui/screen/overlay.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- Right-clicking a row (or Shift+F10 with a row selected) draws `Move row up`, `Move row down`,
  `Move row to top`, and `Move row to bottom` between `Add to list` and `Sort` only when the
  matching move would change the row order, and choosing one moves the selected row exactly like
  its Alt chord: one-shot, local to the showing list, row still selected and revealed, epoch
  bumped, with the view, search, other lists, playback, and settings unchanged.
- On a five-row list, the first row offers down and to bottom but not up or to top, the second row
  offers up, down, and to bottom but not to top, the middle row offers all four, and the last row
  offers up and to top but not down or to bottom; a no-selection, loading, or failed list offers
  none.
- A saved-list sentinel row on the Playlists level still draws only `Rename list`, `Move list up`,
  `Move list down`, and `Delete list` for its list actions; a library playlist row and every other
  level draw the generic row moves where applicable.
- `docs/usage.md` describes the rows, the `## Browse row context menu` and `## Browse row order`
  invariants name the route and tests that exist, every menu label fits the 1024×768 window, and
  `make check` passes.

## Done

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
