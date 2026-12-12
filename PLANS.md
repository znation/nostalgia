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

### Move the signed-in playlist-write tests out of `src/apple_music/tests/browse_rest.rs` into a focused `browse_rest_playlist_writes.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/browse_rest.rs` (1,273 lines) mixes the service's signed-in
playlist writes into its browse-read tests. Four write methods — create, delete, append tracks,
and rename — each have a signed-in test pinning the request the REST seam receives and a
signed-out twin pinning the `Auth` failure with no request. That is one subject; give it a
sibling module and leave the browse reads where they are. No production code and no test-body
changes.

**Ground truth verified this run.** The eight tests form one contiguous block at the end of the
file. It starts at the three-line comment beginning "// The service's one write routes through
the REST client's POST on a worker thread;" immediately above the `#[tokio::test]` for
`create_playlist_posts_through_the_rest_library_when_signed_in` (the test before it,
`get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list`, ends just above that
comment) and runs to the end of the file, the closing brace of
`rename_playlist_without_a_session_is_an_auth_error_and_issues_no_request` (164 lines with
their comments). The tests, in source order, are
`create_playlist_posts_through_the_rest_library_when_signed_in`,
`create_playlist_without_a_session_is_an_auth_error_and_issues_no_request`,
`delete_playlist_deletes_through_the_rest_library_when_signed_in`,
`delete_playlist_without_a_session_is_an_auth_error_and_issues_no_request`,
`add_playlist_tracks_posts_through_the_rest_library_when_signed_in`,
`add_playlist_tracks_without_a_session_is_an_auth_error_and_issues_no_request`,
`rename_playlist_patches_through_the_rest_library_when_signed_in`, and
`rename_playlist_without_a_session_is_an_auth_error_and_issues_no_request`. The block declares
no helper and no module-level `use`; every `fn` in it is one of those eight tests, each with a
leading comment and a `#[tokio::test]`. It uses `StubTransport`, `signed_in_service`,
`AppleMusicService`, `AppState`, `Arc`, and `serde_json`, all of which the parent `tests` module
in `src/apple_music/tests/mod.rs` supplies through its own `use super::*;` (the same way the
sibling `song_resolution.rs` resolves them). `signed_in_service` is defined in that parent
module, so nothing needs a visibility change.

**Approach and files.**

1. `src/apple_music/tests/browse_rest.rs`: cut the block from that three-line comment through
the end of the file, keeping every comment, `#[tokio::test]`, name, and body. Leave
`get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list` and every other test
and import in place.
2. Create `src/apple_music/tests/browse_rest_playlist_writes.rs`: a `//!` doc naming the subject
(the service's signed-in playlist writes and their signed-out `Auth` failures), then
`use super::*;`, then the cut block verbatim in source order.
3. `src/apple_music/tests/mod.rs`: register `mod browse_rest_playlist_writes;` immediately after
`mod browse_rest;` in the declarations at the end of the file, matching the surrounding
one-per-line style.
4. `docs/invariants.md`: retarget the four Pinned-by bullets in `## Saved playlists` that name a
moved test from `src/apple_music/tests/browse_rest.rs` to
`src/apple_music/tests/browse_rest_playlist_writes.rs`: the bullets for
`add_playlist_tracks_posts_through_the_rest_library_when_signed_in`,
`add_playlist_tracks_without_a_session_is_an_auth_error_and_issues_no_request`,
`delete_playlist_deletes_through_the_rest_library_when_signed_in`, and
`delete_playlist_without_a_session_is_an_auth_error_and_issues_no_request`. The create and
rename tests are pinned nowhere, and every other `browse_rest.rs` citation names a test that
stays.

**Acceptance criteria.**

- `src/apple_music/tests/browse_rest_playlist_writes.rs` defines exactly the eight tests above
with their comments, attributes, inputs, and assertions unchanged;
`src/apple_music/tests/browse_rest.rs` defines none of them, and its diff removes nothing beyond
the moved block.
- Test discovery lists each moved test once under
`apple_music::tests::browse_rest_playlist_writes` with its original leaf name;
`make test-one TEST=browse_rest_playlist_writes` runs them and passes; the tests that stay,
including `get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list` and
`search_songs_uses_the_rest_library_when_signed_in`, still run.
- Behavior is unchanged: a signed-in create POSTs `/v1/me/library/playlists` and returns the
reply's id; a delete DELETEs `/v1/me/library/playlists/p.1`; an append POSTs
`/v1/me/library/playlists/p.1/tracks` with `{"data":[{"id":"song-1","type":"songs"}]}`; a
rename PATCHes `/v1/me/library/playlists/p.1` with
`{"attributes":{"name":"New name"}}`; and with no session each of the four calls fails with
the `Auth` kind and records no request.
- The four Pinned-by bullets naming a moved test cite
`src/apple_music/tests/browse_rest_playlist_writes.rs`, so
`every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
keep `browse_rest.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and
screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/tests/` for the eight test names and `browse_rest_playlist_writes`: no such
module exists and no Planned or pending entry moves these tests. The finished
`song_resolution.rs` split took the song-id lookup and batch-resolution tests out of this same
file and recorded that its remaining blocks, including these writes, are left for later cuts;
the finished `playlist_writes.rs` split moved the REST-layer write tests out of
`src/apple_music/rest/tests/library.rs`, a different file. Neither pending change edits
`src/apple_music/tests/browse_rest.rs`. Out of scope: production code, the browse-read and
search tests that stay, the REST-layer `playlist_writes.rs` tests, `signed_in_service`, and any
assertion or wording change.

**Size.** Eight adjacent tests (about 164 lines) moved verbatim to the end of a new sibling
module, one module doc and registration, and four documentation retargets — no production code,
no test logic, and no helper visibility change.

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

## Done
