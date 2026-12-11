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

### Add the selected song to a saved list from the song context menu (planned 2026-12-11 by the plan role)

**Goal.** A saved song list can be saved, opened, and deleted, but not edited: the only way to
change its songs is to overwrite it with a Save list of whatever list is showing. Add an
`Add to list` row to the browse row's right-click context menu on the three song levels (`Songs`,
`All Songs`, `Recently Played`) whenever at least one saved list exists. Choosing it opens a
transient naming panel headed `ADD TO LIST` with an empty `Playlist name` box and only `Save` and
`Close`. Typing a saved list's name and pressing Enter or `Save` appends the right-clicked row's
song id to that saved list in its stored position, keeping its name and every existing id and
order; appending an id the list already carries adds another copy, as Winamp's playlist editor
does. The append is local: it sends no Apple Music request, so a list previously mirrored to the
library keeps its remote contents until it is saved again.

**Approach.**

- `src/ui/message/context.rs`: add `AddToList` to `BrowseContextAction`, documented as opening
  the `ADD TO LIST` panel for the row the menu was opened on; it carries no payload.
- `src/ui/handlers/browse/context.rs`: change `context_rows_for` to
  `context_rows_for(view: &CurrentView, saved_playlist_selected: bool, saved_lists_exist: bool)`;
  push `("Add to list", BrowseContextAction::AddToList)` directly after the `Save list` row when
  `rows_are_songs(view) && saved_lists_exist`. No other level and the no-saved-lists case keep
  today's rows. Map `AddToList` to `Message::AddToListSelected` in `browse_context_action` and
  extend both functions' doc comments.
- `src/ui/views/browse_context.rs`: add the same `saved_lists_exist: bool` argument to
  `view_browse_context_overlay` and pass it through to `context_rows_for`; document that the row
  is absent with no saved lists, so the menu never draws an append with nowhere to go.
- `src/ui/screen/overlay.rs`: pass `!player.saved_playlists.is_empty()` at the
  `view_browse_context_overlay` call beside the existing `saved_playlist_selected` computation.
- `src/ui/message.rs`: add `AddToListSelected` (the context menu's row: open the panel for the
  selected song), `AddToListNameChanged(String)` (a keystroke in the box), `AddToListSubmitted`
  (Enter or the panel's `Save`), and `CloseAddToList` (the panel's `Close` and backdrop), each
  documented as acting only while the panel is open and never persisted. Route all four in
  `src/ui/mod.rs` beside the Save list arms.
- `src/ui/player.rs`: add `add_to_list_open: bool`, `add_to_list_song: Option<String>`,
  `add_to_list_name: String`, and `add_to_list_note: Option<&'static str>` beside the Save list
  fields; initialize them closed/empty, clear all four in `close_transient_panels`, include
  `add_to_list_open` in `transient_panel_open`, and extend those methods' panel lists and each
  field's at-most-one-panel doc.
- `src/ui/handlers/save_list.rs`: add
  `pub(in crate::ui) fn open_add_to_list(player: &mut WinampPlayer) -> Task<Message>`: a no-op
  unless the showing view is `Songs`, `AllSongs`, or `RecentlyPlayed` and its selected row yields a
  `Song::id` (no fallback to the current track); then `close_transient_panels`, set
  `add_to_list_open = true`, `add_to_list_song = Some(id)`, clear the name and note, and focus and
  select `ADD_TO_LIST_INPUT_ID` exactly as the Save list opener does. A right press cannot happen
  while shaded, so no window restore is needed.
  Add `add_to_list_name_changed` (store the text, clear the note) and
  `add_to_list_submitted`: a no-op unless the panel is open with a target id; run the shared
  `naming::checked_name` refusals (`Type a name`, `Use it without a colon`, `Use one line`, each
  keeping the panel open and changing nothing); find the target saved list by
  case-insensitive name with the existing `saved_playlist_index` and, when none matches, set
  `SAVE_LIST_NO_SUCH_NOTE` (`No such playlist`) and change nothing; otherwise push the captured
  song id onto that entry's `song_ids`, keeping its name and stored position and every other
  list untouched, then close the panel and clear its state. Return `Task::none()`: the shared
  persist sweep stores the changed `user_playlist=` line, and no Apple Music request or browse
  fetch is scheduled. Add `close_add_to_list`, which closes the panel and clears its four fields.
  Extend the module doc comment to name the append panel beside save, delete, and open.
