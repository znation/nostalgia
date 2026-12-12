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

### Rename the applied saved equalizer preset from the command line with `--rename-preset <name>` (planned 2026-12-11 by the plan role)

**Goal.** The equalizer pick list's `Rename preset…` row opens a naming panel that renames the
saved custom it last applied, but no remote command reaches that action: `--save-preset` only
toggles the naming panel and `--eq-preset` only applies a curve. Add `--rename-preset <name>`
(wire `rename-preset <name>`) that renames the currently applied saved custom to the trimmed
argument exactly as the `RENAME PRESET` panel's `Save` does — in place, keeping its stored
position, preamp, and band gains — without opening or touching any panel. A running player with
no applied custom, a stale applied name, a new name that is a built-in's, a name another saved
custom already uses, or a name containing `:` changes nothing and exits 0; the CLI and listener
refuse a missing, blank, or control-character name as their other named commands do. The playing
curve, the `Custom` label, AUTO, `eq_preset=`, the live sliders, and every panel field are
untouched; the shared persist sweep writes the renamed `eq_custom_preset=` list. No new setting,
key binding, or persisted field is added.

**Approach.**

- `src/ui/handlers/save_preset.rs`: factor the rename core out of `rename_preset_submitted` into a
  private `rename_saved_preset(player, target: &str, new_name: &str) -> Result<(), RenameRefusal>`
  with a private `RenameRefusal { BuiltIn, Taken }`. It assumes `target` names a stored custom
  and `new_name` has already passed `naming::checked_name`; it refuses a built-in name, then a
  name that case-insensitively matches a *different* saved custom, then changes the target
  entry's name in place (keeping its preamp, bands, and position) and updates
  `applied_custom_preset` when it named the target. `rename_preset_submitted` keeps its existing
  panel/target/stale-target checks and note mapping, and calls the helper after
  `naming::checked_name_or_note`, mapping `BuiltIn`/`Taken` to the existing notes and `Ok` to the
  panel close, so the existing `rename_preset_tests.rs` behavior is unchanged. Add
  `pub(in crate::ui) fn rename_applied_preset(player: &mut WinampPlayer, name: &str) ->
  Task<Message>`: return `Task::none()` unless `naming::checked_name(name)` accepts the name,
  `applied_custom_preset` names a preset still in `custom_eq_presets` exactly, and
  `rename_saved_preset` succeeds; ignore every refusal. It never reads or writes `save_preset_open`,
  `save_preset_name`, `save_preset_note`, or `rename_preset_target`, so it works with any panel
  open or closed.
- `src/ui/message.rs`: add `RenameAppliedPreset(String)` beside `RenamePresetSubmitted`,
  documented as the remote-only rename of the currently applied saved custom that validates like
  the rename panel, leaves every panel's state alone, and schedules no work.
- `src/ui/mod.rs`: dispatch `Message::RenameAppliedPreset(name)` to
  `handlers::save_preset::rename_applied_preset(player, &name)` beside the
  `Message::RenamePresetSubmitted` arm.
- `src/ipc/protocol/mod.rs`: add `Command::RenamePreset(String)` beside `EqPreset`. In
  `src/ipc/protocol/line.rs`, `line()` renders `rename-preset {name}`; in
  `src/ipc/protocol/dispatch.rs`, `message()` returns `Message::RenameAppliedPreset(name.clone())`;
  and in `src/ipc/protocol/parse.rs`, `parse_line` routes it through
  `remainder_argument(trimmed, "rename-preset", "preset name",
  Command::RenamePreset)` before the one-word grammar. Name `rename-preset` in the whole-remainder
  and error doc lists, and note the missing-name and control-character refusals.
- `src/cli.rs`: add `CliAction::RenamePresetArgument(Option<String>)` beside `EqPresetArgument`, a
  `--rename-preset` arm beside `--eq-preset` returning `rename_preset_action`, a
  `rename_preset_action` modelled on `eq_preset_action` (trim; refuse an empty or
  control-character value; `extra_or`), and a `rename_preset_argument_text` in the same two-line
  shape as `eq_preset_argument_text` ("--rename-preset needs a preset name" /
  "--rename-preset takes one non-blank preset name with no control characters, not {value:?}").
  Add `--rename-preset <name>` beside `--eq-preset <name>` in `HELP_TEXT`'s remote block.
