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

### Mark the queued `Play next` row in the browse list (planned 2026-12-11 by the plan role)

**Goal.** The browse context menu's `Play next` row, the Jump to File panel's `Enqueue` button,
and the shared one-row queue they feed are otherwise invisible: once the menu closes, nothing on
the showing song list says which row will play next. Mark that row in the list itself. On `Songs`,
`All Songs`, and `Recently Played`, the queued row's existing right-aligned length label gains a
`Next` prefix (`Next  3:30`, or `Next  --:--` when the length is unknown), and the marker moves
when another row is queued, disappears when the queue is cancelled or consumed, and draws nothing
for a queue that no longer names a row in the showing list. The row's height, pitch, colors, and
selection/playing markers are unchanged; no queue state, message, bar, panel, or setting is added.

**Approach.**

- `src/ui/player.rs`: on `PlayNext`, add
  `pub(in crate::ui) fn current_index(&self, view: CurrentView, items: &[Song], epoch: u64) ->
  Option<usize>` — the queue's one-row binding test, returning `Some(index)` only while `view`
  matches, `epoch` matches, and `items[index].id` equals the stored `song_id`. Document it as the
  one definition of "the queued row still exists here".
- `src/ui/handlers/browse/context.rs`: add
  `pub(in crate::ui) fn queued_row(player: &WinampPlayer) -> Option<usize>`, returning the pending
  queue's `current_index` in `saveable_songs(player)` under `player.current_view` (the same gate
  `queue_play_next` writes through), or `None` with no queue or no song list. Rewrite
  `play_next_matches_selection` as `queued_row(player).is_some_and(|index| saveable_songs(player)
  .is_some_and(|songs| songs.selected() == Some(index)))`, so the context menu's `Cancel play
  next` label and the new marker agree on one definition.
- `src/ui/handlers/playback/stepping.rs`: in `take_play_next`, after `player.play_next.take()`, get
  `(items, epoch)` from `showing_songs` and return `pending.current_index(player.current_view,
  items, epoch).map(|index| (epoch, index))`. The stale queue is still dropped unplayed; the
  tested stepping behavior is unchanged.
- `src/ui/views/browse/rows.rs`: give `scrollable_list` a `queued: Option<usize>` parameter. In the
  row loop, compute `is_queued = queued == Some(position)`, put it in `RowKey`, and in the cached
  row builder compose `format!("Next  {label}")` for that row (two spaces, the same separator the
  album labels use) instead of `label.to_string()`; every other row keeps its label exactly. The
  key change is what rebuilds the old and new queued rows when only the queue moved; do not bump
  the list epoch, which would invalidate the queue itself. Pass `None` from `view_artists`,
  `view_playlists`, `grouped_list`, and `album_list` (and every direct test call), and the real
  `queued` from the song list.
- `src/ui/views/browse/rows.rs` `song_list` and `src/ui/views/browse.rs`: thread `queued:
  Option<usize>` through `song_list` into `view_songs`, `view_all_songs`, and
  `view_recently_played`, passing it to `scrollable_list`; other views take no new parameter.
- `src/ui/screen/library.rs`: compute `let queued =
  crate::ui::handlers::browse::context::queued_row(player);` once before the view match and pass it
  to those three arms. The marker is derived per frame and never stored.
- Tests. `src/ui/views/tests/browse.rs`: add the new `None` argument to every existing
  `scrollable_list` call; add `scrollable_list_marks_the_queued_row`, laying out three rows with
  queued `Some(1)` and asserting through `layout_capture` that the captured label texts are
  `3:30` / `Next  3:30` / `4:00` and that the marker sits in the second row's rectangle; extend
  the row-cache test so changing `queued` from `None` to `Some(1)` at the same epoch and selection
  rebuilds exactly one row. `src/ui/tests/play_next_tests.rs`: add
  `queued_row_tracks_the_pending_queue` (after `choose_play_next`, `queued_row == Some(index)`;
  after `NextTrack` consumes it or a second menu press cancels it, `None`) and
  `queued_row_hides_a_stale_queue` (a view change, an epoch bump through a reload/load, and a
  replacement list whose index carries another id each yield `None` while the existing stepping
  tests still show the queue never plays).
- `docs/usage.md`: in the `Play next` paragraph, record that the queued row's length label reads
  `Next` before the length (`Next  3:30`; `Next  --:--` when the length is unknown) on the three
  song lists, that queueing another row moves it, that playing or cancelling the queued row
  removes it, and that a queue no longer matching the showing view, list revision, or row draws
  no marker.
- `docs/invariants.md` `## Play next queue`: add the row-marker guarantee (the three song views,
  the exact label form, the move/clear/stale rules, and that it is layout-only and not persisted),
  extend `**Enforced by.**` with `PlayNext::current_index`, `queued_row`, and `scrollable_list`'s
  queued label, and add the new test names to `**Pinned by.**`.
- No `README.md` change: the README does not describe the Play next queue.

**Files touched.** `src/ui/player.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/playback/stepping.rs`, `src/ui/views/browse/rows.rs`,
`src/ui/views/browse.rs`, `src/ui/screen/library.rs`, `src/ui/views/tests/browse.rs`,
`src/ui/tests/play_next_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `Songs`, `All Songs`, or `Recently Played` loaded and row 2 queued through the context
  menu's `Play next` (or Jump to File's `Enqueue`), row 2's right-aligned label reads
  `Next  3:30` for a three-and-a-half-minute song and every other row keeps its plain length
  (`3:30`, `4:00`); a queued row with no known length reads `Next  --:--`. The rows, their order,
  the selection, the playing marker, the footer, the view, playback, and the saved settings are
  unchanged.
- Queueing another row moves the marker to that row; cancelling through the queued row's `Cancel
  play next` row removes it; pressing Next plays the queued row as it does today and the marker
  is gone after that step. A queued row that is already the playing row still draws both markers
  (`▶` prefix and `Next` label) without moving either.
- After a view change, reload, sort or reverse (an epoch change), deleting the queued row, or any
  replacement list where the queued index names another song id, no row draws `Next`; the next
  forward step follows the ordinary Shuffle/Repeat arithmetic exactly as the existing queue tests
  require. The marker never appears on the artists, albums, playlists, genres, years, composers,
  or recently-added levels, and a relaunch never shows one.
- The list row's height, pitch, fonts, and colors are unchanged; the label only gains the
  `Next` text, so the closest reference for the row layout remains
  `winamp-screenshots/winamp-2.x-stack.png`'s playlist panel. `make check` passes, and
  `docs/usage.md` plus `docs/invariants.md` describe the marker and its stale-queue rule.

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
