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

### Drive list-file export and import from the command line: `--export-list <path>` and `--import-list <path>` perform the panels' file work without opening a panel (planned 2026-12-18 by the plan role)

**Goal.** List file support landed as panels only: every other saved-list operation has a wire
 command and a CLI remote (`--save-list`, `--save-list-as`, `--open-list`, `--play-list`, the
 seven `--add-…-to-list` flags, `--rename-list`, `--delete-list`, `--move-list-up/down/to-top/
 to-bottom`), but writing the showing list to a file and reading a list file back do not — grep of
 `src/cli/` and `src/ipc/protocol/` finds no `export-list`/`import-list` command, and neither flag
 appears in README.md or docs/usage.md. A script therefore cannot back a saved list up to a file,
 restore one, or move one between machines without driving the panels. This plan adds the two
 remotes, performing the panels' exact file work and opening no panel.

**Approach.**

- Wire commands: `Command::ExportList(String)` and `Command::ImportList(String)` in
  `src/ipc/protocol/mod.rs`, entered into `REMAINDER_COMMANDS` in `src/ipc/protocol/parse.rs` as
  `("export-list", "list file path", Command::ExportList)` and `("import-list", "list file path",
  Command::ImportList)` — the `set-skin`/`save-list-as` shape, so a path's inner spaces survive as
  the whole trimmed remainder — bumping the array's length annotation, adding the wire-name arms in
  `src/ipc/protocol/line.rs`, and the `Command`→`Message` arms in `src/ipc/protocol/dispatch.rs`
  mapping to the new `Message::ExportListRemote(String)` / `Message::ImportListRemote(String)`
  (`src/ui/message.rs`), dispatched by new arms in `src/ui/mod.rs` beside the panel arms. The
  client needs no `src/cli/remote.rs` change: the generic `Remote` arm sends the command's wire
  line, and unlike `--set-skin` there is nothing to canonicalize.
- CLI parsing: `--export-list` / `--import-list` arms in `src/cli/parse.rs` built from the existing
  `free_text_action` helper exactly as `set_skin_action` builds `--set-skin`: a non-blank,
  control-free value becomes `CliAction::Remote(Command::…)`, and a missing, whitespace-only, or
  control-character value becomes a new `CliAction::ExportListArgument` / `ImportListArgument`
  variant (`src/cli/mod.rs`, beside `SetSkinArgument`) rendering the same argument error; an
  argument after the path is the same extra-argument error `extra_or` reports. No inventory edit is
  needed: `accepted()` in `src/cli/inventory.rs` scans the parser's source, so the
  parser↔wire cross-check (`the_parser_and_wire_protocol_name_the_same_commands`), the help-text
  scan, and the README scan pick both flags up automatically. HELP_TEXT (`src/cli/help.rs`) gains
  two lines at the family's shared description column.
- Export remote: `export_list_remote(player, path)` in
  `src/ui/handlers/save_list/export.rs`, beside the panel handler. It gates on the same
  `can_save_showing_list` predicate the panel toggle uses; when the gate refuses, it writes
  nothing, changes no state, and prints one line from a new pure report function beside
  `export_failure_report` naming the showing list as not exportable — the panel's press is a
  silent no-op there, but a remote caller gets the line, mirroring the `--set-key` player-side
  refusal precedent — while the client still exits 0. When the gate passes, it writes
  `showing_song_list`'s ids through the same `song_ids` + trailing-newline composition
  `export_list_submitted` uses — one id per line, relative paths resolving against the player's
  current directory, an existing file overwritten — and on an `fs::write` failure prints the
  existing `export_failure_report` line verbatim. No panel opens; selection, view, and playback
  are untouched.
- Import remote: `import_list_remote(player, path)` in
  `src/ui/handlers/save_list/import.rs`, mirroring `import_list_submitted` minus the panel-open
  gate and the panel-note stores: read the file (the existing `import_failure_report` line on
  failure), parse ids with the module's `parse_list_file` (trimmed non-blank non-`#` lines, file
  order), refuse a file whose ids fail `is_plain_text_id` (one line from a pure report function
  beside `import_failure_report`), derive the name from the path's stem through
  `naming::checked_name` (its refusal note becomes the line), then store through the same
  `commit_saved_list` the panel uses — replacing an existing same-name list (ASCII-case-insensitive)
  in place keeping its stored name and position, otherwise pushing onto the end — and persist it.
  Every refusal saves nothing and prints exactly one line; the remote issues no Apple Music request
  and touches no Save list panel state, even signed in, leaving any existing remote copy alone.
  The module-private `parse_list_file` and `is_plain_text_id` stay where they are — the remote
  handler lives in the same module. Report functions stay pure like the module's existing ones, so
  every line is pinned by a string test without capturing stderr.
