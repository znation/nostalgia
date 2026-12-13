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

### Move the IPC connection I/O tests out of `src/ipc/tests.rs` into a focused `connection_io.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/ipc/tests.rs` still mixes the wire round-trip, command mapping, and parser tests with
the listener and client connection tests. The eleven `#[cfg(unix)]` tests that exercise a real socket —
the acceptance round trip, accept-failure backoff, the client's send/read deadlines, the reply cap,
reply and refusal reporting, and the stale-socket launch race — form one subject: connection I/O.
Move them verbatim into `src/ipc/tests/connection_io.rs` and leave every other test, import, and
helper in `src/ipc/tests.rs`.

**Ground truth verified this run.** The eleven tests are one contiguous block. It starts at the
`#[cfg(unix)]` immediately above `a_socket_round_trip_delivers_the_mapped_message`, right after the
closing brace of `fn test_socket_path_with_dir_mode`, and ends at the closing brace of
`two_launches_replacing_the_same_stale_socket_leave_one_live_listener` at end of file. In source
order they are `a_socket_round_trip_delivers_the_mapped_message`,
`an_accept_failure_reports_once_per_streak_and_pauses_before_retrying`,
`a_slow_client_is_bounded_by_one_deadline_for_the_whole_line`,
`a_byte_dripping_reply_is_bounded_by_one_client_deadline`,
`an_unreadable_reply_is_reported_as_unanswered_not_as_no_player`,
`a_reply_that_fills_the_cap_without_a_newline_is_unanswered`,
`a_client_refuses_a_socket_in_a_directory_another_account_can_control`,
`a_garbled_line_gets_an_error_reply_and_delivers_nothing`,
`a_refusal_from_a_running_player_is_not_reported_as_no_player`,
`sending_with_no_listener_is_an_error`, and
`two_launches_replacing_the_same_stale_socket_leave_one_live_listener` (about 369 lines), each with
its leading comment. The block defines no helper. It calls `test_socket_path`,
`test_socket_path_with_dir_mode`, `spawn_listener`, `send`, `SendFailure`, `Command`, `Message`, and
`SOCKET_FILE_NAME`; all resolve through the parent's `use super::*;`. The two `test_socket_path*`
helpers stay in `tests.rs`: `a_command_line_over_the_cap_is_refused`,
`a_command_line_over_the_cap_is_refused_before_connecting`,
`a_long_play_url_round_trips_through_the_listener`, and
`a_quit_command_is_acknowledged_and_reaches_the_player` still call them, as does
`src/ipc/tests/socket_path.rs`.

**Approach and files.**

1. `src/ipc/tests.rs`: cut the block verbatim, keeping every comment, `#[cfg(unix)]`, `#[test]`,
   and body. Leave the two helpers and every other test and import in place.
