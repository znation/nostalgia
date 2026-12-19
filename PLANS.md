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

### Drag a song-list row to reorder it: press a row, drag over another song row, and release moves it there like Alt+Up/Down, saved-list order persisting (planned 2026-12-18 by the plan role)

**Goal.** The classic Winamp playlist reorders rows with the mouse: press a row, drag it over
another row, release — the row lands there. Nostalgia reorders only through the context menu's
move rows, Alt+Up/Down, and the `move-row-*` remote commands; a mouse drag is missing. Add
drag reordering on song-level lists (`BrowseRowKind::Songs` — Songs, All Songs, Recently
Played, drawn in the library window and the playlist window alike, since both draw the browse
view). Album, artist, group, and Playlists rows keep today's behavior. A drop must be
equivalent to the equivalent Alt+Up/Down move: same reorder, same saved-list persistence,
same reveal, same epoch bump.

**Approach.**

1. New state: `WinampPlayer::row_drag: Option<RowDrag>` (src/ui/player.rs), with
   `RowDrag { epoch: u64, source: usize }` defined in the new handler module
   `src/ui/handlers/browse/row_drag.rs`. The drag starts inside
   `selection::rows::select_row` (src/ui/handlers/browse/selection/rows.rs) only when the
   current view's `browse_row_kind` is `BrowseRowKind::Songs` and the press selected a
   different row (`BrowseList::select_row` answers `Some(false)`) — a second press that opens
   the row starts no drag. The stored epoch is the showing list's epoch at press time, so any
   reply rendered from an older list is rejected.
2. Hover: new message `Message::RowDragHovered { epoch, index }`. The song-row builder
   (`row_button` in src/ui/views/browse/rows/row.rs) attaches `on_move` to the row's wrapping
   `MouseArea` only while `player.row_drag` is active — the list builders in
   src/ui/views/browse/rows/mod.rs carry the drag-active flag in their `ListKey`/`RowKey`, so
   starting or ending a drag rebuilds the song rows once each, and with no drag active a mouse
   move over a row publishes no message. The handler moves the selection to the hovered row
   through the same `showing_list(player).select_row(epoch, index)` call the press uses — the
   draw-time selection cell restyles the rows, so there is no rebuild, no reveal scroll, no
   fetch, and no navigation; a stale epoch clears the drag and does nothing. No new drag
   chrome is drawn: during a drag the only visible feedback is the existing selected-row
   highlight following the cursor, and the drop result uses today's row styling — nothing new
   to ground against a reference capture.
3. Drop and cancel: a new window-level listener `row_drag_message` in
   src/ui/subscriptions/listeners.rs, mirroring `title_drag_message` (the status is ignored so
   the drag follows the pointer off any widget): `ButtonReleased(Left)` maps to
   `Message::RowDragDrop`, `CursorLeft` maps to `Message::RowDragCancel`, and every other event
   maps to nothing. src/ui/subscriptions/mod.rs pushes
   `iced::event::listen_with(row_drag_message)` only while `player.row_drag` is active, exactly
   as it does for the title drag. The handlers live in `src/ui/handlers/browse/row_drag.rs`:
   - `row_drag_drop`: a stale epoch clears the drag and does nothing. Otherwise, when the
     selection differs from `source`, move the row with the new
     `BrowseList::move_row_from_to(source, selection)` and finish through ordering.rs's existing
     `reveal_after_move` — the reveal scroll, the saved-list stored-order rewrite, and the
     Apple Music copy resync the Alt+Up/Down path uses. A drop whose selection equals `source`
     (a press-and-release on one row, or a drag that returned home) reorders nothing and bumps
     no epoch.
   - `row_drag_cancel`: a stale epoch clears the drag and does nothing; otherwise the selection
     returns to `source` and the drag clears. The cursor leaving the window mid-drag is the
     cancel.
4. New list method `BrowseList::move_row_from_to(&mut self, from: usize, to: usize)` in
   src/ui/browse/ordering.rs: the same adjacent-swap walk `move_selected_to_edge` performs
   between the row and its target — items, cached titles and labels, and the library
   permutation in lockstep, the identity permutation allocated on demand — one epoch bump for
   the whole move, and the selection lands on the moved row at `to`. An out-of-range `from` or
   `to`, a loading or failed list, and `from == to` change nothing.
5. Wiring: three new message arms in src/ui/mod.rs beside the existing browse arms. The
   context menu's move rows, Alt+Up/Down, the remote `move-row-*` commands, and every CLI flag
   are untouched — no CLI surface changes, so HELP_TEXT and README stay as they are.
