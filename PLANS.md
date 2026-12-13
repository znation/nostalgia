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

### Move the shared Apple Music test fixtures out of `src/apple_music/tests/mod.rs` into a focused `fixtures.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/apple_music/tests/mod.rs` still mixes its import block and `mod` declarations with
one contiguous bank of shared fixtures and no test: the service constructors, the playback-state
assertions, the fake audio backends, and the REST song/envelope and signed-in-service builders.
Every sibling test module reaches them through the parent's `use super::*;`. Move the whole bank
verbatim into a new sibling `src/apple_music/tests/fixtures.rs`, leaving the parent as its imports
plus the `mod` declarations. No production code and no test body changes.

**Ground truth verified this run.** The bank starts at `fn test_service` immediately after the
imports and ends at `fn signed_in_service` immediately before `mod validation;`, so it is one
contiguous cut, not an interleaved set. The 25 items, in source order, are `test_service`,
`test_service_with_reporter`, `test_service_with_state`, `service_with_song_1_playing`,
`assert_playback_state`, `assert_transport_mode`, `service_with_audio`,
`service_with_preview_playing`, the `RecordingService` type alias, `recording_service`,
`recording_service_with_preview`, `GatedAudio`, `RejectedCommand`, `RejectingAudio`,
`assert_blank_id_rejected`, `assert_control_character_id_rejected`, the constants `REST_SONG_ID`,
`REST_SONG_TITLE`, `REST_SONG_ARTIST`, `rest_song`, `rest_song_json`, `rest_song_data`,
`rest_search_song_data`, `signed_in_service_with_session`, and `signed_in_service`.

Because the fixtures are consumed by sibling modules through the parent's glob, each moved
top-level item becomes `pub(in crate::apple_music::tests)`, and the parent re-exports the module:
`mod fixtures;` followed by `pub(in crate::apple_music::tests) use fixtures::*;`. This is the
test-root `mod.rs` pattern already used by the sibling split plans; a `pub(super) use` widens past
the items and re-exports nothing.

Sibling references that fix the visibility:

- `GatedAudio` is built with a struct literal in `transport.rs`
  (`concurrent_toggles_serialize_on_the_transport_lock`) and its `calls()` result is asserted
there, so its fields `calls`, `entered`, `release` and its method `calls` need
  `pub(in crate::apple_music::tests)`.
- `RejectingAudio` is built via `RejectingAudio::new(...)` in `play_track.rs`, `play_url.rs`, and
  `transport.rs`, and `calls()` is asserted in `play_track.rs`; `new` and `calls` need the same
  visibility, while its fields and `check` stay private.
- `RejectedCommand` variants are named from those three modules, so the enum carries the
  visibility and its variants inherit it.
- Every other moved function, constant, and type alias is named from at least one sibling module,
  except `RecordingService`, which is only the return type of the moved `recording_service` and
  `recording_service_with_preview`; marking it the same way keeps the moved bank uniform.

**Approach and files.**

1. Create `src/apple_music/tests/fixtures.rs`: a `//!` doc naming the subject (shared service
   constructors, fake audio backends, playback-state assertions, REST song builders, and
   signed-in service builders), then `use super::*;`, then the bank in source order with bodies,
   doc comments, signatures, derives, and trait impls unchanged; add only the visibility prefixes
   above.
2. `src/apple_music/tests/mod.rs`: cut the bank from `fn test_service` through `fn signed_in_service`,
   leaving the imports and the `mod` group untouched; add `mod fixtures;` immediately before
   `mod validation;`, with `pub(in crate::apple_music::tests) use fixtures::*;` on the next line.
3. `PLANS.md`: move this entry to Done when the change is built.

No import is removed from the parent: each name in its import block is still used by a sibling
module or by the moved fixtures. `record_call` is used only inside the moved
`GatedAudio`/`RejectingAudio` impls, and `fixtures.rs` resolves it through its `use super::*;`,
which inherits the parent's imports.

**Files touched.** `src/apple_music/tests/fixtures.rs` (new), `src/apple_music/tests/mod.rs`,
`PLANS.md`.

**Acceptance criteria.**

