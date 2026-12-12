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

### Apply a named equalizer preset from the command line with `--eq-preset <name>` (planned 2026-12-11 by the plan role)

**Goal.** The equalizer pick list applies the 19 built-in curves and the player's saved custom
curves, but no remote command reaches that action: `--save-preset` only opens the naming panel and
`--eq-processing`/`--eq-auto` flip flags. Add `--eq-preset <name>` (wire name `eq-preset`) that
applies the preset whose name matches the trimmed argument case-insensitively, so a script can
set a known curve before playback. A built-in name applies that built-in exactly as the pick list
does and records it as the selected preset; a saved custom name applies that custom's preamp and
bands and leaves the pick-list label reading `Custom`; a name matching neither changes nothing.
Saving, renaming, and deleting presets stay where they are, and no setting, panel, or key binding
is added.

**Approach.**

- `src/equalizer.rs`: add `pub fn preset_by_name(name: &str) -> Option<Preset>`, trimming the
  argument, rejecting a blank one, and finding a `PRESETS` entry whose name equals it
  case-insensitively. Reimplement `preset_for_genre` as a call to it so the matching rule has one
  home, and keep the genre doc describing AUTO.
- `src/ui/message.rs`: add `ApplyNamedEqPreset(String)` beside `EqPresetSelected`, documented as a
  remote-only request to apply a preset by name through the pick list's own path.
- `src/ui/mod.rs`: route that message to `handlers::mixer::apply_named_preset(player, &name)`.
- `src/ui/handlers/mixer.rs`: add `pub(in crate::ui) fn apply_named_preset(player, name: &str)
  -> Task<Message>`. A built-in match calls `eq_preset_selected(player,
  PresetChoice::BuiltIn(preset))`; otherwise it finds the first entry of
  `player.custom_eq_presets` whose name equals the trimmed argument case-insensitively, clones it,
  and calls `eq_preset_selected` with `PresetChoice::Custom`. No match returns `Task::none()`.
  Saved custom names cannot collide with built-ins (the save and rename paths refuse those
  names), so the order cannot pick the wrong curve.
- `src/ipc/protocol.rs`: add `Command::EqPreset(String)` after `EqAuto`; its `line()` renders
  `eq-preset <name>`, its `message()` returns `Message::ApplyNamedEqPreset(name.clone())`, and
  `parse_line` adds it to the whole-remainder commands through `remainder_argument(trimmed,
  "eq-preset", "preset name", Command::EqPreset)`. Extend the `Command` enum, `parse_line`, and
  its error doc comments so `eq-preset` is named with the other whole-remainder commands and its
  missing-name/control-character refusal.
- `src/cli.rs`: add `CliAction::EqPresetArgument(Option<String>)`, a `--eq-preset` arm beside
  `--eq-auto`, and `eq_preset_action` modelled on `open_list_action` (non-blank, trims, refuses
  control characters, then `extra_or`). Add `eq_preset_argument_text` with the same two-line shape
  as `open_list_argument_text`, naming the flag, and a `--eq-preset <name>` line to `HELP_TEXT`'s
  remote block.
- `src/main.rs`: print `cli::eq_preset_argument_text(&value)` for the new `CliAction` variant and
  exit 2, as the `OpenListArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::EqPreset("Full Bass & Treble".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its mapping assertion to
  `each_command_maps_to_its_player_message`, and a remainder-parsing test mirroring the
  `open-list` one: `eq-preset` alone and whitespace-only refuse a missing preset name, a name with
  a control character refuses, and `"  eq-preset  Full Bass & Treble \n"` parses to that name.
  `src/cli.rs`: add `--eq-preset "Full Bass & Treble"` to `remote_flags_parse_to_their_commands`,
  a missing/blank/control-character case beside the `--open-list` argument tests, the help needle
  to `help_text_names_every_flag_and_variable`, and an `ExtraArgument` case for
  `["--eq-preset", "Rock", "extra"]`. `src/repo_hygiene.rs`: add `"--eq-preset"` to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/named_preset_tests.rs` (new
  module, registered in `src/ui/tests/mod.rs`): with `player_with_recording`, dispatch
  `Message::ApplyNamedEqPreset("  rOcK  ")`, assert the shared state holds Rock's preamp and
  bands with `eq_preset()` naming Rock, `applied_custom_preset` is `None`, and one equalizer
  snapshot reaches the recording backend; push a `CustomPreset::from_curve("My Studio", 3.0,
  [...] )` into `player.custom_eq_presets`, dispatch `"my studio"`, and assert its clamped curve,
  `eq_preset() == None`, and `applied_custom_preset == Some("My Studio")`; finally dispatch an
  unknown non-blank name and assert the curve, `eq_preset()`, `applied_custom_preset`, and the
  recorded backend calls are unchanged.
- Docs. `README.md` and `docs/usage.md` add `--eq-preset <name>` to their remote-control flag
  runs (the usage remote list and its no-argument list excludes it because it takes a value), and
  `docs/usage.md`'s command line section describes the trim/case-insensitive built-in or saved
  custom match, the `Custom` label for a saved custom, the unchanged curve for an unknown name,
  and that a built-in selection persists like a pick-list pick while a custom selection persists
  only through the saved curve. `docs/invariants.md` `## Command line` names the new command and
  mapping beside `eq-processing`/`eq-auto`, and its error paragraph names the missing-name and
  control-character refusal.

**Files touched.** `src/equalizer.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/mixer.rs`, `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/named_preset_tests.rs`, `src/ui/tests/mod.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player, `nostalgia --eq-preset "Full Bass & Treble"` exits 0 and the player's
  equalizer holds that built-in's preamp and ten band gains, its pick list names the preset, and
  a later settings write records it, so a relaunch restores the same curve and name; `--eq-preset
  rock` and `--eq-preset "  ROCK  "` select the `Rock` curve the same way.
- With a saved custom preset named `My Studio` in the player, `nostalgia --eq-preset "my studio"`
  exits 0, applies that custom's preamp and bands, leaves the pick-list label reading `Custom`,
  and offers the rename row as a custom pick does; the saved curve survives a relaunch through
  the existing preamp and band settings.
- `nostalgia --eq-preset "No Such Preset"` exits 0 and changes no curve, preset selection, saved
  preset, or setting. `nostalgia --eq-preset`, a whitespace-only name, and a name containing a
  control character print the two-line usage error naming `--eq-preset` and exit 2;
  `nostalgia --eq-preset Rock extra` reports `extra` as an unexpected argument after `--eq-preset`
  and exits 2; the listener refuses a wire `eq-preset` with no preset name.
- `nostalgia --help` lists `--eq-preset <name>`, `README.md` and `docs/usage.md` name it, and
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
