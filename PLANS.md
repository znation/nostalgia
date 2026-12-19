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

### Drag a saved-list row in the Playlists view to reorder it: press a saved row, drag over another saved row, and release moves it there, the new stored order persisting like `Move list up` (planned 2026-12-18 by the plan role)

**Goal.** In the Playlists view — the docked library and the playlist editor window, which share
`view_library` — a saved-list row drag-reorders like a song-list row does: press a saved row,
drag over another saved row, release, and the dragged list lands where the hovered list was,
selected and revealed, with the new order committed to the stored order so it survives closing
and reopening the Playlists view and restarting, exactly like the context menu's `Move list
up/down/to top/to bottom` rows and the `--move-list-*` remotes. Today a saved list's position
moves only through those menu rows and remotes: Alt+Up/Down on a Playlists row moves the rendered
row one-shot and reopening restores the stored order, and library-playlist rows have no order of
their own and keep the plain press behavior.

**Approach.**

- Drag start: `select_row` in `src/ui/handlers/browse/selection/rows.rs` starts
  `WinampPlayer::row_drag` today only on the song levels (`browse_row_kind(...).is_songs()`).
  Extend it: in `CurrentView::Playlists`, a first press that selects a different row also starts
  a drag when the pressed row is a saved-list row — `player.playlists.items[index].id ==
  SAVED_PLAYLIST_ROW_ID` — and `player.playlists.in_library_order()` (`src/ui/browse/ordering.rs`)
  holds. A sorted, reversed, loading, or failed Playlists view, and a library-playlist row, keep
  the plain press; a second press that opens the row starts no drag, as on the song levels.
- Hover: `row_drag_hovered` in `src/ui/handlers/browse/row_drag.rs` widens its view gate from the
  song levels to the song levels plus `Playlists`; the epoch guard and the "stale or off-view
  clears the drag" rule stay as they are. As on the song levels, a hover moves the selection
  through the same `select_row` call over any playlist row, library rows included.
- Drop: `row_drag_drop` widens its gate the same way. On the Playlists view, when the epoch still
  names the showing list and the selection differs from the drag's source, resolve the selected
  row through `save_list::selected_saved_list` (rendered index to stored index and name, `Some`
  only for a saved row): on `Some((target, _))`, remove the source saved list from
  `player.saved_playlists` at its stored index — resolved from the source rendered index through
  the same `saved_playlist_index` seam `selected_saved_list` uses, via a small rendered-to-stored
  helper beside them in `src/ui/handlers/save_list/mod.rs` — and insert it at the hovered list's
  post-removal stored index, `target` when `target < source` and `target - 1` otherwise, so the
  dragged list lands exactly where the hovered list was. Then `refresh_saved_playlist_rows` in
  `src/ui/handlers/browse.rs` rebuilds the rendered rows (its `store` bumps the epoch), the
  handler selects the dragged row's new rendered index (`library_rows + insert_at`, with
  `library_rows` recomputed after the refresh) and schedules `scroll::reveal_browse_row` on it —
  the same reveal the row-move finish uses. No Apple Music request goes out: saved-list order has
  no remote counterpart. When the selection at release is a library-playlist row, or still equals
  the source, nothing reorders, no epoch bumps, and the selection stays where the cursor left it.
- Cancel: `row_drag_cancel` widens its gate the same way; the selection returns to the pressed
  row exactly as on the song levels.
- View plumbing: `views::view_playlists` in `src/ui/views/browse.rs` takes a
  `row_drag_active: bool` and passes it to `scrollable_list_lazy` in place of its hard-coded
  `false`; the `CurrentView::Playlists` arm of `view_library` in `src/ui/screen/library.rs`
  passes `player.row_drag.is_some()`, like the song-list arm. `row_button` in
  `src/ui/views/browse/rows/row.rs` already attaches the hover publisher to every row while the
  flag is set, so playlist rows follow the drag state with no row-builder change, and both
  surfaces — the docked library (`src/ui/screen/normal.rs`) and the playlist editor window
  (`src/ui/screen/playlist.rs`) — get the drag through the one `view_library` call site.
- No new chrome: the drag's visible behavior is the existing selection bar following the cursor —
  the same behavior the song-row drag ships, with unchanged row styling. No reference capture
  covers the playlist editor's list window (`winamp-screenshots/README.md`'s Gaps section), so
  the behavior contract pins to the project's own list-move vocabulary rather than a capture.

**Files touched.** `src/ui/handlers/browse/selection/rows.rs`,
`src/ui/handlers/browse/row_drag.rs`, `src/ui/handlers/save_list/mod.rs`,
`src/ui/views/browse.rs`, `src/ui/screen/library.rs`, `src/ui/tests/row_drag_tests.rs`,
`src/ui/views/tests/browse.rs`, `docs/usage.md`, `docs/invariants.md` (`## Browse selection`,
`## Browse row order`).

**Acceptance criteria.**

