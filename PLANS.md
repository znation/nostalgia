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

### Reorder the selected browse row from its context menu (planned 2026-12-11 by the plan role)

**Goal.** The browse context menu can Open a row, queue it, remove it, save it, and sort or reload
the list, but the four row moves already reachable from Alt+Up, Alt+Down, Alt+Shift+Up,
Alt+Shift+Down, and the remote `move-row-*` commands have no menu row. Add `Move row up`, `Move
row down`, `Move row to top`, and `Move row to bottom` for the selected row, publishing the
existing `Message::MoveSelectedRow*` values so a menu press behaves exactly like the chord and the
remote command. No new message, handler, setting, or persisted state is added.

**Approach.**

- `src/ui/handlers/browse/context.rs`: add `RowMoveActions { can_move_up, can_move_down,
  can_move_to_top, can_move_to_bottom }` and a pure `row_move_actions(player: &WinampPlayer) ->
  Option<RowMoveActions>`. It returns `None` when the showing list is loading or failed or has no
  selected row; otherwise it reads that list's selected index and row count and sets `can_move_up
  = index > 0`, `can_move_down = index + 1 < len`, `can_move_to_top = index > 1`, and
  `can_move_to_bottom = index + 2 < len` — a to-edge row is omitted when it would travel only the
  same one place `Move row up`/`Move row down` already covers. Implement the read through a
  `row_move_actions_for<T>(list: &BrowseList<T>)` helper beside `showing_list`'s view-to-list
  match, so no list is cloned. Change `context_rows_for` to take `row_move:
  Option<RowMoveActions>` and push the true rows between `Add to list` and `Sort`: `Move row up`,
  `Move row down`, `Move row to top`, `Move row to bottom`. Map them in `browse_context_action` to
  `Message::MoveSelectedRowUp`, `Message::MoveSelectedRowDown`,
  `Message::MoveSelectedRowToTop`, and `Message::MoveSelectedRowToBottom`.
- `src/ui/message/context.rs`: add `BrowseContextAction::MoveRowUp`, `MoveRowDown`, `MoveRowToTop`,
  and `MoveRowToBottom`, each documented as publishing its existing message. Extend the enum's
  doc comment to name the row moves.
- `src/ui/views/browse_context.rs`: take the new `row_move` argument, pass it to
  `context_rows_for`, and update the function doc to name the four rows.
- `src/ui/screen/overlay.rs`: when the browse context menu is open, pass
  `context::row_move_actions(player)` unless `selected_saved_list` names a saved-list sentinel; a
  sentinel row keeps only its persistent `Move list up`/`Move list down` rows, so the two order
  vocabularies never appear together. Pass the result through
  `views::view_browse_context_overlay`.
- Tests. `src/ui/tests/browse_context_tests.rs`: extend
  `context_rows_for_lists_each_levels_actions` for the four rows and add
  `row_move_rows_follow_the_selection_and_edges`: on a five-row list the middle row offers all
  four, the first row offers only down and to bottom, the second row offers up, down, and to
  bottom, the last row offers only up and to top; no selection, a loading list, and a failed list
  offer none; a saved-list sentinel passes `None` and draws none. Add
  `choosing_a_move_row_moves_the_selected_row_like_the_chord`: select a row, dispatch each new
  `BrowseContextAction` through the menu, and assert the row order, selection, and epoch match the
  corresponding `Message::MoveSelectedRow*`, with the view, search, other lists, current track, and
  settings unchanged. `src/ui/views/tests/browse_context.rs`: update the expected label lists for
  every level and add a layout test that lays the menu out at 1024×768 and asserts every action
  label through `Close` draws with nonzero height inside the window.
- Docs. `docs/usage.md`'s context-menu paragraph gains the four rows: one-place or
  to-edge moves of the selected row, each drawn only when it would change the order, behaving
  exactly like the Alt chords; a saved list's row keeps its `Move list up`/`Move list down` rows
  and draws none of them. `docs/invariants.md` `## Browse row context menu` records the rows, the
  new action variants, `RowMoveActions`/`row_move_actions`, the saved-list suppression, and the new
  test names under **Pinned by**; `## Browse row order`'s **Enforced by** names the context-menu
  route beside the four messages.

