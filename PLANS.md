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

### Remote control: search the library or catalog with `--search` and `--catalog-search` (planned 2026-12-11 by the plan role) — done 2026-12-11 by the feature role

**Goal.** The browse surface has two search routes — Enter in the `Search library` box and the
`Search catalog` button — but neither has a remote command, so a script cannot search, only drive
transport and panels. Add `--search <query>` and `--catalog-search <query>`, two payload commands
that submit the same query through the same handlers as those two controls: the player switches to
the Songs view, replaces the shared songs list with the matches, stores the trimmed query in the
search box, and marks the result list as a search (so Back returns to Artists). A blank or
control-character-bearing query is refused at both the client and the listener. Neither command
opens a panel, restores a shaded window, changes playback, or is saved.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::Search(String)` and `Command::CatalogSearch(String)` after
  `Command::PlayUrl` at the enum's end. `line()` returns `"search <query>"` and
  `"catalog-search <query>"`; `message()` returns `Message::SearchRemote` and
  `Message::CatalogSearchRemote` carrying the query. `parse_line` gets the same whole-remainder
  treatment `play-url` already has (two `strip_prefix` branches before the one-word grammar):
  trim the remainder, refuse an empty one with `search needs a query` or
  `catalog-search needs a query`, refuse an embedded control character with
  `search takes a query with no control characters` or the `catalog-search` equivalent, and keep a
  query's internal spaces and punctuation intact. Extend the enum, `line`, `message`, and
  `parse_line` doc comments to name both payload commands beside `play-url`.
- `src/ui/message.rs`: add `SearchRemote(String)` and `CatalogSearchRemote(String)` beside
  `PlayUrlRemote`, documented as remote submits of the search box and the `Search catalog` button.
  `src/ui/mod.rs` routes them to
  `handlers::browse::search::search_remote` and `catalog_search_remote`.
- `src/ui/handlers/browse/search.rs`: add
  `pub(in crate::ui) fn search_remote(player: &mut WinampPlayer, query: String) -> Task<Message>`
  and its `catalog_search_remote` sibling. Each stores the query in `player.search_query` and
  calls the existing `search_submitted` or `catalog_search_submitted`, so the fetch, view switch,
  trimmed query, active-search flag, and failure reports come from the same code the local
  controls use. Extend the module doc comment to name the remote submits beside the box and
  button handlers.
- `src/cli.rs`: map `--search` and `--catalog-search` through one `search_action(flag, args)`
  helper shaped like `play_url_action`: take the next argument, trim it, reject an empty or
  control-character-bearing value, reject a second argument with the usual
  `CliAction::ExtraArgument`, and otherwise return `CliAction::Remote(Command::Search(value))` or
  `Command::CatalogSearch(value)` by flag. Add one `CliAction::SearchArgument { flag, value }`
  variant for both flags, a `search_argument_text(flag, value)` two-line error naming the flag
  (`--search needs a query`, or
  `--search takes one non-blank query with no control characters, not {value:?}`), and print it
  from the new arm in `src/main.rs`. Add both flags to `HELP_TEXT` after the `--play-url` line.
- Tests: `src/ipc/tests.rs` adds `Command::Search("echo")` and
  `Command::CatalogSearch("catalog hit")` to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message`, adds
  `a_search_line_without_a_query_is_refused` (bare names, blank remainders, and an embedded tab,
  newline, DEL, and NUL, plus a spaced query round-tripping intact), adds `"ok search echo\n"`
  and `"ok catalog-search hit\n"` to `an_accepted_reply_is_not_a_refusal`, and adds
  `searchx`/`catalog-searchx` to `an_unknown_or_malformed_line_is_refused`. `src/cli.rs` adds both
  flags to `remote_flags_parse_to_their_commands`, adds
  `search_flags_take_one_non_blank_query` (trimmed round-trip, missing/blank/control values land in
  `SearchArgument`), adds `["--search", "moon", "extra"]` and the catalog twin to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, adds both spellings to
  `help_text_names_every_flag_and_variable`, and pins `search_argument_text`'s flag name and
  two-line shape. `src/ui/tests/search_tests.rs` adds
  `remote_search_submits_the_query_like_the_search_box` (seed browsed songs, dispatch
  `Command::Search(...).message()`, drive the fetch, and assert the Songs view, active search,
  trimmed query, and replaced rows) and
  `remote_catalog_search_submits_the_query_like_the_catalog_button` (the same over a signed-in
  stub transport returning a catalog-only song); a signed-out remote catalog search is covered by
  the existing `catalog_search_submitted_without_a_session_reports_the_sign_in_failure` path and
  needs no duplicate test. `src/repo_hygiene.rs` adds both flags to
  `the_readme_documents_the_cli_flags`'s list.
