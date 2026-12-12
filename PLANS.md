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

### Move the cache read-guard tests out of `src/settings/cache/tests.rs` into a focused `read_guards.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` (1,521 lines) mixes the cache's write, stamp, locking, report,
and symlink behavior with one self-contained family: the guards that keep `read_level` safe on a
hostile or wedged settings directory — a cache file over the read cap, a non-regular file at the
cache path, and a stalled read that spends the one helper slot. Its sibling
`src/settings/file_store/tests/read_guards.rs` already gives the settings store's read guards their
own module; give the cache's the same. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts with the comment "// Both
cache reads run on the UI thread, and the cache can sit in a …" immediately after the closing
brace of `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write`, and ends at
the closing brace of `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent`,
immediately before the comment above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`.
Three tests in source order: `read_level_refuses_a_cache_file_larger_than_the_cap`,
`read_level_refuses_a_non_regular_cache_file_without_blocking` (carries `#[cfg(unix)]`),
and `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent`.
They define no helper and no module-level `use`; the local `use` statements inside two of the test
bodies (`std::io::Write`, `std::sync::atomic`, `std::time`) travel with their tests. Everything else
they use — `BrowseCache`, `CACHE_FILE_NAME`, `MAX_CACHE_BYTES`, `LEVEL_ARTISTS`, `scratch_dir`, and
the `artists()` fixture — is in scope in the parent `tests` module, and the sibling
`src/settings/file_store/tests/read_guards.rs` shows that a child reaching them through
`use super::*;` compiles.

**Approach and files.**

- `src/settings/cache/tests.rs`: cut from the comment above the first test through the closing brace
  of the third; the file keeps `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write`
  followed by the comment above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`.
- New `src/settings/cache/tests/read_guards.rs`: a `//!` doc naming the three guards (an oversized
  file, a non-regular file at the cache path, and a stalled read past its deadline with the single
  helper slot spent), then `use super::*;`, then the block verbatim with every comment, the
  `#[cfg(unix)]`, `#[test]`, inputs, and assertions unchanged.
- `src/settings/cache/tests.rs`: register `mod read_guards;` as the file's first line, before its
  existing `use` lines, matching `src/settings/file_store/tests.rs`.
- `docs/invariants.md`: retarget the three pinned-by bullets that name a moved test from
  `(in `src/settings/cache/tests.rs`)` to
  `(in `src/settings/cache/tests/read_guards.rs`)`: the
  `read_level_refuses_a_cache_file_larger_than_the_cap`,
  `read_level_refuses_a_non_regular_cache_file_without_blocking`, and
  `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent` bullets. The prose
  citations of `src/settings/cache/tests.rs` name tests that stay
  (`a_cache_link_into_a_group_writable_target_directory_is_refused` and
  `a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write`) and are untouched.

**Acceptance criteria.**

- `src/settings/cache/tests.rs` defines none of the three listed tests and follows
  `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write` with the comment
  above `a_first_launch_cache_write_creates_the_settings_tree_owner_only`;
  `src/settings/cache/tests/read_guards.rs` defines all three with their comments,
  `#[cfg(unix)]`, `#[test]` attributes, inputs, and assertions unchanged.
- Test discovery lists them under `settings::cache::tests::read_guards`;
  `make test-one TEST=read_guards` runs and passes them; `make check` exits 0.
- The read contracts still hold: a cache file larger than the 16 MiB cap reads as `None`; a FIFO at
  the cache path is refused without waiting for a writer; and a read past its deadline serves no
  rows, a second read while the only helper slot is stuck starts no helper and is refused, and a
  read after the slot frees serves the cached rows.
- The three pinned-by bullets in `docs/invariants.md` cite `src/settings/cache/tests/read_guards.rs`,
  so `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- Production code, `docs/usage.md`, other test modules, and screenshots are unchanged.

**Dedupe and scope.** grep over PLANS.md `## Planned` (the song-resolution plan splits
`src/apple_music/tests/browse_rest.rs`; the playlist-write plan splits
`src/apple_music/rest/tests/library.rs`), the pending plans (the window-state plan splits
`src/settings/tests.rs`), and PLANS-DONE.md (grep for `cache/tests` and `read_level` finds no
finished plan; the done `read_guards.rs` split is in `src/settings/file_store/`, a different file)
finds no entry covering `src/settings/cache/tests.rs`. Out of scope: production code, the write,
stamp, lock, report, and symlink tests that stay, and any assertion or wording change.

**Size.** Three adjacent tests plus their comments (about 130 lines) moved verbatim, one module
registration and three documentation retargets — no production code and no test logic.

### Move the Preferences overlay tests out of `src/ui/views/tests/chrome.rs` into a focused `views/tests/preferences.rs` (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/views/tests/chrome.rs` (1,284 lines, 34 tests) is the leftover bundle for view
surfaces whose production modules already have same-named test siblings (`options.rs`,
`save_preset.rs`, `file_info.rs`, `shade.rs`, …). Its Preferences overlay tests are one cohesive
subject: the panel's heading, settings labels, and Close; its key row; the omitted Preview line;
the device, skin, sign-out, sign-in-again, and retained-launch-token rows; and the refused-note
and backdrop behavior. Give those ten tests a focused `preferences.rs` sibling (named after
`src/ui/views/preferences.rs`) and keep shrinking `chrome.rs`. No production code and no
test-body changes.