**Files touched.** `src/ui/handlers/browse/context.rs`, `src/ui/message/context.rs`,
`src/ui/views/browse_context.rs`, `src/ui/screen/overlay.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- Right-clicking a row (or Shift+F10 with a row selected) draws `Move row up`, `Move row down`,
  `Move row to top`, and `Move row to bottom` between `Add to list` and `Sort` only when the
  matching move would change the row order, and choosing one moves the selected row exactly like
  its Alt chord: one-shot, local to the showing list, row still selected and revealed, epoch
  bumped, with the view, search, other lists, playback, and settings unchanged.
- On a five-row list, the first row offers down and to bottom but not up or to top, the second row
  offers up, down, and to bottom but not to top, the middle row offers all four, and the last row
  offers up and to top but not down or to bottom; a no-selection, loading, or failed list offers
  none.
- A saved-list sentinel row on the Playlists level still draws only `Rename list`, `Move list up`,
  `Move list down`, and `Delete list` for its list actions; a library playlist row and every other
  level draw the generic row moves where applicable.
- `docs/usage.md` describes the rows, the `## Browse row context menu` and `## Browse row order`
  invariants name the route and tests that exist, every menu label fits the 1024×768 window, and
  `make check` passes.

### Remote control: toggle the Bookmarks panel with `--bookmarks` (planned 2026-12-11 by the plan role)

**Goal.** The stream bookmarks' BOOKMARKS panel, opened by the OPTIONS menu's `Bookmarks...` row,
is the only transient panel with no remote toggle: the jump-time, jump-file, about, save-list,
save-preset, file-info, and preferences panels each have a no-argument command, and Play URL
opens only through `--play-url <url>`, which also plays the URL. Add `--bookmarks`, a no-argument
command that maps to the existing `Message::ToggleBookmarks`, so a script opens and closes the
panel exactly as the OPTIONS row does: opening closes every other transient panel, restores a
shaded window first, and changes no setting; a second command closes it. No new message, handler,
setting, or persisted state is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::Bookmarks` beside `Command::About` in the enum, documented
  as toggling the BOOKMARKS panel like the OPTIONS `Bookmarks...` row. `Command::line()` returns
  `"bookmarks"` and `Command::message()` returns `Message::ToggleBookmarks`. `parse_line` gets a
  one-word `"bookmarks"` arm taking no value, so the existing trailing extra-argument check
  refuses `bookmarks now`. Extend the module, enum, `line`, `message`, and `parse_line` doc
  comments' lists of transient-panel commands to name bookmarks.
- `src/cli.rs`: map `--bookmarks` to `Command::Bookmarks` in `parse`, beside `--about`, and add
  it to `HELP_TEXT` beside `--about`.
- Tests. `src/ipc/tests.rs`: add `Command::Bookmarks` to
  `every_command_parses_back_from_its_wire_line`, add its `Message::ToggleBookmarks` mapping to
  `each_command_maps_to_its_player_message`, add `"bookmarks now"` to
  `an_unknown_or_malformed_line_is_refused`, and add `"ok bookmarks\n"` to
  `an_accepted_reply_is_not_a_refusal`. `src/cli.rs`: add `--bookmarks` to
  `remote_flags_parse_to_their_commands`, to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized` (say `["--bookmarks",
  "now"]`), and to `help_text_names_every_flag_and_variable`. `src/repo_hygiene.rs`: add
  `--bookmarks` to `the_readme_documents_the_cli_flags`'s flag list. `src/ui/tests/bookmarks_tests.rs`:
  import `crate::ipc::Command` and add
  `remote_bookmarks_command_toggles_the_panel_like_the_options_row`: start from
  `player_with_window_id()`, open the About panel and shade the window with
  `shade_with_known_size`, dispatch `Command::Bookmarks.message()` and assert
  `bookmarks_open` is true while `about_visible` is false and the window is unshaded, then
  dispatch it again and assert `bookmarks_open` is false.
