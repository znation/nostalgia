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

### Move the spectrum and meter tests out of `src/audio/tests/sources.rs` into a focused `spectrum.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/sources.rs` (842 lines) still mixes the spectrum meter's analysis and
recording with preview format/bitrate, the balance and equalizer source adapters, and the
playback/preload failure reports. Fifteen tests pin one subject — the spectrum meter behind the
LCD analyzer: the ten-band Goertzel analysis, the log-spaced fine analyzer, the per-column
waveform decimation, and `MeterSource`'s batching, downmix, seek, and ring behavior. Move them
verbatim into a new sibling `src/audio/tests/spectrum.rs`. The format, balance, equalizer, and
failure-report tests stay in `sources.rs`. No production code and no test-body changes.

**Ground truth verified this run.** The tests form two blocks. Block A is the file's opening
through the closing brace of `meter_clear_resets_the_ring_write_cursor`: it starts with the
comment "A 1 kHz tone must win the band centered on 1 kHz" and ends immediately before the
comment "The status row's values come from the decoded source itself" above
`format_for_source_reads_sample_rate_and_channels`. In source order: the four `spectrum_bands_*`
tests, the two `spectrum_analyzer_bars_*` tests, `meter_push_ignores_a_zero_channel_count`, and
the seven `meter_source_*`/`meter_window_*`/`meter_clear_*` tests, interleaved exactly as they
are now. Block B is the final test `spectrum_waveform_decimates_one_sample_per_column` with its
"The scope's waveform decimates the window" comment, which moves to the end of the new module.
Both blocks use only `SpectrumMeter`, `MeterSource`, `spectrum_bands`, `spectrum_analyzer_bars`,
`spectrum_waveform`, `SPECTRUM_WINDOW`, `ANALYZER_BINS`, `METER_PUSH_BATCH`, `BAND_COUNT`,
`sine_samples`, `stereo_source`, `SeekableSource`, `Duration`, rodio's `Source`, and
`Arc`/`AtomicU32`/`Ordering`, all of which `src/audio/tests/mod.rs` already imports or defines and
a child module reaches through `use super::*;`.

**Approach and files.**

1. Create `src/audio/tests/spectrum.rs` with a `//!` module doc naming the coverage (the ten-band
   analysis, the fine analyzer's bins, the waveform decimation, and the recording ring's
   batching, downmix, seek, and clear), then `use super::*;`, then block A verbatim, then block B
   verbatim.
2. Delete both blocks from `src/audio/tests/sources.rs`; the file then opens with its own
   `use super::*;` followed by the `format_for_source_reads_sample_rate_and_channels` comment,
   and ends with `preload_failure_report_names_the_url_and_the_cause`.
3. Register `mod spectrum;` in `src/audio/tests/mod.rs` immediately after `mod sources;`, keeping
   the list alphabetical. Leave every existing import in `mod.rs` in place: the moved module
   reaches `METER_PUSH_BATCH`, `SPECTRUM_WINDOW`, and `spectrum_waveform` through its
   `use super::*;`, so none becomes unused.
4. In `docs/invariants.md`, retarget the fifteen `Pinned by` bullets that cite
   `src/audio/tests/sources.rs` for these tests to `src/audio/tests/spectrum.rs`. No guarantee
   wording changes, and nothing visible to the player changes, so `docs/usage.md` and the
   `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/audio/tests/spectrum.rs` defines exactly the fifteen tests above with their comments,
  `#[test]` attributes, inputs, and assertions unchanged; `src/audio/tests/sources.rs` defines
  none of them and still defines `format_for_source_reads_sample_rate_and_channels`, the two
  `preview_bitrate_kbps_*` tests, the `balance_source_*` tests, the `eq_source_*` tests, and
  `playback_failure_report_names_the_url_and_the_cause` plus
  `preload_failure_report_names_the_url_and_the_cause`.
- `src/audio/tests/mod.rs` declares `mod spectrum;` after `mod sources;`.
- Test discovery lists each moved test once under `audio::tests::spectrum` with its original leaf
  name; `make test-one TEST=spectrum` runs them and passes, and the tests that stay still run and
  pass under `make test-one TEST=sources`.
- Every Pinned-by bullet for a moved test cites `src/audio/tests/spectrum.rs`, and no remaining
  pin cites `src/audio/tests/sources.rs` for a moved test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, test logic, fixtures, and screenshots are
  unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/audio/tests/` for `spectrum.rs`, `meter.rs`, and the fifteen test names: no Planned, pending,
or Done entry moves these tests, and no such module exists. The landed seeking split took the
preview-seek tests and the landed preview-query split took the worker's query tests; neither
touched this block. The pending changes edit `src/ui/tests/`, `src/apple_music/tests/`, and
`src/audio/tests/worker.rs`; this entry touches only `src/audio/tests/mod.rs`, `sources.rs`, and
the new file. Out of scope: production code, the format/bitrate, balance, equalizer, and
failure-report tests that stay, and the shared `sine_samples`/`stereo_source`/`SeekableSource`
fixtures in `src/audio/tests/mod.rs`.

**Size.** About 440 lines of tests and comments moved verbatim, one module doc and declaration,
and fifteen Pinned-by path retargets — no production code, no test logic, and no fixture change.

## Done
