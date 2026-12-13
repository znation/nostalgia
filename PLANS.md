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

### Move the shared Apple Music test fixtures out of `src/apple_music/tests/mod.rs` into a focused `fixtures.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/mod.rs` still mixes its import block and `mod` declarations with
one contiguous bank of shared fixtures and no test: the service constructors, the playback-state
assertions, the fake audio backends, and the REST song/envelope and signed-in-service builders.
Every sibling test module reaches them through the parent's `use super::*;`. Move the whole bank
verbatim into a new sibling `src/apple_music/tests/fixtures.rs`, leaving the parent as its imports
plus the `mod` declarations. No production code and no test body changes.

**Ground truth verified this run.** The bank starts at `fn test_service` immediately after the
imports and ends at `fn signed_in_service` immediately before `mod validation;`, so it is one
contiguous cut, not an interleaved set. The 25 items, in source order, are `test_service`,
`test_service_with_reporter`, `test_service_with_state`, `service_with_song_1_playing`,
`assert_playback_state`, `assert_transport_mode`, `service_with_audio`,
`service_with_preview_playing`, the `RecordingService` type alias, `recording_service`,
`recording_service_with_preview`, `GatedAudio`, `RejectedCommand`, `RejectingAudio`,
`assert_blank_id_rejected`, `assert_control_character_id_rejected`, the constants `REST_SONG_ID`,
`REST_SONG_TITLE`, `REST_SONG_ARTIST`, `rest_song`, `rest_song_json`, `rest_song_data`,
`rest_search_song_data`, `signed_in_service_with_session`, and `signed_in_service`.

Because the fixtures are consumed by sibling modules through the parent's glob, each moved
top-level item becomes `pub(in crate::apple_music::tests)`, and the parent re-exports the module:
`mod fixtures;` followed by `pub(in crate::apple_music::tests) use fixtures::*;`. This is the
test-root `mod.rs` pattern already used by the sibling split plans; a `pub(super) use` widens past
the items and re-exports nothing.

Sibling references that fix the visibility:

- `GatedAudio` is built with a struct literal in `transport.rs`
  (`concurrent_toggles_serialize_on_the_transport_lock`) and its `calls()` result is asserted
there, so its fields `calls`, `entered`, `release` and its method `calls` need
  `pub(in crate::apple_music::tests)`.
- `RejectingAudio` is built via `RejectingAudio::new(...)` in `play_track.rs`, `play_url.rs`, and
  `transport.rs`, and `calls()` is asserted in `play_track.rs`; `new` and `calls` need the same
  visibility, while its fields and `check` stay private.
- `RejectedCommand` variants are named from those three modules, so the enum carries the
  visibility and its variants inherit it.
- Every other moved function, constant, and type alias is named from at least one sibling module,
  except `RecordingService`, which is only the return type of the moved `recording_service` and
  `recording_service_with_preview`; marking it the same way keeps the moved bank uniform.

**Approach and files.**

1. Create `src/apple_music/tests/fixtures.rs`: a `//!` doc naming the subject (shared service
   constructors, fake audio backends, playback-state assertions, REST song builders, and
   signed-in service builders), then `use super::*;`, then the bank in source order with bodies,
   doc comments, signatures, derives, and trait impls unchanged; add only the visibility prefixes
   above.
2. `src/apple_music/tests/mod.rs`: cut the bank from `fn test_service` through `fn signed_in_service`,
   leaving the imports and the `mod` group untouched; add `mod fixtures;` immediately before
   `mod validation;`, with `pub(in crate::apple_music::tests) use fixtures::*;` on the next line.
3. `PLANS.md`: move this entry to Done when the change is built.

No import is removed from the parent: each name in its import block is still used by a sibling
module or by the moved fixtures. `record_call` is used only inside the moved
`GatedAudio`/`RejectingAudio` impls, and `fixtures.rs` resolves it through its `use super::*;`,
which inherits the parent's imports.

