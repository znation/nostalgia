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

### Move the audio seek and source fakes out of `src/audio/tests/mod.rs` into a focused `source_fakes.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/mod.rs` still defines the signal builder and fake audio sources the
source, spectrum, seek, and worker tests share, plus `serve_commands` and `every_command`. Move
the contiguous fake-signal and fake-source bank verbatim into a new sibling
`src/audio/tests/source_fakes.rs`, leaving the parent as its imports, those two command-loop
helpers, and the `mod` declarations. No production code and no test body changes.

**Ground truth verified this run.** The bank starts at `fn sine_samples` immediately after
`every_command`'s closing brace and ends at the closing brace of `impl Source for SeekableSource`,
immediately before `mod recording_player;` — one contiguous cut, not an interleaved set. The
items, in source order, are: `sine_samples`; `RecordingSeekPlayer` with `#[derive(Default)]` and
fields `position: Duration` and `targets: Mutex<Vec<Duration>>`; `impl SeekablePlayer for
RecordingSeekPlayer`; `stereo_source`; `SeekableSource` with fields `samples`, `position`,
`seek_fails`; `impl SeekableSource` (`new`, `failing`); `impl Iterator for SeekableSource`; and
`impl Source for SeekableSource`.

Callers and the visibility they fix:

- `sine_samples` is called from `src/audio/tests/spectrum.rs` and `src/audio/tests/worker.rs`.
- `RecordingSeekPlayer` is built with a struct literal in `src/audio/tests/seeking.rs`
  (`seek_player_seeks_relative_to_the_players_position`), which sets `position` with
  `..Default::default()` and reads `targets`; the struct and both fields need
  `pub(in crate::audio::tests)`.
- `stereo_source` is called from `src/audio/tests/sources.rs`.
- `SeekableSource` is constructed via `SeekableSource::new` and `SeekableSource::failing` in
  `spectrum.rs` and `sources.rs`; its fields are never named outside the module, so they stay
  private while the struct and its two inherent methods take the visibility above.
- Every caller reaches these names through `use super::*;`, so the parent re-exports the module:
  `mod source_fakes;` followed by `pub(in crate::audio::tests) use source_fakes::*;`, the same
  pattern the sibling `recording_player` module uses.

No import moves. The child resolves `Duration`, `Mutex`, `SeekError`, `SeekablePlayer`,
`ChannelCount`, `Sample`, `SampleRate`, and `Source` through its `use super::*;` from the parent's
existing import block, which stays in place: `spectrum.rs` and `sources.rs` already get
`ChannelCount`/`SampleRate`/`Source` that way, and `recording_player.rs` already uses the parent's
`BAND_COUNT` the same way.

**Approach and files.**

1. Create `src/audio/tests/source_fakes.rs`: a `//!` doc naming the subject (the shared sine
   builder and the fake seek/source adapters), then `use super::*;`, then the bank in source order
   with doc comments, signatures, bodies, derives, and trait impls unchanged; add only the
   visibility prefixes above.
2. `src/audio/tests/mod.rs`: cut that block, leaving the imports, `serve_commands`, and
   `every_command`; add `mod source_fakes;` and its re-export immediately after
   `pub(in crate::audio::tests) use recording_player::*;` and before `mod device_switch;`.
3. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/audio/tests/source_fakes.rs` (new), `src/audio/tests/mod.rs`, `PLANS.md`.

**Acceptance criteria.**

- `src/audio/tests/source_fakes.rs` defines exactly the eight items and impls listed above, with
  their doc comments, signatures, bodies, derives, and trait impls otherwise unchanged; only the
  stated visibility prefixes differ.
- `src/audio/tests/mod.rs` defines none of them; after its imports it keeps `serve_commands`,
  `every_command`, and the existing `mod` list, plus the new declaration and re-export; its diff
  removes only the bank.
- `git grep -n -F 'src/audio/tests/mod.rs' -- ':!PLANS*' ':!BUGS*' ':!src/audio/tests/mod.rs'`
  returns no hit, so the staged-tree moved-source check has nothing stale to flag; no moved helper
  name appears in `docs/` (grepped each name), so `docs/invariants.md` needs no edit.
- `make check` exits 0; `make test-one TEST=spectrum`, `make test-one TEST=sources`,
  `make test-one TEST=seeking`, and `make test-one TEST=worker` each run their tests and pass.
- No production code, `docs/usage.md`, screenshots, or the body of any test changes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`source_fakes.rs` and the four moved names: no Planned, pending, or finished entry moves them. The
finished recording-player split names these four fakes as the residual it deliberately left in
`src/audio/tests/mod.rs`, and this entry moves that residual. The in-flight Apple Music fixtures
plan edits `src/apple_music/tests/mod.rs` and the pending fetch plan edits
`src/ui/tests/support.rs`; neither overlaps this file. Out of scope: moving `serve_commands` or
`every_command`, which the worker tests use directly.

## Done
