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

### Move the preview-seek tests out of `src/audio/tests/sources.rs` into a focused `seeking.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/sources.rs` (949 lines) still mixes spectrum and meter analysis, preview
format and bitrate, seek arithmetic, the balance and equalizer source adapters, failure reports,
and waveform decoding. Nine adjacent tests pin one subject — seeking the loaded preview: the seek
bar's scale from the decoded source's length, clamping an absolute seek to that length, the five
relative-target cases (forward/back, start saturation, sub-second preservation, end saturation,
`i64::MIN`), the seek player's target composition, and the failure report naming the target and
cause. Move them verbatim into a new sibling module so the seek contract reads in one place. No
production code and no test-body changes.

**Dedupe and scope.** `src/audio/tests/seeking.rs` does not exist, and no Planned entry or pending
change moves these tests: the pending splits edit `src/ui/tests/`, `src/settings/tests.rs`, and
`src/apple_music/tests/browse_rest.rs`, and the finished preload split took
`src/audio/tests/worker.rs`. A grep of PLANS.md and PLANS-DONE.md for `seeking`, `seek_target_`,
`seek_player_seeks`, and `seek_failure_report` finds only the UI transport `seek_message_tests.rs`
split and the original seek feature, no split of this block. Out of scope: production code, the
format/bitrate tests above the block, the balance and equalizer blocks below it, and the
`RecordingSeekPlayer` fixture, which stays in `src/audio/tests/mod.rs`.

**Ground truth verified this run.** The nine tests form one contiguous block: it starts at the
comment "// The seek bar's scale is the decoded source's own length …" immediately after the
closing brace of `preview_bitrate_kbps_rounds_to_the_nearest_kilobit_and_rejects_overflow`, and
ends at the closing brace of `seek_failure_report_names_the_target_and_the_cause`, immediately
before the `/// Runs samples through a BalanceSource …` doc comment of the `balanced` fixture. In
source order: `duration_for_source_reads_a_samples_buffers_length`,
`clamp_seek_clamps_to_the_preview_length_and_passes_through_without_one`,
`seek_target_moves_forward_and_backward`, `seek_target_saturates_at_the_start`,
`seek_target_preserves_the_sub_second_position`, `seek_target_saturates_at_the_end`,
`seek_target_handles_the_largest_negative_offset`,
`seek_player_seeks_relative_to_the_players_position`,
`seek_failure_report_names_the_target_and_the_cause` (about 105 lines with their comments). They
use only `duration_for_source`, `clamp_seek`, `seek_target`, `seek_player`, `seek_failure_report`,
`RecordingSeekPlayer`, `SeekablePlayer`, `Duration`, `rodio`'s `SamplesBuffer`/`ChannelCount`/
`SampleRate`, and `Mutex`, all of which `src/audio/tests/mod.rs` already imports or defines and a
child module reaches through `use super::*;`.

**Approach and files.**

1. Create `src/audio/tests/seeking.rs` with a `//!` module doc naming the coverage (the seek bar's
   scale from the decoded source, clamping to the preview length, the relative-step saturation and
   sub-second cases, the seek player's target composition, and the failure report's target and
   cause), then `use super::*;`, then the nine tests and their comments verbatim.
2. Delete that block from `src/audio/tests/sources.rs`, leaving
   `preview_bitrate_kbps_rounds_to_the_nearest_kilobit_and_rejects_overflow` followed directly by
   the `balanced` fixture.
3. Register `mod seeking;` in `src/audio/tests/mod.rs` immediately before `mod sources;`, keeping
   the list alphabetical.
4. In `docs/invariants.md`, retarget the two `Pinned by` bullets for
   `duration_for_source_reads_a_samples_buffers_length` and
   `clamp_seek_clamps_to_the_preview_length_and_passes_through_without_one` from
   `src/audio/tests/sources.rs` to `src/audio/tests/seeking.rs`. The other seven moved tests have
   no pin. No guarantee wording changes, and nothing visible to the player changes, so
   `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- The new module defines all nine tests above with their original bodies and assertions, and
  `src/audio/tests/sources.rs` defines none of them; the block moves verbatim.
- `src/audio/tests/mod.rs` declares `mod seeking;` before `mod sources;`.
- Test discovery lists the nine under `audio::tests::seeking::` with their leaf names, and they
  pass.
- Both invariant bullets cite `src/audio/tests/seeking.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining `sources.rs` tests, and
  screenshots are unchanged.

**Size.** About 105 lines moved verbatim, one module doc and declaration, and two documentation
retargets — no production code, no test logic, and no fixture or helper change.

## Done