- `docs/usage.md` `## Remote control`: add both flags to the command list and to the paragraph
  describing payload rules; say `search` submits a query exactly like typing it in the `Search
  library` box and pressing Enter, while `catalog-search` does the same through the `Search catalog`
  button, including a signed-out catalog search's sign-in report; both replace the showing list
  with the matches, leave the typed query in the box, do not open a panel or restore a shaded
  window, and are not saved. A blank or control-character query is refused in the usual usage-error
  style, and a query with spaces must be one quoted argument. `README.md`'s Usage remote-flag list
  gets both flags beside `--play-url`.
- `docs/invariants.md` `## Command line`: after the `play-url` paragraph, record that `search` and
  `catalog-search` carry the whole trimmed remainder, refuse a blank or control-character query,
  parse back from their wire lines, and map to `Message::SearchRemote` and
  `Message::CatalogSearchRemote`, whose handlers submit through the local search and catalog
  handlers; add the two new UI test names to `Pinned by`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/browse/search.rs`,
`src/ui/tests/search_tests.rs`, `src/repo_hygiene.rs`, `docs/usage.md`, `docs/invariants.md`,
`README.md`.

**Acceptance criteria.**

- With a running player, `nostalgia --search "echo"` exits 0 and leaves the player on the Songs
  view showing the library matches for `echo`, with the search box holding `echo` and Back
  returning to Artists; the result is the same as typing `echo` in the box and pressing Enter.
  `--search "  echo  "` trims the padding and searches `echo`; a query with internal spaces or
  punctuation (`"far away?"`) is searched whole when quoted.
- `nostalgia --catalog-search "catalog hit"` exits 0 and replaces the songs list with the catalog
  matches exactly as the `Search catalog` button does; with no session it exits 0 while the songs
  placeholder shows the same sign-in failure report the button produces.
- `nostalgia --search` or `--catalog-search` with no value, a whitespace-only value, or a value
  containing a control character prints the two-line usage error naming the flag and exits 2
  without contacting the player; a second argument after a usable query is the usual
  extra-argument error and exits 2. The listener refuses `search`, `catalog-search`, and a query
  with an embedded control character with its own one-line reason, while `search echo` and
  `catalog-search catalog hit` round-trip and are echoed as `ok search echo` and
  `ok catalog-search catalog hit`.
- The commands change no playback, volume, balance, equalizer, panel visibility, shade state, or
  saved setting, and `docs/usage.md`, `--help`, and `README.md` name both flags; `make check`
  passes.

### Rename a saved equalizer preset from the equalizer's preset pick list (planned 2026-12-11 by the plan role)

**Goal.** A saved custom preset can be applied, saved over, and deleted, but not renamed: a
mistyped or obsolete name can only be fixed by saving its curve again under a new name (leaving
the old row) or deleting and re-saving it. Add a `Rename preset…` row to the equalizer's preset
pick list, directly after `Save preset…`, shown only while a saved custom is the preset the list
last applied. Choosing it opens the existing naming-panel chrome headed `RENAME PRESET` with the
box prefilled and selected with that preset's stored name. Submitting renames the saved preset
in place — same stored position, same preamp and band gains — and its pick-list row shows the new
name. Renaming is local: it changes `custom_eq_presets` and the persisted `eq_custom_preset=`
lines, never the applied curve, the `Custom` label, or `eq_preset=`. Built-ins cannot be renamed,
and the row is absent when no saved custom is applied.

**Approach.**

- `src/equalizer.rs`: add `PresetChoice::Rename` after `PresetChoice::Save` and
  `pub const RENAME_PRESET_LABEL: &str = "Rename preset…";` beside `SAVE_PRESET_LABEL`; its
  `Display` writes the label, and its doc says the row opens the rename naming panel. Extend
  `preset_choices_render_their_own_labels` with the new label.
- `src/ui/views/equalizer.rs`: change `preset_choices(customs: &[CustomPreset])` to
  `preset_choices(customs: &[CustomPreset], has_applied_custom: bool)`, pushing
  `PresetChoice::Rename` immediately after `PresetChoice::Save` only when
  `has_applied_custom`; the built-ins and customs keep their present order. Add
  `has_applied_custom: bool` to `view_equalizer` after `customs`, pass it to `preset_choices`,
  and extend both doc comments. `src/ui/screen/player_panels.rs` passes
  `player.applied_custom_preset.is_some()` at its `view_equalizer` call.
- `src/ui/player.rs`: add `pub(in crate::ui) applied_custom_preset: Option<String>` (the stored
  name of the saved custom the pick list last applied, or `None`; layout state, not persisted)
  and `pub(in crate::ui) rename_preset_target: Option<String>` (the stored name the RENAME
  PRESET panel is renaming, or `None` while the panel saves a new preset), both documented and
  initialized `None`. `close_transient_panels` clears `rename_preset_target`; it leaves
  `applied_custom_preset` alone, since that describes the applied curve rather than an open
  panel.
- `src/ui/handlers/mixer.rs`: in `eq_preset_selected`, `PresetChoice::BuiltIn` clears
  `applied_custom_preset`, `PresetChoice::Custom` sets it to the chosen preset's name before
  applying the curve, `PresetChoice::Rename` calls `handlers::save_preset::open_rename_preset`,
  and `PresetChoice::Save` keeps opening the Save preset panel. `apply_auto_preset` applies a
  built-in curve, so it also clears `applied_custom_preset`. Extend the function docs.
- `src/ui/handlers/save_preset.rs`: add
  `pub(in crate::ui) fn open_rename_preset(player) -> Task<Message>`: a no-op unless
  `applied_custom_preset` names a preset still in `custom_eq_presets` (a stale name clears the
  field and does nothing); on success it reuses `toggle_save_preset`'s open path — closing every
  other transient panel, restoring a shaded window, focusing/selecting `SAVE_PRESET_INPUT_ID` —
  then sets `rename_preset_target` and `save_preset_name` to the stored name and clears the note.
  Add `pub(in crate::ui) fn rename_preset_submitted(player) -> Task<Message>`: a no-op unless
  `save_preset_open` and `rename_preset_target` are both set; trim the box and apply the save
  flow's refusals (empty → `EMPTY_NAME_NOTE`, `:` → `COLON_NAME_NOTE`, `\n`/`\r` →
  `LINE_BREAK_NAME_NOTE`, a built-in's name → `BUILT_IN_NAME_NOTE`, each keeping the panel open
  and changing nothing); if the target no longer exists, close and clear the panel instead; if
  the new name case-insensitively matches a *different* saved custom, show
  `PRESET_TAKEN_NAME_NOTE` and change nothing; otherwise set the target entry's name in place,
  keeping its preamp, bands, and stored position, update `applied_custom_preset` when it named
  the target, close the panel, and clear the target. Return `Task::none()`: the shared persist
  sweep stores the renamed `custom_eq_presets`, and no Apple Music request is scheduled.
  `toggle_save_preset` sets `rename_preset_target = None` in both its open and close branches so
  the pick list's `Save preset…` row always opens SAVE PRESET, and
  `save_preset_submitted`/`delete_preset_submitted` no-op while a rename target is set.
  `delete_preset_submitted` also clears `applied_custom_preset` when it deletes that preset, so
  the Rename row disappears. Extend the module doc comment to name rename mode beside save and
  delete.
- `src/ui/message.rs`: add `RenamePresetSubmitted` beside `DeletePresetSubmitted`, documented
  as the RENAME PRESET panel's Enter/`Save` action, acting only while that panel is open and not
  persisted; route it in `src/ui/mod.rs` beside `DeletePresetSubmitted`.
- `src/ui/views/save_preset.rs`: add a second `NamingPanel` (`heading: "RENAME PRESET"`,
  `placeholder: "New name"`, `input_id: SAVE_PRESET_INPUT_ID`,
  `on_input: Message::SavePresetNameChanged`, `submit: Message::RenamePresetSubmitted`,
  `delete: None`, `close: Message::ToggleSavePreset`) and
  `pub fn view_rename_preset_overlay<'a>(base, name, note)` beside
  `view_save_preset_overlay`; add
  `pub const PRESET_TAKEN_NAME_NOTE: &str = "A preset has that name";` beside the other notes.
  Export the view and constant from `src/ui/views/mod.rs`.
