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

### Save list: save the flat All Songs and Recently Played lists too (planned 2026-12-11 by the plan role)

**Goal.** The `Save list` button, Ctrl+S, and the row context menu's `Save list` row all exist on
every browse level, and the panel saves the shared `Songs` buffer — which holds an album's,
playlist's, search's, genre's, year's, composer's, or saved list's songs. The flat **All Songs**
and **Recently Played** lists are drawn by the same button row but live in their own buffers, so
the panel silently does nothing there; the original Save list plan narrowed its "All Songs" goal
to that shared-buffer rule. Extend the save guard and submit path to those two flat song lists, so
a whole-library or recently-played list can be saved by name and reopened from Playlists like any
other saved list. The eight non-song levels (Artists, Albums, All Albums, Recently Added,
Playlists, Genres, Years, Composers) and any loading, failed, or empty song list stay no-ops. No
new message, setting, persistence, remote command, or panel layout: the existing panel and
`user_playlist=` format carry the wider payload.

**Approach.**

- `src/ui/handlers/save_list.rs`: replace `can_save_showing_list`'s
  `player.current_view == CurrentView::Songs` test with a private
  `fn saveable_songs(player: &WinampPlayer) -> Option<&BrowseList<Song>>` that returns
  `&player.songs` for `CurrentView::Songs`, `&player.all_songs` for `CurrentView::AllSongs`, and
  `&player.recently_played` for `CurrentView::RecentlyPlayed`, and `None` for every other view.
  Keep `can_save_showing_list` as the same guard over that list: `Some`, not loading, no error,
  non-empty. `save_list_submitted` gathers its ids from that helper (still in showing order)
  instead of `player.songs.items`. Update the module doc, `toggle_save_list`'s doc, and
  `can_save_showing_list`'s doc to name the three saveable views and the non-song no-op. Import
  `crate::library::Song` and `crate::ui::browse::BrowseList`.
- `src/ui/handlers/browse/context.rs`: `context_rows_for` already computes `rows_are_songs(view)`
  for the three song levels (Songs, All Songs, Recently Played); add `Save list` whenever that
  holds, while `Remove` and `Clear` stay gated on the shared `Songs` buffer (`songs_level`). The
  row order becomes `Open`, `File info`, [`Remove`, `Clear`,] `Save list`, `Sort`, `Reload`, so
  Songs keeps its current order. Update the function's doc comment: Save list follows the save
  guard on all three song levels, Remove/Clear remain Songs-only.
- `src/ui/views/browse.rs`: `view_save_list_button`'s doc currently says the handler is a no-op
  off the shared songs list; say it saves the shared Songs, All Songs, or Recently Played list and
  is a no-op on every other level or a loading, failed, or empty list.
- `src/ui/message.rs`: the `ToggleSaveList` and `SaveListSubmitted` doc comments name the shared
  songs list; extend them to the three saveable views. No variant, field, or routing change.
- Tests: `src/ui/tests/save_list_tests.rs` adds
  `the_save_list_panel_opens_on_the_flat_song_lists`, loading All Songs and Recently Played through
  `Message::AllSongsLoaded`/`Message::RecentlyPlayedLoaded`, setting the view, dispatching
  `Message::ToggleSaveList`, and asserting the panel opens with an empty box; it also adds
  `save_list_submitted_saves_the_flat_song_lists_ids`, doing the same then submitting a name and
  asserting the stored `song_ids` are that flat list's ids in order and that the panel closed
  signed out. Extend `toggle_save_list_is_a_noop_without_a_saveable_songs_list` (or add a sibling)
  to show a loading, failed, and empty `all_songs`/`recently_played` list and an Artists view open
  nothing. `src/ui/tests/browse_context_tests.rs` updates
  `context_rows_for_lists_each_levels_actions`' flat-song expected arrays to include
  `BrowseContextAction::SaveList` between `FileInfo` and `Sort`, and adds
  `a_save_list_row_opens_on_the_flat_song_lists`, which right-presses a loaded All Songs and
  Recently Played row and runs the row, asserting `ToggleSaveList` and an open panel.
  `src/ui/views/tests/browse_context.rs` updates the drawn-row counts for `AllSongs` and
  `RecentlyPlayed` from 4 to 5.
- `docs/usage.md`: in the context-menu paragraph, say `Save list` appears on all three song lists
  (`Songs`, `All Songs`, `Recently Played`) while `Remove` and `Clear` remain the shared `Songs`
  list's alone, and drop the claim that only Songs draws it. In the Save list paragraph, replace
  the stale no-op sentence that names an album's, server playlist's, search's,
  genre/year/composer's, and saved list's songs with the accurate rule: the shared `Songs` list
  and the flat All Songs and Recently Played lists save; the other eight levels and any loading,
  failed, or empty list open nothing. The Ctrl+S sentence already says "showing list" and needs no
  change.
- `docs/invariants.md`: in `## Saved playlists`, change the first bullet from the shared-buffer
  rule (and its "This covers All Songs and Recently Played" sentence) to the three saveable views
  and the non-song/loading/failed/empty no-ops, and say the saved ids are the shown list's ids in
  showing order. In `## Browse row context menu`, split the `Remove`/`Clear`/`Save list` sentence:
  `Remove` and `Clear` stay on shared Songs, `Save list` follows the save guard on the three song
  levels. Add the new tests to the relevant `Pinned by` lists: the two save-panel tests under
  `## Saved playlists` and the context-row test under `## Browse row context menu`.

**Files touched.** `src/ui/handlers/save_list.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/views/browse.rs`, `src/ui/message.rs`, `src/ui/tests/save_list_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the flat All Songs list loaded, the `Save list` button (or Ctrl+S, or the row context
  menu's `Save list` row) opens the naming panel with an empty box; typing a name and submitting
  it stores that flat list's song ids in showing order, closes the panel when signed out, and the
  next Playlists open lists the saved name. Opening that saved row shows the same songs in the
  same order, and Back returns to Playlists.
- The same holds for the flat Recently Played list loaded through `Message::RecentlyPlayedLoaded`,
  including the signed-out list of this run's played songs.
- The shared `Songs` view keeps its current behavior for every origin (album, server playlist,
  search, genre, year, composer, saved list): the panel opens and stores that list's ids.
- On Artists, Albums, All Albums, Recently Added, Playlists, Genres, Years, and Composers, and on
  a loading, failed, or empty Songs, All Songs, or Recently Played list, the button, Ctrl+S, and
  any context row open no panel, persist nothing, and disturb no fetch.
- The context menu draws `Save list` on Songs, All Songs, and Recently Played and on no other
  level; it still draws `Remove` and `Clear` only on Songs, and choosing any row dispatches the
  button's own message.
- `docs/usage.md` states the saveable levels and the context menu's rows, `docs/invariants.md`
  matches, and `make check` passes.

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
