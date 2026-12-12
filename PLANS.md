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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

_None yet._

### List the saved playlists in the `ADD TO LIST` panel and fill the box from one (planned 2026-12-12 by the plan role)

**Goal.** The `ADD TO LIST` panel draws only an empty `Playlist name` box, so a user must remember
an exact saved-list name and a typo surfaces only after `Save` as `No such playlist`. Draw every
saved list's name beneath the box as a pick list in stored order; clicking one fills the box with
that list's full stored name (clearing any earlier refusal note through the existing name-change
handler), leaving `Save`/Enter to append exactly as typing does. No new submit path and no change
to what an append does.

**Approach.**

- `src/ui/views/modal.rs`: add `pub(super) fn view_naming_panel_with<'a>(panel, base, name,
  note, extra: Option<Element<'a, Message>>)` holding the current `view_naming_panel` body and
  pushing `extra` after the note line and before the button row. Keep `view_naming_panel` as a
  thin wrapper calling it with `None`, so the six other naming panels and their call sites stay
  untouched.
- `src/ui/views/add_to_list.rs`: give `view_add_to_list_overlay` a `saved_lists: &'a
  [SavedPlaylist]` parameter and pass it to `view_naming_panel_with` as the extra content. When
  the slice is non-empty, build a `Saved lists` label in `theme::text()` over a `Column` of chrome
  buttons, one per saved list in stored order: `Button::new(Text::new(label).size(PANEL_TEXT_SIZE))`,
  `width(Length::Fill)`, `.style(|_theme, status| style::chrome_button_style(status))`, publishing
  `Message::AddToListNameChanged(list.name.clone())` with the full name. Put the rows in a
  `Scrollable` with `width(Length::Fill)`, a fixed `height(Length::Fixed(ADD_TO_LIST_PICK_HEIGHT))`
  and `style::playlist_scrollable_style()`, the same bounded shape the BOOKMARKS panel uses, so a
  long saved-list set cannot push `Save`/`Close` off the panel. Draw nothing extra for an empty
  slice. Add `ADD_TO_LIST_PICK_HEIGHT` and a `saved_list_pick_label(name) -> String` that clips a
  name longer than 28 characters to 27 plus `…` (the `bookmarks::bookmark_label` rule) so a long
  name cannot widen the panel while the click still carries the full stored name.
- `src/ui/screen/overlay.rs`: pass `&player.saved_playlists` when it draws the panel.
- `src/ui/views/tests/chrome.rs`: the fixture and the direct call in
  `add_to_list_overlay_without_a_note_draws_no_note` gain the new argument (empty slice where the
  test does not care). Add `add_to_list_overlay_lists_saved_lists_and_a_pick_fills_the_box` (two
  saved lists, the label and both names drawn in stored order, clicking the second publishes
  exactly `Message::AddToListNameChanged` with that name), and
  `add_to_list_overlay_draws_no_pick_list_without_saved_lists` (no `Saved lists` label). Add
  `a_long_saved_list_name_draws_clipped_and_a_pick_fills_the_full_name` (the clipped label is
  drawn, the full name is not, and a click carries the full name). Leave the existing
  heading/`Save`/`Close` test in place, updated only for the new argument.
- Docs: `docs/usage.md`'s `ADD TO LIST` paragraph says the panel lists every saved list beneath the
  box in stored order, that a click fills the box with its full name without appending, that long
  names draw clipped, and that a long list scrolls while `Save` and `Close` stay put.
  `docs/invariants.md` `## Saved playlists` gains a bullet for the pick list and its pinned test
  names.

