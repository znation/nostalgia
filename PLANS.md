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

### Reorder the saved lists with `Move list up` and `Move list down` in the Playlists context menu (planned 2026-12-11 by the plan role)

**Goal.** A saved list's Playlists row offers no way to change its stored position, so arranging
the saved lists means deleting and re-saving them. After this change a saved list's right-click
menu offers `Move list up` and `Move list down`: choosing one swaps that list with its neighbour
in `WinampPlayer::saved_playlists`, leaves the moved row selected at its new position, re-renders
the Playlists rows in the new stored order, and lets the existing settings sweep persist the new
`user_playlist=` line order. Each row is drawn only where the move does something — a saved
list's sentinel row, in a Playlists view showing stored order, with a neighbour on that side — so
a library playlist row, the first or last saved list, a lone saved list, and a sorted, reversed,
shuffled, or row-moved Playlists view draw neither. Nothing else changes: no fetch, no Apple
Music request, no playback, no view change.

**Approach.**

- `src/ui/browse/ordering.rs`: add `pub(in crate::ui) fn in_library_order(&self) -> bool` to the
  `BrowseList` impl, returning `self.library_positions.is_none()` — the same condition
  `restore_library_order` treats as already in library order. The Playlists list is in library
  order only while its rows are the fetched order plus the saved rows in `saved_playlists`
  order; `sort_browse`, `SortFieldSelected`, `reverse_rows`, `shuffle_rows`, and `move_selected`
  all record a permutation, and Back calls `restore_library_order`, so this reads exactly
  "the showing rows are the stored order".
- `src/ui/handlers/save_list.rs`: make the existing `selected_saved_list` helper
  `pub(in crate::ui)` and add `pub(in crate::ui) fn move_selected_saved_list(player: &mut
  WinampPlayer, down: bool) -> Task<Message>`. It returns `Task::none()` unless `selected_saved_list`
  yields a saved index, `player.playlists.in_library_order()` is true, and the target index
  (`index + 1`, or `index.checked_sub(1)`) is within `player.saved_playlists`; otherwise it swaps
  those two `SavedPlaylist` entries, calls `refresh_saved_playlist_rows(player)` so the sentinel
  rows are rebuilt from the new stored order, and re-selects the moved row through
  `player.playlists.select_row(player.playlists.epoch, library_rows + target)` where
  `library_rows = player.playlists.items.len() - player.saved_playlists.len()` after the rebuild
  (the count of non-sentinel rows). The lists' remote ids and any pending id resolution are
  keyed by name, so the swap leaves them alone; the persist sweep stores the new order exactly
  as it stores a delete's shortened list.
- `src/ui/message/context.rs`: add `MoveListUp` and `MoveListDown` to `BrowseContextAction`, each
  documenting that it publishes the matching message and is drawn only for a saved-list row
  with a neighbour in stored order.
- `src/ui/handlers/browse/context.rs`: add
  `pub(in crate::ui) struct SavedListActions { pub can_move_up: bool, pub can_move_down: bool }`.
  Replace `context_rows_for`'s `saved_playlist_selected: bool` parameter with
  `saved_list: Option<SavedListActions>`: `Some` still draws `Rename list` and `Delete list`, and
  also draws `Move list up` / `Move list down` (after `Rename list`, before `Delete list`) only
  when the corresponding flag is true. `browse_context_action` maps `MoveListUp` to
  `Message::MoveSelectedSavedListUp` and `MoveListDown` to `Message::MoveSelectedSavedListDown`.
- `src/ui/views/browse_context.rs`: thread the same `Option<SavedListActions>` through
  `view_browse_context_overlay` in place of `saved_playlist_selected`; no new drawing code.
- `src/ui/screen/overlay.rs`: where it computes `saved_playlist_selected` for the open menu,
  instead build `SavedListActions` from `handlers::save_list::selected_saved_list(player)` and
  `player.playlists.in_library_order()`: `Some` for a selected saved-list row in any Playlists
  order, with `can_move_up = in_order && index > 0` and
  `can_move_down = in_order && index + 1 < player.saved_playlists.len()`; `None` otherwise.
