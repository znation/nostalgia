# Plans

## Planned

### Move the timer-thread refusal and thread-name tests out of `src/ui/tests/subscriptions_tests.rs` into a focused `timer_thread_tests.rs` module (planned 2026-12-04 by the plan role)

**Goal.** `src/ui/tests/subscriptions_tests.rs` is 815 lines and 26 `#[test]`
functions — the largest test module in `src/ui/tests/` outside `support.rs`. Two
kinds of test share it: how many subscriptions `subscriptions` returns for each
input, and what happens to the three timer threads themselves (a refused
`std::thread::spawn` ends the tick stream instead of panicking the event loop,
the failure report names the cause and the loss, the thread carries its name).
Move the second kind — 9 tests plus the three private helpers only they call —
into a new sibling `src/ui/tests/timer_thread_tests.rs`, so each file reads in
one sitting and the timer-thread guarantees in `docs/invariants.md`
(`## Now Playing label`, `## Preview spectrum`) name one small file. This
follows the landed `position_poll_tests.rs` / `position_tick_tests.rs` /
`spectrum_tests.rs` splits, which moved the same subsystem's other tests out of
that file.

**Approach.** Move four blocks — 9 `#[test]` functions and 3 private helpers —
out of `src/ui/tests/subscriptions_tests.rs` into a new file whose only header
line is `use super::*;` (as `position_tick_tests.rs` and `spectrum_tests.rs`
do; `TASK_TIMEOUT`, `await_or_timeout`, and the `spawn_*_thread` / `*_tick_stream_with`
/ `*_thread_failure_report` items all reach it through the parent's `use
super::*;` plus `mod support; use support::*;`), then add `mod timer_thread_tests;` to
the alphabetical `mod` list in `src/ui/tests/mod.rs` — between
`mod subscriptions_tests;` and `mod title_drag_tests;`.

1. The marquee trio, each with its leading comment block: from the comment
   starting "A refused timer thread must not take the player down" through
   `the_marquee_thread_is_named_nostalgia_marquee`. It holds
   `a_refused_marquee_thread_ends_the_tick_stream_instead_of_panicking`,
   `a_refused_marquee_thread_reports_the_cause_and_the_loss`, and
   `the_marquee_thread_is_named_nostalgia_marquee`. The test before it,
   `marquee_ticks_keep_ticking_when_the_receiver_falls_behind`, and the one
   after it, `track_selected_resets_the_marquee_offset`, stay.
2. The position trio: from the comment starting "A refused poll thread must not
   take the player down" through
   `the_position_thread_is_named_nostalgia_position_poll` —
   `a_refused_position_thread_ends_the_tick_stream_instead_of_panicking`,
   `a_refused_position_thread_reports_the_cause_and_the_loss`,
   `the_position_thread_is_named_nostalgia_position_poll`. The test before it,
   `position_tick_stream_emits_position_ticks`, and the one after it,
   `spectrum_tick_stream_emits_spectrum_ticks`, stay.
3. The spectrum trio: from the comment starting "A refused spectrum poll thread
   must not take the player down" through
   `the_spectrum_thread_is_named_nostalgia_spectrum_poll` —
   `a_refused_spectrum_thread_ends_the_tick_stream_instead_of_panicking`,
   `a_refused_spectrum_thread_reports_the_cause_and_the_loss`,
   `the_spectrum_thread_is_named_nostalgia_spectrum_poll`.
4. The three private helpers with their `///` doc comments, which sit after
   block 3 and before the comment above
   `title_drag_listener_is_subscribed_only_while_dragging_and_maps_pointer_events`
   (that test stays): `assert_refused_thread_ends_the_tick_stream`,
   `assert_report_names_the_cause_and_the_loss`, `reported_thread_name`.

Move each block's leading comment/doc comment with it and change nothing else —
no assertion, thread name, or comment reworded. Every call site of the three
helpers is inside the moved set (`grep -n` for each helper name in the original
file lists only the moved tests plus the helper definitions), so after the move
neither file warns about an unused function; the helpers staying in
`subscriptions_tests.rs` (`subscription_count`, the `Active` struct) are called
only by staying tests. Nothing under `src/ui/subscriptions/` changes.

Then retag `docs/invariants.md`: it names
`src/ui/tests/subscriptions_tests.rs` in 36 pinned-by
`- \`…\` (in \`…\`)` bullets and one prose paragraph. Exactly 12 of those bullets
name a moved test — the 3 position, 3 spectrum, and 3 marquee bullets in
`## Now Playing label`, plus the 3 spectrum bullets in `## Preview spectrum` —
so change those 12 bullets' path to `src/ui/tests/timer_thread_tests.rs`. Leave
the other 24 bullets (the `subscription_count` timer-subscription pins, the
tick-stream pins, the marquee-offset, Escape, options-key, and title-drag pins)
pointing at `subscriptions_tests.rs`. Leave the prose alone: the paragraph that
names the file (`## Now Playing label`'s marquee paragraph) names only staying
tests (`autoscroll_off_silences_the_marquee_and_the_drag_guard_wins`), and every
bare mention of a moved test name in the whole file is one of those 12 bullets —
so nothing else goes stale.

**Files touched:** `src/ui/tests/subscriptions_tests.rs`,
`src/ui/tests/timer_thread_tests.rs` (new), `src/ui/tests/mod.rs`,
`docs/invariants.md`.

**Acceptance criteria.**

- `src/ui/tests/timer_thread_tests.rs` is 161 lines holding 9 `#[test]`
  functions and 3 private helpers; `src/ui/tests/subscriptions_tests.rs` drops
  to 652 lines and still holds 17 `#[test]` functions. A sorted-line diff of the
  pre-change `subscriptions_tests.rs` against `subscriptions_tests.rs` +
  `timer_thread_tests.rs` shows `use super::*;` as the only added line and
  nothing removed.
- No test leaves the suite: `cargo test --locked -- --list` lists the same test
  set before and after, with the 9 moved ones reading
  `ui::tests::timer_thread_tests::…` instead of
  `ui::tests::subscriptions_tests::…`. `make test-one
  TEST=a_refused_marquee_thread` reaches the 2 moved marquee tests, `TEST=a_refused_position_thread`
  the 2 moved position tests, `TEST=a_refused_spectrum_thread` the 2 moved
  spectrum tests, `TEST=thread_reports_the_cause` those 3 report tests and no
  others, and `TEST=thread_is_named` the 3 moved name tests plus
  `settings::writer::tests::the_settings_writer_thread_is_named_nostalgia_settings_writer`
  in another module and nothing in `subscriptions_tests`.
- The timer-thread contract is unchanged: `the_marquee_thread_is_named_nostalgia_marquee`
  still requires the thread name to read exactly `nostalgia-marquee`, and
  `a_refused_spectrum_thread_reports_the_cause_and_the_loss` still requires the
  report for an error reading `no threads left` to contain both `no threads left`
  and `will not update`.
- `make check` passes, including the pinned-by scan: before retagging,
  `cargo test --locked -- repo_hygiene` fails with exactly 12
  `src/ui/tests/subscriptions_tests.rs does not define …` lines — one per
  pinned bullet listed above (3 position, 3 spectrum, 3 marquee in
  `## Now Playing label`; 3 spectrum in `## Preview spectrum`); after retagging
  those 12 bullets it is green.

**Verified as planned.** I performed the split in this worktree: the new file was
161 lines with 9 `#[test]` functions and `subscriptions_tests.rs` fell to 652
lines with 17, `cargo fmt --check` was clean, `cargo test --locked -- --list`
listed the same test set as before with the 9 under
`ui::tests::timer_thread_tests::`, the filters above matched those counts, and
`make check` exited 0 after retagging the 12 bullets — before retagging,
`cargo test --locked -- repo_hygiene` failed with exactly those 12 `does not
define` lines. The code and `docs/invariants.md` were then reverted, so this
plan's only change is PLANS.md.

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
