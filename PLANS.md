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

### Move the refusing `AudioOutput` fake out of `src/test_support/audio.rs` into a focused `failing_audio.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/test_support/audio.rs` (440 lines) holds two unrelated fakes: the recording
backend (`RecordingAudio`) with its `AudioCall` log and assertion helpers, and the refusing
backend (`FailingAudio`) with `FailingCommand`. Move the refusing fake verbatim into a new
sibling `src/test_support/failing_audio.rs`, leaving the recording fake and helpers in the
parent, and keep `crate::test_support::*` exporting both so no caller changes.

**Ground truth verified this run.** The cut is one contiguous tail: from the `///` doc comment
above `pub(crate) enum FailingCommand` to the end of file, holding `FailingCommand`,
`FailingAudio` (fields and counter accessors), its inherent impl (`failing_play` through
`attempt`), and `impl AudioOutput for FailingAudio`. That tail names none of `AudioCall`,
`record_call`, `RecordingAudio`, or `PREVIEW_URL`. `AtomicUsize` appears only in the tail;
`AtomicBool`, `Mutex`, `Spectrum`, `PlaybackFormat`, `ANALYZER_BINS`, `BAND_COUNT`, `Duration`,
`EqSnapshot`, and `PREVIEW_URL` are all used by what stays.

Callers reach these names through the parent's glob re-export: `src/ui/tests/mod.rs` and
`src/apple_music/tests/mod.rs` import `AudioCall, FailingAudio, FailingCommand, RecordingAudio`
by name from `crate::test_support`, and no file names the path `test_support::audio` (grepped),
so no import moves.

**Approach and files.**

1. Create `src/test_support/failing_audio.rs`: a `//!` doc naming the refusing fake, imports
   `std::sync::atomic::{AtomicUsize, Ordering}`, `std::time::Duration`,
   `crate::apple_music::AppleMusicError`, and `crate::audio::{AudioOutput, EqSnapshot}`, then
   the two items with their doc comments, field lists, constructors, methods, and trait impl
   unchanged.
2. `src/test_support/audio.rs`: cut that tail; retitle its `//!` doc to the recording fake
   alone, and narrow the atomic import to `use std::sync::atomic::{AtomicBool, Ordering};`
   since `AtomicUsize` leaves with the tail.
3. `src/test_support/mod.rs`: add `mod failing_audio;` directly after `mod audio;` and
   `pub(crate) use failing_audio::*;` directly after `pub(crate) use audio::*;`; after the
   existing "`audio`: the recording and failing `AudioOutput` fakes" bullet, replace it with
   one bullet for `audio` (the recording fake and its call log/helpers) and one for
   `failing_audio` (the fake that refuses named commands).
4. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/test_support/failing_audio.rs` (new), `src/test_support/audio.rs`,
`src/test_support/mod.rs`, `PLANS.md`.

**Acceptance criteria.**

- `src/test_support/failing_audio.rs` defines exactly `FailingCommand`, `FailingAudio`, its
  inherent impl, and `impl AudioOutput for FailingAudio`, with doc comments, signatures, fields,
  and bodies otherwise unchanged; `src/test_support/audio.rs` defines none of them and its
  remaining items are unchanged.
- The diff edits no test file or call site: the files that name `FailingAudio`/`FailingCommand`
  keep compiling through `crate::test_support::*`, and `git grep -n -F 'test_support::audio'`
  still returns no hit.
- `make check` exits 0; `make test-one TEST=mixer_backend` (recording fake),
  `make test-one TEST=preferences_device_pick`, and `make test-one TEST=audio_forwarding`
  (refusing fake) each run their tests and pass.
- `git grep -n -F 'src/test_support/audio.rs' -- ':!PLANS*' ':!BUGS*'` returns no hit, so the
  staged moved-source check has nothing to re-check; no production code, `docs/usage.md`,
  `docs/invariants.md`, test bodies, fixtures, or screenshots change.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `failing_audio`, `FailingAudio`, `FailingCommand`, and `test_support/audio.rs`: no
Planned, pending, or finished entry splits this module, and no doc names the file path. The
pending source-fakes plan edits `src/audio/tests/mod.rs` and the pending Preferences split edits
`src/ui/tests/preferences_tests.rs`; neither touches `src/test_support/`. Out of scope:
`AudioCall`, `record_call`, `volumes`, `assert_preview_calls`, `recording_spectrum`, and
`RecordingAudio`, which all stay in `audio.rs`.

## Done
