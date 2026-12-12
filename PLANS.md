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

_None yet._

### Drive the Songs list's `Remove duplicates` action from the command line with `--remove-duplicates` (planned 2026-12-11 by the plan role)

**Goal.** The row context menu's `Remove duplicates` has no remote command while its neighbours
`Remove` and `Clear` have `--remove-selected` and `--remove-all`. Add `--remove-duplicates` (wire
name `remove-duplicates`) that publishes the existing `Message::RemoveDuplicatesBrowse`, so a
script runs exactly the menu row: on the showing shared **Songs** list it drops later copies of a
repeated song id and keeps the first, and on a saved list's songs opened from its Playlists row
with no search active it also shortens that list's stored ids (and, once the pending saved-list
dedupe resync plan lands, replaces the Apple Music copy through the same message). It is a no-op,
without an error, on every other view and level, on a loading/empty/failed list, and when no
duplicate exists. No new message, key binding, setting, or persisted field is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::RemoveDuplicates` directly after `RemoveAll`, documented
  like its neighbours as running the context menu's `Remove duplicates`; add the `line()` arm
  `"remove-duplicates"`, the `message()` arm `Message::RemoveDuplicatesBrowse`, and the
  `parse_line()` arm `"remove-duplicates" => Command::RemoveDuplicates`. Extend the `Command`
  enum's module-level doc sentence that names `remove-selected` and `remove-all`, and the
  `parse_line` doc's no-argument command list, so both name the new command and its one-shot,
  shared-Songs-only nature.
- `src/cli.rs`: add `"--remove-duplicates" => CliAction::Remote(Command::RemoveDuplicates)`
  beside `--remove-all`, and add the flag to `HELP_TEXT`'s remote-control block. The flag takes
  no argument, so the existing `extra_or` path refuses a trailing word with a usage error and
  exit status 2, like `--remove-all`.
- Tests. `src/ipc/tests.rs`: add `Command::RemoveDuplicates` to
  `every_command_parses_back_from_its_wire_line`; add its mapping assertion to
  `each_command_maps_to_its_player_message`; add `"remove-duplicates now"` to
  `an_unknown_or_malformed_line_is_refused`; add `refusal("ok remove-duplicates\n", &
  Command::RemoveDuplicates)` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs`: add the flag
  to `remote_flags_parse_to_their_commands`, the help needles in
  `help_text_names_every_flag_and_variable`, and an `ExtraArgument` case to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/repo_hygiene.rs`: add `"--remove-duplicates"` to
  `the_readme_documents_the_cli_flags`'s flag list, and add the flag to `README.md`'s usage
  paragraph's flag run, so the hygiene test finds it there.
- Docs. `docs/usage.md`: add the flag to both remote flag lists (the `nostalgia --...` run and
  the no-argument list), and extend the sentence that says `remove-selected`/`remove-all` remove
  the selected row or clear the list so it also says `remove-duplicates` drops later copies of a
  repeated song, keeping the first: one-shot and local, no persisted setting of its own, and a
  no-op with no duplicate, a loading/empty/failed list, or any view or level other than the
  shared `Songs` list, while a saved list's songs also get their stored ids shortened like the
  menu row. `docs/invariants.md` `## Browse row removal`'s **Enforced by** sentence that names
  the remote `remove-selected` and `remove-all` commands gains `remove-duplicates`.

