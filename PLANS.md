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

### Move the Apple Music save tests out of `src/ui/tests/save_list_tests.rs` into a focused `save_list_remote_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** Years of splits have cut `src/ui/tests/save_list_tests.rs` (992 lines) down to the Save
list button, its naming panel, the local saved-list rows, and one last big group: the save's Apple
Music half. Eleven adjacent tests at the end of the file cover the create POST, the created
playlist id it records, boot adoption of saved remote ids, the auth and throttle notes, the stale
reply guard, the failure report, and the remote `save-list` command. Move them verbatim into a
sibling module so the remote-save contract reads in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous and runs to end of file. It starts at
the comment `// Signed out there is no library to write to:` immediately above
`a_signed_out_save_closes_the_panel_and_issues_no_post` (line 657) and ends at the closing brace of
`remote_save_list_toggles_like_ctrl_s` on the file's last line — 336 lines, 11 tests. In source
order: `a_signed_out_save_closes_the_panel_and_issues_no_post`,
`a_signed_in_save_posts_once_and_reports_the_created_playlist`,
`a_signed_in_save_list_as_posts_once_and_records_the_created_playlist`,
`adopting_saved_settings_restores_the_remote_ids`,
`adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own`,
`a_401_save_reports_the_auth_failure_and_keeps_the_local_save`,
`a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save`,
`a_superseded_sync_reply_is_dropped`, `a_sync_reply_after_reopening_the_panel_is_dropped`,
`the_sync_failure_report_names_the_playlist_and_carries_the_error`, and
`remote_save_list_toggles_like_ctrl_s`. The block defines no module-level helper, `use`, or
constant; its only `use` is the body-local `use crate::ipc::Command;` inside the last test. It
calls `signed_in_player_showing_songs` (defined in `src/ui/tests/support.rs` and re-exported by
`src/ui/tests/mod.rs`), `StubTransport::returning_results`, `task_output`, `update`, `Message`,
`handlers`, `views`, `test_player`, `player_showing_songs`, and the fully qualified
`crate::test_support` paths — all in scope in the parent `tests` module, which the sibling
`src/ui/tests/save_sync_replies_tests.rs` reaches through `use super::*;`. The
`player_showing_flat_songs` helper at the top of the parent is used only by tests that stay (lines
105, 115, 130, 419), so it stays.

**Approach and files.**

1. `src/ui/tests/save_list_tests.rs`: cut lines 657-992 — every comment, `#[test]` attribute, and
   body — verbatim. The file then ends with the closing brace of
   `the_save_list_button_lays_out_in_the_nav_row` and one trailing newline.
2. Create `src/ui/tests/save_list_remote_tests.rs`: a `//!` doc naming the subject (the save's
   Apple Music create and recorded id, boot adoption of remote ids, the auth and throttle notes,
   the stale-reply guard, the failure report, and the remote save-list command), a blank line,
   `use super::*;`, a blank line, then the cut block in source order.
3. `src/ui/tests/mod.rs`: register `mod save_list_remote_tests;` immediately before
   `mod save_list_tests;`, keeping the list alphabetical.
4. `docs/invariants.md`: retarget the twelve `Pinned by` bullets that name a moved test from
   `src/ui/tests/save_list_tests.rs` to `src/ui/tests/save_list_remote_tests.rs`. Under
   `## Saved playlists`: `a_signed_in_save_list_as_posts_once_and_records_the_created_playlist`,
   `adopting_saved_settings_restores_the_remote_ids` (two bullets, one in the mirroring list and
   one in the remote-id list), `adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own`,
   `a_signed_out_save_closes_the_panel_and_issues_no_post`,
   `a_signed_in_save_posts_once_and_reports_the_created_playlist`,
   `a_401_save_reports_the_auth_failure_and_keeps_the_local_save`,
   `a_superseded_sync_reply_is_dropped`, `a_sync_reply_after_reopening_the_panel_is_dropped`, and
   `the_sync_failure_report_names_the_playlist_and_carries_the_error`. Under `## Command line`:
   `remote_save_list_toggles_like_ctrl_s`. Under `## REST rate limiting`:
   `a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save`. No prose sentence in
   `docs/invariants.md` cites a moved test by path or name outside those bullets (grep of `docs/`
   for the eleven names finds only these bullets). Nothing visible to the player changes, so
   `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/ui/tests/save_list_remote_tests.rs` defines exactly the eleven tests above with their
  comments, `#[test]` attributes, names, inputs, and assertions unchanged, and
  `src/ui/tests/save_list_tests.rs` defines none of them; the parent's diff removes nothing
  beyond lines 657-992.
