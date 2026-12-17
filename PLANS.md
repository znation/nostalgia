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

### Add a `--print-list <name>` flag that prints one saved list's song ids and exits (planned 2026-12-17 by the plan role)

**Goal.** `--print-lists` prints the *names* of the saved playlists; nothing on the CLI shows
what is *inside* one. Add one local diagnostic flag, `--print-list <name>`, that prints one
saved playlist's persisted song ids — one per line on stdout, in stored order — and exits
without opening a window, signing in, or contacting a running player. The settings file is the
only authority on list names (there is no running player to ask), so a mistyped name refuses
the way the merged `--open-list`/`--play-list` guards do: a two-line stderr refusal naming the
flag and the nearest saved list name, exit 2 — the project's mistyped-value rule, over the
shared `unknown_name_text` builder the dedupe run just factored out.

**Grounding (verified this run).** `SavedPlaylist { name, song_ids }` (`src/settings.rs`) is
what the settings file's `user_playlist=<name>:<id>,<id>,…` lines parse into
(`parse_user_playlist`, `src/settings/text/keys.rs`: name trimmed, ids kept verbatim in the
line's order, a line whose ids are all empty is skipped, repeated lines each push one list in
file order). The player's own lookup is `saved_playlist_index` (`src/ui/handlers/save_list/mod.rs`):
`eq_ignore_ascii_case`, first match wins — this flag matches the same rule. The local
diagnostic pattern is the merged `--print-bookmarks`/`--print-lists` arms (`src/main.rs`): one
read-only `FileStore::load_from_environment()` load, no window, sign-in, socket contact, or
settings write. The refusal builders are `unknown_name_text` (private, `src/cli/errors.rs`,
the `nostalgia: <flag> takes <thing>, not <value>?…` problem line plus the
`Try 'nostalgia --help' for more information.` line from `error_text`) behind the pub wrappers
like `open_list_unknown_name_text`; the free-text argument rule is `free_text_argument_text`
and the parse helpers `trimmed_remote_argument`/`extra_or` (`src/cli/parse.rs`), which
`open_list_action` already composes. Grepped `src/`, `docs/`, `README.md`, `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for a list-contents print: the only hits are
the finished `--print-lists` (names) entry and this flag's refusal-family siblings — nothing
planned, open, or done prints a saved list's contents.

**Output contract.**
- A name matching a saved list (case-insensitive, first match wins): print that list's
  `song_ids` one per line in stored order, each line terminated — the loader guarantees every
  saved list carries at least one id, so the output is never empty. Exit 0, nothing on stderr
  beyond the loader's own reports.
- The settings loaded and the name matches no saved list: print, on stderr, the
  `unknown_name_text` refusal — `--print-list takes a saved list name, not "<name>"` plus the
  `; did you mean "<nearest>"?` suffix when a saved name is within `MAX_SUGGESTION_DISTANCE`,
  and the `Try 'nostalgia --help' for more information.` line — then exit 2. Nothing on stdout.
- The settings did not load (no path resolves, the file is missing, or the load failed): the
  same refusal with no suggestion — no list can confirm the name — then exit 2. The loader's
  own stderr reports (the missing-file case is silent) stand as they are.
- `--print-list` with no value, or a whitespace-only or control-character-bearing value: the
  shared free-text argument error (`--print-list needs a saved list name` / the not-usable
  form), exit 2; a second argument is `ExtraArgument`, exit 2 — the same shapes as
  `--open-list`'s.

**Approach.** Follow the landed print-flag pattern and the merged near-miss refusal builders:
- `src/cli/mod.rs` — a `PrintList(String)` variant and a `PrintListArgument(Option<String>)`
  variant beside `PrintLists`/`OpenListArgument` in `CliAction`; one pure helper beside
  `saved_list_names_text` that, given the loaded settings and the typed name, yields either
  the matched list's ids one per line or the refusal text (a `Result<String, String>` or an
  equivalent small shape — the tests below pin the outcomes, not the shape).
- `src/cli/errors.rs` — a `print_list_unknown_name_text` wrapper over the shared
  `unknown_name_text` beside `open_list_unknown_name_text` (flag `--print-list`, thing
  `a saved list name`, candidates the saved names in stored order), and a
  `print_list_argument_text` over `free_text_argument_text` beside `play_list_argument_text`.
- `src/cli/parse.rs` — a `"--print-list"` arm beside `"--open-list"`, a small sibling of
  `open_list_action` composing the same `trimmed_remote_argument`/`extra_or` helpers but
  building `CliAction::PrintList(name)` / `CliAction::PrintListArgument` instead of a wire
  command (`free_text_action` builds `CliAction::Remote` successes only).
- `src/main.rs` — a `PrintList` arm beside `PrintBookmarks`: one read-only load, then print
  the ids or `eprintln!` the refusal and `std::process::exit(2)` — the same exit-2 mechanism
  as the merged `--open-list`/`--play-list` refusal arms and the argument-error arms.
- `src/cli/help.rs` — a `HELP_TEXT` line in the local block beside `--print-lists`:
  `--print-list <name>   Print one saved list's song ids and exit`, aligned with its
  neighbors; `--print-list <name>` is the first local flag that takes a value, so the line
  shows the `<name>` placeholder the remote section uses for its value flags.
