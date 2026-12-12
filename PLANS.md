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

### Set the equalizer preamp and one band from the command line with `--eq-preamp <db>` and `--eq-band <band> <db>` (planned 2026-12-12 by the plan role)

**Goal.** The equalizer's preamp and ten band sliders are local-only: `--eq-preset` applies a whole
curve, but no remote command moves one gain. Add `--eq-preamp <db>` (wire `eq-preamp <db>`) and
`--eq-band <band> <db>` (wire `eq-band <band> <db>`), where `<db>` is a whole number of decibels
from `GAIN_MIN_DB` to `GAIN_MAX_DB` (-12 to 12) and `<band>` is a band number from 1 to 10, left to
right (`1` is the `60HZ` slider and `10` the `16KHZ` slider, per `BAND_FREQUENCIES`). Each sets
exactly that gain through the same clamped state setter and backend forward as the local slider,
clears the pick list's selected preset (the `eq_preset` selection) as a hand-moved slider does,
and leaves the other gains, `applied_custom_preset`, the equalizer's ON/AUTO flags, the panel's
shown/hidden state, and the saved preset table alone. Unlike a drag it shows no `Preamp:`/`EQ:`
LCD readout and sets no `mixer_drag`; unlike `--eq-preset` it never changes a preset name or saved
custom. Out-of-range or non-whole values are refused by both the CLI (exit 2) and the listener
(one-line refusal); an out-of-range band is a refusal, not a silent no-op.

**Approach.**

- `src/ipc/protocol/mod.rs`: add `Command::EqPreamp(i8)` and `Command::EqBand(usize, i8)` beside
  `EqAuto`/`EqPreset`. `EqBand`'s `usize` is the zero-based slider index (the form
  `AppState::set_eq_band` takes), and its doc says so while the wire spelling is one-based. Both
  docs name the clamped setter, the cleared `eq_preset`, the untouched `applied_custom_preset`,
  flags, panel, and preset table, and the absent drag readout. Extend the enum-level paragraph
  that lists the equalizer commands to name both.
- `src/ipc/protocol/line.rs`: render `eq-preamp {gain}` and `eq-band {band + 1} {gain}`, so the
  wire band number is always one-based.
- `src/ipc/protocol/parse.rs`: import `BAND_COUNT`, `GAIN_MAX_DB`, and `GAIN_MIN_DB` from
  `crate::equalizer`; add one-word match arms `"eq-preamp"` and `"eq-band"`. `eq-preamp` reads
  one signed whole number in the gain range; `eq-band` reads a one-based band number in
  `1..=BAND_COUNT`, then a signed whole gain in range, storing the zero-based index. Refuse a
  missing value with `"eq-preamp needs a gain in whole decibels from -12 to 12"` /
  `"eq-band needs a band number from 1 to 10 and a gain from -12 to 12"`, and an unusable one
  with `"eq-preamp gain {value:?} is not a whole number from -12 to 12"`,
  `"eq-band band {value:?} is not a whole number from 1 to 10"`, or
  `"eq-band gain {value:?} is not a whole number from -12 to 12"`; the existing trailing-token
  check refuses an extra argument. Extend the grammar and error doc lists.
- `src/ipc/protocol/dispatch.rs`: map `EqPreamp(db)` to
  `Message::EqPreampRemote(f32::from(*db))` and `EqBand(band, db)` to
  `Message::EqBandRemote(*band, f32::from(*db))`.
- `src/ui/message.rs`: add `EqPreampRemote(f32)` and `EqBandRemote(usize, f32)` beside
  `EqPreampChange`/`EqBandChange`, documented as the remote-only writes that set no `mixer_drag`
  and start no flash.
- `src/ui/mod.rs`: dispatch both remote messages to the new handlers beside the `EqPreampChange`
  and `EqBandChange` arms.
- `src/ui/handlers/mixer.rs`: add `eq_preamp_remote(player, gain)` and
  `eq_band_remote(player, band, gain)` that call `mutate_equalizer` with
  `AppState::set_eq_preamp` and `AppState::set_eq_band` respectively, without setting
  `mixer_drag` or calling `flash`. Their docs name the local slider paths they mirror and the
  remote-only differences.
- `src/state.rs`: extend the caller docs on `set_eq_preamp` and `set_eq_band` to include the
  remote handlers alongside the drag, wheel, settings restore, and preset paths.
