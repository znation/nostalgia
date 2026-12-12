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
