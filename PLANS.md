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