- `src/ui/screen/overlay.rs`: in the `save_preset_open` branch, draw
  `view_rename_preset_overlay` when `player.rename_preset_target.is_some()`, else
  `view_save_preset_overlay`.
- Tests:
  - `src/ui/tests/rename_preset_tests.rs` (registered in `src/ui/tests/mod.rs`): add
    `the_rename_row_opens_the_prefilled_panel_for_an_applied_custom` (apply a saved custom,
    dispatch `Message::EqPresetSelected(PresetChoice::Rename)`, and assert the panel is open
    with the stored name in the box, the target set, no note, and any other panel closed) and
    `the_rename_row_is_a_noop_without_an_applied_custom`.
  - The same module adds
    `rename_preset_submitted_renames_in_place_keeping_curve_and_order` (two saved customs,
    rename one, and assert the new name, its unchanged preamp/bands, its stored position, the
    closed panel, the cleared target, and the updated `applied_custom_preset`),
    `rename_preset_submitted_accepts_the_same_name_in_new_casing` (one row with the new casing),
    `rename_preset_submitted_refuses_blank_colon_line_break_builtin_and_taken_names` (each note
    keeps the panel open and changes neither the list nor the target), and
    `closing_or_reopening_the_panel_drops_the_rename_mode` (closing clears the target; a later
    `PresetChoice::Save` opens SAVE PRESET with an empty box; a stale target closes the panel
    without changing the list).
  - `src/ui/tests/delete_preset_tests.rs`: extend the applied-custom deletion test to assert the
    deleted preset's name is no longer in `applied_custom_preset`, and add a case where deleting
    a different custom leaves the applied name alone.
  - `src/ui/views/tests/equalizer.rs`: update every `preset_choices`/`view_equalizer` call for
    the new argument; add
    `preset_choices_offer_rename_only_with_an_applied_custom` (false → Save then built-ins;
    true → Save, Rename, built-ins, customs), and update
    `preset_choices_list_save_then_the_builtins_then_the_saved_customs` and
    `preset_choices_without_customs_is_just_save_then_the_builtins` to pass `false` and keep
    asserting today's order.
  - `src/ui/views/tests/chrome.rs`: add a `rename_preset_element` helper and tests that the
    overlay draws `RENAME PRESET`, the `New name` placeholder, the stored note when present,
    and only `Save`/`Close` (no `Delete` or `Rename`); `Save` publishes
    `Message::RenamePresetSubmitted`, and `Close`/the backdrop publish `ToggleSavePreset`. Add
    `RENAME PRESET` to `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`.
