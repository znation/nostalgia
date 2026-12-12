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

### Re-base the main window's chrome — LCD, title bar and transport row — onto the pixel faces (part 2/4 of the pixel-font split, requires part 1/4 landed) (planned 2026-10-30 by the plan role)

**Goal.** The main window's every text — the LCD's elapsed readout, status row and
indicator strip, the Now Playing line, the title-band label, the transport row's
glyph and word buttons, the compact mini-transport strip — renders in the vendored
faces at on-grid sizes, matching the base skin's bitmap look of
`winamp-screenshots/winamp-2.05-main.jpg` and `winamp-2.x-stack.png`. Scoped to
whole controls so nothing is half-converted: each control's face, size and glyphs
land in this part (part 1/4 supplies `theme::ui_font`/`shape_font`, parts 3/4 and
4/4 do the other views).

**Files touched.** `src/ui/views/now_playing.rs`, `now_playing/indicator.rs`,
`now_playing/status.rs`, `views/title_bar.rs`, `views/transport.rs`,
`views/mini_transport.rs`, `views/mod.rs` (the shared `labeled_button`, whose
`Text` carries no font today), plus the test modules that capture these views'
fragments (`views/tests/chrome.rs`, `lcd_display.rs`, `now_playing.rs`,
`transport.rs`, `shade.rs`, and the `src/ui/tests/` modules that read their text
bounds).

**Approach.**

1. Face and glyph swaps: the button glyphs strings — `transport_glyphs()`'s
   `◀◀/▶/II/■/▶▶` (`views/transport.rs:43`), the LCD's `▶/II/■`
   (`now_playing.rs`'s `transport_glyph`), title_bar's `–` and `✕` — render with
   `theme::shape_font()` (Tiny5, probed crisp at 16). The options button's `⚡`
   becomes `≡` and the title bar's shade `▭` becomes `□` (uncovered by both
   faces; the covered substitutes, probed crisp). Give `views/mod.rs`'s
   `labeled_button` a font parameter (private — all callers are in `views/`):
   word buttons and tooltips take `theme::ui_font()`, glyph buttons
   `theme::shape_font()`. The LCD readout, status row, indicator strip,
   title-band label and mini-transport readout take `theme::ui_font()`.
2. Size re-base onto the grid (only multiples of 8 draw crisp):
   `LCD_ELAPSED_SIZE` 34→32, `LCD_TRANSPORT_SIZE` 22→24, `lcd_text`'s 20→24,
   the literal `Now Playing: ` 20→24, `LCD_INDICATOR_SIZE` 10→8,
   `LCD_STATUS_SIZE` 12→16, the title-band label 14→16, the mini-transport
   readout 14→16, tooltip words 12→16; button labels stay at iced's 16. Keep
   each control's fixed box (`LCD_TRANSPORT_WIDTH`, `LCD_STATUS_HEIGHT`,
   `OPTIONS_BUTTON_WIDTH` 30.0, the Repeat/Shuffle pinned widths, the title-bar
   `TITLE_BAR_BUTTON_WIDTH`) unless the face's measured advance no longer fits
   it; where it does not, re-derive the width from the run and note the change.
3. Re-derive, rather than re-pin blindly, the affected text-bound assertions: a
   test whose claim is a relationship (a neighbour gap, a slot that does not
   reflow when the glyph swaps, one control left of another) keeps the claim and
   takes its new numbers from the run; a test that pinned only the old face's
   metrics is updated to the measured numbers, with the comparison recorded in
   the change's summary.
4. Compare the visible result against `winamp-screenshots/winamp-2.05-main.jpg`
   (and `winamp-2.x-stack.png` for the docked context); the summary names the
   screenshot compared and the deviations left for the palette/geometry bug
   entries BUGS.md already tracks.

**Acceptance criteria.**

- Every text size the six modules hand iced is a multiple of 8, pinned by the
  rewritten constants' tests.