1. In the Playlists view — docked library and playlist editor window alike — pressing a
   saved-list row, dragging over another saved-list row, and releasing moves the dragged list to
   the hovered list's old position: the new order shows at once, survives closing and reopening
   the Playlists view, and survives a restart through the settings file's saved-list order; the
   dragged row ends selected and scrolled into view.
2. The drop reorders no other saved list, touches no song list, changes the selection only to the
   dragged row, leaves playback and every transient panel alone, and sends no Apple Music request.
3. A press and release on one saved row reorders nothing and bumps no epoch, and the row's
   second-press-to-open still works afterward.
4. Releasing over a library-playlist row reorders nothing and leaves the selection on the hovered
   row; pressing a library-playlist row starts no drag and keeps the plain press behavior —
   select, and a second press opens the list.
5. A sorted, reversed, loading, or failed Playlists view starts no drag; and a drag whose list
   was re-stored mid-drag — a fetch landing, a navigation, a sort, a new saved list appearing —
   commits nothing on release and clears, through the existing epoch guard.
6. Moving the cursor out of the window mid-drag cancels it: the selection returns to the pressed
   row and the stored order is untouched.
7. The context menu's `Move list up/down/to top/to bottom` rows and the `--move-list-*` remotes
   keep their exact behavior, and Alt+Up/Down on a Playlists row stays the one-shot move it is.
