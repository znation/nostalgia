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

### Refuse a mistyped `--eq-preset` name with its nearest accepted name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--eq-preset` name exits 2 with a two-line refusal that names the nearest
accepted preset name, instead of riding the wire to the player, where
`handlers::mixer::apply_named_preset` matches it against nothing and silently changes nothing
while the client exits 0. The refusal reads the settings file once — the load-at-error seam the
fixed-vocabulary suggestions never needed — and refuses only a name it can prove unknown, so
every name the running player would apply still passes.

**Approach.**

1. `src/cli/errors.rs`: a new `pub fn eq_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String`
   in the `view_argument_text` shape: `error_text(&format!("--eq-preset takes a built-in or saved
   preset name, not {value:?}{}", suggestion_suffix(value, equalizer::preset_names(customs).iter().map(String::as_str))))` —
   the same `; did you mean "word"?` suffix `suggestion_suffix` already builds for `--view`,
   `--sort`/`--sort-desc`, and `--visualizer` over `inventory::closest`, and the same candidate
   order `--print-eq-presets` prints (`equalizer::preset_names`: the built-in `PRESETS` then the
   saved customs in order).
2. The match rule mirrors `apply_named_preset` (`src/ui/handlers/mixer.rs`) and
   `equalizer::preset_by_name` (`src/equalizer.rs`): a name is accepted when `preset_by_name`
   matches a built-in ignoring ASCII case, or a custom's name matches the trimmed name ignoring
   ASCII case. The value reaching the check is already trimmed by `free_text_action`
   (`src/cli/parse.rs`), so the client refuses nothing the server would apply.
3. `src/main.rs`, the `CliAction::Remote` arm: after `canonical_skin_command` and before the
   socket path resolves — the pre-send refusal ordering the invariants already pin for
   `--eq-preset` — a `Command::EqPreset(name)` guard loads the customs through
   `settings::file_store::FileStore::load_from_environment()`, the same read-only load the
   `PrintEqPresets` arm uses: no window, sign-in, socket contact, or settings write. When the
   load returns `Some` and the name matches neither table, print `eq_preset_unknown_name_text`
   and `std::process::exit(2)`. When it returns `None` — no path resolves, the file is missing,
   or the load fails — the command is sent exactly as today; the loader's own stderr reports
   stand unchanged and no new line is promised.
4. Tests beside the existing eq-preset argument tests (`src/cli/tests/eq_arguments.rs`) and the
   refusal-text tests (`src/cli/tests/flag_argument_text.rs`): the unknown-name text for a near
   miss and for a non-near-miss, the accepted-name cases (built-in and custom, any ASCII case),
   and the existing blank/control-character refusals unchanged.
5. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   or `--visualizer` value also names the nearest accepted one") gains `--eq-preset`; the two
   `--eq-preset` paragraphs in docs/usage.md (the remote-command section and the CLI flag
   section) gain the refusal; docs/invariants.md's `## Command line` `eq-preset` paragraph gains
   the client-side guarantee, a `**Pinned by.**` bullet naming the new tests, and a history
   sentence — the treatment this family's behavior changes received.

No new flag: `--eq-preset` already exists, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handler is untouched:
its silent no-op for an unknown name stays pinned as it is; the refusal happens client-side
before the socket is resolved.

Out of scope: the same suggestion for `--delete-preset` and `--rename-preset` and for the
saved-list name flags — each carries its own candidate set, and one flag keeps this run focused;
either is a later sibling on the same helper if wanted.

**Acceptance criteria.**

1. Given a readable settings file whose saved customs include `MyMix` and the built-in table,
   `nostalgia --eq-preset Danc` prints on stderr `nostalgia: --eq-preset takes a built-in or
   saved preset name, not "Danc"; did you mean "Dance"?` followed by the
   `Try 'nostalgia --help' for more information.` line, exits 2, and contacts no socket — it
   fails the same way with no player running.