- `src/ui/message.rs` and `src/ui/mod.rs`: add `MoveSelectedSavedListUp` and
  `MoveSelectedSavedListDown` next to the other two saved-list messages, dispatching to
  `handlers::save_list::move_selected_saved_list(player, false)` and `(player, true)`.
- `docs/usage.md`: in the Playlists context-menu paragraph, say a saved list's row also offers
  `Move list up` and `Move list down`, that they swap it with the neighbouring saved list in
  stored order, keep it selected, persist the order, and are absent at the edges, for a lone
  saved list, and while the Playlists rows are sorted/reversed/shuffled.
- `docs/invariants.md`: extend `## Browse row context menu` with the two rows and the
  stored-order gate, and add a sentence to `## Saved playlists` that a move swaps two stored
  entries and the sweep persists the new `user_playlist=` order. Name `move_selected_saved_list`,
  `in_library_order`, and the new tests.

**Tests.**

- `src/ui/tests/save_list_tests.rs`: with `player_showing_playlists(&["Morning Drive", "Evening
  Drive", "Third"])`, select the second saved row and drive
  `Message::MoveSelectedSavedListDown`: the rows become the sample playlist row then Morning
  Drive, Third, Evening Drive; `saved_playlists` names are in that order; the moved row is
  selected at its new index and `saved_playlist_remotes` is unchanged. Drive
  `Message::MoveSelectedSavedListUp` and assert the original order returns. A no-op test covers a
  library playlist row, each edge row, a single saved list, and a Playlists list after
  `Message::SortBrowse` (rows, stored order, and selection unchanged).
- `src/ui/tests/settings_tests.rs`: save two lists, move one, run one `Message::Ignored` update
  through a `MemorySettingsStore`, and assert the snapshot's `saved_playlists()` order and its
  `to_text()`'s `user_playlist=` line order match the moved order; a second unchanged update
  writes nothing more.
- `src/ui/tests/browse_context_tests.rs` and `src/ui/views/tests/browse_context.rs`: update the
  `context_rows_for` / `view_browse_context_overlay` call sites for the `Option<SavedListActions>`
  parameter, and pin the row sets: both move rows and `Rename list`/`Delete list` with both flags
  true; only `Move list down` with `can_move_up: false`; only `Move list up` with
  `can_move_down: false`; `Rename list`/`Delete list` but neither move row with both false; no
  saved-list row with `None`.

