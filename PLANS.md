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

_None yet._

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

### Add a `--print-signed-in` flag that prints whether a MusicKit sign-in is saved and exit (planned 2026-12-18 by the plan role)

**Goal.** Complete the saved-state readback family. Every field the settings file
persists has a `--print-*` flag except the saved `MusicKit` sign-in token
(`music_kit_user_token=`, held as a `Secret` in src/settings/secret.rs). Today the
only way to answer "is a sign-in saved?" without opening the GUI is to read the
settings file directly — which carries the bearer credential in plaintext — so the
diagnostic exposes the secret. `nostalgia --print-signed-in` prints `signed in` or
`not signed in` on one line and exits 0, never showing the token or any part of it.
It is the first thing to check when the library unexpectedly falls back to the sample
library, and a safe readback for scripts.

**Approach.**
1. src/cli/mod.rs: a `PrintSignedIn` variant at the end of the print-variant group,
   with a family-style doc comment.
2. src/cli/parse.rs: `"--print-signed-in" => CliAction::PrintSignedIn` after the last
   print arm; the extra-argument guard keeps a trailing token an extra-argument report.
3. src/cli/print.rs: a `sign_in_state_text(settings: Option<&crate::settings::Settings>) -> String`
   renderer beside `repeat_state_text`, printing `signed in\n` when
   `settings.is_some_and(|s| s.music_kit_user_token().is_some())` and `not signed in\n`
   otherwise — including the no-file case, which prints `not signed in` because the
   default snapshot holds no token, mirroring `repeat_state_text`'s no-file shape.
   A custom renderer, not `toggle_state_text`: the family's `<subject> on/off` wording
   reads wrong for a sign-in, and the two fixed lines are the whole contract. The body
   reads the token only through the public `Settings::music_kit_user_token()` accessor
   (src/settings/fields.rs) as an `Option<&str>` presence check — never
   `Secret::as_deref`/`as_ref` — so the token bytes cannot reach stdout or any
   formatting path.
4. src/cli/dispatch.rs: a `cli::CliAction::PrintSignedIn =>
   print_saved_settings(cli::sign_in_state_text)` arm after the `PrintRepeat`/`PrintShuffle`
   arms, modeled on them exactly: the settings load through
   `FileStore::load_from_environment()` (the loader's existing stderr reports unchanged —
   silent for a missing file), the text to stdout, exit 0 before sign-in, any window, or
   any socket contact. No settings write.
5. src/cli/inventory.rs: `"--print-signed-in"` in `accepted()` and in the `local_only`
   list inside `the_parser_and_wire_protocol_name_the_same_commands` — every other
   `--print-*` flag is local-only, and without this the parser↔wire cross-check fails.
6. src/cli/help.rs: a `HELP_TEXT` line in the same column as the other print flags.
7. Docs in the same commit: README.md's Usage print-flag list, docs/usage.md's
   print-flag section (a paragraph beside `--print-repeat`'s, naming the no-token
   default and stating the token itself is never printed), and docs/invariants.md —
   add the flag to the `## Command line` local-only exclusion enumeration and describe
   the outcome in its print-flag history, mirroring the `--print-shade` and
   `--print-visualizer-mode` addition sentences.
8. Tests in src/cli/tests.rs mirroring the `--print-repeat` precedent (in-process; the
   end-to-end saved-scalar diagnostic file is for value scalars and stays untouched):
   a parser test (`run(&["--print-signed-in"])` is `CliAction::PrintSignedIn`; a trailing
   token exits 2 with the family's extra-argument error), renderer tests for the token
   set (via `Settings::set_music_kit_user_token`), the no-token default, and `None`,
   and a redaction pin: with a fixture settings file whose token line carries a
   distinctive value, the rendered text is exactly one of the two fixed lines and
   contains no substring of the token value.

**Files touched.** src/cli/mod.rs, src/cli/parse.rs, src/cli/print.rs,
src/cli/dispatch.rs, src/cli/inventory.rs, src/cli/help.rs, src/cli/tests.rs,
README.md, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**
- With a settings file whose `music_kit_user_token=` line holds a non-empty value,
  `nostalgia --print-signed-in` prints exactly `signed in` on stdout, one line, and
  exits 0.
- With no `music_kit_user_token=` line — a file of other keys, or a token-less file —
  it prints exactly `not signed in` and exits 0.
- With no usable settings file (no path resolves, the file is missing, unreadable, or
  malformed), it prints exactly `not signed in`, exits 0, and stderr carries only the
  loader's existing reports — a missing file stays silent, a damaged file reports as it
  does for every other flag; the renderer adds no stderr behavior of its own.
- In no case does stdout contain the saved token or any substring of it: the only
  possible outputs are the two fixed lines. The renderer sees the token only as an
  `Option<&str>` presence check through the public accessor, and `Secret`'s `Debug`
  stays redacted, so even a failing assertion cannot leak it.
- `--print-signed-in extra` prints the family's extra-argument usage error and exit 2.
- `the_parser_and_wire_protocol_name_the_same_commands` stays green with the flag in
  the local-only list: the flag names no wire command, like every other `--print-*`
  flag.
- `nostalgia --help` lists the flag with its description in the same column as the
  other print flags; README.md and docs/usage.md name it; the
  `src/repo_hygiene/cli_docs.rs` scans pass; docs/invariants.md's local-only
  enumeration and print-flag history name the flag and its outcome.
- `cargo build --locked` exits 0.

## Done
