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

### Stream bookmarks, part 1/2: Save the URL in the Play URL panel as a stream bookmark (planned 2026-12-11 by the plan role)

**Goal.** The Play URL panel can play a stream URL but remembers only the last one. Give the panel a
`Bookmark` button that saves the box's trimmed URL to the settings file, so a stream typed there
(played or not) survives a relaunch; refuse a blank box, a URL the play seam refuses, and a URL
already saved. The panel's play path, last-URL seed, and notes stay as they are. This part adds no
list UI: part 2/2 opens and manages the saved URLs.

**Approach.**

- Settings. `src/settings.rs`: add a player-owned `bookmarks: Vec<String>` (saved order, oldest
  first) to `Settings`, default empty, documented beside `recently_played`.
  `src/settings/text/encode.rs`: after the `recently_played=` row, write one `bookmark=<url>` line
  per entry (none when empty) through `one_line`. `src/settings/text/keys.rs`: add
  `parse_bookmark` (trim; skip an empty value; push in file order; keep a repeated URL as written)
  and dispatch `"bookmark"` in `src/settings/text/mod.rs` through `reports.applied`.
  `src/settings/fields.rs`: add `bookmarks()`/`set_bookmarks()` and include the list in a widened
  `take_player_lists()` return. `src/settings/merge.rs`: compare it as a player-owned list
  (`bookmarks: _` in `scalars_match`) and merge it with `merged_field` beside `recently_played`.
  `src/settings/snapshot.rs`: default empty. Update the doc wording that counts or lists the
  player-owned list fields (the `Settings`/module docs, `merge.rs`'s `scalars_match` comment,
  `fields.rs`'s `take_player_lists` doc, and `player/persist.rs`'s `lists_match` comment) so it
  names five, not four.
- Player. `src/ui/player.rs`: add `bookmarks: Vec<String>`; seed it in `adopt_saved_settings` from
  `saved.bookmarks()`, compare it in `persist_settings_if_changed`'s `lists_match`, carry it in
  the fresh snapshot, and extend the matching `take_player_lists()` move branch. It lives only on
  the UI player, not `AppState`.
- Validation. Add `pub(crate) fn playable_url_refusal(url: &str) -> Option<String>` in
  `src/apple_music.rs` (beside the `artwork_url_problem` re-export): it calls
  `validation::ensure_preview_url_is_valid(Some(url))` and returns `error.to_string()` on `Err`, so
  a refused bookmark shows exactly the wording a refused play shows. Widen nothing else.
- Panel. `src/ui/views/modal.rs`: extend `NamingPanel` with
  `extra: Option<(&'static str, Message)>`, drawn between `Save` and `Delete` in
  `view_naming_panel`; the existing panels pass `None` and keep their rows. `src/ui/views/play_url.rs`:
  pass `Some(("Bookmark", Message::BookmarkUrl))`; add the `Bookmarked` and `Already bookmarked`
  note constants there.
- Message/handler. `src/ui/message.rs`: add `BookmarkUrl` beside `PlayUrlSubmitted`, documented.
  `src/ui/handlers/play_url.rs`: `bookmark_url(player)` is a no-op while `play_url_open` is false;
  otherwise it trims the box and sets `play_url_note`: `Type a URL` when blank, the seam's refusal
  when `playable_url_refusal` answers some, `Already bookmarked` when the URL is already in
  `player.bookmarks`, else pushes it in order and sets `Bookmarked`. The panel stays open in every
  branch, no other state changes, and `play_url_changed` already clears the note. Route the message
  in `src/ui/mod.rs`.
- Tests. `src/settings/tests.rs`: `bookmarks_round_trip_in_saved_order` (empty writes no line; two
  URLs keep order; a blank line is skipped and reported) and a merge case.
  `src/ui/tests/bookmark_tests.rs` (new module registered in `src/ui/tests/mod.rs`):
  `bookmarking_the_box_url_stores_it_and_shows_the_note`,
  `a_blank_bookmark_box_asks_for_a_url`,
  `a_refused_bookmark_uses_the_play_seams_wording`,
  `a_duplicate_bookmark_is_refused_without_a_second_entry`,
  `a_saved_bookmark_seeds_the_player_and_the_next_snapshot`, and
  `bookmarking_is_a_no_op_while_the_panel_is_closed`. In the Play URL view test, assert the row
  draws `Save`, `Bookmark`, `Close` and the new button publishes `Message::BookmarkUrl`.
