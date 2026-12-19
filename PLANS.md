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
> here; `PLANS-DONE.md` holds the individual entries. One known verification gap, recorded
> 2026-12-19 by the steward role: every image under `winamp-screenshots/` and
> `docs/screenshots/` is an unmaterialized Git LFS pointer on this host (130-byte stubs, added
> as pointers in 3b9c8e49; no LFS object cache; git-lfs not installed), so the pixel-match
> principle's reference comparison cannot run here — the chrome entries in BUGS.md awaiting the
> user's materialize-or-name-the-target routing stay blocked on it, and do not re-file that
> blockage as a new bug. Beyond that, no current brief-vs-build drift is known. Standing
> lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Make `--now-playing` report the two runtime-only armed states: append ` | stop after current` while the one-shot Stop-after-current arm is set and ` | next: <artist - title>` while a Play-next row is queued and still live, so the one read-only query answers everything a remote command can arm that settings does not persist (planned 2026-12-19 by the plan role)

**Goal.** `--stop-after-current` and `--play-next` arm two player states that settings does not
persist — `WinampPlayer::stop_after_current` (a one-shot arm that disarms when the track ends) and
`WinampPlayer::play_next` (the one-row queue the browse context menu's `Play next` and the remote
`--play-next` fill). Both are visible in the UI (the OPTIONS menu's `Stop after current: On/Off`
label; the row's `Next` marker and the menu's `Cancel play next`), but the one read-only query —
`--now-playing`, whose line today is `<state>: <label> <time>` or `nostalgia: nothing playing` —
reports neither, so a script that arms either state cannot confirm the arm took. The other
remotely-armable states are persisted, and the `--print-*` family reads the settings file, not live
state — so `--now-playing` is the only place these two can be read back. (The browse search query
is a third runtime-only remote-armed value, but it is browse state rather than player state, so it
stays out of this entry.)

**Approach.** Extend the reply line in `now_playing_reply` in
`src/ui/handlers/now_playing.rs` — the pure function `remote_now_playing` already formats through —
with two optional suffixes, fixed order, `stop after current` first:

1. When `player.stop_after_current` is true, append ` | stop after current`.
2. When a Play-next row is queued and still live, append ` | next: <title>`. Liveness is the one
   existing definition: `handlers::browse::context::queued_row(player)` (the same gate the row's
   `Next` marker and the `Cancel play next` label read) returns the queued row's index in
   `showing_song_list(player)` under `player.current_view`, or `None` when the queue is absent or
   stale (view, epoch, index, or song id mismatch) — a stale queue appends nothing, exactly like
   the marker it shares its definition with. The title is that row's `Song::display_title`
   (the artist-and-title rendering the lists sort by), escaped through
   `report_text::escape_terminal_text` like the current label, so a crafted title cannot drive
   the terminal.

The `nostalgia: nothing playing` line never carries a suffix. The query stays read-only: the
handler publishes no change, touches no epoch, and schedules no work, exactly as its doc comment
pins. No new flag, no new wire command, no new message, and no player.rs change — the two fields
and `queued_row` are already `pub(in crate::ui)` and the handler lives in `crate::ui`.

**Files touched.** `src/ui/handlers/now_playing.rs` (the suffix logic in `now_playing_reply` and
the handler's doc comment), `src/ui/tests/remote_now_playing_tests.rs` (the new pins beside the
eight existing `query_line` tests), `docs/usage.md` (the `--now-playing` paragraph's line-format
sentence), `docs/invariants.md` (the `## Command line` section's read-only-query paragraph, plus
the new tests under Pinned-by).

**Acceptance criteria.**

1. Given a running player with a track loaded and Stop after current armed (via `--stop-after-current`,
   the OPTIONS row, or Ctrl+V), `nostalgia --now-playing` exits 0 and its line ends with
   ` | stop after current`; with the arm disarmed the line is byte-identical to today's format —
   the eight existing tests in `remote_now_playing_tests.rs` pass unmodified.
