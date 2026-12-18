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

### Add a `--print-recently-played` flag that prints the saved Recently Played song ids and exits (planned 2026-12-18 by the plan role)

**Goal.** `nostalgia --print-recently-played` prints the signed-out Recently Played list's saved
song ids — one per line on stdout, in stored order (newest first, the order the Recently Played
view shows) — and exits 0 without opening a window. It joins the collection-printer family
(`--print-lists`, `--print-bookmarks`, `--print-notes`, `--print-keys`): the settings file stores
the list as one `recently_played=<id>,<id>,…` line (src/settings/text/encode.rs), the loader
parses it through `parse_recently_played` (src/settings/text/keys.rs), and no local flag reads it
back today. It is distinct from the `recently-played` word `--view` accepts and that
`--print-views` prints — a vocabulary word for a browse view, not this saved list.

**Output decision (settled here; no design question left).** The saved ids print one per line,
newest first, exactly as stored — the `--print-list` shape for a list's ids, minus the name
argument. With no settings loaded — no path resolves, or the file is missing, unreadable, or timed
out — or with the `recently_played=` line missing, empty, or all-empty tokens, the flag prints
nothing: the family's empty case (`saved_bookmark_urls_text` in src/cli/print.rs), not a refusal
and not an empty line. The loader skips and reports a malformed line on its own stderr and leaves
the field alone, and caps the kept ids at the newest `RECENTLY_PLAYED_LIMIT` (512,
src/settings/text/mod.rs); the flag reuses those loader reports and the capped field as they are
and adds no filtering or reordering of its own — per the family's L5 rule, no criterion promises
silence beyond the missing-file case.

**Approach.** One local-only print flag, the `--print-bookmarks` shape:

1. Renderer: add `#[must_use] pub fn saved_recently_played_ids_text(settings:
   Option<&crate::settings::Settings>) -> String` in src/cli/print.rs beside
   `saved_bookmark_urls_text`: a `Some` settings render `lines_text(settings.recently_played())`
   — the accessor already exists in src/settings/fields.rs, so no settings code changes — and the
   `None` arm renders the empty string. The ids are kept verbatim by the loader, so the shared
   `lines_text` renderer's terminal escape is what keeps a control-bearing id off the terminal
   raw, exactly as `--print-list`'s id renderer relies on it. Pure in the loaded settings, so the
   wording is testable without touching the environment or the filesystem.
2. `src/cli/mod.rs`: add `CliAction::PrintRecentlyPlayed` beside `PrintBookmarks`.
3. `src/cli/parse.rs`: a `"--print-recently-played"` arm beside the `"--print-bookmarks"` arm;
   no short form, no value; a second argument is the shared unit-flag `ExtraArgument` refusal,
   never `Unrecognized`.
4. `src/cli/dispatch.rs`: a `PrintRecentlyPlayed` arm beside `PrintBookmarks`: the same read-only
   `settings::file_store::FileStore::load_from_environment()` load, `print!` of
   `cli::saved_recently_played_ids_text(settings.as_ref())`, `return Ok(())`. No window, sign-in,
   socket contact, or settings write.
5. `src/cli/inventory.rs`: add `"--print-recently-played"` to the `local_only` array in
   `the_parser_and_wire_protocol_name_the_same_commands` — the flag has no wire command, and the
   cross-check test fails without the entry.
6. `src/cli/tests.rs`: a parse test beside the `--print-bookmarks` parse test pinning
   `--print-recently-played` to `CliAction::PrintRecentlyPlayed` and
   `["--print-recently-played", "extra"]` to `ExtraArgument { flag:
   "--print-recently-played", extra: "extra" }`; and pure renderer tests beside
   `saved_bookmark_urls_text_lists_every_url_one_per_line_in_saved_order` pinning: a settings
   whose `recently_played` field holds ids in stored order render them one per line in that
   order; an empty field and `None` each render the empty string.