**Files touched.** `src/ipc/protocol.rs`, `src/cli.rs`, `src/ipc/tests.rs`, `src/repo_hygiene.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player showing a Songs list whose ids repeat, `nostalgia --remove-duplicates`
  exits 0 and the player shows one row per id with each first copy kept, the same rows the
  context menu's `Remove duplicates` leaves; a saved list shown from its Playlists row also has
  its stored `user_playlist` ids shortened, surviving a reopen, and with a signed-in copy the
  same Apple Music resync the menu row schedules runs.
- `nostalgia --remove-duplicates` on the Artists, Albums, or Playlists view, on a flat song list,
  on a Songs list with no duplicate, and on a loading, empty, or failed list exits 0 and leaves
  the rows, the stored lists, the recorded Apple Music ids, and the settings file unchanged.
- `nostalgia --remove-duplicates now` prints the usage error naming `--remove-duplicates` and the
  extra word and exits 2; `nostalgia --help` lists the flag; `README.md` names it; and the wire
  word `remove-duplicates extra` is refused by the listener rather than acted on.
- `make check` passes.

### Remote control: queue the selected browse row with `--play-next` (planned 2026-12-11 by the plan role)

**Goal.** A remote command can do the browse context menu's `Play next` (and Jump to File's
`Enqueue`) action: queue the showing song list's selected row to play on the next forward step,
or clear the queue when that same row is already queued. No new message, setting, chord, or
persisted field is added; the queue stays layout-only and unsaved.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::PlayNext` beside `Command::RemoveSelected`, with a doc
  comment naming the three song views, the toggle, and the no-op rules; `line()` returns
  `"play-next"`; `message()` returns `Message::PlayNextSelected`; `parse_line` matches
  `"play-next"`; add it to the no-argument command list in `parse_line`'s doc comment.
- `src/cli.rs`: `--play-next` parses to `CliAction::Remote(Command::PlayNext)` beside
  `--remove-selected`, and `HELP_TEXT` names it in the remote-control block. It takes no
  argument, so the shared extra-argument check refuses a following word.
- Tests. `src/ipc/tests.rs`: add `Command::PlayNext` to
  `every_command_parses_back_from_its_wire_line`, `Command::PlayNext` → `Message::PlayNextSelected`
  to `each_command_maps_to_its_player_message`, and `"play-next now"` to
  `an_unknown_or_malformed_line_is_refused`. `src/cli.rs`'s tests: add `--play-next` to
  `remote_flags_parse_to_their_commands` and `--play-next now` to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`;
  `help_text_names_every_flag_and_variable` already scans `HELP_TEXT`. `src/repo_hygiene.rs`'s
  `the_readme_documents_the_cli_flags` flag array gains `--play-next`.
- Docs. `README.md`'s remote flag list gains `--play-next`; `docs/usage.md` gains it in the
  remote-control command list and the no-argument list, plus one sentence: it queues the selected
  row on `Songs`, `All Songs`, or `Recently Played` exactly like the context menu's `Play next`,
  and running it again on the queued row clears the queue; it is a no-op with no selection, off
  those views, or on a loading or failed list, changes no selection, view, or setting, and is not
  persisted. `docs/invariants.md` `## Play next queue` Guarantee and **Enforced by** name the
  remote route (`Command::PlayNext.message`), and `## Command line` records the no-argument
  command and its mapping.

**Files touched.** `src/ipc/protocol.rs`, `src/cli.rs`, `src/ipc/tests.rs`, `src/repo_hygiene.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- In a running player with a loaded `Songs` (or `All Songs` or `Recently Played`) list and a
  selected row, `nostalgia --play-next` exits 0 and the row's right-aligned label reads `Next`
  before its length; running `--play-next` again while that row is queued clears it and the label
  returns to the plain length. The next forward step then plays that row, exactly as after the
  context menu's `Play next`.
- `--play-next` with no selected row, while another view is showing, and on a loading or failed
  list exits 0 and changes no queue, selection, view, playback, or saved setting.
- `nostalgia --play-next extra` is refused as an unexpected argument naming both `extra` and
  `--play-next` with status 2, before the socket is resolved; `nostalgia --help` and `README.md`
  name the flag.
- `docs/usage.md` describes the command, the invariants name the message mapping, and `make check`
  passes.

**Size.** One command variant, three match arms, one CLI arm and help line, three test additions
plus two CLI test additions, the hygiene flag array, and doc prose — a few dozen lines.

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