8. Tests in `src/ui/tests/row_drag_tests.rs`, mirroring the existing song-drag test names: a
   saved-row press starts a drag; a drop commits the stored order (asserting
   `saved_playlists`' order and the rendered rows, the dragged row selected and revealed); a drop
   over a library row reorders nothing; a same-row drop is a no-op; a cancel restores the pressed
   row's selection; a library-row press starts no drag; a sorted view starts no drag; a stale
   epoch commits nothing. A view test in `src/ui/views/tests/browse.rs` pins that playlist rows
   carry the hover publisher only while a drag is active, mirroring the song rows'.
9. `docs/usage.md`'s mouse-drag passage — the one stating a drag exists only on the song-level
   lists and that playlist rows keep the plain press behavior — names the saved-list-row drag,
   its persistence, and the library-row exception, and the Playlists context-menu passage
   cross-references it; `docs/invariants.md`'s `## Browse selection` and `## Browse row order`
   drag guarantees carry the Playlists extension and its pinned tests.

**Size.** Roughly 250-350 lines including tests: one gate extension in the press start and the
three `row_drag` handlers, one stored-order drop finish reusing the existing saved-list seams
(`saved_playlist_index`, `selected_saved_list`, `refresh_saved_playlist_rows`,
`scroll::reveal_browse_row`), one view parameter and one caller argument, two documentation
edits, and about eight pinned tests. Every anchor is named above; the drop's landing rule, the
library-row and sorted-view exceptions, the no-remote rule, and the absence of new chrome are
fixed — no design question is left open for the implementer.

### Give the Sort panel and the BROWSE context menu the OPTIONS menu's keyboard row navigation: while either is open, Up/Down moves the row highlight and Enter runs the highlighted row (planned 2026-12-18 by the plan role)

**Goal.** The OPTIONS menu is fully keyboard-driven: Alt+O opens it, Up/Down clamp a row
highlight, Enter invokes the highlighted row through its existing mouse handler, and opening
resets the `options_selected` index to zero (docs/invariants.md `## Options panel`). The Sort
panel (the `Sort` button beside `Top`, or the context menu's `Sort` row) and the BROWSE row
context menu (a row's right press, Shift+F10, or `--open-browse-context`) are mouse-only: neither
carries selection state, a key mapper, or a highlight. The context menu has a keyboard open route
(Shift+F10) but no row of it is reachable; the Sort panel opens by mouse (the `Sort` button beside
`Top`) or through the context menu's `Sort` row, and no row of it is reachable. Give both menus
the OPTIONS menu's navigation, reusing the established pattern rather than inventing a second one:
with it, a keyboard-only user reaches and operates both menus — Shift+F10, Down to `Sort`, Enter
opens the Sort panel, whose rows then navigate the same way.

**Approach.** Mirror the Options keyboard route exactly, panel by panel:

1. `src/ui/player.rs`: add `sort_menu_selected: usize` and `browse_context_selected: usize`
   beside `options_selected`, both defaulting to 0.
2. `src/ui/message.rs`: add `SortMenuSelectionUp`, `SortMenuSelectionDown`,
   `SortMenuSelectionActivate`, `BrowseContextSelectionUp`, `BrowseContextSelectionDown`, and
   `BrowseContextSelectionActivate` beside `OptionsSelectionUp/Down/Activate`.
3. `src/ui/shortcuts.rs`: add `message_for_sort_menu_with` and `message_for_browse_context_with`
   beside `message_for_options_with` — a plain Up/Down/Enter (no Control, Alt, or Logo) maps to
   that menu's three selection messages; every other key falls through to `message_for_with`, so
   Escape keeps closing the menu through `Message::EscapePressed` and the remaining keys keep
   routing exactly as they do while the OPTIONS menu is open today.
4. `src/ui/subscriptions/mod.rs`: extend `KeyMode` with `SortMenu` and `ContextMenu`; add
   `sort_menu_open` and `browse_context_open` parameters to `subscriptions()` and append the two
   branches to the existing chain (JumpFile, then Options, then SortMenu, then ContextMenu, else
   Normal — the flags are mutually exclusive with each other and with the existing panels because
   opening a menu runs `close_transient_panels`). The captured-event allowance that lets the
   Options navigation messages through while focus can remain in a covered search box must admit
   the new selection messages the same way.
5. `src/ui/mod.rs`: the `.subscription` closure passes `player.sort_menu_open` and
   `player.browse_context_open`; `update` dispatches the six new messages to their handlers.
6. Handlers beside `options_selection_up/down/activate` in
   `src/ui/handlers/window/panels.rs`: movement clamps at the first and last row and does nothing
   while its menu is closed; opening resets its index to 0 at the points that set
   `sort_menu_open`/`browse_context_open` true (the Sort toggle handler and
   `handlers::browse::context`'s open paths — the right-press route and `open_browse_context`);
   Activate runs the highlighted row through its existing mouse message — for Sort, the
   `sort_rows_for(view)` row at the index publishes `Message::SortFieldSelected(field, order)`
   and the Close row publishes `Message::ToggleSortMenu`; for the context menu, the
   `handlers::browse::context::context_rows_for` row (recomputed with the same arguments the
   overlay passes) publishes `Message::BrowseContextAction(action)` and Close publishes
   `Message::CloseBrowseContext`. Activate clamps the index into the row vector as a defense
   against a stale index, so an out-of-range value runs nothing.
7. Views: `view_sort_menu_overlay` and `view_browse_context_overlay` take the selected index and
   draw the highlighted row with the OPTIONS menu's row-highlight style — reuse
   `views::options::options_row_style`, already visible at the `views` module level; the labels
   and the mouse messages stay exactly as they are.
8. Docs: `docs/usage.md`'s Sort-panel and context-menu paragraphs and the keyboard bindings
   section state the Up/Down/Enter route for both menus; `docs/invariants.md` records the same
   guarantee for both menus beside `## Options panel` (or extends a sibling section), with the
   new tests listed under Pinned-by.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/shortcuts.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/handlers/window/panels.rs`,
`src/ui/views/sort_menu.rs`, `src/ui/views/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`, and the test files beside `src/ui/tests/options_menu_tests.rs` and
`src/ui/tests/browse_context_open_tests.rs` (mapper tests in the shortcuts test family, plus
selection-clamp, reset-on-open, and activate-each-row tests per menu).

**Acceptance criteria.**

1. With the Sort panel open over a song list, Up and Down move the blue row highlight across the
   panel's rows (`Title: Asc` through `Length: Desc`, then `Close`), clamping at the first and
   last row; Enter on a highlighted sort row reorders the showing list in that direction and
   closes the panel exactly as clicking the same row does; Enter on `Close` closes the panel
   reordering nothing.
2. With the BROWSE context menu open (a row's right press, or Shift+F10), Up and Down highlight
   its rows — including the level-specific rows it draws, such as the Playlists level's saved-list
   move rows and the song levels' `Play next`/`Cancel play next` toggle — and Enter runs the
   highlighted row's action and closes the menu exactly as clicking it does; Enter on `Close`
   closes without acting.
3. Reopening either menu starts the highlight at the first row; an index left over from a previous
   open of a differently shaped menu never highlights or runs a row.
4. Escape still closes either menu without running a row, unchanged.
5. While either menu is open, every key besides Up/Down/Enter routes exactly as it does while the
   OPTIONS menu is open today, and with no menu open plain Up/Down still nudge the volume (a
   regression pin).
6. `docs/usage.md` and `docs/invariants.md` name the navigation for both menus; `make check`
   passes.

**Dedupe and scope.** Checked `## Planned` (import 2/2 touches the OPTIONS menu's rows; the drag
entry touches song rows and the move-row behavior; the pending note-marker entry changes row
 text), `PLANS-DONE.md` (grep: no entry builds in-menu keyboard navigation for these two panels —
 the group-play entry's "Shift+F10, Down to it, Enter" criterion describes a route the code never
 carried: `KeyMode` has only Normal/JumpFile/Options and no mapper reaches `SortFieldSelected` or
 `BrowseContextAction` from a key), and `docs/usage.md` (documents Shift+F10 only as the open
 route). The drag entry also edits `src/ui/subscriptions/mod.rs`; the two changes touch different
 regions of it and this entry changes no move-row behavior. Out of scope: keyboard access to any
 other transient panel (the naming panels already focus their text box), new chords, and any
 change to the rows themselves.

**Size.** Roughly 300-400 lines including tests: two state fields, six messages, two small
 mapper-and-handler triples, two `KeyMode` branches, two view signatures, two documentation
 edits, and about eight to ten pinned tests. Every anchor is named above; the pattern is the
 OPTIONS menu's own, so no design question is left open for the implementer.

## Done