- `src/ui/views/add_to_list.rs` (new): `pub const ADD_TO_LIST_INPUT_ID: &str =
  "nostalgia-add-to-list";` and a `NamingPanel` with `heading: "ADD TO LIST"`,
  `placeholder: "Playlist name"`, that input id, `on_input: Message::AddToListNameChanged`,
  `submit: Message::AddToListSubmitted`, `delete: None`, and `close: Message::CloseAddToList`;
  add `pub fn view_add_to_list_overlay<'a>(base, name, note)` beside the Save list view, reusing
  `SAVE_LIST_NO_SUCH_NOTE` rather than duplicating that wording.
- `src/ui/views/mod.rs`: declare and export the new module, view, and input id; list the new
  overlay in the module doc. `src/ui/views/modal.rs`: update its counts of the naming panels and
  `panel_column` headings for the added panel.
- `src/ui/screen/overlay.rs`: add a branch drawing `view_add_to_list_overlay` when
  `player.add_to_list_open`, beside the Save list branch.
- Tests:
  - `src/ui/tests/add_to_list_tests.rs` (new, registered in `src/ui/tests/mod.rs`):
    `the_add_to_list_row_opens_the_panel_for_the_selected_song` (select a row on a song level,
    dispatch `Message::AddToListSelected`, and assert the panel is open with that song's id as the
    target, an empty box and no note, the menu closed, and any other panel closed) and
    `add_to_list_selected_is_a_noop_on_other_views_or_without_a_selection`.
  - The same module adds
    `add_to_list_submitted_appends_the_id_keeping_name_and_order` (three saved lists and a song
    id; append to the middle list and assert its ids are the old ids plus the new one in that
    order, its position and name and every other list unchanged, the panel closed, and the
    target cleared), `add_to_list_submitted_appends_a_second_copy_of_an_existing_id`, and
    `add_to_list_submitted_refuses_blank_colon_line_break_and_unknown_names` (each note keeps the
    panel open and changes neither `saved_playlists` nor the target).
  - The same module adds `add_to_list_submitted_is_a_noop_with_the_panel_closed_or_no_target` and
    `closing_the_panel_clears_its_song_name_and_note`, so a later open starts empty.
  - `src/ui/tests/browse_context_tests.rs`: update every `context_rows_for` call for the new
    argument; extend `context_rows_for_lists_each_levels_actions` with the song levels' new row
    and assert it is absent with no saved lists, on Playlists, and on every non-song level. Add
    `an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song` through
    `browse_context_action`.
  - `src/ui/views/tests/browse_context.rs`: update the overlay calls for the new argument and
    assert the song levels draw `Add to list` after `Save list` when saved lists exist and draw
    none when there are none.
  - `src/ui/views/tests/chrome.rs`: add an `add_to_list_element` helper and a test that the
    overlay draws `ADD TO LIST`, the `Playlist name` placeholder, the stored note when present,
    and only `Save`/`Close`; `Save` and Enter publish `Message::AddToListSubmitted`, while
    `Close` and the backdrop publish `Message::CloseAddToList`. Add `ADD TO LIST` to
    `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`.
- `docs/usage.md`: in the browse context-menu paragraph, add `Add to list` to the three song
  levels' rows (after `Save list`, only when a saved list exists) and describe the `ADD TO LIST`
  panel: type a saved list's name, Enter/`Save` appends the right-clicked song's id to that list
  in stored order (a duplicate id adds a second copy), an unknown name shows `No such playlist`
  and adds nothing, and the blank/colon/line-break notes match Save list. Say the append is local
  and leaves the showing rows, playback, the current view, and Apple Music untouched.
- `docs/invariants.md`: in `## Saved playlists`, add a bullet for `open_add_to_list`,
  `add_to_list_name_changed`, and `add_to_list_submitted` (song-level and selection guards,
  captured target id, refusals including the unknown name, append semantics allowing duplicates,
  unchanged stored position/name/other lists, no work scheduled, local-only, persisted by the
  shared sweep), extend `**Enforced by.**` and `**Pinned by.**`, and in `## Browse row context
  menu` record the new conditional row and its re-dispatched message.
- The visible change reuses the existing naming-panel chrome and adds one menu row: compare the
  menu against `winamp-screenshots/winamp-2.95-stack.png` for palette, bevels, and layout; no new
  styling is introduced.