- Docs: README.md's remote-command sentence and docs/usage.md's remote list name both flags; the
  usage reference's `Export list...` / `Import list...` paragraphs state the remote route, its
  refusals' one-line player-stderr reports, and that relative paths resolve against the player's
  directory; docs/invariants.md's `## List file export` and `## List file import` record the remote
  paths, their gates, and the new tests under Pinned-by.

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/parse.rs`,
`src/ipc/protocol/line.rs`, `src/ipc/protocol/dispatch.rs`, `src/cli/parse.rs`, `src/cli/mod.rs`
(the two `CliAction` refusal variants), `src/cli/help.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/save_list/export.rs`, `src/ui/handlers/save_list/import.rs`, `README.md`,
`docs/usage.md`, `docs/invariants.md`, `src/ui/tests/export_list_tests.rs`,
`src/ui/tests/import_list_tests.rs`, `src/cli/tests.rs` beside the `--set-skin` arm's tests,
`src/ipc/tests/command_mapping.rs` and `src/ipc/tests/remainder_list_commands.rs` beside the
`set-skin` / `save-list-as` round-trips, and a new `tests/list_file_command_diagnostic.rs` e2e in
the `tests/set_skin_command_diagnostic.rs` shape (fake socket listener, the shared helpers in
`tests/common/mod.rs`).

**Acceptance criteria.**

1. Against a running player showing an exportable list (`Songs`, `All Songs`, or `Recently Played`,
   loaded and non-empty), `nostalgia --export-list <path>` exits 0 and the file at `<path>` holds
   the list's ids in showing order — one per line with a trailing newline, byte-identical to what
   the `Export list...` panel writes for the same list; an existing file is overwritten; a relative
   path resolves against the player's current directory; no panel opens and selection, view, and
   playback are unchanged.
2. `--export-list` on a view whose showing list is not exportable — another view, or empty,
   loading, or failed — writes nothing, changes nothing, prints one player-stderr line naming the
   showing list as not exportable, and the client still exits 0.
3. An unwritable export path prints the player's existing `export_failure_report` line (the path
   `escape_debug`-quoted plus the verbatim `io::Error`) on the player's stderr, writes nothing, and
   the client exits 0.
4. `nostalgia --import-list <path>` exits 0 and stores the file's ids — trimmed non-blank non-`#`
   lines in file order — as a saved list named after the file's stem: an existing list whose name
   matches ignoring ASCII case is replaced in place keeping its stored name and position, otherwise
   the list pushes onto the end; the list persists to the settings file, no Apple Music request is
   issued, no Save list panel state changes, and any existing remote copy is left alone — on every
   browse level, signed in or not.
5. Each import refusal prints exactly one player-stderr line and saves nothing, with the client
   still exiting 0: an unreadable file (the existing `import_failure_report` line), a file holding
   no song ids, an id that is empty after trimming, differs from its trimmed form, contains `,`, or
   contains a control character, and a stem `naming::checked_name` refuses (its refusal note, e.g.
   a colon-bearing stem).
6. `--export-list` / `--import-list` with a missing, whitespace-only, or control-character-bearing
   value, or an argument after the path, print the same argument error the `--set-skin` arm gives
   and exit 2 before the socket is resolved; a mistyped long flag within two edits of either names
   it as the nearest accepted one.
7. The wire round-trips: a socket line `export-list <path>` parses to the path with its inner
   spaces intact, mirroring the `set-skin` remainder shape, and both commands map to their dispatch
   arms; the parser↔wire cross-check, the help-text scan, and the README scan pass with both flags
   named.
8. A binary-level e2e (the `set_skin_command_diagnostic` shape) pins that both flags put the typed
   path — inner spaces intact — on the wire as `export-list <path>` / `import-list <path>`, and that
   the refusal arms exit 2 without contacting a player.
9. Handler tests in `src/ui/tests/export_list_tests.rs` / `import_list_tests.rs` pin the remote arms
   beside the panel arms — including the panel↔remote byte-identical file comparison and each
   refusal's single line — and `make check` passes.