**Files touched.** `src/ui/browse/ordering.rs`, `src/ui/handlers/save_list.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/views/browse_context.rs`,
`src/ui/screen/overlay.rs`, `src/ui/message/context.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/tests/save_list_tests.rs`, `src/ui/tests/settings_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With the Playlists view loaded in stored order as one library playlist then saved lists A, B,
  C, right-clicking B and choosing `Move list down` leaves the library row first and the saved
  rows in the order A, C, B, with B still selected and rendered as the selected row; the stored
  lists are A, C, B; a following `Move list up` restores A, B, C and keeps B selected. Opening
  the still-selected row opens B's saved songs under the same name.
- After a move, one settings update writes the `user_playlist=` lines for A, C, B in that order,
  and a relaunch loaded from that text lists the saved rows in that order.
- The context menu on the first saved list draws `Move list down` but not `Move list up`; on the
  last it draws `Move list up` but not `Move list down`; with one saved list it draws neither;
  a library playlist row draws neither, and both `Rename list` and `Delete list` still appear on
  any saved list row and behave as before.
- After sorting (`Sort`/Ctrl+1), reversing, shuffling, or Alt+Up/Down on the Playlists view, the
  menu draws neither move row and either move message changes no stored list, row, or selection;
  Back to Playlists (which restores stored order) draws the applicable rows again.
- A move schedules no task, fetches nothing, sends no Apple Music request, and leaves
  `saved_playlist_remotes`, the current view, playback, and every other saved list untouched.
- `docs/usage.md` and `docs/invariants.md` describe the rows, the stored-order gate, and the
  persistence; `make check` passes.

### Nudge the stereo balance with Shift+Left and Shift+Right (planned 2026-12-11 by the plan role)

**Goal.** The balance slider moves only by drag, by a wheel roll over it, or through the remote
`--balance` command, so a keyboard user can nudge the volume (up/down arrows) and seek
(left/right) but cannot change the stereo balance, though Winamp 2.x binds Shift+Left and
Shift+Right to it. Add those two chords as the keyboard balance nudge: each press moves the
balance one slider step (`views::BALANCE_STEP`, `0.01`) toward left or right through the same
clamped setter and audio-backend forward as a drag, shows the existing `Balance: Center`,
`Balance: 1% Right`, or `Balance: 1% Left` readout in the LCD title's place for the usual four
marquee ticks, and is a normal configurable action, so a `key-balance-left=` or
`key-balance-right=` row in the settings file can move or unbind it. Nothing else changes: the
plain arrows keep their seek and volume roles, and the slider's drawing and center detent are
untouched.

**Approach.**

- `src/settings/keymap.rs`: add `ActionDef`s named `balance-left` and `balance-right` beside
  `volume-down`, with `defaults: &[shifted(named("left"))]` and
  `defaults: &[shifted(named("right"))]`. Joining `ACTIONS` gives them the standard override,
  move, and unbind behavior; the keysym parser already reads `shift+left` and `shift+right`.
- `src/ui/shortcuts.rs`: in `action_message`, map `"balance-left"` and `"balance-right"` to the
  new messages beside `"volume-up"`/`"volume-down"`, and list Shift+Left/Right in the module
  doc's binding summary. The default chords resolve through `ACTIONS` in `bound_action` before
  `classic_message_for`, so the classic table's plain Left/Right seek arms stay unchanged and no
  second Shift+arrow arm is added to `shortcut`.
- `src/ui/message.rs`: add `BalanceLeft` and `BalanceRight` beside `VolumeUp`/`VolumeDown`,
  documented as one `views::BALANCE_STEP` toward that side, clamped by `AppState::set_balance`,
  and scheduling no work.
- `src/ui/mod.rs`: dispatch both messages to the new handlers.
- `src/state.rs`: add `AppState::nudge_balance(delta)` beside `nudge_volume`, calling
  `set_balance(self.balance + delta)`; update `set_balance`'s and `nudge_volume`'s doc comments
  so their writer lists name it.
- `src/ui/handlers/mixer.rs`: add `balance_left` and `balance_right` that flash
  `views::MixerDrag::Balance` and `mutate_balance` with `state.nudge_balance(-views::BALANCE_STEP)`
  and `+views::BALANCE_STEP`. Update the `mutate_balance` doc comment and `views::BALANCE_STEP`'s
  comment, which today name only the drag and wheel as callers.
- Tests. `src/ui/shortcuts/tests.rs`: Shift+Left/Right map to `Message::BalanceLeft`/
  `BalanceRight`, plain Left/Right still map to the seek messages, and Shift+Up/Down still map to
  the volume messages; with a `Keymap` setting `balance-left` to `ctrl+shift+k`, Ctrl+Shift+K
  maps to `BalanceLeft` while Shift+Left maps to nothing, and an empty value unbinds it the same
  way. New `src/ui/tests/balance_input_tests.rs` (registered in `src/ui/tests/mod.rs`): from
  center, each message moves the balance by exactly `views::BALANCE_STEP` in its direction, the
  LCD draws the matching `Balance: 1% Right`/`Balance: 1% Left` readout and the title returns
  after four marquee ticks, and repeated presses clamp at `1.0`/`-1.0`. Extend
  `balance_messages_forward_to_the_audio_backend` in `src/ui/tests/mixer_backend_tests.rs` so each
  key forwards its `SetBalance` value like a drag. `src/state/tests.rs`: `nudge_balance` moves by
  its delta and clamps at both ends, with a NaN delta landing at center, mirroring
  `nudge_volume_moves_by_the_delta_and_clamps`.
- `docs/usage.md`: in the keyboard paragraph beside the arrow-key sentence, say Shift+Left and
  Shift+Right nudge the balance one slider step left or right and show the same `Balance:` readout
  as a wheel roll; add `balance-left` and `balance-right` to the configurable action list beside
  `volume-up`/`volume-down`.
- `docs/invariants.md`: add `balance-left` and `balance-right` to `## Configurable keymap`'s
  action list, and add a `## Balance keys` section after `## Volume wheel` stating the guarantee
  (one `BALANCE_STEP` per press through the same clamped setter and backend forward as a drag, the
  `Balance:` readout held for `MIXER_FLASH_TICKS`, plain arrows unchanged, override/unbind through
  the keymap), its enforcers, and the new tests.

