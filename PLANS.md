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

### Split the audio worker's device enumeration and device-open helpers out of `src/audio/player/device.rs` into `device/enumerate.rs` and `device/open.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/player/device.rs` (364 lines, no `docs/` full-path pin) mixes two
subjects: reporting the host's output-device names under a timeout and stalled-helper cap, and
opening the default or a named device under its own timeout and cap. Move the enumeration half
into a new child `src/audio/player/device/enumerate.rs` and the open half into
`src/audio/player/device/open.rs`, leaving the parent for the one guard both halves share. No
behavior, error text, signature, doc comment, or test changes.

**Ground truth verified this run.** By symbol, the enumeration child gets
`DEVICE_ENUMERATION_THREAD_NAME`, `MAX_STALLED_DEVICE_ENUMERATIONS`,
`STALLED_DEVICE_ENUMERATIONS`, `output_device_names`, `enumerate_device_names`,
`spawn_enumeration`, `output_device_names_within`, and
`output_device_names_within_with_cap`. The open child gets `DEVICE_OPEN_THREAD_NAME`,
`MAX_STALLED_DEVICE_OPENS`, `STALLED_DEVICE_OPENS`, `open_default_device`,
`open_default_device_now`, `open_named_device`, `open_named_device_now`,
`no_matching_device_error`, `spawn_device_open`, `device_open_timeout_error`,
`open_device_within`, `open_device_within_with_cap`, and `set_device_failure_report`. The
parent keeps only `StalledCallSlot` and its `Drop` impl, which the enumeration and open capped
helpers both construct. The source order is interleaved: the two thread-name constants sit near
the top, the enumeration cap/counter sits between the open cap/counter and the enumeration
functions, `StalledCallSlot` sits between `open_device_within` and
`open_device_within_with_cap`, and `set_device_failure_report` comes last, so move items by
symbol, not by one contiguous range. Every moved item keeps its visibility: `pub(in
crate::audio)` for all functions except `set_device_failure_report`, which stays `pub(crate)`;
all constants and statics stay private.

**Callers that must keep resolving unchanged.** `src/audio/player/worker/mod.rs` reaches
`super::device::{open_default_device, open_named_device, output_device_names,
set_device_failure_report}`, `src/audio/player/worker/download.rs` reaches
`super::super::device::set_device_failure_report`, `src/audio.rs` re-exports
`player::device::set_device_failure_report`, and `src/audio/tests/device_switch.rs` reaches
items through `super::super::player::device::<item>`. Parent re-exports at the moved items'
original visibilities keep every path intact.

**Approach.**

1. Keep `src/audio/player/device.rs` as the parent. Rewrite its `//!` doc to name the two child
   subjects and say the shared `StalledCallSlot` stays here. Add `mod enumerate;` and
   `mod open;`, then re-export the enumeration items with `pub(in crate::audio) use
   self::enumerate::{output_device_names, output_device_names_within,
   output_device_names_within_with_cap};`, the open items with `pub(in crate::audio) use
   self::open::{device_open_timeout_error, no_matching_device_error, open_default_device,
   open_device_within, open_device_within_with_cap, open_named_device};`, and the report with
   `pub(crate) use self::open::set_device_failure_report;`. Keep the `StalledCallSlot` struct
   and its `Drop` impl verbatim, leaving both visible to the child modules as descendants.
2. Create `src/audio/player/device/enumerate.rs` with a `//!` doc naming its subject (the host's
   device names from a bounded helper thread), its imports (`std::io`,
   `std::sync::atomic::{AtomicUsize, Ordering}`, `std::sync::mpsc::{self, RecvTimeoutError}`,
   `std::time::Duration`, `rodio::cpal::traits::{DeviceTrait, HostTrait}`,
   `crate::music_error::AppleMusicError`, and `super::StalledCallSlot`), then the eight
   enumeration items in their current relative order, doc comments and bodies unchanged.
3. Create `src/audio/player/device/open.rs` with a `//!` doc naming its subject (the default and
   named device opens from a bounded helper thread, their timeout and no-match errors, and the
   refused-selection report), its imports (`std::fmt::Display`, `std::io`,
   `std::sync::atomic::{AtomicUsize, Ordering}`, `std::sync::mpsc::{self, RecvTimeoutError}`,
   `std::time::Duration`, `rodio::MixerDeviceSink`,
   `rodio::cpal::traits::{DeviceTrait, HostTrait}`, and `super::StalledCallSlot`), then the
   thirteen open items in their current relative order, doc comments and bodies unchanged.
4. Leave every caller, test body, and docs file unchanged; update `PLANS.md` to move this entry
   to Done when the change is built.

**Files touched.** `src/audio/player/device.rs` (edited),
`src/audio/player/device/enumerate.rs` (new), `src/audio/player/device/open.rs` (new),
`PLANS.md`.

**Acceptance criteria.**

- `src/audio/player/device.rs` defines only `StalledCallSlot` with its `Drop` impl, declares the
  two children, and re-exports the moved items at the visibilities listed above;
  `device/enumerate.rs` and `device/open.rs` define exactly the eight and thirteen items named
  above, each with its doc comment, signature, body, and visibility unchanged. No
  `device/mod.rs` is created.
- Every existing caller resolves without edits: `audio::player::worker` opens and enumerates
  through `super::device::`, `audio::player::worker::download` reports through
  `super::super::device::set_device_failure_report`, `audio::set_device_failure_report` still
  re-exports, and the device-switch tests' `super::super::player::device::` paths still compile.
- `make test-one TEST=device_switch` passes, including
  `the_worker_reports_the_device_list_its_enumeration_returns`,
  `a_hung_device_enumeration_does_not_wedge_the_worker`,
  `a_hung_device_open_does_not_wedge_the_worker`,
  `a_device_open_timeout_error_names_the_device_or_the_default`,
  `a_missing_device_error_names_the_requested_and_available_devices`,
  `a_device_enumeration_refuses_another_when_the_cap_is_spent_on_stalls`, and
  `a_device_open_refuses_another_when_the_cap_is_spent_on_stalls`.
- `make check` exits 0, including clippy and the rustdoc build.
- No test body, `docs/usage.md`, `docs/invariants.md`, screenshot, or other production code
  changes. `docs/invariants.md`'s `audio::player::device::{...}` Enforced-by list stays correct
  through the re-exports, and `git grep -F 'src/audio/player/device.rs' -- docs` still returns
  no hit.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`, and
`docs/` for `device.rs`, `device/enumerate`, `device/open`, `output_device_names`,
`open_device_within`, and `StalledCallSlot`: the finished `device_switch.rs` and
`preferences_device_pick_tests.rs` entries move *tests*, and the output-device feature entries
add or change device behavior; none splits this production module. The pending window/panels
split and browse-context removal touch `src/ui/`, so this split is independent of them. Out of
scope: changing any timeout, cap, thread name, error text, or open/enumerate behavior, and
moving tests.

**Size.** About 95 lines move unchanged into `device/enumerate.rs` and about 225 into
`device/open.rs`; the parent keeps roughly 35 lines of module doc, wiring, re-exports, and the
shared `StalledCallSlot` guard. The only new lines are the two child `//!` docs, the two `mod`
declarations, the re-exports, and each child's imports. No production logic, test body, or docs
claim changes.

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
