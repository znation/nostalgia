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

### Remote control: toggle the Save list and Save preset naming panels with `--save-list` and `--save-preset` (planned 2026-12-11 by the plan role)

**Goal.** The browse row's `Save list` button (also Ctrl+S and the row context menu) and the
equalizer pick list's `Save preset…` row open the two naming panels, but no remote command opens
either. Add `--save-list` and `--save-preset`, two no-argument commands that map to the existing
`Message::ToggleSaveList` and `Message::ToggleSavePreset`, so a script opens and closes each panel
exactly as its local control does. Neither flag saves anything by itself — a name still has to be
typed in the panel — changes a setting, or is persisted. Opening keeps each panel's existing
guard: Save list opens only while the shared Songs view shows a loaded, failed-free, non-empty
list and does nothing otherwise, while Save preset always opens; both close every other transient
panel, start with an empty name box, and restore a shaded window first.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::SaveList` and `Command::SavePreset` after
  `Command::PlayUrl` at the end of the enum, a stable position away from the panel commands the
  in-flight jump and pending menu entries extend; `line()` returns `"save-list"` and
  `"save-preset"`, and `message()` returns the existing `Message::ToggleSaveList` and
  `Message::ToggleSavePreset`. `src/ui/mod.rs` already routes those to
  `handlers::save_list::toggle_save_list` and `handlers::save_preset::toggle_save_preset`, the
  latter also the handler the pick list's `Save preset…` row reaches through
  `Message::EqPresetSelected(PresetChoice::Save)`. `parse_line` gets one-word `"save-list"` and
  `"save-preset"` arms after `"forward-10"`, and the existing trailing extra-argument check
  refuses an argument after either. Update the enum, `line`, `message`, and `parse_line` doc
  comments to name both commands (the last one's no-argument list).
- No new message, handler, setting, or persistence change: the two existing handlers are the whole
  behavior. `toggle_save_list` closes a panel already open before checking
  `can_save_showing_list`, and `toggle_save_preset` has no guard; neither handler saves on open.
- `src/cli.rs`: map `--save-list` and `--save-preset` to those commands in `parse`, beside
  `--library`; add the line `  --save-list, --save-preset` to `HELP_TEXT` after
  `  --equalizer, --library`.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message` after `Command::PlayUrl`,
  adds `"save-list now"` and `"save-preset now"` to `an_unknown_or_malformed_line_is_refused`,
  and adds `"ok save-list\n"` and `"ok save-preset\n"` to `an_accepted_reply_is_not_a_refusal`.
  `src/cli.rs` adds both to `remote_flags_parse_to_their_commands` after `--library`, adds
  `["--save-list", "now"]` and `["--save-preset", "now"]` to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, and both to
  `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs` adds both to
  `the_readme_documents_the_cli_flags`'s flag list after `--library`.
  `src/ui/tests/save_list_tests.rs` adds `remote_save_list_toggles_like_ctrl_s`: over
  `player_showing_songs()` dispatch `Command::SaveList.message()` and assert `save_list_open` turns
  true with an empty `save_list_name`; dispatch it again and assert it turns false; then over
  `test_player()` (no saveable list) dispatch it and assert the panel stays closed. Use `update`,
  not `assert_message_schedules_no_work`, because opening returns focus and select-all tasks and
  a shaded open adds the shade restore. `src/ui/tests/save_preset_panel_tests.rs` adds
  `remote_save_preset_opens_and_closes_the_naming_panel`: over `test_player`, set
  `player.jump_time_visible = true`, dispatch `Command::SavePreset.message()` and assert
  `save_preset_open` turns true and `jump_time_visible` turns false (pinning the shared
  `close_transient_panels` path through the remote message), dispatch it again and assert it turns
  false.
- `docs/usage.md` `## Remote control`: add both to the command list after `--library` and to the
  no-argument paragraph's list, and say `save-list` toggles the naming panel exactly like the
  browse row's `Save list` button and Ctrl+S — opening only while the shared Songs view shows a
  loaded, failed-free, non-empty list and doing nothing otherwise — while `save-preset` toggles
  the preset naming panel exactly like the pick list's `Save preset…` row and always opens; both
  close any other transient panel, restore a shaded window first, take no value, refuse one in the
  existing usage-error style, and change no setting.
- `docs/invariants.md` `## Command line`: after the `equalizer`/`library` panel sentence, record
  that `save-list` and `save-preset` take no argument, parse back from their wire lines, and map
  to `Message::ToggleSaveList` and `Message::ToggleSavePreset`, so a remote toggle runs the local
  handler (including Save list's Songs-view guard and both panels' transient-panel close and
  shade restore); add `remote_save_list_toggles_like_ctrl_s` and
  `remote_save_preset_opens_and_closes_the_naming_panel` to `Pinned by`. `README.md`'s Usage
  remote-flag list gets both flags after `--library`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/save_preset_panel_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- With the shared Songs view showing a loaded, non-empty list, `nostalgia --save-list` exits 0 and
  opens the Save list naming panel with an empty name box, closing any other transient panel; a
  second `nostalgia --save-list` exits 0 and closes it. With no saveable Songs list showing, the
  command exits 0 and no panel opens. With the player shaded, either open restores the window
  first, exactly like Ctrl+S.
