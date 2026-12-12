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

### Move the settings-directory and settings-symlink privacy tests out of `src/settings/file_store/tests.rs` into a focused `privacy.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/file_store/tests.rs` (1,025 lines) already delegates path resolution, read
refusals, report text, and save-merge to child modules, but still mixes the settings file's privacy
with the round-trip, token-printing, write-failure, sweep, and recovery tests. Ten adjacent tests
pin one subject — the guards that keep another account from redirecting the settings file: a
foreign-owned symlink and a foreign directory's symlink refused, a directory owned by another
account refused, a group-writable ancestor or link target refused, the link-target resolver and its
hop cap, the owner-created link cases that must still be followed, and the ownership-plus-mode
rule itself. Move them verbatim into a sibling module so the privacy contract reads in one place.
No production code and no test-body changes.

**Ground truth verified this run.** The block is contiguous. It starts at the comment "// A link its
owner created on purpose is still followed; only one another" immediately above
`a_settings_symlink_is_foreign_only_when_another_account_owns_it`, and ends at the closing brace of
`file_store_still_saves_through_a_symlink_its_owner_created`, immediately before the comment
"// Through the store: when the temp file cannot be staged …" above
`file_store_keeps_the_previous_file_when_the_replacement_cannot_be_staged`. That is about 308 lines
with comments and attributes. In source order the tests are
`a_settings_symlink_is_foreign_only_when_another_account_owns_it`,
`a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign`,
`settings_directory_is_private_refuses_a_directory_owned_by_another_account`,
`file_store_refuses_a_settings_path_through_a_group_writable_ancestor`,
`file_store_refuses_a_settings_link_into_a_group_writable_target_directory`,
`settings_link_target_directory_if_unsafe_resolves_relative_link_targets`,
`settings_link_target_directory_if_unsafe_refuses_a_chain_past_the_hop_cap`,
`an_owner_created_directory_link_in_a_private_tree_is_still_private`,
`directory_privacy_requires_the_effective_owner_and_no_group_or_other_write`, and
`file_store_still_saves_through_a_symlink_its_owner_created`. They keep their `#[cfg(unix)]`,
`#[cfg(target_os = "linux")]`, and `#[test]` attributes and their comments. They use `FileStore`,
`Settings`, `varied_settings`, `scratch_dir`, `set_mode`,
`settings_link_target_directory_if_unsafe`, and `directory_is_private`, which a child reaches
through `use super::*;` as the sibling `read_guards.rs` and `save_merge.rs` already do.

**Approach and files.**

1. `src/settings/file_store/tests.rs`: cut that contiguous block — comments, `#[cfg]`/`#[test]`
   attributes, and bodies — verbatim, leaving the blank line after
   `a_missing_settings_file_in_a_group_writable_directory_is_not_read` directly before the comment
   above `file_store_keeps_the_previous_file_when_the_replacement_cannot_be_staged`.
2. Create `src/settings/file_store/tests/privacy.rs`: a `//!` doc naming the subject (foreign-owned
   links and directories refused, the path and link-target checks, owner-created links followed,
   and the directory privacy rule), a blank line, then `use super::*;`, then the cut block in source
   order — the same shape as `path_resolution.rs` and `save_merge.rs`.
3. `src/settings/file_store/tests.rs`: register `mod privacy;` between `mod path_resolution;` and
   `mod read_guards;`, keeping the list alphabetical.
