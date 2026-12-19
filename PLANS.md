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

### List file support, part 2/2: Import a saved list from a text file of song ids through an `Import list...` OPTIONS row (planned 2026-12-18 by the plan role; "requires part 1/2 landed")

**Goal.** The file part 1/2's `Export list...` writes can be turned back into a
saved list: an `Import list...` row in the OPTIONS menu reads a list file and
stores it under the file's stem, so an exported list is restorable on this
machine — visible in the Playlists view at once and persisted in the settings
file.

**Decisions (settled here; no design question left open).** The list's name is
the file's stem (`Path::file_stem`), validated through `naming::checked_name`
like every saved-list name. Committing replaces in place a case-insensitively
matching existing list (keeping its stored name and position) or appends a new
list at the end — the same rule the Save list panel follows. Import is
local-only: it issues no Apple Music request and touches no
`save_list_note`/`save_list_sync_epoch`, even signed in; a list's remote copy,
if any, is left alone, exactly as local row edits leave it. Ids the library no
longer answers are dropped when the list opens — the existing resolution rule
in src/ui/handlers/save_list/open.rs, unchanged. Ids are validated against the
settings line format: `user_playlist=` splits its value at the first `:` and
comma-splits the id tail, so an imported id containing `,`, any control
character, or leading/trailing whitespace is refused at import instead of
corrupting the line or shifting on the round trip.

**Approach.**

1. src/ui/message/options.rs: add an `ImportList` variant to `OptionsRow`
   after `ExportList` (bump `ALL`'s length), its `message()` giving the new
   toggle. src/ui/views/options.rs: the label is `Import list...`.
2. src/ui/message.rs: `Message::ToggleImportList`,
   `Message::ImportListChanged(String)`, `Message::ImportListSubmitted` beside
   the export variants; dispatch in src/ui/mod.rs. src/ui/player.rs:
   `import_list_open`, `import_list_path`, `import_list_note` beside the
   export fields, joining the same panel-open checks.
3. New src/ui/handlers/save_list/import.rs: the toggle opens and closes the
   panel exactly like the export/save toggles — on every browse level, since
   import reads no showing list. The submit handler: an empty path stores
   `Type a path`; an unreadable file stores `Import failed` with the verbatim
   `io::Error` on stderr; parsing trims each line, skips blank and `#`-leading
   lines, and collects the rest as ids in file order; zero ids store `The file
   holds no song ids`; any id that is empty after trimming, differs from its
   trimmed form, contains `,`, or contains any control character stores `One
   of the song ids is not plain text` — every refusal keeps the panel open and
   saves nothing. A refused stem stores `naming::checked_name`'s note (for
   example `Use it without a colon`).
4. The commit shares one helper with `commit_showing_list` (src/ui/handlers/
   save_list/save.rs): factor its local half — the `saved_playlist_index`
   replace-or-push plus `refresh_saved_playlist_rows` — into a helper taking
   `(name, ids)`, called by both the save path (behavior unchanged) and the
   import path, which closes the panel after a successful commit. No
   `sync_into` call, no epoch bump, no note on the save panel.
5. src/ui/views/save_list.rs: `view_import_list_overlay` reusing `NamingPanel`
   — heading `IMPORT LIST`, placeholder `File path`, input id
   `nostalgia-import-list-path`, close `Message::ToggleImportList`, no delete
   row — stacked by src/ui/screen/overlay.rs beside the export branch.
6. Tests in a new src/ui/tests/import_list_tests.rs (registered in
   src/ui/tests/mod.rs), and the OPTIONS view tests updated for the row: a
   hand-written fixture file (ids one per line, a `#` comment line, a blank
   line) imports under the file's stem with the file's ids in order, closes the
   panel, and refreshes the Playlists sentinel rows; a round trip — export a
   showing Songs list through part 1/2's handler, import the file back — yields
   the same ids under the exported file's stem; a comma-bearing, control-
   character-bearing, or whitespace-padded id stores `One of the song ids is
   not plain text` and saves no list; a comments-only file stores `The file
   holds no song ids`; a stem containing `:` stores `Use it without a colon`;
   importing over an existing name (case-insensitively) replaces the ids in
   place keeping the stored name and position; a signed-in player's import
   issues no request through the injectable `AppleMusicService` seam and leaves
   `save_list_note` untouched; an unreadable path stores `Import failed`; an
   empty path stores `Type a path`.
7. Docs in the same change: docs/usage.md's OPTIONS menu row list gains `Import
   list...` and the list-file passage gains the import rules (name from the
   file's stem, in-place replacement on a case-insensitive name match, id
   refusals, local-only — no Apple Music write); docs/invariants.md's `##
   Options panel` section gains the row and the `## List file export` section
   (or a sibling import section) carries the validation rules, the commit
   semantics, and the tests in its Pinned-by list.
8. `cargo build --locked` exits 0.

**Acceptance criteria.**

- Given a list file whose trimmed non-`#` lines are song ids, pressing the
  OPTIONS `Import list...` row on any browse level opens the `IMPORT LIST`
  panel; typing the file's path and submitting stores a saved list named after
  the file's stem holding exactly those ids in that order, closes the panel, and
  shows the list in the Playlists view without a restart.
- Importing over an existing list's name (ignoring ASCII case) replaces that
  list's ids in place, keeping its stored name and position; the settings file
  persists the result through the existing save pipeline (no new settings
  field).
- Every refusal above keeps the panel open, saves nothing, and shows its exact
  note; an unreadable file additionally logs the verbatim `io::Error` on
  stderr.
- A signed-in import issues no Apple Music request and writes no note or epoch
  on the Save list panel's state; an imported list's existing remote copy, if
  any, is untouched.
- The tests named in step 6 pin every criterion above, including the round
  trip against part 1/2's writer; docs/invariants.md names them too.

**Dedupe and scope.** Part 1/2 defines and implements the writer; this entry
implements the reader against the format it pins, which is why it carries the
`"requires part 1/2 landed"` clause. No other planned, pending, or finished
entry covers list files (the same grep as part 1/2: only `user_playlist=`
settings-format prose). The commit helper factor is the only touch on the save
path, and the save path's behavior is unchanged and stays pinned by its
existing tests.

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

## Done