**Dedupe and scope.** Checked `## Planned` (the note-marker entry changes row text and the File
info handler; the menu-keyboard-nav entry adds menu navigation messages and `KeyMode` branches; the
pending saved-list-drag entry reorders `player.saved_playlists` on a drop — none touches the CLI,
the wire protocol, or the save_list export/import handlers), `PLANS-DONE.md` (grep: the List file
support parts 1/2 and 2/2 built the panels and their `OptionsRow` variants only; no entry adds a
wire command or remote for either), and README.md / docs/usage.md (neither names an `--export-list`
or `--import-list` flag). Out of scope: any panel change, M3U or other formats (the list-file
format is the contract both sides share), list-content edits beyond what the panels do, and any
print flag or queue flag.

**Size.** Roughly 400-500 lines including tests: two wire commands and two CLI arms that ride
existing helpers (`free_text_action`, `remainder_argument`, the source-scanned inventory), two
remote handlers that reuse the panel modules' existing predicates and pure functions
(`can_save_showing_list`, `showing_song_list`, `song_ids`, `parse_list_file`, `is_plain_text_id`,
`commit_saved_list`, `naming::checked_name`, `export_failure_report`, `import_failure_report`), two
`CliAction` refusal variants, three documentation surfaces, and about eight to ten pinned tests.
Every anchor is named above and the shapes are the `set-skin` / `save-list-as` family's own, so no
design question is left open for the implementer.

### Give the ADD TO LIST panel's saved-list pick list keyboard row navigation: while the panel is open, Up/Down moves the row highlight over the saved lists and fills the name box with the highlighted list's full stored name — exactly what clicking a row does — while Enter and `Save` keep appending the typed name (planned 2026-12-18 by the plan role)

**Goal.** The `ADD TO LIST` panel's saved-list pick list (`saved_lists_pick_list` in
`src/ui/views/add_to_list.rs`) is mouse-only: clicking a row fills the name box with that list's
full stored name (`Message::AddToListNameChanged`). The OPTIONS menu, the Sort panel, and the
BROWSE context menu already carry keyboard row navigation (Up/Down/Enter), but this panel does
not — a keyboard-only user who opens it can only append to a list whose exact name they can
type. This plan gives the pick list the same keyboard treatment, adapted to the panel's
semantics: its rows' action is "fill the box", and Enter must stay the box's submit, so Up/Down
moves the highlight and fills the box as it moves (exactly what a click does), and Enter/`Save`
are untouched.

**Approach.**

- State: `WinampPlayer` gains `add_to_list_selected: Option<usize>` (`src/ui/player.rs`, beside
  `add_to_list_open`/`add_to_list_name`/`add_to_list_note`): `None` is no highlight. The panel
  opens with no highlight and the empty box, so an errant Enter cannot append to a pre-picked
  list. The field clears on open, on close (`close_add_to_list`), and on any keystroke in the
  box (`add_to_list_name_changed` clears it, exactly as it clears the note); a submit — refused
  or successful — leaves it alone.
- Messages: `Message::AddToListSelectionUp` / `Message::AddToListSelectionDown`
  (`src/ui/message.rs`, beside the existing `AddToList*` messages), following the
  `SortMenuSelectionUp/Down` naming. No activate message: Enter is never captured.
