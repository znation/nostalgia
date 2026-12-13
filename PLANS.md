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

### Move the browse-list fixture and inspection helpers out of `src/ui/tests/support.rs` into a focused `browse_lists.rs` submodule (planned 2026-12-12 by the plan role)

**Goal.** After the `capture.rs`, `player.rs`, `scroll.rs`, and `task.rs` moves, `src/ui/tests/support.rs`
(749 lines) still holds one cohesive subject: the helpers that build, seed, and inspect browse
lists. They are the seven-list "loaded" seeder and its empty-buffer assertion, the id extractors
(`song_ids`, `song_ids_owned`, `saved_ids`), the browse snapshot pair (`BrowseSnapshot`,
`browse_snapshot`), and the list-id, epoch, and fixture helpers (`browse_list_ids`,
`browse_list_epochs`, `seed_lists_for_sort_locality`, `artist_names`, `artist`, `select`,
`twenty_artists_with_row_ten_selected`). Move that subject verbatim into
`src/ui/tests/support/browse_lists.rs`, beside the four existing submodules, so the parent keeps
only the unrelated fetch-driving, presentation-snapshot, and startup helpers. Every existing
`use support::*;` and `support::…` call site keeps compiling through the parent's re-export.

**Approach.**

1. Create `src/ui/tests/support/browse_lists.rs` with a `//!` doc naming its subject (the shared
   browse-list fixtures and inspection helpers), then `use super::*;`, then the fourteen items
   verbatim: `seed_browse_lists`, `assert_browse_lists_empty`, `song_ids`, `song_ids_owned`,
   `saved_ids`, the `BrowseSnapshot` type alias, `browse_snapshot`, `browse_list_ids`,
   `browse_list_epochs`, `seed_lists_for_sort_locality`, `artist_names`, `artist`, `select`, and
   `twenty_artists_with_row_ten_selected`. Each keeps its doc comment and body unchanged; only a
   function's `pub(super)` marker becomes `pub(in crate::ui::tests)`, matching the four existing
   submodules, so the parent's re-export reaches `ui::tests`.
2. In `src/ui/tests/support.rs`, add `mod browse_lists;` and `pub(super) use browse_lists::*;`
   beside the four existing `mod`/`use` pairs at the top, and cut the fourteen items, leaving
   every other helper in place.
3. Change no call site, production code, or doc: the parent re-export keeps both the qualified
   `support::…` paths and the glob-imported names identical.

**Files touched.** `src/ui/tests/support.rs`, new `src/ui/tests/support/browse_lists.rs`, and
`PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/support/browse_lists.rs` defines exactly the fourteen items named above, each
  with its doc comment and body unchanged.
- `src/ui/tests/support.rs` defines none of the fourteen, still declares the four existing
  submodules plus `browse_lists`, and still defines every other helper it held before.
- `git grep -F 'src/ui/tests/support.rs' -- src docs` returns no hit (it has none today), and no
  test module's call site changes.
- `make check` exits 0; discovery still lists the same test names, and `make test-one
  TEST=move_selection` and `make test-one TEST=browse_navigation` each run their tests and pass.
- Production code, `docs/`, screenshots, and every other test file are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `browse_lists`, the fourteen names, and this subject: no Planned, pending, or
finished entry moves these helpers, and no `support/browse_lists.rs` exists. The four earlier
`support.rs` splits took capture rendering, player construction, scroll capture, and task driving,
and each named the remaining helpers as out of scope, so this is the deferred next cut of one
subject, not a repeated move. The pending extra-arguments plan edits `src/cli/tests/` and the
pending opener plan edits `src/music_kit_auth/tests/`; neither touches `src/ui/tests/`. Out of
scope: `assert_curve_applied`,
`assert_reply_dropped_while_stale_or_pending`, `test_generation`, `PlaybackSnapshot`,
`playback_snapshot`, `assert_view`, `assert_toggles_shared_state`, `assert_message_clamps`,
`assert_curve_applied`, `assert_reply_dropped_while_stale_or_pending`, `MemorySettingsStore`,
`browse_reply`, `drive_fetch_and_assert_loaded`,
`assert_entering_a_level_clears_the_child_list`, `root_scrollable_ids`,
`assert_stale_album_reply_is_dropped`, `await_boot_artist_loads`,
`TITLE_BAR_WINDOW_ACTIONS`, `assert_repeat_wraps_at_the_edge`,
`assert_loaded_populates_list`, `assert_sort_is_a_noop_on_an_unloaded_view`, `ROW`/`PAD`,
`play_song_1_then_browse_to_album_2`, `construct_view_in_every_browse_view`, `known_track`, and
`seed_current_title`, which stay in `support.rs`.

**Size.** About 220 lines of helper code and doc comments moved verbatim, one module doc, one
`use` line, one declaration, and the fourteen visibility markers — no production code and no
helper logic change.

## Done
