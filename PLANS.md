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

### Move the equalizer filter's test module out of `src/equalizer/filter.rs` into a focused `src/equalizer/filter/tests.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/equalizer/filter.rs` (361 lines, no `docs/` full-path pin) is two things in one
file: 153 lines of production (the `BAND_Q` constant, the `BandFilter` channel filter and its
impl, and the `Biquad` peaking section and its impl) followed by a 208-line inline
`#[cfg(test)] mod tests` holding ten tests and two helpers. Move that test module to a child
`tests.rs`, so the production module reads in one sitting and the tests have their own focused
file, with no production, test-assertion, or behavior change.

**Approach.**

1. Create `src/equalizer/filter/tests.rs` holding exactly the contents of the current `mod tests`
   block with its module braces removed: the ten `#[test]` functions
   (`zero_gain_and_above_nyquist_bands_are_left_out_of_the_active_chain`,
   `band_filter_disabled_returns_samples_unchanged`,
   `band_filter_disabled_bypasses_a_non_zero_stored_curve`,
   `band_filter_enabled_flat_curve_passes_samples_through`,
   `band_filter_set_curve_clears_the_previous_curves_ringing`,
   `band_filter_boost_and_cut_at_the_center_frequency`,
   `band_filter_skips_bands_at_or_above_nyquist`,
   `band_filter_treats_a_band_exactly_at_nyquist_as_pass_through`,
   `band_filter_boost_leaves_a_distant_frequency_alone`, and
   `band_filter_preamp_is_a_flat_gain`), the `gain_curve` and `settled_sine_rms` helpers, and all
   their comments and bodies. Keep the existing
   `use super::{BAND_COUNT, BAND_Q, BandFilter, Biquad};` line unchanged: in the child file
   `super` is still the `filter` module, exactly as it was in the inline module.
2. In `src/equalizer/filter.rs`, replace the whole `#[cfg(test)] mod tests { … }` block (from its
   `#[cfg(test)]` through the file's final closing brace) with `#[cfg(test)] mod tests;`. Leave the
   production half byte-for-byte unchanged: `BAND_Q`, `BandFilter` with its `new`, `set_curve`,
   and `process`, `Biquad` with its `flat`, `peaking`, and `process`, and every visibility as it is
   today. No import in the production half changes.
3. Update `PLANS.md` to move this entry to Done when the change is built.

**Files touched.** `src/equalizer/filter/tests.rs` (new), `src/equalizer/filter.rs` (edited),
`PLANS.md`.

**Acceptance criteria.**

- `src/equalizer/filter.rs` ends with `#[cfg(test)] mod tests;` and defines no `#[test]`, no
  `gain_curve`, and no `settled_sine_rms`; its production items (`BAND_Q`, `BandFilter`, its impl,
  `Biquad`, its impl) and their visibility are unchanged.
- `src/equalizer/filter/tests.rs` defines those ten tests and two helpers with their names, bodies,
  and comments unchanged from the inline module.
- The tests still resolve under the same module path and pass: `make test-one` with
  `TEST=zero_gain_and_above_nyquist_bands_are_left_out_of_the_active_chain`,
  `TEST=band_filter_disabled_bypasses_a_non_zero_stored_curve`,
  `TEST=band_filter_boost_and_cut_at_the_center_frequency`, and
  `TEST=band_filter_preamp_is_a_flat_gain` each runs its test and it passes.
- Production behavior is unchanged: `BandFilter` boosts and cuts a 1 kHz sine as before, a
  disabled filter returns its input unchanged, and the existing `src/equalizer.rs` re-export
  `pub use filter::BandFilter;` still resolves without an edit.
- `make check` exits 0, and `docs/invariants.md`, `docs/usage.md`, screenshots, and every other
  production file are unchanged (no doc names `src/equalizer/filter.rs`; the invariants tests it
  pins live in `src/equalizer.rs`).

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `filter.rs`, `filter/tests`, `equalizer/filter`, and `band_filter_`: no planned or
open entry moves this module, and the only archive mention is a historical entry that names the
`band_filter_*` test names without a path pin. The pending device split
(`src/audio/player/device.rs`) and the in-flight window/panels split do not touch the equalizer,
so this move is independent of both. Out of scope: moving `Biquad` to its own module, changing any
filter math or test assertion, and renaming any test.

**Size.** About 205 lines of tests and comments move unchanged into the child file; the parent
loses that block and gains one `mod tests;` declaration. No production logic or test body changes.

## Done
