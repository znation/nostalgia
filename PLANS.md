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