4. `docs/invariants.md`, `## Settings persistence` section: retarget the eight `Pinned by` bullets
   that name moved tests — `file_store_refuses_a_settings_path_through_a_group_writable_ancestor`,
   `file_store_refuses_a_settings_link_into_a_group_writable_target_directory`,
   `an_owner_created_directory_link_in_a_private_tree_is_still_private`,
   `file_store_still_saves_through_a_symlink_its_owner_created`,
   `a_settings_symlink_is_foreign_only_when_another_account_owns_it`,
   `a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign`,
   `settings_directory_is_private_refuses_a_directory_owned_by_another_account`, and
   `directory_privacy_requires_the_effective_owner_and_no_group_or_other_write` — from
   `src/settings/file_store/tests.rs` to `src/settings/file_store/tests/privacy.rs`. In that
   section's prose, rewrite the four sentences that cite moved tests so each name carries its
   actual file: the sentence grouping `file_store_refuses_a_group_writable_settings_directory`,
   `settings_directory_is_private_refuses_a_directory_owned_by_another_account`,
   `directory_privacy_requires_the_effective_owner_and_no_group_or_other_write`, and
   `unsafe_settings_dir_report_names_the_directory_and_the_recovery` (keep the first in
   `src/settings/file_store/tests.rs`, point the middle two at `privacy.rs`, and point the last at
   `src/settings/file_store/tests/report_text.rs`, where it is defined); the sentence naming
   `file_store_refuses_a_settings_path_through_a_group_writable_ancestor` and
   `an_owner_created_directory_link_in_a_private_tree_is_still_private` (both to `privacy.rs`); the
   sentence naming `a_settings_symlink_is_foreign_only_when_another_account_owns_it`,
   `a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign`,
   `file_store_still_saves_through_a_symlink_its_owner_created`, and
   `foreign_settings_symlink_report_names_the_link_and_the_recovery` (first three to `privacy.rs`,
   the last to `report_text.rs`); and the sentence naming
   `file_store_refuses_a_settings_link_into_a_group_writable_target_directory`,
   `settings_link_target_directory_if_unsafe_resolves_relative_link_targets`, and
   `settings_link_target_directory_if_unsafe_refuses_a_chain_past_the_hop_cap` (all to
   `privacy.rs`). No guarantee wording changes. Nothing visible to the player changes, so
   `docs/usage.md` and the `winamp-screenshots/` comparison do not apply.

**Acceptance criteria.**

- `src/settings/file_store/tests/privacy.rs` defines exactly those ten tests with their comments,
  `#[cfg]`/`#[test]` attributes, names, inputs, and assertions unchanged;
  `src/settings/file_store/tests.rs` defines none of them, and its diff removes nothing beyond the
  block and its separating blank line.
- `src/settings/file_store/tests.rs` declares `mod privacy;` between `mod path_resolution;` and
  `mod read_guards;`.
- Test discovery lists the ten under `settings::file_store::tests::privacy` with their original leaf
  names; `make test-one TEST=privacy` runs and passes; the tests that stay, including
  `file_store_refuses_a_group_writable_settings_directory` and
  `file_store_keeps_the_previous_file_when_the_replacement_cannot_be_staged`, still run.
- Behavior is unchanged: a settings symlink owned by another account, including one owned by a
  foreign directory's owner, is refused; a directory owned by another account or writable by group
  or other is refused; a settings path through a group-writable ancestor or into a group-writable
  link target is refused; relative link targets resolve from the link's directory and a chain past
  the hop cap is refused; a link this account created in a private tree is followed and a save
  through it publishes the target; and the privacy rule accepts a 0o700/0o755 directory owned by
  this process's effective user while rejecting a foreign-owned or group/other-writable one.
- Each moved test is cited by `docs/invariants.md` as living in
  `src/settings/file_store/tests/privacy.rs`, and no citation still points a moved test at
  `src/settings/file_store/tests.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes.
- `make check` exits 0; production code, `docs/usage.md`, the remaining test modules, and
  screenshots are unchanged.

**Dedupe and scope.** `src/settings/file_store/tests/privacy.rs` does not exist. Grepped
`PLANS.md`, `PLANS-DONE.md`, and `docs/` for the ten test names and `tests/privacy`: the only hits
are the tests themselves and their `docs/invariants.md` citations; no plan moves them. The merged
`path_resolution.rs`, `read_guards.rs`, `report_text.rs`, and `save_merge.rs` splits moved different
blocks, and the `save_merge.rs` plan's prose names the privacy tests only as remaining work. No
pending change edits `src/settings/file_store/tests.rs`: the pending changes touch
`src/settings/tests.rs`, `src/settings/cache/tests.rs`, `src/ipc/tests.rs`,
`src/ui/tests/window_tests.rs`, and `src/apple_music/rest/tests/library.rs`. Their
`docs/invariants.md` edits are in the IPC and offline-cache sections, not `## Settings
persistence`. Out of scope: production code, the test bodies, and the round-trip, token-printing,
invalid-UTF-8, missing-path, failed-save, directory-creation, directory-mode, group-writable
directory and load, missing-file, sweep, recovery, and save-merge tests that stay.

**Size.** About 308 lines moved verbatim, one module doc and declaration, eight documentation
retargets, and four prose citations rewritten — no production code, no test logic, and no fixture
change.

## Done