- `src/cli.rs`: import `BAND_COUNT`, `GAIN_MAX_DB`, and `GAIN_MIN_DB` from `crate::equalizer`; add
  `CliAction::EqPreampArgument(Option<String>)` and `CliAction::EqBandArgument(Option<String>)`
  beside `VolumeArgument`/`BalanceArgument`, with docs in the same shape. Add `--eq-preamp` and
  `--eq-band` arms beside `--eq-preset`, `eq_preamp_action`, `eq_band_action`, and
  `eq_preamp_argument_text`/`eq_band_argument_text`. `eq_preamp_action` reads one signed whole
  number in range; `eq_band_action` reads a one-based band number in `1..=BAND_COUNT` then a
  signed whole gain in range, and both use `extra_or` after their values. Error text: the
  preamp's `"--eq-preamp needs a whole number of decibels from -12 to 12"` / `"--eq-preamp takes
  a whole number of decibels from -12 to 12, not {value:?}"`; the band's `"--eq-band needs a band
  number from 1 to 10 and a whole number of decibels from -12 to 12"` / `"--eq-band takes a band
  number from 1 to 10 and a whole number of decibels from -12 to 12, not {value:?}"`. Add
  `--eq-preamp <-12..12>` and `--eq-band <1-10> <db>` to `HELP_TEXT` beside the equalizer flags.
- `src/main.rs`: print each new argument text and exit 2, beside the `VolumeArgument` and
  `BalanceArgument` arms.
- Tests. `src/ipc/tests.rs`: add `Command::EqPreamp(-12)`, `EqPreamp(0)`, `EqPreamp(12)`,
  `EqBand(0, -12)`, `EqBand(3, -4)`, and `EqBand(9, 12)` to
  `every_command_parses_back_from_its_wire_line`; add both mappings to
  `each_command_maps_to_its_player_message`; add a test that pins
  `Command::EqBand(3, -4).line() == "eq-band 4 -4"` and a test that accepts the in-range wire
  spellings while refusing a bare name, out-of-range values, non-numbers, and a trailing token
  with the reasons above. `src/cli.rs`: add both flags to the accepted-value test and an
  invalid/extra-argument test, plus each two-line error text's flag and range wording; the
  existing help-text, wire-inventory, and README inventory tests cover the documentation once
  `HELP_TEXT` and the README list the flags. `src/ui/tests/mixer_tests.rs`: add
  `remote_eq_preamp_sets_and_forwards_the_curve_without_a_drag` and
  `remote_eq_band_sets_only_that_band_and_forwards_the_curve_without_a_drag`, both starting from
  a selected built-in preset on `player_with_recording`, dispatching the matching `Command`'s
  `message()`, and asserting the one gain, the unchanged other gains and `applied_custom_preset`,
  the cleared `eq_preset`, unchanged `mixer_drag` and flash state, and one recorded
  `AudioCall::SetEqualizer` carrying the new curve.
- Docs. `README.md`'s Usage flag list and `docs/usage.md`'s remote-control flag run and prose add
  both commands: the one-based band numbering and `60HZ`..`16KHZ` mapping, the clamped whole-dB
  range, the same setter and backend forward as the sliders, the cleared pick-list selection,
  the untouched other gains, flags, panel visibility, and applied custom, the absent drag/readout,
  and the exit-2/refusal rules. `docs/invariants.md` `## Command line` gets a paragraph for both
  commands and **Pinned by** entries for the new tests.

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/line.rs`,
`src/ipc/protocol/parse.rs`, `src/ipc/protocol/dispatch.rs`, `src/ipc/tests.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/mixer.rs`,
`src/ui/tests/mixer_tests.rs`, `src/state.rs`, `src/cli.rs`, `src/main.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the flat default curve, no drag readout, and `mixer_drag` and `mixer_flash` unset,
  `nostalgia --eq-preamp -3` exits 0; the shared state's preamp reads -3 dB, every band stays 0,
  `eq_preset()` is `None`, the panel's shown/hidden state and ON/AUTO flags are unchanged,
  `mixer_drag` and `mixer_flash` are still unset, and the injected audio backend records one new
  equalizer curve whose preamp is -3 dB and whose bands are all 0.