- A capture test per area proves the face: the elapsed readout, the title-band
  label and a transport word draw with Silkscreen's advance (e.g. `H` = 12.0 px
  at 16), and a glyph-bearing button draws its probed Tiny5 width (e.g. `▶` 8.0
  at 16, 2 colors).
- The transport row's buttons keep their fixed widths: a label-swap reflow test
  still passes.
- No control in scope is left on the system face; `make check` passes.

### Re-base the browse list and equalizer text onto the pixel faces (part 3/4 of the pixel-font split, requires part 1/4 landed) (planned 2026-10-30 by the plan role)

**Goal.** The browse list's rows and footer and the equalizer's labels render in
the vendored faces at on-grid sizes, matching the playlist-editor text of
`winamp-screenshots/winamp-2.x-stack.png`. Independent of parts 2/4 and 4/4 except
for part 1/4's seam, so a runner can take it alongside part 2/4.

**Files touched.** `src/ui/views/browse/rows.rs`, `src/ui/views/equalizer.rs`,
plus the test modules that capture their fragments (`views/tests/browse.rs`,
`equalizer.rs`, and the `src/ui/tests/` readouts/browse modules that read their
text bounds).

**Approach.**

1. Face swap: every `Text` in `rows.rs` and the equalizer's labels takes
   `theme::ui_font()`; the playing row's `▶` prefix marker (`rows.rs`'s
   `row_prefix`) takes `theme::shape_font()` (Tiny5 covers `▶`, probed crisp;
   Silkscreen does not).
2. Size re-base onto the grid, per the split's mapping (18→16, 14→16, 12→16):
   `rows.rs`'s empty-label 18, row-prefix 18, and row label 18 → 16; the song-row
   label 14 and footer 14 → 16; the equalizer's two label sites and the
   `.text_size(12)` style → 16. Keep each row's fixed heights where the new
   glyphs fit them; where a row overflows, re-derive the height from the run and
   note the change (16px text in the current row boxes is expected to fit
   because the rows already leave padding, but the tests decide).
3. Re-derive the affected text-bound assertions as in part 2/4: relationships
   keep their claims with re-measured numbers; metric-only pins re-measured.
4. Compare against `winamp-screenshots/winamp-2.x-stack.png`'s playlist editor;
   the summary names the comparison.

**Acceptance criteria.**

- Every text size `rows.rs`/`equalizer.rs` hand iced is a multiple of 8, pinned
  by tests.
- A capture test proves the face: a browse row label draws with Silkscreen's
  advance and the playing `▶` marker with Tiny5's probed 8.0 px width at 16.
- The playing-row marker swap keeps `row_prefix`'s pinned behavior tests
  passing; `make check` passes.

### Re-base the remaining panels, make the face the app's default, and sync the docs (part 4/4 of the pixel-font split, requires part 1/4 landed, requires part 2/4 landed, requires part 3/4 landed) (planned 2026-10-30 by the plan role)

**Goal.** The small panels (about, file info, jump-to-file, jump-to-time, options,
save list, save preset) render in the face at on-grid sizes; the face becomes the
app-wide default so no future text can silently fall back to the system sans; the
docs record the embedded faces and licenses. Requires the earlier parts because the
default-font switch re-styles every text that has no explicit font, which must not
land while any scoped view is still unconverted.

**Files touched.** `src/ui/views/{about,file_info,jump_file,jump_time,options,
save_list,save_preset}.rs`, `src/ui/mod.rs` (the `.default_font` switch beside the
part 1/4 registration), `src/ui/layout_capture.rs` (the renderer default),
`README.md`, and any test module whose captured fragments move.

**Approach.**

