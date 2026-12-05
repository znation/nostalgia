# Plans

## Planned

### Move the OPTIONS overlay tests out of `src/ui/views/tests/chrome.rs` into a focused `options.rs` sibling module (planned 2026-12-04 by the plan role)

**Why:** `src/ui/views/tests/chrome.rs` is 870 lines — the project's largest view
test file — and holds 20 `#[test]` functions across five unrelated surfaces: the
title band and title bar, the tape-gold panel headings, the ABOUT overlay, the
OPTIONS overlay, and the JUMP-TO-TIME and SAVE-PRESET overlays. Only two of those
tests exercise `src/ui/views/options.rs`. The file's name promises chrome (band
and title-bar) tests and delivers the whole overlay suite. Every sibling view
already owns a same-named module in `src/ui/views/tests/` (`about.rs`,
`file_info.rs`, `jump_time.rs`, `equalizer.rs`), so OPTIONS is the gap; moving its
two tests follows the convention this tree already uses rather than inventing one.

**Approach:** create `src/ui/views/tests/options.rs` and move the OPTIONS block
over verbatim: the `options_overlay_element(all_on: bool)` test helper (the
`///`-documented function that draws the overlay over a blank full-space base) and
`options_overlay_draws_each_row_with_its_state` plus
`options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`. Those
two tests are contiguous in `chrome.rs` — the helper sits just after
`title_bar_centers_its_name_between_its_edge_controls`, and the second test ends
just before `transport_options_button_publishes_toggle_options` — so nothing has to
be picked out of the middle of the file. The new module needs only `use super::*;`
and keeps the existing `super::super::OptionsState` /
`super::super::view_options_overlay` paths, which resolve to the same items from a
sibling module. Widen the helper to `pub(super) fn options_overlay_element(...)`
and add `use super::options::options_overlay_element;` near the top of `chrome.rs`,
because `transport_options_button_opens_the_options_overlay_from_a_click` stays
behind and builds its base with that helper. Register the module with one line in
`src/ui/views/tests/mod.rs`: `mod options;`, placed alphabetically between
`mod now_playing;` and `mod seek_wheel;`. Retag the two pinned-by bullets in
`docs/invariants.md` under `## Options panel`, changing only their `(in …)` path to
`src/ui/views/tests/options.rs`; leave that section's third bullet,
`transport_options_button_publishes_toggle_options`, pointing at `chrome.rs`
because that test stays.

**Files touched:** `src/ui/views/tests/options.rs` (new),
`src/ui/views/tests/chrome.rs` (block removed, one `use` line added),
`src/ui/views/tests/mod.rs` (one `mod` line), `docs/invariants.md` (two bullets).

**Acceptance:**

- `src/ui/views/tests/chrome.rs` drops to 571 lines and 18 `#[test]` functions;
  the new `src/ui/views/tests/options.rs` is 301 lines holding 2 `#[test]`
  functions plus the one `pub(super)` helper.
- The two moved tests report under their new module:
  `cargo test --locked -- --list options_overlay` lists
  `ui::views::tests::options::options_overlay_draws_each_row_with_its_state` and
  `ui::views::tests::options::options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`
  and no longer lists them under `chrome`, while `--list transport_options_button`
  still lists `ui::views::tests::chrome::transport_options_button_publishes_toggle_options`.
- Nothing outside those two test files names the moved tests or the helper: a tree
  grep for `options_overlay_element`,
  `options_overlay_draws_each_row_with_its_state`, and
  `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop` finds
  only the two retagged invariants bullets, and
  `cargo test --locked -- repo_hygiene` passes.
- The OPTIONS contract is unchanged: the rows still draw `Always on top: On`, the
  library row `Library: Hidden` against the library-off base and `Library: Shown`
  against the all-on one; the click test still expects `SetAlwaysOnTop(true)`,
  `SetRepeat(true)`, `SetShuffle(true)`, `AdvanceToNextTrack`, `ClosePanel`, and a
  `Message::Ignore` from the row text, and `ToggleOptions` exactly once from the
  transport button test that stays in `chrome.rs`.
- `make check` passes, including the pinned-by scan: before retagging,
  `cargo test --locked -- repo_hygiene` fails with exactly two `does not define`
  lines naming `options_overlay_draws_each_row_with_its_state` and
  `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`. Do
  not change any view, any assertion, or `src/ui/views/tests/mod.rs` beyond adding
  that one `mod` line.

**Verified for planning (2026-12-04, then reverted):** the split was carried out as
described — `chrome.rs` fell to 571 lines and `options.rs` was 301 lines, the
`--list` filters above matched those tests under their new module, `repo_hygiene`
failed with exactly the two lines quoted, and `make check` exited 0 after retagging
both bullets. The new files and the `chrome.rs` / `mod.rs` / `docs/invariants.md`
edits were then reverted, so this plan's only change is PLANS.md.

## Done