- `src/ui/tests/mod.rs` declares `mod save_list_remote_tests;` immediately before
  `mod save_list_tests;`.
- Test discovery lists each moved test once under `ui::tests::save_list_remote_tests` with its
  original leaf name; `make test-one TEST=save_list_remote` runs them and passes; the tests that
  stay in `save_list_tests.rs`, including `the_save_list_button_lays_out_in_the_nav_row`,
  `saved_playlist_rows_show_and_keep_their_song_counts`, and
  `save_showing_list_as_saves_the_flat_song_lists_ids`, still run.
- Behavior is unchanged: a signed-out save commits the local list, closes the panel, and posts
  nothing; a signed-in save posts the trimmed name and showing ids once, records the created id,
  and reports success; a remote save-as does the same without opening the panel; boot adoption
  restores saved remote ids only for the stored session's account; a 401 and a 429 put their
  panel notes up while keeping the local save; replies from a superseded save or a reopened panel
  write no note; the failure report names the list and the verbatim error; and the remote
  `save-list` command toggles the panel like Ctrl+S.
- Every `Pinned by` bullet naming a moved test cites
  `src/ui/tests/save_list_remote_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `src/ui/tests/save_list_tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other save-list test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/ui/tests/save_list_remote_tests.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `BUGS.md`, `docs/`, and `src/ui/tests/` for the eleven test names and
`save_list_remote`: the only hits are the tests themselves, their `docs/invariants.md` bullets, and
`PLANS-DONE.md` history; no plan moves them. The finished `save_sync_replies_tests.rs` split moved
five different reply tests (the `sync_into`-driven freshness guards) and kept these; the finished
`saved_list_remote_copy_tests.rs`, `saved_list_remote_rename_tests.rs`, `saved_list_song_append_tests.rs`,
and `saved_list_bulk_append_tests.rs` splits moved mirrored-list operations, not the save path.
The pending feature replaces `src/settings/file_store/tests.rs`, the pending plan adds
`src/ui/shortcuts/tests/digit_keys_tests.rs`, and the waiting add-to-list plan edits
`src/cli/tests.rs`; none touches `src/ui/tests/` or the Saved playlists, Command line, and REST
rate limiting sections. Out of scope: production code, the staying local save-list tests, the
`player_showing_flat_songs` helper, and any assertion or wording change.

**Size.** About 336 lines moved verbatim, one module doc and one declaration, and twelve
invariant-bullet retargets — no production code, no test logic, and no fixture or helper change.

### Move the digit and keypad key-mapping tests out of `src/ui/shortcuts/tests.rs` into a focused `digit_keys_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/shortcuts/tests.rs` (1,017 lines) still mixes the default binding table with
several subjects; the panel-opening and saved-keymap splits already gave two of them their own
modules. The digit bindings are one adjacent subject: the top-row digits that seek by percent, the
numpad transport digits and arrows, and the digit chords that must stay unbound. Move its five
tests and the `numpad_pressed` event helper verbatim into
`src/ui/shortcuts/tests/digit_keys_tests.rs`, beside `panel_shortcuts_tests.rs` and
`saved_keymap_tests.rs`, so the digit and keypad bindings read in one place. No production code and
no test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `#[test]`
immediately above `message_for_maps_the_numpad_transport_digits` (after the closing brace of
`message_for_maps_alt_arrows_to_move_the_selected_row`) and ends at the closing brace of
`message_for_maps_numpad_arrows_like_the_arrow_keys`, immediately before the `/// The iced key a
keysym names …` doc comment above `key_for_chord` — 78 lines. In source order the five tests are
`message_for_maps_the_numpad_transport_digits`,
`message_for_maps_top_row_digits_to_percent_seeks`, `message_for_leaves_other_digits_unbound`,
`message_for_ignores_numpad_chords`, and `message_for_maps_numpad_arrows_like_the_arrow_keys`. The
block declares no helper and no local `use`. It calls `message_for`, `key_pressed`,
`numpad_pressed`, `Key`, `Modifiers`, `Message`, and `key::Named`, which stay in `tests.rs` or move
with it and reach a child module through `use super::*;`. `numpad_pressed` (with its `/// Like
key_pressed, but at Location::Numpad` doc) is used only by these five tests: a `src` grep finds its
definition and those call sites, nothing else. `digit_pressed` and `key_pressed` stay in
`tests.rs`, where other tests use them.