- `src/cli/inventory.rs` — `"--print-list"` joins the `local_only` array in
  `the_parser_and_wire_protocol_name_the_same_commands` (no wire command exists for it).
- `docs/invariants.md` — `## Command line`: a `--print-list` sentence following the
  `--print-lists`/`--print-bookmarks` documentation, and `--print-list` added to the
  local-only enumeration in the parser↔wire cross-check guarantee.
- `README.md` — the Usage section's print-flags sentence gains
  `nostalgia --print-list <name>` prints one saved list's song ids.
- `docs/usage.md` — the section documenting `--print-lists` (just before `## Remote control`)
  gains a paragraph stating the one-id-per-line output, the case-insensitive first-match rule,
  and the two refusal outcomes with their exit codes.
- `src/cli/tests.rs` — tests beside `print_bookmarks_flag_prints_the_saved_bookmark_urls`.

**Acceptance criteria.**
1. Given a settings file carrying `user_playlist=Mix:song-1,song-2` and
   `user_playlist=Rock:song-3`, `nostalgia --print-list Mix` prints exactly `song-1\nsong-2\n`
   and exits 0 with nothing on stderr; `--print-list mix` prints the same list — the match is
   case-insensitive like `saved_playlist_index` — and `--print-list Rock` prints `song-3\n`.
   A fixture with two `user_playlist=Mix:` lines shows the first line's ids: first match wins.
2. Given the same file, `nostalgia --print-list Mic` writes nothing to stdout, prints on
   stderr the two-line refusal `nostalgia: --print-list takes a saved list name, not "Mic"; did
   you mean "Mix"?` + the `Try 'nostalgia --help'…` line, and exits 2 — a wrong id order or a
   case-sensitive match fails this.
3. Given no settings file (or an unreadable one), `nostalgia --print-list Mix` prints the
   refusal with no `did you mean` suffix (no candidates), exits 2, and the loader's own stderr
   reports stand — the flag adds nothing of its own.
4. `nostalgia --print-list` with no value, `--print-list "  "`, and `--print-list Mix extra`
   print the shared free-text argument error and the extra-argument error respectively, each
   exiting 2 — the same shapes `--open-list` already produces for its bad arguments.
5. `--help` lists `--print-list`, and README.md and docs/usage.md name it — the repo_hygiene
   doc scans pass.
6. `the_parser_and_wire_protocol_name_the_same_commands` passes with `--print-list` in the
   `local_only` list and the `## Command line` enumeration updated: no wire command is added,
   and the flag never contacts a socket.

