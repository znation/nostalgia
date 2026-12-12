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

### Drive the Playlists context menu's `Delete list` row from the command line with `--delete-list` (planned 2026-12-11 by the plan role)

**Goal.** The Playlists context menu's `Delete list` row has no remote command while its
neighbours `Move list up` and `Move list down` have `--move-list-up` and `--move-list-down`. Add
`--delete-list` (wire name `delete-list`) that publishes the existing
`Message::DeleteSelectedSavedList`, so a script removes the selected saved list exactly as the menu
row: on the Playlists view, when the selected row is a saved list's sentinel and a saved list still
carries that row's name, it removes that saved list and its sentinel row, drops its recorded remote
id, cancels a pending resolution of its ids, and persists the shortened `user_playlist=` lines.
It schedules no fetch, Apple Music request, playback, panel, or view change. It is a no-op, without
an error, with no selection, on a library playlist row, while another view is showing, and on a
stale sentinel whose saved list is gone. No new message, key binding, setting, or persisted field
is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::DeleteList` beside `Command::MoveListDown`, documented like
  its neighbours as running the context menu's `Delete list`; add the `line()` arm
  `"delete-list"`, the `message()` arm `Message::DeleteSelectedSavedList`, and the `parse_line()`
  arm `"delete-list" => Command::DeleteList`. Add it to the no-argument command list in
  `parse_line`'s doc comment. The command takes no argument, so the existing extra-argument path is
  what refuses a trailing word.
- `src/cli.rs`: add `"--delete-list" => CliAction::Remote(Command::DeleteList)` beside
  `--move-list-down`, and add the flag to `HELP_TEXT`'s remote-control block. The shared
  `extra_or` path refuses a trailing word with a usage error and exit status 2, like
  `--move-list-down`.
- Tests. `src/ipc/tests.rs`: add `Command::DeleteList` to
  `every_command_parses_back_from_its_wire_line`; add its mapping assertion to
  `each_command_maps_to_its_player_message`; add `"delete-list now"` to
  `an_unknown_or_malformed_line_is_refused`; add `refusal("ok delete-list\n", &
  Command::DeleteList)` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs`: add the flag to
  `remote_flags_parse_to_their_commands`, and
  `help_text_names_every_flag_and_variable` (which reads `HELP_TEXT`); add an `ExtraArgument` case
  for `--delete-list now` to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/repo_hygiene.rs`: add `"--delete-list"` to `the_readme_documents_the_cli_flags`'s flag
  list, and add the flag to `README.md`'s usage paragraph's flag run, so the hygiene test finds it
  there.
- Docs. `docs/usage.md`: add the flag to both remote flag lists (the `nostalgia --...` run and
  the no-argument list), and extend the sentence that describes `move-list-up`/`move-list-down`
  with one for `delete-list`: it removes the selected saved list and its Playlists row exactly like
  the context menu's `Delete list`, one-shot and local, persisting the shortened `user_playlist=`
  lines and dropping the deleted list's recorded remote id, touching no Apple Music playlist, and
  a no-op off the Playlists view, on a library playlist row, with no selection, and on a stale
  sentinel. `docs/invariants.md` `## Command line`'s remote-control guarantee records the
  no-argument command and its `Message::DeleteSelectedSavedList` mapping; `## Browse row context
  menu` names the remote `delete-list` command as another publisher of that message; and
  `## Saved playlists`' delete sentence names the remote route beside the panel and context menu.

**Files touched.** `src/ipc/protocol.rs`, `src/cli.rs`, `src/ipc/tests.rs`, `src/repo_hygiene.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- In a running player showing Playlists with a saved list's sentinel row selected,
  `nostalgia --delete-list` exits 0 and removes that saved list and its Playlists row; after a
  reopen the settings file no longer holds that list's `user_playlist=` line, and the view stays
  Playlists with playback unchanged. With a signed-in mirrored list, no Apple Music request is
  made and the remote copy is left untouched.
- Deleting a saved list whose ids are still resolving leaves the hidden songs buffer empty; the
  late reply is dropped and does not switch the view back to Songs.
- `nostalgia --delete-list` on another view, with no selection, on a library playlist row, and on
  a sentinel whose saved list is gone exits 0 and leaves the saved lists, the Playlists rows, the
  settings file, and the recorded remote ids unchanged.
- `nostalgia --delete-list now` prints the usage error naming `--delete-list` and the extra word
  and exits 2; `nostalgia --help` lists the flag; `README.md` names it; and the wire word
  `delete-list extra` is refused by the listener rather than acted on.
- `make check` passes.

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
