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

### Add a `--print-bookmarks` flag that lists the saved stream bookmark URLs and exits (planned 2026-12-17 by the plan role)

**Goal.** Stream bookmarks — the URLs the Play URL panel's `Bookmark` button and the remote
`bookmark` command save — surface only by opening the BOOKMARKS panel. `--print-lists` and
`--print-eq-presets` already print the saved lists and preset names without opening a window, and
bookmarks are the one saved collection the local diagnostic family does not cover. Add
`--print-bookmarks`: it prints every saved bookmark URL — one per line on stdout, in saved order,
oldest first — and exits without opening a window, signing in, or contacting a running player, in
the same shape as `--print-lists`: a read-only settings load, exit 0 in every outcome, a missing
file printing nothing, and a malformed file carrying only the loader's own stderr report.

**Ground truth verified this run.** Bookmarks are `bookmarks: Vec<String>` on `Settings`
(`src/settings.rs`), one `bookmark=<url>` line each in the settings file, bounded by
`MAX_BOOKMARKS` (256) and `MAX_BOOKMARK_URL_BYTES` (2048); `Settings::bookmarks()`
(`src/settings/fields.rs`) returns the saved stream URLs "in saved order, oldest first, including
URLs never played". The loader skips and reports an empty-value line and a control-character line,
so the saved list holds only usable URLs — `bookmarks_round_trip_in_saved_order` and
`a_bookmark_line_with_a_control_character_is_skipped_and_reported`
(`src/settings/tests/bookmarks.rs`) pin the saved-order round trip and the skip rules — so the new
flag is a pure renderer of the stored list with no filtering of its own. The template is the
finished `--print-lists`: the `PrintLists` arm in `src/main.rs` resolves
`FileStore::environment_path()` and loads with `FileStore::at(path).load()`, then prints
`cli::saved_list_names_text(settings.as_ref())` (`src/cli/mod.rs`); its parse arm sits beside
`"--print-lists" => CliAction::PrintLists` (`src/cli/parse.rs`); the flag is one entry in the
`local_only` array of `the_parser_and_wire_protocol_name_the_same_commands`
(`src/cli/inventory.rs`) beside `--help`, `--version`, `--settings-path`, `--print-lists`, and
`--print-eq-presets`; `HELP_TEXT` (`src/cli/help.rs`) carries a line in its local-flags block;
README.md and docs/usage.md each name the flag in their CLI paragraphs; and the doc scans
`the_readme_documents_the_cli_flags`, `the_help_text_documents_the_cli_flags`, and
`the_usage_reference_documents_the_cli_flags` (`src/repo_hygiene/cli_docs.rs`) plus
`the_parser_and_help_text_name_the_same_flags` (`src/cli/inventory.rs`) require every flag named in
all three docs. docs/invariants.md `## Command line` pins the local-only list sentence, the
`--print-lists` guarantee, and the `print_lists_flag_prints_the_saved_list_names` and
`saved_list_names_text_lists_every_name_one_per_line_in_stored_order` tests under `Pinned by`.
Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, README.md, docs/usage.md, and `src/` for
a bookmark-printing flag (`print-bookmark`, `print_bookmark`, `PrintBookmark`, "bookmark URL",
"bookmark names"): the hits are the finished `--bookmark <url>`, `--delete-bookmark <url>`,
`--clear-bookmarks` wire-command entries and the BOOKMARKS panel entries — no planned, open, or
finished entry adds a bookmark-printing flag.

**Approach.**

1. `src/cli/mod.rs`: add `CliAction::PrintBookmarks` beside `PrintLists`; add
   `pub fn saved_bookmark_urls_text(settings: Option<&crate::settings::Settings>) -> String`
   beside `saved_list_names_text` — one URL per line in `settings.bookmarks()` order, empty for
   `None` or an empty list.
2. `src/cli/parse.rs`: a `"--print-bookmarks"` arm beside the `--print-lists` arm; no short form,
   no value, following the parser's existing unit-flag handling.