**Dedupe and scope.** The flag is independent of the waiting `--print-eq` entry and the
unmerged `--print-notes` plan: it reads saved playlists, not eq state or notes, and its edits
land beside (never on) theirs in the shared files. Out of scope: resolving ids to titles (the
settings persist ids only; a title lookup would need a library fetch, which a local diagnostic
must not do), `--print-lists`' name output, any change to `--open-list`/`--play-list` or the
saved-list handlers, and any wire command.

**Size.** Roughly 150–200 lines including tests: two `CliAction` variants, one outcome helper,
two errors.rs wrappers, the parse arm, the main arm, one HELP_TEXT line, one inventory entry,
three documentation edits, and three or four pinned tests. The output format, match rule,
refusal texts, and exit codes are all fixed above; no design question is left open for the
implementer.

### Add a `--print-keys` flag that prints the saved keyboard overrides and exits (planned 2026-12-17 by the plan role)

**Goal.** Give the command line a way to read back the keyboard overrides Nostalgia
persists — the `key-<action>=<keysym>` rows that move a classic binding or unbind an
action — without opening the Preferences `Key action:` panel. Today the saved overrides
surface only in that panel's `Current:` line; nothing on the CLI shows them, and the
read-back family (`--print-lists`, `--print-bookmarks`, `--print-notes`,
`--print-eq-presets`) has no key form.

**Approach.** Follow the landed `--print-lists`/`--print-notes` pattern exactly: a
local-only flag, no wire command, that loads the resolved settings file read-only with
`FileStore::load_from_environment()` (no window, sign-in, socket contact, or settings
write), renders the overrides, prints them to stdout, and exits 0.

The output contract — one line per saved override, in action-name order (the keymap's
`BTreeMap` order):

```
<action> <keysym>
<action> unbound
```

- `<action>` is the action name the settings file's `key-<action>=` row uses (`play`,
  `shuffle`, … — the `ACTIONS` table in `src/settings/keymap/actions.rs`).
- `<keysym>` is `KeyChord`'s canonical `Display` form (`src/settings/keymap/mod.rs`):
  modifiers in the fixed `ctrl+`, `shift+`, `alt+`, `logo+` order, then the lowercase
  character or named key — the same form the settings writer stores and
  `KeyChord::parse` accepts, so a file saved with `key-play=CTRL+alt+p` prints
  `play ctrl+alt+p`.
- `<action> unbound` for an override saved with an empty value — the explicit unbind
  the panel's `Clear` button writes.
- Empty output when no settings loaded — no path resolves, or the file is missing,
  unreadable, or timed out — or when the keymap holds no overrides: the default table
  is never listed. The same empty contract as `--print-lists`/`--print-notes`.
- The loader rejects an unknown action, a malformed keysym, and a chord another
  override already claims (`KeyBindingProblem`) with its own stderr report and leaves
  the action's default alone, so the keymap holds only usable overrides and the text
  carries no filtering of its own — the same contract as `--print-bookmarks`/
  `--print-notes`. The flag adds nothing to stderr itself.

**Files touched.**
- `src/cli/mod.rs` — a `PrintKeys` variant beside `PrintNotes` in `CliAction`; a
  `pub fn saved_key_overrides_text(settings: Option<&Settings>) -> String` beside
  `saved_notes_text`, iterating `settings.keymap().overrides()` — the existing
  `pub(crate)` accessor in `src/settings/keymap/mod.rs`, so no new getter is needed.
- `src/cli/parse.rs` — a `"--print-keys" => CliAction::PrintKeys` arm beside the
  `--print-notes` arm.
- `src/main.rs` — a `PrintKeys` arm beside the `PrintNotes` arm: load, `print!` the
  text, return.
- `src/cli/help.rs` — a `HELP_TEXT` line beside `--print-notes`, aligned with its
  neighbors: `--print-keys` … `Print the saved keyboard overrides and exit`.
- `src/cli/inventory.rs` — `"--print-keys"` joins the `local_only` array in
  `the_parser_and_wire_protocol_name_the_same_commands` (no wire command exists for it).