**Files touched.** `src/apple_music/tests/fixtures.rs` (new), `src/apple_music/tests/mod.rs`,
`PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/tests/fixtures.rs` defines exactly the 25 items listed above, with their doc
  comments, signatures, bodies, derives, and trait impls otherwise unchanged; only the stated
  visibility prefixes differ.
- `src/apple_music/tests/mod.rs` defines none of the 25; after its imports it adds only
  `mod fixtures;`, the re-export line, and the existing `mod` list; its diff removes only the bank.
- `git grep -n -F 'src/apple_music/tests/mod.rs' -- ':!PLANS*' ':!BUGS*' ':!src/apple_music/tests/mod.rs'`
  returns no hit, so the staged-tree moved-source check has nothing stale to flag; no moved helper
  name appears in `docs/` (grepped each name), and `docs/invariants.md` pins test functions, not
  these helpers, so it needs no edit.
- `make check` exits 0; `make test-one TEST=transport`, `make test-one TEST=play_track`, and
  `make test-one TEST=play_url` each run their tests and pass.
- No production code, `docs/usage.md`, screenshots, or the body of any test changes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`fixtures.rs`, `apple_music/tests/mod.rs`, and the moved names: no Planned, pending, or finished
entry moves this bank. The finished Apple Music browse splits moved test functions out of the
browse modules, not fixtures; the pending recording-player plan edits `src/audio/tests/mod.rs`
only. Neither overlaps this file. Out of scope: carving the bank into several modules; that would
add re-export plumbing for no behavioral gain.

### Move the browse-fetch reply helpers out of `src/ui/tests/support.rs` into a focused `fetch.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/support.rs` (522 lines) is the UI suite's shared harness. The five
submodules `browse_lists`, `capture`, `player`, `scroll`, and `task` have each taken one subject;
the parent still holds, among unrelated presentation and startup helpers, the family that drives a
browse-fetch `Task` and asserts what its reply does to the player. Move that family verbatim into
`src/ui/tests/support/fetch.rs` beside the five existing submodules: `browse_reply`,
`drive_fetch_and_assert_loaded`, `assert_stale_album_reply_is_dropped`,
`await_boot_artist_loads`, and `assert_loaded_populates_list`. Leave every other helper in the
parent — including `assert_entering_a_level_clears_the_child_list`, `root_scrollable_ids`,
`TITLE_BAR_WINDOW_ACTIONS`, `assert_repeat_wraps_at_the_edge`, and
`assert_sort_is_a_noop_on_an_unloaded_view`, whose subjects are selection, scrolling, window
actions, stepping, and sorting, not a fetch reply. No production code, test body, or call site
changes; every `use support::*;` keeps compiling through the parent's re-export.

**Ground truth verified this run.** The five items are not contiguous: `browse_reply` sits after
`MemorySettingsStore`; `drive_fetch_and_assert_loaded` follows it; then two staying helpers
(`assert_entering_a_level_clears_the_child_list`, `root_scrollable_ids`); then
`assert_stale_album_reply_is_dropped` and `await_boot_artist_loads` back to back; then
`TITLE_BAR_WINDOW_ACTIONS` and `assert_repeat_wraps_at_the_edge`; then
`assert_loaded_populates_list`, followed by the staying `assert_sort_is_a_noop_on_an_unloaded_view`.
Cut each item with its own `///` doc comment and trailing body only. Their dependencies already
live in sibling submodules or the parent's glob imports: `task_output`, `TASK_TIMEOUT`, and
`await_or_timeout` come from `support/task.rs` (re-exported by the parent), `update` and
`Message` from `ui::tests`, and `assert_ids` from `crate::test_support`. A child `use super::*;`
sees the parent's own items, its `use super::*`, and its re-exports, so no new imports are needed
beyond the module doc and that glob. Callers are unchanged: `browse_reply` in `browse_tests.rs`
and `loading_tests.rs`; `drive_fetch_and_assert_loaded` in `loading_tests.rs`,
`shortcuts_tests.rs`, `browse_navigation_tests.rs`, `flat_lists_tests.rs`, and `search_tests.rs`;
`assert_stale_album_reply_is_dropped` in `stale_replies_tests.rs`; `await_boot_artist_loads` in
`loading_tests.rs`; `assert_loaded_populates_list` in `browse_tests.rs` and `flat_lists_tests.rs`.
No file in `src` or `docs` contains the text `src/ui/tests/support.rs` (`git grep -n -F`); the
`browse_reply` mentions in `docs/invariants.md` name the production handler
`browse::fetch::browse_reply`, not this test helper.

