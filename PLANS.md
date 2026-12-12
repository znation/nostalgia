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

### Move the saved-list settings tests out of `src/settings/tests.rs` into a focused `saved_lists.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,494 lines) still mixes the whole settings round-trip suite —
every seeded field, the equalizer curves, the bookmark and note lines, the window state — with the
saved-list file format. Four adjacent tests cover that format: the repeated `user_playlist=` lines
and their round-trip, the `user_playlist_remote=` ids that follow them, the id cap that trims a
corrupted line, and a player-sized list surviving whole. Move them verbatim into a sibling module
so the saved-list parse and write contract reads in one place. No production code and no test-body
changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment line
"// The saved song lists are a repeated `user_playlist=` line: every" — the second paragraph of the
comment above `user_playlist_lines_round_trip_and_skip_the_malformed_ones`; the paragraph before it
(the saved `eq_custom_preset=` curves) describes tests that stay. It ends at the closing brace of
`a_player_sized_user_playlist_survives_the_parse`, immediately before the comment "// The signed-out
Recently Played list is one `recently_played=` line of". The four tests in source order are
`user_playlist_lines_round_trip_and_skip_the_malformed_ones`,
`user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones`,
`a_bloated_user_playlist_line_keeps_only_the_leading_ids`, and
`a_player_sized_user_playlist_survives_the_parse` (about 131 lines with their comments). They use
only `Settings` and `text::SAVED_PLAYLIST_ID_LIMIT`, which the parent reaches through its own
`use super::*;` and the child reaches through `use super::*;`.

**Approach and files.**

1. `src/settings/tests.rs`: cut that contiguous block, comments, `#[test]` attributes, and bodies
   verbatim. The file then goes from the saved-curves comment straight to the blank line before the
   Recently Played comment.
2. New `src/settings/tests/saved_lists.rs`: a `//!` doc naming the coverage (the `user_playlist=`
   lines, the `user_playlist_remote=` ids, the id cap, and a player-sized list), then
   `use super::*;`, then the moved block verbatim in source order — the same shape as the sibling
   `line_breaks.rs` and `parse_reports.rs`.
3. `src/settings/tests.rs`: register `mod saved_lists;` among the declarations at the top, after
   `mod parse_reports;` and before `mod window_state;`.
4. `docs/invariants.md`: retarget the four pins for these test names, under the settings file-format
   section, from `src/settings/tests.rs` to `src/settings/tests/saved_lists.rs`. The test names are
   unchanged, so the pinned guarantees and the doc comment in `src/settings/text/mod.rs` that names
   two of them need no edit.
5. `docs/usage.md` and the screenshots: unchanged — nothing visible to the player changes.

**Acceptance criteria.**

- `src/settings/tests/saved_lists.rs` defines exactly those four tests with their comments, names,
  inputs, and assertions unchanged, and `src/settings/tests.rs` defines none of them; the diff
  removes nothing beyond the block and its separating blank line.
- `src/settings/tests.rs` declares `mod saved_lists;` after `mod parse_reports;`.
- Test discovery lists the four under `settings::tests::saved_lists::` with their original leaf
  names, and they pass.
- `docs/invariants.md` carries each of the four bullets with the path `src/settings/tests/saved_lists.rs`
  and no bullet still points one of them at `src/settings/tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** `src/settings/tests/saved_lists.rs` does not exist. Grepped `PLANS.md`,
`PLANS-DONE.md`, `docs/`, and `src/settings/` for the four test names and `saved_lists`: the only
hits are the tests themselves, their `docs/invariants.md` pins, and the `src/settings/text/mod.rs`
doc comment; no plan moves them. The just-merged `line_breaks.rs` split moved the line-break writer
tests, a different block, and no pending plan edits `src/settings/tests.rs`. Out of scope:
production code, the test bodies, the three Recently Played tests that follow the block, the
bookmark and note line tests, and the equalizer-curve tests whose comment paragraph stays.

**Size.** About 131 lines moved verbatim, one module doc and declaration, and four documentation
path retargets — no production code, no test logic, and no fixture or helper change.

## Done