- Key capture: a `message_for_add_to_list_with` mapper in `src/ui/shortcuts.rs`. Rather than a
  fourth byte-similar copy of the unmodified-key guard, extend the shared `row_navigation_with`
  helper (landed by the dedupe role) to take its activate message as an
  `Option<fn() -> Message>`: the three existing menus pass `Some(...)`, and the ADD TO LIST
  mapper passes `None` — its Up/Down arms map to the two selection messages, Enter is not
  captured, and every other event falls through to `message_for_with` under the saved keymap.
  The mapper's doc comment records why Enter stays free: it is the name box's submit path
  (`chrome_text_input`'s submit → `Message::AddToListSubmitted`), and capturing it would risk a
  double submit.
- Wiring: a `KeyMode::AddToList` variant in `src/ui/subscriptions/mod.rs`; `subscriptions()`
  gains an `add_to_list_open: bool` parameter and the listener chain selects the new mode while
  the panel is open (the call site in `src/ui/mod.rs` passes `player.add_to_list_open`, beside
  `browse_context_open` — the transient panels are mutually exclusive, so the chain order
  matches the other panel flags). `route_key`'s pass-through allowlist admits the two selection
  messages under the new mode, so navigation works while the name box has focus — the box
  captures arrows for caret movement, exactly as the OPTIONS menu navigates over the covered
  search box.
- Handlers: `add_to_list_selection_up` / `add_to_list_selection_down` in
  `src/ui/handlers/save_list/append/panel.rs`: a no-op while the panel is closed or no saved
  list is stored. From `None`, Down highlights the first stored list and Up the last; from
  `Some(index)`, the highlight steps one row and clamps at both ends (the Sort panel's
  `saturating_sub`/`min` rule), re-clamped against the stored lists' current count so a stale
  index can never name a missing row. Each move sets `add_to_list_name` to the highlighted
  list's full stored name and clears `add_to_list_note` — the same box effect a click has — and
  schedules a reveal of the highlighted row.
- Reveal: the pick list's `Scrollable` gains a widget-id constant and its rows a fixed-height
  constant in `src/ui/views/add_to_list.rs` (mirroring `BROWSE_LIST_ID`/`BROWSE_ROW_HEIGHT`/
  `BROWSE_LIST_PADDING` in `src/ui/views/browse/rows/mod.rs`), and each move schedules
  `handlers::browse::scroll::reveal_row` with that id and the row's geometry, so the highlighted
  row scrolls fully into view under the same minimal-reveal rule as the browse list and the
  scroll does not move when the row is already fully visible.
- View: `saved_lists_pick_list` and `view_add_to_list_overlay` gain a
  `selected: Option<usize>` parameter; `src/ui/screen/overlay.rs` passes
  `player.add_to_list_selected`. The highlighted row draws with `options_row_style` — the
  OPTIONS menu's row-highlight style the Sort panel already uses — while the rows' labels,
  messages, and mouse behavior stay exactly as they are. No new chrome.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/shortcuts.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/handlers/save_list/append/panel.rs`,
`src/ui/views/add_to_list.rs`, `src/ui/screen/overlay.rs`, `src/ui/tests/add_to_list_tests.rs`,
`src/ui/shortcuts/tests.rs`, `docs/usage.md`, `docs/invariants.md` (`## Saved playlists`, the
ADD TO LIST pick-list bullet).

**Acceptance criteria.**

1. With the `ADD TO LIST` panel open and at least one saved list stored, ArrowDown highlights
   the first saved list and the name box shows that list's full stored name; each further
   ArrowDown moves the highlight one list down, stopping at the last list, and ArrowUp moves it
   back one, stopping at the first; from no highlight, ArrowUp highlights the last list. The
   highlighted row draws with the OPTIONS menu's row-highlight style.
2. A keystroke in the name box clears the highlight and keeps the typed text; the next
   ArrowDown starts again from the first saved list.
3. Enter and the `Save` button keep their exact current behavior — they append the box's name
   (typed or picked) and close the panel on success — and a pick move never appends: after
   ArrowDown fills the box, one Enter appends the captured songs exactly once (a pin test
   asserts the target list gains one copy, not two).
4. With no saved list stored, or with the panel closed, ArrowUp/ArrowDown change nothing — no
   name, note, highlight, or scroll.
5. Moving the highlight past the pick list's visible window scrolls the highlighted row fully
   into view, and a move that leaves it fully visible does not scroll; the `Save`/`Close` row
   stays drawn.
6. Clicking a pick row keeps its exact behavior: it fills the box and clears the note, draws no
   highlight, and appends nothing.
7. Tests: in `src/ui/tests/add_to_list_tests.rs` — the first Down fills and highlights; stepping
   clamps at both ends; Up from no highlight picks the last list; typing clears the highlight;
   no lists and closed panel are no-ops; Enter after a pick appends exactly once. In
   `src/ui/shortcuts/tests.rs` — the new mapper returns the two selection messages for
   unmodified ArrowUp/ArrowDown and passes Enter, Escape, and modified arrows through to the
   normal keymap bindings, and the three existing menus keep their activate capture. A geometry
   pin (inline, mirroring `src/ui/handlers/browse/scroll.rs`'s inline tests) fixes the pick
   rows' reveal offsets.
8. `docs/usage.md`'s ADD TO LIST passage names the keyboard navigation, the fill-as-you-move
   behavior, and the Enter-unchanged rule; `docs/invariants.md`'s `## Saved playlists`
   ADD TO LIST pick-list bullet carries the same guarantee.

**Size.** Roughly 250-350 lines including tests: one player field, two messages, one mapper and
one `Option` parameter on the shared capture helper, one KeyMode arm plus its allowlist entry,
two clamp-and-fill handlers reusing the existing reveal seam, one view parameter and one
highlight style, one call-site argument, two documentation edits, and about seven pinned tests.
Every anchor is named above; the no-highlight-on-open rule, the clamp-and-fill-on-move rule, the
typing-clears rule, the no-Enter-capture rule, and the no-new-chrome rule are fixed — no design
question is left open for the implementer.

## Done
