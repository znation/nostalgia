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

### Play a chosen song next from the browse context menu (planned 2026-12-11 by the plan role)

**Goal.** The three song lists' right-click menu can open File info, save the list, and append to a
saved list, but it cannot say "play this one next": the Next button and key and the end-of-preview
advance always follow the list's Shuffle/Repeat arithmetic. Add a `Play next` row to the song
lists' context menu (`Songs`, `All Songs`, `Recently Played`) that queues exactly one song, and
make the next forward step play that row instead of the arithmetic's choice. Opening the menu
again on the queued row labels the row `Cancel play next`; choosing it clears the queue. The
queue belongs to the list revision that queued it, is never persisted, and is discarded unplayed
once that list or the queued row no longer matches.

**Approach.**

- `src/ui/player.rs`: add a crate-visible `struct PlayNext { view: CurrentView, epoch: u64,
  index: usize, song_id: String }` and a `play_next: Option<PlayNext>` field on `WinampPlayer`,
  initialized `None` in the constructor beside `browse_context_open` and left out of settings
  (nothing is saved or restored).
- `src/ui/message/context.rs`: add `BrowseContextAction::PlayNext`, documented as the song levels'
  one-row queue toggle. `src/ui/message.rs`: add `Message::PlayNextSelected` beside
  `AddToListSelected` and route it in `src/ui/mod.rs` beside the other `handlers::browse::context`
  arms.
- `src/ui/handlers/save_list.rs`: widen `saveable_songs` to `pub(in crate::ui)` so the context
  handler and the overlay reuse the one definition of the three song views instead of repeating
  the match.
- `src/ui/handlers/browse/context.rs`: `context_rows_for` gains a `queued_here: bool` parameter
  and inserts the row immediately after `File info` on the song levels, labelled `Play next`
  (`queued_here` false) or `Cancel play next` (true). Dispatch `BrowseContextAction::PlayNext` to
  `Message::PlayNextSelected`. Add `play_next_matches_selection(player) -> bool` (the pending's
  view, the showing list's epoch, the selected index, and that index's song id all match) and
  `play_next_selected(player)`: when `play_next_matches_selection` holds, clear `play_next`;
  otherwise capture the selected row's view, epoch, index, and id into `play_next`. Both are
  no-ops when the showing view is not one of the three song views or no row is selected. Choosing
  the row changes no selection, view, playback, or settings.
- `src/ui/screen/overlay.rs`: pass
  `handlers::browse::context::play_next_matches_selection(player)` as the new argument;
  `src/ui/views/browse_context.rs` threads it to `context_rows_for` (and its test helper follows).
- `src/ui/handlers/playback/stepping.rs`: add `take_play_next(player) -> Option<(u64, usize)>`: take
  the pending queue, and return its `(epoch, index)` only when its view equals
  `current_view`, its epoch equals that showing list's epoch, and the song at `index` still has the
  stored id; otherwise return `None`, so the stale pending is dropped. In `step_track`, after the
  Previous restart branch and only when `forward`, call it and, on `Some`, return
  `super::select_landed_track(player, epoch, index)` before the state lock and the Shuffle/Repeat
  arithmetic. Previous never consumes it.
- `src/ui/handlers/playback/preview.rs` `playback_finished`: after the `stop_after_current` and
  `manual_advance` early stops and before the Shuffle-round-end and `url:` checks, drop the state
  lock and call `take_play_next`; on `Some`, set `player.playback_position = None` and return
  `super::select_landed_track` exactly as the normal advance path does. A stale queue falls
  through to the existing arithmetic. This makes the queued row win over Shuffle, Repeat, the
  shuffle round's end, and the end of the list, while those two explicit stop settings still stop
  a natural end and leave the pending for a later Next.
- Tests: add `src/ui/tests/play_next_tests.rs` (register it in `src/ui/tests/mod.rs`) using the
  suite's `update`/`assert_track_selected`/`assert_no_task` helpers and `preview_end_tests.rs`'s
  finished-preview setup. Cover: the row appears only on the three song views; choosing it plays
  nothing and the next `Message::NextTrack` selects the queued index even on the last row with
  Repeat off and Shuffle on; the following Next steps normally; a finished preview selects it;
  reopening the menu on it labels the row `Cancel play next` and choosing that row clears it so
  the next step is normal; queueing another row replaces it; a view change and a changed epoch
  discard it unplayed; Stop after current and Manual advance still stop a natural end and leave it
  for the next Next; Previous ignores it and it is absent after `test_player`. Extend
  `src/ui/views/tests/browse_context.rs` for the four-argument helper and the two labels.
