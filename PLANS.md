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

### Refuse a mistyped `--open-list` name with its nearest saved list name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--open-list` name exits 2 with a two-line refusal that names the nearest
saved list name, instead of riding the wire to the player, where
`handlers::save_list::open_saved_list` (`src/ui/handlers/save_list/open.rs`) matches it against
nothing through `saved_playlist_index` and silently touches no view while the client exits 0.
The refusal reads the settings file once — the load-at-error seam the fixed-vocabulary
suggestions never needed — and refuses only a name it can prove unknown, so every name the
running player would open still passes.

**Grounding (verified this run).** `saved_playlist_index` (`src/ui/handlers/save_list/mod.rs`)
matches `player.saved_playlists` with `eq_ignore_ascii_case`, first match wins; an unknown name
returns `Task::none()` — a silent no-op. The value reaching the check is already trimmed by
`free_text_action` (`src/cli/parse.rs`, via `trimmed_remote_argument`), and the command travels
as `CliAction::Remote(Command::OpenList(name))`. The client candidate set is
`Settings::saved_playlists()` (`src/settings/fields.rs`), the same names and stored order
`--print-lists` renders through `cli::saved_list_names_text` (`src/cli/mod.rs`), read through the
same `settings::file_store::FileStore::load_from_environment()` seam the `PrintLists` arm of
`src/main.rs` uses. The suggestion machinery is `suggestion_suffix` (`src/cli/errors.rs`,
`; did you mean "word"?` over `inventory::closest`, `MAX_SUGGESTION_DISTANCE` 2,
first-closest-wins in candidate order).

**Approach.**

1. `src/cli/errors.rs`: a `pub fn open_list_unknown_name_text(value: &str, saved: &[SavedPlaylist]) -> String`
   in the `view_argument_text` shape:
   `error_text(&format!("--open-list takes a saved list name, not {value:?}{}", suggestion_suffix(value, saved.iter().map(|list| list.name.as_str()))))` —
   the same suffix `--view`, `--sort`/`--sort-desc`, `--visualizer`, `--eq-preset`, and
   `--delete-preset` already build, over the saved lists in stored order. It does not depend on
   the eq-preset or delete-preset siblings' helpers; if those merge first, the helpers sit
   beside each other and may later be folded into one, but this entry stands alone either way.
