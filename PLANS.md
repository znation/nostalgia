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

### Reorder the saved lists with `Move list up` and `Move list down` in the Playlists context menu (planned 2026-12-11 by the plan role)

**Goal.** A saved list's Playlists row offers no way to change its stored position, so arranging
the saved lists means deleting and re-saving them. After this change a saved list's right-click
menu offers `Move list up` and `Move list down`: choosing one swaps that list with its neighbour
in `WinampPlayer::saved_playlists`, leaves the moved row selected at its new position, re-renders
the Playlists rows in the new stored order, and lets the existing settings sweep persist the new
`user_playlist=` line order. Each row is drawn only where the move does something — a saved
list's sentinel row, in a Playlists view showing stored order, with a neighbour on that side — so
a library playlist row, the first or last saved list, a lone saved list, and a sorted, reversed,
shuffled, or row-moved Playlists view draw neither. Nothing else changes: no fetch, no Apple
Music request, no playback, no view change.

**Approach.**

- `src/ui/browse/ordering.rs`: add `pub(in crate::ui) fn in_library_order(&self) -> bool` to the
  `BrowseList` impl, returning `self.library_positions.is_none()` — the same condition
  `restore_library_order` treats as already in library order. The Playlists list is in library
  order only while its rows are the fetched order plus the saved rows in `saved_playlists`
  order; `sort_browse`, `SortFieldSelected`, `reverse_rows`, `shuffle_rows`, and `move_selected`
  all record a permutation, and Back calls `restore_library_order`, so this reads exactly
  "the showing rows are the stored order".
- `src/ui/handlers/save_list.rs`: make the existing `selected_saved_list` helper
  `pub(in crate::ui)` and add `pub(in crate::ui) fn move_selected_saved_list(player: &mut
  WinampPlayer, down: bool) -> Task<Message>`. It returns `Task::none()` unless `selected_saved_list`
  yields a saved index, `player.playlists.in_library_order()` is true, and the target index
  (`index + 1`, or `index.checked_sub(1)`) is within `player.saved_playlists`; otherwise it swaps
  those two `SavedPlaylist` entries, calls `refresh_saved_playlist_rows(player)` so the sentinel
  rows are rebuilt from the new stored order, and re-selects the moved row through
  `player.playlists.select_row(player.playlists.epoch, library_rows + target)` where
  `library_rows = player.playlists.items.len() - player.saved_playlists.len()` after the rebuild
  (the count of non-sentinel rows). The lists' remote ids and any pending id resolution are
  keyed by name, so the swap leaves them alone; the persist sweep stores the new order exactly
  as it stores a delete's shortened list.
- `src/ui/message/context.rs`: add `MoveListUp` and `MoveListDown` to `BrowseContextAction`, each
  documenting that it publishes the matching message and is drawn only for a saved-list row
  with a neighbour in stored order.
- `src/ui/handlers/browse/context.rs`: add
  `pub(in crate::ui) struct SavedListActions { pub can_move_up: bool, pub can_move_down: bool }`.
  Replace `context_rows_for`'s `saved_playlist_selected: bool` parameter with
  `saved_list: Option<SavedListActions>`: `Some` still draws `Rename list` and `Delete list`, and
  also draws `Move list up` / `Move list down` (after `Rename list`, before `Delete list`) only
  when the corresponding flag is true. `browse_context_action` maps `MoveListUp` to
  `Message::MoveSelectedSavedListUp` and `MoveListDown` to `Message::MoveSelectedSavedListDown`.
- `src/ui/views/browse_context.rs`: thread the same `Option<SavedListActions>` through
  `view_browse_context_overlay` in place of `saved_playlist_selected`; no new drawing code.
- `src/ui/screen/overlay.rs`: where it computes `saved_playlist_selected` for the open menu,
  instead build `SavedListActions` from `handlers::save_list::selected_saved_list(player)` and
  `player.playlists.in_library_order()`: `Some` for a selected saved-list row in any Playlists
  order, with `can_move_up = in_order && index > 0` and
  `can_move_down = in_order && index + 1 < player.saved_playlists.len()`; `None` otherwise.