**Files touched.** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`, `src/ui/shortcuts/tests.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/state.rs`, `src/state/tests.rs`,
`src/ui/handlers/mixer.rs`, `src/ui/tests/balance_input_tests.rs`, `src/ui/tests/mod.rs`,
`src/ui/tests/mixer_backend_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the player window focused and the balance centered, one Shift+Right stores `0.01` and one
  Shift+Left stores `-0.01`; the LCD replaces the title with `Balance: 1% Right` or
  `Balance: 1% Left`, and the title returns after four marquee ticks.
- Repeating Shift+Right clamps the stored balance and the backend at `1.0`
  (`Balance: 100% Right`), and Shift+Left at `-1.0` (`Balance: 100% Left`); no value outside
  `[-1.0, 1.0]` is stored, and each press forwards exactly the stored value to the audio backend
  through the same `SetBalance` call a drag makes.
- Plain Left/Right still seek five seconds, plain Up/Down still nudge the volume, and
  Shift+Up/Down, the Ctrl/Alt/Logo chords, and the keypad digits map exactly as before.
- A `key-balance-left=ctrl+shift+k` row moves the action: Ctrl+Shift+K nudges the balance left and
  Shift+Left publishes nothing; `key-balance-left=` unbinds it the same way; a row naming
  `balance-left` or `balance-right` is accepted instead of reported as an unknown action.
- The balance slider's drawing, center detent, and persisted `balance=` field behave as they do
  for a drag; no new chrome appears, so no screenshot comparison changes.
- `docs/usage.md` and `docs/invariants.md` describe the binding, the readout, and the keymap
  action names; `make check` passes.

### Queue the Jump to File highlight with an `Enqueue` button (planned 2026-12-11 by the plan role)

**Goal.** The Jump to File panel (plain `J`) can only play the highlighted row immediately; queueing a
row to play next is available only from a browse row's right-click menu. Give the panel the
classic Jump to File button row `Jump`, `Enqueue`, `Close`, where `Enqueue` puts the highlighted
row into the existing single `Play next` queue and closes the panel. It plays nothing now, changes
no selection or view, and the next forward step plays it exactly as if the row's context menu had
said `Play next`. With no match, `Enqueue` changes nothing and leaves the panel open.

**Approach.**

- `src/ui/message.rs`: add `Message::JumpFileEnqueued`, documented as a press on the panel's
  `Enqueue` button; it carries no epoch or index because it acts on the panel's current highlight.
- `src/ui/handlers/browse/context.rs`: extract the queue-writing half of `play_next_selected` into
  `pub(in crate::ui) fn queue_play_next(player: &mut WinampPlayer, epoch: u64, index: usize) -> bool`.
  It reads `saveable_songs(player)`, returns `false` when that list is absent, its epoch differs,
  or the index has no row, and otherwise stores `PlayNext { view: player.current_view, epoch,
  index, song_id }` with the row's `Song::id` and returns `true`. `play_next_selected` keeps its
  toggle check and calls this helper for the set path, so the menu and the panel bind the queue
  the same way.
