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

### Add a `--print-eq` flag that prints the saved equalizer state and exits (planned 2026-12-17 by the plan role)

**Goal.** Give the command line a way to read back the equalizer state Nostalgia persists —
on/off, AUTO, the selected preset name, the preamp, and all ten band gains — without launching
the player. `--print-eq-presets` lists only preset names; today nothing on the CLI shows the
curve `--eq-band`, `--eq-preamp`, or `--eq-preset` produces.

**Approach.** Follow the landed `--print-lists`/`--print-bookmarks` pattern exactly: a
local-only flag, no wire command, that loads the resolved settings file read-only with
`FileStore::load_from_environment()` (no window, sign-in, socket contact, or settings write),
renders it, prints it to stdout, and exits 0.

The output contract — exactly fourteen lines, in this order:

```
eq on|off
auto on|off
preset <name>|none
preamp <g> dB
band <n> <g> dB   (n = 1..=10)
```

- Bands are numbered 1–10, matching `--eq-band <1-10>` and the GUI; the file's `eq_band_0`..
  `eq_band_9` lines are 0-based, so the helper prints index + 1.
- `<g>` uses the same f32 `Display` format the settings writer's `eq_preamp=`/`eq_band_*` lines
  use (`format!("{}", gain)` in `src/settings/text/encode.rs`), so the printed values round-trip
  with the file text.
- `preset none` when no built-in preset name is persisted — a saved custom curve stores an empty
  `eq_preset=` value, and the bands still show that curve's gains.
- With no settings file, or with an eq key missing or malformed (the loader skips malformed lines
  and missing entries fall back to defaults), print the default state the next launch resumes
  with: `eq off`, `auto off`, `preset none`, `preamp 0 dB`, `band 1 0 dB` … `band 10 0 dB`.
- The flag adds nothing to stderr itself; the loader's own stderr reports for a malformed or
  unreadable file stand as they are — the same contract as `--print-lists`.

**Files touched.**
- `src/cli/mod.rs` — a `PrintEq` variant beside `PrintLists` in `CliAction`; a
  `pub fn eq_state_text(settings: Option<&Settings>) -> String` beside `saved_list_names_text`
  (`None` renders the default state).
- `src/cli/parse.rs` — a `"--print-eq" => CliAction::PrintEq` arm beside the `--print-lists` arm.
- `src/main.rs` — a `PrintEq` arm beside the `PrintLists` arm: load, `print!` the text, return.
- `src/cli/help.rs` — a `HELP_TEXT` line beside `--print-lists`, aligned with its neighbors:
  `--print-eq` … `Print the saved equalizer state and exit`.
- `src/settings/fields.rs` — getters for the private EQ fields (`eq_enabled`, `eq_auto`,
  `eq_preamp`, `eq_bands`, `eq_preset` in `src/settings.rs`), in the style of the existing
  `saved_playlists()`/`eq_custom_presets()` getters.
- `src/cli/inventory.rs` — `"--print-eq"` joins the `local_only` array in
  `the_parser_and_wire_protocol_name_the_same_commands` (no wire command exists for it).
- `docs/invariants.md` — `## Command line`: a `--print-eq` sentence following the
  `--print-lists`/`--print-bookmarks` documentation, and `--print-eq` added to the local-only
  enumeration in the parser↔wire cross-check guarantee.
- `README.md` — the Usage section's print-flags sentence gains
  `nostalgia --print-eq` prints the saved equalizer state.
- `docs/usage.md` — the section documenting `--print-lists`/`--print-bookmarks`/`--print-eq-presets`
  (just before `## Remote control`) gains a paragraph stating the exact fourteen-line format, the
  1-based band numbering, and the missing-file default.
- `src/cli/tests.rs` — tests beside `print_lists_flag_prints_the_saved_list_names`.

**Acceptance criteria.**
1. Given a settings file carrying `eq_enabled=on`, `eq_auto=off`, `eq_preamp=3.5`,
   `eq_band_0`..`eq_band_9` set to 0.0..9.0, and `eq_preset=Rock`, `nostalgia --print-eq` prints
   exactly `eq on`, `auto off`, `preset Rock`, `preamp 3.5 dB`, `band 1 0 dB`, …, `band 10 9 dB`
   — band *n* shows the file's `eq_band_{n-1}` value, so an off-by-one band mapping fails this —
   and exits 0.