**Approach and files.**

1. `src/ui/shortcuts/tests.rs`: cut the contiguous block from the `#[test]` above
   `message_for_maps_the_numpad_transport_digits` through the closing brace of
   `message_for_maps_numpad_arrows_like_the_arrow_keys`, keeping every `#[test]` attribute and
   comment, and leave the blank line before the `key_for_chord` doc comment.
2. `src/ui/shortcuts/tests.rs`: cut `numpad_pressed` and its doc comment, leaving `key_pressed`
   followed by `digit_pressed` as they are today.
3. Create `src/ui/shortcuts/tests/digit_keys_tests.rs`: a `//!` doc naming the subject (top-row
   percent seeks, numpad transport digits and arrows, and the unbound digit chords), a blank line,
   `use super::*;`, the moved `numpad_pressed` helper, then the five tests verbatim in source order.
4. `src/ui/shortcuts/tests.rs`: insert `mod digit_keys_tests;` immediately before
   `mod panel_shortcuts_tests;`, keeping the declarations alphabetical.
5. `docs/invariants.md`: retarget the six Pinned-by bullets that name a moved test and cite
   `src/ui/shortcuts/tests.rs` to cite `src/ui/shortcuts/tests/digit_keys_tests.rs`:
   `message_for_maps_the_numpad_transport_digits` (pinned in both `## Ten-song jumps` and `##
   Numpad keys`), `message_for_leaves_other_digits_unbound`,
   `message_for_ignores_numpad_chords`, `message_for_maps_numpad_arrows_like_the_arrow_keys` (both
   in `## Numpad keys`), and `message_for_maps_top_row_digits_to_percent_seeks` (in `## Percent
   seek keys`). No guarantee wording changes, and no other Pinned-by line names a moved test. The
   prose of those three sections names no moved test either.

**Acceptance criteria.**

- `src/ui/shortcuts/tests/digit_keys_tests.rs` defines exactly those five tests and
  `numpad_pressed`, with their `#[test]` attributes, doc comments, names, inputs, and assertions
  unchanged; `src/ui/shortcuts/tests.rs` defines none of the five and no `numpad_pressed`, and its
  diff removes nothing beyond the block, the helper, and their separating blank lines.
- `src/ui/shortcuts/tests.rs` declares `mod digit_keys_tests;` immediately before
  `mod panel_shortcuts_tests;`.
- Behavior is unchanged: top-row `1`–`9` and `0` publish `SeekToPercent` at 10%–100% and stay
  unbound with Ctrl, Alt, or Logo; keypad 4, 5, 6, 7, 9, 8, 2, 1, and 3 publish the transport and
  ten-song-jump messages (plain or Shift), while keypad 0 and `+`, and keypad chords with Ctrl,
  Alt, or Logo, publish nothing; keypad ArrowLeft and ArrowUp publish `SeekBackward` and
  `VolumeUp`.
- Test discovery lists each moved test once under `ui::shortcuts::tests::digit_keys_tests` with its
  original leaf name; `make test-one TEST=digit_keys` runs and passes; the tests that stay,
  including `message_for_maps_alt_arrows_to_move_the_selected_row` and
  `every_configurable_default_chord_publishes_its_action`, still run.
- The six moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/shortcuts/tests/digit_keys_tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/ui/shortcuts/` for the five test names, `digit_keys_tests`, and `numpad_pressed`: no Planned
entry and no Done entry moves this block. The landed `panel_shortcuts_tests.rs` and
`saved_keymap_tests.rs` splits moved different blocks and left these digit tests in `tests.rs`. No
pending change edits `src/ui/shortcuts/tests.rs` or the `## Ten-song jumps`, `## Numpad keys`, and
`## Percent seek keys` sections: the pending changes touch `src/ipc/tests.rs`,
`src/apple_music/rest/tests/library.rs`, `src/settings/file_store/tests.rs`,
`src/cli/tests.rs`, and the IPC, offline-cache, and Settings-persistence invariant sections. Out of
scope: production code, the remaining shortcut tests and their helpers, and the guarantee wording.

**Size.** About 78 lines of tests plus the 17-line helper moved verbatim, one module doc and
declaration, and six documentation retargets — no production code, no test logic, and no fixture
change.

## Done
