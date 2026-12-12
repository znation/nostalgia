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

### Move the all-albums REST tests out of `src/apple_music/rest/tests/library.rs` into a focused `all_albums.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/rest/tests/library.rs` still mixes several REST read subjects. The flat
whole-library album list is one subject — how `get_all_albums` maps the library-albums collection
onto `Album`, sorts it, caches it, and reports its failures — so give that group its own sibling
module and leave the search, song, duration, playlist-read, and validation tests where they are.
No production code and no test-body changes.

**Ground truth verified this run.** The eleven tests form one contiguous block. It starts at the
comment "// The flat whole-library album list reads the library-albums collection …" immediately
after the closing brace of `get_all_songs_rejects_a_nameless_song`, and ends at the closing brace
of `a_failed_all_albums_read_is_not_cached`, immediately before `#[test] fn
get_all_playlists_maps_the_library_playlists_collection`. The tests, in source order, are
`get_all_albums_maps_the_library_albums_collection`,
`get_all_albums_sorts_out_of_order_albums_by_title_then_artist`,
`get_all_albums_maps_the_release_year`,
`get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size`,
`get_all_albums_leaves_a_missing_album_artist_empty`,
`get_all_albums_leaves_a_blank_album_artist_empty`, `get_all_albums_follows_a_next_page`,
`get_all_albums_reports_a_transport_error_bare`, `get_all_albums_rejects_a_nameless_album`,
`all_albums_are_cached_until_the_artists_load_refreshes_them`, and
`a_failed_all_albums_read_is_not_cached` (about 197 lines with their comments). The block
declares no helper and no local `use`; every `fn` in it is one of those eleven tests. It calls
`library_over`, `error_over`, `transport_error_over`, `StubTransport`, `rest_session`,
`assert_single_call`, `assert_ids`, and `EMPTY_DATA_BODY`, which the parent `tests` module
supplies through its own `use super::*;`, plus `assert_follows_next_page` from `library.rs`. That
paginator scaffold is shared with the staying search, all-songs, all-playlists, and
playlist-track pagination tests, so it stays in `library.rs` and becomes visible to the sibling as
`pub(super)`.

**Approach and files.**

1. `src/apple_music/rest/tests/library.rs`: cut the block from the comment through the closing
   brace of `a_failed_all_albums_read_is_not_cached`, keeping every leading comment, doc comment,
   and `#[test]` attribute. Mark `assert_follows_next_page` `pub(super)` (its doc comment stays);
   leave every other test and import in place.
2. Create `src/apple_music/rest/tests/all_albums.rs`: a `//!` doc naming the subject (what the
   flat whole-library album list maps, sorts, caches, and reports), then `use super::*;`, then
   `use super::library::assert_follows_next_page;`, then the cut block verbatim.
3. `src/apple_music/rest/tests/mod.rs`: register `mod all_albums;` before `mod library;`, matching
   the sibling modules' alphabetical one-per-line style.
4. `docs/invariants.md`: retarget the four Pinned-by bullets that name a moved test from
   `src/apple_music/rest/tests/library.rs` to `src/apple_music/rest/tests/all_albums.rs`: in
   `## Browse album running times` the bullet for `get_all_albums_maps_the_release_year`; in
   `## Whole-library reads` the bullets for
   `all_albums_are_cached_until_the_artists_load_refreshes_them` and
   `a_failed_all_albums_read_is_not_cached`; in `## File info panel` the bullet for
   `get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size`. Only those four
   `(in <file>)` bullets change; prose citations and archive history are untouched.

**Acceptance criteria.**

- `src/apple_music/rest/tests/all_albums.rs` defines exactly the eleven tests above with their
  comments, `#[test]` attributes, inputs, and assertions unchanged, and
  `src/apple_music/rest/tests/library.rs` defines none of them; the parent's diff removes nothing
  beyond the moved block.
