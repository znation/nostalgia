# Plans

## Planned

### Remote control: quit the running player with `--quit` (planned 2026-12-11 by the plan role)

**Why.** Remote control reaches the transport, the two separate windows, the panel toggles,
volume, balance, seek, the visualizer, and Play URL, but it cannot stop the player. A script that
starts a player has to kill it by PID or open its window by hand, although the player already
exits through one path: the title bar's `✕`, which publishes `Message::CloseWindow` and runs
`iced::exit`. A `quit` command closes that gap with no new UI and no new exit path.

**Approach.**

- `src/cli.rs`: add `"--quit" => CliAction::Remote(Command::Quit)` beside the other no-argument
  remote flags, and list `--quit` in `HELP_TEXT`'s remote-control block. It takes no value, so an
  argument after it already reaches the shared `CliAction::ExtraArgument` error before any socket
  is resolved.
- `src/ipc.rs`: add `Command::Quit`, with `line()` returning `"quit"`, `parse_line()` accepting the
  bare word, and `message()` returning `Message::CloseWindow`. Give the variant and the parse arm
  doc comments that say it exits like the title bar's close button.
- `src/ipc.rs` (`unix::reply_for` / `unix::serve_connections`): write a quit's `ok quit` reply
  before queuing `Message::CloseWindow`, so a client never reports a refusal for a player that is
  already exiting. Return the reply line plus an optional post-reply message from `reply_for`;
  `serve_connections` writes the line and then sends that stored message. Every other command
  keeps its current queue-then-reply order. Add a comment saying why quit alone is reordered.
- `src/ui/message.rs`, `src/ui/handlers/window.rs`: extend the `CloseWindow` variant and
  `close_window` docs to name the remote `quit` command as a second publisher of the existing
  close path. Neither behavior changes.
- Docs: add `--quit` to README.md's remote-control flag list and to `docs/usage.md`'s
  `## Remote control` list, plus one sentence that `quit` exits through the title bar's `✕` path
  and takes no argument. `docs/invariants.md`'s `## Command line` guarantee gains the quit
  mapping, the reply-before-close ordering, and the new test names in its `Pinned by` list; its
  `History` line records the addition.

**Tests.**

- `src/cli.rs`: assert `run(&["--quit"])` is `CliAction::Remote(Command::Quit)`; add `--quit` to
  `help_text_names_every_flag_and_variable`'s needles; a `--quit extra` case in the existing
  extra-argument test.
- `src/ipc.rs`: add `Command::Quit` to `every_command_parses_back_from_its_wire_line` and a
  `matches!(Command::Quit.message(), Message::CloseWindow)` arm to
  `each_command_maps_to_its_player_message`; assert `parse_line("quit extra")` is refused. Add a
  Unix test beside `a_long_play_url_round_trips_through_the_listener` —
  `a_quit_command_is_acknowledged_and_reaches_the_player` — that spawns a listener, calls
  `send(&path, Command::Quit)` (proving `ok quit` arrived), then receives `Message::CloseWindow`
  from the listener's receiver within the timeout, and cleans up its socket directory.

**Acceptance criteria.**

- With a player running, `nostalgia --quit` prints no usage error, exits 0, and the player exits
  through the same `Message::CloseWindow` path as the title bar's `✕`.
- The client's `ok quit` reply is written before the close message is queued; the round-trip test
  above observes the acceptance and then the `Message::CloseWindow` delivery.
- `nostalgia --quit extra` prints the existing unexpected-argument error, names both the flag and
  the extra argument, and exits 2 without contacting the player; with no player running,
  `nostalgia --quit` prints the existing no-player-answers line and exits 1.
- `nostalgia --help`, README.md, `docs/usage.md`, and `docs/invariants.md` list `--quit`; the
  existing `window_tests.rs` `CloseWindow` scheduling test still passes unchanged.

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