- `nostalgia --save-preset` exits 0 and opens the Save preset naming panel with an empty name box,
  closing any other transient panel, whether or not the equalizer section is shown; a second
  invocation closes it. With the player shaded, the open restores the window first, exactly like
  the pick list's `Save preset…` row. Neither command saves a list or preset, changes a setting,
  or is persisted.
- `--save-list` or `--save-preset` followed by another argument prints the usual two-line usage
  error and exits 2 without contacting the player; the wire lines `save-list now` and
  `save-preset now` are refused by the listener with the unexpected-argument error, while
  `save-list` and `save-preset` alone are accepted and echoed as `ok save-list` and
  `ok save-preset`.
- `docs/usage.md` lists both flags with their panels and controls, `--help` and `README.md` name
  both, and `make check` passes.

### Delete a saved song list from the Playlists view's context menu (planned 2026-12-11 by the plan role)

**Goal.** Every Playlists row that is a saved song list can be opened, sorted, and reloaded, but
it cannot be deleted from the view that lists it: the only removal is the Save list panel's
`Delete` button, which requires knowing the name and typing it. Add a `Delete list` row to the
Playlists view's right-click context menu when the right-pressed row is a saved song list's
sentinel row, so that row can be removed directly. A library playlist row (an Apple Music
playlist whose id is not `SAVED_PLAYLIST_ROW_ID`) is not a saved list and must not offer the row:
the library integration is read-only. Deleting a saved list removes exactly that local list and
its Playlists row, persists through the existing settings sweep, and sends nothing to Apple Music.

**Approach.**

- `src/ui/message/context.rs`: add `DeleteList` to `BrowseContextAction`, documented as removing
the saved song list the menu was opened on and publishing the new message; no payload.
- `src/ui/handlers/browse/context.rs`: change `context_rows_for` to
  `context_rows_for(view: &CurrentView, saved_playlist_selected: bool)`. Keep every existing row's
  position. For `CurrentView::Playlists` with `saved_playlist_selected`, insert
  `("Delete list", BrowseContextAction::DeleteList)` after `Open` and before `Sort`; every other
  view and the false case keep today's list. Map `DeleteList` to
  `Message::DeleteSelectedSavedList` in `browse_context_action`. Update the function's doc comment
  to state the guard: the row is drawn only when the showing level is Playlists and the selected
  row is a saved list's sentinel, so a library playlist row never draws a no-op.
- `src/ui/views/browse_context.rs`: give `view_browse_context_overlay` a third parameter
  `saved_playlist_selected: bool` and pass it through to `context_rows_for`; the row renders with
  the existing `labeled_button`, so the menu's geometry, heading, and styling do not change.
- `src/ui/screen/overlay.rs`: where it calls `view_browse_context_overlay`, compute the flag from
  `player.current_view == CurrentView::Playlists` and the selected row:
  `player.playlists.selected()` -> `player.playlists.items.get(index)` -> `row.id == SAVED_PLAYLIST_ROW_ID`.
  Import `SAVED_PLAYLIST_ROW_ID` as needed.
- `src/ui/message.rs`: add `DeleteSelectedSavedList` beside `DeleteListSubmitted`, documented as
  the Playlists context menu's `Delete list` row: it acts only on a selected saved-list sentinel
  row, removes that local saved list and its row, and is not persisted on its own. Route it in
  `src/ui/mod.rs` beside `Message::DeleteListSubmitted` to
  `handlers::save_list::delete_selected_saved_list`.
- `src/ui/handlers/save_list.rs`: add
  `pub(in crate::ui) fn delete_selected_saved_list(player: &mut WinampPlayer) -> Task<Message>`.
  It is a no-op unless `player.current_view == CurrentView::Playlists`, the selected row exists,
  that row's id is `SAVED_PLAYLIST_ROW_ID`, and `saved_playlist_index(player, &row.name)` finds the
  saved entry (a stale row changes nothing). Then remove the entry from
  `player.saved_playlists` and call `player.playlists.remove_selected_row()`, which drops the row,
  its cached title/label, and the selection together and keeps a sorted Playlists view's
  permutation consistent. Return `Task::none()`: no fetch, no Apple Music request, and no panel
  opens; the shared persist sweep sees the shortened `saved_playlists`. Import
  `SAVED_PLAYLIST_ROW_ID` and extend the module doc comment to name the view deletion beside the
  panel's `delete_list_submitted`.