- `src/ui/handlers/jump.rs`: add `pub(in crate::ui) fn jump_file_enqueued(player: &mut WinampPlayer)
  -> Task<Message>`. With the panel closed it is a no-op. Otherwise resolve the highlighted source
  index from `current_matches` and `views::jump_file_highlighted` (the same pair `Jump` uses, so an
  empty match leaves the panel and query alone). When `queue_play_next` accepts that epoch and
  index, close the panel through the existing `close_jump_file`; the function schedules no work.
- `src/ui/views/jump_file.rs`: add
  `labeled_button("Enqueue", Message::JumpFileEnqueued)` between the `Jump` and `Close` buttons in
  `view_jump_file_overlay`. The button reuses the existing `labeled_button` chrome, so the panel's
  look is unchanged; the reference captures do not include the Jump to File dialog.
- `src/ui/mod.rs`: route `Message::JumpFileEnqueued` to `handlers::jump::jump_file_enqueued` beside
  the `JumpFileSubmitted` arm.
- Tests. `src/ui/views/tests/jump_file.rs`: extend `row_and_buttons_publish_their_messages` so a
  press on `Enqueue` publishes `Message::JumpFileEnqueued`. `src/ui/tests/jump_file_tests.rs`: with
  a player from `player_in_songs`, `ToggleJumpFile` then `JumpFileEnqueued` closes the panel and
  stores a pending `PlayNext` naming `CurrentView::Songs`, the list's epoch, the first match's
  source index, and that row's song id, without selecting or playing anything; after typing a
  filter and moving the highlight, the stored index is the highlighted source index; with a query
  that matches nothing, the panel stays open and any prior pending queue stays as it was; and a
  second enqueue on another row replaces the first. Use `assert_message_schedules_no_work` for the
  handler calls and read `player.play_next` directly.
- `docs/usage.md`: in the Jump to File paragraph, say the panel's button row reads `Jump`,
  `Enqueue`, `Close`; `Enqueue` queues the highlighted row to play on the next forward step (the
  same one-row queue the browse menu's `Play next` fills), closes the panel, plays nothing now,
  and with no match changes nothing and leaves the panel open.
- `docs/invariants.md` `## Jump to File panel`: add the `Enqueue` route to the guarantee (resolves
  the same highlight as `Jump`, shares `queue_play_next`, closes on success, no-ops on no match),
  add `jump_file_enqueued` to `**Enforced by.**`, and add the new handler test to `**Pinned by.**`.
  `## Play next queue`: record that the browse menu and Jump to File's `Enqueue` both write the one
  queue through `queue_play_next`, and add that helper to `**Enforced by.**`.

**Files touched.** `src/ui/message.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/handlers/jump.rs`, `src/ui/views/jump_file.rs`, `src/ui/mod.rs`,
`src/ui/views/tests/jump_file.rs`, `src/ui/tests/jump_file_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- On a loaded `Songs`, `All Songs`, or `Recently Played` list, `J` then `Enqueue` closes the panel
  and queues the highlighted row; the current track, selection, view, and playback are unchanged,
  and the next forward step selects and plays the queued row ahead of Shuffle, Repeat, and the
  list's end.
- After typing a filter and moving the highlight with Down, `Enqueue` queues that highlighted
  source row, not the first match and not the old highlight; right-pressing that row opens the
  browse menu with `Cancel play next`, and choosing it clears the queue.
- `Enqueue` with no matching row leaves the panel open and does not change an existing pending
  queue; enqueueing a different row from the panel replaces the pending row, so at most one row
  is ever queued.
- The panel's button row draws `Jump`, `Enqueue`, and `Close`; each publishes its own message, and
  the `Enqueue` button uses the same chrome as the other two.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the new route.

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
