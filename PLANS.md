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

### Split the `ADD TO LIST` panel handlers and remote appends out of `src/ui/handlers/save_list/append.rs` into an `append/` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/handlers/save_list/append.rs` (508 lines) serves three subjects: opening,
submitting, and closing the `ADD TO LIST` panel; the remote `add-*-to-list` commands; and the
shared local append plus its Apple Music mirror. Keep the parent file for the shared append
core, the Apple Music mirror, and the four id-resolution helpers all routes share, and move the
other two subjects into an `append/` directory: one child for the panel handlers and one for
the remote commands. No handler behavior, signature, doc comment, or test changes.

**Ground truth verified this run.** The file defines exactly these functions, grouped here by
destination (their file order is interleaved). Shared id resolution and append/mirror (keep in
`append.rs`): `selected_song_id`,
`appendable_song_ids`, `selected_saved_list_song_ids`, `selected_group_song_ids`,
`append_song_at`, `append_songs_at`, `append_song_ids_to_saved_list`, `append_into`,
`append_songs_into`, `saved_list_append_synced`, `saved_list_bulk_append_synced`,
`bulk_append_failure_report`, and `append_failure_report`. Panel handlers (move to
`append/panel.rs`): `open_add_to_list`, `open_current_track_add_to_list`, the private
`open_add_to_list_for`, `open_add_all_to_list`, `open_add_list_to_list`,
`open_add_group_to_list`, `add_to_list_name_changed`, `add_to_list_submitted`, and
`close_add_to_list`. Remote commands (move to `append/remote.rs`): `add_selected_to_list`,
`add_current_to_list`, `add_all_to_list`, `add_list_to_list`, and `add_group_to_list`.

Every caller outside the module reaches the public handlers through
`handlers::save_list::<name>`, and `src/ui/handlers/save_list/mod.rs` already declares
`mod append;` and re-exports
`pub(in crate::ui) use self::append::*;`. No caller outside `save_list/mod.rs` names an
`append::` path, so no call site changes. `git grep -n -F 'src/ui/handlers/save_list/append.rs'
-- docs` returns no hit, so this split touches no docs path pin; `docs/invariants.md` names the
handler functions and their guarantees, not the file, and `src/ui/player.rs` names the
`handlers::save_list::append` module, which still exists. The new `append/` directory does not
exist yet, and the parent stays `append.rs` rather than becoming `append/mod.rs`.

**Approach.**

1. Keep `src/ui/handlers/save_list/append.rs` as the parent module. Keep its `use super::*;`
   and `use crate::ui::handlers::browse::showing_song_list;` imports, rewrite its `//!` doc to
   name the two child modules, and leave the shared id-resolution helpers, the append cores,
   the Apple Music mirror functions, and both failure reports in it. Add `mod panel;`,
   `mod remote;`, `pub(in crate::ui) use self::panel::*;`, and
   `pub(in crate::ui) use self::remote::*;` beside the existing imports.
2. Create `src/ui/handlers/save_list/append/panel.rs` with a `//!` doc naming its subject (the
   `ADD TO LIST` panel's open, name-change, submit, and close handlers), `use super::*;`, then
   the nine panel items verbatim. `open_add_to_list_for` stays private; the other eight keep
   `pub(in crate::ui)`.
3. Create `src/ui/handlers/save_list/append/remote.rs` with a `//!` doc naming its subject (the
   remote `add-to-list`, `add-current-to-list`, `add-all-to-list`, `add-list-to-list`, and
   `add-group-to-list` commands), `use super::*;`, then the five command handlers verbatim, each
   keeping `pub(in crate::ui)`.
4. Leave `src/ui/handlers/save_list/mod.rs` unchanged: its existing `mod append;` and
   re-export already carry the parent's glob re-exports of both children. Update `PLANS.md` to
   move this entry to Done when the change is built.

**Files touched.** `src/ui/handlers/save_list/append.rs` (edited),
`src/ui/handlers/save_list/append/panel.rs` (new),
`src/ui/handlers/save_list/append/remote.rs` (new), `PLANS.md`.

**Acceptance criteria.**

- `src/ui/handlers/save_list/append.rs` still exists with the parent item set, and
  `append/panel.rs` and `append/remote.rs` define the exact panel and remote item sets named
  above; no `append/mod.rs` is created. Every moved function keeps its existing doc comment,
  signature, body, and `pub(in crate::ui)` visibility where it had it; `open_add_to_list_for`
  stays private and the four shared id-resolution helpers stay private to the parent. The only
  new lines are the two child `//!` docs, the module declarations and re-exports, and any
  imports the children need.
- With the panel open on a selected `Songs` row, submitting a saved list's name still appends
  that row's id and closes and clears the panel; the remote `add-*-to-list` commands still
  append with the panel left closed; a mirrored append still schedules its one Apple Music
  request and a failure still logs and resyncs. These are the existing tests' outcomes, with no
  test body changed.
- `src/ui/handlers/save_list/mod.rs` is unchanged, and every existing
  `handlers::save_list::<name>` call site in `src/ui/mod.rs`,
  `src/ui/handlers/window/main_window.rs`, `src/ui/handlers/browse/fetch.rs`, and the UI tests
  resolves without edits.
- `make check` exits 0. `make test-one TEST=the_add_to_list_row_opens_the_panel_for_the_selected_song`,
  `make test-one TEST=add_all_to_list_remote_schedules_one_bulk_remote_append_and_none_signed_out`,
  `make test-one TEST=add_current_to_list_remote_appends_the_current_id_with_the_panel_closed`,
  `make test-one TEST=add_group_to_list_remote_appends_the_selected_groups_ids_with_the_panel_closed`,
  and `make test-one TEST=add_list_to_list_submitted_sends_one_bulk_append_for_a_mirrored_target`
  each run their tests and pass.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `save_list/append`, `append/panel`, `append/remote`, and `split` near `ADD TO LIST`:
no Planned, pending, or finished entry splits this file. The finished append entries add
handlers or extract a shared helper; the pending Jump to File plan touches
`src/ui/views/jump_file.rs`, and the in-flight assertions plan touches
`src/ui/tests/support.rs`, so neither overlaps this file. Out of scope: moving the already
separate test modules, changing any handler behavior, and editing `docs/invariants.md`, whose
saved-list guarantees and test pins stay true.

**Size.** About 260 lines move unchanged into the two child files (nine panel handlers and five
remote commands with their docs); `append.rs` keeps roughly 250 lines of shared helpers, append
cores, and mirroring. The only new lines are the two child `//!` docs, the module declarations
and re-exports, and any imports the children need. No production logic, test body, or docs
claim changes.

## Done