**Approach and files.**

1. Create `src/ui/tests/support/fetch.rs`: a `//!` doc naming the subject (driving a browse-fetch
   `Task` and asserting the reply it feeds back through `update`), then `use super::*;`, then the
   five items with their doc comments, signatures, and bodies unchanged. Write each old
   `pub(super)` as `pub(in crate::ui::tests)`, matching the five existing submodules, so the
   parent re-export reaches `ui::tests`.
2. `src/ui/tests/support.rs`: cut the five items, and beside the existing `mod task;` /
   `pub(super) use task::*;` pair add `mod fetch;` and `pub(super) use fetch::*;`. Keep the
   `//!`/imports, the `mod`/`use` block for the other five submodules, and every staying helper
   unchanged.
3. Nothing else: no test module, `docs/`, production code, or screenshot changes.

**Files touched.** `src/ui/tests/support.rs`, `src/ui/tests/support/fetch.rs` (new), and
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/fetch.rs` defines `browse_reply`, `drive_fetch_and_assert_loaded`,
  `assert_stale_album_reply_is_dropped`, `await_boot_artist_loads`, and
  `assert_loaded_populates_list`, each `pub(in crate::ui::tests)`;
  `src/ui/tests/support.rs` defines none of them, declares `mod fetch;` with
  `pub(super) use fetch::*;` beside the other five submodules, and still defines every helper it
  held before.
- The moved text is identical to the pre-move text apart from the five visibility markers, the
  new module's `//!` doc and `use super::*;`, and the removed blocks in `support.rs` (`git diff`
  shows no changed body, comment, signature, or assertion).
- No test module is edited: `make test-one TEST=load_artists`, `make test-one TEST=boot_`,
  `make test-one TEST=stale_browse_reply`, and `make test-one TEST=failed_browse_fetches` each
  list and pass their tests.
- `make check` exits 0. Production code, `docs/`, screenshots, the other test files, and the other
  support submodules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, `docs/`,
and `src/ui/tests/` for each of the five names and for `support/fetch`: no Planned, pending, or
finished entry moves these helpers, and no such submodule exists. The landed `browse_lists` split
lists them as out of scope and calls the remainder "fetch-driving, presentation-snapshot, and
startup helpers", so this is the deferred next cut of one subject, not a repeated move. The only
Planned entry (the recording-player test move) and the pending Apple Music fixtures plan touch
`src/audio/tests/` and `src/apple_music/tests/`; neither edits `src/ui/tests/`. Out of scope:
`MemorySettingsStore`, the snapshot and toggle asserts, `assert_entering_a_level_clears_the_child_list`,
`root_scrollable_ids`, `TITLE_BAR_WINDOW_ACTIONS`, `assert_repeat_wraps_at_the_edge`,
`assert_sort_is_a_noop_on_an_unloaded_view`, `ROW`/`PAD`, `play_song_1_then_browse_to_album_2`,
`construct_view_in_every_browse_view`, `known_track`, and `seed_current_title`.

**Size.** About 125 lines of helpers and doc comments move verbatim, plus one module doc, one
`use` line, one declaration and re-export, and five visibility markers — no production code and
no helper logic change.

## Done
