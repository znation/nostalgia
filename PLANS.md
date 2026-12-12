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

_None yet._

### Move the `add-list-to-list` route tests out of `src/ui/tests/add_to_list_tests.rs` into a focused `add_list_to_list_tests.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ui/tests/add_to_list_tests.rs` (984 lines) still mixes the `ADD TO LIST` panel's
single-song flows, its `add-selected-to-list` route, the `add-list-to-list` route, and the
OPTIONS-menu row. The `add-list-to-list` subject is contiguous: one fixture and seven tests pin
the `Add list to list` row's panel, the submitted append of every source id to a named target,
the signed-in mirror request, the remote `add-list-to-list` command with the panel closed, and
its refusals. The finished add-group and add-all splits took the blocks on either side and left
this one in place. Move it verbatim into a new module beside `add_to_list_tests.rs`, so the route
reads in one place. No production code and no test-body changes.

**Approach and files.**

- `src/ui/tests/add_to_list_tests.rs`: cut the one contiguous block from the doc comment that
  begins "A player showing the Playlists level with a saved source and target," immediately above
  `fn add_list_to_list_player` through the closing brace of
  `add_list_to_list_remote_is_a_noop_off_playlists_on_a_library_row_with_no_selection_an_empty_source_or_an_unknown_target`,
  which is immediately followed by `#[test]` above
  `fn options_add_to_list_opens_the_panel_for_the_current_track`. The block holds the
  `add_list_to_list_player` fixture and then these seven tests in source order:
  `add_list_to_list_submitted_appends_every_source_id_to_the_named_target`,
  `add_list_to_list_submitted_sends_one_bulk_append_for_a_mirrored_target`,
  `add_list_to_list_is_a_noop_off_playlists_on_a_library_row_with_no_selection_or_for_an_empty_list`,
  `add_list_to_list_remote_appends_every_source_id_with_the_panel_closed`,
  `add_list_to_list_remote_keeps_a_duplicate_and_appends_a_self_target_after_itself`,
  `add_list_to_list_remote_schedules_one_bulk_append_and_none_signed_out`, and
  `add_list_to_list_remote_is_a_noop_off_playlists_on_a_library_row_with_no_selection_an_empty_source_or_an_unknown_target`.
  `add_list_to_list_player` is called only by those seven tests, so nothing from the block stays
  behind.
- `src/ui/tests/mod.rs`: register `mod add_list_to_list_tests;` immediately before
  `mod add_to_list_all_tests;`, keeping the block's alphabetical order.
- New `src/ui/tests/add_list_to_list_tests.rs`: a `//!` doc naming the coverage (the `Add list to
  list` row's panel, the submitted append of every stored source id to the named target, the
  signed-in one-request mirror, and the remote `add-list-to-list` command with the panel closed),
  then `use super::add_to_list_tests::saved;` followed by `use super::*;`, then the moved fixture
  and tests verbatim in source order. The fixture builds its lists with `saved`, which stays in
  the parent as `pub(super) use ... as saved` and is imported explicitly because a sibling module
  cannot name it through the glob; every other name the block uses arrives through `use super::*;`
  exactly as it does for the tests that stay.
- `docs/invariants.md`: retarget the seven pins, from
  `(in `src/ui/tests/add_to_list_tests.rs`)` to
  `(in `src/ui/tests/add_list_to_list_tests.rs`)`, for
  `add_list_to_list_submitted_appends_every_source_id_to_the_named_target`,
  `add_list_to_list_submitted_sends_one_bulk_append_for_a_mirrored_target`,
  `add_list_to_list_is_a_noop_off_playlists_on_a_library_row_with_no_selection_or_for_an_empty_list`
  in `## Browse row context menu`, and
  `add_list_to_list_remote_appends_every_source_id_with_the_panel_closed`,
  `add_list_to_list_remote_keeps_a_duplicate_and_appends_a_self_target_after_itself`,
  `add_list_to_list_remote_schedules_one_bulk_append_and_none_signed_out`,
  `add_list_to_list_remote_is_a_noop_off_playlists_on_a_library_row_with_no_selection_an_empty_source_or_an_unknown_target`
  in `## Saved playlists`. Also retarget the `## Saved playlists` prose sentence "Pinned by the
  remote `add_list_to_list` tests in `src/ui/tests/add_to_list_tests.rs`." to the new path.

**Acceptance criteria.**

- The new module defines the `add_list_to_list_player` fixture and all seven tests above, and
  `src/ui/tests/add_to_list_tests.rs` defines none of them; the block moves verbatim, so every
  assertion and comment is unchanged.
