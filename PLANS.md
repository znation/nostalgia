# Plans

## Planned

_None yet._

### Remote control: seek five seconds back or forward with `--seek-back` and `--seek-forward` (planned 2026-12-11 by the plan role)

**Goal.** The remote control can seek to an absolute position with `--seek`, but the Left and
Right arrows, the OPTIONS `Back 5 seconds` and `Fwd 5 seconds` rows, and keypad 7 and 9 all step
the playing preview by five seconds, and no remote command does. Add `--seek-back` and
`--seek-forward`, two no-argument commands that map to the existing `Message::SeekBackward` and
`Message::SeekForward`, so a script steps exactly as the local controls do. With no preview
loaded they change nothing; they are not saved and change no setting.

**Approach.**

- `src/ipc.rs`: add `Command::SeekBack` and `Command::SeekForward` beside `Command::Seek`;
  `line()` returns `"seek-back"` and `"seek-forward"`, and `message()` returns the existing
  `Message::SeekBackward` and `Message::SeekForward`, which `src/ui/mod.rs` already routes to
  `handlers::mixer::seek_backward` and `handlers::mixer::seek_forward`; those forward a signed
  `views::SEEK_STEP_SECS` (five-second) offset to the audio backend. `parse_line` gets one-word
  `"seek-back"` and `"seek-forward"` arms taking no value, and the existing trailing
  extra-argument check refuses an argument after either. Update the enum, `line`, `message`, and
  `parse_line` doc comments to name both commands.
- No new message, handler, settings, or persistence change: the arrows' existing path is the
  whole behavior.
- `src/cli.rs`: map `--seek-back` and `--seek-forward` to those commands in `parse`, beside
  `--seek`; add both to `HELP_TEXT`'s remote-control block beside `--seek <seconds>`.
- Tests: `src/ipc.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds their
  message mappings to `each_command_maps_to_its_player_message`, adds `"seek-back now"` and
  `"seek-forward 5"` to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok seek-back\n"` and `"ok seek-forward\n"` to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds both to `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--seek-back", "5"]`),
  and to `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/transport_tests.rs` adds
  `remote_seek_steps_seek_like_the_arrows`: over `player_with_recording`, dispatch
  `Command::SeekBack.message()` then `Command::SeekForward.message()`, assert
  `AudioCall::SeekBy(-5)` then `AudioCall::SeekBy(5)`, no scheduled work, and shared state left
  at `AppState::default()`.
- `docs/usage.md` `## Remote control`: add both to the command list and say they step the
  playing preview five seconds back or forward exactly like the Left and Right arrows and the
  OPTIONS `Back 5 seconds` and `Fwd 5 seconds` rows, changing nothing when no preview is loaded;
  they take no value and refuse one in the existing usage-error style. Add them to the
  no-argument paragraph's list.
- `docs/invariants.md` `## Command line`: record that `seek-back` and `seek-forward` take no
  argument, parse back from their wire lines, and map to `Message::SeekBackward` and
  `Message::SeekForward`, so a remote step forwards the same signed five-second offset as the
  arrows; add `remote_seek_steps_seek_like_the_arrows` to `Pinned by`. `README.md`'s Usage
  remote-flag list gets both flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/transport_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a running player playing a preview, `nostalgia --seek-forward` exits 0 and the backend
  receives a five-second forward seek, so the readout resumes five seconds later; a following
  `nostalgia --seek-back` receives a five-second backward seek, exactly like pressing Right then
  Left. With no preview loaded, either command exits 0 and changes nothing.
- `--seek-back` or `--seek-forward` followed by another argument prints the usual two-line usage
  error and exits 2 without contacting the player; the wire lines `seek-back now` and
  `seek-forward 5` are refused by the listener with the unexpected-argument error, while
  `seek-back` and `seek-forward` alone are accepted and echoed.
- `docs/usage.md` lists both flags with their five-second step, `--help` and `README.md` name
  both, and `make check` passes.