- `docs/usage.md`: in the browse context-menu paragraph, add `Play next` to the song levels' rows
  (why only those levels offer it), the `Cancel play next` label, what the next forward step then
  plays, its precedence over Shuffle/Repeat/the list's end, that the two stop settings still stop
  a natural end, and that a view/list change drops it. `docs/invariants.md`: extend `## Browse row
  context menu` with the row and add a `## Play next queue` section recording the view/epoch/index/
  id binding, the consume-before-arithmetic rule, the stale drop, and that it is not persisted,
  with the new test names under `Pinned by`.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/message/context.rs`,
`src/ui/mod.rs`, `src/ui/handlers/save_list.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/playback/stepping.rs`, `src/ui/handlers/playback/preview.rs`,
`src/ui/screen/overlay.rs`, `src/ui/views/browse_context.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/play_next_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- Right-pressing a row on `Songs`, `All Songs`, or `Recently Played` draws `Play next` immediately
  after `File info`; `Artists`, `Albums`, `All Albums`, `Playlists`, `Genres`, `Years`,
  `Composers`, and `Recently Added` draw no such row. Choosing it closes the menu and leaves the
  view, selected row, current track, playback, and saved settings byte-for-byte unchanged.
- With no pending queue, choosing `Play next` on row 2 and then pressing Next selects and plays row
  2 instead of the row after the current track — also when row 2 is the list's last row with
  Repeat off, and when Shuffle would have picked another song. The following Next follows the
  ordinary Shuffle/Repeat rule (with Shuffle off, the row after row 2), and a preview that
  finishes on its own likewise selects row 2.
- Reopening the menu on the queued row draws `Cancel play next`; choosing it clears the queue and
  the next Next selects the normal successor, with nothing else changed. Choosing `Play next` on a
  different row replaces the pending one, so only the later row plays next.
- After the queued song's view changes (for example Artists), after a reload, sort, reverse, or
  delete changes that list's epoch, or after the row at the queued index no longer carries the
  queued id, the next forward step follows the normal Shuffle/Repeat arithmetic and never plays
  the stale row or reports an error.
- With Stop after current armed or Manual playlist advance on, a finished preview still stops and
  the pending row stays queued; a later Next plays it. Previous always follows its normal rule and
  never consumes the queue. A relaunch has no pending row.
- `docs/usage.md` and `docs/invariants.md` describe the row, its labels, and the drop/stop rules,
  and `make check` passes.

### Show each saved list's song count on its Playlists row (planned 2026-12-11 by the plan role)

**Goal.** The Playlists view lists the library's playlists and, beneath them, the user's saved
lists, but every row's secondary label is the same `View Songs` hint, so a saved list's size is
visible only after opening it. After this change a saved list's row shows how many song ids it
stores at the right — `1 song` or `N songs` — like an artist row's album count, while a library
playlist row keeps the `View Songs` hint because an Apple Music playlist listing reports no count.
The count is display data derived from `SavedPlaylist::song_ids`; it persists nothing new,
schedules no fetch, and changes no row press, sort, or playback behavior.

**Approach.**

- `src/library.rs`: add `pub song_count: Option<usize>` to `Playlist`, documented as the number of
  song ids a saved list's row stands for and `None` when the source reports none (every library
  playlist). Mark it `#[serde(skip)]` so it is derived data, not an Apple Music field: a `Playlist`
  still serializes exactly as `{id,name}`, and a payload without the field deserializes to `None`,
  so the offline browse cache stays compatible and its cached library rows keep the hint.
- `src/apple_music/rest/wire/mapping.rs`: `into_playlist` initializes `song_count: None`;
  `src/sample_library.rs`'s three playlist literals and `src/test_support/fixtures.rs`'s
  `sample_playlist` do the same.
- `src/ui/handlers/browse.rs`: `saved_playlist_rows` sets
  `song_count: Some(saved.song_ids.len())`, so both a fresh Playlists fetch
  (`playlist_rows_with_saved`) and `refresh_saved_playlist_rows` (the save, rename, and
  delete-list paths) build counted saved rows.
- `src/ui/views/browse/rows/text.rs`: add a pure
  `playlist_count_label(count: Option<usize>) -> Cow<'static, str>` returning `"View Songs"` for
  `None`, `"1 song"` for one, and `"N songs"` otherwise (including `"0 songs"`), and use it as
  `playlist_row`'s secondary label in place of the `"View Songs"` constant; update the row's doc
  comment.
