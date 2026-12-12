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

### Move the window-state round-trip and merge tests out of `src/settings/tests.rs` into a focused `window_state.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,883 lines) still mixes eight tests of one subject into its
long list of per-line round-trip tests: the saved geometry and flags of the three windows — the
main window's position, the playlist window's visible/shaded flags and position, the sizes of the
playlist and visualization windows, the visualization window's open flag and position — and the
save-merge behavior of the visualization size. Give that subject its own sibling module so the
window-settings persistence tests sit together. No production code and no test-body changes.

**Ground truth verified this run.** The eight tests form two contiguous blocks in
`src/settings/tests.rs`, with no helper and no local `use` in either block; they call only
`Settings` (`default`, `from_text`, `from_text_with_reports`, `to_text`, the window getters and
setters, and `merged_with`), which the new module can import as
`use super::super::Settings;` the way `src/settings/tests/parse_reports.rs` does.

- Block A is lines 201–267: the `#[test]` above
  `visualization_window_round_trips_and_ignores_malformed_values` through the closing brace of
  `visualization_window_position_round_trips_and_ignores_malformed_values`, including the comment
  above the position test, and stopping before the `#[test]` above
  `always_on_top_round_trips_and_ignores_malformed_values`.
- Block B is lines 1034–1219: the `#[test]` above
  `window_position_round_trips_and_ignores_malformed_values` through the closing brace of
  `merged_with_takes_the_visualization_window_size_this_process_left_alone`, including the comments
  above `playlist_window_state_round_trips_and_ignores_malformed_values`,
  `playlist_window_size_round_trips_and_ignores_malformed_values`,
  `visualization_window_size_round_trips_and_ignores_malformed_values`, and
  `merged_with_keeps_the_visualization_window_size_this_process_changed`, and stopping before the
  `// The title_format=` comment above `title_format_round_trips_and_defaults_to_none`.

The eight tests, in source order, are
`visualization_window_round_trips_and_ignores_malformed_values`,
`visualization_window_position_round_trips_and_ignores_malformed_values`,
`window_position_round_trips_and_ignores_malformed_values`,
`playlist_window_state_round_trips_and_ignores_malformed_values`,
`playlist_window_size_round_trips_and_ignores_malformed_values`,
`visualization_window_size_round_trips_and_ignores_malformed_values`,
`merged_with_keeps_the_visualization_window_size_this_process_changed`, and
`merged_with_takes_the_visualization_window_size_this_process_left_alone`.

**Approach and files.**

1. `src/settings/tests.rs`: cut both blocks verbatim, comments and `#[test]` attributes included.
   The file keeps `panel_visibility_round_trips_and_ignores_malformed_values`,
   `always_on_top_round_trips_and_ignores_malformed_values`,
   `library_view_round_trips_and_ignores_unknown_words`, and every other test. Register
   `mod window_state;` immediately after the existing `mod parse_reports;` at the top.
2. New `src/settings/tests/window_state.rs`: `use super::super::Settings;` followed by block A and
   then block B in that order, matching the sibling `parse_reports.rs` prologue.
3. `docs/invariants.md`: retarget the nine Pinned-by lines that name a moved test and cite
   `src/settings/tests.rs` to cite `src/settings/tests/window_state.rs` instead: the
   `playlist_window_size_round_trips_and_ignores_malformed_values` line; both the
   `playlist_window_state_round_trips_and_ignores_malformed_values` lines; the
   `visualization_window_size_round_trips_and_ignores_malformed_values` line; both the
   `visualization_window_round_trips_and_ignores_malformed_values` lines; both the
   `visualization_window_position_round_trips_and_ignores_malformed_values` lines; and the
   `window_position_round_trips_and_ignores_malformed_values` line. The two `merged_with_*` tests
   carry no pin. Guarantee wording and every other invariant section stay unchanged.

**Acceptance criteria.**

- `src/settings/tests/window_state.rs` defines exactly the eight tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged, and `src/settings/tests.rs` defines none
  of them; the diff removes nothing else from `tests.rs` beyond the two blocks.
- Test discovery lists each moved test once under `settings::tests::window_state` with its original
  leaf name, `make test-one TEST=window_state` runs them from the new home, and the settings
  tests that stay in `tests.rs` still run.