2. Create `src/ipc/tests/connection_io.rs`: a `//!` doc naming the subject (the listener's accept
   loop and the client's send/read deadlines, framing, and failure reports), then `use super::*;`,
   then the cut block in source order.
3. `src/ipc/tests.rs`: register `mod connection_io;` before `mod failure_reports;`, keeping the
   declarations alphabetical.
4. `docs/invariants.md`: retarget the Pinned-by bullets that name moved tests from
   `src/ipc/tests.rs` to `src/ipc/tests/connection_io.rs` —
   `a_client_refuses_a_socket_in_a_directory_another_account_can_control` (both its bullet and the
   prose reference in the `## Settings persistence` section that names it),
   `two_launches_replacing_the_same_stale_socket_leave_one_live_listener`,
   `a_refusal_from_a_running_player_is_not_reported_as_no_player`,
   `sending_with_no_listener_is_an_error`,
   `an_accept_failure_reports_once_per_streak_and_pauses_before_retrying`,
   `a_slow_client_is_bounded_by_one_deadline_for_the_whole_line`,
   `a_byte_dripping_reply_is_bounded_by_one_client_deadline`,
   `an_unreadable_reply_is_reported_as_unanswered_not_as_no_player`, and
   `a_reply_that_fills_the_cap_without_a_newline_is_unanswered`. The
   `an_accepted_reply_is_not_a_refusal` bullet, which stays in `src/ipc/tests.rs`, keeps its path.

**Acceptance criteria.**

- `src/ipc/tests/connection_io.rs` defines exactly the eleven tests above with their comments,
  attributes, inputs, and assertions unchanged; `src/ipc/tests.rs` defines none of them, and its
  diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `ipc::tests::connection_io` with its original leaf
  name; `make test-one TEST=connection_io` runs them and passes; the tests that stay in
  `src/ipc/tests.rs` and `src/ipc/tests/socket_path.rs` still run and pass.
- Every Pinned-by bullet naming a moved test cites `src/ipc/tests/connection_io.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the section prose names the new
  file for the moved client refusal; the unmoved `an_accepted_reply_is_not_a_refusal` pin keeps
  `src/ipc/tests.rs`.
- `make check` exits 0; no production code, `docs/usage.md`, or test logic changes.

**Size.** 369 lines of tests moved verbatim, one module doc and declaration, and ten documentation
retargets — no production code, no test logic, and no fixture change.

### Move the browse mapping tests out of `src/apple_music/rest/tests/library.rs` into a focused `browse_mappings.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` (686 lines) still mixes the three browse
mappings with the whole-library reads, their caches, the single-song read, and the path encoder.
The three response mappings and their two id-encoding tests form one subject — what
`get_favorite_artists`, `get_albums_by_artist`, and `get_songs_from_album` request and how they
map the answer — so move their five tests verbatim into a new sibling
`src/apple_music/rest/tests/browse_mappings.rs`. No production code and no test-body changes; the
whole-library tests, `get_library_song_*`, `encode_path_segment_*`, and the shared
`assert_follows_next_page` helper stay in the parent.

**Ground truth verified this run.** The five tests are one contiguous block at the top of the
file. It starts at the `#[test]` above `fn favorite_artists_map_library_json` (line 3, right after
the parent's `use super::*;`) and ends at the closing brace of
`fn songs_from_album_percent_encodes_the_id` (line 108), followed by the blank line at line 109.
In source order the tests are `favorite_artists_map_library_json`,
`albums_by_artist_map_library_json_and_set_the_artist_id`,
`songs_from_album_map_library_json_and_set_the_album_id`,
`albums_by_artist_percent_encodes_the_id`, and `songs_from_album_percent_encodes_the_id`. Line 110
begins the `/// A two-page query is read in full` doc above `pub(super) fn
assert_follows_next_page`. The five tests define no fixture, helper, or constant of their own; they
use `library_over`, `StubTransport`, `rest_session`, `assert_single_call`, `EMPTY_DATA_BODY`,
`sample_artist`, `sample_album`, `sample_song`, `Artist`, `Album`, and `Song`, all reachable
through the parent's `use super::*;` as in `search.rs` and `all_albums.rs`.

**Approach.**
1. New `src/apple_music/rest/tests/browse_mappings.rs`: a `//!` doc saying it pins how the browse
   queries read the library artists, albums, and songs, map them, and percent-encode the
   artist/album id in the path; then `use super::*;`; then the five cut tests in their original
   order with their comments, attributes, inputs, and assertions unchanged.
2. `src/apple_music/rest/tests/library.rs`: cut from the `#[test]` above
   `favorite_artists_map_library_json` through the blank line after
   `songs_from_album_percent_encodes_the_id`'s closing brace. Keep the parent's `use super::*;`
   line, the blank line after it, and the `assert_follows_next_page` doc and function; nothing
   else in the parent changes.
3. `src/apple_music/rest/tests/mod.rs`: declare `mod browse_mappings;` between `mod all_albums;`
   and `mod error_reports;`.

**Acceptance criteria.**

- `src/apple_music/rest/tests/browse_mappings.rs` defines exactly the five tests above with their
  comments, attributes, inputs, and assertions unchanged; `src/apple_music/rest/tests/library.rs`
  defines none of them, and its diff removes nothing beyond the five tests and their separator
  blank line.
- Test discovery lists each moved test once under
  `apple_music::rest::tests::browse_mappings` with its original leaf name; `make test-one
  TEST=browse_mappings` runs them and passes; the tests that stay in `library.rs`, including
  `get_all_songs_follows_a_next_page`, `get_library_song_maps_the_single_resource`, and
  `encode_path_segment_applies_the_rfc_3986_rule_to_every_ascii_byte`, still run and pass.
- `make check` exits 0; no production code, `docs/usage.md`, or guarantee wording changes. No
  `docs/invariants.md` pin names any of the five tests (its `src/apple_music/rest/tests/library.rs`
  pins name only the whole-library and album-duration tests), so `docs/invariants.md` is unchanged
  and `every_pinned_by_entry_names_a_test_its_file_defines` still passes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, `docs/`, and
`src/apple_music/rest/tests/` for each of the five test names and for `browse_mappings`: no Planned
entry and no Done entry moves this block, no `browse_mappings.rs` exists, and the landed search
split names "the favourite-artist/album/song mapping" only as out of scope. The in-flight
report_text change edits `src/settings/cache/tests.rs`, and the landed connection_io change edited
`src/ipc/tests.rs`; neither touches `src/apple_music/rest/tests/library.rs` or its `mod.rs`. Out of
scope: production code,
`assert_follows_next_page`, the whole-library songs/durations read-and-cache tests,
`get_library_song_*`, and `encode_path_segment_*`.

**Size.** 106 lines of tests moved verbatim, one module doc and declaration, and no documentation
retargets — no production code, no test logic, and no fixture change.

## Done
