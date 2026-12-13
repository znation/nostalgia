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

### Move the cache location and path tests out of `src/settings/cache/tests.rs` into a focused `location.rs` module (planned 2026-12-12 by the plan role)

**Goal.** After the `clear`, `report_text`, `writer_queue`, and `read_guards` splits,
`src/settings/cache/tests.rs` (845 lines) still mixes the level round-trip and write-merge tests,
the snapshot-read tests, and one subject the cache shares with the settings save: where
`browse-cache.json` lives and whether that location is safe to use — the owner-only settings tree
a first-launch write builds, the stale staging temps a killed write leaves, the
directory-privacy and symlink refusals on both the read and write paths, and the path derivation
that disables the cache. Move that subject's nine contiguous tests verbatim into a new sibling
`src/settings/cache/tests/location.rs`. No production code and no test logic changes.

**Ground truth verified this run.** The block is contiguous from the comment above
`a_first_launch_cache_write_creates_the_settings_tree_owner_only` through the closing brace of
`the_file_store_names_the_cache_file_beside_the_settings_file` (239 lines), holding these nine
tests in source order: `a_first_launch_cache_write_creates_the_settings_tree_owner_only`,
`a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write`,
`a_group_writable_settings_directory_refuses_a_planted_cache_symlink`,
`a_group_writable_settings_directory_refuses_a_planted_cache_symlink_on_read`,
`a_cache_link_into_a_group_writable_target_directory_is_refused`,
`a_cache_symlink_its_owner_created_in_a_private_directory_is_still_followed`,
`a_disabled_cache_reads_and_writes_nothing`,
`the_cache_path_follows_the_settings_path_or_is_disabled`, and
`the_file_store_names_the_cache_file_beside_the_settings_file`. Five of them carry `#[cfg(unix)]`.
The block defines no helper, fixture, constant, macro, or `use` statement: it calls `artists()` and
`uncached_artist_count()` (both defined in `src/settings/cache/tests.rs`, reached through
`use super::*;`), `scratch_dir`, `serde_json`, `BrowseCache`, `LEVEL_ARTISTS`, and
`CACHE_FILE_NAME`. `age_file` and `set_mode` are imported at the parent's top and used only by
tests in this block, so the new module carries those imports and the parent drops them; the parent
still uses `Path` in `cache_read_failure_report_names_the_file_the_level_and_the_kept_file`, while
`PathBuf` is used only by the moved `the_file_store_names...` test.

**Approach.**

1. `src/settings/cache/tests.rs`: cut the block from (and including) the comment
   `// A first launch's boot fetch can land` through the closing brace of
   `the_file_store_names_the_cache_file_beside_the_settings_file`, plus the blank line before that
   comment.
2. Create `src/settings/cache/tests/location.rs`: a `//!` doc naming the subject (where the cache
   file lives and whether that location is safe), then `use super::*;`,
   `#[cfg(unix)] use crate::test_support::set_mode;`,
   `use crate::test_support::{age_file, scratch_dir};`, `use std::path::{Path, PathBuf};`, then
   the nine tests with their comments, `#[cfg(unix)]`, `#[test]`, and bodies unchanged.
3. `src/settings/cache/tests.rs`: narrow the top imports — drop `age_file` from the
   `crate::test_support` list, drop the `#[cfg(unix)] use crate::test_support::set_mode;` line, and
   change `use std::path::{Path, PathBuf};` to `use std::path::Path;`; declare `mod location;`
   after `mod clear;` and before `mod read_guards;`.
4. `docs/invariants.md`: retarget the nine Pinned-by bullets that cite the moved tests, plus the
   three prose sentences that name one — the writable-target link sentence
   (`a_cache_link_into_a_group_writable_target_directory_is_refused`), the stale-temp sentence
   (`a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write`), and the settings-directory
   owner-only sentence (`a_first_launch_cache_write_creates_the_settings_tree_owner_only`) — from
   `src/settings/cache/tests.rs` to `src/settings/cache/tests/location.rs`. No other text changes.