**Files touched.** `src/ui/views/add_to_list.rs`, `src/ui/views/modal.rs`,
`src/ui/screen/overlay.rs`, `src/ui/views/tests/chrome.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With saved lists `Commute`, `Mid`, and `Evening` in that stored order and the `ADD TO LIST` panel
  open for a captured song, the panel draws the `Saved lists` label and those three names in that
  order beneath the box; clicking `Mid` puts `Mid` in the box, clears any inline note, keeps the
  panel open, and appends nothing. Pressing `Save` then appends the captured ids to `Mid` only.
- A saved list whose name is longer than 28 characters draws clipped with a trailing `…`; clicking
  its row fills the box with the full stored name, and `Save` then appends to that list.
- With no saved list stored, the panel draws no `Saved lists` label or rows and otherwise behaves
  as before (the box, note, `Save`, and `Close`).
- The pick rows stay in a fixed-height scroller: a long saved-list set scrolls there while the
  `Save` and `Close` row stays drawn below it.
- Typing a name still replaces the picked one and submits as before; the pick list reflects the
  current saved lists each time the panel draws.
- `make check` passes.

**Dedupe and scope.** Checked `PLANS.md` `## Planned` (the flat-list Retry entry), the pending
`--add-album-to-list` plan branch, a grep of `PLANS-DONE.md` for "pick list" and "ADD TO LIST"
(the equalizer preset pick-list rename/delete rows and the add-to-list/add-all/add-album append
routes, none of which lists saved names inside the panel), and `BUGS.md`: none covers a saved-list
pick list in `ADD TO LIST`. This plan changes only the panel view, the shared naming-panel wrapper,
and the overlay call; it adds no CLI, IPC, message-arm, handler, or append-policy change, so it
runs alongside the Retry and add-album work.

**Size.** One shared view wrapper, one panel builder with a label and clipped-name helper, one
overlay argument, focused view tests, and the two doc updates — roughly a hundred and fifty
changed lines including tests.

### Add the current track to a saved list from the OPTIONS menu's `Add to list` row (planned 2026-12-12 by the plan role)

**Goal.** The OPTIONS menu already offers an action on the current track — `File info` opens its
panel even when no browse row is selected — but the only way to append a song to a saved list is
the browse rows' `Add to list`, which needs a song row selected in the showing `Songs`,
`All Songs`, or `Recently Played` list. Add an `Add to list` row to the OPTIONS menu directly
after `File info` that closes the menu and opens the existing `ADD TO LIST` panel carrying the
current track's id (`AppState::current_track`, so a playing, paused, or stopped-and-restored
track all work), so `Save` appends that one id exactly as the context row does. It captures the
current track even when a different browse row is selected, closes every other transient panel,
and focuses the empty name box; with no current track, a synthetic `url:` stream track, or no
saved list it closes the menu and opens nothing. Playback, the browse view, its rows and
selection, and every other saved list are unchanged.

**Approach.**

- `src/ui/message/options.rs`: add `OptionsChoice::AddToList` (the menu's action, documented as
  opening the `ADD TO LIST` panel for the current track) and `OptionsRow::AddToList` directly
  after `FileInfo`; grow `OptionsRow::ALL` from 27 to 28 entries and map the new row to
  `Message::OptionsChoice(OptionsChoice::AddToList)`. Update the expected message list in
  `src/ui/message/options/tests.rs` with the new choice after `FileInfo`.
- `src/ui/handlers/window/main_window.rs`: in `options_choice`, add
  `OptionsChoice::AddToList => super::super::save_list::open_current_track_add_to_list(player)`.
  `options_choice` already clears `options_visible` before dispatching, so a no-op row still
  closes the menu like `File info` does.
- `src/ui/handlers/save_list/append.rs`: extract the existing opener body into a private
  `open_add_to_list_for(player, song_ids) -> Task<Message>` — close the transient panels, set
  `add_to_list_open`, store the ids, clear the name and note, and return the focus/select batch —
  and have `open_add_to_list` resolve its selected row and call it. Add
  `pub(in crate::ui) fn open_current_track_add_to_list(player)`: return `Task::none()` when
  `player.saved_playlists` is empty, or when the state lock's `current_track` is `None` or starts
  with `"url:"`; otherwise call the helper with `vec![id]`. The context menu's
  `open_add_to_list` keeps its selected-row-only contract.