2. `src/main.rs`, the `CliAction::Remote` arm: after `canonical_skin_command` and before the
   socket path resolves, a `Command::OpenList(name)` guard loads the saved lists through
   `settings::file_store::FileStore::load_from_environment()`: no window, sign-in, socket
   contact, or settings write. When the load returns `Some` and `name` matches no saved list
   (`eq_ignore_ascii_case` — the server's own rule, and the value is already trimmed), print the
   text and `std::process::exit(2)`. When it returns `None` — no path resolves, the file is
   missing, or the load fails — the command is sent exactly as today; the loader's own stderr
   reports stand unchanged and no new line is promised.
3. Tests beside the existing open-list argument tests (`src/cli/tests/flag_argument_text.rs`,
   whose `open_list_argument_text_names_the_rule_and_the_typed_value` covers the shape rules,
   and `src/cli/tests/remote_flags.rs`): the unknown-name text for a near miss and for a
   non-near-miss, the accepted-name case (a saved list, any ASCII case), the empty-saved-lists
   case (refusal with no suffix), and the existing blank/control-character refusals unchanged.
4. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   or `--visualizer` value also names the nearest accepted one") gains `--open-list`; the
   `--open-list` paragraphs in docs/usage.md (the saved-list section and the CLI flag section)
   gain the refusal; docs/invariants.md `## Command line`'s open-list guarantee gains the
   client-side refusal, a `**Pinned by.**` bullet naming the new tests, and a history sentence —
   the treatment this family's behavior changes received.

No new flag: `--open-list` already exists, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handler is
untouched: its silent no-op for an unknown name stays pinned as it is; the refusal happens
client-side before the socket is resolved. Unlike the eq-preset sibling there is no built-in
name table — saved lists are all user-saved — so the candidate set is exactly
`Settings::saved_playlists()` and every refusal names a saved list or none.

Out of scope: the sibling flags sharing the saved-list vocabulary — `--play-list`,
`--rename-list`, `--delete-list`, the `--add-…-to-list` family — each is a later sibling on the
same helper if wanted; one flag keeps this run focused. `--save-list`/`--save-list-as` take
free names for new lists, so nothing is mistyped against a fixed vocabulary.

**Acceptance criteria.**

1. Given a readable settings file whose saved lists include `MyMix`,
   `nostalgia --open-list My Mix` prints on stderr `nostalgia: --open-list takes a saved list
   name, not "My Mix"; did you mean "MyMix"?` followed by the
   `Try 'nostalgia --help' for more information.` line, exits 2, and contacts no socket — it
   fails the same way with no player running.
2. `nostalgia --open-list MyMix` and `--open-list mymix` (a saved list, any ASCII case) are sent
   to the player exactly as today: exit 0 when a player answers, the unchanged no-player report
   and exit 1 when none does. The new check never refuses a name the running player would open.
3. A name that is neither a saved list nor a near miss (`--open-list zzzq`) is refused with the
   same two-line shape and no `did you mean` suffix, matching `--view`'s non-near-miss behavior.
4. Given a readable settings file with no saved lists at all, any `--open-list` name is refused
   with the two-line shape and no suffix — the player would open nothing.
5. `nostalgia --open-list MyMix` with no settings file readable — no path resolves, the file is
   missing, or the load fails — is sent exactly as today; no new refusal line appears, and the
   loader's own stderr reports stand unchanged.
6. The existing refusals are unchanged: a missing, blank, or control-character-bearing
   `--open-list` value still prints `open_list_argument_text`'s two lines and exits 2.
7. The README, docs/usage.md, and docs/invariants.md `## Command line` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 100–180 lines including tests: one text helper, one pre-send guard in the
Remote arm, the pure-function tests, and three documentation edits. The load seam, the candidate
list, the match rule, the refusal wording, the suffix format, the exit code, and the
pass-through cases are all fixed above; no design question is left open for the implementer.

### Refuse a mistyped `--play-list` name with its nearest saved list name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--play-list` name exits 2 with a two-line refusal that names the nearest
saved list name, instead of riding the wire to the player, where
`handlers::save_list::play_saved_list` (`src/ui/handlers/save_list/open.rs`) matches it against
nothing through `saved_playlist_index` and silently touches no view, songs buffer, or transport
while the client exits 0. This is the sibling the merged `--open-list` refusal plan declares out
of scope, on the same `suggestion_suffix` helper and the same load-at-error seam. The candidate
set is exactly the user-saved lists — there is no built-in list name table — so every refusal
either names a saved list or none.

**Grounding (verified this run).** `--play-list` parses through `play_list_action`
(`src/cli/parse.rs`), which routes via `free_text_action`: the value arrives trimmed, non-blank,
and control-character-free, and travels as `CliAction::Remote(Command::PlayList(name))`. The wire
dispatch (`src/ipc/protocol/dispatch.rs`) maps `Command::PlayList(name)` to
`Message::PlaySavedList(name)`, whose handler `play_saved_list` looks the name up through
`saved_playlist_index` (`src/ui/handlers/save_list/mod.rs` — `eq_ignore_ascii_case`, first match
wins) and returns `Task::none()` on no match: a silent no-op. The client candidate set is
`Settings::saved_playlists()` (`src/settings/fields.rs`, returning `&[SavedPlaylist]`, the struct
at `src/settings.rs`), the same names and stored order `--print-lists` renders through
`cli::saved_list_names_text` (`src/cli/mod.rs`), read through the same
`settings::file_store::FileStore::load_from_environment()` seam the `--open-list` sibling plan
and the finished `--print-lists` use. The suggestion machinery is `suggestion_suffix`
(`src/cli/errors.rs`, `; did you mean "word"?` over `inventory::closest`,
`MAX_SUGGESTION_DISTANCE` 2, first-closest-wins in candidate order). The Remote arm in
`src/main.rs` resolves the socket path after `canonical_skin_command`; the guard lands between
those two points. Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, and `src/` for a
play-list suggestion or near-miss: the hits are the finished argument-shape refusals
(`play_list_argument_text`, the blank/control-character rules), the finished wire-line rules,
and the server no-op pins — no planned, open, or finished entry adds a near-miss refusal for
`--play-list`.

**Approach.**

1. `src/cli/errors.rs`: a `pub fn play_list_unknown_name_text(value: &str, saved: &[SavedPlaylist]) -> String`
   in the `view_argument_text` shape, beside the `--open-list` sibling's
   `open_list_unknown_name_text`:
   `error_text(&format!("--play-list takes a saved list name, not {value:?}{}", suggestion_suffix(value, saved.iter().map(|list| list.name.as_str()))))`
   — the same suffix `--view`, `--sort`/`--sort-desc`, `--visualizer`, `--eq-preset`,
   `--delete-preset`, and `--open-list` build, over the saved lists in stored order. It does not
depend on the open-list sibling's helper; if that plan merges first, the two helpers sit
beside each other and may later be folded into one, but this entry stands alone either way.
2. `src/main.rs`, the `CliAction::Remote` arm: after `canonical_skin_command` and before the
   socket path resolves, a `Command::PlayList(name)` guard loads the saved lists through
   `settings::file_store::FileStore::load_from_environment()`: no window, sign-in, socket
   contact, or settings write. When the load returns `Some` and `name` matches no saved list
   (`eq_ignore_ascii_case` — the server's own rule, and the value is already trimmed), print the
   text and `std::process::exit(2)`. When it returns `None` — no path resolves, the file is
   missing, or the load fails — the command is sent exactly as today; the loader's own stderr
   reports stand unchanged and no new line is promised.
3. Tests beside the existing play-list argument tests (`src/cli/tests/flag_argument_text.rs`,
   whose `play_list_argument_text_names_the_rule_and_the_typed_value` covers the shape rules, and
   `src/cli/tests/remote_flags.rs`, whose `--play-list` case pins the wire action): the
   unknown-name text for a near miss and for a non-near-miss, the accepted-name case (a saved
   list, any ASCII case), the empty-saved-lists case (refusal with no suffix), and the existing
   blank/control-character refusals unchanged.
4. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   or `--visualizer` value also names the nearest accepted one") gains `--play-list`; the
   `--play-list` paragraphs in docs/usage.md (the saved-list section and the CLI flag section)
   gain the refusal; docs/invariants.md `## Command line`'s play-list guarantee gains the
   client-side refusal, a `**Pinned by.**` bullet naming the new tests, and a history sentence —
   the treatment this family's behavior changes received.

No new flag: `--play-list` already exists, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handler is
untouched: its silent no-op for an unknown name stays pinned as it is; the refusal happens
client-side before the socket is resolved.

Out of scope: the `--add-…-to-list` family (the seven append flags) — each takes a saved-list
name and each no-ops silently through the same `saved_playlist_index` core, so the same refusal
applies, but one flag keeps this run focused and the family is a later sibling (possibly one
plan covering all seven, since they share one guard shape). `--rename-list`'s value is a *new*
name for the selected list (`Message::RenameSelectedSavedListTo`), not a lookup key, so a
nearest-name suggestion does not apply — the same reasoning the `--delete-preset` sibling plan
applies to `--rename-preset`. `--delete-list` takes no name at all (it deletes the selected
list). `--save-list`/`--save-list-as` take free names for new lists, so nothing is mistyped
against a fixed vocabulary.

**Acceptance criteria.**

1. Given a readable settings file whose saved lists include `MyMix`,
   `nostalgia --play-list My Mix` prints on stderr `nostalgia: --play-list takes a saved list
   name, not "My Mix"; did you mean "MyMix"?` followed by the
   `Try 'nostalgia --help' for more information.` line, exits 2, and contacts no socket — it
   fails the same way with no player running.
2. `nostalgia --play-list MyMix` and `--play-list mymix` (a saved list, any ASCII case) are sent
   to the player exactly as today: exit 0 when a player answers, the unchanged no-player report
   and exit 1 when none does. The new check never refuses a name the running player would play.
3. A name that is neither a saved list nor a near miss (`--play-list zzzq`) is refused with the
   same two-line shape and no `did you mean` suffix, matching `--view`'s non-near-miss behavior.
4. Given a readable settings file with no saved lists at all, any `--play-list` name is refused
   with the two-line shape and no suffix — the player would play nothing.
5. `nostalgia --play-list MyMix` with no settings file readable — no path resolves, the file is
   missing, or the load fails — is sent exactly as today; no new refusal line appears, and the
   loader's own stderr reports stand unchanged.
6. The existing refusals are unchanged: a missing, blank, or control-character-bearing
   `--play-list` value still prints `play_list_argument_text`'s two lines and exits 2.
7. The README, docs/usage.md, and docs/invariants.md `## Command line` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 100–180 lines including tests: one text helper, one pre-send guard in the
Remote arm, the pure-function tests, and three documentation edits. The load seam, the candidate
list, the match rule, the refusal wording, the suffix format, the exit code, and the
pass-through cases are all fixed above; no design question is left open for the implementer.

### Refuse a mistyped `--add-…-to-list` name with its nearest saved list name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped name on any of the seven append flags — `--add-to-list`,
`--add-current-to-list`, `--add-all-to-list`, `--add-album-to-list`, `--add-artist-to-list`,
`--add-list-to-list`, `--add-group-to-list` — exits 2 with a two-line refusal that names the
flag and the nearest saved list name, instead of riding the wire to the player, where the
remote append handlers resolve the target through `saved_playlist_index`
(`src/ui/handlers/save_list/mod.rs` — `eq_ignore_ascii_case`, first match wins) and silently
append nothing while the client exits 0. This is the family the merged `--delete-preset` plan
and the waiting `--open-list`/`--play-list` siblings each declared out of scope as a later
sibling; the seven share one guard shape and one candidate set, so one plan covers all seven.
The candidate set is exactly the user-saved lists — there is no built-in list name table — so
every refusal either names a saved list or none.

**Grounding (verified this run).** All seven flags parse in `src/cli/parse.rs` through
`add_to_list_action` and its siblings, which route via `free_text_action`: the value arrives
trimmed, non-blank, and control-character-free, and travels as
`CliAction::Remote(Command::Add*ToList(name))` (the seven variants in
`src/ipc/protocol/mod.rs`'s `Command`). The wire dispatch (`src/ipc/protocol/dispatch.rs`)
maps them to `Message::AddSelectedToList`, `Message::AddCurrentToListRemote`,
`Message::AddAllToListRemote`, `Message::AddAlbumToListRemote`,
`Message::AddArtistToListRemote`, `Message::AddListToListRemote`, and
`Message::AddGroupToListRemote`, whose handlers — `add_selected_to_list`,
`add_current_to_list`, `add_all_to_list`, `add_list_to_list`, `add_group_to_list` in
`src/ui/handlers/save_list/append/remote.rs`, and `add_selected_album_to_list_remote` /
`add_selected_artist_to_list_remote` in `src/ui/handlers/browse/selection.rs` — each resolve
the target through `saved_playlist_index` and return `Task::none()` on no match: a silent
no-op, pinned per command in docs/invariants.md `## Saved playlists`. The client candidate set
is `Settings::saved_playlists()` (`src/settings/fields.rs`, returning `&[SavedPlaylist]`, the
struct at `src/settings.rs`), the same names and stored order `--print-lists` renders, read
through the same `settings::file_store::FileStore::load_from_environment()` seam the merged
`--delete-preset` guard uses. The suggestion machinery is `suggestion_suffix` (`src/cli/errors.rs`,
`; did you mean "word"?` over `inventory::closest`, `MAX_SUGGESTION_DISTANCE` 2, first-closest-wins
in candidate order). The Remote arm in `src/main.rs` resolves the socket path after
`canonical_skin_command`; the `--delete-preset` guard sits between those two points and this
guard joins it. Per-flag argument-shape helpers already exist in `src/cli/errors.rs`
(`add_to_list_argument_text` and its six siblings). Grepped PLANS.md, PLANS-DONE.md, BUGS.md,
BUGS-FIXED.md, and `src/` for an add-to-list near-miss refusal: the hits are the finished
argument-shape refusals, the finished wire-line rules, and the server no-op pins — no planned,
open, or finished entry adds a near-miss refusal for the family.

**Approach.**

1. `src/cli/errors.rs`: one `pub fn add_to_list_unknown_name_text(flag: &str, value: &str,
   saved: &[SavedPlaylist]) -> String` — the `sort_argument_text` shape, taking the flag name
   as a parameter rather than seven near-identical helpers:
   `error_text(&format!("{flag} takes a saved list name, not {value:?}{}", suggestion_suffix(value, saved.iter().map(|list| list.name.as_str()))))`
   — the same suffix `--view`, `--sort`/`--sort-desc`, `--visualizer`, `--eq-preset`,
   `--delete-preset`, and the waiting `--open-list`/`--play-list` siblings build, over the
   saved lists in stored order. Re-export it from `src/cli/mod.rs` beside the other text
   helpers.
2. `src/main.rs`, the `CliAction::Remote` arm: beside the merged `--delete-preset` guard, after
   `canonical_skin_command` and before the socket path resolves, a match over the seven
   `Command::Add*ToList(name)` variants binding each arm's flag literal (`"--add-to-list"`,
   …, `"--add-group-to-list"`) and name; the guard loads the saved lists through
   `settings::file_store::FileStore::load_from_environment()`: no window, sign-in, socket
   contact, or settings write. When the load returns `Some` and `name` matches no saved list
   (`eq_ignore_ascii_case` — the server's own rule, and the value is already trimmed), print
   `cli::add_to_list_unknown_name_text(flag, name, saved)` and `std::process::exit(2)`. When it
   returns `None` — no path resolves, the file is missing, or the load fails — the command is
   sent exactly as today; the loader's own stderr reports stand unchanged and no new line is
   promised.
3. Tests beside the existing add-flag argument tests (`src/cli/tests/flag_argument_text.rs`):
   the unknown-name text for a near miss (suffix names the nearest saved list), for a
   non-near-miss (no suffix), for an empty saved-list set (no suffix), and that the text names
   the flag it was given — one test per behavior, each flag's text covered through the shared
   helper plus at least one end-to-end text check on `--add-to-list` itself. The guard itself is
   verified by binary checks the way the merged `--delete-preset` sibling was: near miss exits 2
   with the two-line text on at least two of the seven flags, a saved name in any ASCII case
   passes through to the socket path, and no settings file sends as-is.
4. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   `--visualizer`, or `--delete-preset` value also names the nearest accepted one") gains the
   `--add-…-to-list` family; the `--add-to-list` paragraphs in docs/usage.md (the saved-list
   section and the CLI flag section) gain the refusal, keeping the server-side no-op wording as
   it is; docs/invariants.md `## Saved playlists`'s remote add guarantees gain the client-side
   refusal, a `**Pinned by.**` bullet naming the new tests, and a history sentence — the
   treatment this family's behavior changes received.

No new flag: all seven already exist, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handlers are
untouched: their silent no-op for an unknown name stays pinned as it is; the refusal happens
client-side before the socket is resolved.

Out of scope: `--rename-list`'s value is a *new* name for the selected list
(`Message::RenameSelectedSavedListTo`), not a lookup key, so a nearest-name suggestion does not
apply — the same reasoning the `--delete-preset` and `--play-list` siblings gave. `--delete-list`
takes no name at all. `--save-list`/`--save-list-as` take free names for new lists, so nothing
is mistyped against a fixed vocabulary.

**Acceptance criteria.**

1. For each of the seven flags, a value within edit distance 2 of a saved list's name exits 2
   with two lines on stderr: the first `--<flag> takes a saved list name, not "<typed>"` (the
   typed value `Debug`-escaped), the second `; did you mean "<nearest>"?` — the nearest in
   saved order, first-closest-wins, from `Settings::saved_playlists()`.
2. A value no saved list is near, or an empty saved-list set, exits 2 with the first line only.
3. A value equal to a saved list's name ignoring ASCII case is not refused: the command takes
   today's path — socket resolution and send unchanged.
4. With no readable settings (no path, missing file, or failed load), no new refusal line is
   printed and the command is sent exactly as today; the loader's own stderr reports stand
   unchanged.
5. The server-side no-op pins are unchanged: the existing `add_*_to_list` unknown-name no-op
   tests in `src/ui/tests/` keep passing with no server code touched.
6. The README, docs/usage.md, and docs/invariants.md `## Saved playlists` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 150–250 lines including tests: one parameterized text helper, one
seven-arm pre-send guard in the Remote arm, the pure-function tests, and three documentation
edits. The load seam, the candidate list, the match rule, the refusal wording, the suffix
format, the exit code, and the pass-through cases are all fixed above; no design question is
left open for the implementer.

## Done
