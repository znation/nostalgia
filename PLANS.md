# Plans

## Planned

### Seek to a percentage with the top-row number keys (planned 2026-12-11 by the plan role)

**Goal.** Classic Winamp's top-row number keys seek the playing track: `1` through `9` jump to
10% through 90% of its length, and `0` jumps to its end (100%). Nostalgia leaves those keys
unbound (`shortcut`'s own doc says "top-row digits stay unbound here"), so this is a missing
classic hotkey. The keypad digits keep their existing transport bindings; only the number row
above the letters seeks.

**Approach.**

- `src/ui/message.rs`: add `SeekToPercent(u8)` beside `SeekBackward`/`SeekForward`, documented as
a percentage (1–100) of the loaded preview's known length; it is a no-op without a known length
and while a transport transition is still reaching the backend.
- `src/ui/shortcuts.rs`: add `seek_percent_shortcut(key: &Key, location: Location, modifiers:
Modifiers) -> Option<Message>` and call it in `classic_message_for` after `numpad_shortcut`, so a
keypad digit keeps its message. It returns `None` unless `location == Location::Standard`, no
Control/Alt/Logo is held (Shift is allowed, like the letter bindings), and the key is
`Key::Character` exactly `"1"`..`"9"` or `"0"`; it maps them to `SeekToPercent(10)`..
`SeekToPercent(90)` and `SeekToPercent(100)`. `Ctrl+Shift+1` is claimed earlier by
`playlist_sort_shortcut`, so the sort chord keeps working. Update `shortcut`'s doc comment, which
currently says top-row digits stay unbound, and `message_for`'s binding list.
- `src/ui/mod.rs`: dispatch `Message::SeekToPercent(percent)` to the new handler beside the other
seek arms.
- `src/ui/handlers/playback/preview.rs`: add `seek_to_percent(player: &mut WinampPlayer, percent:
u8) -> Task<Message>`. It returns no work while `player.pending_position_transitions > 0` (the
same guard `remote_seek` uses, so a press racing a Stop cannot revive the discarded preview),
reads `player.playback_duration` (which Stop and a new selection clear, so it stands in for a
loaded preview), does nothing when it is `None` or zero, and otherwise calls the existing
`seek_preview_to` with `duration * u32::from(percent.min(100)) / 100` — integer Duration
arithmetic, so a 3:20 preview's 10% is exactly 0:20. Document that it shares `seek_preview_to`
with the seek bar's release and Jump to time.
- `src/ui/shortcuts/tests.rs`: a new test maps plain and Shift-held `"1"`..`"9"`/`"0"` at
`Location::Standard` to `SeekToPercent(10..90,100)`; Ctrl, Alt, and Logo chords with those
digits map to nothing. `message_for_leaves_other_digits_unbound` currently expects every
top-row digit to map nothing: keep its keypad `0`/`+` checks and replace its top-row loop with
the percent assertions. `ctrl_shift_1_needs_exactly_control_and_shift` currently lists
`Modifiers::NONE` (and `SHIFT`) among the digit-1 chords that map nothing; drop those two from
the no-message list and keep asserting the Control chords (Ctrl alone, Ctrl+Alt+Shift,
Ctrl+Logo+Shift) still map nothing. The existing numpad tests stay as they are.
- `src/ui/tests/seek_preview_tests.rs`: use `player_playing_preview` plus `playback_duration =
Some(Duration::from_secs(200))` and assert `Message::SeekToPercent(10)` reaches the recording as
`AudioCall::SeekTo(Duration::from_secs(20))`, sets `player.playback_position` to 20s, and bumps
`position_epoch`; `SeekToPercent(100)` seeks to 200s. Add no-op tests for no known duration and
for a press while `Message::Stop`'s transition is pending (no backend call, position, or epoch
change).
- `docs/usage.md`: in the keyboard paragraph, add that the top-row digits `1`–`9` seek to 10%–90%
and `0` to the end of the loaded preview, doing nothing without a known length or during a
transport transition, while keypad digits keep their transport bindings.
- `docs/invariants.md`: add a `## Percent seek keys` section (guarantee, enforced by, pinned by,
history); change `## Numpad keys`'s "Top-row digits … stay unbound" sentence to point at the new
section; add top-row percent digits to `## Configurable keymap`'s list of fixed bindings.

**Files touched.** `src/ui/message.rs`, `src/ui/shortcuts.rs`, `src/ui/mod.rs`,
`src/ui/handlers/playback/preview.rs`, `src/ui/shortcuts/tests.rs`,
`src/ui/tests/seek_preview_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a playing or paused preview whose length is 3:20 (200s), pressing `1` moves the readout
position to 0:20, `5` to 1:40, and `0` to 3:20; the audio backend records exactly one absolute
seek per press, and a position reply issued before the press can no longer overwrite the new
position.
- Pressing one of those digits with no known preview length, with a zero length, or while a Play,
Pause, Stop, track selection, or URL play is still reaching the backend changes nothing: no
backend seek, no position change, and no epoch bump.
- Keypad `1` and `3` still jump ten songs, keypad `7`/`9` still seek five seconds, keypad `0`
stays unbound, Ctrl/Alt/Logo plus a top-row digit still maps to nothing, and digits typed into a
focused text box keep editing the box.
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
