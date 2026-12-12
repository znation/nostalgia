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

### Move the Recently Added and Recently Played REST query tests out of `src/apple_music/tests/browse_rest.rs` into a focused `recently_added_and_played.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_rest.rs` (1,108 lines) still mixes the service's browse
reads — playlists, favorite artists, albums, All Songs, search — with the two "recent" queries:
`get_recently_added_albums` (the `recently-added` endpoint, then the songs collection for running
times) and `get_recently_played_songs` (the played-tracks endpoint). Six adjacent tests cover
those two queries and their mapped rows, call URLs, failure propagation, and empty-result
behavior. Move them verbatim into a sibling module so the recently-added/played seam reads in one
place. No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// Recently
Added reads the `recently-added` endpoint, then the songs collection for running times, like All
Albums." immediately after the closing brace of
`a_signed_in_service_rejects_bad_input_without_sending_a_request`, and ends at the closing brace
of `get_recently_played_songs_returns_no_songs_for_an_empty_signed_in_result`, immediately before
the comment "// The per-artist Albums view's load reads the albums collection …" above
`get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list`. The six tests in source
order are `get_recently_added_albums_uses_the_rest_library_when_signed_in`,
`get_recently_added_albums_fails_when_the_album_durations_request_fails`,
`get_recently_played_songs_uses_the_rest_library_when_signed_in`,
`get_recently_added_albums_fails_when_the_albums_request_fails`,
`get_recently_played_songs_fails_when_the_request_fails`, and
`get_recently_played_songs_returns_no_songs_for_an_empty_signed_in_result` (about 107 lines with
their comments). They use only names the parent `src/apple_music/tests/mod.rs` already provides —
`StubTransport`, `EMPTY_DATA_BODY`, `signed_in_service`, `assert_call_urls`, `Album`, and
`AppleMusicError` — which the sibling modules reach through `use super::*;`.

**Approach and files.**

1. `src/apple_music/tests/browse_rest.rs`: cut that contiguous block, comments, `#[tokio::test]`
   attributes, and bodies verbatim. The file then goes from the closing brace of
   `a_signed_in_service_rejects_bad_input_without_sending_a_request` straight to the comment above
   `get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list`.
2. New `src/apple_music/tests/recently_added_and_played.rs`: a `//!` doc naming the coverage (the
   `recently-added` query and its running-time songs read, the played-tracks query, their mapped
   rows and call URLs, failure propagation, and the empty result), then `use super::*;`, then the
   moved block verbatim in source order — the same shape as the sibling `song_resolution.rs` and
   `browse_rest_playlist_writes.rs`.
3. `src/apple_music/tests/mod.rs`: register `mod recently_added_and_played;` immediately after
   `mod song_resolution;` in the declarations at the end of the file.
4. `docs/invariants.md`: unchanged. None of the six tests carries a pin there (grepped for each
   name), and no guarantee changes; nothing visible to the player changes, so `docs/usage.md` and
   the screenshot comparison do not apply.

**Acceptance criteria.**

- `src/apple_music/tests/recently_added_and_played.rs` defines exactly those six tests with their
  comments, names, inputs, and assertions unchanged, and `src/apple_music/tests/browse_rest.rs`
  defines none of them; the diff removes nothing beyond the block and its trailing blank line.
- `src/apple_music/tests/mod.rs` declares `mod recently_added_and_played;` after
  `mod song_resolution;`.
- Test discovery lists the six under `apple_music::tests::recently_added_and_played::` with their
  original leaf names, and they pass; `make test-one TEST=browse_rest` still runs the tests that
  stay in `browse_rest.rs`, including
  `get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list`.
- `make check` exits 0; production code, `docs/usage.md`, `docs/invariants.md`, and the other test
  modules are unchanged.

**Dedupe and scope.** `src/apple_music/tests/recently_added_and_played.rs` does not exist.
Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/`, and `src/apple_music/` for the six test names and
`recently_added_and_played`: the only hits are the finished song-id split's boundary prose (which
names `get_recently_played_songs_returns_no_songs_for_an_empty_signed_in_result` as the test that
precedes its own cut) and a finished REST-level recently-played plan that cites
`get_recently_played_songs_uses_the_rest_library_when_signed_in` as existing coverage — no plan
moves these six tests, and the REST-layer `src/apple_music/rest/tests/recently_played.rs` is a
different file. The pending settings line-break plan, the add-list split, and the preload split
touch `src/settings/tests.rs`, `src/ui/tests/`, and `src/audio/tests/`; none edits
`src/apple_music/tests/browse_rest.rs` or `src/apple_music/tests/mod.rs`. Out of scope: production
code, the test bodies, the four `skips_the_…_request_for_an_empty_…` tests that follow the block,
and the staying playlist, artist, album, and search tests.

**Size.** About 107 lines moved verbatim, one module doc and declaration — no documentation
retargets, no production code, no test logic, and no fixture or helper change.

## Done