- Tests:
  - `src/ui/tests/browse_context_tests.rs`: update the `context_rows_for` call sites for the new
    bool (existing assertions pass `false`). Add
    `context_rows_for_offers_delete_list_only_for_a_selected_saved_playlist`: Playlists with
    `true` yields `Open, Delete list, Sort, Reload`; Playlists with `false` and every other view
    with `true` keep their current lists. Add
    `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu`: load Playlists
    with one library playlist and one saved list through `Message::PlaylistsLoaded`, right-press
    the sentinel row, choose the action with `run_context_action` (expecting
    `DeleteSelectedSavedList`), and assert the saved list is gone, the Playlists rows are the
    library row alone, no row is selected, and the menu is closed. Add a companion no-op test
    for a right-pressed library playlist row and for no selection.
  - `src/ui/tests/save_list_tests.rs`: add
    `delete_selected_saved_list_removes_the_row_and_the_saved_entry` (two saved lists plus one
    library playlist; delete the selected sentinel by dispatching the message directly; the
    other saved list keeps its name/ids and its row order, the count drops by one) and
    `delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection`.
  - `src/ui/views/tests/browse_context.rs`: pass the new bool in `context_element`; keep the
    existing Playlists case at `false` and add a case with `true` whose labels are exactly the
    four rows plus `Close`, with `Delete list` drawn once.
- `docs/usage.md`: in the right-click context-menu paragraph, state that Playlists rows which are
  saved lists (the ones below the library's playlists) also offer `Delete list`, while library
  playlist rows do not; choosing it closes the menu and removes that saved list and its row, is
  not offered for a list that is not saved locally, and sends nothing to Apple Music. Mention the
  same removal in the Playlists view paragraph and point at the Save list panel's `Delete` button
  as the by-name route.
- `docs/invariants.md`: in `## Saved playlists`, record that the Playlists context menu removes a
  selected sentinel row's saved list and row in place, persists it, and leaves library playlists,
  playback, and the showing songs untouched; in `## Browse row context menu`, record the new
  conditional row, its message, and its guard, and add the new test names to both `**Pinned by.**`
  lists. Update the sentence that lists the actions each level offers.
- The visible change is one row in an existing modal: compare the widened Playlists menu against
  `winamp-screenshots/winamp-2.95-stack.png` for palette and bevels; the menu itself is
  Nostalgia's existing `panel_heading`/`labeled_button` modal and gets no new styling.

**Files touched.** `src/ui/message/context.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/handlers/save_list.rs`, `src/ui/views/browse_context.rs`,
`src/ui/screen/overlay.rs`, `src/ui/tests/browse_context_tests.rs`, `src/ui/tests/save_list_tests.rs`,
`src/ui/views/tests/browse_context.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- Right-pressing a saved-list row in the Playlists view opens the context menu with `Open`,
  `Delete list`, `Sort`, `Reload`, and `Close`. Choosing `Delete list` closes the menu, removes
  exactly that saved list from the settings snapshot, and removes its row from the showing
  Playlists list; the list footer's count drops by one, the remaining rows keep their order and
  names, and no row stays selected. Reopening or refetching Playlists after the next settings
  sweep does not bring the deleted row back.
- Right-pressing a library playlist row, or any non-Playlists browse row, draws no `Delete list`
  row. Dispatching `DeleteSelectedSavedList` with a library playlist selected, no selection, or
  another view showing changes neither `saved_playlists` nor the Playlists rows.
- Deleting a saved list leaves the showing songs, playback, the current view, the played history,
  the browse cache, and every other saved list untouched, and schedules no Apple Music request or
  browse fetch.
- The Save list panel's existing by-name `Delete` flow, the `user_playlist=` codec, and
  `SavedPlaylist`'s shape are unchanged; `docs/usage.md` and `docs/invariants.md` carry the new
  behavior, and `make check` passes.

### Remote control: toggle equalizer processing and AUTO with `--eq-processing` and `--eq-auto` (planned 2026-12-11 by the plan role)

**Goal.** `--equalizer` toggles only the docked equalizer section, so a script still cannot flip the
EQ's own on/off processing button or its AUTO button. Add `--eq-processing` and `--eq-auto`, two
no-argument commands that map to the existing `Message::ToggleEqualizer` and
`Message::ToggleEqAuto`, so a script turns the equalizer's filters on or off and arms or disarms
AUTO exactly as the panel's two buttons do. Both changes are saved through the existing settings
snapshot (`eq_enabled=` and `eq_auto=`); neither is a panel-visibility toggle, so neither touches
`eq_panel_visible`, the other transient panels, or the window's shade state.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::EqProcessing` and `Command::EqAuto` after
  `Command::PlayUrl` at the enum's end, keeping clear of the panel commands. `line()` returns
  `"eq-processing"` and `"eq-auto"`; `message()` returns `Message::ToggleEqualizer` and
  `Message::ToggleEqAuto`. `src/ui/mod.rs` already routes those messages to
  `handlers::mixer::toggle_equalizer` and `handlers::mixer::toggle_eq_auto`. Add one-word
  `"eq-processing"` and `"eq-auto"` arms to `parse_line`, and extend its trailing
  extra-argument check's coverage by listing both in the enum, `line`, `message`, and `parse_line`
  doc comments beside the other flag toggles.
- No new message, handler, setting, or persistence change: `toggle_equalizer` flips
  `AppState::eq_enabled` and forwards the resulting curve to the audio backend through
  `mutate_equalizer`; `toggle_eq_auto` flips only `AppState::eq_auto` and schedules no backend
  work. The existing settings codec already carries both flags.
- `src/cli.rs`: map `--eq-processing` and `--eq-auto` beside `--equalizer` in `parse`, and add both
  to `HELP_TEXT` after that flag's lines.
- Tests: `src/ipc/tests.rs` adds both to `every_command_parses_back_from_its_wire_line`, adds their
  message mappings to `each_command_maps_to_its_player_message`, adds `"eq-processing on"` and
  `"eq-auto on"` to `an_unknown_or_malformed_line_is_refused`, and adds `"ok eq-processing\n"`
  and `"ok eq-auto\n"` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs` adds both to
  `remote_flags_parse_to_their_commands`, both to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--eq-processing",
  "on"]` and `["--eq-auto", "on"]`), and both to `help_text_names_every_flag_and_variable`.
  `src/repo_hygiene.rs` adds both to `the_readme_documents_the_cli_flags`'s flag list. Add
  `remote_eq_commands_toggle_processing_and_auto` to `src/ui/tests/mixer_tests.rs`: on a fresh
  `test_player`, dispatch `Command::EqProcessing.message()` through `update`, assert
  `state.blocking_lock().eq_enabled` is true and `player.eq_panel_visible` is unchanged, dispatch
  it again and assert the flag is false; then dispatch `Command::EqAuto.message()`, assert
  `state.blocking_lock().eq_auto` is true, dispatch it again and assert it is false. Do not use
  `assert_message_schedules_no_work` for `Command::EqProcessing`, which forwards a curve to the
  backend, and do not assert it for `Command::EqAuto` either, since the test is checking the
  remote mapping rather than re-pinning the local no-work rule.
