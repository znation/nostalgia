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

### Move the shared state-assertion helpers out of `src/ui/tests/support.rs` into a focused `assertions.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/support.rs` (394 lines) is the UI suite's shared harness. After the
capture, player, scroll, task, browse-lists, and fetch cuts it still defines eight `assert_*`
helpers that drive `update` messages and compare the resulting player and `AppState` state,
scattered among its module plumbing and its staying fixtures. Move those eight verbatim into a
new sibling `src/ui/tests/support/assertions.rs`, leaving the parent with its module
declarations, re-exports, and the remaining fixtures and flows. No production code, test body,
or assertion logic changes.

**Ground truth verified this run.** The eight items, with their preceding `///` docs, are
`assert_curve_applied`, `assert_reply_dropped_while_stale_or_pending`, `assert_view`,
`assert_toggles_shared_state`, `assert_message_clamps`,
`assert_entering_a_level_clears_the_child_list`, `assert_repeat_wraps_at_the_edge`, and
`assert_sort_is_a_noop_on_an_unloaded_view`. They are interleaved with staying items
(`test_generation` and `playback_snapshot` sit between the first two and `assert_view`;
`MemorySettingsStore`, `root_scrollable_ids`, and `TITLE_BAR_WINDOW_ACTIONS` sit between other
pairs), so this is a scatter of eight items, not one contiguous block.

Three moved helpers call helpers that stay behind: `assert_reply_dropped_while_stale_or_pending`
calls `play_song_1_then_browse_to_album_2`, `assert_repeat_wraps_at_the_edge` calls
`player_stepping_from` and `assert_track_selected`, and
`assert_entering_a_level_clears_the_child_list` calls `assert_no_task`. The first stays in
`support.rs`; the other two are re-exported there from `player.rs` and `task.rs`, so the new
module's `use super::*;` sees all three, the same way the existing submodules see parent items.
No file outside `src/ui/tests/support.rs` names any of the eight through a `support::<name>`
path; every caller reaches them through `use support::*` or `use super::support::*`, so the
parent's re-export keeps every call site unchanged. `auto_preset_tests.rs` defines its own local
`assert_curve_applied`; that copy is separate and is not touched.

**Approach.**

1. Create `src/ui/tests/support/assertions.rs` with a `//!` doc naming its subject (shared
   multi-step assertions that drive `update` messages and compare resulting state; task-driving
   and scheduling assertions stay in `task.rs`), then `use super::*;`, then the eight functions
   and their docs verbatim, each visible as `pub(in crate::ui::tests)` — what `pub(super)` means
   from the parent, and what the sibling submodules use.
2. In `src/ui/tests/support.rs`, add `mod assertions;` and `pub(super) use assertions::*;` beside
   the other module pairs (after the `mod fetch;` pair), and remove the eight functions with
   their doc comments. Everything else stays byte-for-byte.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/tests/support/assertions.rs` (new), `src/ui/tests/support.rs`,
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/assertions.rs` defines exactly those eight functions, each with its
  existing doc comment, signature, body, and `pub(in crate::ui::tests)` visibility;
  `src/ui/tests/support.rs` defines none of them and declares the module with
  `pub(super) use assertions::*;`.
- The staying items — `PlaybackSnapshot`, `test_generation`, `playback_snapshot`,
  `MemorySettingsStore` and its impls, `root_scrollable_ids`, `TITLE_BAR_WINDOW_ACTIONS`,
  `ROW`/`PAD`, `play_song_1_then_browse_to_album_2`,
  `construct_view_in_every_browse_view`, `known_track`, and `seed_current_title` — remain in
  `src/ui/tests/support.rs` unchanged, and every existing `use support::*` call site still
  resolves.
- The diff changes no other file in `src/` or `docs/`, and no test body changes;
  `git grep -n -F 'src/ui/tests/support.rs' -- ':!PLANS*' ':!BUGS*'` returns no hit.
- `make check` exits 0; `make test-one TEST=browse_navigation` (level-clearing assert),
  `make test-one TEST=sort_with_an_empty_or_loading_list_is_a_noop` (sort-noop assert),
  `make test-one TEST=next_track_follows_the_shared_repeat_flag` (repeat-wrap assert), and
  `make test-one TEST=mixer` (curve, toggle, and clamp asserts) each run their tests and pass.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for the eight names, `support/assertions`, and `assertions.rs`: no Planned, pending, or
finished entry moves these helpers, and no such submodule exists. The landed `browse_lists` and
`fetch` splits name every one of these eight as out of scope, so this is the deferred next cut of
one subject, not a repeated move. The pending failing-audio plan touches `src/test_support/`; the
merged Preferences split touches `src/ui/tests/preferences_*`; neither edits
`src/ui/tests/support.rs`. Out of scope: the staying items listed above, and the small remaining
fixtures-and-flows residual, which a later cut can take.

**Size.** About 160 lines of assertion code and doc comments move verbatim, plus one `//!` module
doc, one `use super::*;`, one declaration and re-export, and eight visibility markers — no
production code and no assertion logic change.

