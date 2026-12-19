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

## Done