**Files touched.** `src/settings/cache/tests.rs`, `src/settings/cache/tests/location.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/settings/cache/tests.rs` defines none of the nine named tests, and its diff removes nothing
  beyond the moved block and the narrowed imports; it still defines
  `a_written_level_reads_back_through_the_same_key`,
  `the_cache_file_sits_beside_the_settings_file_and_carries_every_level`,
  `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write`,
  `read_level_serves_a_written_level_without_rereading_the_file`,
  `a_cold_cache_reads_the_file_once_for_successive_levels`, and
  `a_read_after_another_cache_rewrote_the_file_serves_the_new_rows`.
- `src/settings/cache/tests/location.rs` defines exactly the nine named tests with their comments,
  `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged;
  `src/settings/cache/tests.rs` declares `mod location;` between `mod clear;` and
  `mod read_guards;`; the project's lint passes with the narrowed parent imports.
- `docs/invariants.md`'s diff changes exactly those twelve test-path references and no other text.
- `make check` exits 0; test discovery lists each moved test once under
  `settings::cache::tests::location`; `make test-one TEST=location` runs the nine and passes;
  `make test-one TEST=cache` runs what remains and passes.
- Production code, `docs/usage.md`, the screenshots, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `location.rs` and each moved test name: the landed cache splits
(`clear.rs`, `report_text.rs`, `writer_queue.rs`, `read_guards.rs`) cover other groups, and the
`report_text`, `writer_queue`, and `read_guards` entries name these tests only as what they left
behind; no Planned entry or unmerged change edits `src/settings/cache/tests.rs` or its module
list. Out of scope: the round-trip, write-merge, read-cap, corrupt-file, and
snapshot-read tests, and the parent's `artists`/`uncached_artist_count`/`songs` fixtures.

**Size.** About 240 lines of tests and comments moved verbatim, one module doc and a handful of
`use` lines, one `mod` declaration, three narrowed imports in the parent, and twelve path edits in
`docs/invariants.md` — no production code, no test logic, and no fixture change.

### Move the saved-list remainder refusal tests out of `src/ipc/tests/remainder_commands.rs` into a focused `remainder_list_commands.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests/remainder_commands.rs` (867 lines, 24 tests) still holds five command
families in one module: media/URL (`play-url`, `bookmark`, `delete-bookmark`), saved-list names
(`open-list`, `play-list`, `rename-list`, `save-list-as`, and the seven `add-…-to-list` flags),
presets, settings (`set-note`, `set-title-format`, `set-skin`, `set-output-device`), and search.
The saved-list family is the largest — 11 of the 24 tests, roughly 400 lines — and each test is a
self-contained remainder-argument refusal. Move those 11 tests verbatim into a new sibling
`src/ipc/tests/remainder_list_commands.rs`, leaving the parent at about 470 lines and the new
module at about 400. No production code and no test logic changes.

**Ground truth verified this run.** The eleven tests sit in three contiguous runs in source order:
(1) the `` // `open-list` takes `` comment through the closing brace of
`a_play_list_line_without_a_name_is_refused`, between
`a_bookmark_with_an_embedded_control_character_is_refused` and the `` // `delete-bookmark` takes ``
comment; (2) the `` // `rename-list` takes `` comment through the closing brace of
`a_save_list_as_line_without_a_name_is_refused`, between
`a_delete_bookmark_line_without_a_url_is_refused` and the `` // `save-preset-as` takes `` comment;
and (3) the `` // `add-to-list` takes `` comment through the closing brace of
`an_add_group_to_list_line_without_a_name_is_refused`, between
`a_delete_preset_line_without_a_name_is_refused` and the `` // A search query takes `` comment.
The eleven in source order: `an_open_list_line_without_a_name_is_refused`,
`a_play_list_line_without_a_name_is_refused`, `a_rename_list_line_without_a_name_is_refused`,
`a_save_list_as_line_without_a_name_is_refused`, `an_add_to_list_line_without_a_name_is_refused`,
`an_add_current_to_list_line_without_a_name_is_refused`,
`an_add_all_to_list_line_without_a_name_is_refused`,
`an_add_album_to_list_line_without_a_name_is_refused`,
`an_add_artist_to_list_line_without_a_name_is_refused`,
`an_add_list_to_list_line_without_a_name_is_refused`, and
`an_add_group_to_list_line_without_a_name_is_refused`. Each carries its own `//` comment; none
defines or calls a local helper, constant, macro, or fixture — the bodies use only `parse_line`,
`Command`, and plain arrays and strings reached through `use super::*;`. `src/ipc/tests.rs` declares
`mod remainder_commands;` between `mod failure_reports;` and `mod socket_path;`. Both
`src/ipc/tests.rs` and `src/ipc/tests/remainder_commands.rs` are unchanged between commit
`78941700e` and `main` (`git diff --stat` shows only `docs/invariants.md` changed there), and
`main` still carries the ten `remainder_commands.rs` bullets in `docs/invariants.md`.