2. `nostalgia --eq-preset Dance` and `--eq-preset dance` (a built-in, any ASCII case) and
   `--eq-preset MyMix` (a saved custom in the readable file) are sent to the player exactly as
   today: exit 0 when a player answers, the unchanged no-player report and exit 1 when none
   does. The new check never refuses a name the running player would apply.
3. `nostalgia --eq-preset Danc` with no settings file readable — no path resolves, the file is
   missing, or the load fails — takes today's path: the command is sent as-is and the loader's
   own stderr reports, if any, stand unchanged; no new refusal line appears.
4. A name that is neither accepted nor a near miss (`--eq-preset zzzq`) is refused with the same
   two-line shape and no `did you mean` suffix, matching `--view`'s non-near-miss behavior.
5. The existing refusals are unchanged: a missing, blank, or control-character-bearing
   `--eq-preset` value still prints `eq_preset_argument_text`'s two lines and exits 2.
6. The README, docs/usage.md, and docs/invariants.md `## Command line` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 120–200 lines including tests: one text helper, one pre-send guard in the
Remote arm, the pure-function tests, and three documentation edits. The load seam, the candidate
list, the match rule, the refusal wording, the suffix format, the exit code, and the
pass-through cases are all fixed above; no design question is left open for the implementer.

### Refuse a mistyped `--delete-preset` name with its nearest saved preset name, before the socket is contacted (planned 2026-12-17 by the plan role)

**Goal.** A mistyped `--delete-preset` name exits 2 with a two-line refusal that names the
nearest saved preset name, instead of riding the wire to the player, where
`save_preset::store::delete_preset_by_name` (`src/ui/handlers/save_preset/store.rs`) matches it
against nothing and silently deletes nothing while the client exits 0. This is the sibling the
`--eq-preset` refusal plan declares out of scope, on the same `suggestion_suffix` helper. The
candidate set is the **saved customs only** — a built-in's name can never be deleted
(`is_built_in_name` refuses it server-side), so suggesting a built-in would point the user at a
name the player would ignore; a name matching no saved custom is refused even when it matches a
built-in, because the server would no-op it anyway.

**Ground truth verified this run.** The wire value is already trimmed: `delete_preset_action`
(`src/cli/parse.rs`) routes through `free_text_action`, whose doc pins the trim against the
socket parser's and the saved-custom lookup's. The server rule is `name.trim()` then a
`eq_ignore_ascii_case` position match over `player.custom_eq_presets`, no-op on no match. The
saved customs are reachable client-side through `Settings::eq_custom_presets()`
(`src/settings/fields.rs`) after `FileStore::load_from_environment()`
(`src/settings/file_store/mod.rs`), the same read-only load the `--eq-preset` refusal plan and
the finished `--print-eq-presets` use. The suggestion machinery exists:
`suggestion_suffix` (`src/cli/errors.rs`, `; did you mean "word"?` over
`inventory::closest`, `MAX_SUGGESTION_DISTANCE` 2, first-closest-wins in candidate order). The
Remote arm in `src/main.rs` resolves the socket path after `canonical_skin_command`; the guard
lands between those two points. Grepped PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md, and
`src/` for a delete-preset suggestion or near-miss: the hits are the finished argument-shape
refusals (`delete_preset_argument_text`, the blank/control-character rules) and the parse tests
— no planned, open, or finished entry adds a near-miss refusal for `--delete-preset`.

**Approach.**

1. `src/cli/errors.rs`: a `pub fn delete_preset_unknown_name_text(value: &str, customs: &[CustomPreset]) -> String`
   in the `view_argument_text` shape:
   `error_text(&format!("--delete-preset takes a saved preset name, not {value:?}{}", suggestion_suffix(value, customs.iter().map(|preset| preset.name.as_str()))))` —
   the same suffix `--view`, `--sort`/`--sort-desc`, and `--visualizer` already build, over the
   saved customs in stored order. It does not depend on the `--eq-preset` sibling's helper; if
   that plan merges first, the two helpers sit beside each other and may later be folded into
   one, but this entry stands alone either way.