2. Given no settings file, the command prints `eq off`, `auto off`, `preset none`, `preamp 0 dB`,
   `band 1 0 dB` … `band 10 0 dB`, exits 0, and the flag itself writes nothing to stderr.
3. Given a file whose `eq_band_3=` value is `NaN` (a malformed line the loader skips), the output
   shows `band 4 0 dB` while the other bands show the file's values, and the loader's stderr
   report stands.
4. `--help` lists `--print-eq`, and README.md and docs/usage.md name it — the repo_hygiene
   `cli_docs` scans pass.
5. `the_parser_and_wire_protocol_name_the_same_commands` passes with `--print-eq` in the
   `local_only` list and the `## Command line` enumeration updated: no wire command is added, and
   the flag never contacts a socket.

**Size.** Roughly 200–250 lines including tests: one text helper, five getters, the
parser/dispatch/help wiring, one inventory list entry, three documentation edits, and three
pinned tests. The output format, band numbering, gain format, and missing-file behavior are all
fixed above; no design question is left open for the implementer.

### Add a `--print-notes` flag that lists the saved per-song notes and exits (planned 2026-12-17 by the plan role)

**Goal.** `nostalgia --print-notes` prints every saved per-song note — one line per note as
`<song-id>: <note>` — and exits 0 without opening a window, signing in, or contacting a running
player. Notes are the last saved user-content collection with no CLI read: saved lists already
have `--print-lists`, stream bookmarks `--print-bookmarks`, the equalizer state the waiting
`--print-eq` entry; the per-song notes the File info panel's `Edit note` box writes (the file's
`note-<song-id>=<one line>` rows, restored at launch into `AppState::notes`) surface nowhere
outside the panel, so today no script can ask which songs carry notes or what they say. Like
`--print-lists` this is a local-only diagnostic: it reads the resolved settings file directly,
with no session library, so a note prints under the song id the file itself keys it by.

**Grounding (verified this run).** The notes live in `Settings`' private field
`notes: Arc<BTreeMap<String, String>>` (`src/settings.rs`), so a getter is needed in
`src/settings/fields.rs`, styled after `saved_playlists()` and `bookmarks()` — name it
`saved_notes()` returning `&BTreeMap<String, String>`. The loader fills the map from the file's
`note-` rows in `src/settings/text/mod.rs` via `parse_note` (`src/settings/text/keys.rs`): an
empty id or empty value is skipped and reported, every other id and value is kept verbatim, and a
repeated id is the later row; the map is a `BTreeMap`, so the loaded order is song-id order. The
family shape is the finished `--print-lists`/`--print-bookmarks` entries: a `CliAction` variant in
`src/cli/mod.rs` beside `PrintBookmarks`, a pure text helper beside `saved_bookmark_urls_text`, a
no-value parse arm in `src/cli/parse.rs` beside the `--print-bookmarks` arm, and a `src/main.rs`
arm beside `PrintBookmarks` doing the read-only `FileStore::load_from_environment()` load and
`print!`ing the helper's text. `--print-notes` joins the `local_only` array in the
`the_parser_and_wire_protocol_name_the_same_commands` test in `src/cli/inventory.rs` (the test's
`accepted()` scans the parser source, so the parse arm feeds it automatically) — no wire command
is added. `HELP_TEXT` in `src/cli/help.rs` gains a line beside `--print-bookmarks` with the same
description-column alignment as `--print-lists` (both flags are 13 characters): `Print the saved
song notes and exit`.

**Files touched.**

