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

### Open the browse row context menu from the keyboard with Shift+F10 (planned 2026-12-11 by the plan role)

**Goal.** Every browse row's context menu opens only from a mouse right press, so a keyboard-only
user cannot reach any menu action — `Open`, `File info`, `Remove`, `Clear`, `Save list`,
`Add to list`, `Rename list`, `Delete list`, `Sort`, or `Reload`. Add Windows' context-menu chord,
`Shift+F10`, as the keyboard route: it opens the same `BROWSE` menu for the row the showing list
already has selected, on every browse level, exactly as a right press on that row would. With no
selected row it does nothing; while another transient panel is open it closes that panel first, and
while the window is shaded it restores the window so the menu is visible. The chord is a normal
configurable action, so a `key-open-browse-context=` row in the settings file can move or unbind it.

**Approach.**

- `src/settings/keymap.rs`: add an `ActionDef` named `open-browse-context` beside `open-selected`,
  with `defaults: &[shifted(named("f10"))]`. Joining `ACTIONS` gives it the standard override,
  move, and unbind behavior and the keysym parser already knows `shift+f10`.
- `src/ui/shortcuts.rs`: add `"open-browse-context" => Some(Message::OpenBrowseContext)` to
  `action_message`, beside the `open-selected` arm. The binding then reaches the message through
  the existing default-chord table; no arm in `shortcut` or a physical-key helper is needed.
- `src/ui/message.rs`: add `Message::OpenBrowseContext`, documented as the keyboard route to the
  row context menu: it carries no epoch or index because it acts on the showing list's current
  selection, and it selects, fetches, and plays nothing.
- `src/ui/handlers/browse/context.rs`: add
  `pub(in crate::ui) fn open_browse_context(player: &mut WinampPlayer) -> Task<Message>`. Resolve
  `showing_list(player).selected()` and that list's `epoch()`; with no selection return
  `Task::none()`. Otherwise hand the pair to the existing `browse_row_context`, so the keyboard and
  right-press paths share the epoch guard, the selection set, `close_transient_panels`, and the
  `browse_context_open` flag, and wrap its task in `restore_window_before` so a shaded window is
  restored before the menu draws.
- `src/ui/mod.rs`: route `Message::OpenBrowseContext` to
  `handlers::browse::context::open_browse_context(player)` beside the `BrowseRowContext` arm.
- Tests. `src/ui/tests/shortcuts_tests.rs`: a `Shift+F10` key event maps to
  `Message::OpenBrowseContext`; the same event with `Ctrl`, `Alt`, or `Logo` held maps to nothing,
  and plain `F10` maps to nothing. `src/ui/tests/browse_context_tests.rs`: with a row selected by
  `Message::SelectRow`, `Message::OpenBrowseContext` opens the menu, keeps that selection, and
  changes no view or fetch; after `Message::MoveBrowseSelectionDown` it opens the menu for the
  newly selected row; with nothing selected it schedules no task and opens nothing; with another
  panel open it closes that panel and opens the menu; and using the `player_with_window_id` fixture
  plus `shade_with_known_size`, it restores a shaded window before opening. Reuse the existing
  `test_player`, `songs_view`, and `assert_no_task` helpers.
- `docs/usage.md`: in the browse context-menu paragraph, say `Shift+F10` opens the same menu for the
  selected row, does nothing without a selection, closes any other panel, and restores a shaded
  window; in the keyboard paragraph beside `Ctrl+Up`/`Ctrl+Down`, name the chord and its no-selection
  rule; add `open-browse-context` to the settings-file action list.
- `docs/invariants.md` `## Browse row context menu`: add the keyboard route to the guarantee (reads
  the showing list's selection and epoch, reuses `browse_row_context`, no-op without a selection,
  restores shade), add `open_browse_context` to `**Enforced by.**`, and add the new test names to
  `**Pinned by.**`.
- No `README.md` change: the README does not enumerate keyboard chords; `docs/usage.md` is its
  reference. The menu's rows, labels, and chrome do not change, so no screenshot comparison is
  needed beyond the existing overlay.

**Files touched.** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`, `src/ui/message.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/mod.rs`, `src/ui/tests/shortcuts_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the second row of a loaded `Songs` list selected, pressing `Shift+F10` opens the `BROWSE`
  menu, leaves that row selected, and lists the same rows a right press on that row lists; the
  view, loading state, and playback are unchanged.
- After `Ctrl+Down` moves the selection to the next row, `Shift+F10` opens the menu for that newly
  selected row, so an action such as `File info` names that row's song.
- With no selected row — a freshly loaded list or an empty, loading, or failed list — `Shift+F10`
  opens no menu and schedules no task.
- While another transient panel is open, `Shift+F10` closes it and opens the context menu; while
  the window is shaded, `Shift+F10` restores the window before the menu draws.
- `Shift+F10` maps to `Message::OpenBrowseContext`; plain `F10`, `Ctrl+F10`, `Alt+F10`, and
  `Logo+F10` map to no message. The action appears in the settings-file action list as
  `open-browse-context`, and a `key-open-browse-context=` override moves or unbinds it through the
  existing keymap path.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the keyboard route.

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