- `docs/usage.md`: in the equalizer's Save preset paragraph, say the pick list also offers
  `Rename preset…` directly after `Save preset…` while a saved custom is applied; choosing it
  opens `RENAME PRESET` with the stored name in the box, and Enter/`Save` renames that saved
  preset in place, keeping its position and curve, refusing the same bad names plus a name
  another custom already uses (`A preset has that name`); renaming the applied preset keeps the
  playing curve and the `Custom` label and the new name survives relaunches.
- `docs/invariants.md` `## Save preset panel`: record the conditional Rename row, the
  `applied_custom_preset`/`rename_preset_target` state, the prefilled panel, the refusal set
  including the taken name, the in-place rename keeping the curve and stored order, the local
  persist path, and the cleared mode on close; extend `**Enforced by.**` and `**Pinned by.**`
  with the new symbols and test names.
- The visible change is one extra pick-list row and the existing naming-panel chrome: compare
  those against `winamp-screenshots/winamp-2.1-main-eq.gif` for palette, bevels, and layout; no
  new styling is introduced.

**Files touched.** `src/equalizer.rs`, `src/ui/views/equalizer.rs`,
`src/ui/screen/player_panels.rs`, `src/ui/player.rs`, `src/ui/handlers/mixer.rs`,
`src/ui/handlers/save_preset.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/views/save_preset.rs`, `src/ui/views/mod.rs`, `src/ui/screen/overlay.rs`,
`src/ui/tests/rename_preset_tests.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/delete_preset_tests.rs`, `src/ui/views/tests/equalizer.rs`,
`src/ui/views/tests/chrome.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a saved custom applied, the pick list draws `Save preset…`, `Rename preset…`, the
  built-ins, then the saved customs; with no saved custom applied (fresh launch or after a
  built-in pick) it draws no `Rename preset…` row, and dispatching `EqPresetSelected(Rename)`
  then changes nothing.
- Choosing `Rename preset…` closes every other transient panel and opens `RENAME PRESET` over
  the equalizer with the applied custom's exact stored name in the box, selected so typing
  replaces it, and only `Save` and `Close` buttons (no `Delete`); a shaded window is restored
  first, like the other panel openers.
- Typing a different name and pressing Enter or `Save` renames exactly that saved custom: the
  pick list's row shows the new name, no row carries the old name, the preset keeps its stored
  position and its preamp and band gains (applying it after the rename yields the same curve),
  and the settings file's `eq_custom_preset=` line carries the new name in the same order after
  the next persist with no line carrying the old name. The panel closes with no note; the
  playing curve, the `Custom` label, `eq_preset=`, AUTO, and every other saved preset are
  untouched, and no Apple Music request or browse fetch is scheduled.
- A blank name shows `Type a name`, a name containing `:` shows `Use it without a colon`, a name
  carrying a line break shows `Use one line`, a built-in's name (any case) shows `Already a
  preset`, and a name case-insensitively matching a different saved custom shows `A preset has
  that name`; each keeps the panel open and changes neither `custom_eq_presets` nor the target.
  Renaming a preset to its own name in different casing is accepted and stores the new casing
  without creating a second entry.
- Deleting the applied custom removes `Rename preset…` from the pick list; applying a built-in
  does the same; deleting any other custom leaves the applied name and the row alone. Closing
  `RENAME PRESET` or opening any other panel drops rename mode, so a later `Save preset…` opens
  `SAVE PRESET` with an empty box, and submitting with the panel closed or a target that has
  disappeared changes nothing.
- `docs/usage.md` and `docs/invariants.md` carry the new row, panel, and local-only rename rule,
  and `make check` passes.

### Rename a saved song list from the Playlists view's context menu (planned 2026-12-11 by the plan role)

**Goal.** A saved song list can be opened, sorted, reloaded, and deleted from the Playlists view,
but its name cannot be changed there: the only rename route is to save the showing songs again
under the new name, which leaves the old list behind, and the Save list panel saves ids, never
names. Add a `Rename list` row to the Playlists view's right-click context menu when the
right-pressed row is a saved song list's sentinel row, opening the existing naming-panel chrome
headed `RENAME LIST` with the box prefilled (and selected) with that list's stored name.
Submitting renames the local saved list in place — same stored position, same song ids — and
updates its showing Playlists row immediately. A library playlist row (an Apple Music playlist
whose id is not `SAVED_PLAYLIST_ROW_ID`) is not a saved list and must not offer the row.
Renaming is local: it sends nothing to Apple Music, so a playlist previously mirrored to the
library keeps its old name there.

**Approach.**

- `src/ui/message/context.rs`: add `RenameList` to `BrowseContextAction`, documented as renaming
the saved song list the menu was opened on; no payload.
- `src/ui/handlers/browse/context.rs`: `context_rows_for` already receives
  `saved_playlist_selected`; for `CurrentView::Playlists` with it true, insert
  `("Rename list", BrowseContextAction::RenameList)` before `Delete list`, so the row order is
  `Open, Rename list, Delete list, Sort, Reload`; every other view and the false case keep today's
  list. Map `RenameList` to `Message::RenameSelectedSavedList` in `browse_context_action`, and
  update the function's doc comment to name both saved-list rows and their guard.
- `src/ui/message.rs`: add `RenameSelectedSavedList` beside `DeleteSelectedSavedList` (the
  Playlists context menu's `Rename list` row: acts only on a selected saved-list sentinel row and
  opens the naming panel in rename mode), and `RenameListSubmitted` beside `SaveListSubmitted`
  (Enter or the panel's `Save` button, renaming the target in place). Route both in
  `src/ui/mod.rs` beside `DeleteSelectedSavedList` and `SaveListSubmitted`.
- `src/ui/player.rs`: add `pub(in crate::ui) rename_list_target: Option<String>` beside
  `save_list_open`, documented as the stored name of the saved list the naming panel is renaming,
  or `None` while it saves a new list; both modes share `save_list_open`, `save_list_name`, and
  `save_list_note`, so only one naming panel exists at a time. Initialize it `None` in the
  constructor, and clear it in `close_transient_panels` and in `toggle_save_list`'s close branch
  (its open branch leaves `None`, so the browse button always opens save mode).
  `transient_panel_open` needs no change: it reads `save_list_open`.
- `src/ui/views/save_list.rs`: add a second `NamingPanel` (`heading: "RENAME LIST"`,
  `placeholder: "New name"`, the same `SAVE_LIST_INPUT_ID`,
  `on_input: Message::SaveListNameChanged`, `submit: Message::RenameListSubmitted`,
  `delete: None`, `close: Message::ToggleSaveList`) and
  `pub fn view_rename_list_overlay<'a>(base, name, note)` beside `view_save_list_overlay`; add
  the duplicate-name note constant `SAVE_LIST_TAKEN_NAME_NOTE = "A list has that name"`. Export
  the view and constant from `src/ui/views/mod.rs`, and update the module docs that count the
  naming panels (`src/ui/views/mod.rs`, `src/ui/views/modal.rs`) for the fifth one.
