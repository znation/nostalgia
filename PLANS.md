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

### Give the ADD TO LIST panel's saved-list pick list keyboard row navigation: while the panel is open, Up/Down moves the row highlight over the saved lists and fills the name box with the highlighted list's full stored name — exactly what clicking a row does — while Enter and `Save` keep appending the typed name (planned 2026-12-18 by the plan role)

**Goal.** The `ADD TO LIST` panel's saved-list pick list (`saved_lists_pick_list` in
`src/ui/views/add_to_list.rs`) is mouse-only: clicking a row fills the name box with that list's
full stored name (`Message::AddToListNameChanged`). The OPTIONS menu, the Sort panel, and the
BROWSE context menu already carry keyboard row navigation (Up/Down/Enter), but this panel does
not — a keyboard-only user who opens it can only append to a list whose exact name they can
type. This plan gives the pick list the same keyboard treatment, adapted to the panel's
semantics: its rows' action is "fill the box", and Enter must stay the box's submit, so Up/Down
moves the highlight and fills the box as it moves (exactly what a click does), and Enter/`Save`
are untouched.

**Approach.**

- State: `WinampPlayer` gains `add_to_list_selected: Option<usize>` (`src/ui/player.rs`, beside
  `add_to_list_open`/`add_to_list_name`/`add_to_list_note`): `None` is no highlight. The panel
  opens with no highlight and the empty box, so an errant Enter cannot append to a pre-picked
  list. The field clears on open, on close (`close_add_to_list`), and on any keystroke in the
  box (`add_to_list_name_changed` clears it, exactly as it clears the note); a submit — refused
  or successful — leaves it alone.
- Messages: `Message::AddToListSelectionUp` / `Message::AddToListSelectionDown`
  (`src/ui/message.rs`, beside the existing `AddToList*` messages), following the
  `SortMenuSelectionUp/Down` naming. No activate message: Enter is never captured.
- Key capture: a `message_for_add_to_list_with` mapper in `src/ui/shortcuts.rs`. Rather than a
  fourth byte-similar copy of the unmodified-key guard, extend the shared `row_navigation_with`
  helper (landed by the dedupe role) to take its activate message as an
  `Option<fn() -> Message>`: the three existing menus pass `Some(...)`, and the ADD TO LIST
  mapper passes `None` — its Up/Down arms map to the two selection messages, Enter is not
  captured, and every other event falls through to `message_for_with` under the saved keymap.
  The mapper's doc comment records why Enter stays free: it is the name box's submit path
  (`chrome_text_input`'s submit → `Message::AddToListSubmitted`), and capturing it would risk a
  double submit.
- Wiring: a `KeyMode::AddToList` variant in `src/ui/subscriptions/mod.rs`; `subscriptions()`
  gains an `add_to_list_open: bool` parameter and the listener chain selects the new mode while
  the panel is open (the call site in `src/ui/mod.rs` passes `player.add_to_list_open`, beside
  `browse_context_open` — the transient panels are mutually exclusive, so the chain order
  matches the other panel flags). `route_key`'s pass-through allowlist admits the two selection
  messages under the new mode, so navigation works while the name box has focus — the box
  captures arrows for caret movement, exactly as the OPTIONS menu navigates over the covered
  search box.
- Handlers: `add_to_list_selection_up` / `add_to_list_selection_down` in
  `src/ui/handlers/save_list/append/panel.rs`: a no-op while the panel is closed or no saved
  list is stored. From `None`, Down highlights the first stored list and Up the last; from
  `Some(index)`, the highlight steps one row and clamps at both ends (the Sort panel's
  `saturating_sub`/`min` rule), re-clamped against the stored lists' current count so a stale
  index can never name a missing row. Each move sets `add_to_list_name` to the highlighted
  list's full stored name and clears `add_to_list_note` — the same box effect a click has — and
  schedules a reveal of the highlighted row.
- Reveal: the pick list's `Scrollable` gains a widget-id constant and its rows a fixed-height
  constant in `src/ui/views/add_to_list.rs` (mirroring `BROWSE_LIST_ID`/`BROWSE_ROW_HEIGHT`/
  `BROWSE_LIST_PADDING` in `src/ui/views/browse/rows/mod.rs`), and each move schedules
  `handlers::browse::scroll::reveal_row` with that id and the row's geometry, so the highlighted
  row scrolls fully into view under the same minimal-reveal rule as the browse list and the
  scroll does not move when the row is already fully visible.
- View: `saved_lists_pick_list` and `view_add_to_list_overlay` gain a
  `selected: Option<usize>` parameter; `src/ui/screen/overlay.rs` passes
  `player.add_to_list_selected`. The highlighted row draws with `options_row_style` — the
  OPTIONS menu's row-highlight style the Sort panel already uses — while the rows' labels,
  messages, and mouse behavior stay exactly as they are. No new chrome.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/shortcuts.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/handlers/save_list/append/panel.rs`,
`src/ui/views/add_to_list.rs`, `src/ui/screen/overlay.rs`, `src/ui/tests/add_to_list_tests.rs`,
`src/ui/shortcuts/tests.rs`, `docs/usage.md`, `docs/invariants.md` (`## Saved playlists`, the
ADD TO LIST pick-list bullet).

