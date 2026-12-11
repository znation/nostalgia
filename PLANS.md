# Plans

## Planned

_None yet._

### Play URL: reopen the panel with the last URL played (planned 2026-12-11 by the plan role)

**Why.** The Play URL panel plays a stream but forgets it: every open starts with an empty box,
and a remote `--play-url` leaves nothing for the local panel to reuse, so a listener replaying
the same internet-radio URL retypes it each session. Winamp's Open URL dialog keeps the last URL;
the settings file already persists player-owned free text through the `title_format=` and `skin=`
lines, so a `last_play_url=` line fits the existing seam.

**Approach.**

- `src/ui/player.rs`: add `pub(in crate::ui) last_play_url: Option<String>` beside
  `play_url_url`, documented as the last URL a `play_url` call accepted (not the last typed
  text), persisted as `last_play_url=` and used to seed the panel; initialize it `None`.
- `src/ui/message.rs`: extend `Message::PlayUrlSettled` to
  `{ submission, url: String, result }`, so a settle carries the URL its task played. The submit
  closure in `play_url_submitted` moves the trimmed URL into the message and keeps the existing
  `log_url` clone for the stderr failure report.
- `src/ui/handlers/play_url.rs`:
  - `toggle_play_url` seeds `play_url_url` from `last_play_url` (empty when `None`) instead of
    clearing it; keep the existing focus/select-all batch so a seeded URL is selected and typing
    replaces it.
  - `play_url_settled` takes the new `url`; on a matching `Ok(())` set `last_play_url = Some(url)`
    before closing and clearing the panel. A matching `Err(..)` and a settle whose `submission`
    no longer matches `play_url_epoch` leave `last_play_url` unchanged.
- `src/ui/player/persist.rs`: `adopt_saved_settings` sets `last_play_url` from
  `saved.last_play_url()`; `persist_settings_if_changed` sets
  `snapshot.set_last_play_url(self.last_play_url.clone())` beside the other player-owned values.
- `src/settings.rs`: add `last_play_url: Option<String>` beside `skin`; `Default` and
  `from_state_with_maps` start it `None`; add `last_play_url()` / `set_last_play_url()` with the
  same player-owned doc as `title_format`; include the field in
  `scalars_match_with_state_maps`'s exhaustive destructuring/comparison and in `merged_with`
  through `merged_field`; `apply_to` leaves it alone (the player owns it).
- `src/settings/text/encode.rs`: emit a conditional `last_play_url=` line through `one_line`
  when it is `Some`, and no line when it is `None`.
- `src/settings/text/mod.rs`: parse `last_play_url` with `non_empty`, beside `skin`.
- Docs: `docs/usage.md`'s Play URL paragraph says the panel opens with the last URL it played,
  selected, and that a successful submit stores it while a failed or blank submit leaves it
  alone; replace the "a URL is played, never stored" wording. `docs/invariants.md`'s
  `## Play URL panel` records the seeding, the record on a matching success, and no record on a
  failure or stale settle; `## Settings persistence` adds the last-played URL to its field list.
  Add the new tests to the `Pinned by` lists.

**Tests.**

- `src/ui/tests/play_url_tests.rs`: update every existing `Message::PlayUrlSettled` construction
  with the URL; add `opening_the_play_url_panel_seeds_the_last_played_url`,
  `a_successful_submit_records_the_last_played_url`,
  `a_failed_submit_keeps_the_previous_last_played_url`, and
  `a_stale_success_does_not_record_the_last_played_url`. Each drives the handlers with a seeded
  player and asserts `WinampPlayer::last_play_url` and the reopened box.
- `src/settings/tests.rs`: `last_play_url_round_trips_and_defaults_to_none`, mirroring
  `skin_path_round_trips_and_defaults_to_none`: an absent or empty value parses to `None` and
  writes no line, while a set URL writes one line and parses back.
- `src/settings/file_store/tests.rs`: a merge test that two stores loading the same file keep a
  last URL one changed while the other left it alone, mirroring
  `a_save_keeps_a_setting_another_store_changed_since_this_store_loaded`.

**Acceptance criteria.**

- Play `https://example.test/radio`, close the panel, and reopen it: the box holds that URL,
  selected, and pressing Enter replays it.
- Relaunch after that play: the panel opens with that URL, and the settings file holds exactly
  one `last_play_url=https://example.test/radio` line; before any URL succeeds the file has no
  `last_play_url=` line.
- A refused submit (for example `http://example.test/radio`) or a blank box leaves the prior
  last URL in the file and as the next open's seed; a stale success from an earlier panel
  session changes neither.
- A remote `--play-url` success updates the seed the same way, so the next local open shows it.
- `make check` passes.

