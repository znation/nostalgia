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

### Remote control: add the selected song to a saved list with `--add-to-list <name>` (planned 2026-12-11 by the plan role)

**Goal.** The browse context menu's `Add to list` row is the only way to append the selected song
to a named saved list; a script can open or reorder lists but cannot append to one. Add one remote
command, `add-to-list <name>`, whose argument names an existing saved list, and its matching
`--add-to-list <name>` flag. It appends the selected song row's id to that list exactly as the
`ADD TO LIST` panel's `Save` does — local append plus the mirrored Apple Music append when signed
in — without opening the panel. No new setting, chord, panel state, or persisted field is added,
and the panel stays closed.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::AddToList(String)` beside `Command::OpenList` with a doc
  comment; `key()` returns `format!("add-to-list {name}")`; `parse_line` routes it through the
  existing `remainder_argument(trimmed, "add-to-list", "saved list name", Command::AddToList)`
  before the one-word grammar, so a bare name, a blank remainder, and a control character are
  refused in the same shapes as `open-list`; name it in `remainder_argument`'s and `parse_line`'s
  doc comments (the remainder-command list, the error list, and "the four commands below" becomes
  five). `message()` maps it to `Message::AddSelectedToList(name.clone())`.
- `src/ui/message.rs`: add `AddSelectedToList(String)` beside `AddToListSubmitted`, documenting
  that it appends the selected song row's id to the named saved list, matches the name
  case-insensitively, is a no-op off `Songs`/`All Songs`/`Recently Played`, with no selected row,
  or with an unknown name, leaves the `ADD TO LIST` panel closed, and schedules the same mirrored
  append as the panel.
- `src/ui/handlers/save_list/append.rs`: extract the local append core from
  `add_to_list_submitted` into a private `append_song_at(player, index, song_id) -> Task<Message>`
  that pushes the id, calls `sync_saved_playlist_row_count`, and, when signed in with a recorded
  remote id, returns `append_into`. `add_to_list_submitted` keeps its refusals and panel close and
  calls the helper after it finds the index. Add `add_selected_to_list(player, name)`: use the
  existing private `selected_song_id`, `saved_playlist_index`, and `append_song_at`; return
  `Task::none()` for a missing selection or an unknown name, and change no panel state.
- `src/ui/mod.rs`: dispatch `Message::AddSelectedToList(name)` to
  `handlers::save_list::add_selected_to_list(player, &name)`.
- `src/cli.rs`: add `--add-to-list` beside `--open-list`, parsing with the same non-blank,
  control-character-free rule as `open_list_action` and the same extra-argument guard into
  `CliAction::Remote(Command::AddToList(name))`; add `CliAction::AddToListArgument(Option<String>)`
  and `add_to_list_argument_text` mirroring the open-list error text; add
  `--add-to-list <name>` to `HELP_TEXT`.
- `src/main.rs`: print `add_to_list_argument_text` and exit 2 for the new argument variant,
  beside `OpenListArgument`.
- Tests. `src/ipc/tests.rs`: map `Command::AddToList` to `Message::AddSelectedToList` in
  `each_command_maps_to_its_player_message`; add `add-to-list` round-trip, blank,
  control-character, and extra-argument cases beside the `open-list` cases, and `"add-to-list
  Mid"` where a no-argument command is refused. `src/cli.rs`'s tests: add `--add-to-list "Morning
  Drive"` to `remote_flags_parse_to_their_commands`, add `--add-to-list` parse/trim/refusal cases
  beside `open_list_takes_one_non_blank_name`, add it to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, add `--add-to-list <name>` to
  `help_text_names_every_flag_and_variable`, and add the error-text test. `src/repo_hygiene.rs`:
  add `"--add-to-list"` to the README flag array. `src/ui/tests/add_to_list_tests.rs`: a remote
  command appends the selected row's id to the named list (case-insensitively), a duplicate id
  appends a second copy, the Playlists sentinel row's count follows, a signed-in mirrored list
  schedules the one `add_playlist_tracks` request while a signed-out append schedules none, and an
  unknown name, another view, or no selection is a no-op with the panel closed and no list
  changed.
- Docs. `README.md`'s remote flag list gains `--add-to-list <name>`; `docs/usage.md`'s
  remote-control list gains it and its `Add to list`/`ADD TO LIST` prose says the remote flag
  appends without opening the panel; `docs/invariants.md`'s Saved playlists guarantee gains a
  bullet for `add_selected_to_list` (shared append core, case-insensitive lookup by stored saved
  name, unknown-name no-op, panel and view untouched, mirrored append) with its **Pinned by** test
  names, and the `open_add_to_list` bullet notes the shared helper.

**Acceptance criteria.**

- With a player showing `Songs`, `All Songs`, or `Recently Played` and a row selected,
  `nostalgia --add-to-list "Morning Drive"` exits 0 and that saved list gains the selected row's
  `Song::id` as its last id, its earlier ids keep their order, and every other saved list is
  unchanged; `--add-to-list "morning drive"` matches the same list. A duplicate id appends another
  copy, and a showing Playlists sentinel row for that list shows the new count without a refetch.
- With a signed-in player and a recorded Apple Music id for the list, the command also sends one
  `add_playlist_tracks` request for that id and song; signed out or unmirrored, it sends none. A
  failed request logs and leaves the local append in place.
- With an unknown saved-list name, no selected row, or another view showing, the command exits 0
  and changes no saved list, panel, view, selection, or setting; the `ADD TO LIST` panel stays
  closed and no Apple Music request is sent.
- `nostalgia --add-to-list` and a whitespace-only or control-character name print the two-line
  usage error naming `--add-to-list` and exit 2; `nostalgia --add-to-list Rock extra` reports
  `extra` as an unexpected argument after `--add-to-list` and exits 2; the listener refuses a bare
  `add-to-list` and an `add-to-list` with a control character, and accepts `add-to-list Morning
  Drive`.
- `nostalgia --help` lists `--add-to-list <name>`, `README.md` and `docs/usage.md` name it, and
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