2. Given a Play-next row queued and still live (`--play-next` or the context menu's `Play next`),
   the line ends with ` | next: <artist - title>` holding the queued row's display title; a queued
   title carrying a control character prints that character debug-escaped, and a queue the showing
   list no longer answers (view, epoch, index, or id mismatch) appends nothing.
3. With both states armed the line carries both suffixes in the fixed order (`stop after current`
   then `next:`); the `nostalgia: nothing playing` line never carries a suffix even with a queue
   pending; and repeated queries leave playback, selection, panels, and settings identical (the
   existing `a_query_leaves_playback_and_view_state_untouched` pin passes unmodified).
4. The wire protocol is unchanged — `Command::NowPlaying` stays the one read-only query, no new
   variant or message exists, and the query-path pins in `src/ipc/tests/query.rs` pass unmodified.
5. `docs/usage.md`'s `--now-playing` paragraph states both suffixes and the stale-queue and
   nothing-playing rules; `docs/invariants.md`'s read-only-query paragraph records the guarantee and
   lists the new tests under Pinned-by; the handler's doc comment matches; `make check` passes.

**Dedupe and scope.** Checked `## Planned` at planning time (the sole waiting entry extends
`--clear-cache` across the artwork caches — no query-line overlap), the pending-plans block (same
entry), `PLANS-DONE.md` (grep: the two `--now-playing` entries then in flight changed the track
naming — the stream-URL naming and the `--print-last-play-url` split, which pinned `--now-playing`
unchanged — and added no suffix), `BUGS.md` (no query-line entry), and `docs/usage.md`/`README.md`
(their generic "current track and transport state" sentences stay true under the extension, so
neither needs an edit; `src/cli/help.rs`'s one-line description likewise). Out of scope: a new flag
or wire command, persisting `stop_after_current`, growing the queue past one row, any UI change to
the OPTIONS label or the `Next` marker, and a `--print-*` flag (these states are runtime-only, so
the settings-reading print family cannot report them).

**Size.** Roughly 100-150 lines including tests: two suffix clauses in one pure function, the
`queued_row` reuse, four to five pinned tests, and two documentation surfaces. Every anchor is
named above and the suffix format is fixed, so no design question is left open for the implementer.

### Give the equalizer's preset field the OPTIONS menu's keyboard row navigation: pressing the sunken field — or Alt+P — opens the preset rows as a centered modal menu, and while it is open Up/Down moves the row highlight and Enter activates the highlighted row exactly as a click does (planned 2026-12-19 by the plan role)

**Goal.** The equalizer's preset control is iced's `PickList` (`view_equalizer` in
`src/ui/views/equalizer.rs`, items from `preset_choices`, placeholder from
`preset_pick_list_label`), built with `pick_list::Handle::None`: no key opens or operates it,
so a keyboard user cannot apply a preset from the panel — only `--eq-preset` reaches it. The
answered 2026-12-19 pick-list question (QUESTIONS.md, Option 1) chose centered modal menus
built from the existing `modal_overlay` + `options_row_style` vocabulary, with Up/Down/Enter
navigation matching the OPTIONS, Sort, and BROWSE siblings. This entry is the equalizer's
half; the sibling entry next in the queue does the Preferences `Key action:` selector. No new
wire command and no new flag: the field keeps its documented press-to-open contract
(`docs/usage.md`: "opens the preset menu when pressed"), and one new fixed chord joins the
existing physical-key menu set (Alt+E, Alt+G, Alt+O, Alt+3) as the keyboard's entry.

**Approach.** The landed OPTIONS/Sort pattern, piece by piece:

1. `src/ui/player.rs`: layout-only, unpersisted `eq_preset_menu_open: bool` and
   `eq_preset_menu_selected: usize`; the open flag joins `close_transient_panels` and the
   `transient_panel_open()` read side so the Escape gate and the shared closer cannot drift.
2. `src/ui/message.rs`: `ToggleEqPresetMenu`, `EqPresetSelectionUp`,
   `EqPresetSelectionDown`, `EqPresetSelectionActivate` beside the `SortMenuSelection*`
   family.
3. `src/ui/handlers/mixer.rs` beside `eq_preset_selected`: the toggle opens — clearing the
   other transient panels and restoring a shaded window first (the `toggle_file_info` opening
   rule) — with the highlight initialized to the applied preset's `PresetChoice::BuiltIn` row
   within `preset_choices`, or row 0 (`Save preset…`) when the curve reads `Custom`, and
   closes when already open; Up/Down move the highlight clamped to the current row list;
   Activate bounds-checks the highlight against a fresh `preset_choices` — a stale index past
   the drawn rows runs nothing and leaves the menu open (the `sort_menu_selection_activate`
   rule in `src/ui/handlers/window/panels.rs`) — and otherwise dispatches
   `Message::EqPresetSelected(rows[highlight])` through the existing update arm, so the
   keyboard route is exactly the click route (built-ins apply their curve, customs apply in
   place, the Save/Rename/Delete rows open their naming panels), then closes the menu.
4. `src/ui/shortcuts/classic.rs`: an `eq_preset_shortcut` beside `options_shortcut` —
   physical `KeyP` with Alt held and Control, Shift, and Logo released — chained into
   `classic_message_for`; Alt+P is free today (the keymap's only `p` binding is Ctrl+P,
   `preferences`). The chord is fixed like Alt+O: not a rebindable `ACTIONS` entry.
5. `src/ui/shortcuts.rs`: a `message_for_eq_presets_with` mapper over the shared
   `row_navigation_with` helper (Up/Down/Enter without Control/Alt/Logo; every other event
   keeps its normal binding under the saved keymap); Escape stays out of the mapper — the
   shared transient-panel Escape closer closes the menu, the same split the Sort mapper
   documents.
6. `src/ui/subscriptions/mod.rs`: a `KeyMode::EqPresets` variant, a
   `SubscriptionFlags.eq_preset_menu_open` field, a mode-chain arm, and the three selection
   messages added to `route_key`'s status allow-list match so navigation still routes while
   focus sits in the search box or a slider.
7. `src/ui/views/equalizer.rs` + `src/ui/screen/overlay.rs`: replace the `PickList` with a
   sunken field button — the documented sunken field chrome, label from
   `preset_pick_list_label`, text at `PICK_LIST_TEXT_SIZE` (16.0) in `theme::ui_font()` so the
   `size_pins` module keeps passing — pressing it dispatching `ToggleEqPresetMenu`; a new
   overlay arm in `apply_overlays` (skipped while shaded, mutually exclusive with every other
   panel through step 1's closer) draws the open menu through `views::modal::modal_overlay`
   with one `options_row_style` row per `preset_choices` entry, the highlighted row carrying
   the row highlight, and the backdrop press closing the menu. While the menu is open the
   choices rebuild every refresh (an AUTO song change can add or remove the Rename/Delete
   rows), so Up/Down and Activate clamp against the current list.

**Acceptance criteria.**

1. With the equalizer panel visible, pressing the preset field — or pressing Alt+P, which
   restores a shaded window first like every transient panel's opening — opens a centered
   modal menu listing, in order: `Save preset…`, then `Rename preset…` and `Delete preset…`
   when an applied custom is the curve, then the built-ins in `PRESETS` order, then the saved
   customs in stored order — the rows and order `preset_choices` already produces; on open the
   highlight sits on the applied preset's row, or on `Save preset…` when the curve reads
   `Custom`.
2. While the menu is open, Up/Down move the highlight clamping at the first and last row, and
   Enter activates the highlighted row exactly as clicking it does: a built-in applies its
   curve live and names it in the closed field, a saved custom applies in place and keeps the
   field reading `Custom`, and `Save preset…`/`Rename preset…`/`Delete preset…` open their
   naming panels with the menu closed. The menu closes on activation, on backdrop press, on
   Escape, and on opening any other panel.
3. The closed field reads exactly what it reads today — `preset_pick_list_label`: the applied
   built-in's name or `Custom` — in the same sunken chrome and 16-px pixel font.
4. With focus in the library search box or a slider, Up/Down/Enter still route to the open
   menu, and every other key keeps its normal binding under the saved keymap; Alt+P with
   Ctrl, Shift, or Logo held publishes nothing.
5. `docs/usage.md` names Alt+P in the fixed-chord sentence and describes pressing the field
   open plus Up/Down/Enter/Escape inside the menu; `docs/invariants.md` records the guarantee
   in the matching equalizer section with the new tests under Pinned-by.
6. `make check` passes, including the equalizer `size_pins` tests unmodified.

**Dedupe and scope.** Checked at planning time: `## Planned` holds only the clear-cache entry
(plus the pending `--now-playing` plan), `PLANS-DONE.md` (grep: the preset pick list's
rename/delete rows, the pixel-font rebase, and the `--print-eq-presets` flag — none replaces
the widget or adds navigation), and the answered QUESTIONS entry settles the shape (Option 1).
Out of scope: a rebindable `ACTIONS` entry, any change to `preset_choices`,
`eq_preset_selected`, the AUTO behavior, or the save/rename/delete panels, and the
Preferences selector (the sibling entry).

**Size.** Roughly 250-350 lines including tests: two player fields, four messages, one handler
group, one shortcut function, one mapper, one KeyMode plus flags and allow-list arms, one view
replacement plus one overlay arm, two documentation surfaces, and the pinned tests. Every
anchor is named above and the menu's behavior is fixed by the answered question, so no design
question is left open for the implementer.

### Give the Preferences `Key action:` selector the OPTIONS menu's keyboard row navigation: pressing the selector — or Alt+K while the panel is open — opens the action names as a centered modal menu, and while it is open Up/Down moves the row highlight and Enter activates the highlighted row exactly as a click does (planned 2026-12-19 by the plan role)

**Goal.** The Preferences panel's `Key action:` control is iced's `PickList` over the keymap
`ACTIONS` names (`view_preferences_overlay` in `src/ui/views/preferences.rs`, selecting
through `Message::PreferencesKeyActionPicked`): mouse-only, so a keyboard user who opened
Preferences with Ctrl+P cannot change the selected action from the panel — only `--set-key`
from a terminal reaches it. This is the second half of the answered 2026-12-19 pick-list
question (Option 1: centered modal menus); the sibling entry ahead in the queue does the
equalizer's preset field. One new fixed chord (Alt+K, free today) joins the physical-key menu
set as the keyboard's entry, gated on the panel being open.

**Approach.**

1. `src/ui/player.rs`: layout-only, unpersisted `key_action_menu_open: bool` and
   `key_action_menu_selected: usize`; the open flag joins `close_transient_panels` and the
   `transient_panel_open()` read side — but the menu's own open path must NOT clear the
   transient set, because it opens inside the already-open Preferences panel (opening
   Preferences clears everything else, so exclusivity still holds).
2. `src/ui/message.rs`: `ToggleKeyActionMenu`, `KeyActionSelectionUp`,
   `KeyActionSelectionDown`, `KeyActionSelectionActivate` beside the sibling entry's family.
3. `src/ui/handlers/preferences/` beside `preferences_key_action_picked`: the toggle opens
   only while `preferences_open` (Alt+K publishes nothing otherwise, shaded window restored
   first), initializing the highlight to the index of the selected action — the value
   `PreferencesState::key_action` carries — within `ACTIONS` (fallback row 0); Up/Down move
   the highlight clamping to the table's length; Activate dispatches
   `Message::PreferencesKeyActionPicked(ACTIONS[highlight].name)` through the existing update
   arm — the keyboard route is exactly the click route, updating the `Current:` readout —
   then closes the menu. A stale index past the table runs nothing and leaves the menu open
   (the `sort_menu_selection_activate` rule).
4. `src/ui/shortcuts/classic.rs`: a `key_action_shortcut` beside the sibling entry's
   `eq_preset_shortcut` — physical `KeyK` with Alt held and Control, Shift, and Logo released
   — chained into `classic_message_for`. Fixed like Alt+O, not a rebindable `ACTIONS` entry;
   the `ACTIONS` vocabulary is unchanged.
5. `src/ui/shortcuts.rs`: a `message_for_key_action_with` mapper over the shared
   `row_navigation_with` helper; Escape stays out of the mapper (the shared closer owns it).
6. `src/ui/subscriptions/mod.rs`: a `KeyMode::KeyAction` variant, a
   `SubscriptionFlags.key_action_menu_open` field, a mode-chain arm, and the three selection
   messages in `route_key`'s status allow-list match — the Preferences panel carries focused
   text inputs, so navigation must route while focus sits in the `New binding:` box.
7. `src/ui/views/preferences.rs` + `src/ui/screen/overlay.rs`: replace the `PickList` with a
   button carrying the selected action's name — exactly the text the pick list shows today —
   in the panel's sunken field chrome, pressing it dispatching `ToggleKeyActionMenu`; a new
   overlay arm in `apply_overlays` checked BEFORE `preferences_open` (while the menu is open
   the menu draws over the base tree and the Preferences panel is not drawn — the same
   one-overlay rule every sibling follows; the panel returns when the menu closes), drawing
   the menu through `views::modal::modal_overlay` with one `options_row_style` row per
   `ACTIONS` name in table order, the highlighted row carrying the row highlight, backdrop
   press closing the menu. Escape closes the menu and, through the shared transient closer,
   the Preferences panel beneath it — the blanket semantics every transient panel already has.

**Acceptance criteria.**

1. With the Preferences panel open, pressing the `Key action:` control — or pressing Alt+K —
   opens a centered modal menu listing every `ACTIONS` name in table order; on open the
   highlight sits on the selected action's row. Alt+K while the panel is closed publishes
   nothing.
2. While the menu is open, Up/Down move the highlight clamping at the first and last row, and
   Enter activates the highlighted row exactly as clicking it does: the `Current:` readout
   updates to that action's binding — a saved keysym, `Unbound` for a saved empty binding, or
   the classic chord followed by `(default)` — and the menu closes. The menu closes on
   activation, backdrop press, Escape (together with the Preferences panel, per the shared
   closer), and on opening any other panel.
3. The closed control reads the selected action's name exactly as the pick list reads it
   today, in the panel's sunken field chrome.
4. With focus in the `New binding:` box, Up/Down/Enter still route to the open menu, and
   every other key keeps its normal binding under the saved keymap; Alt+K with Ctrl, Shift,
   or Logo held publishes nothing.
5. `docs/usage.md` names Alt+K in the fixed-chord sentence and describes the selector's
   press-to-open plus Up/Down/Enter/Escape inside the menu; `docs/invariants.md` records the
   guarantee in the matching Preferences section with the new tests under Pinned-by, and the
   `## Configurable keymap` section's action list is unchanged.
6. `make check` passes.

**Dedupe and scope.** Checked at planning time: `## Planned` holds only the clear-cache entry
(plus the pending `--now-playing` plan), `PLANS-DONE.md` (grep: the `Key action:` row's own
plan added the pick list and its layout-capture tests; the `--set-key` flag work never
replaced the widget), and the answered QUESTIONS entry settles the shape. Out of scope: any
change to the `ACTIONS` table, `--set-key`, the binding parser, or the
`Set`/`Clear`/`Default`/`Reset` buttons, and the equalizer's preset field (the sibling entry).

**Size.** Roughly 200-300 lines including tests: two player fields, four messages, one handler
group, one shortcut function, one mapper, one KeyMode plus flags and allow-list arms, one view
replacement plus one overlay arm, two documentation surfaces, and the pinned tests. Every
anchor is named above, so no design question is left open for the implementer.

### Give the remote the title bar's one window operation with no wire command: `--minimize` maps to the existing `Message::MinimizeWindow` — the message the minimize button publishes — so a script can minimize the running player's main window exactly as the button does, beside `--shade`/`--unshade` and `--quit` (planned 2026-12-19 by the plan role)

**Goal.** The remote-control surface drives every title-bar window operation except one:
shade has `--shade` and `--unshade`, close has `--quit` (which exits through the title bar's `✕`
close path), the playlist and visualization windows carry their own commands, and
`--always-on-top` covers the window level — but the minimize button has no wire command, so a
script cannot minimize the running player's window. The button's path already exists end to end:
the button publishes `Message::MinimizeWindow` (src/ui/views/title_bar.rs), its update arm in
`src/ui/mod.rs` calls `handlers::window::minimize_window` — defined in
`src/ui/handlers/window/main_window.rs`, which runs `iced::window::minimize(id, true)`
through `with_window_id` — a no-op until `WindowIdResolved` lands, or if the open fails, the same
rule the drag and shade window calls follow. This entry is wiring only: a new `Command::Minimize`
variant mapped to that existing message, the flag, its documentation surfaces, and the pinned
inventory tables. No new message, no handler change, no player.rs change, and no persisted state:
minimizing writes no setting.

**Approach.**
1. `src/ipc/protocol/mod.rs`: add a `Minimize` variant to the `Command` enum beside `Shade` and
   `Unshade`, with a doc comment in the neighbors' style — an action command, so `message()`
   returns `Some` and `is_query` stays false (only `NowPlaying` is a query).
2. `src/ipc/protocol/parse.rs`: add `"minimize" => Command::Minimize` to the wire-line table
   beside the `"shade"` and `"unshade"` arms.
3. `src/ipc/protocol/dispatch.rs`: add `Self::Minimize => Message::MinimizeWindow` beside
   `Self::Shade`.
4. `src/cli/parse.rs`: add `"--minimize" => CliAction::Remote(Command::Minimize)` beside the
   `"--shade"` and `"--unshade"` arms. The flag takes no argument: the shared `extra_or` guard
   reports a trailing token as an extra argument naming the flag and the token.
5. `src/cli/help.rs`: add a `--minimize` line to `HELP_TEXT` among the window commands, with a
   one-line description in the neighbors' wording.
6. `README.md`: add `--minimize` to the remote-command list beside `--shade` and `--unshade` —
   the list sits far outside the tumwater:prompt block, which stays untouched.
7. `docs/usage.md`: add `--minimize` to the "## Remote control" command enumeration.
8. Tests — table entries in the existing pins, not new test functions:
   `src/ipc/tests/command_mapping.rs` gains `Command::Minimize` in both inventory tables (wire
   line `minimize` parsing back to it, and `Message::MinimizeWindow` as its player message);
   `src/cli/tests/remote_flags.rs` pins `run(&["--minimize"])` to
   `CliAction::Remote(Command::Minimize)`; and `src/cli/tests/extra_arguments.rs` adds the
   `("--minimize", "extra")` pair to the valueless-flag table. The existing guards enforce the
   documentation chain without edits: `the_parser_and_wire_protocol_name_the_same_commands` and
   `the_parser_and_help_text_name_the_same_flags` in `src/cli/inventory.rs`,
   `the_help_text_documents_the_cli_flags`, `the_readme_documents_the_cli_flags`, and the
   usage-reference check in `src/repo_hygiene/cli_docs.rs`, and
   `help_text_names_every_flag_and_variable` in `src/cli/tests.rs`.

**Files touched.** `src/ipc/protocol/mod.rs` (the `Command` variant),
`src/ipc/protocol/parse.rs` (the wire arm), `src/ipc/protocol/dispatch.rs` (the message mapping),
`src/cli/parse.rs` (the flag arm), `src/cli/help.rs` (the help line), `README.md` (the flag list),
`docs/usage.md` (the remote enumeration), and the three test files above.

**Acceptance criteria.**
1. Given a running player, `nostalgia --minimize` sends the `minimize` wire line, the player
   minimizes its main window exactly as the title bar's minimize button does, and the invocation
   exits 0 silently — the action commands' success path prints no stdout, while the player's wire
   reply is `ok minimize`, the shared `ok <wire-line>` acceptance every action command answers.
2. `nostalgia --minimize extra` exits with the extra-argument error naming `--minimize` and
   `extra` and sends nothing; `--minimize` is named by `--help`, README.md, and the usage
   reference's remote enumeration.
3. The command-inventory tables pin `minimize` ↔ `Command::Minimize` ↔ `Message::MinimizeWindow`,
   and the parser/wire, help-text, README, and usage-reference guards pass unmodified.
4. A minimize while the window id is unresolved is a no-op under the `with_window_id` rule — no
   panic and no state change; minimizing changes no persisted setting and no player state beyond
   the window itself, and the existing window, position, and minimized-move pins pass unmodified.
5. `make check` passes.

**Dedupe and scope.** Checked `## Planned` at planning time (the three waiting entries — the
`--now-playing` suffixes, the equalizer preset menu, and the Preferences key-action menu — touch
the query line and two pick lists, not the wire table or the window commands), the pending-plans
block (the same two UI entries), `PLANS-DONE.md` (grep: the `minimize` mentions are the title-bar
button work — `minimize_window`, `window_dragged`, `close_window`, and the minimized-move guard —
and no remote command), `BUGS.md` (no entry), and the tree (`grep -rn` for a `minimize` wire
string, a `--minimize` flag, or a `Minimize` variant finds none outside the `minimize_window`,
`MinimizeWindow`, `is_minimized`, and `minimized` window machinery). Out of scope: a restore or
unminimize command (the app has no restore button — restore happens at the OS/taskbar level, and
the remote mirrors the UI surface one-to-one), maximize (not a classic surface), any change to
`minimize_window`, the title-bar button, or the `WindowIdResolved` rule, and persisting a
minimized state (none exists today and minimizing writes no setting).

**Size.** Roughly 60-100 lines including tests: one enum variant, one wire arm, one message
mapping, one CLI arm, one help line, two documentation lists, and three table entries. Every
anchor is named above and the mapping is fixed — `Message::MinimizeWindow` and its handler already
exist — so no design question is left open for the implementer.

## Done
