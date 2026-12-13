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

## Done