- Docs. `docs/usage.md` Play URL paragraph: the row now reads `Save`, `Bookmark`, `Close`; describe
  the three refusal notes and that the URL is saved even before it plays. The settings paragraph
  gains the `bookmark=<url>` lines and their rules. `docs/invariants.md` `## Play URL panel`: update
  the button-row guarantee and add the Bookmark rule; `## Settings persistence`: add the new lines;
  name the new tests in **Pinned by**.

**Files touched.** `src/settings.rs`, `src/settings/fields.rs`, `src/settings/merge.rs`,
`src/settings/snapshot.rs`, `src/settings/text/encode.rs`, `src/settings/text/keys.rs`,
`src/settings/text/mod.rs`, `src/settings/tests.rs`, `src/ui/player.rs`, `src/ui/player/persist.rs`,
`src/ui/message.rs`, `src/ui/handlers/play_url.rs`, `src/ui/views/modal.rs`,
`src/ui/views/play_url.rs`, `src/ui/mod.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/bookmark_tests.rs`,
`src/apple_music.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `https://radio.example.com/live` in the Play URL box, `Bookmark` keeps the panel open, shows
  `Bookmarked`, and the next settings save carries `bookmark=https://radio.example.com/live`; a
  relaunch with that file seeds the saved URL in the player.
- A blank box shows `Type a URL`; an `http://` URL and an internal-host URL show the same refusal
  text a play gets for them; pressing `Bookmark` again on a saved URL shows `Already bookmarked`.
  None of these writes a line, saves a second copy, or changes playback, the browse view, window
  state, or another panel.
- Saving an unrelated setting (a volume step, say) does not duplicate or reorder the bookmark
  lines, and the settings file round-trips two bookmarks in the order they were saved.
- `docs/usage.md` and `docs/invariants.md` describe the button and the `bookmark=` lines, their
  **Pinned by** tests exist, and `make check` passes.

### Stream bookmarks, part 2/2: Open and manage stream bookmarks from a Bookmarks panel (planned 2026-12-11 by the plan role; "requires part 1/2 landed")

**Goal.** The settings file can hold stream bookmarks; give them a surface. An OPTIONS menu row
opens a transient `BOOKMARKS` panel listing every saved stream, playing one through the existing
Play URL path, and removing one. Nothing else in the library, playback, or other panels changes.

**Approach.**

