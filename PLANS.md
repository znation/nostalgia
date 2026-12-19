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

## Done
