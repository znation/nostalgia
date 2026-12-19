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
> here; `PLANS-DONE.md` holds the individual entries. One known verification gap, recorded
> 2026-12-19 by the steward role: every image under `winamp-screenshots/` and
> `docs/screenshots/` is an unmaterialized Git LFS pointer on this host (130-byte stubs, added
> as pointers in 3b9c8e49; no LFS object cache; git-lfs not installed), so the pixel-match
> principle's reference comparison cannot run here — the chrome entries in BUGS.md awaiting the
> user's materialize-or-name-the-target routing stay blocked on it, and do not re-file that
> blockage as a new bug. Beyond that, no current brief-vs-build drift is known. Standing
> lesson: the chrome arrived piecemeal, so later changes should reuse the
> existing vocabulary — `bevel::lcd_well`, `bevel::raised_panel`, and the shared style
> helpers — rather than inventing new chrome. The README's detailed Usage reference moved to
> `docs/usage.md` on 2026-10-26, so plans that change usage prose edit that file, not the README.
> Record any new drift here rather than appending another note.

## Planned

### Make `--clear-cache` empty the saved cover-art cache too: the remote drops `artwork-cache.bin` and the in-memory cover cache beside the offline browse cache, so the one command clears every persistent cache the player keeps, while sign-out keeps its current behavior (planned 2026-12-18 by the plan role)

**Goal.** `--clear-cache` empties only the offline browse cache today: the cover-art disk
cache (`artwork-cache.bin`, up to 32 covers, beside the settings file) and the in-memory
`artwork::ArtworkCache` survive it, and no other user-facing action clears the cover caches —
sign-out empties the browse rows only, and the disk tier otherwise self-clears only through
its 32-entry eviction. A user who wants a clean slate — disk space, stale or unwanted covers,
the same privacy habit `--clear-cache` serves for browse rows — gets half the job done. This
entry makes the one existing remote clear every persistent cache the player keeps.

**Approach.** Three small pieces, all behind the existing command — no new flag, no new wire
command, no new message:

1. `ArtworkDisk::clear` in `src/artwork/disk.rs`: under the store's existing lock, remove
   `CACHE_FILE_NAME` from the settings directory when the store can act — `self.path` resolved
   and `State::invalid` false, gated by the same `read_location_is_safe(path)` guard `get`
   uses, so a symlinked or unsafe location is never touched. The store reads the file fresh on
   every `get` (it holds no in-memory disk entries), so removing the file makes every read
   answer `None`; the next successful `store` repopulates it exactly like the existing
   malformed-file path ("reads as empty, and the next store repopulates it"). A missing file
   counts as success; any other delete failure prints one stderr line naming the path and the
   cause and leaves the caller unaffected, mirroring `store`'s write-failure report. With no
   settings path, or an invalid store, clear is a silent no-op.
2. `ArtworkCache::clear` in `src/artwork.rs`: empty the `entries` map and the `pending`
   in-flight set under the cache's existing locks, beside the existing `get`/`contains`/
   `begin`/`release`/`record` accessors.
3. `handlers::browse::clear_cache::clear_cache` in
   `src/ui/handlers/browse/clear_cache.rs` calls both after `player.browse_cache.clear()`,
   and its doc comment names both tiers. To keep the whole operation testable without the
   process-wide `artwork::disk::global()` store (a `OnceLock` whose first wiring wins — a test
   cannot point it at a temp directory reliably), the body moves into a
   `clear_cache_with(player, disk)` seam in the same file that takes the `&ArtworkDisk` to
   clear; `clear_cache` passes `artwork::disk::global()`. The browse-cache clear, the
   `Message::ClearCache` route, and the `--clear-cache` parse/wire arms are untouched.

Semantics to pin, so no gating machinery gets built: clear is instantaneous, and a cover fetch
already running when the clear lands may still store its cover afterward — a stored cover is
always the cover of its own URL, so unlike browse rows there is no stale state to bind a reply
to, and a later `--clear-cache` removes it again. A cover already drawn in an open File info
panel does not survive the clear's own update: the panel reads the in-memory cache at
view-construction time (`WinampPlayer::file_info_artwork` in
`src/ui/player/presentation.rs`, passed by `src/ui/screen/overlay.rs`), so iced's post-update
rebuild shows the panel's existing text-only state, and the reopen re-fetches — no snapshot or
panel-state machinery is added for this. Sign-out behavior is unchanged on purpose: covers are
public album art keyed by URL, not account-bound data like browse rows or listening history, so
the sign-out privacy design stays as it is.

