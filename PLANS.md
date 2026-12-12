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

### Move the REST error-report tests out of `src/apple_music/rest/tests/library.rs` into a focused `error_reports.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (1,030 lines) still mixes browse and search
mapping, whole-library reads with their caching, and the client's error reporting. The error
reports are one contiguous tail subject — a transport failure surfacing as its bare cause, a
malformed or wrong-envelope body, and a nameless or blank-id resource being rejected — so move
that block verbatim into a sibling `src/apple_music/rest/tests/error_reports.rs` beside the
`all_albums.rs`, `playlist_reads.rs`, and `playlist_writes.rs` splits. No production code and no
test-body changes.

**Ground truth verified this run.** The block runs from the `#[test]` immediately above
`transport_error_propagates_the_bare_cause` (the line after the closing brace of
`encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`, separated by one blank line)
through `blank_song_id_is_an_error`'s closing brace, which is the file's last line: 147 lines
holding these twelve tests in source order: `transport_error_propagates_the_bare_cause`,
`albums_by_artist_transport_error_propagates_the_bare_cause`,
`songs_from_album_transport_error_propagates_the_bare_cause`,
`malformed_json_surfaces_the_parse_error`,
`valid_json_that_is_not_the_collection_envelope_names_the_envelope`,
`nameless_artist_is_an_error_naming_its_id`, `blank_album_name_is_an_error`,
`nameless_song_is_an_error`, `a_resource_without_attributes_is_rejected_as_nameless`,
`blank_artist_id_is_an_error`, `blank_album_id_is_an_error`, and `blank_song_id_is_an_error`. The
block declares no helper, `use`, constant, or type. It calls `error_over`,
`transport_error_over`, `rest_session`, `RestLibrary`, and `AppleMusicError`; the three helpers are
defined in the parent `src/apple_music/rest/tests/mod.rs`, and a child module reaches all of them
through `use super::*;` (as `all_albums.rs` and `playlist_reads.rs` already do).

**Approach and files.**

1. `src/apple_music/rest/tests/library.rs`: cut from that `#[test]` through `blank_song_id_is_an_error`'s
   closing brace, keeping every `#[test]` attribute and comment; the file then ends after
   `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`'s closing brace. Leave the
   blank line before it.
2. Create `src/apple_music/rest/tests/error_reports.rs`: a `//!` doc naming the subject (how the
   client reports a transport failure, a malformed or wrong-envelope body, and a nameless or
   blank-id resource), a blank line, `use super::*;`, then the twelve tests verbatim in source
   order.
3. `src/apple_music/rest/tests/mod.rs`: insert `mod error_reports;` between `mod all_albums;` and
   `mod library;`, keeping the declarations alphabetical.
4. `docs/invariants.md`: no change. No Pinned-by bullet and no prose sentence in that file names
   any of the twelve moved tests; its `library.rs` pins name the read and cache tests that stay.

**Acceptance criteria.**

- `src/apple_music/rest/tests/error_reports.rs` defines exactly those twelve tests with their
  `#[test]` attributes, comments, names, inputs, and assertions unchanged;
  `src/apple_music/rest/tests/library.rs` defines none of them and ends after
  `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`; the parent's diff removes
  nothing beyond the block and its separating blank line.
- `src/apple_music/rest/tests/mod.rs` declares `mod error_reports;` between `mod all_albums;` and
  `mod library;`.
- Behavior is unchanged: a transport failure still reports the bare cause (`network down`) for the
  favorite-artists, albums-by-artist, and songs-from-album queries; a non-JSON body still reports
  `response was not valid JSON: …`; a valid body that is not the collection envelope still reports
  `response did not match the Apple Music collection envelope: …`; a resource without a name still
  reports `response carried <kind> "<id>" without a name`; and a blank id still reports
  `response carried <kind> with a blank id (got "<id>")`, with the missing-attributes case probing
  artist, album, and playlist.
- Test discovery lists each moved test once under `apple_music::rest::tests::error_reports` with its
  original leaf name; `make test-one TEST=error_reports` runs and passes; the tests that stay,
  including `get_album_durations_reports_a_transport_error_bare` and the two
  `encode_path_segment_*` tests, still run.
- `docs/invariants.md` is unchanged, so `every_pinned_by_entry_names_a_test_its_file_defines`
  passes.
- `make check` exits 0; production code, `docs/usage.md`, and the other test modules are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/apple_music/` for `error_reports` and each of the twelve test names: no Planned entry and no
Done entry moves this block. The landed splits of this file (`all_albums.rs`, `playlist_reads.rs`,
`playlist_writes.rs`, `song_attributes.rs`) each moved a different group; the playlist-writes plan
names `blank_song_id_is_an_error` only as the boundary it cut after. No pending change edits
`src/apple_music/rest/tests/library.rs` or the `## Album durations` and whole-library cache
sections: the pending change edits `src/ui/tests/save_list_tests.rs`, `src/ui/tests/mod.rs`, and
the Saved playlists, Command line, and REST rate limiting invariant sections. Out of scope:
production code, the two `encode_path_segment_*` tests and every other test left in
`library.rs`, and all guarantee wording.

**Size.** 147 lines of tests moved verbatim, one module doc and declaration, no documentation
retargets, and no production code.

## Done