**Files touched.** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/views/browse_context.rs`, `src/ui/screen/overlay.rs`, `src/ui/message.rs`,
`src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/handlers/save_list.rs`, `src/ui/views/add_to_list.rs`,
`src/ui/views/mod.rs`, `src/ui/views/modal.rs`, `src/ui/tests/add_to_list_tests.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/browse_context_tests.rs`,
`src/ui/views/tests/browse_context.rs`, `src/ui/views/tests/chrome.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- Right-pressing any row of `Songs`, `All Songs`, or `Recently Played` while at least one saved
  list exists draws `Add to list` directly after `Save list`; with no saved lists, and on every
  other view, no such row is drawn. Choosing it closes the menu and opens an `ADD TO LIST` panel
  with an empty `Playlist name` box and only `Save` and `Close`; the target is the right-clicked
  row's song id, not the playing track.
- Typing a saved list's name and pressing Enter or `Save` appends that song id to exactly that
  saved list: the list keeps its name and stored position, its earlier ids keep their order, the
  new id is last, every other saved list is untouched, and the panel closes with no note. After
  the next persist, the target's `user_playlist=` line carries the appended id and no other saved
  list's line changes. Appending an id the list already carries produces a second copy when the
  list is next opened. The showing rows, selection, playback, and current view are unchanged, and
  no Apple Music request or browse fetch is scheduled.
- An empty box shows `Type a name`, a name containing `:` shows `Use it without a colon`, a name
  carrying a line break shows `Use one line`, and a name no saved list carries shows
  `No such playlist`; each keeps the panel open and changes no saved list. Dispatching
  `AddToListSelected` off the three song views or with no selected row is a no-op; submitting
  with the panel closed or no captured song id changes nothing; `Close` and the backdrop clear
  the panel's song, name, and note so the next open starts empty.
- `docs/usage.md` and `docs/invariants.md` carry the new row, panel, append rule, and local-only
  rule, and `make check` passes.

### Delete a song from the saved list it was opened from (planned 2026-12-11 by the plan role)