- Panel. New `src/ui/views/bookmarks.rs`: a pure `bookmark_label(url: &str) -> String` (drop a
  leading `https://`, then keep at most 28 characters, appending `…` when cut) and
  `view_bookmarks_overlay(base, bookmarks: &[String], ...)` built on `modal::modal_overlay` and
  `panel_column("BOOKMARKS")`. Draw one `Scrollable` (the Jump to File panel's pattern) holding,
  per URL, a `Row` of a chrome play button labelled `bookmark_label(url)` that publishes
  `Message::PlayUrlRemote(url.clone())` and a `Delete` button publishing
  `Message::DeleteBookmark(url.clone())`; draw `No bookmarks` when the list is empty; finish with a
  `Close` button publishing `Message::ToggleBookmarks`. Style the play button like the pick-list /
  chrome rows, and use an owned-label button helper (the existing `labeled_button` takes
  `&'static str`).
- Player/messages. `src/ui/player.rs`: add `bookmarks_open: bool` (closed at launch, not
  persisted); add it to `close_transient_panels`, `transient_panel_open`, and the “at most one of”
  field docs that enumerate the transient panels. `src/ui/message.rs`: add `ToggleBookmarks` and
  `DeleteBookmark(String)`. Route both in `src/ui/mod.rs`.
- Handlers. New `src/ui/handlers/bookmarks.rs` (registered in `handlers/mod.rs`):
  `toggle_bookmarks` closes every other transient panel, flips the flag, and restores a shaded
  window first; `delete_bookmark` removes the exact matching URL from `player.bookmarks`, leaves
  the panel open, and touches nothing else (the normal persist sweep writes the shortened file).
- Overlay/Options. `src/ui/screen/overlay.rs`: draw the panel in the existing precedence chain
  (after Play URL, before Sort) and update the precedence comment. `src/ui/message/options.rs`:
  add `OptionsRow::Bookmarks` between `PlayUrl` and `Preferences`, label `Bookmarks...`, message
  `Message::ToggleBookmarks`; update `options_row_label`, `ALL`, and the draw-order message test
  in `src/ui/message/options/tests.rs`.
- Tests. `src/ui/tests/bookmarks_tests.rs`:
  `bookmark_label_strips_the_scheme_and_clips_long_urls` (short, exactly 28, longer with `…`),
  `opening_bookmarks_closes_other_panels_and_restores_a_shaded_window`,
  `the_bookmarks_panel_lists_every_saved_url_and_an_empty_note`,
  `deleting_a_bookmark_removes_only_that_url_and_persists`,
  `playing_a_bookmark_row_publishes_play_url_remote` (view test),
  `options_row_for_bookmarks_maps_to_toggle_bookmarks`, and
  `bookmarks_is_closed_on_a_fresh_player`.
- Docs. `docs/usage.md`: add `Bookmarks...` to the OPTIONS row list (between `Play URL...` and
  `Preferences...`) and a paragraph for the panel — labels, play-through-Play-URL (a success closes
  it, a refusal leaves the Play URL panel open with its report), per-row delete, empty state,
  Close/backdrop/Escape, and that it is not persisted. `docs/invariants.md`: new
  `## Stream bookmarks` (panel guarantee + enforced/pinned), and update `## Options panel`, the
  precedence paragraph in `## Transient panel dismissal` (the flag count and panel list), and the
  panel lists in `## Play URL panel` where they enumerate the transient panels.

**Files touched.** `src/ui/views/bookmarks.rs` (new), `src/ui/views/mod.rs`, `src/ui/handlers/bookmarks.rs`
(new), `src/ui/handlers/mod.rs`, `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/screen/overlay.rs`, `src/ui/message/options.rs`, `src/ui/message/options/tests.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/bookmarks_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- The OPTIONS menu shows `Bookmarks...` directly after `Play URL...`; choosing it closes any other
  transient panel, restores a shaded window, and draws a `BOOKMARKS` panel listing every saved URL
  by `bookmark_label`, or `No bookmarks` when the settings file held none.
- Pressing a bookmark's play row takes the Play URL route: a successful play closes the panel and
  records the URL as the last-URL seed; a refused URL closes the Bookmarks panel and leaves the
  Play URL panel open with the same inline report a typed URL gets.
- A row's `Delete` removes only that URL, keeps the panel open with the other rows in order, and
  the next settings save no longer carries its `bookmark=` line; a relaunch does not reopen the
  panel.
- `Close`, the backdrop, Escape, and any other transient panel close it; with the panel closed no
  other control changes behavior, and the `## Stream bookmarks` invariant names tests that exist.
  `docs/usage.md` describes the panel and `make check` passes.

### Remove duplicate songs from the shared playlist with a context-menu row (planned 2026-12-11 by the plan role)

**Goal.** A showing song list can hold the same `Song::id` more than once: an append to a saved list
stores a second copy, and reopening that list resolves each stored id to a row. Give the shared
`Songs` list a `Remove duplicates` row in its browse context menu that keeps the first copy of each
song and drops every later one. When those songs came from a saved list (not a search result), the
same action drops the repeated ids from that saved list too, so the shortened list survives a
reopen and the next launch; the action changes no other list, view, playback, or setting.

**Approach.**

- List state. `src/ui/browse/ordering.rs`: add
  `pub(in crate::ui) fn remove_duplicate_rows(&mut self, key: impl Fn(&T) -> String) -> bool` on
  `BrowseList<T>`. Guard like `remove_all_rows` (loading, a stored error, or fewer than two rows
  returns `false`). Collect the indices after the first occurrence of each key, then remove them in
  descending index order through the existing `remove_row_at`, so the cached titles and labels and
  the `library_positions` bijection stay in lockstep and the epoch/selection rules are exactly the
  row removals' rules. Returns whether any row was dropped; a list with no duplicates changes
  nothing, epoch included.
- Saved list. `src/ui/handlers/save_list.rs`: add
  `remove_saved_list_duplicates(player, name) -> bool` beside `remove_saved_list_song`: find the
  named saved list, retain only the first occurrence of each id in `song_ids`, and, when that
  shortened the list, refresh its Playlists row through `sync_saved_playlist_row_count`. It never
  removes the list (the first copy always survives) and leaves a missing name unchanged.
- Handler. `src/ui/handlers/browse/ordering.rs`: add `remove_duplicates(player)`. It is a no-op
  outside `CurrentView::Songs`, exactly like `remove_selected` and `remove_all`. Capture the
  saved-list name the same way `remove_selected` does (`SongsOrigin::UserPlaylist(name)` with no
  active search); call `player.songs.remove_duplicate_rows(|song| song.id.clone())`; if it dropped
  rows and a name was captured, call `remove_saved_list_duplicates`. Returns no task.
- Menu and message. `src/ui/message.rs`: add `RemoveDuplicatesBrowse` beside `RemoveAllBrowse` and
  `RemoveSelectedBrowse`, documented with the Songs-only guard, the saved-list persistence, and the
  one-shot semantics for every other origin. `src/ui/message/context.rs`: add
  `BrowseContextAction::RemoveDuplicates`, documented like `Remove` and `Clear` as a shared-Songs-only
  action. `src/ui/handlers/browse/context.rs`: push a `Remove duplicates` row directly after `Clear`
  for `songs_level`, and map the action to `Message::RemoveDuplicatesBrowse` in
  `browse_context_action`. Route the message in `src/ui/mod.rs` beside the other ordering arms.
- Tests. `src/ui/browse/tests.rs`: `remove_duplicate_rows_keeps_the_first_copy_and_bumps_the_epoch`
  (with cached titles/labels and a selection set), `remove_duplicate_rows_with_no_duplicates_is_a_noop`,
  and `removing_duplicates_after_a_reorder_keeps_the_restore_a_permutation` (reverse, dedupe,
  `restore_library_order` yields library order minus the dropped copies). `src/ui/tests/removal_tests.rs`:
  `remove_duplicates_keeps_the_first_copy_and_drops_the_rest` (the handler over a loaded Songs list),
  `remove_duplicates_is_a_noop_outside_the_songs_view_and_without_duplicates`,
  `remove_duplicates_of_a_saved_lists_songs_drops_the_repeated_ids` (the saved list's `song_ids` and
  its Playlists row count follow), and
  `removing_duplicates_from_a_search_over_a_saved_list_leaves_its_ids_alone`.
  `src/ui/tests/browse_context_tests.rs`: extend `context_rows_for_lists_each_levels_actions` to
  expect `RemoveDuplicates` directly after `Clear` on `Songs` and to keep it absent on the flat song
  lists and other levels; add `a_remove_duplicates_row_dedupes_the_songs_and_closes_the_menu`
  driving `run_context_action(..., BrowseContextAction::RemoveDuplicates, "RemoveDuplicatesBrowse")`.
- Docs. `docs/usage.md`: the context-menu paragraph gains `Remove duplicates` in the
  `Remove`/`Clear` sentence and the action summary; the Delete/Clear paragraph describes what the row
  keeps (the first copy), that a saved list's songs are shortened in place like Delete while a
  search over one is untouched, and that every other origin changes the showing list only.
  `docs/invariants.md` `## Browse row removal`: add a paragraph for the new sibling (guarantee, the
  `CurrentView::Songs` guard, the saved-list persistence, and the permutation/epoch rules) and name
  the new tests in **Pinned by**; `## Browse row context menu`: add the row to the `Remove`/`Clear`
  sentence and the re-dispatch list.

**Files touched.** `src/ui/browse/ordering.rs`, `src/ui/browse/tests.rs`,
`src/ui/handlers/browse/ordering.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/save_list.rs`, `src/ui/message.rs`, `src/ui/message/context.rs`, `src/ui/mod.rs`,
`src/ui/tests/removal_tests.rs`, `src/ui/tests/browse_context_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With `Songs` showing `[A, B, A, C, B]`, a right press on any row offers `Remove duplicates`
  directly after `Clear`; choosing it leaves `[A, B, C]` in that order, drops the selection, bumps
  that list's epoch, and leaves every other list, the current view, the search state, playback, the
  played history, and settings alone.
- The same menu on `All Songs`, `Recently Played`, Artists, Albums, or Playlists has no
  `Remove duplicates` row, and the message outside `Songs` changes nothing.
- On a list with no duplicate ids, the action is a no-op: the rows and epoch are unchanged and the
  menu still closes.
- With those songs opened from the saved list that stored `[A, B, A]` and no search active, the
  action leaves the saved list's ids `[A, B]` and its Playlists row count showing 2, and the next
  settings save carries the shortened `user_playlist=` line; with a search result over that same
  saved list showing, the action leaves the saved list's ids untouched.
- After a reverse or sort of a list with duplicates, the dedupe followed by the list's restore
  returns library order minus the dropped copies (no row lost or duplicated); the
  `## Browse row removal` and `## Browse row context menu` invariants and `docs/usage.md` describe
  the row, their **Pinned by** tests exist, and `make check` passes.

## Done
