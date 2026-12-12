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

### Remote control: open a browse root view with `--view <name>` (planned 2026-12-11 by the plan role)

**Goal.** The browse view's own buttons — All Songs, All Albums, Recently Added, Recently Played,
Playlists, Genres, Years, and Composers — are the only way to reach those root lists, and no
remote command reaches any of them, so a script can search or step a list but cannot choose which
root list it is looking at. Add one remote command, `view <name>`, whose argument names one of the
eight root views, and a matching `--view <name>` flag. Each name maps to the existing
`Message::ShowAllSongs`, `ShowAllAlbums`, `ShowRecentlyAdded`, `ShowRecentlyPlayed`,
`ShowPlaylists`, `ShowGenres`, `ShowYears`, or `ShowComposers`, so a remote press runs exactly the
same handler as the button: it switches the view, leaves an active search and closes Jump to File,
and starts that list's fetch at the top. No new message, handler, view, or setting is added.

**Approach.**

- `src/ipc/protocol.rs`: add a small `ViewName` enum (`AllSongs`, `AllAlbums`, `RecentlyAdded`,
`RecentlyPlayed`, `Playlists`, `Genres`, `Years`, `Composers`) with `key()` returning `"all-songs"`,
`"all-albums"`, `"recently-added"`, `"recently-played"`, `"playlists"`, `"genres"`, `"years"`, and
`"composers"`, and `from_key` accepting exactly those words (case-sensitive, like
`VisualizerMode::from_key`). Expose an `ALL` list for the round-trip tests and the CLI. Add
`Command::View(ViewName)` at the end of the enum as it stands when implemented, documented as the
remote twin of the eight root-view buttons. `line()` returns `view <name>`; `message()` maps each
name to its existing `Message::Show*`; `parse_line` gets a `"view"` arm that requires one following
word, rejects a missing or unknown word with a message naming the accepted words, and leaves the
existing trailing-argument check to refuse a second word. Extend the enum, `line`, `message`, and
`parse_line` doc comments to name the command.
- `src/cli.rs`: add `CliAction::ViewArgument(Option<String>)`, a `view_action` beside
`visualizer_action` that accepts a name from `ViewName::from_key` and otherwise reports the typed
value or its absence, a `view_argument_text` two-line error naming `--view` and the accepted
words, the `--view` arm in `parse`, the `ViewArgument` arm in `main` beside `VisualizerArgument`,
and a `--view <all-songs|all-albums|recently-added|recently-played|playlists|genres|years|composers>`
line in `HELP_TEXT`.
- Tests: `src/ipc/tests.rs` adds every `ViewName` to `every_command_parses_back_from_its_wire_line`
and `each_command_maps_to_its_player_message`, adds a `a_view_name_is_one_of_the_eight_roots` test
(accepted words, plus missing, unknown, wrongly-cased, and trailing-word lines refused), and adds
`"view"`, `"view songs"`, `"view Genres"`, and `"view genres extra"` to
`an_unknown_or_malformed_line_is_refused`; `src/cli.rs` tests add `--view` for every name to
`remote_flags_parse_to_their_commands`, a `view_takes_one_of_the_eight_root_names` test mirroring
`visualizer_takes_one_of_the_three_saved_mode_words`, `--view genres extra` to
`an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, `--view` to
`help_text_names_every_flag_and_variable`, and a `view_argument_text` test.
`src/ui/tests/flat_lists_tests.rs` adds `remote_view_command_switches_to_each_root_view`, which
starts from a Songs view with an active search and Jump to File open, dispatches each
`crate::ipc::Command::View(name).message()`, and asserts the matching `CurrentView`, that the
search is cleared and Jump to File closed, and that the other lists and the current track are
unchanged.
- `src/repo_hygiene.rs`: add `"--view"` to `the_readme_documents_the_cli_flags`'s flag list.
- `docs/usage.md` `## Remote control`: add `--view <name>` to the command list and describe it
beside the browse-navigation commands: it opens the named root list exactly like that view's
button — All Songs, All Albums, Recently Added, Recently Played, Playlists, Genres, Years, or
Composers — leaving an active search and closing Jump to File, then fetching that list at its top;
an unknown or missing name is refused. Record it in the no-value/one-value rule for flags.
- `docs/invariants.md` `## Command line`: after the browse-navigation paragraph, record that
`view` takes one of the eight root names, parses back from its wire line, and maps to the existing
`Message::Show*` so each runs the button's handler; add the new UI test name to that section's
`Pinned by`. `## Browse views` (or the section naming the root-view buttons) gains the remote
route beside the buttons.
- `README.md`'s Usage remote-flag list gets `--view <name>`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/flat_lists_tests.rs`, `docs/usage.md`, `docs/invariants.md`,
`README.md`.

**Acceptance criteria.**

- Starting from a showing list with an active search, `nostalgia --view genres` exits 0, clears the
search, closes Jump to File, switches the browse view to Genres, and begins loading the Genres
list; each of the other seven names does the same for its own list. The other browse buffers, the
selection they hold, the current track, playback, and saved settings are unchanged.
- The accepted names are exactly `all-songs`, `all-albums`, `recently-added`, `recently-played`,
`playlists`, `genres`, `years`, and `composers`; each round-trips through the socket as
`view <name>`.
- `--view` with no value, or with a word not in that set, prints a two-line usage error naming
`--view` and the accepted names and exits 2 without contacting the player; `--view genres extra`
reports the extra argument instead of an unknown flag. The listener refuses `view`, `view songs`,
`view Genres`, and `view genres extra`, while `view genres` is accepted and echoed.
- `docs/usage.md` lists `--view` and its behavior, `--help` and `README.md` name it,
`docs/invariants.md` records the mapping, and `make check` passes.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.