**Goal.** A saved list's songs open from its Playlists row, but Delete (or the context menu's
`Remove`) drops the row from the showing list only; reopening the list brings the song back,
because the saved list's ids never change. Make that edit stick: while a saved list's songs are
showing, Delete removes the selected row from `saved_playlists` in place, keeping the list's name,
stored position, and the order of its surviving ids, so reopening the list and the next launch
show the shortened list. Removing the last song removes the now-empty saved list and its Playlists
row, since an empty id list is not a persisted list. Every other song source (an album's songs, a
library playlist's songs, search results, All Songs, Recently Played) keeps today's one-shot
Delete, and Ctrl+Shift+Delete (`Clear`) stays one-shot everywhere. No chrome changes.

**Approach.**

- `src/ui/player.rs`: change `SongsOrigin::UserPlaylist` to `SongsOrigin::UserPlaylist(String)`
  carrying the saved list's stored name, and update its doc to say that name is what Delete
  removes from. Update the `resolving_saved_list` doc reference to the payload form.
- `src/ui/handlers/save_list.rs`: in `user_playlist_loaded`, take the pending name from
  `player.resolving_saved_list.take()` and pass
  `SongsOrigin::UserPlaylist(name.unwrap_or_default())` to `show_group_songs`;
  `user_playlist_selected` sets the origin with `row_name.to_string()` instead of the bare
  variant. In `delete_selected_saved_list`, replace the origin equality check with
  `matches!(player.songs_origin, SongsOrigin::UserPlaylist(_))`.
  Add `pub(in crate::ui) fn remove_saved_list_song(player, name, song_id) -> bool`: look the list
  up through `saved_playlist_index`, remove the first stored `song_id` occurrence, and when that
  leaves no ids remove the whole `saved_playlists` entry plus its matching
  `SAVED_PLAYLIST_ROW_ID` row from `player.playlists`; return whether anything changed. Document
  that the shared persist sweep writes the shortened `user_playlist=` line.
- `src/ui/browse/ordering.rs`: factor `BrowseList::remove_selected_row`'s row-removal body into
  `pub(in crate::ui) fn remove_row_at(&mut self, index: usize) -> bool` — the same loading, error,
  and range guards, the `items`/`titles`/`labels` and `library_positions` lockstep, the dropped
  selection, and the epoch bump — and have `remove_selected_row` call it with the selected index.
  This is the helper the saved-list row removal uses for a Playlists sentinel row.
- `src/ui/handlers/browse/ordering.rs`: in `remove_selected`, capture the saved list's name from
  `SongsOrigin::UserPlaylist` only while `!player.search_active`, and capture the selected song's
  id before calling `player.songs.remove_selected_row()`; after a successful removal call
  `save_list::remove_saved_list_song`. Leave `remove_all` unchanged and extend its doc to say
  Clear stays one-shot on a saved list's songs.
- `src/ui/handlers/browse/lists.rs` (the `Back` match) and `src/ui/player/persist.rs` (the
  `library_view` match): match `SongsOrigin::UserPlaylist(_)`.
- Tests:
  - `src/ui/tests/removal_tests.rs`: add
    `removing_a_row_from_a_saved_lists_songs_drops_its_id_from_that_list` (two saved lists; open
    one with three ids, select the middle row, dispatch `Message::RemoveSelectedBrowse`; assert
    the rows, the shortened ids, and the untouched second list),
    `removing_a_duplicated_id_from_a_saved_list_drops_one_occurrence` (ids `[A, B, A]` leave one
    `A` in stored order), `deleting_the_last_song_removes_the_empty_saved_list_and_its_playlists_row`
    (the saved list and its sentinel row are gone),
    `clearing_a_saved_lists_songs_remains_one_shot` (rows empty, ids unchanged), and extend the
    non-Songs-origin coverage so a Delete on an album's songs with a saved list present leaves
    that saved list untouched.
  - `src/ui/tests/settings_tests.rs`: add
    `removing_a_saved_list_song_reaches_the_saved_snapshot`: seed `saved_playlists`, a songs list
    under `SongsOrigin::UserPlaylist("Morning Drive")`, select and delete a row, then send
    `Message::Ignored` and assert the snapshot's `user_playlist=` line lists only the surviving
    ids.
  - `src/ui/tests/save_list_tests.rs`: update the `SongsOrigin::UserPlaylist` assertion to match
    the payload (e.g. `matches!(..., SongsOrigin::UserPlaylist(name) if name == "Morning Drive")`).
  - `src/ui/browse/tests.rs`: add `remove_row_at_drops_an_arbitrary_row_and_bumps_the_epoch`,
    covering the refactored helper the sentinel-row removal uses.
- `docs/usage.md`: in the Delete paragraph, add the saved-list persistence rule, the duplicate
  and last-song outcomes, and the fact that Clear and the other song sources stay one-shot.
- `docs/invariants.md`: update `## Browse row removal` (the saved-list branch and Clear's
  one-shot rule) and `## Saved playlists` (the `SongsOrigin::UserPlaylist` name, the in-place id
  removal, the empty-list removal, and the persist path); extend their `**Enforced by.**` and
  `**Pinned by.**` lists with the new symbols and test names.

**Files touched.** `src/ui/player.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/browse/ordering.rs`, `src/ui/handlers/browse/ordering.rs`,
`src/ui/handlers/browse/lists.rs`, `src/ui/player/persist.rs`,
`src/ui/tests/removal_tests.rs`, `src/ui/tests/settings_tests.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/browse/tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With `Morning Drive` holding `[song-1, song-2, song-3]` opened from its Playlists row, selecting
  `song-2` and pressing Delete (or choosing the context menu's `Remove`) leaves the rows
  `[song-1, song-3]` and the saved list's ids `[song-1, song-3]`; reopening the list and the next
  launch show the same shortened list, and the settings file's next save carries
  `user_playlist=Morning Drive:song-1,song-3` with every other saved list unchanged.
- Deleting one of two `song-1` ids in `[song-1, song-2, song-1]` leaves exactly one `song-1` in
  stored order; deleting the list's last song removes the list from `saved_playlists` and drops
  its Playlists sentinel row, so no empty list is saved.
- Deleting a row whose saved list was removed meanwhile, or on an album's, library playlist's,
  search-result, All Songs, or Recently Played list, removes only the showing row and changes no
  `saved_playlists` entry; Ctrl+Shift+Delete still empties only the showing rows and leaves every
  saved list's ids intact.
- Deleting the playing row leaves playback, the current track, the Now Playing line, and the
  played history unchanged, the showing list's selection and epoch behavior is unchanged, and
  Back from a saved list still returns to Playlists.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the saved-list
  Delete branch, the duplicate and last-song rules, and the one-shot Clear.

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
