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

### Move the saved-list settings tests out of `src/settings/tests.rs` into a focused `saved_lists.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,494 lines) still mixes the whole settings round-trip suite —
every seeded field, the equalizer curves, the bookmark and note lines, the window state — with the
saved-list file format. Four adjacent tests cover that format: the repeated `user_playlist=` lines
and their round-trip, the `user_playlist_remote=` ids that follow them, the id cap that trims a
corrupted line, and a player-sized list surviving whole. Move them verbatim into a sibling module
so the saved-list parse and write contract reads in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment line
"// The saved song lists are a repeated `user_playlist=` line: every" — the second paragraph of the
comment above `user_playlist_lines_round_trip_and_skip_the_malformed_ones`; the paragraph before it
(the saved `eq_custom_preset=` curves) describes tests that stay. It ends at the closing brace of
`a_player_sized_user_playlist_survives_the_parse`, immediately before the comment "// The signed-out
Recently Played list is one `recently_played=` line of". The four tests in source order are
`user_playlist_lines_round_trip_and_skip_the_malformed_ones`,
`user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones`,
`a_bloated_user_playlist_line_keeps_only_the_leading_ids`, and
`a_player_sized_user_playlist_survives_the_parse` (about 131 lines with their comments). They use
only `Settings` and `text::SAVED_PLAYLIST_ID_LIMIT`, which the parent reaches through its own
`use super::*;` and the child reaches through `use super::*;`.

**Approach and files.**

1. `src/settings/tests.rs`: cut that contiguous block, comments, `#[test]` attributes, and bodies
   verbatim. The file then goes from the saved-curves comment straight to the blank line before the
   Recently Played comment.
2. New `src/settings/tests/saved_lists.rs`: a `//!` doc naming the coverage (the `user_playlist=`
   lines, the `user_playlist_remote=` ids, the id cap, and a player-sized list), then
   `use super::*;`, then the moved block verbatim in source order — the same shape as the sibling
   `line_breaks.rs` and `parse_reports.rs`.
3. `src/settings/tests.rs`: register `mod saved_lists;` among the declarations at the top, after
   `mod parse_reports;` and before `mod window_state;`.
4. `docs/invariants.md`: retarget the four pins for these test names, under the settings file-format
   section, from `src/settings/tests.rs` to `src/settings/tests/saved_lists.rs`. The test names are
   unchanged, so the pinned guarantees and the doc comment in `src/settings/text/mod.rs` that names
   two of them need no edit.
5. `docs/usage.md` and the screenshots: unchanged — nothing visible to the player changes.

**Acceptance criteria.**

- `src/settings/tests/saved_lists.rs` defines exactly those four tests with their comments, names,
  inputs, and assertions unchanged, and `src/settings/tests.rs` defines none of them; the diff
  removes nothing beyond the block and its separating blank line.
- `src/settings/tests.rs` declares `mod saved_lists;` after `mod parse_reports;`.
- Test discovery lists the four under `settings::tests::saved_lists::` with their original leaf
  names, and they pass.
- `docs/invariants.md` carries each of the four bullets with the path `src/settings/tests/saved_lists.rs`
  and no bullet still points one of them at `src/settings/tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** `src/settings/tests/saved_lists.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `docs/`, and `src/settings/` for the four test names and `saved_lists`: the only
hits are the tests themselves, their `docs/invariants.md` pins, and the `src/settings/text/mod.rs`
doc comment; no plan moves them. The just-merged `line_breaks.rs` split moved the line-break writer
tests, a different block, and no pending plan edits `src/settings/tests.rs`. Out of scope:
production code, the test bodies, the three Recently Played tests that follow the block, the
bookmark and note line tests, and the equalizer-curve tests whose comment paragraph stays.

**Size.** About 131 lines moved verbatim, one module doc and declaration, and four documentation
path retargets — no production code, no test logic, and no fixture or helper change.

