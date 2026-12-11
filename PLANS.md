# Plans

## Planned

### Remote control: fade the playing song out and stop with `--fade-stop` (planned 2026-12-11 by the plan role)

**Goal.** The remote control can start, pause, stop, seek, and adjust the volume, but it cannot
run the player's graceful stop: Shift+V, a Shift-held Stop click, and the OPTIONS `Stop with
fadeout` row all publish `Message::FadeOutAndStop`, fading the playing preview down over the
saved `fade_out_secs` and then stopping. Add `--fade-stop`, a no-argument command over the local
socket mapping to that existing message, so a script can fade the player out and stop it exactly
as the keyboard does. While paused or stopped it acts as a plain Stop, like the local control; it
is not saved and it never changes the saved volume.

**Approach.**

- `src/ipc.rs`: add `Command::FadeStop` beside `Command::Stop`; `line()` returns `"fade-stop"`;
  `message()` returns the existing `Message::FadeOutAndStop`; `parse_line` gets a one-word
  `"fade-stop"` arm (the existing trailing extra-argument check refuses an argument after it).
  Update the enum, `line`, `message`, and `parse_line` doc comments to name the command.
- No message, handler, settings, or persistence change: `src/ui/handlers/playback/fade.rs`
  already owns the fade ticks, the `fade_out_total = fade_out_secs * 4` countdown, the volume
  restore, and the paused-or-stopped-acts-as-Stop behavior.
- `src/cli.rs`: map `--fade-stop` to `Command::FadeStop` in `parse`, beside `--stop`; add it to
  `HELP_TEXT`'s remote-control block beside `--stop`.
- Tests: `src/ipc.rs` adds `Command::FadeStop` to
  `every_command_parses_back_from_its_wire_line` and `each_command_maps_to_its_player_message`,
  adds `"fade-stop on"` to `an_unknown_or_malformed_line_is_refused`, and adds
  `"ok fade-stop\n"` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds `--fade-stop` to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (`["--fade-stop", "now"]`),
  and to `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds `--fade-stop` to
  `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/fade_tests.rs` adds
  `remote_fade_stop_starts_the_fade_like_shift_v`: dispatch `Command::FadeStop.message()` for a
  playing player with a known saved `fade_out_secs`, assert the same `fade_out_total` and
  `fade_out_ticks` and the same volume stepping a `Message::FadeOutAndStop` produces, and assert
  a second remote press does not restart the countdown; add that on a stopped player it schedules
  no fade and leaves `fade_out_ticks` at zero.
- `docs/usage.md` `## Remote control`: add `--fade-stop` to the command list and say it fades the
  playing song out over the saved fade length and then stops, exactly like Shift+V, a Shift-held
  Stop click, and the OPTIONS `Stop with fadeout` row; while paused or stopped it acts as Stop;
  it takes no value, refuses one in the existing usage-error style, leaves the saved volume
  unchanged, and is not saved as a setting.
- `docs/invariants.md` `## Command line`: record that `fade-stop` takes no argument, parses back
  from its wire line, and maps to the shared `Message::FadeOutAndStop`, so a remote fade runs the
  local handler and leaves the saved volume alone; add the new test names to `Pinned by`.
  `README.md`'s Usage remote-flag list gets `--fade-stop`.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/fade_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a playing preview and the default two-second fade, `nostalgia --fade-stop` exits 0 and the
  player's volume steps down over eight 250 ms ticks and then stops; the settings file's saved
  volume line is unchanged, and the readout returns to the stopped display.
- A second `--fade-stop` during the fade does not restart the countdown; Play mid-fade restores
  the volume and cancels the rest, like Shift+V.
- With the player paused or stopped, `--fade-stop` exits 0 and acts as Stop, scheduling no fade
  ticks.
- An argument after the flag prints the usual two-line usage error and exits 2 without contacting
  the player; the wire line `fade-stop on` is refused by the listener with the unexpected-argument
  error.
- `make check` passes.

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