6. Docs: docs/usage.md's browse/playlist passage states that a song-list row reorders by drag
   (press, drag over another song row, release), that a saved list shown in stored order keeps
   the new order through reopen and restart the same way Alt+Up/Down does, and that moving the
   cursor out of the window cancels the drag. docs/invariants.md's browse section pins the
   drag's guarantees with the tests below.

**Files touched.** src/ui/player.rs, src/ui/handlers/browse/row_drag.rs (new),
src/ui/handlers/browse/selection/rows.rs, src/ui/handlers/browse/ordering.rs,
src/ui/browse/ordering.rs, src/ui/message.rs, src/ui/mod.rs,
src/ui/views/browse/rows/row.rs, src/ui/views/browse/rows/mod.rs,
src/ui/subscriptions/listeners.rs, src/ui/subscriptions/mod.rs, docs/usage.md,
docs/invariants.md, plus tests: a new handler family src/ui/tests/row_drag_tests.rs (messages
dispatched directly, the repo convention), list-method tests in src/ui/browse/tests.rs beside
`move_selected_swaps_with_the_neighbour_and_keeps_the_selection`, and a listener-mapping test
in src/ui/tests/subscriptions_tests.rs beside
`title_drag_listener_is_subscribed_only_while_dragging_and_maps_pointer_events`.

**Acceptance criteria.**

1. Drag reorder: in a song-level list (in either window), press row i, drag over row j, and
   release: row i appears at position j, stays selected, and the list scrolls to reveal it; the
   rows between keep their relative order — the outcome is identical, row for row (items,
   titles, labels, library positions), to performing the equivalent Alt+Up/Down sequence from
   the same starting list.
2. Saved-list persistence: a saved list shown in stored order, reordered by drag, shows the new
   order after close and reopen and after a restart — the stored ids were rewritten through the
   same path as the Alt+Up/Down move (the existing saved-list move tests' pattern, driven by
   the drag messages).
3. No-op press: a press and release on the same row reorders nothing, bumps no epoch, and
   fetches nothing; the row's second-press-to-open still works afterward.
4. Cancel: press a row, move the cursor out of the window without releasing — the drag ends
   with no reorder and the selection back on the pressed row.
5. Release outside a row: releasing the button over a non-row area inside the window (the
   scrollbar, the title bar, empty space) commits the drop at the last hovered row.
6. Stale epoch: a drag whose list was replaced mid-drag (a fetch landing, a view change) — the
   hover, drop, and cancel messages carrying the old epoch change nothing and clear the drag;
   the new list renders and selects normally.
7. Other levels unchanged: a press-drag-release on an album, artist, group, or Playlists row
   reorders nothing, and selection behavior on those rows is exactly today's `select_row`.
8. No hover spam: with no drag active, mouse movement over song rows publishes no message and
   builds no rows (the row-build counter convention); starting and ending a drag rebuilds the
   song rows once each.
9. The existing row-move behavior is unchanged: the context menu's move rows, Alt+Up/Down,
   Alt+Shift+Up/Down, the remote `move-row-*` commands, and their tests all pass as they do
   today.
10. The usage.md passage and the invariants.md section state the drag's behavior and
guarantees as above.

**Size.** Roughly 400-450 lines including tests: one state field and three small handlers in
one new module, one listener and its subscription condition, one list method reusing the
edge-walk pattern, one conditional view wiring with a cache-key component, two documentation
edits, and about eight to ten pinned tests. Every anchor is named above; the drop semantics
(parity with Alt+Up/Down), the cancel semantics, the epoch binding, and the absence of new drag
chrome are fixed — no design question is left open for the implementer.

### Mark a song-list row that carries a saved note with a trailing ` N` marker (planned 2026-12-18 by the plan role)

**Goal.** A song row on a song-level list — `Songs`, `All Songs`, `Recently Played`, in both the
docked library and the playlist editor window, which draws the same browse surface — shows a
trailing ` N` marker when the song carries a saved non-blank note, so a user's own annotations
are visible at a glance the way Apple Music's explicit rating already is through the ` E` marker.
Today a note is invisible until the user opens File info (`Alt+3`) for each row and reads the
`Notes:` line.

**Approach.**

- Marker rule: `song_row` in `src/ui/views/browse/rows/text.rs` gains a `has_note: bool` argument
  and appends ` N` to the title it renders, after any ` E` marker — an explicit noted song reads
  `Title E N`, a noted Clean or unrated song `Title N`. The marker rides on top of the cached
title exactly like ` E` does: the list's cached `titles` (built by `store_songs` in
  `src/ui/handlers/browse/fetch.rs`) stay unmarked, so Jump to File matching, the song lists'