- `src/cli/mod.rs` — the `PrintNotes` `CliAction` variant beside `PrintBookmarks`, and
  `saved_notes_text(settings: Option<&crate::settings::Settings>) -> String` beside
  `saved_bookmark_urls_text`: one `<song-id>: <note>` line per map entry in the map's id order,
  empty for `None` or no notes. Values render as the loaded map holds them — the helper adds no
  filtering of its own, so the loader's `parse_note` skip-and-report rules stand exactly as they
  are (L5: beyond the missing-file case this prints the loader's stderr reports, not silence).
- `src/cli/parse.rs` — a `"--print-notes" => CliAction::PrintNotes` arm beside the
  `--print-bookmarks` arm; the flag takes no value and shares every unit flag's trailing-argument
  rule.
- `src/main.rs` — a `PrintNotes` arm beside `PrintBookmarks`: the same read-only
  `FileStore::load_from_environment()` load, `print!` of `cli::saved_notes_text`, exit 0; the
  comment mirrors the `PrintBookmarks` arm's read-only-load contract.
- `src/settings/fields.rs` — the `saved_notes()` getter beside `bookmarks()`.
- `src/cli/help.rs` — the `HELP_TEXT` line above.
- `src/cli/inventory.rs` — `"--print-notes"` joins the `local_only` array beside
  `"--print-bookmarks"`.
- `README.md` — a Usage sentence beside the `--print-bookmarks` one.
- `docs/usage.md` — a paragraph beside the `--print-bookmarks` paragraph (just before
  `## Remote control`): what it prints, the id order, and the empty/failure behavior.
- `docs/invariants.md` — `## Command line`: a `--print-notes` sentence following the
  `--print-bookmarks` documentation, and `--print-notes` added to the local-only enumeration in
  the parser↔wire cross-check guarantee.
- Tests in `src/cli/tests.rs` beside `print_bookmarks_flag_prints_the_saved_bookmark_urls` and
  `saved_list_names_text_lists_every_name_one_per_line_in_stored_order`.

**Acceptance criteria.**

1. Given a readable settings file whose `note-` rows are `note-song-2=Buy this one` and
   `note-song-10=Second note`, `nostalgia --print-notes` prints exactly
   `song-10: Second note\nsong-2: Buy this one\n` on stdout — the loaded `BTreeMap`'s id order,
   so `song-10` before `song-2` — and exits 0. The command opens no window, contacts no socket,
   and writes no settings.
2. Given no settings file — or a file with no `note-` rows, or no resolvable path — the command
   prints nothing and exits 0, the same empty contract as `--print-lists`. A malformed or
   unreadable file still prints the loader's own stderr report (the one the launch prints) and
   the command still exits 0.
3. The flag takes no value: `nostalgia --print-notes extra` reports the extra-argument error and
   exits 2 like every other unit flag, and
   `the_parser_and_wire_protocol_name_the_same_commands` passes with `--print-notes` in the
   `local_only` list and the `## Command line` enumeration updated: no wire command is added and
   the flag never contacts a socket.
4. `--help` lists `--print-notes`, and README.md and docs/usage.md name it — the repo_hygiene
   `cli_docs` scans pass.

**Dedupe and scope.** No Planned entry, pending change, or finished plan adds it: `print-notes`/
`PrintNotes` appears nowhere in the tree or archives, and the waiting `--print-eq` entry prints
the equalizer state, a different collection. Out of scope: resolving song ids to titles (the flag
has no session library; the id is the file's own key and the File info panel is the place titles
meet notes), any change to note editing, cap, or save rules, and any wire-command variant (the
family's precedent is local-only reads of the file).

**Size.** Roughly 90–130 lines including tests: one enum variant, one parse arm, one pure text
helper, one settings getter, one main arm, one HELP_TEXT line, one inventory entry, four
documentation lines, and three tests — the shape of the finished `--print-bookmarks` entry. No
design question is left open: the flag name, the `<song-id>: <note>` format, the id order,
stdout, exit 0, and the empty/failure behavior are fixed above.

**Build note.** The waiting `--print-eq` entry also touches `src/cli/inventory.rs`'s `local_only`
array, `src/cli/help.rs`, `src/main.rs`, README.md, docs/usage.md, and docs/invariants.md. If it
merges first, this entry's edits land beside its `--print-eq` lines; the two never edit the same
line, and the append/insert ordering is tumwater's merge call.

## Done