2. `src/main.rs`, the `CliAction::Remote` arm: after `canonical_skin_command` and before the
   socket path resolves, a `Command::DeletePreset(name)` guard loads the customs through
   `settings::file_store::FileStore::load_from_environment()`: no window, sign-in, socket
   contact, or settings write. When the load returns `Some` and `name` matches no saved custom
   (`eq_ignore_ascii_case` — the value is already trimmed), print the text and
   `std::process::exit(2)`. When it returns `None` — no path resolves, the file is missing, or
   the load fails — the command is sent exactly as today; the loader's own stderr reports stand
   unchanged and no new line is promised.
3. Tests beside the existing delete-preset argument tests (`src/cli/tests/remote_flags.rs`,
   `src/cli/tests/flag_argument_text.rs`): the unknown-name text for a near miss and for a
   non-near-miss, the accepted-name case (a saved custom, any ASCII case), a built-in name's
   refusal with no suffix when no saved custom is a near miss, and the existing
   blank/control-character refusals unchanged.
4. Docs: README.md's usage sentence ("a mistyped long flag or `--view`, `--sort`/`--sort-desc`,
   or `--visualizer` value also names the nearest accepted one") gains `--delete-preset`; the
   `--delete-preset` paragraphs in docs/usage.md (the saved-preset section and the CLI flag
   section) gain the refusal; docs/invariants.md `## Command line`'s delete-preset guarantee
   gains the client-side refusal, a `**Pinned by.**` bullet naming the new tests, and a history
   sentence — the treatment this family's behavior changes received.

No new flag: `--delete-preset` already exists, so `src/cli/inventory.rs`'s `local_only` list,
`HELP_TEXT`, and the parser↔wire cross-check are untouched. The server-side handler is
untouched: its silent no-op for an unknown name stays pinned as it is; the refusal happens
client-side before the socket is resolved.

Out of scope: the same refusal for `--rename-preset` — its value is a *new* name for the applied
preset, not a lookup key, so a nearest-name suggestion does not apply to it; its built-in-name
refusal would be a different behavior change. `--save-preset`/`--save-preset-as` take free
names, so nothing is mistyped against a fixed vocabulary.

**Acceptance criteria.**

1. Given a readable settings file whose saved customs include `MyMix`,
   `nostalgia --delete-preset My Mix` prints on stderr `nostalgia: --delete-preset takes a
   saved preset name, not "My Mix"; did you mean "MyMix"?` followed by the
   `Try 'nostalgia --help' for more information.` line, exits 2, and contacts no socket — it
   fails the same way with no player running.
2. `nostalgia --delete-preset MyMix` and `--delete-preset mymix` (a saved custom, any ASCII
   case) are sent to the player exactly as today: exit 0 when a player answers, the unchanged
   no-player report and exit 1 when none does. The new check never refuses a name the running
   player would delete.
3. `nostalgia --delete-preset Rock` (a built-in's name) with a readable settings file is refused
   with the same two-line shape — with a `did you mean` suffix only when a saved custom is a
   near miss — because the player would delete nothing; with no settings file readable it takes
   today's path: sent as-is, the loader's own stderr reports unchanged, no new refusal line.
4. `nostalgia --delete-preset MyMix` with no settings file readable — no path resolves, the file
   is missing, or the load fails — is sent exactly as today; no new refusal line appears.
5. A name that is neither a saved custom nor a near miss (`--delete-preset zzzq`) is refused
   with the same two-line shape and no `did you mean` suffix, matching `--view`'s non-near-miss
   behavior.
6. The existing refusals are unchanged: a missing, blank, or control-character-bearing
   `--delete-preset` value still prints `delete_preset_argument_text`'s two lines and exits 2.
7. The README, docs/usage.md, and docs/invariants.md `## Command line` sections name the new
   refusal, and the invariants entry's `Pinned by` list names tests that exist.

**Size.** Roughly 100–180 lines including tests: one text helper, one pre-send guard in the
Remote arm, the pure-function tests, and three documentation edits. The load seam, the candidate
list, the match rule, the refusal wording, the suffix format, the exit code, and the
pass-through cases are all fixed above; no design question is left open for the implementer.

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

## Done