### Split the Jump to File match engine out of `src/ui/views/jump_file.rs` into a focused `matching.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/jump_file.rs` (595 lines) mixes two subjects: the pure match engine
(title filtering, its lowercased-title cache, and the cached `MatchCache` of match indices and
labels) and the overlay view that lays those matches out. Move the match engine verbatim into a
new sibling `src/ui/views/jump_file/matching.rs`, leaving the view and the test-visible build
counters in the parent. No production behavior, test body, or wording changes.

**Ground truth verified this run.** The engine items are `jump_file_matches`,
`lowercase_titles`, `jump_file_matches_lower`, the three test-only thread locals `FILTER_RUNS`,
`TITLE_CHECKS`, and `LOWERCASE_TITLE_RUNS` with `filter_run_count`, `title_check_count`, and
`lowercase_title_run_count`, and `MatchCache`/`MatchCacheKey` with their impls. Everything else
stays in the parent: the seven `JUMP_FILE_*` constants, `jump_file_highlighted`,
`jump_file_row_label`, `jump_file_row_style`, the three view build counters and their accessors
(`MATCH_LIST_BUILDS`, `MATCH_ROW_BUILDS`, `LABEL_BUILDS`), `MatchListKey`, `query_hash`,
`RowLabel`, `MatchRowKey`, `match_row`, `match_rows`, and `view_jump_file_overlay`.

Two intra-doc links in the moved text name items that stay in the parent: the `MatchCache` doc
cites `MatchListKey` and `LazyRow`. Retarget them to `[`MatchListKey`](super::MatchListKey)` and
`[`LazyRow`](super::LazyRow)` so `cargo doc` still resolves them; the other moved links
(`MatchCache`, `jump_file_matches`) stay inside the new module. `MatchCache::cache_labels` calls
`jump_file_row_label`, which stays in the parent, so call it as `super::jump_file_row_label`.

Callers never name the source path: `git grep -n -F 'src/ui/views/jump_file.rs' -- ':!PLANS*'
':!BUGS*'` returns no hit. The test module imports the moved names from
`super::super::jump_file::{...}` (`src/ui/views/tests/jump_file.rs`) and
`src/ui/views/mod.rs` re-exports `MatchCache` and `filter_run_count` from `jump_file::`; both
keep resolving through the parent's glob re-export. `src/ui/views/tests/mod.rs` declares `mod
jump_file;`, and no directory `src/ui/views/jump_file/` exists yet.

**Approach.**

1. Create `src/ui/views/jump_file/matching.rs`: a `//!` doc naming the subject (the title filter,
   its lowercased-title cache, and the cached match list behind the Jump to File panel), imports
   `std::cell::Cell`, `std::rc::Rc`, `std::sync::Arc`, and `crate::ui::CurrentView`, then the
   engine items and their docs, keeping each item's existing visibility (`pub(crate)` for
   `jump_file_matches`, the counters' accessors, and `MatchCache`; private for
   `lowercase_titles`, `jump_file_matches_lower`, and `MatchCacheKey`). Apply the two doc-link
   and one call-path retargets above.
2. In `src/ui/views/jump_file.rs`, add `mod matching;` and `pub(crate) use matching::*;` after
   the existing imports, remove the engine items, and narrow its `crate::ui` import to the names
   the view still uses (`Message`, `style`, `theme`). Keep the `Cell`/`Rc`/`Arc` imports the
   view still needs. Everything else stays in place.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/views/jump_file/matching.rs` (new), `src/ui/views/jump_file.rs`,
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/views/jump_file/matching.rs` defines exactly the engine items listed above with their
  doc comments, signatures, bodies, and visibility otherwise unchanged;
  `src/ui/views/jump_file.rs` defines none of them and declares `mod matching;` with
  `pub(crate) use matching::*;`.
- Every existing caller still resolves through `jump_file::` and the `src/ui/views/mod.rs`
  re-exports: `make test-one TEST=jump_file` runs the Jump to File view and handler tests and
  they pass, including a cache test (`a_current_match_cache_saves_the_view_from_filtering_again`)
  and a view test (`the_match_list_reuses_its_rows_until_the_filter_or_highlight_changes`).
- `make check` exits 0, including `cargo doc`, so the retargeted intra-doc links resolve.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, settings, or playback code
  changes; `git grep -n -F 'src/ui/views/jump_file.rs' -- ':!PLANS*' ':!BUGS*'` still returns no
  hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `jump_file/matching`, `matching.rs`, `jump_file_matches`, `MatchCache`, and
`src/ui/views/jump_file.rs`: no Planned, pending, or finished entry splits this module, and no
file or doc names the new module. The pending failing-audio and state-assertion plans edit
`src/test_support/` and `src/ui/tests/support.rs`; neither touches `src/ui/views/`. Out of scope:
the view items and build counters listed above, which stay in `jump_file.rs`.

**Size.** About 250 lines of engine code and doc comments move, plus one `//!` module doc, one
`mod` declaration and re-export, two intra-doc-link retargets, one `super::` call path, and the
import changes for both files — no production logic change.

## Done
