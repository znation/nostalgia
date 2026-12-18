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

### Name a played stream by its URL instead of the synthetic `url:` id in the Now Playing bar, the window title, and `--now-playing` (planned 2026-12-18 by the plan role)

**Goal.** A successful Play URL play commits the synthetic track id
`url:<url>` (`AppleMusicService::play_url` in src/apple_music/playback/url.rs)
and never enters the known-track index, so every unknown-id naming fallback
renders the internal id raw: the Now Playing bar's marquee shows
`url:https://example.com/radio` (docs/usage.md's Play URL section documents
this shape), the `--now-playing` remote query prints the same raw id through
`WinampPlayer::now_playing_query_label`, and the iced window title falls back
to the plain `nostalgia` with no track name (docs/invariants.md "Now Playing
label"). The `url:` prefix is an internal marker — saved-list membership
refuses `url:` ids (`src/ui/handlers/save_list/append/remote.rs` and `panel.rs`)
and `playback_finished` uses it to stop at a stream's end
(`src/ui/handlers/playback/preview.rs`) — but it leaks into every
user-facing naming site. This plan makes every site that names the current
track name a `url:`-prefixed track by its URL alone: the bar shows
`https://example.com/radio`, the window title reads
`https://example.com/radio - nostalgia` with its existing mode suffixes, and
`--now-playing` prints the URL. The raw id stays the id everywhere it is data,
not display: `--print-current-track` keeps printing the saved id verbatim, the
saved `current_track=` line and the player state keep `url:<url>`, list
membership and the stream-end stop are unchanged, and the File info panel
still names no track for a stream.

**Naming decisions (settled here; no design question left).** One shared
helper strips exactly one leading `url:` prefix, and only when a non-empty
remainder follows — a bare `url:` id (unreachable through `play_url`, which
validates a non-blank https URL before commit, but constructible in state and
in tests) and every other unknown id keep their raw id, verbatim. The URL
renders as the validated string itself: no scheme stripping (the Bookmarks
panel's `https://` strip in src/ui/views/bookmarks.rs is that panel's own
display rule, not this one's), and no title-format application — a stream has
no number, artist, or title fields for the format's tokens, so the bar's
artist and number parts stay `""` and a saved format renders the plain URL
rather than a format of empty fields. The window title's ` - nostalgia`
suffix and its ` [Paused]`/` [Stopped]` mode suffixes apply to a stream title
exactly as they do to a known track. A launch-restored stream (a saved
`current_track=url:...` line, restored stopped) names the same way through the
same fallbacks.

**Approach.** One helper and its four fallback sites; no new state, no wire
command, no settings field, no CLI surface change.

1. src/ui/views/now_playing/text.rs: a small `pub` helper beside
   `now_playing_label` — it takes the current-track id and returns the URL
   when the id carries a leading `url:` prefix with a non-empty remainder,
   and `None` otherwise — and `now_playing_label`'s unknown-id fallback arm
   (`unwrap_or_else(|| Cow::Owned(id.to_string()))`) renders the helper's URL
   when it yields one and the raw id otherwise. Update the function's doc
   comment, which pins "the raw id when it doesn't".
2. src/ui/player/presentation.rs: `now_playing_label`'s format-mode `None`
   arm (`current_track.unwrap_or("Nothing")`) and `now_playing_query_label`'s
   `None` arm route the id through the same helper before falling back to the
   raw id; `window_title`'s no-known-track `else` arm splits — when the state
   holds a `url:`-prefixed current track it builds `<url> - nostalgia` plus
   the existing mode suffix, and otherwise returns the plain `APP_TITLE`
   exactly as today.
3. Tests: src/ui/views/tests/now_playing_text.rs gains the url-id label case,
   the bare-`url:` guard, and the unchanged raw-id fallback for a non-url
   unknown id beside the existing fallback tests; src/ui/tests/play_url_tests.rs
   gains a label assertion after a successful play (the file already drives
   plays and asserts the state id — the state id keeps its prefix);
   src/ui/tests/window_title_tests.rs gains the stream title in all three
   transport modes and the unchanged plain-title fallback for a non-url
   unknown id.
4. Docs in the same change: docs/usage.md's Play URL section parenthetical
   "(the Now Playing bar names the synthetic track `url:<url>`)" becomes the
   bar, the window title, and `--now-playing` naming the stream by its URL,
   and every usage.md passage that states the unknown-id fallback (the Now
   Playing bar and window title descriptions) gains the `url:` exception;
   docs/invariants.md's "Now Playing label" section updates its raw-id
   fallback bullet and its window-title fallback bullet, and the "Play URL
   panel" section's naming mention, in the same commit. README.md needs no
   change — it does not describe stream naming.
5. `cargo build --locked` exits 0.

**Dedupe and scope.** Grepped PLANS.md `## Planned`, PLANS-DONE.md, BUGS.md,
and BUGS-FIXED.md for existing work on stream naming: no Planned entry nor
pending change touches it (the pending changes are the two readback flag
plans and `--print-actions`), and PLANS-DONE.md's `url:` mentions are the
play-url commit plan and the Add-to-list exclusion, neither of which changes
naming. The CLI families are untouched: `--print-current-track` keeps printing
the raw saved id, and no flag, wire command, or settings field changes. The
File info panel, the saved-list append refusals, and the stream-end stop are
out of scope and unchanged.

**Files touched.** src/ui/views/now_playing/text.rs,
src/ui/player/presentation.rs, src/ui/views/tests/now_playing_text.rs,
src/ui/tests/play_url_tests.rs, src/ui/tests/window_title_tests.rs,
docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a successful play of `https://example.com/radio` with no title format
   saved, the Now Playing bar's label is `https://example.com/radio` — no
   `url:` prefix — and the bar's artist and number parts stay empty.
2. Given the same play with a saved title format, the bar's label is still the
   plain URL, not the raw id and not a render of the format's empty tokens.
3. Given the same play, `WinampPlayer::window_title` reads
   `https://example.com/radio - nostalgia` while playing, the same string
   ending in ` [Paused]` while paused, and ` [Stopped]` while stopped; a
   no-current-track state and a non-url unknown-id state still title the plain
   `nostalgia` with no suffix.
4. Given the same play, the `--now-playing` remote query's track name is the
   plain URL, the same string the bar shows.
5. Given a state whose current track is the bare id `url:` with no remainder,
   or any other unknown id, the bar label, the query label, and the window
   title render the id verbatim exactly as today.
6. Given a relaunch restoring a saved `current_track=url:...` line in the
   stopped state, the bar and the window title name the plain URL, the title
   ending in ` [Stopped]`.
7. Given the same successful play, `--print-current-track` still prints the
   saved id `url:https://example.com/radio` verbatim, the saved
   `current_track=` line keeps the prefixed id, appending the stream to a
   saved list is still refused, and the File info panel still names no track.
8. The resolver fallbacks' url-, bare-prefix, and unknown-id outcomes, the
   window title's three modes for a stream and its two unchanged fallbacks,
   and the query label are pinned by tests in the files named above; the
   existing raw-id fallback tests keep passing unchanged for non-url ids.
9. docs/usage.md and docs/invariants.md name the stream's URL in every place
   they previously pinned the raw `url:` display.
10. `cargo build --locked` exits 0.

### Add a `--print-actions` flag that prints the keymap's action names and exit (planned 2026-12-18 by the plan role)

**Goal.** Finish the vocabulary-flag family. Every flag that takes a name from
a known space has a flag that lists that space — `--view` with
`--print-views`, `--sort`/`--sort-desc` with `--print-sort-fields`,
`--visualizer` with `--print-visualizers`, the preset flags with
`--print-eq-presets`, the list flags with `--print-lists`,
`--set-output-device` with `--print-devices` — but `--set-key
<action>=<keysym>`'s action names, taken from the keymap's `ACTIONS` table in
src/settings/keymap/actions.rs, have no listing flag: `--print-keys` prints
only the saved overrides ("The default bindings are never listed"), and the
names live only in docs/usage.md and docs/invariants.md prose, which can drift
from the table. `nostalgia --print-actions` prints every configurable action
name, one per line in `ACTIONS` table order, and exits 0 — the names `--set-key`
accepts, rendered from the one table `set_key_unknown_action_text` in
src/cli/errors.rs already suggests from, so the output cannot drift from the
table. The flag prints names only: saved overrides stay `--print-keys`'s
output and the defaults stay in the docs, so the two flags stay orthogonal.

**Approach.**
1. src/cli/mod.rs: a `PrintActions` variant with a family-style doc comment at
   the end of the print-variant group.
2. Parse: `"--print-actions" => CliAction::PrintActions` in src/cli/parse.rs
   after the last print arm (currently `--print-playlist-window-position`, or
   the position/size/list-remotes arms if the in-flight entries merge first);
   the `extra_or` guard keeps a trailing token an extra-argument report.
3. Dispatch: an arm after `PrintVisualizers` in src/cli/dispatch.rs, modeled on
   `PrintViews`/`PrintSortFields`: iterate
   `crate::settings::keymap::ACTIONS` — the same import src/cli/errors.rs
   already carries — and `println!("{}", definition.name)` per entry. No
   settings read, no window, no sign-in, no socket contact, no settings write,
   and nothing on stderr: the vocabulary is a compile-time constant, so the
   flag has no failure mode and no file fixture to exercise.
4. Inventory: the flag joins the `local_only` list in src/cli/inventory.rs
   after `"--print-playlist-window-position"` — local-only, and
   `the_parser_and_wire_protocol_name_the_same_commands` requires them there.
5. HELP_TEXT: one line in src/cli/help.rs after `--print-visualizers` in the
   vocabulary group — "Print the action names --set-key accepts and exit" — at
   the existing description column.
6. Docs: a README Usage print-flags sentence beside the `--print-keys`
   sentence; a docs/usage.md paragraph beside the `--print-keys` entry naming
   the flag and pointing at the `--set-key` value rules, plus a mention in the
   `--set-key` rules section; docs/invariants.md — the flag joins the
   `## Command line` cross-check enumeration of local-only flags, the
   print-flag section beside `--print-views`/`--print-sort-fields`/
   `--print-visualizers` describes the outcome, and the `## Configurable
   keymap` section names the flag as the CLI listing of the action table. The
   `src/repo_hygiene/cli_docs.rs` scans cover the docs.
7. Tests: a parser-arm test in src/cli/tests.rs mirroring
   `print_views_flag_prints_the_view_words` — the bare flag parses to its
   variant, and a trailing token yields `CliAction::ExtraArgument` naming the
   flag and the token — plus a literal vocabulary pin mirroring
   `sort_field_keys_are_the_words_the_sort_flags_accept`: the test enumerates
   every current action name as a literal in table order, so adding or
   renaming an action fails the test until the pin is updated. No existing test
   pins the literal action names — the keymap's own tests and the `--set-key`
   diagnostics use single names or derive them from the table — so the pin is
   new. No binary end-to-end case is added: the vocabulary flags have none, the
   dispatch arm reading a compile-time table having no file fixture to
   exercise.
8. Coordination: the in-flight `--print-visualization-window-position` and
   `--print-playlist-window-size`/`--print-visualization-window-size` entries
   and the pending `--print-list-remotes`/`--print-resume-positions` entry edit
   the same parse/dispatch/inventory/help anchors and the same doc paragraphs;
   this entry appends after all of them in the queue, and each conflict is one
   array entry, one help line, and one doc line. Unlike those entries, this one
   reads no settings file, adds no renderer to src/cli/print.rs, and its
   dispatch arm sits in the vocabulary cluster beside `PrintVisualizers` rather
   than the saved-field cluster they extend.

**Acceptance criteria.**
- `nostalgia --print-actions` prints every configurable action name in the
  keymap's `ACTIONS` table — the same names `--set-key` accepts and the
  `--set-key` unknown-action refusal suggests — one per line in table order,
  and exits 0 with an empty stderr. The output is the table rendered one name
  per line, so a rename or addition shows up in the output at once.
- The flag reads no settings file: it prints the same names with no settings
  path resolved, and the run opens no window, signs in nowhere, contacts no
  socket, and writes no settings file.
- `--print-actions extra` prints the same extra-argument usage error and exit 2
  as the other print flags.
- The parser arm is pinned in src/cli/tests.rs mirroring
  `print_views_flag_prints_the_view_words`, and the literal pin test enumerates
  every current action name as a literal in table order, so a table change
  fails the pin until the pin is updated.
- `nostalgia --help` lists the flag with its description in the same column as
  the other vocabulary flags.
- README.md and docs/usage.md name the flag, and the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's cross-check
  enumeration names the flag and its print-flag section describes the outcome.
- `cargo build --locked` exits 0.

## Done