- `src/ui/views/options.rs`: `options_row_label` returns `"Add to list"` for the new row, and the
  overlay's doc comment names the row beside `File info`. The existing
  `options_overlay_fits_every_row_in_the_main_window` and
  `options_panel_fits_the_window_with_the_equalizer_shown_or_hidden` tests cover the grown menu.
- Tests. `src/ui/tests/add_to_list_tests.rs`: `options_add_to_list_opens_the_panel_for_the_current_track`
  seeds a saved list and a current track, selects a different song row, opens the options menu,
  dispatches `Message::OptionsChoice(OptionsChoice::AddToList)`, and asserts the panel is open
  with exactly the current track's id, the menu and any other transient panel are closed, the
  name is empty, the note is cleared, and the focus/select task is scheduled; then repeat through
  `Message::OptionsActivate` with `options_selected` at the row's index, so the keyboard route is
  the same. `options_add_to_list_is_a_noop_without_a_current_track_a_url_track_or_a_saved_list`
  covers the three refusals: each closes the menu, schedules no task, and opens no panel.
  `src/ui/views/tests/options.rs`: add `"Add to list"` to
  `options_overlay_draws_each_row_with_its_state` and to
  `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`, asserting the row
  publishes `Message::OptionsChoice(OptionsChoice::AddToList)`.
- Docs. `docs/usage.md`'s OPTIONS paragraph inserts `Add to list` after `File info` and says it
  opens the `ADD TO LIST` panel carrying the current track (not the browse selection), closing
  the menu and drawing nothing when no track is current, the current track is a stream URL, or
  no saved list exists; the panel's own paragraph gains the OPTIONS route. `docs/invariants.md`
  `## Options panel` adds the row's guarantee, its `OptionsChoice::AddToList` mapping, its
  `open_current_track_add_to_list` gate, and the new test names to Enforced by/Pinned by, and its
  History notes the added row.

**Files touched.** `src/ui/message/options.rs`, `src/ui/message/options/tests.rs`,
`src/ui/handlers/window/main_window.rs`, `src/ui/handlers/save_list/append.rs`,
`src/ui/views/options.rs`, `src/ui/views/tests/options.rs`,
`src/ui/tests/add_to_list_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a current track `song-1`, a saved list `Commute` holding `song-a`, and a different song
  row selected in the showing `Songs` list, opening OPTIONS and choosing `Add to list` closes the
  menu and opens the `ADD TO LIST` panel with an empty, focused name box holding `song-1`. Typing
  `Commute` and pressing `Save` appends exactly `song-1` (so the list reads `song-a, song-1`),
  closes the panel, and leaves the browse selection, view, rows, playback, and every other saved
  list unchanged. When `song-1` is already in `Commute`, another copy appends at the end.
- The row does the same when reached by the keyboard: Down to `Add to list`, then Enter.
- With no current track, with no saved list, or when the current track is a `url:` stream, the
  row closes the OPTIONS menu, opens no panel, and schedules no work.
- The menu draws `Add to list` directly after `File info` and before `About Nostalgia`, and every
  row through `Close` still fits the 1024×768 window with the equalizer shown or hidden.
- `docs/usage.md` and `docs/invariants.md` describe the new row and its no-ops; `make check`
  passes.

**Dedupe and scope.** Checked `PLANS.md` `## Planned` (the `--add-album-to-list` entry and the
pending saved-list pick-list branch), the `Add to list`, `Add all to list`, and `--add-to-list`
entries in `PLANS-DONE.md`, and a grep of both archives and `BUGS.md` for "current track" and
"Add to list": none covers adding the current track from the OPTIONS menu. This plan touches no
`views/add_to_list.rs`, `views/modal.rs`, overlay, CLI, IPC, or append-policy file, so it runs
alongside the pick-list and remote-album work; it only adds a menu row, reuses the panel opener,
and reuses the existing `add_to_list_submitted` append.

**Size.** One options choice and row with its message mapping, one `options_choice` arm, one small
opener refactor plus its current-track handler, focused view and UI tests, and the doc updates —
roughly a hundred and fifty changed lines including tests.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