- `src/apple_music/tests/fixtures.rs` defines exactly the 25 items listed above, with their doc
  comments, signatures, bodies, derives, and trait impls otherwise unchanged; only the stated
  visibility prefixes differ.
- `src/apple_music/tests/mod.rs` defines none of the 25; after its imports it adds only
  `mod fixtures;`, the re-export line, and the existing `mod` list; its diff removes only the bank.
- `git grep -n -F 'src/apple_music/tests/mod.rs' -- ':!PLANS*' ':!BUGS*' ':!src/apple_music/tests/mod.rs'`
  returns no hit, so the staged-tree moved-source check has nothing stale to flag; no moved helper
  name appears in `docs/` (grepped each name), and `docs/invariants.md` pins test functions, not
  these helpers, so it needs no edit.
- `make check` exits 0; `make test-one TEST=transport`, `make test-one TEST=play_track`, and
  `make test-one TEST=play_url` each run their tests and pass.
- No production code, `docs/usage.md`, screenshots, or the body of any test changes.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`fixtures.rs`, `apple_music/tests/mod.rs`, and the moved names: no Planned, pending, or finished
entry moves this bank. The finished Apple Music browse splits moved test functions out of the
browse modules, not fixtures; the pending recording-player plan edits `src/audio/tests/mod.rs`
only. Neither overlaps this file. Out of scope: carving the bank into several modules; that would
add re-export plumbing for no behavioral gain.

### Move the recording-player fake and its factories out of `src/audio/tests/mod.rs` into a focused `recording_player.rs` module (planned 2026-12-12 by the plan role)

**Goal.** `src/audio/tests/mod.rs` is the shared helper bank for the twelve audio test modules: the
imports, the command-loop drivers `serve_commands` and `every_command`, the in-memory source fakes
`sine_samples`/`RecordingSeekPlayer`/`stereo_source`/`SeekableSource`, one recording `WorkerPlayer`
fake with its factories, and twelve `mod` declarations. Move the recording-player subject —
`test_spectrum`, `RecordingPlayer` with its `Default` and `WorkerPlayer` impls, `recording_players`,
`recording_players_without_queue`, and `run_with_superseding_command` — into a new sibling
`src/audio/tests/recording_player.rs`, leaving the command-loop drivers, the source fakes, the
imports, and the module list in `mod.rs`. No test, assertion, helper body, or production code
changes.

**Ground truth verified this run.** In `src/audio/tests/mod.rs` the block from `test_spectrum`
(doc: "A distinctive spectrum for the recording player's query tests…") through
`run_with_superseding_command` is contiguous and is the last helper block before the `mod` list; it
is exactly `test_spectrum`, `#[derive(Clone)] struct RecordingPlayer` (fourteen fields),
`impl Default for RecordingPlayer`, `impl WorkerPlayer for RecordingPlayer`, `recording_players`,
`recording_players_without_queue`, and `run_with_superseding_command`, each with its preceding
`///` comment. Callers: `worker.rs`, `preload.rs`, `download_in_flight.rs`, `device_switch.rs`,
`failed_fetch.rs`, and `preview_queries.rs` use `RecordingPlayer`, `recording_players`,
`recording_players_without_queue`, or `run_with_superseding_command`; `rodio_output.rs` and
`preview_queries.rs` also call `test_spectrum`; each imports the parent with `use super::*;`.
Twelve of the struct's fields are read or written from sibling modules — `appended`, `calls`,
`paused`, `resumed`, `stopped`, `volume`, `balance`, `seeks`, `absolute_seeks`, `position`,
`finished`, and `equalizer` (`player.finished` in `preload.rs` and `preview_queries.rs`,
`players[n].appended`/`stopped` in `device_switch.rs`, and so on); only `duration` and `spectrum`
are reached solely through the fake's own `WorkerPlayer` methods. No file in `src` or `docs`
contains the text `src/audio/tests/mod.rs` (`git grep -n -F`), `docs/invariants.md` names no
audio-tests fixture, and `src/audio.rs` declares the module as `mod tests;`. A scratch crate
compiled the target shape (child items marked `pub(in crate::audio::tests)`, parent line
`pub(in crate::audio::tests) use recording_player::*;`, a sibling using `use super::*;`) and its
sibling saw the re-exported item.