### Move the cache-clear tests out of `src/settings/cache/tests.rs` into a focused `clear.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` (1,158 lines) still mixes the level round-trip, clearing the
cache, the write cap and unreadable-file guards, the warm-cache skip, and the snapshot merge. Three
adjacent tests pin one subject — clearing the cache: the published empty file and the dropped
in-memory snapshot, another player's stale snapshot being invalidated, and the clear waiting for a
writer's cross-process lock before it publishes. Move them verbatim into a sibling module so the
clear contract reads in one place. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// A clear
publishes an empty file and drops this process's in-memory snapshot:" above
`clear_empties_the_file_and_the_in_memory_levels`, the paragraph that follows the closing brace of
`a_written_level_reads_back_through_the_same_key`. It ends at the closing brace of
`a_clear_waits_for_the_cache_lock_before_publishing`, immediately before the `#[test]` for
`the_cache_file_sits_beside_the_settings_file_and_carries_every_level`. The three tests in source
order are `clear_empties_the_file_and_the_in_memory_levels`,
`a_clear_invalidates_another_players_in_memory_snapshot`, and
`a_clear_waits_for_the_cache_lock_before_publishing` (about 130 lines with their comments; the last
carries `#[cfg(unix)]` and imports `super::lock::CacheLock`, `mpsc`, and `Duration`/`Instant` inside
its body). They use `BrowseCache`, `CACHE_FILE_NAME`, `LEVEL_ARTISTS`, `LEVEL_SONGS`, `artists`,
`songs`, `sample_album`, and `scratch_dir`, all of which the parent reaches through its own imports
and fixtures and a child reaches through `use super::*;`, as the sibling `read_guards.rs` and
`writer_queue.rs` already do.

**Approach and files.**

1. `src/settings/cache/tests.rs`: cut that contiguous block, comments, `#[cfg(unix)]`, `#[test]`,
   and bodies verbatim. The file then goes from the closing brace of
   `a_written_level_reads_back_through_the_same_key` straight to the `#[test]` for
   `the_cache_file_sits_beside_the_settings_file_and_carries_every_level`.
2. Create `src/settings/cache/tests/clear.rs`: a `//!` doc naming the subject (the empty file and
   dropped snapshot, the other player's invalidated snapshot, and the wait for the writer's lock),
   then `use super::*;`, then the cut block in source order — the same shape as the sibling
   modules.
3. `src/settings/cache/tests.rs`: register `mod clear;` among the declarations at the top, before
   `mod read_guards;`, keeping the list alphabetical.
4. `docs/invariants.md`: retarget the three `(in `src/settings/cache/tests.rs`)` Pinned-by bullets
   naming these tests, under the `## Offline browse cache` section, to
   `src/settings/cache/tests/clear.rs`. They are the bullets for the three tests above; the
   `cache_clear_lock_failure_report_*` and other report pins keep `src/settings/cache/tests.rs`,
   and no prose citation in that section names a moved test. No guarantee wording changes, and
   nothing visible to the player changes, so `docs/usage.md` and the `winamp-screenshots/`
   comparison do not apply.

**Acceptance criteria.**

- `src/settings/cache/tests/clear.rs` defines exactly the three tests above with their comments,
  `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged; `src/settings/cache/tests.rs`
  defines none of them, and its diff removes nothing beyond the block and a separating blank line.
- `src/settings/cache/tests.rs` declares `mod clear;` before `mod read_guards;`.
- Test discovery lists the three under `settings::cache::tests::clear` with their original leaf
  names; `make test-one TEST=clear` runs and passes; the tests that stay, including
  `a_written_level_reads_back_through_the_same_key` and
  `the_cache_file_sits_beside_the_settings_file_and_carries_every_level`, still run.
- Behavior is unchanged: a clear publishes `{}` and a subsequent read of the cleared level returns
  nothing, and a later write publishes only its own level; a second cache holding the level from
  before the clear does not restore it on its next write; while a writer holds the cache lock the
  clear publishes nothing, and it publishes `{}` once the lock is released.
- Each of the three Pinned-by bullets cites `src/settings/cache/tests/clear.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/settings/cache/tests/clear.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, and `docs/` for the three test names and `cache/tests/clear`: the only hits are
`docs/invariants.md`'s three pins and the finished `writer_queue.rs` entry, which moves the queued
clear and write tests and explicitly leaves
`a_clear_waits_for_the_cache_lock_before_publishing` in `src/settings/cache/tests.rs`. The Planned
entries split `src/audio/tests/sources.rs` and `src/settings/tests.rs`, and the unmerged launch
plan splits `src/ui/tests/window_tests.rs`; none edits `src/settings/cache/tests.rs`. Out of scope:
production code, the queued-clear and queued-write tests in `tests/writer_queue.rs`, the read-guard
tests, the warm-cache and unchanged-level tests, the write-cap and unreadable-file tests, the
report tests, and the snapshot merge tests that follow.

**Size.** About 130 lines moved verbatim, one module doc and declaration, and three documentation
path retargets — no production code, no test logic, and no fixture or helper change.