sort keys, the `%` title-format tokens, and the `Rating:` line are unaffected.
- Note source: the song-list view arms in `src/ui/screen/library.rs` (`CurrentView::Songs`,
  `AllSongs`, `RecentlyPlayed`) already take a second `player.state.blocking_lock()` for the
current track's id; under that same guard they pass `&state.notes` (`AppState::notes`,
  `src/state.rs` — the borrowed-map pattern the current-track id already uses) plus the player's
  note revision into `views::view_songs` / `view_all_songs` / `view_recently_played` in
  `src/ui/views/browse.rs`, which pass both to `song_list` in `src/ui/views/browse/rows/mod.rs`.
  A row's `has_note` is `notes.get(&song.id)` being `Some` and non-blank after trim: `save_note`
  trims and deletes blank notes, so only a hand-edited settings file (`note-<id>=` rows held
  verbatim, `src/settings/fields.rs`) can carry a blank entry, and it draws no marker.
- Cache invalidation: `WinampPlayer` (`src/ui/player.rs`) gains a transient `note_revision: u64`,
  not persisted — the settings file format is unchanged. `save_note` in
  `src/ui/handlers/file_info.rs`, the single write point for the Edit note submit and the
  `--set-note` / `--clear-note` remotes, increments it on both its remove and insert branches.
  The revision joins `ListKey` and `RowKey` in `src/ui/views/browse/rows/mod.rs` (whatever fields
  those structs carry when the entry is implemented), so a note save rebuilds the song list's
  rows on the next view. Without it the `LazyRow` cache would reuse the pre-save row element —
  the epoch is the row text's revision and a note save bumps none — and the marker would stay
  stale until the user navigates away and back. Note saves are rare, so a one-time rebuild per
  save is the whole cost; position and playback polls change no key.
- No new chrome: the marker is row text like ` E`, drawing through today's row styling, selection
  bar, `▶` prefix, and length label. Nothing new to compare against `winamp-screenshots/`, whose
  captures no role can view (git-lfs pointers); the marker's precedent is the landed ` E` row
  text and the pinned strings in `docs/invariants.md`.

**Files touched.** `src/ui/player.rs`, `src/ui/handlers/file_info.rs`,
`src/ui/views/browse/rows/text.rs`, `src/ui/views/browse/rows/mod.rs`, `src/ui/views/browse.rs`,
`src/ui/screen/library.rs`, `src/ui/views/tests/browse_row_text.rs`,
`src/ui/tests/note_editing_tests.rs`, `docs/invariants.md` (`## Browse row labels`),
`docs/usage.md`.

**Acceptance criteria.**

1. A song with a saved non-blank note shows its row title ending in ` N` on `Songs`, `All Songs`,
   and `Recently Played`, in the docked library and the playlist editor window alike; a song with
   no note shows its title unchanged.
2. An explicit song with a note reads `Title E N` — the rating marker before the note marker; an
   explicit song without a note still reads `Title E`; a noted song that is Clean or unrated
   reads `Title N`.
3. A blank note entry — a hand-edited settings file's `note-<id>=` — draws no marker.
4. Saving a note in the File info `Edit note` box, and `--set-note` / `--clear-note`, updates the
   marker on the song row on the next view without navigating away and back, and removes it when
   the note is removed or blanked; a remote command with no target writes nothing and bumps no
   revision.
5. The marker is display-only: Jump to File matching, the song lists' sort keys, selection,
   playback, and the cached `titles` are unchanged by a row carrying it, and the settings file
   gains no new field.
6. Tests: row-text tests in `src/ui/views/tests/browse_row_text.rs` for the four marker
   combinations and the cached-title case (mirroring
   `song_row_marks_an_explicit_track_with_a_trailing_e`), and note-revision tests in
   `src/ui/tests/note_editing_tests.rs` (a save bumps the revision on both branches, the no-target
   remotes bump nothing).
7. The `docs/usage.md` passage naming the song rows' trailing ` E` marker names the ` N` marker
   and its note rule beside it, and the `docs/invariants.md` `## Browse row labels` section's
   guarantee and `Pinned by.` list carry the marker and its revision invalidation.

**Size.** Roughly 200-300 lines including tests: one player field and one increment at the single
note write point, one `song_row` argument and marker branch, one map borrow and revision threaded
through three view functions and the two cache-key structs, two documentation edits, and about six
pinned tests. Every anchor is named above; the marker's wording and order, the blank-note rule,
the revision's write point and cache role, and the absence of new chrome are fixed — no design
question is left open for the implementer.

## Done