**Acceptance criteria.**

1. With the `ADD TO LIST` panel open and at least one saved list stored, ArrowDown highlights
   the first saved list and the name box shows that list's full stored name; each further
   ArrowDown moves the highlight one list down, stopping at the last list, and ArrowUp moves it
   back one, stopping at the first; from no highlight, ArrowUp highlights the last list. The
   highlighted row draws with the OPTIONS menu's row-highlight style.
2. A keystroke in the name box clears the highlight and keeps the typed text; the next
   ArrowDown starts again from the first saved list.
3. Enter and the `Save` button keep their exact current behavior — they append the box's name
   (typed or picked) and close the panel on success — and a pick move never appends: after
   ArrowDown fills the box, one Enter appends the captured songs exactly once (a pin test
   asserts the target list gains one copy, not two).
4. With no saved list stored, or with the panel closed, ArrowUp/ArrowDown change nothing — no
   name, note, highlight, or scroll.
5. Moving the highlight past the pick list's visible window scrolls the highlighted row fully
   into view, and a move that leaves it fully visible does not scroll; the `Save`/`Close` row
   stays drawn.
6. Clicking a pick row keeps its exact behavior: it fills the box and clears the note, draws no
   highlight, and appends nothing.
7. Tests: in `src/ui/tests/add_to_list_tests.rs` — the first Down fills and highlights; stepping
   clamps at both ends; Up from no highlight picks the last list; typing clears the highlight;
   no lists and closed panel are no-ops; Enter after a pick appends exactly once. In
   `src/ui/shortcuts/tests.rs` — the new mapper returns the two selection messages for
   unmodified ArrowUp/ArrowDown and passes Enter, Escape, and modified arrows through to the
   normal keymap bindings, and the three existing menus keep their activate capture. A geometry
   pin (inline, mirroring `src/ui/handlers/browse/scroll.rs`'s inline tests) fixes the pick
   rows' reveal offsets.
8. `docs/usage.md`'s ADD TO LIST passage names the keyboard navigation, the fill-as-you-move
   behavior, and the Enter-unchanged rule; `docs/invariants.md`'s `## Saved playlists`
   ADD TO LIST pick-list bullet carries the same guarantee.

**Size.** Roughly 250-350 lines including tests: one player field, two messages, one mapper and
one `Option` parameter on the shared capture helper, one KeyMode arm plus its allowlist entry,
two clamp-and-fill handlers reusing the existing reveal seam, one view parameter and one
highlight style, one call-site argument, two documentation edits, and about seven pinned tests.
Every anchor is named above; the no-highlight-on-open rule, the clamp-and-fill-on-move rule, the
typing-clears rule, the no-Enter-capture rule, and the no-new-chrome rule are fixed — no design
question is left open for the implementer.

### Give the BOOKMARKS panel the OPTIONS menu's keyboard row navigation: while the panel is open, Up/Down moves the row highlight over the saved stream URLs, Enter plays the highlighted URL exactly as its row's play button does, and Delete removes the highlighted bookmark exactly as its Delete button does (planned 2026-12-18 by the plan role)

**Goal.** The transient row lists are now keyboard-driven one by one: the OPTIONS menu
(`## Options panel`), the Sort panel, and the BROWSE context menu got Up/Down/Enter row
navigation, and the ADD TO LIST pick list has its own planned entry. The BOOKMARKS panel
(the OPTIONS menu's `Bookmarks...` row, Ctrl+D, or the `--bookmarks` remote) is still
mouse-only: each saved URL draws a play button and a `Delete` button, the list has no
selection state, no key mapper, and no highlight, so a keyboard-only user cannot reach any
row. The panel is the last row list in the panel group whose rows are single-purpose
controls, so it takes the same navigation with one addition: `Delete` removes the
highlighted bookmark through the row's own `Delete` button route, making the panel fully
keyboard-operable.

**Approach.** Mirror the Sort panel / BROWSE context menu navigation exactly, with a
`Delete` capture on top:

1. `src/ui/player.rs`: add `bookmarks_selected: usize` beside `options_selected` and
   `sort_menu_selected`, defaulting to 0.
2. `src/ui/message.rs`: add `BookmarksSelectionUp`, `BookmarksSelectionDown`,
   `BookmarksSelectionActivate`, and `BookmarksSelectionDelete` beside the
   `SortMenuSelection*` variants.
3. `src/ui/shortcuts.rs`: add `message_for_bookmarks_with` (and the `#[cfg(test)]`
   `message_for_bookmarks` shorthand) beside `message_for_sort_menu_with`: a plain Up,
   Down, Enter, or Delete press with Control, Alt, and Logo released maps to the panel's
   four selection messages; every other event falls through to `message_for_with`, so
   Escape keeps closing the panel through the dedicated `escape_key_message` listener and
   the remaining keys keep their bindings. The mapper is self-contained — it does not
   extend or reuse `row_navigation_with`, which captures only Up/Down/Enter — so it needs
   no shared-helper change.
4. `src/ui/subscriptions/mod.rs`: extend `KeyMode` with `Bookmarks`; add a
   `bookmarks_open: bool` parameter to `subscriptions()` (the one-flag-per-panel shape)
   and append the branch after `browse_context_open` (the flags are mutually exclusive:
   `toggle_bookmarks` runs `close_transient_panels`, which clears every panel flag, and
   every other panel toggle clears `bookmarks_open` through the same closer). The
   captured-event allowance in `route_key` must admit the four new selection messages
   under `KeyMode::Bookmarks` the same way it admits the Options/SortMenu/ContextMenu
   ones, so the capture works while focus can remain in a covered search box. `Delete`
   capture matters here: in `KeyMode::Normal` the plain Delete key removes the showing
   songs list's selected row, and while the panel is open it must act on the highlighted
   bookmark instead.
5. `src/ui/mod.rs`: the `.subscription` closure passes `player.bookmarks_open`; `update`
   dispatches the four new messages to `handlers::bookmarks`.
6. Handlers beside `toggle_bookmarks` in `src/ui/handlers/bookmarks.rs` (not
   `handlers/window/panels.rs` — the panel's own handler module): movement clamps at the
   first and last row and does nothing while the panel is closed or the list is empty;
   `toggle_bookmarks` resets `bookmarks_selected` to 0 where it sets `bookmarks_open`
   true — the sole open path, since the OPTIONS row, the `bookmarks` keymap action, and
   the `--bookmarks` remote (`Command::Bookmarks` → `Message::ToggleBookmarks` in
   `src/ipc/protocol/dispatch.rs`) all arrive as `ToggleBookmarks`. Activate re-dispatches
   through `crate::ui::update` exactly as `options_activate` does: the URL at the index
   publishes `Message::PlayUrlRemote(url)`, the row's own mouse message, so the keyboard
   route is exactly the click route; an index past the drawn rows (a stale one a
   shrunken list left behind) runs nothing. Delete re-dispatches
   `Message::DeleteBookmark(url)` for the highlighted URL through the same route, then
   clamps `bookmarks_selected` to the list's new last index, so the highlight lands on
   the row that shifted into the deleted row's place — standard list-delete behavior —
   and on the new last row when the deleted row was last.
7. Views: `view_bookmarks_overlay` in `src/ui/views/bookmarks.rs` takes a `selected: usize`
   parameter; each saved URL's play button draws with
   `views::options::options_row_style(index == selected, status)` — the OPTIONS menu's row
   highlight, already reused by `views/sort_menu.rs` — while the `Delete` button, the
   `No bookmarks` note, `Clear all`, `Close`, and the modal backdrop stay exactly as they
   are. `src/ui/screen/overlay.rs`'s bookmarks branch passes
   `player.bookmarks_selected`. No scroll reveal: the panel's `Scrollable` rows have no
   fixed height constant for `reveal_row`'s geometry, and no sibling panel navigation
   reveals; the wheel keeps scrolling the list.
8. Docs: `docs/usage.md`'s Bookmarks panel paragraph and the keyboard bindings section
   state the Up/Down/Enter/Delete route while the panel is open and that with the panel
   closed Delete keeps removing the showing list's selected row; `docs/invariants.md`
   records the guarantee in `## Stream bookmarks` beside the `## Options panel` row
   navigation pin, with the new tests listed under Pinned-by.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/shortcuts.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/handlers/bookmarks.rs`,
`src/ui/views/bookmarks.rs`, `src/ui/screen/overlay.rs`, `docs/usage.md`,
`docs/invariants.md`, `src/ui/tests/bookmarks_tests.rs` (updated for the view's new
parameter), a new `src/ui/tests/bookmarks_navigation_tests.rs` beside it (the
`sort_menu_navigation_tests.rs` shape), `src/ui/tests/subscriptions_tests.rs` (the new
`KeyMode` branch and captured-event allowance, beside the `SortMenuSelectionUp` pins),
and the mapper tests in `src/ui/tests/shortcuts_tests.rs` beside the Sort menu mapper's.

**Acceptance criteria.**

1. With the BOOKMARKS panel open over a non-empty saved list, Up and Down move the row
   highlight across the saved URL rows' play buttons, clamping at the first and last row;
   the highlighted row draws with the OPTIONS menu's row highlight; reopening the panel
   starts the highlight at the first row.
2. Enter on a highlighted row plays that URL exactly as clicking the row's play button
   does — the same Play URL route, the same Now Playing bar and marquee behavior — leaving
   the panel open, the selection and every other bookmark untouched.
3. Delete removes the highlighted bookmark exactly as its `Delete` button does: the row
   disappears, the shortened list persists through the shared save point, the panel stays
   open, and the highlight then names the row that shifted into the deleted row's place
   (or the new last row when the deleted row was last). Deleting down to the last entry
   leaves the panel open on that entry; deleting the final entry leaves the panel open on
   `No bookmarks` with Up/Down/Enter/Delete inert.
4. A highlight index left stale by a list that shrank while the panel was open — a remote
   `--delete-bookmark` or `--clear-bookmarks`, or the panel's own `Clear all` — highlights
   no row and runs nothing on Enter or Delete; Up and Down clamp back into the drawn rows.
5. While the panel is open, every key besides Up/Down/Enter/Delete routes exactly as it
   does while another transient panel is open today, and Escape still closes the panel
   without running a row; with the panel closed, plain Up/Down still nudge the volume and
   plain Delete still removes the showing songs list's selected row (regression pins).
6. The panel stays mouse-complete: clicking a row's play or `Delete` button, `Clear all`,
   `Close`, and the backdrop behave exactly as before, and playback, the Play URL panel,
   and every other panel are untouched by the navigation.
7. `docs/usage.md` and `docs/invariants.md` name the navigation; `make check` passes.

**Dedupe and scope.** Checked `## Planned` (the CLI export/import entry touches
`src/cli/`, `src/ipc/protocol/`, the save_list export/import handlers, and new dispatch
arms — no selection state, no KeyMode, no bookmarks code; the pending ADD TO LIST
navigation entry gives its own panel its own KeyMode, mapper, and messages — this entry
shares none of its files' changed regions: a self-contained mapper instead of a
`row_navigation_with` change, handlers in `handlers/bookmarks.rs` instead of
`handlers/window/panels.rs`), `PLANS-DONE.md` (grep: the navigation entries covered the
OPTIONS menu, the Sort panel, and the BROWSE context menu; no entry adds row navigation
or a `Delete` capture for the BOOKMARKS panel), and `docs/usage.md` (documents the
panel's buttons and Ctrl+D only). Out of scope: scroll reveal in the panel's scrollable,
type-ahead or multi-delete, any change to the rows' buttons, the Play URL route, or the
panel's open state and persistence, and new chords.

**Size.** Roughly 250-350 lines including tests: one state field, four messages, one
self-contained mapper, four small handlers, one `KeyMode` branch and allowance entry, one
view signature plus highlight style, two documentation surfaces, and about eight to ten
pinned tests. Every anchor is named above and the pattern is the Sort panel's own, so no
design question is left open for the implementer.

## Done