### Remote control: toggle the equalizer and library panels with `--equalizer` and `--library` (planned 2026-12-11 by the plan role)

**Goal.** The remote control reaches the transport, both separate windows, and many of the
OPTIONS menu's flags, but the menu's two main-window layout rows — `Equalizer: Shown/Hidden` and `Library:
Shown/Hidden` — still have no remote publisher, so a script cannot set up or restore a minimal
player. Add `--equalizer` and `--library`, each a no-argument toggle over the local socket that
runs the same handler as the local control and is saved like it. Neither command touches the
EQ's on/off state or the LCD's visualizer drawing (`--visualizer` keeps that job).

**Approach.**

- `src/ipc.rs`: add `Command::EqualizerPanel` and `Command::LibraryPanel` beside the other
toggle variants. `line()` returns `"equalizer"` and `"library"`; `message()` returns the
existing `Message::ToggleEqualizerPanel` and `Message::ToggleLibraryPanel`, so no new message
variant or handler is added; `parse_line` gets one-word arms for both (the existing trailing
`if let Some(extra) = parts.next()` then refuses an argument after either). Update the enum,
`line`, `message`, and `parse_line` doc comments to name the two commands.
- `src/cli.rs`: map `--equalizer` to `Command::EqualizerPanel` and `--library` to
`Command::LibraryPanel` in `parse`, beside the other no-argument remote flags (the post-flag
check already turns an extra argument into `CliAction::ExtraArgument`). Add both to
`HELP_TEXT`'s remote-control block, keeping the list's existing order next to the other
toggles.
- `src/ui/message.rs` and `src/ui/handlers/window/main_window.rs`: update the doc comments that
name the panel toggles' publishers. The equalizer toggle's publishers include the `EQ` button,
the `E` key, Alt+G, and the OPTIONS row; the library toggle's only publisher is the OPTIONS row,
so also correct `ToggleLibraryPanel`'s doc comment, which currently names a `PL` button that
publishes `TogglePlaylistWindow` instead. Both now also name the remote command. No behavior
change.
- Tests: `src/ipc.rs` adds both to `every_command_parses_back_from_its_wire_line` and
`each_command_maps_to_its_player_message`, and adds `"equalizer on"` / `"library on"` to
`an_unknown_or_malformed_line_is_refused`. `src/cli.rs` adds both to
`remote_flags_parse_to_their_commands`, to
`an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and to
`help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
`the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/panels_tests.rs`
adds `remote_panel_commands_toggle_the_sections`, dispatching
`Command::EqualizerPanel.message()` and `Command::LibraryPanel.message()` through `update`: each
flips its `eq_panel_visible` or `library_panel_visible` flag, and a shaded player ignores both,
like the local toggles.
- `docs/usage.md` `## Remote control`: add both to the command list and say they toggle the same
sections the OPTIONS rows do — the equalizer section like the `EQ` button, the `E` key, and
Alt+G, and the library section like no other control today — that the choice is saved like the
local toggle, that they do nothing while the window is rolled up, and that `--equalizer` is the
panel's shown/hidden state only: it never changes the equalizer's on/off state, curve, or
preset, and never the LCD's drawing.
- `docs/invariants.md` `## Command line`: record that both take no argument, parse back from
their wire lines, and map to the shared panel-toggle messages so a remote toggle runs the
local handler and persists through the existing snapshot; `## UI layout` lists the remote
commands among the panel toggles' publishers. `README.md`'s Usage remote-flag list gets both
flags.

**Files touched.** `src/ipc.rs`, `src/cli.rs`, `src/repo_hygiene.rs`, `src/ui/message.rs`,
`src/ui/handlers/window/main_window.rs`, `src/ui/tests/panels_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With a running player showing both sections, `nostalgia --equalizer` exits 0 after the
player accepts it, hides the `NOSTALGIA EQUALIZER` section, and the next settings save holds
`eq_panel_visible=false`; a second invocation restores the section and saves `true`. The
equalizer's on/off state, curve, preset, and playback are unchanged throughout.
- `nostalgia --library` likewise hides then restores the `NOSTALGIA LIBRARY` section and saves
`library_panel_visible=false` then `true`, changing no playback, browse, search, or selection
state.
- After either command's result is saved, relaunching reopens with that section shown or hidden.
- An extra argument after either flag prints the usual two-line usage error and exits 2 without
contacting the player; the wire lines `equalizer on` and `library on` are refused by the
listener with the unexpected-argument error.
- While the window is rolled up, either command changes no flag and schedules no work, like the
`E` key and the panel handlers today.
- `nostalgia --visualizer scope` still selects the LCD's oscilloscope, and `--equalizer` leaves
the LCD's drawing unchanged.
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
