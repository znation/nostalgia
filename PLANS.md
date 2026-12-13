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