- `docs/usage.md` `## Remote control`: add both flags to the command list and describe
  `eq-processing` as the equalizer panel's ON button — flipping EQ processing, saving it as
  `eq_enabled=`, and leaving the equalizer section's visibility untouched (unlike `--equalizer`) —
  and `eq-auto` as the equalizer panel's AUTO button — flipping the genre-matched-preset flag,
  saving it as `eq_auto=`, and changing no gain, curve, preset, or panel visibility. Add both to
  the no-argument paragraph's list.
- `docs/invariants.md` `## Command line`: extend the flag-toggles sentence with `eq-processing` and
  `eq-auto`, recording that each takes no argument, parses back from its wire line, and maps to
  `Message::ToggleEqualizer` and `Message::ToggleEqAuto`, so a remote toggle runs the local
  handler and persists through the existing snapshot; add
  `remote_eq_commands_toggle_processing_and_auto` to `Pinned by`. `README.md`'s Usage remote-flag
  list gets both flags beside `--equalizer`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/repo_hygiene.rs`,
`src/ui/tests/mixer_tests.rs`, `docs/usage.md`, `docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- `nostalgia --eq-processing` exits 0 and flips the equalizer's on/off processing state exactly like
  the equalizer panel's ON button, including forwarding the curve to the audio backend and saving
  the new value through the existing settings snapshot; running it again flips it back. It leaves
  the equalizer section's shown/hidden state, the AUTO flag, the stored curve, and the preset alone.
- `nostalgia --eq-auto` exits 0 and flips the AUTO flag exactly like the equalizer panel's AUTO
  button, saving it through the existing snapshot and scheduling no backend work; running it again
  flips it back. It changes no curve, preset, or panel visibility.
- `--eq-processing` or `--eq-auto` followed by another argument prints the usual two-line usage
  error and exits 2 without contacting the player; the wire lines `eq-processing on` and
  `eq-auto on` are refused by the listener with the unexpected-argument error, while
  `eq-processing` and `eq-auto` alone are accepted and echoed as `ok eq-processing` and
  `ok eq-auto`.
- `docs/usage.md` lists both flags and their buttons, `--help` and `README.md` name both, and
  `make check` passes.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.