- `src/ui/screen/overlay.rs`: in the `save_list_open` branch, draw the rename overlay when
  `player.rename_list_target.is_some()`, else the save overlay.
- `src/ui/handlers/save_list.rs`: add
  `pub(in crate::ui) fn rename_list_selected(player: &mut WinampPlayer) -> Task<Message>`: a no-op
  unless the Playlists view shows, a row is selected, that row's id is `SAVED_PLAYLIST_ROW_ID`,
  and `saved_playlist_index` finds its name; then `player.close_transient_panels()`, set
  `save_list_open = true`, `save_list_name = row.name.clone()`, `save_list_note = None`,
  `rename_list_target = Some(row.name.clone())`, and focus/select-all `SAVE_LIST_INPUT_ID`
  exactly as `toggle_save_list` does. Add
  `pub(in crate::ui) fn rename_list_submitted(player: &mut WinampPlayer) -> Task<Message>`: a
  no-op unless the panel is open with a `Some` target; trim the box and apply the save flow's
  refusals (empty → `SAVE_LIST_EMPTY_NAME_NOTE`, `:` → `SAVE_LIST_COLON_NAME_NOTE`, `\n`/`\r` →
  `SAVE_LIST_LINE_BREAK_NAME_NOTE`, each keeping the panel open and changing nothing); find the
  target by case-insensitive stored name (a stale target closes the panel and clears it, changing
  nothing); if the new name case-insensitively matches a *different* saved list, show
  `SAVE_LIST_TAKEN_NAME_NOTE` and change nothing; otherwise set the target entry's `name` in
  place, keeping its `song_ids` and position, update the showing Playlists row whose id is
  `SAVED_PLAYLIST_ROW_ID` and whose name matches the old target (leaving the library's rows
  alone), then close the panel and clear the target. Return `Task::none()`: the shared persist
  sweep stores the renamed `saved_playlists`, and no Apple Music request or fetch is scheduled.
  Extend the module doc comment to name rename mode beside save and delete.
