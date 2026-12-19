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