- `docs/invariants.md` — `## Command line`: a `--print-keys` sentence following the
  `--print-notes` documentation, and `--print-keys` added to the local-only
  enumeration in the parser↔wire cross-check guarantee.
- `README.md` — the Usage section's print-flags sentence gains `nostalgia --print-keys`
  prints the saved keyboard overrides.
- `docs/usage.md` — the print-flags section before `## Remote control` (the paragraphs
  documenting `--print-lists` and `--print-notes`) gains one stating the exact line
  format, the action-name ordering, the `unbound` marker, the canonical keysym form,
  and the empty-output case.
- `src/cli/tests.rs` — tests beside `print_lists_flag_prints_the_saved_list_names` and
  the notes test.

**Acceptance criteria.**
1. Given a settings file carrying `key-play=CTRL+alt+p` and `key-shuffle=` (empty
   value), `nostalgia --print-keys` prints exactly `play ctrl+alt+p` then
   `shuffle unbound` — `play` before `shuffle` in action-name order, and the canonical
   lowercase `ctrl+alt+p` for the uppercase-input row — and exits 0. The test pins these
   literal words; it does not derive them from `KeyChord::parse`/`Display`.
2. Given no settings file, the command prints nothing, exits 0, and the flag itself
   writes nothing to stderr.
3. Given a settings file with no `key-` rows, the command prints nothing and exits 0.
4. Given a file carrying `key-not-an-action=x`, the output carries no line for it, the
   loader's stderr report stands, and the command exits 0.
5. `--help` lists `--print-keys`, and README.md and docs/usage.md name it — the
   repo_hygiene `cli_docs` scans pass.
6. `the_parser_and_wire_protocol_name_the_same_commands` passes with `--print-keys` in
   the `local_only` list and the `## Command line` enumeration updated: no wire command
   is added, and the flag never contacts a socket.

**Size.** Roughly 150–200 lines including tests: one text helper, the
parser/dispatch/help wiring, one inventory list entry, three documentation edits, and
four pinned tests. The line format, ordering, `unbound` marker, keysym form, and
empty-output behavior are all fixed above; no design question is left open for the
implementer.

### Add a `--print-preset <name>` flag that prints one saved preset's curve and exits (planned 2026-12-17 by the plan role)

**Goal.** `--print-eq` prints the *applied* eq state and `--print-eq-presets` prints the preset
*names*; nothing on the CLI shows the curve *stored inside* one saved custom preset. Add one
local diagnostic flag, `--print-preset <name>`, that prints one saved custom preset's persisted
curve — its `preamp` and ten band gains — and exits without opening a window, signing in, or
contacting a running player. The settings file is the only authority on saved custom names, so
a mistyped name refuses the way the merged `--delete-preset` guard and the waiting
`--print-list` entry do: a two-line stderr refusal naming the flag and the nearest saved custom
name, exit 2 — the project's mistyped-value rule, over the shared `unknown_name_text` builder.

**Grounding (verified this run).** `CustomPreset { name, preamp: f32, bands: [f32; BAND_COUNT] }`
(`src/equalizer.rs`) is what the settings file's `eq_custom_preset=<name>:<preamp>,<band1>,…,<band10>`
lines parse into (`src/settings/text/keys.rs`: name trimmed, `CustomPreset::from_curve` applies
`clamp_gain` over the preamp and every band). The accessor is `Settings::eq_custom_presets()`
(`src/settings/fields.rs`). The saved-name match rule is case-insensitive, first match wins —
the same rule `delete_preset_name_is_saved` (`src/cli/mod.rs`, `eq_ignore_ascii_case`) and the
server-side `delete_preset_by_name` apply. The line shapes are `eq_state_text`'s (`src/cli/mod.rs`):
`preset <name>`, `preamp {preamp} dB`, then `band {n} {gain} dB` numbered 1–10, every gain in
the f32 `Display` format the file's `eq_preamp=`/`eq_band_*` lines use, so printed values
round-trip with the file text. The refusal builders are the private `unknown_name_text` (the
`nostalgia: <flag> takes <thing>, not <value>?…` line plus `error_text`'s
`Try 'nostalgia --help' for more information.` line) behind wrappers like
`delete_preset_unknown_name_text(value, customs)`; the free-text argument rule is
`free_text_argument_text` behind `delete_preset_argument_text`. The local-diagnostic pattern is
the merged `--print-eq`/`--print-eq-presets` arms (`src/main.rs`): one read-only
`FileStore::load_from_environment()` load, no window, sign-in, socket contact, or settings
write. Grepped `src/`, `docs/`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and
`BUGS-FIXED.md` for a preset-curve print: the only hits are the finished `--print-eq` /
`--print-eq-presets` entries and `--delete-preset`'s name guard — nothing planned, open, or
done prints a saved preset's stored curve.