- Tests:
  - `src/ui/tests/save_list_tests.rs`: add
    `rename_list_selected_prefills_the_panel_with_the_rows_name` (with `player_showing_playlists`,
    select the sentinel row, dispatch the message, and assert the panel is open with the stored
    name in the box, the target set, and no note; a library playlist row, no selection, or
    another view changes nothing) and
    `rename_list_submitted_renames_in_place_keeping_ids_and_order` (two saved lists plus one
    library playlist; rename one and assert its name, its unchanged ids, its stored position, the
    showing sentinel row's new name, the library row untouched, the panel closed, and the target
    cleared). Add
    `rename_list_submitted_changes_only_its_own_name_case`,
    `rename_list_submitted_refuses_blank_colon_line_break_and_taken_names`,
    `rename_list_submitted_is_a_noop_with_the_panel_closed_or_a_stale_target`, and
    `closing_or_reopening_the_naming_panel_drops_the_rename_mode` (closing the rename panel
    clears the target; a later browse-button save opens `SAVE LIST` with an empty box).
  - `src/ui/tests/browse_context_tests.rs`: extend
    `context_rows_for_offers_delete_list_only_for_a_selected_saved_playlist` to expect
    `Open, Rename list, Delete list, Sort, Reload` for a saved selection and no `Rename list`
    otherwise; add `a_rename_list_row_opens_the_prefilled_naming_panel_and_closes_the_menu`
    (through `run_context_action`, expecting `RenameSelectedSavedList`) and
    `a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection`.
  - `src/ui/views/tests/browse_context.rs`: expect
    `["Open", "Rename list", "Delete list", "Sort", "Reload"]` for a saved selection and
    assert `Rename list` is drawn once, while the unsaved case draws neither saved-list row.
  - `src/ui/tests/overlay_tests.rs`: add
    `the_root_view_draws_the_rename_panel_for_a_rename_target` (set `save_list_open` and a
    target; the texts contain `RENAME LIST` and not `SAVE LIST`).