- Test discovery lists each moved test once under `apple_music::rest::tests::all_albums` with its
  original leaf name; `make test-one TEST=all_albums` runs them and passes; the tests that stay,
  including `get_all_songs_rejects_a_nameless_song` and
  `get_all_playlists_maps_the_library_playlists_collection`, still run.
- Behavior is unchanged: `get_all_albums` reads `/v1/me/library/albums`; it sorts albums by title
  then artist, ignoring case; a `releaseDate` maps to the release year and a missing one to
  `None`; the artwork template resolves to `300x300`; a missing or blank artist maps to `""`;
  a next link is followed; a transport failure reports its bare cause; a nameless album is
  rejected naming its id; the collection is reused until `clear_library_caches`, and a failed
  read leaves it uncached.
- Every Pinned-by bullet naming a moved test in `docs/invariants.md` cites
  `src/apple_music/rest/tests/all_albums.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the pins for the staying tests
  keep `library.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/apple_music/rest/tests/` for the eleven test names, `all_albums`, and `all_albums.rs`: no
such module exists and no plan moves these tests. The finished `playlist_writes.rs` and
`song_attributes.rs` splits took other subjects out of `library.rs`; no finished entry names the
all-albums tests or plans an `all_albums` module. Neither pending change edits
`src/apple_music/rest/tests/library.rs`. Out of scope: production code, the search, song,
duration, playlist-read, and validation tests that stay, the shared helpers in
`src/apple_music/rest/tests/mod.rs`, and any assertion or wording change.

**Size.** Eleven adjacent tests plus their comments (about 197 lines) moved verbatim, one module
doc, one registration, one helper visibility change plus one import, and four documentation
retargets — no production code and no test logic.

### Move the remote-flag mapping test out of `src/cli/tests.rs` into a focused `remote_flags.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/cli/tests.rs` (about 1,776 lines) still holds one 359-line test,
`remote_flags_parse_to_their_commands`, that pins that each remote flag parses to its `Command`.
It is the file's largest single block and its subject — the flag-to-command mapping — stands
alone. Move it verbatim into a sibling `src/cli/tests/remote_flags.rs` so the parent shrinks by
about a fifth and the mapping reads on its own. No production code and no test-body change.

**Ground truth verified this run.** The block is one contiguous function: the `#[test]`
immediately above `fn remote_flags_parse_to_their_commands`, through that function's closing
brace, immediately before the `#[test]` above `fn quit_flag_parses_to_the_quit_command` (about
359 lines). The function declares no helper, no local `use`, and no `let` binding: every
statement is `assert_eq!(run(&[…]), CliAction::Remote(Command::…))`, using `run`, `CliAction`,
and `Command` (plus string literals and `.to_string()`). All three resolve through the parent
test module's `use super::*;` (with `Command` coming from the parent's
`use crate::ipc::{Command, SortField, ViewName};`). The tests immediately around it,
`version_text_names_the_package_version` and `quit_flag_parses_to_the_quit_command`, stay.

**Approach and files.**

1. `src/cli/tests.rs`: cut the block from the `#[test]` above
   `fn remote_flags_parse_to_their_commands` through that function's closing brace, keeping the
   attribute, name, and body. Leave `run`, the imports, and every other test in place.
2. Create `src/cli/tests/remote_flags.rs`: a `//!` doc naming the subject (every remote flag
   parses to its command), then `use super::*;`, then the cut block verbatim in source order.
3. `src/cli/tests.rs`: register `mod remote_flags;` immediately after `mod extra_arguments;`,
   keeping the declarations alphabetical.
4. `docs/invariants.md`: no change. Grepped it for `remote_flags_parse_to_their_commands`: it is
   pinned nowhere, and every pinned cli test keeps naming the file that defines it.

**Acceptance criteria.**

- `src/cli/tests/remote_flags.rs` defines exactly `remote_flags_parse_to_their_commands` with its
  `#[test]` attribute, name, body, inputs, and expected commands unchanged; `src/cli/tests.rs`
  defines it no more, and its diff removes nothing beyond the moved block.