- `src/main.rs`: print `cli::rename_preset_argument_text(&value)` for the new `CliAction` variant
  and exit 2, as the `EqPresetArgument` arm does.
- Tests. `src/ipc/tests.rs`: add `Command::RenamePreset("Fuzz Supreme".to_string())` to
  `every_command_parses_back_from_its_wire_line`, its mapping to `Message::RenameAppliedPreset` in
  `each_command_maps_to_its_player_message`, and a remainder test mirroring
  `an_eq_preset_line_without_a_name_is_refused`: bare and whitespace-only `rename-preset` refuse
  `rename-preset needs a preset name`, a name with a control character refuses, and
  `"  rename-preset  Fuzz Supreme \n"` parses to that name. `src/cli.rs`: add
  `--rename-preset "Fuzz Supreme"` to `remote_flags_parse_to_their_commands`, a trim/refusal test
  beside `eq_preset_takes_one_non_blank_name`, the error text's two lines and flag/value
  spellings, and an `ExtraArgument` case for `["--rename-preset", "Fuzz Supreme", "extra"]` in
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`; the existing
  `the_parser_and_help_text_name_the_same_flags` and `the_readme_documents_the_cli_flags` cover
  the new help and README spellings. `src/ui/tests/rename_preset_tests.rs`:
  `rename_applied_preset_renames_in_place_keeping_curve_and_order` dispatches
  `Message::RenameAppliedPreset("  Fuzz Supreme  ")` with two saved customs and the first applied,
  and asserts the first entry is renamed with its preamp, bands, and stored position intact, the
  second is unchanged, the applied name follows, and no panel field changed;
  `rename_applied_preset_accepts_the_same_name_in_new_casing` renames the applied custom to a
  different casing and asserts one row remains with the new casing and the applied name follows;
  `rename_applied_preset_is_a_no_op_for_every_refused_case` dispatches a taken name, a built-in
  name, a colon name, and (with no applied custom) a plain name and asserts the saved list,
  applied name, and every panel field are unchanged. One of these also dispatches the matching
  `Command`'s `message()` through the player's update, pinning the wire-to-message route.
- Docs. `README.md` and `docs/usage.md` add `--rename-preset <name>` to their remote flag runs.
  `docs/usage.md`'s command line section describes the in-place rename of the applied saved
  custom, the unchanged stored position/curve, the followed applied name, the silent no-op for no
  applied custom, a stale name, a built-in, a taken, or a colon name, that no panel opens or
  changes, and the missing/blank/control-character usage error; its preset-panel prose notes the
  remote route beside `Rename preset…`. `docs/invariants.md` `## Save preset panel` gets a bullet
  for `rename_applied_preset` sharing `rename_saved_preset` (panel untouched, in-place rename,
  applied-name follow, silent refusals) and **Pinned by** entries for the three
  `rename_applied_preset_*` tests; `## Command line` names the remainder command, its
  `Message::RenameAppliedPreset` mapping, and the missing-name/control-character refusal.