**Approach and files.**

1. Create `src/ipc/tests/remainder_list_commands.rs`: a `//!` doc naming the subject (the
   saved-list commands whose value is the whole remainder of the line: `open-list`, `play-list`,
   `rename-list`, `save-list-as`, and the seven `add-…-to-list` variants), then `use super::*;`,
   then the eleven tests in source order with their `//` comments, `#[test]` attributes, inputs,
   and assertions unchanged.
2. `src/ipc/tests/remainder_commands.rs`: cut the three runs described above, leaving one blank
   line where each run was, so the surviving tests keep their order, comments, and the module doc
   they have today.
3. `src/ipc/tests.rs`: register `mod remainder_list_commands;` immediately after
   `mod remainder_commands;`, keeping one declaration per line in alphabetical order.
4. `docs/invariants.md`: in the `## Command line` section's `Pinned by` list, retarget the three
   bullets naming `an_open_list_line_without_a_name_is_refused`,
   `a_play_list_line_without_a_name_is_refused`, and
   `a_rename_list_line_without_a_name_is_refused` from
   `(in `src/ipc/tests/remainder_commands.rs`)` to
   `(in `src/ipc/tests/remainder_list_commands.rs`)`; leave the other seven bullets that name
   `remainder_commands.rs` tests unchanged.

**Acceptance criteria.**

- `src/ipc/tests/remainder_list_commands.rs` defines exactly the eleven tests listed above, each
  with its original comment, `#[test]`, inputs, and assertions; it defines no other test.
- `src/ipc/tests/remainder_commands.rs` defines none of the eleven and still defines
  `a_delete_bookmark_line_without_a_url_is_refused`, `a_save_preset_as_line_without_a_name_is_refused`,
  `a_delete_preset_line_without_a_name_is_refused`, `a_set_note_line_without_a_note_is_refused`,
  `a_search_line_without_a_query_is_refused`, and the other tests it defines today besides the
  eleven moved.
- Test discovery lists each moved test once under `ipc::tests::remainder_list_commands` with its
  original leaf name; `make test-one TEST=remainder_list_commands` runs them and passes; the tests
  that stay still run and pass, e.g.
  `make test-one TEST=a_search_line_without_a_query_is_refused` and
  `make test-one TEST=a_delete_bookmark_line_without_a_url_is_refused`.
- In `docs/invariants.md`, each of the three moved test names has exactly one `Pinned by` bullet,
  and that bullet's path reads `src/ipc/tests/remainder_list_commands.rs`; the bullets naming
  `a_set_title_format_line_without_a_format_is_refused`,
  `a_set_output_device_line_without_a_device_is_refused`,
  `a_play_url_line_without_a_url_is_refused`, `a_bookmark_line_without_a_url_is_refused`,
  `a_bookmark_with_an_embedded_control_character_is_refused`,
  `a_search_line_without_a_query_is_refused`, and `a_set_skin_line_without_a_path_is_refused`
  still read `src/ipc/tests/remainder_commands.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, test logic, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/invariants.md` for `remainder_list_commands` and each moved test name: the only archive hits
