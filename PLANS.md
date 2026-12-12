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

### Delete a saved stream bookmark from the command line with `--delete-bookmark <url>` (planned 2026-12-11 by the plan role)

**Goal.** The BOOKMARKS panel's per-row `Delete` button removes a saved stream URL, but no remote
command reaches that action: `--bookmarks` only toggles the panel, and `--play-url` plays a URL.
Add `--delete-bookmark <url>` (wire name `delete-bookmark`) that removes the trimmed URL from the
saved stream list exactly when an entry equals it, without opening the panel and without requiring
it to be open — unlike the panel's `Delete`, which is a no-op while the panel is closed. The other
saved URLs keep their order, the panel's open or closed state is untouched, and the shortened
list persists as `bookmark=` rows as it does after the panel's delete. A URL no
saved entry equals is a silent no-op that exits 0. The CLI and listener refuse a missing, blank,
or control-character URL as their other named commands do. No new setting, key binding, panel
state, or persisted field is added.

**Approach.**

- `src/ui/handlers/bookmarks.rs`: extract the removal from `delete_bookmark` into a private
  `remove_bookmark(player: &mut WinampPlayer, url: &str)` that keeps only entries not equal to
  `url`. Keep `delete_bookmark`'s `bookmarks_open` guard and have it call the helper. Add
  `pub(in crate::ui) fn delete_bookmark_remote(player: &mut WinampPlayer, url: &str) ->
  Task<Message>`: trim `url`, return `Task::none()` for an empty remainder, otherwise call the same
  helper. It never reads or writes `bookmarks_open` or any other panel field, so it works while the
  panel is closed and leaves an open panel as it is.
- `src/ui/message.rs`: add `DeleteBookmarkRemote(String)` beside `DeleteBookmark`, documented as the
  remote-only request to delete a saved stream URL without the panel.
- `src/ui/mod.rs`: dispatch `Message::DeleteBookmarkRemote(url)` to
  `handlers::bookmarks::delete_bookmark_remote(player, &url)`.
- `src/ipc/protocol.rs`: add `Command::DeleteBookmark(String)` after `Bookmarks`; `line()` renders
  `delete-bookmark <url>`, `message()` returns `Message::DeleteBookmarkRemote(url.clone())`, and
  `parse_line` routes it through `remainder_argument(trimmed, "delete-bookmark", "URL",
  Command::DeleteBookmark)` beside `open-list`. Update the whole-remainder command list in that
  function's comment to name `delete-bookmark`, and its error doc to name the missing-URL and
  control-character refusal.
- `src/cli.rs`: add `CliAction::DeleteBookmarkArgument(Option<String>)`, a `--delete-bookmark` arm
  beside `--bookmarks`, and `delete_bookmark_action` modelled on `play_url_action` (trim; refuse an
  empty or control-character value; `extra_or`). Add `delete_bookmark_argument_text` in the same
  two-line shape as `play_url_argument_text`, naming the flag and `URL`, and add a
  `--delete-bookmark <url>` line to `HELP_TEXT`'s remote block.
- `src/main.rs`: print `cli::delete_bookmark_argument_text(&value)` for the new `CliAction` variant
  and exit 2, as the `PlayUrlArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::DeleteBookmark("https://radio.example/live".to_string())`
  to `every_command_parses_back_from_its_wire_line`, its mapping assertion to
  `each_command_maps_to_its_player_message`, and a remainder-parsing test mirroring
  `an_open_list_line_without_a_name_is_refused`: bare and whitespace-only `delete-bookmark` refuse
  a missing URL, a URL with a control character refuses, `"  delete-bookmark
  https://radio.example/live?x=1 \n"` parses to that URL, and `delete-bookmarkx` is unknown. Add
  `"ok delete-bookmark https://radio.example/live\n"` to the acceptance cases. `src/cli.rs`: add
  `--delete-bookmark https://radio.example/live` to `remote_flags_parse_to_their_commands`, a
  trim/refusal test beside `play_url_takes_one_non_empty_url`, the error text's two lines and
  flag/value spellings, and an `ExtraArgument` case for `["--delete-bookmark", "https://radio.example/live",
  "extra"]` in `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`; the existing
  `the_parser_and_help_text_name_the_same_flags` and `the_readme_documents_the_cli_flags` cover
  the new help and README spellings. `src/ui/tests/bookmarks_tests.rs`:
  `remote_delete_removes_only_the_matching_url_with_the_panel_closed` saves three URLs, leaves the
  panel closed, and dispatches `Message::DeleteBookmarkRemote("  https://two.example/stream  ")`,
  asserting the first and third remain in saved order and the panel is still closed; then dispatches
  an unknown URL and a whitespace-only one and asserts the list is unchanged; then sends
  `Message::ToggleTimeDisplay` and asserts the settings snapshot's bookmarks are the shortened list.
  `remote_delete_keeps_an_open_panel_open_and_its_other_rows` opens the BOOKMARKS panel, dispatches
  a matching URL, and asserts the panel flag, its other rows, and every unrelated player field are
  unchanged except the removed entry.
- Docs. `README.md` and `docs/usage.md` add `--delete-bookmark <url>` to their remote flag runs.
  `docs/usage.md`'s BOOKMARKS panel prose notes the remote route beside the row's `Delete`: the
  trimmed URL must equal a saved entry, the other rows keep their order, an unknown URL is a silent
  no-op, the panel need not be open, and the panel's own state is untouched; its named-argument
  prose beside `--play-url`/`--open-list` describes the trim, the missing/blank/control refusal, and
  that the command opens no panel and changes no playback or setting. `docs/invariants.md`
  `## Stream bookmarks` gets a bullet for `delete_bookmark_remote` sharing `remove_bookmark`
  (panel untouched and not required open, exact trimmed match, other rows in saved order, unknown
  or blank no-op) with **Pinned by** entries for the two `remote_delete_*` tests; `## Command line`
  names the remainder command, its `Message::DeleteBookmarkRemote` mapping, and the
  missing-URL/control-character refusal beside the `play-url` paragraph.

**Files touched.** `src/ui/handlers/bookmarks.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/tests/bookmarks_tests.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player holding saved bookmarks `https://one.example/live`,
  `https://two.example/stream`, and `https://three.example/live`, `nostalgia --delete-bookmark
  " https://two.example/stream "` exits 0; the saved list then holds the first and third in that
  order; after the next settings write and a relaunch the settings file has no `bookmark=` line for
  the deleted URL and still has the other two. The command leaves the BOOKMARKS open flag, the Play
  URL panel and box, playback, volume, selection, view, window, and every setting unchanged.
- The same command reaches a player whose BOOKMARKS panel is closed, and leaves an open BOOKMARKS
  panel open with its other rows in saved order.
- `nostalgia --delete-bookmark https://unknown.example/live` exits 0 and changes no saved bookmark,
  panel, playback, or setting. `nostalgia --delete-bookmark`, a whitespace-only value, and a
  control-character URL each print the two-line usage error naming `--delete-bookmark` and exit 2;
  `nostalgia --delete-bookmark https://radio.example/live extra` reports `extra` as an unexpected
  argument after `--delete-bookmark` and exits 2; the listener refuses a wire `delete-bookmark`
  with no URL or one with a control character and accepts `delete-bookmark
  https://radio.example/live`.
- `nostalgia --help` lists `--delete-bookmark <url>`, `README.md` and `docs/usage.md` name it, and
  `make check` passes.

**Size.** One command variant with its line, message, and parse arms, the CLI action and exit arm,
one small handler helper plus a remote wrapper, four test additions, and doc prose — a few dozen
lines.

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