- `src/ui/tests/mod.rs` declares `mod add_list_to_list_tests;` before `mod add_to_list_all_tests;`.
- In `docs/invariants.md`, each of the seven pins cites
  `src/ui/tests/add_list_to_list_tests.rs`, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes; no `## Saved playlists` prose still names `src/ui/tests/add_to_list_tests.rs` for the
  remote `add_list_to_list` tests.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and `src/ui/` for
the seven test names, `add_list_to_list_tests`, and `mod add_list_to_list`: no such module exists
and no plan moves these tests. The finished `add_to_list_group_tests` and `add_to_list_all_tests`
splits cut the two blocks adjacent to this one;
`an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids` lives in
`src/ui/tests/browse_context_tests.rs` and is not part of this route. Neither pending change
touches `src/ui/`. Out of scope: production code, the staying add-selected, submitted, and
OPTIONS-menu tests, the shared `saved`/`songs_player_with_selection` fixtures in the parent, and
any assertion or wording change.

**Size.** Seven adjacent tests plus their one local fixture (about 475 lines) moved verbatim into
a new sibling module, one module doc and registration, and seven pin retargets plus one prose
retarget — no production code and no test logic.

### Move the settings line-break writer tests out of `src/settings/tests.rs` into a focused `src/settings/tests/line_breaks.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/tests.rs` (1,642 lines) is still a single file for every settings-codec
subject. Four adjacent tests share one guarantee: a value carrying a line break — a custom
preset's name, a saved list's name, a played id, a saved list's song id — is written flattened to
spaces, so it stays one whole `key=value` row and round-trips without injecting a settings line
of its own. Give that subject a focused submodule; leave the preset, playlist, and
recently-played parse tests where they are. No production code and no test-body changes.

**Ground truth verified this run.** The four tests form one contiguous block: it starts at the
comment "// A saved custom's name is free text, but the file is line-based …" immediately after
the closing brace of `eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones`, and ends at
the closing brace of `a_line_broken_playlist_song_id_writes_one_whole_settings_line`, immediately
before `#[test] fn from_text_reads_the_last_band_and_trims_around_the_equals_sign`. The tests, in
source order, are `a_line_broken_preset_name_writes_one_whole_settings_line`,
`a_line_broken_playlist_name_writes_one_whole_settings_line`,
`a_line_broken_played_id_writes_one_whole_settings_line`, and
`a_line_broken_playlist_song_id_writes_one_whole_settings_line` (about 156 lines with their
comments). They use only `Settings`, `SavedPlaylist`, and `equalizer`, which
`src/settings/tests.rs` already resolves through its `use super::*;`.

**Dedupe and scope.** `src/settings/tests/line_breaks.rs` does not exist, and no Planned entry
or pending change moves these tests: the two in-flight plans split `src/audio/tests/worker.rs`
and `src/apple_music/tests/browse_rest.rs`, and the pending add-list split edits
`src/ui/tests/`. A grep of PLANS.md and PLANS-DONE.md for `line_broken` finds only the earlier
`src/settings.rs` → `src/settings/tests.rs` module move (which retargeted the same pins) and
bugfix records, no split of this block. The previous `window_state.rs` and `parse_reports.rs`
splits took other subjects from this file; this is the next clean cut. Out of scope: production
code, the remaining codec tests, and the archives' historical references.

**Approach and files.**

1. Create `src/settings/tests/line_breaks.rs` opening with a `//!` module doc naming the
guarantee, then `use super::*;` (the same shape as
`src/settings/cache/tests/writer_queue.rs`, which picks up its parent `tests.rs` imports this
way), then the four tests and their comments verbatim.
2. Delete that block from `src/settings/tests.rs` and add `mod line_breaks;` beside
`mod parse_reports;` and `mod window_state;` at the top of the file.
3. In `docs/invariants.md`, retarget the three `Pinned by` bullets that name the moved tests to
`src/settings/tests/line_breaks.rs`: `a_line_broken_played_id_writes_one_whole_settings_line`
under `## Signed-out Recently Played`, and `a_line_broken_playlist_name_writes_one_whole_settings_line`
and `a_line_broken_playlist_song_id_writes_one_whole_settings_line` under `## Saved playlists`.
`a_line_broken_preset_name_writes_one_whole_settings_line` has no `docs/invariants.md` pin. No
guarantee sentence changes, and nothing visible to the player changes, so `docs/usage.md` and the
`winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- The new file holds those four tests with their original bodies and assertions; those
definitions are absent from `src/settings/tests.rs`, whose remaining tests retain their bodies.
- Test discovery lists the four under `settings::tests::line_breaks::` with their leaf names, and
they pass, including the preset-name, playlist-name, played-id, and playlist-song-id cases.
- The three invariant bullets cite the new file; their guarantee wording is unchanged.
- `make check` passes with the submodule registered.

**Size.** About 156 lines moved verbatim, one module doc and declaration, and three documentation
retargets — no production code, no test logic, and no fixture or helper change.

## Done