are the two landed plans that created `remainder_commands.rs` by moving refusals out of
`src/ipc/tests.rs`; no Planned or Done entry splits that module further, and no
`remainder_list_commands` module exists. The unmerged changes touch other files — `feature-2` the
skin color tables (`src/skin/`), the pending `ffa82cc` plan change appends only a
`browse_play_add_tests.rs` split entry to `PLANS.md`, and an unmerged `bugfix-3` branch only
`BUGS*.md` — none edits `src/ipc/`. Out of scope: the media/URL, preset, settings, and search remainders that
stay in `remainder_commands.rs`.

**Size.** About 400 lines of tests and comments moved verbatim, one module doc and declaration, and
three one-line path updates in `docs/invariants.md` — no production code, no test logic, and no
fixture change.

### Move the player-construction and state-driving fixtures out of `src/ui/tests/support.rs` into a focused `player.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/support.rs` (1,137 lines) is the UI suite's shared harness: player
fixtures, request-generation and browse-list fixtures, snapshot asserts, a settings store,
`browse_reply`, the headless-render capture helpers, and the `scroll.rs` and `task.rs`
submodules. One subject inside it is self-contained: the fixtures that build a player over the
stub services and drive it into a starting shape — an empty player, one over an injected audio
backend, one playing a preview or the stepping album, one showing Albums/Playlists/Songs, and the
signed-in, shaded, and window-id shapes. Move that subject verbatim into a new child module
`src/ui/tests/support/player.rs`, beside `scroll.rs` and `task.rs`, keeping every existing
`use support::*;` call site compiling through the parent's re-export. No production code and no
test-body changes.

**Ground truth verified this run.** The subject is three blocks. The first starts at the doc
comment "A fresh player over its own shared state" above `test_player`, immediately after the
closing brace of `assert_reply_dropped_while_stale_or_pending`, and ends at the closing brace of
`player_playing_unrecorded_preview`, immediately before the doc comment above `test_generation`.
In source order it holds `test_player`, `player_with_failing_audio`, `player_with_audio`,
`player_with_recording`, `playing_with_recording`, `player_with_preferences_open`,
`open_preferences`, `player_playing_preview`, and `player_playing_unrecorded_preview`. The second
starts at the doc comment above `player_stepping_from`, immediately after `test_generation`, and
ends at the closing brace of `player_with_window_id`, immediately before the doc comment above
`seed_browse_lists`. It holds `player_stepping_from`, `player_playing_stepping_song`,
`drive_playback_finished`, `record_a_play`, `player_in_albums`, `player_showing_playlists`,
`player_showing_songs`, `signed_in_player_showing_songs`, `shade_with_known_size`, and
`player_with_window_id`. The third is the file's tail: the doc comment above
`signed_in_player_showing_a_saved_lists_songs` through the closing brace of
`signed_in_player_with`, holding those two functions.

The group is closed under its own dependencies apart from two names that stay reachable: the
first block's constructors call each other, the second block's fixtures call `test_player`,
`player_with_audio`, `update`, and `task_output`, and the tail pair calls `signed_in_player_with`,
`numbered_songs`, `saved_playlist`, `sign_in_session`, and `AppleMusicService`. `task_output`
arrives through `support.rs`'s existing `pub(super) use task::*;`, and the rest arrive through
`use super::*;` in a child module, the pattern the sibling `src/settings/file_store/tests/save_merge.rs`
uses. No moved item calls a helper that stays. The staying helpers that call `test_player` —
`assert_toggles_shared_state`, `assert_message_clamps`, `assert_sort_is_a_noop_on_an_unloaded_view`,
`twenty_artists_with_row_ten_selected`, and `play_song_1_then_browse_to_album_2` — reach it
through the parent's new re-export and need no edit. `test_generation` stays between the first and
second blocks; `seed_browse_lists` and the browse-list, snapshot, capture, settings-store, and
`browse_reply` helpers stay after them. `docs/invariants.md` and `docs/usage.md` name no
function-only fixture (grepped), and no code in `src/ui/tests/support/scroll.rs` or
`src/ui/tests/support/task.rs` calls a moved name.