- The nine moved pins resolve to `src/settings/tests/window_state.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by bullet or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `src/settings/tests.rs`, and
`docs/invariants.md`: the landed `parse_reports.rs` split moved different tests out of this file,
no Planned entry and no pending plan touches `src/settings/tests.rs` (the pending ipc plan touches
`src/ipc/tests.rs` and the pending REST plans touch `src/apple_music/`), and no plan moves these
eight. Out of scope: production code, `panel_visibility_round_trips_and_ignores_malformed_values`,
`always_on_top_round_trips_and_ignores_malformed_values`, `library_view_*`, every other
`src/settings/tests.rs` test, and any assertion or wording change.

**Size.** Eight tests across two blocks (about 253 lines) moved verbatim into a new sibling
module, one module registration, and nine documentation retargets — no new production code and no
test logic.

### Move the cache read-guard tests out of `src/settings/cache/tests.rs` into a focused `read_guards.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` (1,521 lines) mixes the cache's write, stamp, locking, report,
and symlink behavior with one self-contained family: the guards that keep `read_level` safe on a
hostile or wedged settings directory — a cache file over the read cap, a non-regular file at the
cache path, and a stalled read that spends the one helper slot. Its sibling
`src/settings/file_store/tests/read_guards.rs` already gives the settings store's read guards their
own module; give the cache's the same. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts with the comment "// Both
cache reads run on the UI thread, and the cache can sit in a …" immediately after the closing
brace of `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write`, and ends at
the closing brace of `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent`,
immediately before the comment above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`.
Three tests in source order: `read_level_refuses_a_cache_file_larger_than_the_cap`,
`read_level_refuses_a_non_regular_cache_file_without_blocking` (carries `#[cfg(unix)]`),
and `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent`.
They define no helper and no module-level `use`; the local `use` statements inside two of the test
bodies (`std::io::Write`, `std::sync::atomic`, `std::time`) travel with their tests. Everything else
they use — `BrowseCache`, `CACHE_FILE_NAME`, `MAX_CACHE_BYTES`, `LEVEL_ARTISTS`, `scratch_dir`, and
the `artists()` fixture — is in scope in the parent `tests` module, and the sibling
`src/settings/file_store/tests/read_guards.rs` shows that a child reaching them through
`use super::*;` compiles.

**Approach and files.**

- `src/settings/cache/tests.rs`: cut from the comment above the first test through the closing brace
  of the third; the file keeps `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write`
  followed by the comment above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`.
- New `src/settings/cache/tests/read_guards.rs`: a `//!` doc naming the three guards (an oversized
  file, a non-regular file at the cache path, and a stalled read past its deadline with the single
  helper slot spent), then `use super::*;`, then the block verbatim with every comment, the
  `#[cfg(unix)]`, `#[test]`, inputs, and assertions unchanged.
- `src/settings/cache/tests.rs`: register `mod read_guards;` as the file's first line, before its
  existing `use` lines, matching `src/settings/file_store/tests.rs`.
- `docs/invariants.md`: retarget the three pinned-by bullets that name a moved test from
  `(in `src/settings/cache/tests.rs`)` to
  `(in `src/settings/cache/tests/read_guards.rs`)`: the
  `read_level_refuses_a_cache_file_larger_than_the_cap`,
  `read_level_refuses_a_non_regular_cache_file_without_blocking`, and
  `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent` bullets. The prose
  citations of `src/settings/cache/tests.rs` name tests that stay
  (`a_cache_link_into_a_group_writable_target_directory_is_refused` and
  `a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write`) and are untouched.

**Acceptance criteria.**

- `src/settings/cache/tests.rs` defines none of the three listed tests and follows
  `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write` with the comment
  above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`;
  `src/settings/cache/tests/read_guards.rs` defines all three with their comments,
  `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged.
- Test discovery lists them under `settings::cache::tests::read_guards`;
  `make test-one TEST=read_guards` runs and passes them; `make check` exits 0.
- The read contracts still hold: a cache file larger than the 16 MiB cap reads as `None`; a FIFO at
  the cache path is refused without waiting for a writer; and a read past its deadline serves no
  rows, a second read while the only helper slot is stuck starts no helper and is refused, and a
  read after the slot frees serves the cached rows.
- The three pinned-by bullets in `docs/invariants.md` cite `src/settings/cache/tests/read_guards.rs`,
  so `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- Production code, `docs/usage.md`, other test modules, and screenshots are unchanged.

**Dedupe and scope.** grep over PLANS.md `## Planned` (the song-resolution plan splits
`src/apple_music/tests/browse_rest.rs`; the playlist-write plan splits
`src/apple_music/rest/tests/library.rs`), the pending plans (the window-state plan splits
`src/settings/tests.rs`), and PLANS-DONE.md (grep for `cache/tests` and `read_level` finds no
finished plan; the done `read_guards.rs` split is in `src/settings/file_store/`, a different file)
finds no entry covering `src/settings/cache/tests.rs`. Out of scope: production code, the write,
stamp, lock, report, and symlink tests that stay, and any assertion or wording change.

**Size.** Three adjacent tests plus their comments (about 130 lines) moved verbatim, one module
registration and three documentation retargets — no production code and no test logic.

## Done

