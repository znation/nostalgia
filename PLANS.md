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

### Save list: save the flat All Songs and Recently Played lists too (planned 2026-12-11 by the plan role)

**Goal.** The `Save list` button, Ctrl+S, and the row context menu's `Save list` row all exist on
every browse level, and the panel saves the shared `Songs` buffer — which holds an album's,
playlist's, search's, genre's, year's, composer's, or saved list's songs. The flat **All Songs**
and **Recently Played** lists are drawn by the same button row but live in their own buffers, so
the panel silently does nothing there; the original Save list plan narrowed its "All Songs" goal
to that shared-buffer rule. Extend the save guard and submit path to those two flat song lists, so
a whole-library or recently-played list can be saved by name and reopened from Playlists like any
other saved list. The eight non-song levels (Artists, Albums, All Albums, Recently Added,
Playlists, Genres, Years, Composers) and any loading, failed, or empty song list stay no-ops. No
new message, setting, persistence, remote command, or panel layout: the existing panel and
`user_playlist=` format carry the wider payload.

**Approach.**

- `src/ui/handlers/save_list.rs`: replace `can_save_showing_list`'s
  `player.current_view == CurrentView::Songs` test with a private
  `fn saveable_songs(player: &WinampPlayer) -> Option<&BrowseList<Song>>` that returns
  `&player.songs` for `CurrentView::Songs`, `&player.all_songs` for `CurrentView::AllSongs`, and
  `&player.recently_played` for `CurrentView::RecentlyPlayed`, and `None` for every other view.
  Keep `can_save_showing_list` as the same guard over that list: `Some`, not loading, no error,
  non-empty. `save_list_submitted` gathers its ids from that helper (still in showing order)
  instead of `player.songs.items`. Update the module doc, `toggle_save_list`'s doc, and
  `can_save_showing_list`'s doc to name the three saveable views and the non-song no-op. Import
  `crate::library::Song` and `crate::ui::browse::BrowseList`.
- `src/ui/handlers/browse/context.rs`: `context_rows_for` already computes `rows_are_songs(view)`
  for the three song levels (Songs, All Songs, Recently Played); add `Save list` whenever that
  holds, while `Remove` and `Clear` stay gated on the shared `Songs` buffer (`songs_level`). The
  row order becomes `Open`, `File info`, [`Remove`, `Clear`,] `Save list`, `Sort`, `Reload`, so
  Songs keeps its current order. Update the function's doc comment: Save list follows the save
  guard on all three song levels, Remove/Clear remain Songs-only.
- `src/ui/views/browse.rs`: `view_save_list_button`'s doc currently says the handler is a no-op
  off the shared songs list; say it saves the shared Songs, All Songs, or Recently Played list and
  is a no-op on every other level or a loading, failed, or empty list.
- `src/ui/message.rs`: the `ToggleSaveList` and `SaveListSubmitted` doc comments name the shared
  songs list; extend them to the three saveable views. No variant, field, or routing change.
- Tests: `src/ui/tests/save_list_tests.rs` adds
  `the_save_list_panel_opens_on_the_flat_song_lists`, loading All Songs and Recently Played through
  `Message::AllSongsLoaded`/`Message::RecentlyPlayedLoaded`, setting the view, dispatching
  `Message::ToggleSaveList`, and asserting the panel opens with an empty box; it also adds
  `save_list_submitted_saves_the_flat_song_lists_ids`, doing the same then submitting a name and
  asserting the stored `song_ids` are that flat list's ids in order and that the panel closed
  signed out. Extend `toggle_save_list_is_a_noop_without_a_saveable_songs_list` (or add a sibling)
  to show a loading, failed, and empty `all_songs`/`recently_played` list and an Artists view open
  nothing. `src/ui/tests/browse_context_tests.rs` updates
  `context_rows_for_lists_each_levels_actions`' flat-song expected arrays to include
  `BrowseContextAction::SaveList` between `FileInfo` and `Sort`, and adds
  `a_save_list_row_opens_on_the_flat_song_lists`, which right-presses a loaded All Songs and
  Recently Played row and runs the row, asserting `ToggleSaveList` and an open panel.
  `src/ui/views/tests/browse_context.rs` updates the drawn-row counts for `AllSongs` and
  `RecentlyPlayed` from 4 to 5.
- `docs/usage.md`: in the context-menu paragraph, say `Save list` appears on all three song lists
  (`Songs`, `All Songs`, `Recently Played`) while `Remove` and `Clear` remain the shared `Songs`
  list's alone, and drop the claim that only Songs draws it. In the Save list paragraph, replace
  the stale no-op sentence that names an album's, server playlist's, search's,
  genre/year/composer's, and saved list's songs with the accurate rule: the shared `Songs` list
  and the flat All Songs and Recently Played lists save; the other eight levels and any loading,
  failed, or empty list open nothing. The Ctrl+S sentence already says "showing list" and needs no
  change.
- `docs/invariants.md`: in `## Saved playlists`, change the first bullet from the shared-buffer
  rule (and its "This covers All Songs and Recently Played" sentence) to the three saveable views
  and the non-song/loading/failed/empty no-ops, and say the saved ids are the shown list's ids in
  showing order. In `## Browse row context menu`, split the `Remove`/`Clear`/`Save list` sentence:
  `Remove` and `Clear` stay on shared Songs, `Save list` follows the save guard on the three song
  levels. Add the new tests to the relevant `Pinned by` lists: the two save-panel tests under
  `## Saved playlists` and the context-row test under `## Browse row context menu`.

**Files touched.** `src/ui/handlers/save_list.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/views/browse.rs`, `src/ui/message.rs`, `src/ui/tests/save_list_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the flat All Songs list loaded, the `Save list` button (or Ctrl+S, or the row context
  menu's `Save list` row) opens the naming panel with an empty box; typing a name and submitting
  it stores that flat list's song ids in showing order, closes the panel when signed out, and the
  next Playlists open lists the saved name. Opening that saved row shows the same songs in the
  same order, and Back returns to Playlists.
- The same holds for the flat Recently Played list loaded through `Message::RecentlyPlayedLoaded`,
  including the signed-out list of this run's played songs.
- The shared `Songs` view keeps its current behavior for every origin (album, server playlist,
  search, genre, year, composer, saved list): the panel opens and stores that list's ids.
- On Artists, Albums, All Albums, Recently Added, Playlists, Genres, Years, and Composers, and on
  a loading, failed, or empty Songs, All Songs, or Recently Played list, the button, Ctrl+S, and
  any context row open no panel, persist nothing, and disturb no fetch.
- The context menu draws `Save list` on Songs, All Songs, and Recently Played and on no other
  level; it still draws `Remove` and `Clear` only on Songs, and choosing any row dispatches the
  button's own message.
- `docs/usage.md` states the saveable levels and the context menu's rows, `docs/invariants.md`
  matches, and `make check` passes.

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
