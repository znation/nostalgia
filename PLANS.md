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
and not an empty line. The `recently_played` loader arm emits no reports: blank or all-empty id
tokens skip silently, an empty or all-empty line leaves the field at its default empty list
(pinned by `from_text_keeps_an_all_empty_recently_played_value_silent`,
src/settings/tests/parse_reports.rs), and `parse_recently_played` (src/settings/text/keys.rs)
keeps surviving ids verbatim, capped at the newest `RECENTLY_PLAYED_LIMIT` (512,
src/settings/text/mod.rs). The flag reuses that capped field as it is and adds no filtering or
reordering of its own; because the field's arm emits no reports, every empty-case criterion below
observes empty stderr — a file damaged in some other field still reports that damage, as the
loader always has.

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
   an empty one, the same empty stdout and exit 0. Given a hand-edited all-empty-token line
   (`recently_played=,,`), the field keeps whatever it held (or stays empty —
   `parse_recently_played` only assigns when ids survive), the flag prints nothing with empty
   stderr and exits 0: the loader's silence for this field stands, like the missing-line and
   empty-line cases, and the empty-field renderer test pins the stdout outcome.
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

## Done