3. `src/main.rs`: a `PrintBookmarks` arm mirroring the `PrintLists` arm —
   `FileStore::environment_path().and_then(|path| FileStore::at(path).load())`,
   `print!("{}", cli::saved_bookmark_urls_text(settings.as_ref()))`, `return Ok(())` — carrying the
   same comment contract (silent resolver, read-only load, no window, sign-in, socket, or write).
4. `src/cli/inventory.rs`: add `"--print-bookmarks"` to the `local_only` array — no wire command,
   a local diagnostic like `--print-lists`.
5. `src/cli/help.rs`: a `--print-bookmarks` line in `HELP_TEXT`'s local-flags block beside the
   `--print-lists` line.
6. Docs: a sentence in README.md's usage paragraph beside `--print-lists`; a docs/usage.md
   paragraph beside the `--print-lists` paragraph carrying the same contract (saved order, exit 0,
   prints nothing when no path resolves or no bookmarks are saved, the loader's report stands on a
   malformed file); docs/invariants.md `## Command line` — name the flag in the guarantee, add it
   to the local-only-list sentence, name the new tests under `Pinned by`, and add a history line.

**Files touched.** `src/cli/mod.rs`, `src/cli/parse.rs`, `src/main.rs`, `src/cli/inventory.rs`
(one list entry), `src/cli/help.rs`, `src/cli/tests.rs` (two new tests), README.md, docs/usage.md,
docs/invariants.md.

**Acceptance criteria.**

1. Given a settings file holding two bookmarks, `nostalgia --print-bookmarks` prints the two URLs,
   one per line on stdout in saved order (oldest first), and exits 0 — no window, no sign-in, no
   socket contact, and no settings write. The URLs echo the stored values verbatim (no numbering,
   quoting, or trimming): the existing `bookmarks_round_trip_in_saved_order` test pins the
   loader's saved-order and skip rules the flag renders.
2. Given no resolvable settings path, a missing settings file, or a settings file with no saved
   bookmarks, the flag prints nothing on stdout and exits 0.
3. Given a malformed or unreadable settings file, the only stderr is the loader's own report it
   prints at launch (a missing file stays silent), the flag adds no stderr line of its own, and it
   still exits 0.
4. `nostalgia --print-bookmarks extra` exits 2 with the unexpected-argument message naming the flag
   and the argument, as every unit flag does.
5. The two new tests in `src/cli/tests.rs` (beside `print_lists_flag_prints_the_saved_list_names`
   and `saved_list_names_text_lists_every_name_one_per_line_in_stored_order`):
   `parse(&["--print-bookmarks"])` yields `CliAction::PrintBookmarks` and the trailing-argument
   case yields `ExtraArgument`; `saved_bookmark_urls_text` returns
   `"https://one.example/live\nhttps://two.example/stream\n"` for a `Settings::from_text` holding
   those two `bookmark=` lines, `""` for `None`, and `""` for `Settings::default()`.
6. `--help` lists the flag beside `--print-lists`; README.md, docs/usage.md, and `HELP_TEXT` each
   name it; the parser/wire cross-check, `the_parser_and_help_text_name_the_same_flags`, and the
   three doc scans pass with only this change's one `local_only` array entry; the existing
   print-flag and remote-command tests pass unchanged.

**Dedupe and scope.** The bookmark surface already ships as wire commands (`--bookmark <url>`,
`--delete-bookmark <url>`, `--clear-bookmarks`) and the BOOKMARKS panel — this entry adds the
local-diagnostic sibling only. Out of scope: a wire-command variant (it would need a running
player, while the family's precedent `--print-lists`/`--print-eq-presets` are local-only reads of
the file), bookmark naming (no name field exists — a bookmark is a bare URL), and any change to
the bookmark add/delete/merge rules.

**Size.** Roughly 60–90 lines including tests: one `CliAction` variant, one parse arm, one pure
text helper, a three-line main arm, one inventory list entry, one `HELP_TEXT` line, four
documentation lines, and two tests — the same shape as the finished `--print-lists` entry. No
design question is left open: the flag name, the output channel, the order, the exit code, and the
empty/failure behavior are all fixed above.

## Done