**Files touched.** `src/ui/handlers/save_preset.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ipc/protocol/mod.rs`, `src/ipc/protocol/line.rs`, `src/ipc/protocol/dispatch.rs`,
`src/ipc/protocol/parse.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/tests/rename_preset_tests.rs`, `README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player holding saved customs `My Studio` (applied) and `Morning Drive`,
  `nostalgia --rename-preset "  Fuzz Supreme  "` exits 0; the saved list keeps its order and
  `My Studio`'s preamp and bands, `Morning Drive` is unchanged, the applied name is now
  `Fuzz Supreme`, and after a relaunch the settings file carries `Fuzz Supreme`'s
  `eq_custom_preset=` line while `Morning Drive`'s still does. The playing curve, the pick list's
  `Custom` label, AUTO, `eq_preset=`, the live sliders, and every panel field are unchanged.
- `nostalgia --rename-preset "my studio"` renames the applied custom to that new casing; with a
  built-in applied and no saved custom applied, with an applied name no longer in the saved list,
  and with a new name that is `Rock`, `Morning Drive`, or contains `:`, the command exits 0 and
  leaves the saved list, the applied name, the settings file, and every panel exactly as they
  were.
- With the `RENAME PRESET` panel open on a typed name and note, `nostalgia --rename-preset
  "Fuzz Supreme"` renames the applied custom while `save_preset_open`, `save_preset_name`,
  `save_preset_note`, and `rename_preset_target` stay exactly as they were; the next panel render
  shows the renamed saved list without opening or closing anything.
- `nostalgia --rename-preset`, a whitespace-only name, and a name containing a control character
  print the two-line usage error naming `--rename-preset` and exit 2; `nostalgia --rename-preset
  Fuzz extra` reports `extra` as an unexpected argument after `--rename-preset` and exits 2; the
  listener refuses a bare `rename-preset` and a control-character name, and accepts `rename-preset
  Fuzz Supreme`.
- `nostalgia --help` lists `--rename-preset <name>`, `README.md` and `docs/usage.md` name it, and
  `make check` passes.

**Size.** One shared rename core and one remote handler, one message and dispatch arm, one
command variant and three match arms, one CLI variant, parser, error text and help line, three
handler tests plus the ipc and CLI test additions, and doc prose — a few dozen lines plus tests.

### Sort the showing browse list from the command line with `--sort` and `--sort-desc` (planned 2026-12-11 by the plan role)

**Goal.** The Sort panel's rows are the only way to reorder a browse list by a chosen field and
direction: `--sort-menu` opens the panel, but no remote command picks a row. Add `--sort
<field>` (wire `sort <field>`) and `--sort-desc <field>` (wire `sort-desc <field>`), where
`<field>` is one of `name`, `artist`, `album`, `track`, `length`, and `year`. Each reorders the
showing browse list exactly as the panel's row for that field and direction does — one-shot, that
list's epoch bumped, its selection cleared, its cached titles and labels reordered with the rows,
and every other list, the view, the search state, and playback unchanged — but without opening
or closing the panel, and it leaves a closed panel closed. `name` is the panel's `Title` row on
song and album lists and its `Name` row on the artist, playlist, genre, year, and composer
lists. A field the showing level does not offer (`year` on Artists, `album` on an album list) is
a silent no-op that exits 0. The CLI and listener refuse a missing or unknown field and an extra
argument. No setting, key binding, persisted field, or panel flag is added or changed.

**Approach.**

- `src/ipc/protocol.rs`: beside `ViewName`, add the wire field vocabulary `pub enum SortField {
  Name, Artist, Album, TrackNumber, Length, Year }` with docs on the enum, its variants, `pub
  const ALL: [Self; 6]`, `#[must_use] pub fn key(self) -> &'static str` (`name`, `artist`,
  `album`, `track`, `length`, `year`), and `#[must_use] pub fn from_key(key: &str) ->
  Option<Self>`, mirroring `ViewName`'s shape (the crate denies `missing_docs`). Add
  `Command::Sort(SortField)` and `Command::SortDescending(SortField)` after `SortMenu`, documented
  as the panel's ascending/descending row for that field without touching the panel flag.
  `line()` renders `sort <key>`/`sort-desc <key>`; `message()` maps the wire field to the UI
  field and returns `Message::SortFieldRemote(field, SortOrder::Ascending)` for `Sort` and
  `(field, SortOrder::Descending)` for `SortDescending` (below), importing the UI vocabulary
  from `crate::ui` under `BrowseSortField`/`BrowseSortOrder` aliases so the wire enum keeps the
  `SortField` name. `parse_line` gets two
  separate match arms, `"sort" => …` and `"sort-desc" => …`, because
  `cli::inventory::wire_commands_in` only reads a line-leading `"name" =>` arm; each reads the
  next whitespace token through a shared helper and refuses a missing or unknown field with a
  one-line reason naming the six accepted words, while the existing trailing-token check refuses
  an extra.
- `src/ipc/mod.rs`: re-export `SortField` in the `pub use protocol::{…}` line, because
  `Command` carries it and is itself publicly re-exported.
- `src/ui/message.rs`: add `SortFieldRemote(SortField, SortOrder)` beside `SortFieldSelected`,
  documented as the remote-only reorder that never reads or writes `sort_menu_open`.
- `src/ui/mod.rs`: re-export `message::{SortField, SortOrder}` for the protocol mapping and
  dispatch `Message::SortFieldRemote(field, order)` to
  `handlers::browse::ordering::sort_field_browse(player, field, order)` — the same function the
  panel row uses, so the two routes cannot drift; extend that function's doc to name both
  callers.