### Move the launch-position and monitor-clamp tests out of `src/ui/tests/window_tests.rs` into a focused `launch_position_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/window_tests.rs` (992 lines) still mixes window-id resolution, saved
position and size adoption, launch-position clamping, close requests, panel toggles, and shade.
Seven adjacent tests pin one subject: the saved point a window opens at. Three cover the per-window
entry points — `launch_position` for the main window, `playlist_launch_position`, and
`visualization_launch_position` — each asserting a saved point becomes an iced clamping position
and no saved point opens at the default, and four cover `clamp_into_monitor`: an in-bounds point
passes through, each axis clamps independently, a negative coordinate snaps to zero, and a monitor
smaller than the window pins the point at the origin. Move them verbatim into a new sibling module
so the launch contract reads in one place. No production code and no test-body changes.

**Dedupe and scope.** `src/ui/tests/launch_position_tests.rs` does not exist, and no Planned entry,
pending change, or archived plan splits these tests: the pending splits edit
`src/apple_music/tests/browse_rest.rs`, `src/settings/tests.rs`, and
`src/audio/tests/sources.rs`/`src/audio/tests/mod.rs`; the archived `window_tests.rs` splits took
Always On Top, the playlist window's open/close, window shade, and deferred quit; and a grep of
PLANS.md, PLANS-DONE.md, and the invariants for `launch_position_tests`, `clamp_into_monitor`, and
`launch_position_clamps` finds only feature history, no split. The add-list split merged
(`07a778e0d`), so `src/ui/tests/mod.rs` has no unmerged owner. Out of scope: production code, the
rest of `window_tests.rs` (including `saved_playlist_window_state_is_adopted_at_boot`, which stays),
and the `test_player` fixture in `src/ui/tests/mod.rs`.

**Ground truth verified this run.** The seven tests form one contiguous block: it starts at the
`#[test]` immediately before `visualization_launch_position_clamps_the_saved_point_or_uses_the_default`
(after the closing brace of `saved_playlist_window_state_is_adopted_at_boot`) and ends at the closing
brace of `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero`, immediately before the
`#[test]` of `window_id_resolved_stores_the_window_id` — 129 lines. In source order:
`visualization_launch_position_clamps_the_saved_point_or_uses_the_default`,
`playlist_launch_position_clamps_the_saved_point_or_uses_the_default`,
`launch_position_clamps_the_saved_point_or_uses_the_default`,
`clamp_into_monitor_passes_an_in_bounds_point_through`,
`clamp_into_monitor_snaps_points_beyond_each_edge_independently`,
`clamp_into_monitor_snaps_a_negative_coordinate_to_zero`, and
`clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero`. Each test imports its handler
function with an in-body `use crate::ui::handlers::window::…`, and otherwise uses only `iced`, all of
which the new child reaches through `use super::*;`.

**Approach and files.**

1. Create `src/ui/tests/launch_position_tests.rs` with a `//!` module doc naming the coverage (the
   main, playlist, and visualization launch positions and the shared monitor clamp), a blank line,
   then `use super::*;`, then the seven tests and their comments and in-body imports verbatim.
2. Delete that block from `src/ui/tests/window_tests.rs`, leaving the closing brace of
   `saved_playlist_window_state_is_adopted_at_boot` directly followed by
   `window_id_resolved_stores_the_window_id`.
3. Register `mod launch_position_tests;` in `src/ui/tests/mod.rs` between `mod jump_time_tests;`
   and `mod library_view_tests;`, keeping the list alphabetical.
4. In `docs/invariants.md`, retarget the seven `Pinned by` bullets for the moved tests —
   `playlist_launch_position_clamps_the_saved_point_or_uses_the_default`,
   `visualization_launch_position_clamps_the_saved_point_or_uses_the_default`,
   `launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
   `clamp_into_monitor_…` tests — from `src/ui/tests/window_tests.rs` to
   `src/ui/tests/launch_position_tests.rs`, leaving the `saved_playlist_window_state_is_adopted_at_boot`
   bullets on `src/ui/tests/window_tests.rs`. No guarantee wording changes; nothing visible to the
   player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- The new module defines all seven tests above with their original bodies, comments, and in-body
  imports, and `src/ui/tests/window_tests.rs` defines none of them; the block moves verbatim.
- `src/ui/tests/mod.rs` declares `mod launch_position_tests;` between `mod jump_time_tests;` and
  `mod library_view_tests;`.
- Test discovery lists the seven under `ui::tests::launch_position_tests::` with their leaf names,
  and they pass.
- The seven invariant bullets cite `src/ui/tests/launch_position_tests.rs` and the
  `saved_playlist_window_state_is_adopted_at_boot` bullets still cite
  `src/ui/tests/window_tests.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining `window_tests.rs` tests, and
  screenshots are unchanged.

**Size.** About 129 lines moved verbatim, one module doc and declaration, and seven documentation
retargets — no production code, no test logic, and no fixture change.

## Done