**Output contract.**
- A name matching a saved custom (case-insensitive, first match wins): print, on stdout,
  `preset <name>` (the stored spelling of the saved name), `preamp <preamp> dB`, then
  `band 1 <gain> dB` … `band 10 <gain> dB` — eleven terminated lines, every gain in the f32
  `Display` format the settings writer uses. Exit 0, nothing on stderr beyond the loader's own
  reports.
- The settings loaded and the name matches no saved custom: print, on stderr, the
  `unknown_name_text` refusal — `--print-preset takes a saved preset name, not "<name>"` plus
  the `; did you mean "<nearest>"?` suffix when a saved custom name is within
  `MAX_SUGGESTION_DISTANCE`, and the `Try 'nostalgia --help' for more information.` line — then
  exit 2. Nothing on stdout.
- The settings did not load (no path resolves, the file is missing, or the load failed): the
  same refusal with no suggestion — no custom can confirm the name — then exit 2. The loader's
  own stderr reports (the missing-file case is silent) stand as they are.
- `--print-preset` with no value, or a whitespace-only or control-character-bearing value: the
  shared free-text argument error (`--print-preset needs a preset name` / the not-usable form),
  exit 2; a second argument is `ExtraArgument`, exit 2 — the same shapes as `--delete-preset`'s.

**Approach.** Follow the waiting `--print-list` entry's shape and the merged near-miss refusal
builders:
- `src/cli/mod.rs` — a `PrintPreset(String)` variant and a `PrintPresetArgument(Option<String>)`
  variant beside the print variants in `CliAction`; one pure helper beside `eq_state_text`
  that, given the loaded customs and the typed name, yields either the matched curve's eleven
  lines or the refusal text (a `Result<String, String>` or an equivalent small shape — the tests
  below pin the outcomes, not the shape), and a `print_preset_name_is_saved`-shaped first-match
  lookup beside `delete_preset_name_is_saved`.