- `docs/usage.md`: in the Playlists view paragraph, say a saved list's row also offers
  `Rename list` in its right-click menu, which opens a panel prefilled with its name and renames
  it in place; in the context-menu paragraph, add `Rename list` beside `Delete list` with the
  same saved-sentinel guard; in the Save list panel paragraph, describe the shared naming chrome
  and that a rename keeps the ids and position, sends nothing to Apple Music, and leaves a
  previously mirrored playlist's remote name alone.
- `docs/invariants.md`: in `## Saved playlists`, add a bullet for
  `rename_list_selected`/`rename_list_submitted` (guard, prefilled box, refusals including the
  taken name, in-place rename keeping ids and stored order, the showing row updated, no work
  scheduled, no Apple Music request, persisted by the shared sweep) and extend `**Enforced by.**`
  and `**Pinned by.**` with the new symbols and test names; in `## Browse row context menu`, record
  the new conditional row beside `Delete list` and its re-dispatched message, and add the new
  test names to `**Pinned by.**`.
- The visible change is one row in an existing modal plus the existing naming-panel chrome: compare
  the widened Playlists menu and the `RENAME LIST` panel against
  `winamp-screenshots/winamp-2.95-stack.png` for palette, bevels, and layout; no new styling is
  introduced.

**Files touched.** `src/ui/message/context.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/player.rs`, `src/ui/handlers/browse/context.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/views/save_list.rs`, `src/ui/views/mod.rs`, `src/ui/views/modal.rs`,
`src/ui/screen/overlay.rs`, `src/ui/tests/browse_context_tests.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/overlay_tests.rs`,
`src/ui/views/tests/browse_context.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- Right-pressing a saved-list row in the Playlists view opens the context menu with `Open`,
  `Rename list`, `Delete list`, `Sort`, `Reload`, and `Close`. Choosing `Rename list` closes the
  menu and opens a `RENAME LIST` panel whose box holds that list's exact stored name, selected so
  typing replaces it. Right-pressing a library playlist row, or any non-Playlists row, draws no
  `Rename list` row, and dispatching the message then changes nothing.
- Typing a new name and pressing Enter or `Save` renames exactly that saved list: the Playlists
  row shows the new name immediately, the list keeps its position among the saved lists and its
  song ids (opening it after the rename still shows the same songs), the settings file's
  `user_playlist=` line carries the new name in the same order after the next persist and no line
  carries the old name, and the panel closes with no note. No Apple Music request or browse fetch
  is scheduled, and playback, the showing songs, the current view, and every other saved list are
  untouched.
- A blank name shows `Type a name`, a name containing `:` shows `Use it without a colon`, a name
  carrying a line break shows `Use one line`, and a name case-insensitively matching a different
  saved list shows `A list has that name`; each keeps the panel open and changes neither
  `saved_playlists` nor the Playlists rows. Renaming a list to its own name in different casing is
  accepted and stores the new casing without creating a second entry.
- Dispatching `RenameSelectedSavedList` with no selection, a library row, another view, or a
  stale row is a no-op; submitting with the panel closed or a target whose list has disappeared
  changes nothing. Closing the rename panel, opening any other panel, or opening the Save list
  panel clears the rename mode, so a later save always draws `SAVE LIST` with an empty box.
- `docs/usage.md` and `docs/invariants.md` carry the new row, panel, and local-only rule, and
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