1. Each of the seven panels face-swaps and re-bases its sizes per the split's
   mapping (18→16 here for every site; `jump_file.rs`'s four, others one each).
   The panel headings (`FILE INFO`, `JUMP TO FILE`, …) keep their tape-strip
   styling; compare against `winamp-screenshots/winamp-2.x-stack.png`.
2. `src/ui/mod.rs`: add `.default_font(theme::ui_font())` beside the
   registration. `src/ui/layout_capture.rs`: pass `theme::ui_font()` as
   `headless_renderer()`'s default font so captured tests resolve unlabeled text
   the same way the app now does (the seam this run probed:
   `Headless::new(Font::with_name("Tiny5"), ...)` resolved a `Font::default()`
   text to the named family). After parts 1–3 no `Text` widget relies on the
   default; the text inputs (the browse search box and the four panels') adopt it
   here, so their captured bounds re-derive with the switch. Any remaining site a
   part missed also moves here — a capture test for the default (below) is the
   check.
3. Docs, same part: `README.md` names the two embedded faces and their license
   beside the screenshot section (the license record lives at
   `assets/fonts/README.md`); refresh `docs/screenshots/`'s captures if this
   part's metrics move the chrome's look; update `docs/usage.md` only where a
   control's described behavior changed (none is expected — the faces change
   rendering, not bindings).

**Acceptance criteria.**

- A capture test renders `NOSTALGIA` at size 16 with no `.font()` and pins
  Silkscreen's 100.0 px width, proving the app's default face is the embedded
  one and the test renderer resolves the same; that test is the split's
  end-state proof.
- The seven panels' sizes are multiples of 8, pinned by tests; their captured
  assertions re-derived per part 2/4's rule.
- `README.md` names the faces and `OFL`; `make check` passes.

### Stream bookmarks, part 1/2: Save the URL in the Play URL panel as a stream bookmark (planned 2026-12-11 by the plan role)

**Goal.** The Play URL panel can play a stream URL but remembers only the last one. Give the panel a
`Bookmark` button that saves the box's trimmed URL to the settings file, so a stream typed there
(played or not) survives a relaunch; refuse a blank box, a URL the play seam refuses, and a URL
already saved. The panel's play path, last-URL seed, and notes stay as they are. This part adds no
list UI: part 2/2 opens and manages the saved URLs.

**Approach.**

- Settings. `src/settings.rs`: add a player-owned `bookmarks: Vec<String>` (saved order, oldest
  first) to `Settings`, default empty, documented beside `recently_played`.
  `src/settings/text/encode.rs`: after the `recently_played=` row, write one `bookmark=<url>` line
  per entry (none when empty) through `one_line`. `src/settings/text/keys.rs`: add
  `parse_bookmark` (trim; skip an empty value; push in file order; keep a repeated URL as written)
  and dispatch `"bookmark"` in `src/settings/text/mod.rs` through `reports.applied`.
  `src/settings/fields.rs`: add `bookmarks()`/`set_bookmarks()` and include the list in a widened
  `take_player_lists()` return. `src/settings/merge.rs`: compare it as a player-owned list
  (`bookmarks: _` in `scalars_match`) and merge it with `merged_field` beside `recently_played`.
  `src/settings/snapshot.rs`: default empty. Update the doc wording that counts or lists the
  player-owned list fields (the `Settings`/module docs, `merge.rs`'s `scalars_match` comment,
  `fields.rs`'s `take_player_lists` doc, and `player/persist.rs`'s `lists_match` comment) so it
  names five, not four.
- Player. `src/ui/player.rs`: add `bookmarks: Vec<String>`; seed it in `adopt_saved_settings` from
  `saved.bookmarks()`, compare it in `persist_settings_if_changed`'s `lists_match`, carry it in
  the fresh snapshot, and extend the matching `take_player_lists()` move branch. It lives only on
  the UI player, not `AppState`.
- Validation. Add `pub(crate) fn playable_url_refusal(url: &str) -> Option<String>` in
  `src/apple_music.rs` (beside the `artwork_url_problem` re-export): it calls
  `validation::ensure_preview_url_is_valid(Some(url))` and returns `error.to_string()` on `Err`, so
  a refused bookmark shows exactly the wording a refused play shows. Widen nothing else.
- Panel. `src/ui/views/modal.rs`: extend `NamingPanel` with
  `extra: Option<(&'static str, Message)>`, drawn between `Save` and `Delete` in
  `view_naming_panel`; the existing panels pass `None` and keep their rows. `src/ui/views/play_url.rs`:
  pass `Some(("Bookmark", Message::BookmarkUrl))`; add the `Bookmarked` and `Already bookmarked`
  note constants there.
- Message/handler. `src/ui/message.rs`: add `BookmarkUrl` beside `PlayUrlSubmitted`, documented.
  `src/ui/handlers/play_url.rs`: `bookmark_url(player)` is a no-op while `play_url_open` is false;
  otherwise it trims the box and sets `play_url_note`: `Type a URL` when blank, the seam's refusal
  when `playable_url_refusal` answers some, `Already bookmarked` when the URL is already in
  `player.bookmarks`, else pushes it in order and sets `Bookmarked`. The panel stays open in every
  branch, no other state changes, and `play_url_changed` already clears the note. Route the message
  in `src/ui/mod.rs`.
- Tests. `src/settings/tests.rs`: `bookmarks_round_trip_in_saved_order` (empty writes no line; two
  URLs keep order; a blank line is skipped and reported) and a merge case.
  `src/ui/tests/bookmark_tests.rs` (new module registered in `src/ui/tests/mod.rs`):
  `bookmarking_the_box_url_stores_it_and_shows_the_note`,
  `a_blank_bookmark_box_asks_for_a_url`,
  `a_refused_bookmark_uses_the_play_seams_wording`,
  `a_duplicate_bookmark_is_refused_without_a_second_entry`,
  `a_saved_bookmark_seeds_the_player_and_the_next_snapshot`, and
  `bookmarking_is_a_no_op_while_the_panel_is_closed`. In the Play URL view test, assert the row
  draws `Save`, `Bookmark`, `Close` and the new button publishes `Message::BookmarkUrl`.
- Docs. `docs/usage.md` Play URL paragraph: the row now reads `Save`, `Bookmark`, `Close`; describe
  the three refusal notes and that the URL is saved even before it plays. The settings paragraph
  gains the `bookmark=<url>` lines and their rules. `docs/invariants.md` `## Play URL panel`: update
  the button-row guarantee and add the Bookmark rule; `## Settings persistence`: add the new lines;
  name the new tests in **Pinned by**.

**Files touched.** `src/settings.rs`, `src/settings/fields.rs`, `src/settings/merge.rs`,
`src/settings/snapshot.rs`, `src/settings/text/encode.rs`, `src/settings/text/keys.rs`,
`src/settings/text/mod.rs`, `src/settings/tests.rs`, `src/ui/player.rs`, `src/ui/player/persist.rs`,
`src/ui/message.rs`, `src/ui/handlers/play_url.rs`, `src/ui/views/modal.rs`,
`src/ui/views/play_url.rs`, `src/ui/mod.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/bookmark_tests.rs`,
`src/apple_music.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `https://radio.example.com/live` in the Play URL box, `Bookmark` keeps the panel open, shows
  `Bookmarked`, and the next settings save carries `bookmark=https://radio.example.com/live`; a
  relaunch with that file seeds the saved URL in the player.
- A blank box shows `Type a URL`; an `http://` URL and an internal-host URL show the same refusal
  text a play gets for them; pressing `Bookmark` again on a saved URL shows `Already bookmarked`.
  None of these writes a line, saves a second copy, or changes playback, the browse view, window
  state, or another panel.
- Saving an unrelated setting (a volume step, say) does not duplicate or reorder the bookmark
  lines, and the settings file round-trips two bookmarks in the order they were saved.
- `docs/usage.md` and `docs/invariants.md` describe the button and the `bookmark=` lines, their
  **Pinned by** tests exist, and `make check` passes.

### Stream bookmarks, part 2/2: Open and manage stream bookmarks from a Bookmarks panel (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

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

### Remove duplicate songs from the shared playlist with a context-menu row (planned 2026-12-11 by the plan role)

**Goal.** A showing song list can hold the same `Song::id` more than once: an append to a saved list
stores a second copy, and reopening that list resolves each stored id to a row. Give the shared
`Songs` list a `Remove duplicates` row in its browse context menu that keeps the first copy of each
song and drops every later one. When those songs came from a saved list (not a search result), the
same action drops the repeated ids from that saved list too, so the shortened list survives a
reopen and the next launch; the action changes no other list, view, playback, or setting.

**Approach.**

- List state. `src/ui/browse/ordering.rs`: add
  `pub(in crate::ui) fn remove_duplicate_rows(&mut self, key: impl Fn(&T) -> String) -> bool` on
  `BrowseList<T>`. Guard like `remove_all_rows` (loading, a stored error, or fewer than two rows
  returns `false`). Collect the indices after the first occurrence of each key, then remove them in
  descending index order through the existing `remove_row_at`, so the cached titles and labels and
  the `library_positions` bijection stay in lockstep and the epoch/selection rules are exactly the
  row removals' rules. Returns whether any row was dropped; a list with no duplicates changes
  nothing, epoch included.
- Saved list. `src/ui/handlers/save_list.rs`: add
  `remove_saved_list_duplicates(player, name) -> bool` beside `remove_saved_list_song`: find the
  named saved list, retain only the first occurrence of each id in `song_ids`, and, when that
  shortened the list, refresh its Playlists row through `sync_saved_playlist_row_count`. It never
  removes the list (the first copy always survives) and leaves a missing name unchanged.
- Handler. `src/ui/handlers/browse/ordering.rs`: add `remove_duplicates(player)`. It is a no-op
  outside `CurrentView::Songs`, exactly like `remove_selected` and `remove_all`. Capture the
  saved-list name the same way `remove_selected` does (`SongsOrigin::UserPlaylist(name)` with no
  active search); call `player.songs.remove_duplicate_rows(|song| song.id.clone())`; if it dropped
  rows and a name was captured, call `remove_saved_list_duplicates`. Returns no task.
- Menu and message. `src/ui/message.rs`: add `RemoveDuplicatesBrowse` beside `RemoveAllBrowse` and
  `RemoveSelectedBrowse`, documented with the Songs-only guard, the saved-list persistence, and the
  one-shot semantics for every other origin. `src/ui/message/context.rs`: add
  `BrowseContextAction::RemoveDuplicates`, documented like `Remove` and `Clear` as a shared-Songs-only
  action. `src/ui/handlers/browse/context.rs`: push a `Remove duplicates` row directly after `Clear`
  for `songs_level`, and map the action to `Message::RemoveDuplicatesBrowse` in
  `browse_context_action`. Route the message in `src/ui/mod.rs` beside the other ordering arms.
- Tests. `src/ui/browse/tests.rs`: `remove_duplicate_rows_keeps_the_first_copy_and_bumps_the_epoch`
  (with cached titles/labels and a selection set), `remove_duplicate_rows_with_no_duplicates_is_a_noop`,
  and `removing_duplicates_after_a_reorder_keeps_the_restore_a_permutation` (reverse, dedupe,
  `restore_library_order` yields library order minus the dropped copies). `src/ui/tests/removal_tests.rs`:
  `remove_duplicates_keeps_the_first_copy_and_drops_the_rest` (the handler over a loaded Songs list),
  `remove_duplicates_is_a_noop_outside_the_songs_view_and_without_duplicates`,
  `remove_duplicates_of_a_saved_lists_songs_drops_the_repeated_ids` (the saved list's `song_ids` and
  its Playlists row count follow), and
  `removing_duplicates_from_a_search_over_a_saved_list_leaves_its_ids_alone`.
  `src/ui/tests/browse_context_tests.rs`: extend `context_rows_for_lists_each_levels_actions` to
  expect `RemoveDuplicates` directly after `Clear` on `Songs` and to keep it absent on the flat song
  lists and other levels; add `a_remove_duplicates_row_dedupes_the_songs_and_closes_the_menu`
  driving `run_context_action(..., BrowseContextAction::RemoveDuplicates, "RemoveDuplicatesBrowse")`.
- Docs. `docs/usage.md`: the context-menu paragraph gains `Remove duplicates` in the
  `Remove`/`Clear` sentence and the action summary; the Delete/Clear paragraph describes what the row
  keeps (the first copy), that a saved list's songs are shortened in place like Delete while a
  search over one is untouched, and that every other origin changes the showing list only.
  `docs/invariants.md` `## Browse row removal`: add a paragraph for the new sibling (guarantee, the
  `CurrentView::Songs` guard, the saved-list persistence, and the permutation/epoch rules) and name
  the new tests in **Pinned by**; `## Browse row context menu`: add the row to the `Remove`/`Clear`
  sentence and the re-dispatch list.

**Files touched.** `src/ui/browse/ordering.rs`, `src/ui/browse/tests.rs`,
`src/ui/handlers/browse/ordering.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/save_list.rs`, `src/ui/message.rs`, `src/ui/message/context.rs`, `src/ui/mod.rs`,
`src/ui/tests/removal_tests.rs`, `src/ui/tests/browse_context_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With `Songs` showing `[A, B, A, C, B]`, a right press on any row offers `Remove duplicates`
  directly after `Clear`; choosing it leaves `[A, B, C]` in that order, drops the selection, bumps
  that list's epoch, and leaves every other list, the current view, the search state, playback, the
  played history, and settings alone.
- The same menu on `All Songs`, `Recently Played`, Artists, Albums, or Playlists has no
  `Remove duplicates` row, and the message outside `Songs` changes nothing.
- On a list with no duplicate ids, the action is a no-op: the rows and epoch are unchanged and the
  menu still closes.
- With those songs opened from the saved list that stored `[A, B, A]` and no search active, the
  action leaves the saved list's ids `[A, B]` and its Playlists row count showing 2, and the next
  settings save carries the shortened `user_playlist=` line; with a search result over that same
  saved list showing, the action leaves the saved list's ids untouched.
- After a reverse or sort of a list with duplicates, the dedupe followed by the list's restore
  returns library order minus the dropped copies (no row lost or duplicated); the
  `## Browse row removal` and `## Browse row context menu` invariants and `docs/usage.md` describe
  the row, their **Pinned by** tests exist, and `make check` passes.

### Remote control: open a saved list by name with `--open-list <name>` (planned 2026-12-11 by the plan role)

**Goal.** A script can open one of the player's saved song lists without first switching the browse
view to Playlists and choosing its row. `--open-list <name>` sends one command to the running
player; it shows the saved list's songs exactly as choosing that list's Playlists row does —
resolved in stored order through the service seam under the Songs view with the saved-list origin,
so Back returns to Playlists. The name matches the stored name ignoring ASCII case, like the
other by-name saved-list actions; a name no saved list carries changes nothing. It changes no
other list, selection, playback, or setting, and a missing, blank, or control-character name is
refused before any command is sent.

**Approach.**

- Wire. `src/ipc/protocol.rs`: add `Command::OpenList(String)` with `line()` →
  `open-list <name>` and `message()` → `Message::OpenSavedList(name.clone())`. Parse it like
  `play-url` and `search`: take the whole remainder of the line after `open-list`, trimmed, so a
  name with spaces survives rather than being split; refuse a missing, blank, or
  control-character-bearing value (the socket carries one command per line). Extend the enum,
  `line`, `message`, and `parse_line` doc comments, including the argument-taking command list.
- CLI. `src/cli.rs`: add `CliAction::OpenListArgument(Option<String>)` and `open_list_action`
  mirroring `play_url_action`/`search_action` (trim; refuse empty or control-bearing), dispatch
  `--open-list`, add `--open-list <name>` to `HELP_TEXT`'s remote list, and add
  `open_list_argument_text` with the same two-line, `Debug`-escaped error shape. `src/main.rs`:
  print that error and exit 2, beside the other argument errors.
- UI route. `src/ui/message.rs`: add `Message::OpenSavedList(String)` beside the saved-list
  messages, documented as the remote command's message. `src/ui/mod.rs`: route it to
  `handlers::save_list::open_saved_list(player, &name)`.
- Handler. `src/ui/handlers/save_list.rs`: add `pub(in crate::ui) fn open_saved_list(player,
  name) -> Task<Message>` beside `user_playlist_selected`. Resolve `name` through the existing
  `saved_playlist_index` (ASCII-case-insensitive, as the other by-name saved-list actions do),
  clone that entry's stored name, and hand it to `user_playlist_selected`, so the clear-then-issue
  fetch, `SongsOrigin::UserPlaylist(stored name)`, pending-resolution recording, timeout, and Back
  destination are the Playlists row's own. An unknown name returns `Task::none()` without touching
  the view, songs buffer, search state, or selection.
- Tests. `src/ipc/tests.rs`: add `OpenList` to the line/message round-trip coverage; parse `open-list
  Morning Drive` and a name with punctuation; refuse `open-list` alone, `open-list   `, a
  control-bearing name, and an unknown command; add its `ok open-list <name>` refusal echo.
  `src/cli.rs` tests: `--open-list "Morning Drive"` parses to the command with the name trimmed;
  a missing, blank, or control-bearing value is `OpenListArgument`; a second argument is the usual
  extra-argument error; add `--open-list` to the `HELP_TEXT` flag check. `src/ui/tests/save_list_tests.rs`:
  `remote_open_list_opens_the_named_saved_list` (a player with a saved list whose ids resolve in
  saved order: update `Command::OpenList("Morning Drive".into()).message()`, assert the Songs view
  and the saved-list origin, drain the task and assert the row ids are the saved order, then Back →
  Playlists) and `remote_open_list_matches_ignoring_case_and_is_a_noop_unknown` (a lower-case name
  opens the list and records its stored casing; an unknown name leaves the view, search state,
  origin, rows, and selection untouched and schedules no task).
- Docs. `README.md`'s remote flag sentence gains `--open-list <name>`, and
  `src/repo_hygiene.rs`'s README flag list gains `--open-list`. `docs/usage.md` lists the command
  and describes its match/no-op/Back behavior beside the other saved-list commands.
  `docs/invariants.md`: `## Command line` gains the `open-list` paragraph (whole-remainder parse,
  trim/control refusal, case-insensitive name lookup, saved-row behavior, unknown-name no-op), and
  `## Saved playlists` gains the same guarantee with the new tests in **Pinned by**.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/tests/save_list_tests.rs`, `src/repo_hygiene.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With a saved list `Morning Drive` storing `[song-2, song-1]`, `nostalgia --open-list "Morning
  Drive"` exits 0 and the running player switches to the Songs view, shows those two rows in saved
  order under that saved-list origin, and Back returns to Playlists; no other list, the selection,
  playback, and settings are unchanged.
- `nostalgia --open-list "morning drive"` opens the same list and records the stored name `Morning
  Drive` as its origin, so a later delete of that list still finds the pending resolution by name.
- A name no saved list carries leaves the current view, search state, showing rows, selection,
  origin, and pending resolution unchanged and schedules no task.
- `nostalgia --open-list` with no value, a blank value, or a value with a control character prints
  the two-line argument error naming `--open-list` and exits 2 without resolving the socket; a
  value after the name is the usual unexpected-argument error.
- `README.md`, the `HELP_TEXT` flags, `docs/usage.md`, and the two `docs/invariants.md` sections
  describe the command, the repo_hygiene README check passes, and `make check` passes.

## Done
