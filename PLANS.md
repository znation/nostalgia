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

### Move the Preferences device-list tests out of `preferences_tests.rs` and rename the panel module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/preferences_tests.rs` still mixes the Preferences panel's open/close, fade,
title, and skin behaviour with its output-device list and refresh flow. The device-pick split left
that enumeration/refresh block behind "for a later split". Take that cut: move the block into a
focused `src/ui/tests/preferences_device_list_tests.rs`, move the `refresh_devices` and
`pick_device` helpers with it, and rename the remaining file to
`src/ui/tests/preferences_panel_tests.rs`. No production code and no test body changes.

**Ground truth verified this run.** The device-list block begins with the comment "Opening the
panel fills the device row..." immediately above
`preferences_lists_devices_and_a_pick_is_forwarded_and_saved` and runs to the end of the file,
through `a_superseded_device_enumeration_cannot_replace_a_newer_list`. In source order it holds
the ten tests `preferences_lists_devices_and_a_pick_is_forwarded_and_saved`,
`toggle_preferences_reports_a_failed_device_enumeration`,
`refresh_preferences_devices_replaces_the_row_without_touching_the_saved_pick`,
`refresh_preferences_devices_recovers_from_a_failed_enumeration`,
`refresh_preferences_devices_reports_a_failed_enumeration`,
`refresh_preferences_devices_keeps_pending_and_refused_notes`,
`refresh_preferences_devices_is_a_noop_while_closed`,
`opening_preferences_does_not_block_the_update_thread`,
`refreshing_preferences_devices_does_not_block_the_update_thread`, and
`a_superseded_device_enumeration_cannot_replace_a_newer_list`. The `refresh_devices` helper above
`default_fade_text` and the `pub(super) fn pick_device` below it are called only from that block.

The panel file keeps the eleven tests `toggle_preferences_opens_seeded_and_closes_the_others`,
`options_activate_on_preferences_opens_the_panel_and_closes_the_menu`,
`preferences_fade_changed_stores_the_text_and_clears_the_note`,
`preferences_fade_submit_accepts_the_range_and_refuses_everything_else`,
`preferences_fade_submit_with_the_panel_closed_is_a_noop`,
`remote_title_format_sets_and_clears_without_touching_the_panel`,
`remote_skin_sets_and_clears_without_touching_the_panel`,
`preferences_title_submit_with_the_panel_closed_is_a_noop`,
`preferences_fade_length_survives_the_saved_snapshot`,
`a_saved_three_second_fade_takes_twelve_ticks`, and
`a_preference_change_mid_fade_does_not_retune_the_running_steps`, plus the helpers
`default_fade_text` and `pub(super) fn write_fixture_pack`.

`src/ui/tests/preferences_device_pick_tests.rs` imports `pick_device` from
`super::preferences_tests`; `src/ui/tests/preferences_skin_tests.rs` imports `write_fixture_pack`
from it; `src/ui/tests/mod.rs` declares `mod preferences_tests;`. No other file names the module.
`docs/invariants.md` has sixteen pinned-by bullets naming the old file: six panel tests
(`remote_skin_sets_and_clears_without_touching_the_panel`,
`toggle_preferences_opens_seeded_and_closes_the_others`,
`options_activate_on_preferences_opens_the_panel_and_closes_the_menu`,
`remote_title_format_sets_and_clears_without_touching_the_panel`,
`a_saved_three_second_fade_takes_twelve_ticks`, and
`a_preference_change_mid_fade_does_not_retune_the_running_steps`) and the ten device-list tests
above. Because the file is renamed, every test that stays moves with it, so no bullet keeps naming
`src/ui/tests/preferences_tests.rs` and the moved-source check has no old-path hit to flag.

**Approach and files.**

1. Create `src/ui/tests/preferences_device_list_tests.rs`: a `//!` doc naming the subject (the
   panel's device list, its enumeration task and refresh, the failure and pending notes, and the
   reply-epoch rule), then `use super::*;`, then
   `use crate::ui::views::{PREFERENCES_DEVICE_FAILURE_NOTE, PREFERENCES_DEVICE_LIST_PENDING_NOTE, PREFERENCES_DEVICE_PENDING_NOTE};`,
   then `refresh_devices`, `pick_device` (its `pub(super)` stays), and the moved tail block in
   source order with comments, attributes, bodies, inputs, and assertions unchanged.