7. `tests/print_saved_state_diagnostic.rs`: add a `recently_played=song-7,song-3\n` line to the
   saved-state fixture file and a case pinning `--print-recently-played` to
   `song-7\nsong-3\n` on stdout with empty stderr and exit 0; and add the flag to the
   no-settings-file test's four-collection-printers loop, pinning the empty stdout.
8. Docs in the same change: a `HELP_TEXT` line beside the other `--print-*` lines (src/cli/help.rs);
   the README.md Usage list beside `--print-bookmarks`; the docs/usage.md local-flag paragraph
   beside `--print-bookmarks`, wording the flag apart from the `recently-played` browse view and
   `--print-views`; and the docs/invariants.md `## Command line` section — the flag joins the
   parser/wire cross-check enumeration sentence, gains a paragraph beside the `--print-bookmarks`
   paragraph, and its test name joins the section's pinned-test list. The
   `src/repo_hygiene/cli_docs.rs` scans pass.

**Dedupe and scope.** Grepped `src/`, `tests/`, `docs/`, README.md, PLANS.md, PLANS-DONE.md, and
BUGS-FIXED.md for `print-recently-played`, `PrintRecentlyPlayed`, and
`saved_recently_played`: zero hits outside this entry. The waiting `--print-library-view` entry and
the pending `--print-playlist-window-shade` / `--print-eq-panel` / `--print-library-panel` /
`--print-visualizer-mode` entries cover other saved values; the finished `--print-views` prints the
`--view` vocabulary (including the `recently-played` word) and reads no file. The waiting entries
share the `local_only` array, `HELP_TEXT`, `parse.rs`, `dispatch.rs`, and the doc sentences —
conflicts likely, resolutions one array entry and one doc line each; this entry comes last in the
queue, so the merges are sequential. The `recently_played=` loader, encoder, cap, and the
Recently Played browse view are unchanged, and no settings, snapshot, or UI code changes.

**Files touched.** `src/cli/print.rs` (one renderer function), `src/cli/mod.rs`,
`src/cli/parse.rs`, `src/cli/dispatch.rs`, `src/cli/inventory.rs` (one list entry),
`src/cli/tests.rs` (parse and renderer tests), `tests/print_saved_state_diagnostic.rs` (one fixture
line, one case, one loop entry), `src/cli/help.rs`, README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file whose `recently_played=` line is `song-7,song-3`, `nostalgia
   --print-recently-played` with that file prints exactly `song-7\nsong-3\n` on stdout — newest
   first, the stored order — nothing on stderr, and exits 0. No window opens and no socket is
   contacted.
2. Given no settings file (a path nothing writes), the flag prints nothing on stdout with empty
   stderr and exits 0 — the family's empty case. Given a file with no `recently_played=` line, or
   an empty one, the same empty stdout and exit 0. Given a hand-edited all-empty-token line, the
   field keeps whatever it held (or stays empty), the flag exits 0, and stderr is not empty: the
   loader's own report for the skipped line stands.
3. Given any arguments, the flag takes no value: a second argument is reported as an unexpected
   argument naming both the flag and the argument, and exits 2 — the unit-flag rule the other
   print flags share.
4. The `recently-played` word `--view` accepts and `--print-views` prints is unchanged: `--print-views`
   still prints the vocabulary's bare words and reads no file; HELP_TEXT, README.md, and
   docs/usage.md name the flag apart from that view word.
5. The parser arm and its extra-argument refusal, and the renderer's saved-order and `None`/empty
   outcomes, are pinned by tests in src/cli/tests.rs; the binary outcomes by the new case and the
   extended no-file loop in tests/print_saved_state_diagnostic.rs; and
   `the_parser_and_wire_protocol_name_the_same_commands` plus the `src/repo_hygiene/cli_docs.rs`
   scans pass with the flag named in HELP_TEXT, README.md, docs/usage.md, docs/invariants.md, and
   the `local_only` array.