- Docs. `docs/usage.md` `## Remote control`: add `--bookmarks` to the command list beside
  `--about`, to the paragraph that names the transient-panel commands, and to the no-argument
  list; say it opens and closes the same `BOOKMARKS` panel as the OPTIONS `Bookmarks...` row,
  closing any other transient panel and restoring a shaded window first, and that it changes no
  setting and does not save. `docs/invariants.md` `## Command line`: extend the transient-panel
  sentence to include `bookmarks` mapping to `Message::ToggleBookmarks`, and add
  `remote_bookmarks_command_toggles_the_panel_like_the_options_row` to **Pinned by**.
  `README.md`'s Usage remote-flag list gains `--bookmarks` beside `--about`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`,
`src/repo_hygiene.rs`, `src/ui/tests/bookmarks_tests.rs`, `docs/usage.md`,
`docs/invariants.md`, `README.md`.

**Acceptance criteria.**

- `nostalgia --bookmarks` exits 0 and toggles the BOOKMARKS panel exactly like the OPTIONS
  `Bookmarks...` row: the first invocation opens it, closing any other transient panel and
  restoring a shaded window first; a second invocation closes it. It neither plays nor deletes a
  saved URL, changes no saved setting, and a relaunch does not reopen the panel.
- `--bookmarks` followed by another argument prints the usual usage error and exits 2 without
  contacting the player; the wire line `bookmarks now` is refused by the listener with the
  unexpected-argument error, while `bookmarks` alone is accepted and echoed as `ok bookmarks`.
- `--help` and `README.md` name `--bookmarks`, `docs/usage.md` describes it in the remote-control
  reference, the `## Command line` invariant names the mapping and the new test, and `make check`
  passes.

### Keep a mirrored saved list's Apple Music copy in sync when a song is deleted (planned 2026-12-11 by the plan role)

**Goal.** Deleting a song from a saved list's songs shortens only the local list today, so a
signed-in list with an Apple Music copy drifts from that copy until the user re-saves. After this
change, the same Delete also replaces the remote playlist with one holding the remaining ids in
stored order: create the replacement first, record its id, then remove the old copy — the same
sequence re-saving uses. A signed-out list, a list with no recorded remote id, and a delete from
any other origin stay local as today; removing the list's last song still removes the local list
and its Playlists row and leaves the remote copy alone.

**Approach.**

- `src/ui/handlers/browse/ordering.rs`: in `remove_selected`, when the showing rows came from a
  saved list (`SongsOrigin::UserPlaylist(name)`, no search active) and `remove_saved_list_song`
  returns true, return `save_list::resync_after_saved_list_removal(player, &name)` instead of
  `Task::none()`. Every other branch, the row removal, epoch bump, selection drop, and persist
  sweep are unchanged; when the removed song was the list's last, the saved list is gone, so the
  new helper no-ops and no request is sent.
- `src/ui/handlers/save_list.rs`: add
  `pub(in crate::ui) fn resync_after_saved_list_removal(player: &mut WinampPlayer, name: &str) ->
  Task<Message>`. It returns `Task::none()` when no session is stored, when
  `saved_playlist_index` no longer finds the list, when its `song_ids` are empty, or when
  `saved_playlist_remotes` holds no id under the stored name; otherwise it clones the stored name,
  the remaining ids, and the old id and calls `query_into` with
  `service.create_playlist(&stored, &ids)`, mapping the outcome onto the new message. Add
  `pub(in crate::ui) fn saved_list_removal_synced(player: &mut WinampPlayer, name: &str, ids:
  &[String], old_id: &str, result: Result<String, AppleMusicError>) -> Task<Message>`: on `Err`
  log `removal_sync_failure_report(name, err)` and change no state; on `Ok(new_id)` apply only
  while a saved list still carries `name` with exactly `ids` and `saved_playlist_remotes` still
  maps the stored name to `old_id`. Then record `new_id` under the stored name and, when it
  differs from `old_id`, schedule `delete_playlist(old_id)` mapped to the existing
  `Message::SaveListOldCopyRemoved`. A reply that fails either check (the list was deleted or
  renamed, another removal changed its ids, or a save replaced the recorded id) stores nothing
  and schedules `delete_playlist(new_id)` through the same message, so a superseded create leaves
  no extra copy behind. Add `pub(in crate::ui) fn removal_sync_failure_report(name: &str, err:
  &AppleMusicError) -> String` returning `format!("updating the Apple Music copy of saved playlist
  {name:?} after a removal failed: {err}")`.