- Test discovery lists the test once under `cli::tests::remote_flags` with the original leaf
  name; `make test-one TEST=remote_flags` runs it and passes; the staying tests, including
  `version_text_names_the_package_version` and `quit_flag_parses_to_the_quit_command`, still run.
- Behavior is unchanged: `run(&["--play"])` yields `CliAction::Remote(Command::Play)`; each flag
  that takes a value (e.g. `--play-list "Morning Drive"`, `--search echo`, `--select-row 3`)
  yields its command carrying that value; and the test's last case remains
  `run(&["--catalog-search", "catalog hit"])` yielding
  `Command::CatalogSearch("catalog hit".to_string())`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and
  screenshots are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and `src/cli/`
for `remote_flags` and `remote_flags.rs`: no such module exists. The finished
`extra_arguments.rs` split moved a different test out of this file and left this one; the
finished entries that mention `remote_flags_parse_to_their_commands` only appended flag cases to
it. No pending or finished entry moves it, and no pending change edits `src/cli/tests.rs`. Out
of scope: splitting the one test into per-flag tests (a restructure, not a verbatim move), the
per-flag validation tests that stay, `run`, and production parse code.

**Size.** One 359-line test moved verbatim, one module registration, one module doc — no
production code, no test logic, and no documentation pins.

### Move the cache writer-queue tests out of `src/settings/cache/tests.rs` into a focused `writer_queue.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/settings/cache/tests.rs` (1,530 lines) mixes the cache's writer queue — the
handoff that keeps file work off iced's update thread — into its round-trip, path, safety,
report, and read tests. Eight adjacent tests share that subject: a queued write returns before a
held cache lock is taken, a queued clear returns while the worker is blocked and cached reads stay
gated, a write returns while the worker is still inside the file write, a burst collapses to the
newest rows per level, a cache with no writer skips writes but clears on the calling thread, a
panicking write does not strand a queued clear, and a panicking clear keeps the writer running
and reads gated. Give that subject a focused sibling module and leave the other cache tests where
they are. No production code and no test-body changes.

**Ground truth verified this run.** The eight tests form one contiguous block. It starts at the
comment above the `#[cfg(unix)]` `#[test]`
`a_queued_write_returns_before_the_worker_can_take_a_held_cache_lock`, immediately after the
closing brace of `the_file_store_names_the_cache_file_beside_the_settings_file`, and ends at the
closing brace of `a_panicking_cache_clear_keeps_the_writer_running_and_reads_gated`, immediately
before the comment above `read_level_serves_a_written_level_without_rereading_the_file`. The
tests, in source order, are
`a_queued_write_returns_before_the_worker_can_take_a_held_cache_lock`,
`a_queued_clear_returns_while_the_worker_is_blocked_and_reads_no_rows`,
`a_queued_write_returns_while_its_worker_stays_inside_the_file_write`,
`a_burst_for_one_level_queues_only_its_newest_rows_and_keeps_other_levels`,
`a_cache_without_a_writer_skips_cache_updates_without_blocking_the_caller`,
`a_cache_without_a_writer_still_clears_on_the_calling_thread`,
`a_panicking_cache_write_does_not_strand_a_queued_clear`, and
`a_panicking_cache_clear_keeps_the_writer_running_and_reads_gated` (about 373 lines with their
comments). The block defines no module-level helper and no module-level `use`; its only
attributes are one `#[cfg(unix)]` on the first test and a `#[test]` on each. The `use` lines
inside test bodies (`super::lock::CacheLock`, `std::sync::mpsc`, and
`std::time::{Duration, Instant}`) move with their tests. The names it uses — `BrowseCache`,
`CACHE_FILE_NAME`, `LEVEL_ARTISTS`, `LEVEL_SONGS`, `songs`, `artists`, `Song`, `Album`,
`Artist`, `scratch_dir`, and `worker_driver` — all resolve through the parent's imports and
helpers, exactly as they do for `src/settings/cache/tests/read_guards.rs`.