6. `cargo build --locked` exits 0.

### Add a `--print-library-view` flag that prints the saved library view and exits (planned 2026-12-18 by the plan role)

**Goal.** Finish readback for the last parked single-scalar library setting:
`library_view`, the top-level browse list the library reopens on at the next
launch (`LibraryView`, src/settings/library_view.rs). The
`--print-always-on-top` entry parked "library-view" among its remaining
readback gaps, and the candidates after it — shade, panel visibility,
visualizer mode — are now planned or done. This closes the gap in the
`--print-manual-advance` shape — no window, no socket contact, no settings
write. The name avoids the `--print-views` collision: `--print-views` prints
the vocabulary `--view` accepts (the `ipc::ViewName::ALL` words, the
`PrintViews` arm in src/cli/dispatch.rs), while this flag prints which of
those words the settings file actually holds. Every save writes the field
(`library_view=<key>` — src/settings/text/encode.rs's `to_text` always emits
it) and boot restores it (the loader maps the word through
`LibraryView::from_key`, src/settings/text/mod.rs).

**Output decision (settled here; no design question left open).** The flag
prints one line — `library view <word>`, the word being the file's own
`library_view=` value (`artists`, `all_songs`, `all_albums`,
`recently_added`, `recently_played`, `playlists`, `genres`, `years`,
`composers` — the words `LibraryView::key()` stores), the subject spelled
out de-hyphenated from the flag's own name the way `time display` comes from
`--print-time-display`. A saved view prints back with the word the file
carries — the `--print-time-display` rationale. No settings file, or a
missing or unusable `library_view=` line, prints `library view artists`:
`LibraryView::default()` is `Artists` (src/settings/library_view.rs's
`#[default]`), an unusable word leaves that default standing (the loader's
`from_key` arm keeps it and reports the line), so the default the next
launch resumes with prints — the `eq_state_text` no-file shape rather than
the family's empty case.

**Approach.** One local-only print flag:

1. Renderer: add `#[must_use] pub fn library_view_state_text(settings: Option<&crate::settings::Settings>) -> String`
   to src/cli/print.rs beside `time_display_state_text` — it maps
   `Some(settings)` to `format!("library view {}\n", settings.library_view().key())`
   and `None` to the same line carrying `LibraryView::default().key()`. The
   `None` arm must print the Default's word (`artists`), not a word invented
   for a missing file, and the saved arm passes every one of the nine words
   through `key()` so no word is hardcoded twice. The getter
   `Settings::library_view()` already exists (src/settings/fields.rs), so
   fields.rs is untouched. Pure in the loaded settings — no load step — so
   the wording is testable without touching the environment or filesystem.
2. Action: add the `PrintLibraryView` variant to the `CliAction` enum in
   src/cli/mod.rs beside `PrintTimeDisplay`, with a doc comment in the
   family's style ("`--print-library-view`: print the saved library view —
   the `library view <word>` line …").
3. Parse: `"--print-library-view" => CliAction::PrintLibraryView` in
   src/cli/parse.rs — the plain valueless arm beside
   `"--print-time-display"`; the `extra_or` guard gives the
   extra-argument refusal every valueless flag shares.
4. Inventory: add `"--print-library-view"` to the `local_only` list in
   `the_parser_and_wire_protocol_name_the_same_commands` (src/cli/inventory.rs)
   beside `"--print-time-display"` — the flag has no wire command;
   without the entry the parser↔wire cross-check fails.
5. Dispatch: the `cli::CliAction::PrintLibraryView` arm in src/cli/dispatch.rs
   beside `PrintTimeDisplay` — the same read-only
   `settings::file_store::FileStore::load_from_environment()` load,
   `print!("{}", cli::library_view_state_text(settings.as_ref()))`,
   `return Ok(())`. No window, sign-in, socket contact, or settings write;
   the loader's own stderr reports stand as they are.