**Files touched.** `src/artwork.rs` (the `ArtworkCache::clear` accessor and its test),
`src/artwork/disk.rs` (`ArtworkDisk::clear` and its tests beside the existing store/get pins),
`src/ui/handlers/browse/clear_cache.rs` (the seam and the handler body),
`src/ui/tests/browse_cache_tests.rs` (the new handler test beside
`remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing`),
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

1. Given a running player with a resolved settings path whose disk cache holds at least one
   cover (`artwork-cache.bin` exists beside the settings file), `nostalgia --clear-cache`
   exits 0 and the file no longer exists in that directory afterward.
2. After such a clear, the player's in-memory cover cache answers `None` for a URL it had
   held; if the File info panel for that track is open when the clear lands, the view iced
   rebuilds from the emptied cache no longer holds the artwork container (`views::ARTWORK_ID`
   absent — the panel shows the text-only state it already uses while a fetch is in flight),
   and the next File info open runs the fetch again — a fake-fetch counter shows a new
   download — then draws the cover.
3. The browse-cache behavior is unchanged: the existing
   `remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing` and
   `remote_clear_cache_without_a_settings_path_changes_nothing` tests pass unmodified, and
   with no settings path the command still exits 0 with the artwork clear a silent no-op — no
   panic, no file created.
4. A cover fetch already running when the clear lands may store its cover afterward (the file
   reappears holding that one cover), and a later `--clear-cache` removes it again; the
   usage docs state this instantaneous-clear semantics.
5. Sign-out — the remote `--sign-out` and the Preferences `Sign out` row — leaves the artwork
   caches untouched, exactly as today, and its docs are unchanged.
6. The store's 32-entry cap, oldest-first eviction, atomic writes, and directory-safety rules
   are unchanged (their existing tests pass unmodified).
7. `docs/usage.md` names the extended clear in the offline browse cache section's
   `--clear-cache` paragraph, the command-line section's `clear-cache` description, and the
   File info paragraph's `artwork-cache.bin` sentence; `docs/invariants.md` records the clear
   guarantee in `## Artwork disk cache` (with the new tests under Pinned-by and the
   `ArtworkDisk::clear`/`ArtworkCache::clear`/handler under Enforced-by) and names both tiers
   in `## Offline browse cache`'s clear sentence; the handler's doc comment matches; `make
   check` passes.

**Dedupe and scope.** Checked `## Planned` at planning time (the two panel keyboard row
navigation entries then in flight covered no cache or artwork code — BOOKMARKS nav has since
landed, leaving this entry alone in the queue), `PLANS-DONE.md` (grep: the
`--clear-cache` entry added the browse-cache-only remote, and the artwork disk cache entry
added persistence, the caps, eviction, and the directory-safety rules — neither adds a clear
path for the cover caches), `BUGS.md` (no cache-clearing entry), and `docs/usage.md` (today
`--clear-cache` is documented as emptying the offline browse cache only). Out of scope: a new
flag or wire command, sign-out clearing covers, any change to the caps, eviction, the fetch
path, or the `configure`/`global` wiring, and an in-app Clear-cache row or button.

**Size.** Roughly 150-250 lines including tests: two `clear` methods, one handler extension
through a testable seam, two documentation surfaces, and four to five pinned tests. Every
anchor is named above and the clear semantics are fixed, so no design question is left open
for the implementer.

### Make `--now-playing` report the two runtime-only armed states: append ` | stop after current` while the one-shot Stop-after-current arm is set and ` | next: <artist - title>` while a Play-next row is queued and still live, so the one read-only query answers everything a remote command can arm that settings does not persist (planned 2026-12-19 by the plan role)

**Goal.** `--stop-after-current` and `--play-next` arm two player states that settings does not
persist — `WinampPlayer::stop_after_current` (a one-shot arm that disarms when the track ends) and
`WinampPlayer::play_next` (the one-row queue the browse context menu's `Play next` and the remote
`--play-next` fill). Both are visible in the UI (the OPTIONS menu's `Stop after current: On/Off`
label; the row's `Next` marker and the menu's `Cancel play next`), but the one read-only query —
`--now-playing`, whose line today is `<state>: <label> <time>` or `nostalgia: nothing playing` —
reports neither, so a script that arms either state cannot confirm the arm took. The other
remotely-armable states are persisted, and the `--print-*` family reads the settings file, not live
state — so `--now-playing` is the only place these two can be read back. (The browse search query
is a third runtime-only remote-armed value, but it is browse state rather than player state, so it
stays out of this entry.)

