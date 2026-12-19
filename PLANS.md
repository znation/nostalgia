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

## Done