2. Rename `src/ui/tests/preferences_tests.rs` to `src/ui/tests/preferences_panel_tests.rs`,
   removing the device tail block and the two moved helpers, and dropping the three
   `PREFERENCES_DEVICE_*` names from its views import while keeping `PREFERENCES_INVALID_NOTE`
   and `PREFERENCES_SKIN_PENDING_NOTE`. Its other imports (`make_current_track_known`, the fade
   constants, `unique_temp_path`) stay in use.
3. `src/ui/tests/mod.rs`: replace `mod preferences_tests;` with
   `mod preferences_device_list_tests;` before `mod preferences_device_pick_tests;` and
   `mod preferences_panel_tests;` where `mod preferences_tests;` was, keeping the list
   alphabetical.
4. `src/ui/tests/preferences_device_pick_tests.rs`: retarget its `pick_device` import to
   `super::preferences_device_list_tests`.
5. `src/ui/tests/preferences_skin_tests.rs`: retarget its `write_fixture_pack` import to
   `super::preferences_panel_tests`.
6. `docs/invariants.md`: retarget the six panel bullets to
   `src/ui/tests/preferences_panel_tests.rs` and the ten device-list bullets to
   `src/ui/tests/preferences_device_list_tests.rs`.
7. `PLANS.md`: move this entry to Done when the change is built.

**Files touched.** `src/ui/tests/preferences_panel_tests.rs` (renamed),
`src/ui/tests/preferences_device_list_tests.rs` (new), `src/ui/tests/mod.rs`,
`src/ui/tests/preferences_device_pick_tests.rs`, `src/ui/tests/preferences_skin_tests.rs`,
`docs/invariants.md`, and `PLANS.md`.

**Acceptance criteria.**

- `src/ui/tests/preferences_panel_tests.rs` defines the eleven panel tests, `default_fade_text`,
  and `write_fixture_pack`; `src/ui/tests/preferences_device_list_tests.rs` defines the ten
  device-list tests, `refresh_devices`, and `pick_device`, each with its comment, `#[test]`
  attribute, signature, and body unchanged.
- `src/ui/tests/preferences_tests.rs` no longer exists; `git grep -n -F
  'src/ui/tests/preferences_tests.rs' -- src docs` returns no hit.
- Test discovery lists the ten device-list tests under
  `ui::tests::preferences_device_list_tests` and the eleven panel tests under
  `ui::tests::preferences_panel_tests`; `make test-one TEST=preferences_device_list_tests` and
  `make test-one TEST=preferences_panel_tests` each run and pass; the suite stays green.
- Behavior is unchanged: opening the panel fills the device row from the backend and a named pick
  forwards once, a failed enumeration shows `PREFERENCES_DEVICE_FAILURE_NOTE`, a refresh keeps the
  old row until its reply, an older open's reply cannot replace a newer list, and the panel's
  fade, title, and skin paths are untouched.
- Every retargeted pinned-by line in `docs/invariants.md` names a file that defines that test, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `BUGS-FIXED.md`,
`docs/invariants.md`, and `src/ui/tests/` for `preferences_panel_tests`,
`preferences_device_list`, and the moved test and helper names: no Planned or pending entry moves
this block, and no such module exists. The finished device-pick split explicitly leaves this
"enumeration/refresh block ... for a later split", so this is that deferred cut. The pending plans
edit `src/audio/tests/mod.rs`, `src/apple_music/tests/`, and `src/ui/tests/support.rs`; none
edits `preferences_tests.rs` or `src/ui/tests/mod.rs`. Out of scope: production code, the existing
pick/skin/title/key/sign-out modules, and `docs/usage.md`.

**Size.** About 400 lines of tests and helpers move verbatim, plus a module doc, two imports split,
two declarations, two sibling import retargets, sixteen doc pins, and one rename — no production
code and no test-body change.

## Done