- `src/ui/handlers/save_list.rs`: add a private `sync_saved_playlist_row_count(player, name)` that
  finds the saved list by name ignoring case (like `saved_playlist_index`) and, when the cached
  Playlists list holds a sentinel row (`SAVED_PLAYLIST_ROW_ID`) with that name, writes
  `row.song_count = Some(len)` in place — the same in-place row edit `rename_list_submitted` makes
  for a row's name. Call it after `add_to_list_submitted` appends an id and after
  `remove_saved_list_song` removes one while the list survives, so a cached Playlists row's count
  never goes stale and the Playlists selection and epoch stay untouched. The save path keeps its
  `refresh_saved_playlist_rows` rebuild (now with counts); removing the last song still deletes
  the row and the saved list.
- Tests. `src/ui/views/tests/browse.rs`: cover `playlist_count_label` for `None`, `0`, `1`, and `3`
  and update `playlist_row_uses_name_and_the_view_songs_hint` so a `Playlist` with `Some(3)`
  yields `"3 songs"` while `sample_playlist()` still yields `"View Songs"`. `src/library/tests.rs`:
  pin that `Playlist` serializes without `song_count` and deserializes a payload lacking it to
  `None`. `src/ui/tests/save_list_tests.rs`: in a player built by `player_showing_playlists`,
  assert the saved row carries `Some(1)` and renders `"1 song"`; drive
  `Message::AddToListSubmitted` for a second song and assert that row now carries `Some(2)`;
  delete one song from the opened saved list and assert the row drops to `Some(1)`; re-save the
  list with `numbered_songs(3)` and assert the rebuilt row carries `Some(3)`. Add
  `song_count: None` to the `Playlist` literals in `src/ui/tests/sort_tests.rs`,
  `src/ui/tests/support.rs`, `src/ui/tests/browse_cache_tests.rs`, and
  `src/apple_music/tests/browse_rest.rs`.
- `docs/usage.md`: in the Playlists paragraph, say a saved list's row shows its stored song count
  (`1 song`, `N songs`) where a library playlist row keeps `View Songs`, and that the count follows
  a save, `Add to list`, or a delete from the opened list.
- `docs/invariants.md` `## Browse row labels`: extend the guarantee with the saved-list count (its
  source in `SavedPlaylist::song_ids`, `Playlist::song_count` skipped by serde, library rows
  `None`, the in-place sync on append and removal, and the singular/plural wording), naming
  `saved_playlist_rows` and `playlist_count_label` as enforcers and the new tests as pinned.
- No `README.md` change: its Usage section no longer carries row-label detail; `docs/usage.md` is
  the reference.

**Files touched.** `src/library.rs`, `src/apple_music/rest/wire/mapping.rs`,
`src/sample_library.rs`, `src/test_support/fixtures.rs`, `src/ui/handlers/browse.rs`,
`src/ui/handlers/save_list.rs`, `src/ui/views/browse/rows/text.rs`, `src/library/tests.rs`,
`src/ui/views/tests/browse.rs`, `src/ui/tests/save_list_tests.rs`, `src/ui/tests/sort_tests.rs`,
`src/ui/tests/support.rs`, `src/ui/tests/browse_cache_tests.rs`,
`src/apple_music/tests/browse_rest.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- In the Playlists view, a saved list row whose stored ids number 0, 1, or 3 renders its stored
  name with `0 songs`, `1 song`, or `3 songs` at the right respectively; a library playlist row (a
  sample library playlist or a signed-in Apple Music playlist, whose `Playlist::song_count` is
  `None`) keeps `View Songs`. A row with a duplicate id counts it again, and every row still
  selects by index and epoch and opens the playlist it names.
- Saving the showing 3-song list under a new name makes its Playlists sentinel row show `3 songs`
  without a refetch; appending a fourth id through `Add to list` changes that cached row to
  `4 songs`; deleting one song from the opened saved list changes it to `2 songs` when the user
  returns to Playlists; deleting the last song still removes the row and the saved list.
- A `Playlist` serializes as `{"id": ..., "name": ...}` with no `song_count` key, a JSON payload
  without that key deserializes to `song_count: None`, and the REST mapping and sample library
  both produce `None`.
- `docs/usage.md` and `docs/invariants.md` describe the label and its refresh points, and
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
