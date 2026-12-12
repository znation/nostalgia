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

### Add the right-clicked album's songs to a saved list with an `Add album to list` context row (planned 2026-12-12 by the plan role)

**Goal.** On the three album levels the context menu offers `Play album`, but there is no way to
append the album's songs to a saved list without opening the album and using the song list's
`Add all to list`. Add an `Add album to list` row directly after `Play album` on `Albums`, `All
Albums`, and `Recently Added`, drawn only while at least one saved list exists (the same gate the
song levels' `Add to list` and `Add all to list` use). Choosing it loads that row's album into the
`Songs` view exactly as `Play album`'s fetch does, but instead of starting row 0 it opens the `ADD
TO LIST` panel carrying every fetched song id in album order, with the name box empty and
focused. Submitting the name of a saved list appends those ids in that order (a duplicate id adds
another copy), closes the panel, and, when signed in and the list is mirrored, sends one bulk
Apple Music append; a signed-out player or an unmirrored list sends no request. It starts no
playback and changes no setting until the submit. With no selected row, a loading or failed album
list, an album with no songs, or a reply that lands after Back or another view, nothing opens and
nothing is appended; a failed album fetch shows the usual `Songs` failure. The row is absent while
no saved list exists.

**Approach.**

- `src/ui/message/context.rs`: add `BrowseContextAction::AddAlbumToList`, documented as the album
  levels' append row: it publishes `Message::AddAlbumToListSelected`, is drawn only while saved
  lists exist, and never plays.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, inside the existing
  `rows_are_albums` branch, push `Add album to list` directly after `Play album` when
  `saved_lists_exist`; extend the function's doc. Map `AddAlbumToList =>
  Message::AddAlbumToListSelected` in `browse_context_action`.
- `src/ui/message.rs`: add `AddAlbumToListSelected` beside `PlayAlbumSelected`, documented as the
  album fetch that ends in the `ADD TO LIST` panel instead of playback (three album levels, a
  selected row, a no-op elsewhere or with no selection); add `AlbumSongsToAddLoaded(Vec<Song>)`
  beside `AlbumPlaybackLoaded`, documented as the append fetch's reply that stores the album's
  songs and opens the panel for them, applied only while the Songs view shows and the songs list
  still holds the request's generation.
- `src/ui/handlers/browse/selection.rs`: replace `album_songs`'s `play_first: bool` with an
  `AlbumOutcome` enum (`Open`, `Play`, `AppendToList`) that picks `SongsLoaded`,
  `AlbumPlaybackLoaded`, or `AlbumSongsToAddLoaded`; `album_selected` passes `Open` and
  `play_selected_album` passes `Play`. Add `add_selected_album_to_list(player)` shaped like
  `play_selected_album` (the same three-view selection match) passing `AppendToList`, so it keeps
  `songs_origin`, switches to `Songs`, and clears the previous rows through the same
  `fetch_level_at_top` call.
- `src/ui/handlers/browse/fetch.rs`: add `album_songs_to_add_loaded(player, songs)`: write the
  songs cache level, `store_songs(&mut player.songs, songs)`, and when the list is non-empty call
  the existing `handlers::save_list::open_add_all_to_list(player)` (it captures every id in
  showing order, closes other panels, clears the box and note, and focuses the box). Extend the
  `browse_reply` match with `Message::AlbumSongsToAddLoaded(_)` requiring the songs list to still
  hold the request's generation (`player.songs.is_current(issued)`) and `player.current_view ==
  CurrentView::Songs`, the guard `AlbumPlaybackLoaded` uses, so a reply after Back or another view
  opens nothing.
- `src/ui/mod.rs`: dispatch `Message::AddAlbumToListSelected` to
  `handlers::browse::selection::add_selected_album_to_list(player)` and
  `Message::AlbumSongsToAddLoaded(songs)` to
  `handlers::browse::fetch::album_songs_to_add_loaded(player, songs)`.
- Tests. `src/ui/tests/browse_context_tests.rs`: in `context_rows_for_lists_each_levels_actions`,
  assert the three album levels draw `Add album to list` directly after `Play album` with saved
  lists and no such row without them. Add
  `an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs` (right-press an
  album row, run the action, assert the showing view is `Songs` and the list is loading; deliver
  `Message::AlbumSongsToAddLoaded` with three songs; assert the `Songs` list holds them in order,
  the panel is open with all three ids in order, the name box is empty, and no play started),
  `an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection`, and
  `an_album_append_reply_after_back_or_another_view_opens_no_panel`.
  `src/ui/tests/save_list_tests.rs`: add
  `an_album_append_panel_submits_every_album_id_in_order` (open the panel through the new reply
  with two album ids, type a saved list name that already holds one id, submit, and assert the
  list holds the earlier id then the two album ids in order, the panel closed, and, signed in and
  mirrored, one bulk request carrying both ids; signed out sends none).
  `src/ui/views/tests/browse_context.rs`: keep `context_menu_draws_the_heading_and_the_levels_rows`'
  no-saved-lists album shape `["Open", "Play album", "Sort", "Reload"]` and add the saved-lists
  shape `["Open", "Play album", "Add album to list", "Sort", "Reload"]`; pin in
  `add_to_list_draws_after_save_list_only_when_saved_lists_exist` that the album row appears only
  with saved lists and directly after `Play album`.
- Docs. `docs/usage.md`: the browse context-menu paragraph names `Add album to list` after `Play
  album` on the three album levels (selected row, at least one saved list, what it loads, the
  panel it opens, no playback), and the `ADD TO LIST` panel paragraph adds the album-row route to
  its opening sentence. `docs/invariants.md` `## Browse row context menu`: extend the `Play album`
  sentence with the append row, its saved-list gate, its `Message::AddAlbumToListSelected`
  mapping, the `AlbumSongsToAddLoaded` reply guard, the empty and failed behaviors, and that it
  starts no playback.

**Files touched.** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/message.rs`, `src/ui/handlers/browse/selection.rs`, `src/ui/handlers/browse/fetch.rs`,
`src/ui/mod.rs`, `src/ui/tests/browse_context_tests.rs`, `src/ui/tests/save_list_tests.rs`,
`src/ui/views/tests/browse_context.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `Albums` (under an artist), `All Albums`, or `Recently Added` showing, at least one saved
  list, and an album row selected, that row's context menu draws `Add album to list` directly
  after `Play album`; with no saved list it draws no such row. On `Artists`, `Songs`, or any other
  level no such row is drawn.
- Choosing `Add album to list` on a three-song album switches to the `Songs` view showing that
  album's songs and opens the `ADD TO LIST` panel with an empty, focused name box; no preview
  starts and the current track keeps playing. Typing an existing saved list's name and pressing
  Enter (or `Save`) appends the three song ids in album order, closes the panel, and leaves the
  album's songs showing; every other saved list is untouched. When signed in and that list is
  mirrored, the same submit sends one append request carrying all three ids; signed out or
  unmirrored it sends none, and a failed request leaves the local append in place.
- Enter on a blank name keeps the panel open with the same `Type a name` note the song-level
  append shows, and a name no saved list carries shows `No such playlist`; neither appends
  anything. `Close`, the backdrop, or Escape closes the panel with no append.
- Delivering the new action with no album row selected is a no-op. On an album whose fetch
  answers no songs, or whose fetch fails, the `Songs` view shows the empty or failed state and
  the `ADD TO LIST` panel never opens. A fetch reply that lands after Back or after another view
  replaced the `Songs` list is dropped: no panel opens, nothing is stored, and no id is appended.
- `docs/usage.md` and `docs/invariants.md` describe the row and the panel route; `make check`
  passes.

**Size.** One menu-action variant with its row and message mapping, one message variant plus one
reply variant, one enum parameter and one handler in the album fetch path, one loaded handler and
its reply guard, one view-test expectation change, and focused tests and docs — roughly a hundred
and eighty changed lines including tests.

### Delete the applied saved equalizer preset from its pick-list row (planned 2026-12-12 by the plan role)

**Goal.** When a saved custom equalizer curve is the one last applied, the pick list offers
`Save preset…` and `Rename preset…`, but its only delete route is to open the Save panel and
retype the preset's exact name before pressing `Delete`. Winamp's preset menu deletes the preset
it names. Add a `Delete preset…` row directly after `Rename preset…`, under the same "a saved
custom is applied" condition: choosing it opens a `DELETE PRESET` panel with that preset's stored
name already in the box and selected, so one press of `Delete` (or Enter) removes it — exactly the
removal the Save panel's `Delete` button and the remote `--delete-preset` already perform — and
`Close`, the backdrop, or Escape cancels with nothing removed. The row is absent while a built-in
or hand-tuned curve is applied. No other saved preset, the live curve, `eq_preset=`, AUTO,
playback, or any setting changes.

**Approach.**

- `src/equalizer.rs`: add a `Delete` unit variant to `PresetChoice` beside `Rename`, with
  `DELETE_PRESET_LABEL: &str = "Delete preset\u{2026}"` beside the two existing labels, a
  `Display` arm, and its line in `preset_choices_render_their_own_labels`.
- `src/ui/views/equalizer.rs`: `preset_choices` pushes `PresetChoice::Delete` immediately after
  `PresetChoice::Rename` when `has_applied_custom` (the caller already passes
  `player.applied_custom_preset.is_some()` from `views::player_panels`), so the order is `Save`,
  `Rename`, `Delete`, built-ins, customs. Update that function's doc comment and the panel
  comment.
- `src/ui/handlers/mixer.rs`: `eq_preset_selected` maps `PresetChoice::Delete` to the new
  `handlers::save_preset::open_delete_preset`.
- `src/ui/handlers/save_preset.rs`: add `open_delete_preset`, mirroring `open_rename_preset`: it
  requires `applied_custom_preset` to name a still-stored custom (a stale name is cleared and the
  call is a no-op), then opens the panel through `open_naming_panel(player, &target)` and sets
  `delete_preset_open`. `delete_preset_submitted` already validates and removes the typed name
  and closes the panel; clear `delete_preset_open` on its success. `toggle_save_preset` and
  `close_transient_panels` clear `delete_preset_open` like `rename_preset_target`, so Escape,
  `Close`, the backdrop, and opening another panel all leave the plain Save panel next time.
- `src/ui/player.rs`: add `delete_preset_open: bool` beside `rename_preset_target`, documented as
  layout-only and never persisted, initialized `false` in the constructor, and cleared in
  `close_transient_panels`.
- `src/ui/views/save_preset.rs`: add `DELETE_PRESET_HEADING: &str = "DELETE PRESET"` and
  `view_delete_preset_overlay(base, name, note)` built from `panel_column(DELETE_PRESET_HEADING)`,
  `chrome_text_input("Preset name", name, SAVE_PRESET_INPUT_ID,
  Message::SavePresetNameChanged, Message::DeletePresetSubmitted)`, the stored note when present,
  and `Delete` (`Message::DeletePresetSubmitted`) and `Close` (`Message::ToggleSavePreset`)
  buttons through `modal_overlay` with the backdrop also publishing `ToggleSavePreset`; export it
  from `src/ui/views/mod.rs`.
- `src/ui/screen/overlay.rs`: inside the `player.save_preset_open` branch, draw
  `view_delete_preset_overlay` when `delete_preset_open`, else the rename overlay when
  `rename_preset_target.is_some()`, else the save overlay.
- Tests. `src/ui/views/tests/equalizer.rs`: add
  `preset_choices_offer_delete_only_with_an_applied_custom` and keep the existing ordering tests
  asserting the new position. `src/ui/tests/delete_preset_tests.rs`:
  `the_delete_row_opens_the_prefilled_delete_panel_for_an_applied_custom`,
  `the_delete_row_is_a_noop_without_an_applied_custom_or_a_stale_name`,
  `confirming_the_delete_panel_removes_only_the_named_custom_and_closes`, and
  `closing_the_delete_panel_removes_nothing`. `src/ui/views/tests/chrome.rs`: the delete overlay
  shows the prefilled name, `Delete` publishes one `DeletePresetSubmitted`, and `Close` and the
  backdrop each publish `ToggleSavePreset`.
- Docs. `docs/usage.md`'s equalizer preset paragraph gains the `Delete preset…` row, its
  prefilled box, and its cancel rules. `docs/invariants.md` `## Save preset panel` gains a
  `PresetChoice::Delete` bullet, names `open_delete_preset`, `delete_preset_open`, and
  `view_delete_preset_overlay` in **Enforced by**, and adds the new tests to **Pinned by**.

**Dedupe and scope.** The Save panel's `Delete` (`delete_preset_submitted`, landed 2026-10-29)
and the remote `--delete-preset` (`delete_preset_by_name`, landed 2026-12-11) are different
routes to the same removal; this adds the pick-list route only and reuses `delete_preset_submitted`
and `remove_custom_preset` unchanged. No `PLANS.md` `## Planned` entry (including the queued
`--add-all-to-list` plan), no `PLANS-DONE.md` entry, and no open bug covers a pick-list delete
row: `grep` for `Delete preset` in `src` finds only the Save panel's button, the remote command,
and their tests. It shares no file with the queued add-all-to-list plan except the different
`docs/usage.md` and `docs/invariants.md` sections, and touches no `ipc`, `cli`, or `apple_music`
module.

**Acceptance criteria.**

- With a saved custom `Morning Drive` applied from the pick list, reopening the pick list offers
  `Save preset…`, `Rename preset…`, `Delete preset…`, then the built-ins and `Morning Drive` last;
  applying a built-in preset (or letting AUTO apply one) removes both the rename and delete rows.
- Choosing `Delete preset…` draws `DELETE PRESET` with `Morning Drive` already in the name box and
  selected; the stored curve, the `Custom` label, `eq_preset=`, AUTO, every other saved preset,
  and playback are unchanged while the panel is open.
- Pressing `Delete` or Enter there removes only `Morning Drive` from the saved customs and closes
  the panel; the pick list then lacks its row as well as `Rename preset…` and `Delete preset…`,
  the applied curve and `Custom` label stay, and the next settings save writes an
  `eq_custom_preset=` list without that entry.
- Typing another saved custom's name in the same box and pressing `Delete` removes that one
  instead; a blank, colon-bearing, line-break, built-in, or unknown name keeps the panel open with
  the existing inline note and removes nothing.
- `Close`, a backdrop press, or Escape closes the panel and removes no preset; reopening `Save
  preset…` shows the plain SAVE PRESET panel with an empty box, and `make check` passes.

**Size.** One enum variant with its label and `Display` arm, two handler functions with one state
flag, one overlay view, one dispatch line, four focused handler tests, one view test, and the doc
updates — roughly a hundred and fifty changed lines including tests.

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