**Approach and files.**

1. `src/settings/cache/tests.rs`: cut the block verbatim from the comment above
   `a_queued_write_returns_before_the_worker_can_take_a_held_cache_lock` through the closing
   brace of `a_panicking_cache_clear_keeps_the_writer_running_and_reads_gated`, keeping every
   leading comment, `#[cfg(unix)]`, `#[test]`, and body. Leave `the_file_store_names_the_cache_file_beside_the_settings_file`,
   `read_level_serves_a_written_level_without_rereading_the_file`, and every other test, helper,
   and import in place.
2. Create `src/settings/cache/tests/writer_queue.rs`: a `//!` doc naming the subject (the
   writer queue's handoff, per-level collapse, no-writer fallback, and panic containment), then
   `use super::*;`, then the cut block in source order.
3. `src/settings/cache/tests.rs`: register `mod writer_queue;` after `mod read_guards;`, keeping
   the declarations in one alphabetical group at the top of the file.
4. `docs/invariants.md`: retarget the eight `(in `src/settings/cache/tests.rs`)` Pinned-by
   bullets naming the moved tests to `src/settings/cache/tests/writer_queue.rs`. They are the
   bullets for the eight tests listed above in the `## Offline browse cache` section. The
   `a_clear_waits_for_the_cache_lock_before_publishing` pin and the
   `cache_writer_spawn_failure_report_*`, `cache_writer_close_timeout_report_*`, and
   `cache_clear_lock_failure_report_*` pins keep `src/settings/cache/tests.rs`; no prose citation
   in that section names a moved test.

**Acceptance criteria.**

- `src/settings/cache/tests/writer_queue.rs` defines exactly the eight tests above with their
  comments, attributes, inputs, and assertions unchanged; `src/settings/cache/tests.rs` defines
  none of them, and its diff removes nothing beyond the moved block.
- Test discovery lists each moved test once under `settings::cache::tests::writer_queue` with its
  original leaf name; `make test-one TEST=writer_queue` runs them and passes; the tests that
  stay, including `a_clear_waits_for_the_cache_lock_before_publishing` and the writer-report
  tests, still run.
- Behavior is unchanged: a queued write and a queued clear return without waiting on the held
  cache lock; a queued clear leaves cached reads answering nothing until the empty file lands; a
  write returns while the worker is still inside the file write; a burst for one level queues
  only its newest rows and keeps another level's pending rows; a cache with no writer skips an
  update without blocking the caller but clears on the calling thread; a panicking write still
  lets the queued clear run and a later update reach the file; a panicking clear keeps the writer
  alive and cached reads gated, and a later update still reaches the file.
- Every Pinned-by bullet naming a moved test cites
  `src/settings/cache/tests/writer_queue.rs`, so
  `every_pinned_by_entry_names_a_test_its_file_defines` passes; the clear-lock and writer-report
  pins keep `src/settings/cache/tests.rs`.
- `make check` exits 0; production code, `docs/usage.md`, the other test modules, and screenshots
  are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `docs/invariants.md`, and
`src/settings/cache/` for the eight test names and `writer_queue`: no such module exists and no
plan moves these tests. The finished `read_guards` split took the oversized-file, non-regular-file,
and stalled-read guards out of the same parent and left the writer-queue tests in place. No
Planned or pending entry touches `src/settings/cache/tests.rs`; the in-flight feature plans edit
`src/ipc/tests.rs` and `src/apple_music/tests/threads_and_session.rs`, and the pending plan adds
an `apple_music/rest/tests/library.rs` split. Out of scope: production code, the round-trip,
clear, path, safety, report, and read tests, the shared helpers, and any assertion or wording
change.

**Size.** Eight adjacent tests (about 373 lines) moved verbatim into a new sibling module, one
module doc and registration, and eight pin retargets — no production code, no test logic, and no
helper visibility change.

## Done
