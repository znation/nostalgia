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

### Move the remaining save-merge and render-reuse tests out of `src/settings/file_store/tests.rs` into the existing `save_merge.rs` module (planned 2026-12-12 by the plan role)

**Goal.** The finished `save_merge.rs` split moved nine tests about two stores changing one file,
but deliberately left the five tests that finish that subject in the parent
`src/settings/file_store/tests.rs`: the last-played URL merging as another field, reusing the
unchanged render, skipping the merge when the file still holds this store's own write, merging
again after another store rewrites it, and rendering the merged snapshot when a real merge
happens. Move those five into `src/settings/file_store/tests/save_merge.rs` so every save-merge
guarantee reads in one module. No production code and no test-body changes beyond the
module-relative path below.

**Ground truth verified this run.** The five tests are the file's tail. The block starts at the
comment "// The last-played URL is one of the fields a save merges with the file, like"
immediately after the closing brace of
`file_store_recovers_when_the_settings_directory_cannot_be_created`, and runs to the end of the
file. In source order it holds
`a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded`,
`a_save_with_nothing_to_merge_renders_the_snapshot_once`,
`a_save_whose_file_still_holds_this_stores_write_skips_the_merge`,
`a_save_after_another_store_rewrote_the_file_merges_again`, and
`a_save_that_merges_another_store_renders_the_merged_snapshot`. The block defines no helper and
has no module-level or body-local `use`. `Settings`, `FileStore`, and `scratch_dir` reach a child
module through `use super::*;`, which `save_merge.rs` already has. The two tests
`a_save_whose_file_still_holds_this_stores_write_skips_the_merge` and
`a_save_after_another_store_rewrote_the_file_merges_again` each call `super::merge_count()`
twice; in `src/settings/file_store/tests.rs` that names the `pub(super)` `merge_count` defined in
`src/settings/file_store.rs`, while from `tests::save_merge` the same item is
`super::super::merge_count()`. `crate::settings::text::render_count()` is absolute and needs no
change. `src/settings/file_store/tests/save_merge.rs` currently ends with the closing brace of
`a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone`.

**Approach and files.**

1. `src/settings/file_store/tests/save_merge.rs`: append the five tests after the closing brace
   of `a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone`, with their comments,
   `#[test]` attributes, signatures, and bodies unchanged except that the four
   `super::merge_count()` calls become `super::super::merge_count()`. Extend the `//!` doc so it
   also names the last-played URL field, reusing an unchanged render, and skipping the merge for
   this store's own last write.
2. `src/settings/file_store/tests.rs`: cut the block from the comment above
   `a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded` through the end
   of the file, so the file ends after the closing brace of
   `file_store_recovers_when_the_settings_directory_cannot_be_created`. No `mod` declaration
   changes; `mod save_merge;` already exists.
3. `docs/invariants.md`: in the merge paragraph, retarget the sentence citing
   `a_save_with_nothing_to_merge_renders_the_snapshot_once` and
   `a_save_that_merges_another_store_renders_the_merged_snapshot` from
   `src/settings/file_store/tests.rs` to `src/settings/file_store/tests/save_merge.rs`, and
   retarget the sentence citing `a_save_whose_file_still_holds_this_stores_write_skips_the_merge`
   and `a_save_after_another_store_rewrote_the_file_merges_again` the same way. The
   last-played-URL sentence cites its test without a path; leave it and the guarantee wording
   unchanged. No Pinned-by bullet names any of the five tests, so none needs a new path.

**Files touched.** `src/settings/file_store/tests.rs`,
`src/settings/file_store/tests/save_merge.rs`, `docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/settings/file_store/tests/save_merge.rs` defines the five tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged apart from the four
  `super::super::merge_count()` paths, and `src/settings/file_store/tests.rs` defines none of
  them and now ends after `file_store_recovers_when_the_settings_directory_cannot_be_created`;
  its diff removes nothing else.
- Test discovery lists each moved test once under `settings::file_store::tests::save_merge` with
  its original leaf name; `make test-one TEST=save_merge` runs them and passes, and the tests
  left in `src/settings/file_store/tests.rs` still run under `make test-one TEST=file_store`.
- Behavior is unchanged: a last-played URL one store records survives another store's later
  save beside that store's balance change; a second identical save renders the snapshot once;
  a save over the store's own unchanged file skips the merge and still writes a changed volume;
  after another store rewrites the file, the next save merges and keeps both players' changes;
  and a save merging a newer value renders first and merged snapshots and keeps both values.
- Both retargeted prose citations in `docs/invariants.md` name
  `src/settings/file_store/tests/save_merge.rs`; the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; `make check` exits 0; production
  code, `docs/usage.md`, the other `file_store` test modules, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/settings/file_store/` for the five test names and `save_merge`:
no Planned or pending entry moves these tests, and the finished `save_merge.rs` plan lists them
only as staying merge tests (its "Out of scope"), so this move continues that subject rather
than repeating it. The in-flight changes edit `src/settings/cache/tests.rs`, `src/ipc/tests/`,
and `src/ui/tests/support.rs`; none edits `src/settings/file_store/tests.rs` or its child
modules. Out of scope: production code, the already-split
`path_resolution.rs`/`privacy.rs`/`read_guards.rs`/`report_text.rs` modules, every other test in
`tests.rs`, `varied_settings`, and any assertion or wording change.

**Size.** About 158 lines of tests and comments moved verbatim, four module-relative path
rewrites, one module-doc sentence, and two prose path swaps in the invariants — no production
code and no test logic.

## Done