**Approach and files.**

1. Create `src/ui/tests/support/player.rs`: a `//!` doc naming the subject (constructing a player
   over the stub services and driving it into a starting state), then `use super::*;`, then the
   three blocks above in source order with their doc comments, signatures, and bodies unchanged.
   Write each `pub(super)` as `pub(in crate::ui::tests)`, the same scope it had in `support.rs`,
   so the parent re-export reaches `ui::tests`.
2. `src/ui/tests/support.rs`: cut the three blocks, leaving `test_generation` between the first
   and second and `seed_browse_lists` after the second, and ending after `root_view_draws` as it
   does today. Beside the existing `mod scroll;`/`pub(super) use scroll::*;` and
   `mod task;`/`pub(super) use task::*;`, add `mod player;` and `pub(super) use player::*;` before
   the scroll declarations, keeping the one-module-per-line alphabetical order.
3. Nothing else: no production code, no test logic, and no `docs/invariants.md`, `docs/usage.md`,
   or screenshot changes.

**Files touched.** `src/ui/tests/support.rs`, `src/ui/tests/support/player.rs`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/player.rs` defines exactly the twenty-one functions listed above in source
  order, with their doc comments, signatures, and bodies unchanged, and each item keeps its old
  effective visibility, written `pub(in crate::ui::tests)`.
- `src/ui/tests/support.rs` defines none of the twenty-one, still defines `test_generation`,
  `seed_browse_lists`, `assert_browse_lists_empty`, `song_ids`, `song_ids_owned`, `saved_ids`,
  `playback_snapshot`, `browse_snapshot`, `browse_reply`, `MemorySettingsStore`, the capture
  helpers, and its `mod player;`/`pub(super) use player::*;`, `mod scroll;`/`pub(super) use
  scroll::*;`, and `mod task;`/`pub(super) use task::*;` declarations, and its diff removes
  nothing beyond the three moved blocks.
- Every test module and sibling submodule that calls a moved helper compiles without being
  edited: `make check` exits 0, and `make test-one TEST=transport_tests`,
  `make test-one TEST=seek_preview_tests`, `make test-one TEST=saved_list_move_tests`,
  `make test-one TEST=window_tests`, and `make test-one TEST=play_next_tests` each run their tests
  and pass.
- `src/ui/tests/support/scroll.rs`, `src/ui/tests/support/task.rs`, `docs/invariants.md`,
  `docs/usage.md`, production code, the other test modules, the other support helpers, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, `docs/usage.md`, and `src/ui/tests/` for each of the twenty-one names, for
`support/player`, and for `player.rs`: no Planned or pending entry splits these helpers. The
landed `support/task.rs` and `support/scroll.rs` splits moved other helpers and left these in
place, and `PLANS-DONE.md` mentions `test_player` and the other fixtures only in other plans'
prose. The pending browse Play/Add split edits `src/ui/tests/browse_tests.rs`,
`src/ui/tests/mod.rs`, and `docs/invariants.md`; the pending remainder-list split edits `src/ipc/`;
and the pending location plan edits `src/settings/cache/` — none edits `src/ui/tests/support.rs`
or `src/ui/tests/support/`. Out of scope: `test_generation`, `seed_browse_lists`,
`assert_browse_lists_empty`, the list/snapshot/assert helpers, `MemorySettingsStore`,
`browse_reply`, the capture helpers, and the `scroll.rs`/`task.rs` helpers.

**Size.** About 280 lines of fixtures and doc comments moved verbatim, one module doc, one `use`
line, one declaration plus re-export, and a textual visibility rewrite that preserves the moved
items' old scope — no production code, no test logic, and no fixture change.

## Done
