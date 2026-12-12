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

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role)

**Needs review 2026-12-11 by feature: plan defect — part 1/4 is already implemented on main and archived done.** Commit `8f77eab76` ("Register the vendored Silkscreen/Tiny5 pixel faces with a capture test") landed this exact entry, and its done-stamped copy sits at `PLANS-DONE.md:10791`; reviewer commit `2a98acf5e` re-materialized the whole split after parts 1–4 had landed. The current code still carries the deliverable: `theme::UI_FONT_FAMILY`/`SHAPE_FONT_FAMILY` and `theme::ui_font()`/`shape_font()` (`src/ui/theme.rs:369`), both `.font(include_bytes!(…))` registrations (`src/ui/mod.rs:137`), `load_vendored_fonts()` in `headless_renderer()` (`src/ui/layout_capture.rs:66`), and `headless_captures_resolve_the_vendored_pixel_faces` pinning the 100.0 px `NOSTALGIA` width and the 8.0 px two-color `▶` (`src/ui/layout_capture.rs:441`). This entry is a stale duplicate, not work to build; the split's other three parts are likewise done in `PLANS-DONE.md` (lines 10937, 10987, 10876) while still listed under `## Planned`.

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
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf"))`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...)` satisfies directly; adding `.into()` leaves the
   argument type uninferable here; paths in `include_bytes!` are file-relative).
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

### Stream bookmarks, part 2/2: Open and manage stream bookmarks from a Bookmarks panel (planned 2026-12-11 by the plan role)

**Goal.** The settings file can hold stream bookmarks; give them a surface. An OPTIONS menu row
opens a transient `BOOKMARKS` panel listing every saved stream, playing one through the existing
Play URL path, and removing one. Nothing else in the library, playback, or other panels changes.

**Approach.**

- Panel. New `src/ui/views/bookmarks.rs`: a pure `bookmark_label(url: &str) -> String` (drop a
  leading `https://`, then keep at most 28 characters, appending `…` when cut) and
  `view_bookmarks_overlay(base, bookmarks: &[String], ...)` built on `modal::modal_overlay` and
  `panel_column("BOOKMARKS")`. Draw one `Scrollable` (the Jump to File panel's pattern) holding,
  per URL, a `Row` of a chrome play button labelled `bookmark_label(url)` that publishes
  `Message::PlayUrlRemote(url.clone())` and a `Delete` button publishing
  `Message::DeleteBookmark(url.clone())`; draw `No bookmarks` when the list is empty; finish with a
  `Close` button publishing `Message::ToggleBookmarks`. Style the play button like the pick-list /
  chrome rows, and use an owned-label button helper (the existing `labeled_button` takes
  `&'static str`).
- Player/messages. `src/ui/player.rs`: add `bookmarks_open: bool` (closed at launch, not
  persisted); add it to `close_transient_panels`, `transient_panel_open`, and the “at most one of”
  field docs that enumerate the transient panels. `src/ui/message.rs`: add `ToggleBookmarks` and
  `DeleteBookmark(String)`. Route both in `src/ui/mod.rs`.
- Handlers. New `src/ui/handlers/bookmarks.rs` (registered in `handlers/mod.rs`):
  `toggle_bookmarks` closes every other transient panel, flips the flag, and restores a shaded
  window first; `delete_bookmark` removes the exact matching URL from `player.bookmarks`, leaves
  the panel open, and touches nothing else (the normal persist sweep writes the shortened file).
- Overlay/Options. `src/ui/screen/overlay.rs`: draw the panel in the existing precedence chain
  (after Play URL, before Sort) and update the precedence comment. `src/ui/message/options.rs`:
  add `OptionsRow::Bookmarks` between `PlayUrl` and `Preferences`, label `Bookmarks...`, message
  `Message::ToggleBookmarks`; update `options_row_label`, `ALL`, and the draw-order message test
  in `src/ui/message/options/tests.rs`.
- Tests. `src/ui/tests/bookmarks_tests.rs`:
  `bookmark_label_strips_the_scheme_and_clips_long_urls` (short, exactly 28, longer with `…`),
  `opening_bookmarks_closes_other_panels_and_restores_a_shaded_window`,
  `the_bookmarks_panel_lists_every_saved_url_and_an_empty_note`,
  `deleting_a_bookmark_removes_only_that_url_and_persists`,
  `playing_a_bookmark_row_publishes_play_url_remote` (view test),
  `options_row_for_bookmarks_maps_to_toggle_bookmarks`, and
  `bookmarks_is_closed_on_a_fresh_player`.
- Docs. `docs/usage.md`: add `Bookmarks...` to the OPTIONS row list (between `Play URL...` and
  `Preferences...`) and a paragraph for the panel — labels, play-through-Play-URL (a success closes
  it, a refusal leaves the Play URL panel open with its report), per-row delete, empty state,
  Close/backdrop/Escape, and that it is not persisted. `docs/invariants.md`: new
  `## Stream bookmarks` (panel guarantee + enforced/pinned), and update `## Options panel`, the
  precedence paragraph in `## Transient panel dismissal` (the flag count and panel list), and the
  panel lists in `## Play URL panel` where they enumerate the transient panels.

**Files touched.** `src/ui/views/bookmarks.rs` (new), `src/ui/views/mod.rs`, `src/ui/handlers/bookmarks.rs`
(new), `src/ui/handlers/mod.rs`, `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/screen/overlay.rs`, `src/ui/message/options.rs`, `src/ui/message/options/tests.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/bookmarks_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- The OPTIONS menu shows `Bookmarks...` directly after `Play URL...`; choosing it closes any other
  transient panel, restores a shaded window, and draws a `BOOKMARKS` panel listing every saved URL
  by `bookmark_label`, or `No bookmarks` when the settings file held none.
- Pressing a bookmark's play row takes the Play URL route: a successful play closes the panel and
  records the URL as the last-URL seed; a refused URL closes the Bookmarks panel and leaves the
  Play URL panel open with the same inline report a typed URL gets.
- A row's `Delete` removes only that URL, keeps the panel open with the other rows in order, and
  the next settings save no longer carries its `bookmark=` line; a relaunch does not reopen the
  panel.
- `Close`, the backdrop, Escape, and any other transient panel close it; with the panel closed no
  other control changes behavior, and the `## Stream bookmarks` invariant names tests that exist.
  `docs/usage.md` describes the panel and `make check` passes.

## Done