- `src/cli/errors.rs` — a `print_preset_unknown_name_text` wrapper over the shared
  `unknown_name_text` beside `delete_preset_unknown_name_text` (flag `--print-preset`, thing
  `a saved preset name`, candidates the saved customs' names in stored order), and a
  `print_preset_argument_text` over `free_text_argument_text` beside
  `delete_preset_argument_text`.
- `src/cli/parse.rs` — a `"--print-preset"` arm beside `"--print-list"`'s (once that lands) or
  the other local-flag arms: a small sibling composing the same `trimmed_remote_argument`/
  `extra_or` helpers but building `CliAction::PrintPreset(name)` / `PrintPresetArgument`
  instead of a wire command (`free_text_action` builds `CliAction::Remote` successes only —
  unlike `--delete-preset`, which is remote).
- `src/main.rs` — a `PrintPreset` arm beside `PrintEq`: one read-only load, then print the
  curve or `eprintln!` the refusal and `std::process::exit(2)` — the same exit-2 mechanism as
  the `--delete-preset` refusal arm and the argument-error arms.
- `src/cli/help.rs` — a `HELP_TEXT` line in the local block beside `--print-eq-presets`:
  `--print-preset <name>   Print one saved preset's curve and exit`, aligned with its neighbors;
  the `<name>` placeholder matches the value flags' convention.
- `src/cli/inventory.rs` — `"--print-preset"` joins the `local_only` array in
  `the_parser_and_wire_protocol_name_the_same_commands` (no wire command exists for it).
- `docs/invariants.md` — `## Command line`: a `--print-preset` sentence following the
  `--print-eq`/`--print-eq-presets` documentation, and `--print-preset` added to the local-only
  enumeration in the parser↔wire cross-check guarantee.
- `README.md` — the Usage section's print-flags sentence gains
  `nostalgia --print-preset <name>` prints one saved preset's curve.
- `docs/usage.md` — the section documenting `--print-eq`/`--print-eq-presets` gains a paragraph
  stating the eleven-line output, the case-insensitive first-match rule, and the two refusal
  outcomes with their exit codes.
- `src/cli/tests.rs` — tests beside `print_eq_flag_prints_the_saved_eq_state`.

**Acceptance criteria.**
1. Given a settings file carrying `eq_custom_preset=Warm:2,1,0,-1,0,2,3,0,-2,-3,0` and
   `eq_custom_preset=Bright:0,4,3,0,-2,-3,0,1,2,3,4`, `nostalgia --print-preset Warm` prints
   exactly `preset Warm\npreamp 2 dB\nband 1 1 dB\nband 2 0 dB\nband 3 -1 dB\nband 4 0 dB\nband 5 2 dB\nband 6 3 dB\nband 7 0 dB\nband 8 -2 dB\nband 9 -3 dB\nband 10 0 dB\n` and
   exits 0 with nothing on stderr; `--print-preset warm` prints the same curve — the match is
   case-insensitive like `delete_preset_name_is_saved` — and `--print-preset Bright` prints
   Bright's own eleven lines. A fixture with two `eq_custom_preset=Warm:` lines shows the first
   line's curve: first match wins.
2. Given the same file, `nostalgia --print-preset Warmm` writes nothing to stdout, prints on
   stderr the two-line refusal `nostalgia: --print-preset takes a saved preset name, not
   "Warmm"; did you mean "Warm"?` + the `Try 'nostalgia --help'…` line, and exits 2 — a wrong
   band number, a swapped preamp/band order, or a case-sensitive match fails this.
3. Given no settings file (or an unreadable one), `nostalgia --print-preset Warm` prints the
   refusal with no `did you mean` suffix (no candidates), exits 2, and the loader's own stderr
   reports stand — the flag adds nothing of its own.
4. `nostalgia --print-preset` with no value, `--print-preset "  "`, and `--print-preset Warm
   extra` print the shared free-text argument error and the extra-argument error respectively,
   each exiting 2 — the same shapes `--delete-preset` already produces for its bad arguments.
5. `--help` lists `--print-preset`, and README.md and docs/usage.md name it — the repo_hygiene
   doc scans pass.
6. `the_parser_and_wire_protocol_name_the_same_commands` passes with `--print-preset` in the
   `local_only` list and the `## Command line` enumeration updated: no wire command is added,
   and the flag never contacts a socket.

**Dedupe and scope.** The flag is independent of the waiting `--print-list` and `--print-keys`
entries: it reads saved custom eq curves, not playlists or keyboard overrides, and its edits
land beside (never on) theirs in the shared files. Out of scope: printing built-in preset
curves (their names are constants, not user data — `--print-eq` already shows the applied
state), any change to `--print-eq`/`--print-eq-presets`/`--delete-preset` or the save-preset
handlers, and any wire command.

**Size.** Roughly 150–200 lines including tests: two `CliAction` variants, one outcome helper
and one first-match lookup, two errors.rs wrappers, the parse arm, the main arm, one HELP_TEXT
line, one inventory entry, three documentation edits, and three or four pinned tests. The line
format, match rule, refusal texts, and exit codes are all fixed above; no design question is
left open for the implementer.

## Done
