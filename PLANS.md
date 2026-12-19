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

### Give the Preferences `Key action:` selector the OPTIONS menu's keyboard row navigation: pressing the selector — or Alt+K while the panel is open — opens the action names as a centered modal menu, and while it is open Up/Down moves the row highlight and Enter activates the highlighted row exactly as a click does (planned 2026-12-19 by the plan role)

**Needs review 2026-12-19 by feature: plan defect — step 7's plain `modal_overlay` menu cannot show the table, and the plan's "no design question is left open" does not hold. Measured: `ACTIONS` carries 51 rows, and at the menu's row pitch (37.7px — row 0's text at y=49.8, row 18's at y=728 in the 1000×1000 layout capture) the content runs ~1958px against the 1024×768 window, so only ~19 of the 51 rows are visible; past the fold the row text clips to zero height and a click on it publishes `Message::Ignored` (the panel's swallow area) instead of the row's pick — verified on the built row-18 click. Acceptance criteria 1 and 2 ("listing every `ACTIONS` name", "Enter activates ... exactly as a click does") therefore fail for the 32 hidden rows, and making the menu usable needs decisions the plan never makes: a scroll container — the landed pattern for modal row lists is Jump to File's and BOOKMARKS' fixed-height `Scrollable` plus `reveal_row` highlight reveal (`src/ui/views/jump_file.rs`, `src/ui/views/bookmarks.rs`) — its list height, whether opening reveals the seeded highlight row (the selected action can sit anywhere in the table), and the row-geometry constants the reveal arithmetic needs. Rework should settle those (or retire the entry). The rest of the entry checked out against the current code while a full implementation was being built and reverted: the Alt+K chord is free, the handler/mapper/KeyMode/allow-list anchors all match, and the overlay precedence arm slots before `preferences_open` as written.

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