- `src/ui/message.rs` and `src/ui/mod.rs`: add `MoveSelectedSavedListUp` and
  `MoveSelectedSavedListDown` next to the other two saved-list messages, dispatching to
  `handlers::save_list::move_selected_saved_list(player, false)` and `(player, true)`.
- `docs/usage.md`: in the Playlists context-menu paragraph, say a saved list's row also offers
  `Move list up` and `Move list down`, that they swap it with the neighbouring saved list in
  stored order, keep it selected, persist the order, and are absent at the edges, for a lone
  saved list, and while the Playlists rows are sorted/reversed/shuffled.
- `docs/invariants.md`: extend `## Browse row context menu` with the two rows and the
  stored-order gate, and add a sentence to `## Saved playlists` that a move swaps two stored
  entries and the sweep persists the new `user_playlist=` order. Name `move_selected_saved_list`,
  `in_library_order`, and the new tests.

**Tests.**

- `src/ui/tests/save_list_tests.rs`: with `player_showing_playlists(&["Morning Drive", "Evening
  Drive", "Third"])`, select the second saved row and drive
  `Message::MoveSelectedSavedListDown`: the rows become the sample playlist row then Morning
  Drive, Third, Evening Drive; `saved_playlists` names are in that order; the moved row is
  selected at its new index and `saved_playlist_remotes` is unchanged. Drive
  `Message::MoveSelectedSavedListUp` and assert the original order returns. A no-op test covers a
  library playlist row, each edge row, a single saved list, and a Playlists list after
  `Message::SortBrowse` (rows, stored order, and selection unchanged).
- `src/ui/tests/settings_tests.rs`: save two lists, move one, run one `Message::Ignored` update
  through a `MemorySettingsStore`, and assert the snapshot's `saved_playlists()` order and its
  `to_text()`'s `user_playlist=` line order match the moved order; a second unchanged update
  writes nothing more.
- `src/ui/tests/browse_context_tests.rs` and `src/ui/views/tests/browse_context.rs`: update the
  `context_rows_for` / `view_browse_context_overlay` call sites for the `Option<SavedListActions>`
  parameter, and pin the row sets: both move rows and `Rename list`/`Delete list` with both flags
  true; only `Move list down` with `can_move_up: false`; only `Move list up` with
  `can_move_down: false`; `Rename list`/`Delete list` but neither move row with both false; no
  saved-list row with `None`.

**Files touched.** `src/ui/browse/ordering.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/views/browse_context.rs`,
`src/ui/screen/overlay.rs`, `src/ui/message/context.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/settings_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With the Playlists view loaded in stored order as one library playlist then saved lists A, B,
  C, right-clicking B and choosing `Move list down` leaves the library row first and the saved
  rows in the order A, C, B, with B still selected and rendered as the selected row; the stored
  lists are A, C, B; a following `Move list up` restores A, B, C and keeps B selected. Opening
  the still-selected row opens B's saved songs under the same name.
- After a move, one settings update writes the `user_playlist=` lines for A, C, B in that order,
  and a relaunch loaded from that text lists the saved rows in that order.
- The context menu on the first saved list draws `Move list down` but not `Move list up`; on the
  last it draws `Move list up` but not `Move list down`; with one saved list it draws neither;
  a library playlist row draws neither, and both `Rename list` and `Delete list` still appear on
  any saved list row and behave as before.
- After sorting (`Sort`/Ctrl+1), reversing, shuffling, or Alt+Up/Down on the Playlists view, the
  menu draws neither move row and either move message changes no stored list, row, or selection;
  Back to Playlists (which restores stored order) draws the applicable rows again.
- A move schedules no task, fetches nothing, sends no Apple Music request, and leaves
  `saved_playlist_remotes`, the current view, playback, and every other saved list untouched.
- `docs/usage.md` and `docs/invariants.md` describe the rows, the stored-order gate, and the
  persistence; `make check` passes.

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