6. Literal pin: `LibraryView`'s vocabulary has no test pinning its literal
   words — `keys_round_trip_for_every_variant` derives the expected words
   from `key()` itself, and `unknown_keys_are_none` only pins `"albums"` →
   `None`. Add a test in src/settings/library_view.rs's tests module that
   asserts each variant's exact stored word against the nine literals above;
   a renamed word fails it.
7. Docs: the HELP_TEXT line in src/cli/help.rs beside the
   `--print-time-display` line ("Print the saved library view and exit"),
   keeping the file's column alignment; the README.md Usage print-flags
   sentence beside `--print-time-display`; the docs/usage.md print-flag
   paragraph; and docs/invariants.md — add `"--print-library-view"` to the
   local-only exception enumeration in the parser↔wire cross-check
   paragraph, plus a paragraph in the print-flag section in the
   `--print-time-display` paragraph's style naming the flag and its outcome.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/cli/print.rs`,
`src/cli/inventory.rs`, `src/cli/help.rs`, `src/cli/dispatch.rs`,
`src/cli/tests.rs`, `src/settings/library_view.rs`,
tests/print_saved_state_diagnostic.rs, `README.md`, `docs/usage.md`,
`docs/invariants.md`.

**Coordination.** The in-flight `--print-playlist-window-shade` and
`--print-eq-panel`/`--print-library-panel` entries and the pending
`--print-visualizer-mode` plan edit the same anchors (the `local_only`
array, help.rs, parse.rs, dispatch.rs arms, doc sentences). Anchor every
edit on the `--print-time-display` neighbors above so the merges compose;
this entry appends at the `## Planned`-end spot, so an ordering-only
conflict is possible and both entries survive.

**Acceptance criteria.**

- `nostalgia --print-library-view` with a saved `library_view=all_songs`
  prints `library view all_songs` on one line and exits 0; a saved
  `library_view=playlists` prints `library view playlists` — a saved view
  prints back with the file's own word, not a rendered synonym.
- With no settings file, or with the `library_view=` line missing, the flag
  prints `library view artists` and exits 0 — the default the next launch
  resumes with; the loader's missing-file silence stands, with no new stderr
  promise.
- A hand-edited unusable word (say `library_view=albums`) prints
  `library view artists`; the loader's own stderr report for the line stands,
  naming the unusable value.
- A trailing token after the flag is the extra-argument error every other
  valueless flag reports (exit 2); the flag contacts no socket, opens no
  window, and writes no settings file.
- The renderer is pinned by pure tests beside the `--print-time-display`
  renderer tests in src/cli/tests.rs: `None` prints `library view artists`,
  and a settings carrying each of the nine views — set through
  `Settings::set_library_view` — prints `library view` followed by that
  view's literal word, so a renderer that hardcodes, swaps, or mistranslates
  a word fails; the parser arm, including the extra-argument refusal, is
  pinned there too.
- The literal-pin test in src/settings/library_view.rs fails if any variant's
  stored word changes.
- The binary end-to-end cases extend tests/print_saved_state_diagnostic.rs
  following the `--print-time-display` cases (`common::scratch_dir` and
  `common::run`): a scratch file carrying `library_view=all_songs` sees
  `library view all_songs` on stdout, an empty stderr, and exit 0 — a
  default-rendering bug prints `artists` and fails; a missing file sees
  `library view artists`; `library_view=abc` sees `library view artists` on
  stdout and the loader's report on stderr.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's
  cross-check enumeration names the flag and its print-flag section
  describes the outcome.
- `cargo build --locked` exits 0.

### Add a `--print-current-track` flag that prints the saved current-track id and exits (planned 2026-12-18 by the plan role)

**Goal.** Give the saved `current_track=` line — the last-played track id
that every save writes and the next launch resumes from (`Settings`'s
`current_track` field, carried through `src/settings/snapshot.rs`) — a
readback flag in the `--print-title-format`/`--print-skin` shape:
`nostalgia --print-current-track` prints the saved id on one line and exits
0, reading the settings file offline — no window, no sign-in, no socket
contact, no settings write. This is distinct from the live `--now-playing`
remote query, which needs a running player and answers from its state; this
flag answers from the file alone.

