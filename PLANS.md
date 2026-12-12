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

### Move the library playlist-read tests out of `src/apple_music/rest/tests/library.rs` into a focused `playlist_reads.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (1,161 lines) still mixes favourite artists, the
artist and album song reads, search, the flat all-songs list, album durations, playlist reads, and
the path-encoding helpers. Reading playlists is one subject — how `get_all_playlists` maps the
library-playlists collection and how `get_songs_from_playlist` maps one playlist's tracks, including
pagination, percent-encoding, and failure reports — so give its nine adjacent tests their own sibling
module and leave the other subjects where they are. No production code and no test-body changes.

**Dedupe and scope.** `src/apple_music/rest/tests/playlist_reads.rs` does not exist, and neither
`PLANS.md` nor `BUGS.md` mentions the nine test names, `playlist_reads`, or a split of the
playlist-read tests; the archived `all_albums` split (PLANS-DONE.md, 2026-12-12) explicitly left the
"playlist-read" tests in `library.rs`, so this is the split it deferred. The pending changes edit
`src/settings/tests.rs`, `src/ui/tests/window_tests.rs` + `src/ui/tests/mod.rs`,
`src/settings/cache/tests.rs`, and `src/ipc/tests.rs` + `docs/invariants.md`; none edits
`src/apple_music/rest/tests/`. Out of scope: production code, the search, song, album-duration, and
validation tests that stay, and the shared helpers in `library.rs` and the parent `tests` module.

**Ground truth verified this run.** The nine tests form one contiguous block. It starts at the
`#[test]` immediately before `get_all_playlists_maps_the_library_playlists_collection` (after the
closing brace of `get_all_songs_rejects_a_nameless_song`) and ends at the closing brace of
`get_songs_from_playlist_rejects_a_nameless_song`, immediately before the comment "// An album whose
songs straddle a page boundary still sums into one total." — 130 lines. In source order:
`get_all_playlists_maps_the_library_playlists_collection`,
`get_all_playlists_follows_a_next_page`, `get_all_playlists_reports_a_transport_error_bare`,
`get_all_playlists_rejects_a_nameless_playlist`,
`get_songs_from_playlist_maps_the_playlist_tracks_collection`,
`get_songs_from_playlist_percent_encodes_the_playlist_id`,
`get_songs_from_playlist_reports_a_transport_error_bare`,
`get_songs_from_playlist_follows_a_next_page`, and
`get_songs_from_playlist_rejects_a_nameless_song`. The block declares no helper and no local `use`.
It calls `library_over`, `error_over`, `transport_error_over`, `StubTransport`, `rest_session`,
`assert_single_call`, `sample_playlist`, and `EMPTY_DATA_BODY`, which the parent `tests` module
supplies through `use super::*;`, plus `assert_follows_next_page`, which lives in `library.rs` and
is already `pub(super)` (the `all_albums` split widened it); the new module reaches it with
`use super::library::assert_follows_next_page;`, as `all_albums.rs` does.

**Approach and files.**

1. `src/apple_music/rest/tests/library.rs`: cut the block from that `#[test]` through the closing
   brace of `get_songs_from_playlist_rejects_a_nameless_song`, keeping every leading comment,
   doc comment, and `#[test]` attribute; leave every other test and import in place and leave
   `assert_follows_next_page` `pub(super)`.
2. Create `src/apple_music/rest/tests/playlist_reads.rs`: a `//!` doc naming the subject (how the
   library's playlists and one playlist's tracks are read, mapped, paginated, and reported), a blank
   line, `use super::library::assert_follows_next_page;`, `use super::*;`, then the cut block
   verbatim.
3. `src/apple_music/rest/tests/mod.rs`: register `mod playlist_reads;` between `mod paging;` and
   `mod playlist_writes;`, keeping the alphabetical one-per-line list.
4. `docs/invariants.md`: no edit. A grep of the file finds no `Pinned by` bullet naming any of the
   nine tests or the playlist-read subject, so no pin moves and
   `every_pinned_by_entry_names_a_test_its_file_defines` is unaffected. Nothing visible to the
   player changes, so `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/apple_music/rest/tests/playlist_reads.rs` defines exactly the nine tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/apple_music/rest/tests/library.rs` defines none of them; the parent's diff removes nothing
  beyond the moved block.
- `src/apple_music/rest/tests/mod.rs` declares `mod playlist_reads;` between `mod paging;` and
  `mod playlist_writes;`.
- Test discovery lists each moved test once under `apple_music::rest::tests::playlist_reads` with
  its original leaf name; `make test-one TEST=playlist_reads` runs them and passes; the tests that
  stay, including `get_all_songs_rejects_a_nameless_song` and
  `get_album_durations_sums_an_album_across_pages`, still run.
- Behavior is unchanged: `get_all_playlists` reads `/v1/me/library/playlists`, maps each playlist's
  id and name, follows a same-origin next link, reports a transport failure as its bare cause, and
  rejects a nameless playlist naming its id; `get_songs_from_playlist` reads
  `/v1/me/library/playlists/{percent-encoded id}/tracks`, maps each track to a `Song` with an empty
  `album_id`, follows a next link, reports a transport failure as its bare cause, and rejects a
  nameless song naming its id.
- `every_pinned_by_entry_names_a_test_its_file_defines` still passes with `docs/invariants.md`
  unchanged; `make check` exits 0; production code, `docs/usage.md`, the other test modules, and
  screenshots are unchanged.

**Size.** About 130 lines moved verbatim, one module doc and one declaration, and no documentation
retargets — no production code, no test logic, and no fixture or helper change.

## Done