- With a built-in preset selected, `nostalgia --eq-preamp 5` replaces only the preamp (the ten
  band gains keep the preset's values), clears the pick list's selection and leaves
  `applied_custom_preset`, ON/AUTO, and panel visibility alone; after the settings write and a
  relaunch, the restored curve shows the same preamp and band gains.
- `nostalgia --eq-band 4 -6` sets only band 4 (the `600HZ` slider, zero-based index 3) to -6 dB,
  leaves the preamp and the other nine bands as they were, clears the pick list's selection,
  leaves `applied_custom_preset`, ON/AUTO, panel visibility, `mixer_drag`, and `mixer_flash`
  alone, and records one new equalizer curve with only that band changed. `--eq-band 1 -12` and
  `--eq-band 10 12` are accepted at the range ends.
- `nostalgia --eq-preamp`, `--eq-preamp 13`, `--eq-preamp -13`, `--eq-preamp loud`, and
  `--eq-preamp 3 extra` each print the two-line error naming `--eq-preamp` and exit 2 without
  contacting the player; `nostalgia --eq-band`, `--eq-band 4`, `--eq-band 0 3`, `--eq-band 11 3`,
  `--eq-band 4 13`, `--eq-band 4 -13`, `--eq-band 4 loud`, and `--eq-band 4 3 extra` each print
  the two-line error naming `--eq-band` and exit 2 without contacting the player.
- A running player accepts `eq-preamp -12`, `eq-preamp 0`, `eq-preamp 12`, `eq-band 1 -12`,
  `eq-band 4 3`, and `eq-band 10 12`, applies them as above, and each parses back from the
  command's own line; it refuses `eq-preamp` bare, `eq-preamp 13`, `eq-preamp loud`, `eq-band`
  bare, `eq-band 4`, `eq-band 0 3`, `eq-band 11 3`, `eq-band 4 13`, `eq-band 4 loud`, and
  `eq-band 4 3 extra` with one-line reasons, and an accepted band command's canonical line is
  one-based.
- `nostalgia --help` lists `--eq-preamp <-12..12>` and `--eq-band <1-10> <db>`; `README.md` and
  `docs/usage.md` name both and describe the numbering, range, cleared selection, untouched
  flags/panel/applied custom, and refusal behavior; `docs/invariants.md` `## Command line` names
  both commands and pins the new tests; `make check` passes.

**Size.** Two command variants with wire/parse/dispatch arms, two messages and handlers, two CLI
variants with parsers and error texts, two help/README/usage entries, three handler tests plus
the ipc and CLI test additions, and a `## Command line` paragraph — a few dozen lines plus tests.

### Set every equalizer band to one gain from the command line with `--eq-bands <db>` (planned 2026-12-12 by the plan role)

**Goal.** A press on the equalizer's dB scale labels is the only way to set all ten band sliders
to one gain at once; the remote control toggles processing and AUTO, applies a named preset, and
(once the pending `--eq-preamp`/`--eq-band` plan lands) sets one gain, but nothing sets every band
together. Add `--eq-bands <db>` (wire `eq-bands <db>`), where `<db>` is a whole number of decibels
from `GAIN_MIN_DB` (-12) through `GAIN_MAX_DB` (+12). It stores that gain in all ten bands exactly
as the `+12 DB`, `0 DB`, and `-12 DB` labels do — through `Message::EqBandsSetAll` and
`handlers::mixer::eq_bands_set_all` — so the preset selection clears, while the preamp, the
on/off and AUTO flags, panel visibility, playback, and every other list stay as they are, and the
new curve is forwarded to the audio backend. It opens no panel, sets no `mixer_drag`, flashes no
LCD readout, and adds no persisted setting. `--eq-bands 0` flattens the ten bands without
selecting the built-in Flat preset or touching the preamp. This is not the pending
`--eq-band <band> <db>` command (one band) or `--eq-preset` (a whole named curve including its
preamp).

**Approach.**

- `src/ipc/protocol/mod.rs`: add `Command::EqBands(i8)` beside `EqPreset`, documented as the
  whole-dB all-bands route through the dB scale label's own handler, its preset clearing, and its
  untouched preamp and flags.
- `src/ipc/protocol/line.rs`: `Self::EqBands(gain) => format!("eq-bands {gain}")`.
- `src/ipc/protocol/parse.rs`: add an `"eq-bands"` arm that reads the next whitespace token,
  parses `i8`, and refuses unless `f32::from(gain)` is within
  `equalizer::GAIN_MIN_DB..=equalizer::GAIN_MAX_DB`. A missing, malformed, fractional, or
  out-of-range value gets the existing one-line reason shape naming the -12..12 whole-dB rule,
  and the trailing-token check refuses an extra argument. Extend the function doc and `# Errors`
  list.
- `src/ipc/protocol/dispatch.rs`: `Self::EqBands(gain) => Message::EqBandsSetAll(f32::from(*gain))`,
  naming the label's own message in the doc so the two routes cannot drift.
- `src/ui/handlers/mixer.rs` and `src/state.rs`: update the `eq_bands_set_all` and
  `set_all_eq_bands` docs that call the dB scale labels the only caller, naming the remote route
  as the second caller.
- `src/cli.rs`: import `GAIN_MIN_DB`/`GAIN_MAX_DB`; add `"--eq-bands" => return
  eq_bands_action(&first, args)`; add `CliAction::EqBandsArgument(Option<String>)`, a
  `fn eq_bands_action` (parse `i8`, convert and range-check, then `extra_or`), a
  `pub fn eq_bands_argument_text`, and a `--eq-bands <db>` line to `HELP_TEXT` beside
  `--eq-preset`.
- `src/main.rs`: print `cli::eq_bands_argument_text` and exit 2 for the new variant.
- Tests: `src/ipc/tests.rs` adds `Command::EqBands(-12)`, `(0)`, `(3)`, and `(12)` to
  `every_command_parses_back_from_its_wire_line`, the `Message::EqBandsSetAll` mapping to
  `each_command_maps_to_its_player_message`, and a refusal test over `eq-bands`, `eq-bands 13`,
  `eq-bands -13`, `eq-bands 1.5`, and `eq-bands 3 4`. `src/cli.rs` adds
  `eq_bands_flag_takes_one_whole_db_value` (the accepted values and the missing, 13, -13, 1.5, and
  extra-argument refusals) and an `eq_bands_argument_text` wording test; the help-text and README
  inventory tests cover the docs once `HELP_TEXT` and the README carry the flag. A new
  `src/ui/tests/remote_eq_bands_tests.rs` (registered in `src/ui/tests/mod.rs`) drives
  `Command::EqBands(3).message()` through `update` and asserts every `eq_bands()` entry is `3.0`,
  `eq_preset` is `None`, the preamp and the `eq_enabled`/`eq_auto` flags are unchanged,
  `mixer_drag` is still `None`, and `eq_panel_visible` is unchanged; a second case dispatches
  `Command::EqBands(0)` from a preset-applied state with a `+4` preamp and asserts the bands are
  flat, the preset is cleared, and the preamp stays `4.0`.
- Docs: `README.md`'s remote flag list; `docs/usage.md`'s flag list, its equalizer paragraph
  beside `eq-preset` (what it does, the -12..=12 whole-dB range, and the untouched preamp, panel,
  and flags), and its exit-2 paragraph; `docs/invariants.md` `## Equalizer scale shortcuts` (the
  remote caller and the new test names) and `## Command line` (the `eq-bands` command).

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/line.rs`,
`src/ipc/protocol/parse.rs`, `src/ipc/protocol/dispatch.rs`, `src/ipc/tests.rs`,
`src/ui/handlers/mixer.rs` (doc), `src/state.rs` (doc), `src/cli.rs`, `src/main.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/remote_eq_bands_tests.rs`, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With a running player showing the equalizer panel, flat bands, a `+4` preamp, and no saved
  preset, `nostalgia --eq-bands 3` exits 0; every band slider reads `3.0`, the pick-list label
  reads `Custom`, the preamp still reads `+4`, the panel stays shown, playback and the other
  browse lists are unchanged, and the next settings save writes `eq_band_0=` through
  `eq_band_9=` as `3` while `eq_preamp=4` stays.
- `nostalgia --eq-bands -12` and `nostalgia --eq-bands 12` exit 0 and pin the bands at the range
  ends; `nostalgia --eq-bands 0` flattens the ten bands without selecting the Flat preset or
  changing the preamp.
- `nostalgia --eq-bands` (no value), `--eq-bands 13`, `--eq-bands -13`, `--eq-bands 1.5`, and
  `--eq-bands 3 extra` each print the two-line usage error naming `--eq-bands` and exit 2 before
  the socket is resolved.
- A running player accepts the wire line `eq-bands 3` with `ok eq-bands 3` and applies it;
  `eq-bands`, `eq-bands 13`, and `eq-bands 3 4` are refused with a reason naming the -12..12
  whole-dB rule and change nothing; `nostalgia --eq-bands 3` sends exactly `eq-bands 3`.
- `nostalgia --help` lists `--eq-bands <db>`; `README.md` and `docs/usage.md` name it;
  `docs/invariants.md` records the remote route and its tests; `make check` passes.

**Size.** One command variant and its line, message, and parse arms; one CLI action, parser,
error text, and exit arm; doc-comment updates; one focused UI test module; and the ipc and CLI
test additions — a few dozen changed lines plus tests.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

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