- `src/cli.rs`: import `SortField` from `crate::ipc`; add the arms `"--sort" => return
  sort_action(&first, args, Command::Sort)` and `"--sort-desc" => return sort_action(&first,
  args, Command::SortDescending)`; write `sort_action` like `level_action`, reading one value,
  mapping it through `SortField::from_key`, and otherwise returning
  `CliAction::SortArgument { flag: … , value: … }`; add that variant and
  `sort_argument_text(&flag, &value)` in `view_argument_text`'s two-line `error_text` shape,
  naming the flag, the accepted field words, and the typed value; list both flags in
  `HELP_TEXT` after the `--view` line.
- `src/main.rs`: print `sort_argument_text` for `CliAction::SortArgument { flag, value }` and
  exit 2, beside the `ViewArgument` arm.
- Tests: `src/ipc/tests.rs` adds both commands to
  `every_command_parses_back_from_its_wire_line`, a
  `sort_fields_round_trip_and_refuse_unknown_words` test over every `SortField::ALL` in both
  directions plus `sort`, `sort tempo`, `sort-desc tempo`, and `sort artist desc`, and the
  `message()` matches in the message test. `src/cli.rs` tests add
  `sort_flags_carry_the_field_and_direction` (every field on both flags, plus missing, unknown,
  and extra-argument cases) and a `sort_argument_text` wording test; the existing help-text and
  README inventory tests cover the documentation once `HELP_TEXT` and the README list the flags.
  A new `src/ui/tests/remote_sort_tests.rs` (registered in `src/ui/tests/mod.rs`) adds
  `remote_sort_reorders_the_showing_list_and_leaves_the_panel_alone` (seed the Songs list, open
  the Sort panel, dispatch `Command::SortDescending(SortField::Artist).message()`, assert the row
  order, cleared selection, bumped epoch, and still-open panel; then close the panel and assert
  a second dispatch leaves it closed) and
  `remote_sort_field_the_level_does_not_offer_is_a_noop` (Artists with `SortField::Year` leaves
  rows and epoch unchanged).
- Docs: `README.md`'s Usage flag list; `docs/usage.md`'s remote-control section (both flags,
  the field words and the panel rows they stand for, level gating, the untouched panel, the
  exit-2 rules, and the wire spellings); `docs/invariants.md`'s `## Browse row order` (the
  remote route through `sort_field_browse` and the two new test names) and `## Command line`
  (the sort commands beside the `sort-menu` paragraph).

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/mod.rs`, `src/ipc/tests.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/browse/ordering.rs` (doc only),
`src/ui/tests/mod.rs`, `src/ui/tests/remote_sort_tests.rs`, `src/cli.rs`, `src/main.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a player showing the Songs list in library order (`mid` by `alpha`, `short` by `Mike`,
  `long` by `Zulu`), `nostalgia --sort artist` exits 0 and the list reads `mid`, `short`, `long`
  — the order the panel's `Artist: Asc` row produces — with the selection cleared, that list's
  epoch bumped, and the other lists, view, search state, and playback unchanged;
  `nostalgia --sort-desc artist` reads `long`, `short`, `mid`.
- On an album list, `--sort year` orders albums by release year with unknown-year albums last;
  the same command on the Artists view, which offers only `name`, exits 0 and leaves its rows and
  epoch unchanged.
- `--sort name` and `--sort-desc name` reorder the list while the Sort panel is open and leave
  that panel open; dispatched with the panel closed they leave it closed.
- `nostalgia --sort`, `nostalgia --sort tempo`, and `nostalgia --sort-desc tempo` each print the
  two-line usage error naming that flag and the six accepted field words and exit 2 before the
  socket is resolved; `nostalgia --sort artist extra` reports `extra` as an unexpected argument
  after `--sort` and exits 2.
- A running player applies the wire lines `sort artist` and `sort-desc artist` to the showing list
  and accepts them as `ok sort artist` / `ok sort-desc artist`; `sort`, `sort tempo`, and
  `sort artist desc` are refused with an error naming the accepted words and change nothing;
  `nostalgia --sort artist` sends exactly `sort artist`.
- `nostalgia --help` lists `--sort <name|artist|album|track|length|year>` and the matching
  `--sort-desc <…>` line; `README.md` and `docs/usage.md` name both; `docs/invariants.md`
  records the remote route; `make check` passes.

**Size.** One protocol field enum plus two command variants with their line, message, and parse
arms, one CLI argument action and exit arm, one remote message variant, additions to the ipc,
cli, and UI test modules, and doc prose — a few hundred lines including tests.

## Done

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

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