**Approach.**
1. Accessor: `pub fn current_track(&self) -> Option<&str>` in
   src/settings/fields.rs beside `title_format`, mirroring it (`#[must_use]`,
   `as_deref`, a family-style doc comment: the player-owned last-played track
   id, carried through the snapshot and restored at boot). The field is
   private and only in-module tests read it today, so this accessor is the
   seam the flag uses.
2. src/cli/mod.rs: a `PrintCurrentTrack` variant with a family-style doc
   comment at the end of the print-variant group, after `PrintLibraryPanel`.
3. Parse: `"--print-current-track" => CliAction::PrintCurrentTrack` in
   src/cli/parse.rs appended after the last print arm; the `extra_or` guard
   keeps a trailing token an extra-argument report.
4. Dispatch: an arm after the `PrintSkin` arm in src/cli/dispatch.rs doing
   the same read-only `FileStore::load_from_environment()` load and printing
   `cli::saved_setting_value_text(settings.as_ref().and_then(|s| s.current_track()))`.
   The loader keeps the id verbatim (its `non_empty` rule), so the shared
   renderer's `escape_terminal_text` escape is the guard against a hand-edited
   control character, exactly as for `--print-skin`. No new renderer.
5. Inventory: `"--print-current-track"` joins the `local_only` list in
   src/cli/inventory.rs beside `"--print-library-panel"` — a local-only flag,
   and `the_parser_and_wire_protocol_name_the_same_commands` requires it
   there.
6. HELP_TEXT: a line in src/cli/help.rs after `--print-skin` — "Print the
   saved current-track id and exit" — at the existing description column.
7. Docs: a README Usage print-flags sentence; a docs/usage.md paragraph
   beside `--print-skin`; docs/invariants.md — the flag joins the
   cross-check enumeration and the print-flag section beside the
   `--print-title-format`/`--print-skin` paragraph. The
   `src/repo_hygiene/cli_docs.rs` scans cover the docs.
8. Coordination: the in-flight `--print-visualizer-mode` and
   `--print-library-view` entries and the pending `--print-recently-played`
   plan edit the same inventory/help/parse/dispatch/doc anchors; append
   after the existing entries so the merges compose — each conflict is one
   array entry and one doc line.

**Acceptance criteria.**
- `nostalgia --print-current-track` with a saved `current_track=song-7`
  prints `song-7` followed by one newline on stdout, an empty stderr, and
  exit 0.
- With no settings file, no `current_track=` line, or an empty value, stdout
  is empty — no empty line — and exit 0: the family's empty case, not a
  refusal. The loader's own stderr reports for a malformed or unreadable
  file stand as they are.
- A hand-edited `current_track=` line carrying control characters never
  reaches the terminal raw: the renderer's escape prints the value
  debug-escaped.
- `--print-current-track extra` prints the same extra-argument usage error
  and exit 2 as the other unit print flags.
- The flag opens no window, contacts no socket, and writes no settings file.
- The parser arm is pinned in src/cli/tests.rs mirroring
  `print_title_format_flag_prints_the_saved_title_format`: the bare flag
  parses to `CliAction::PrintCurrentTrack`, and a trailing token yields
  `CliAction::ExtraArgument` naming the flag and the token.
- The binary end-to-end cases extend tests/print_saved_scalars_diagnostic.rs:
  a scratch file's fixture gains a `current_track=song-7` line and the case
  list gains `("--print-current-track", "song-7\n")`, so an arm that reads
  another field's value fails; the flag joins the no-file empty-case loop.
- HELP_TEXT, README.md, and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's
  cross-check enumeration names the flag and its print-flag section
  describes the outcome.
- `cargo build --locked` exits 0.

## Done