**Ground truth verified this run.** The block is contiguous: it starts at the `// The
title-token hint…` comment above `the_title_token_hint_names_the_composer_disc_and_rating_tokens`,
immediately after the closing brace of
`play_url_overlay_buttons_and_backdrop_publish_their_messages`, and ends at the closing brace of
`preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop`, immediately before
the `// The Jump to time overlay draws…` comment above
`jump_time_overlay_draws_a_refused_seek_note`. It holds ten tests in source order:
`the_title_token_hint_names_the_composer_disc_and_rating_tokens`,
`preferences_overlay_draws_its_heading_label_and_close`,
`preferences_key_row_draws_its_labels_and_buttons_publish_their_messages`,
`preferences_overlay_omits_the_preview_line_without_preview_text`,
`preferences_overlay_draws_device_names_and_publishes_a_pick`,
`preferences_overlay_draws_the_skin_row_and_its_note`,
`preferences_overlay_draws_sign_out_only_when_signed_in`,
`preferences_overlay_draws_sign_in_again_only_after_signing_out`,
`preferences_overlay_draws_sign_in_for_a_retained_launch_token`, and
`preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop` (about 512 lines
with their comments). There is no local `use` inside the block.

The helper `preferences_element` must stay in `chrome.rs` because
`panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (which stays) samples the
`PREFERENCES` heading through it; widen it to `pub(super) fn` with its body unchanged, and have
the new module import it with `use super::chrome::preferences_element;`. Every other name the
moved tests use — `Element`, `Message`, `layout_capture`, `fill_base` — arrives through
`mod.rs`'s `use super::*;` glob, and their `super::super::view_preferences_overlay`,
`super::super::PreferencesState`, and `super::super::preferences::PREFERENCES_*` paths resolve
to the same `views` items from a sibling module at the same nesting depth.

**Approach and files.**

1. `src/ui/views/tests/chrome.rs`: cut the one contiguous block from the `// The title-token
   hint…` comment above `the_title_token_hint_names_the_composer_disc_and_rating_tokens` through
   the closing brace of `preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop`,
   keeping every comment and `#[test]` attribute. Change `fn preferences_element` to
   `pub(super) fn`, leaving its body and the helpers around it unchanged, and leave
   `panel_headings_draw_in_tape_gold_not_the_chrome_text_color`, every other test, and every
   other helper in place.
2. Create `src/ui/views/tests/preferences.rs`: a `//!` doc naming the subject (the Preferences
   overlay: its heading, settings labels, key row, Preview line, device/skin/account rows,
   stored notes, buttons, and backdrop), then `use super::*;`, then
   `use super::chrome::preferences_element;`, then the cut block verbatim.
3. `src/ui/views/tests/mod.rs`: register `mod preferences;` between `mod now_playing;` and
   `mod options;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: retarget the eight Pinned-by bullets that name a moved test and cite
   `src/ui/views/tests/chrome.rs` to cite `src/ui/views/tests/preferences.rs` instead: the
   `the_title_token_hint_names_the_composer_disc_and_rating_tokens` line; the
   `preferences_overlay_draws_its_heading_label_and_close` line; the
   `preferences_key_row_draws_its_labels_and_buttons_publish_their_messages` line; the
   `preferences_overlay_draws_device_names_and_publishes_a_pick` line; the
   `preferences_overlay_draws_sign_out_only_when_signed_in` line; the
   `preferences_overlay_draws_sign_in_again_only_after_signing_out` line; the
   `preferences_overlay_draws_sign_in_for_a_retained_launch_token` line; and the
   `preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop` line. The
   `preferences_overlay_omits_the_preview_line_without_preview_text` and
   `preferences_overlay_draws_the_skin_row_and_its_note` tests carry no pin. Guarantee wording
   and every other invariant section stay unchanged.

**Acceptance criteria.**

- `src/ui/views/tests/chrome.rs` defines none of the ten named tests, and its diff removes
  nothing else; `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` and every other
  remaining test keep their bodies, and `preferences_element` keeps its body with only its
  visibility widened.
- `src/ui/views/tests/preferences.rs` defines exactly those ten tests with their comments,
  `#[test]` attributes, names, inputs, and assertions unchanged.
- Behavior is unchanged: the Preferences overlay draws `PREFERENCES`, `Fade out (seconds):`,
  `Title format:`, the title-token hint naming `%c composer`, `%d disc`, and `%r rating`, the
  preview line, `Output device:`, and `Close`; the key row, device row, skin row, sign-out,
  sign-in-again, and retained-launch-token rows publish their documented messages and appear
  under the documented signed-in/signed-out conditions; a blank preview draws no `Preview:`
  line; and `Close` and the backdrop each publish one `TogglePreferences`.
- Test discovery lists each moved test once under `ui::views::tests::preferences` with its
  original leaf name, `make test-one TEST=preferences` runs them from the new home, and every
  remaining `chrome` test still runs.
- The eight moved Pinned-by lines in `docs/invariants.md` resolve to
  `src/ui/views/tests/preferences.rs`, the repo-hygiene check
  `every_pinned_by_entry_names_a_test_its_file_defines` passes, and no other Pinned-by line or
  guarantee wording changes.
- `make check` exits 0; production code, `docs/usage.md`, `src/ui/tests/mod.rs`, other view test
  modules, and screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `src/ui/views/tests/chrome.rs`, and
`docs/invariants.md`: the landed Save/Rename/Delete preset extraction from this same file
explicitly left the Preferences tests in `chrome.rs` for later cuts, and no Planned entry,
no pending plan, and no Done entry covers this cut. The pending changes touch
`src/settings/cache/tests.rs` and `src/apple_music/rest/tests/library.rs`, not this file. Out of
scope: production code, the About, Jump to time, Save list, Play URL, Add to list,
title-bar, and panel-heading tests that stay, the handler-level Preferences tests under
`src/ui/tests/`, and any assertion or wording change.

**Size.** Ten adjacent tests plus their comments (about 512 lines) moved verbatim into a new
sibling module, one module registration, one visibility widening, and eight documentation
retargets — no new production code and no test logic.

## Done