- `src/ui/message.rs`: add `SavedListRemovalSynced { name: String, ids: Vec<String>, old_id:
  String, result: Result<String, crate::apple_music::AppleMusicError> }` after
  `SavedListAppendSynced`, documenting that the local removal already committed, `ids` are the
  remaining stored ids the create carried, and the handler records the new id only while they (and
  `old_id`) are still current.
- `src/ui/mod.rs`: route the new message to `handlers::save_list::saved_list_removal_synced`
  beside the other saved-list sync arms.
- Tests in `src/ui/tests/save_list_tests.rs`, using the existing signed-in player helper and
  `StubTransport`: `deleting_a_song_from_a_mirrored_saved_list_replaces_its_apple_music_copy`
  (seed a saved list and a recorded remote id, open its songs, delete one, block on and apply the
  returned task, assert the local ids, the one create POST, the recorded new id, and the one old-id
  DELETE); `a_delete_on_an_unmirrored_or_signed_out_list_sends_no_request`;
  `a_failed_removal_resync_keeps_the_old_remote_id`;
  `a_removal_resync_whose_remote_id_changed_removes_its_new_copy` (replace the recorded id between
  issuing and applying the reply); `deleting_a_lists_last_song_sends_no_apple_music_request`; and
  `removal_sync_failure_report_names_the_list_and_cause`.
- Docs. `docs/usage.md`'s Delete paragraph gains the mirrored case: signed in with a recorded
  Apple Music copy, the deletion creates a replacement playlist holding the surviving ids in
  stored order and then removes the old copy, so the list keeps one current copy; a failed
  request is logged and leaves the shortened local list and the old remote copy as they were,
  and deleting the list's last song still removes the local list and leaves its remote copy
  untouched. `docs/invariants.md` `## Browse row removal` and `## Saved playlists` record the
  mirrored-delete rule, name `resync_after_saved_list_removal`,
  `saved_list_removal_synced`, `removal_sync_failure_report`, the new message, and the new tests
  under **Enforced by**/**Pinned by**.

**Files touched.** `src/ui/handlers/browse/ordering.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/tests/save_list_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With a signed-in player whose saved list `Mix` stores `song-0, song-1, song-2` and records
  remote id `p.0`, opening its songs and deleting `song-1` leaves the local list `song-0,
  song-2`, sends one POST to `https://api.music.apple.com/v1/me/library/playlists` whose body
  names `Mix` and lists those two ids in order, records the reply's new id, and then sends one
  DELETE to the old id's playlist path; the showing rows, selection rules, epoch bump, settings
  save, other saved lists, playback, view, and search are otherwise unchanged.
- The same delete on a signed-out player, or on a saved list with no recorded id, removes the
  row and shortens the list with no Apple Music request and no sync task. Deleting a list's last
  song still removes the local list and its Playlists row and sends no request.
- A failed replacement create logs a line naming the saved list and cause, keeps the old remote
  id and old copy, leaves the shortened local list, and schedules no DELETE. A reply whose list,
  ids, or recorded id changed before it landed stores no new id and deletes the copy it just
  created; a failed cleanup is logged and changes no player state.
- `docs/usage.md` describes the mirrored delete, the invariants name the new route and tests,
  and `make check` passes.

## Done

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
