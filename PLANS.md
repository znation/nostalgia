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