**Approach.** Extend the reply line in `now_playing_reply` in
`src/ui/handlers/now_playing.rs` — the pure function `remote_now_playing` already formats through —
with two optional suffixes, fixed order, `stop after current` first:

1. When `player.stop_after_current` is true, append ` | stop after current`.
2. When a Play-next row is queued and still live, append ` | next: <title>`. Liveness is the one
   existing definition: `handlers::browse::context::queued_row(player)` (the same gate the row's
   `Next` marker and the `Cancel play next` label read) returns the queued row's index in
   `showing_song_list(player)` under `player.current_view`, or `None` when the queue is absent or
   stale (view, epoch, index, or song id mismatch) — a stale queue appends nothing, exactly like
   the marker it shares its definition with. The title is that row's `Song::display_title`
   (the artist-and-title rendering the lists sort by), escaped through
   `report_text::escape_terminal_text` like the current label, so a crafted title cannot drive
   the terminal.

The `nostalgia: nothing playing` line never carries a suffix. The query stays read-only: the
handler publishes no change, touches no epoch, and schedules no work, exactly as its doc comment
pins. No new flag, no new wire command, no new message, and no player.rs change — the two fields
and `queued_row` are already `pub(in crate::ui)` and the handler lives in `crate::ui`.

**Files touched.** `src/ui/handlers/now_playing.rs` (the suffix logic in `now_playing_reply` and
the handler's doc comment), `src/ui/tests/remote_now_playing_tests.rs` (the new pins beside the
eight existing `query_line` tests), `docs/usage.md` (the `--now-playing` paragraph's line-format
sentence), `docs/invariants.md` (the `## Command line` section's read-only-query paragraph, plus
the new tests under Pinned-by).

**Acceptance criteria.**

1. Given a running player with a track loaded and Stop after current armed (via `--stop-after-current`,
   the OPTIONS row, or Ctrl+V), `nostalgia --now-playing` exits 0 and its line ends with
   ` | stop after current`; with the arm disarmed the line is byte-identical to today's format —
   the eight existing tests in `remote_now_playing_tests.rs` pass unmodified.
2. Given a Play-next row queued and still live (`--play-next` or the context menu's `Play next`),
   the line ends with ` | next: <artist - title>` holding the queued row's display title; a queued
   title carrying a control character prints that character debug-escaped, and a queue the showing
   list no longer answers (view, epoch, index, or id mismatch) appends nothing.
3. With both states armed the line carries both suffixes in the fixed order (`stop after current`
   then `next:`); the `nostalgia: nothing playing` line never carries a suffix even with a queue
   pending; and repeated queries leave playback, selection, panels, and settings identical (the
   existing `a_query_leaves_playback_and_view_state_untouched` pin passes unmodified).
4. The wire protocol is unchanged — `Command::NowPlaying` stays the one read-only query, no new
   variant or message exists, and the query-path pins in `src/ipc/tests/query.rs` pass unmodified.
5. `docs/usage.md`'s `--now-playing` paragraph states both suffixes and the stale-queue and
   nothing-playing rules; `docs/invariants.md`'s read-only-query paragraph records the guarantee and
   lists the new tests under Pinned-by; the handler's doc comment matches; `make check` passes.

**Dedupe and scope.** Checked `## Planned` at planning time (the sole waiting entry extends
`--clear-cache` across the artwork caches — no query-line overlap), the pending-plans block (same
entry), `PLANS-DONE.md` (grep: the two `--now-playing` entries then in flight changed the track
naming — the stream-URL naming and the `--print-last-play-url` split, which pinned `--now-playing`
unchanged — and added no suffix), `BUGS.md` (no query-line entry), and `docs/usage.md`/`README.md`
(their generic "current track and transport state" sentences stay true under the extension, so
neither needs an edit; `src/cli/help.rs`'s one-line description likewise). Out of scope: a new flag
or wire command, persisting `stop_after_current`, growing the queue past one row, any UI change to
the OPTIONS label or the `Next` marker, and a `--print-*` flag (these states are runtime-only, so
the settings-reading print family cannot report them).

**Size.** Roughly 100-150 lines including tests: two suffix clauses in one pure function, the
`queued_row` reuse, four to five pinned tests, and two documentation surfaces. Every anchor is
named above and the suffix format is fixed, so no design question is left open for the implementer.

## Done