### Remote control: jump to the list edges with `--first-track` and `--last-track` (planned 2026-12-11 by the plan role)

**Goal.** The remote control can step to the first or last song of the showing list, the jump
Ctrl+Z and Ctrl+B make and the OPTIONS `Start of list` and `End of list` rows make. Add
`--first-track` and `--last-track`, two no-argument commands that map to the existing
`Message::FirstTrack` and `Message::LastTrack`, so a script starts the list over or jumps to its
last row exactly as the local controls do. They ignore Shuffle and Repeat, change no setting,
and do nothing when no song list is showing.

**Approach.**

- `src/ipc.rs`: add `Command::FirstTrack` and `Command::LastTrack` beside
  `Command::PreviousAlbum`; `line()` returns `"first-track"` and `"last-track"`, and
  `message()` returns the existing `Message::FirstTrack` and `Message::LastTrack`, which
  `src/ui/mod.rs` already routes to
  `handlers::playback::stepping::jump_to_edge_track(player, false|true)`. `parse_line` gets
  one-word `"first-track"` and `"last-track"` arms taking no value, and the existing trailing
  extra-argument check refuses an argument after either. Update the enum, `line`, `message`, and
  `parse_line` doc comments to name both commands.
- `src/cli.rs`: map `--first-track` and `--last-track` to those commands in `parse`, beside
  `--prev-album`; add both to `HELP_TEXT`'s remote-control block beside `--next, --prev,
  --next-album, --prev-album`.
- No new message, handler, settings, or persistence change: `jump_to_edge_track` already reads
  the showing list, returns `Task::none()` on an empty list, and selects and plays the first or
  last row while ignoring Shuffle and Repeat.
- Tests: `src/ipc.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds their
  message mappings to `each_command_maps_to_its_player_message`, adds `"first-track now"` and
  `"last-track now"` to `an_unknown_or_malformed_line_is_refused`, and adds `"ok first-track\n"`
  and `"ok last-track\n"` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds both to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--first-track",
  "now"]`), and to `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/stepping_tests.rs` adds
  `remote_first_and_last_track_jump_like_ctrl_z_and_ctrl_b`: over
  `player_stepping_from(Some("song-1"))`, dispatch `Command::FirstTrack.message()` and see the
  selected row land at index 0, then `Command::LastTrack.message()` and see the last index, using
  the existing `assert_track_selected` helper.
- `docs/usage.md` `## Remote control`: add both to the command list and say they play the first
  or last song of the showing list exactly like Ctrl+Z and Ctrl+B and the OPTIONS `Start of
  list` and `End of list` rows, changing nothing when no song list is showing; they take no
  value and refuse one in the existing usage-error style. Add them to the no-argument paragraph's
  list.
- `docs/invariants.md` `## Command line`: record that `first-track` and `last-track` take no
  argument, parse back from their wire lines, and map to `Message::FirstTrack` and
  `Message::LastTrack`, so a remote jump runs the same `jump_to_edge_track` path as Ctrl+Z,
  Ctrl+B, and the OPTIONS rows; add `remote_first_and_last_track_jump_like_ctrl_z_and_ctrl_b`
  to `Pinned by`. `README.md`'s Usage remote-flag list gets both flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/stepping_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a loaded song list, `nostalgia --first-track` exits 0 and selects and plays the list's
  first row, and `nostalgia --last-track` selects and plays its last row, exactly like Ctrl+Z
  and Ctrl+B; both ignore Shuffle and Repeat. With no song list showing, either command exits 0
  and changes nothing.
- `--first-track` or `--last-track` followed by another argument prints the usual two-line
  usage error and exits 2 without contacting the player; the wire lines `first-track now` and
  `last-track now` are refused by the listener with the unexpected-argument error, while
  `first-track` and `last-track` alone are accepted and echoed as `ok first-track` and
  `ok last-track`.
- `docs/usage.md` lists both flags and their jump, `--help` and `README.md` name both, and
  `make check` passes.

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