**Approach and files.**

1. Create `src/audio/tests/recording_player.rs`: a `//!` doc naming the subject (the recording
   `WorkerPlayer` fake and the factories that build it for the worker's command-loop tests), then
   `use super::*;`, then the contiguous block above moved verbatim in its current order, keeping
   every doc comment, attribute, signature, and body. Widen only what cross-module use needs: mark
   `RecordingPlayer` and the twelve fields siblings read or write (`appended`, `calls`, `paused`,
   `resumed`, `stopped`, `volume`, `balance`, `seeks`, `absolute_seeks`, `position`, `finished`,
   `equalizer`) `pub(in crate::audio::tests)`, and mark `test_spectrum`, `recording_players`,
   `recording_players_without_queue`, and `run_with_superseding_command`
   `pub(in crate::audio::tests)`. Nothing else in the block changes.
2. `src/audio/tests/mod.rs`: remove that block; add `mod recording_player;` followed by
   `pub(in crate::audio::tests) use recording_player::*;` immediately above the `mod device_switch;`
   declaration. Keep the imports, `serve_commands`, `every_command`, `sine_samples`,
   `RecordingSeekPlayer`, `stereo_source`, `SeekableSource`, and the twelve existing module
   declarations unchanged; the new module resolves the moved block's names through its own
   `use super::*;`, exactly as the sibling test modules already do.
3. Nothing else: no production `src/audio/` module, no `docs/` file, no screenshot, and no sibling
   test module changes.

**Files touched.** `src/audio/tests/mod.rs`, `src/audio/tests/recording_player.rs` (new), and
`PLANS.md`.

**Acceptance criteria.**

- `src/audio/tests/recording_player.rs` defines `test_spectrum`, `RecordingPlayer` with its
  `Default` and `WorkerPlayer` impls, `recording_players`, `recording_players_without_queue`, and
  `run_with_superseding_command`; `src/audio/tests/mod.rs` still defines `serve_commands`,
  `every_command`, `sine_samples`, `RecordingSeekPlayer`, `stereo_source`, and `SeekableSource` and
  defines none of the moved names; `mod.rs` declares the twelve existing modules plus
  `mod recording_player;`.
- The moved text is identical to the pre-move text apart from the five item markers and the
  twelve field markers named above, the new module's `//!` doc and `use super::*;`, and the removed
  block in `mod.rs` (`git diff` shows no changed body, comment, attribute, or assertion).
- Every sibling test module compiles untouched: `make test-one
  TEST=a_failed_preview_stops_the_previous_player`, `make test-one
  TEST=a_play_behind_a_deferred_query_waits_for_the_pending_download` (writes `player.position`),
  `make test-one TEST=finished_query_returns_the_loaded_players_finished_state` (writes
  `player.finished`), and `make test-one TEST=rodio_output_asks_the_worker_for_its_spectrum` (calls
  `test_spectrum`) each list and pass their tests, and `make test-one TEST=preload`,
  `make test-one TEST=worker`, and `make test-one TEST=device_switch` each pass.
- `make check` exits 0. Production `src/audio/` code, `src/audio.rs`, `docs/invariants.md`,
  `docs/usage.md`, screenshots, and every other test module are unchanged.

**Dedupe and scope.** Grepped `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`, and `BUGS-FIXED.md` for
`RecordingPlayer`, `recording_players`, `recording_player.rs`, and `src/audio/tests/mod.rs`: no
Planned, pending, or finished entry moves these helpers out of the parent — the finished entries
that mention them describe them as fixtures the parent supplies to test modules they split off, and
the one fixture a finished entry explicitly leaves in place (`RecordingSeekPlayer`) is out of scope
here. The pending
opener, album/whole-library, and browse-lists plans edit `src/music_kit_auth/tests/`,
`src/apple_music/tests/browse_rest.rs`, and `src/ui/tests/support.rs`, so none touches `src/audio/`.
Out of scope: `serve_commands`/`every_command`, the source fakes above, the `mod.rs` `//!` doc, and
every test body.

**Size.** About 215 lines (one struct, its two trait impls, one spectrum fixture, and three
factories/runners) move to the new file, plus one declaration and one re-export line — no
production code and no assertion change.

## Done
