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

### Make `--clear-cache` empty the saved cover-art cache too: the remote drops `artwork-cache.bin` and the in-memory cover cache beside the offline browse cache, so the one command clears every persistent cache the player keeps, while sign-out keeps its current behavior (planned 2026-12-18 by the plan role)

**Needs review 2026-12-19 by feature: plan defect — acceptance criterion 2's last clause ("a cover already drawn in an open panel stays until the panel reopens", repeated in the Semantics paragraph) contradicts the plan's own approach and criterion 2's first half, and is unachievable with the prescribed mechanism. The open File info panel's cover is derived from the in-memory cache at view-construction time: `src/ui/screen/overlay.rs` passes `player.file_info_artwork()` to `views::view_file_info_overlay`, and `WinampPlayer::file_info_artwork` (`src/ui/player/presentation.rs`) reads `self.artwork.get(&url)` — the panel holds no snapshot of the handle. `Message::ClearCache` is an ordinary update message (the IPC dispatch maps `Command::ClearCache` to it; `src/ui/mod.rs` routes it through `update`), and iced rebuilds the view after every update, so the clear's own update rebuilds any open panel from the just-emptied cache and the drawn cover disappears at once. Measured: a temporary test opened File info for a track with a settled cover, asserted the root view drew the artwork container (`views::ARTWORK_ID` present), then processed `Message::ClearCache` with the handler extended to clear `player.artwork` exactly as approach piece 3 prescribes — the rebuilt view no longer held the artwork container (test green before the revert; all temporary changes reverted, worktree clean apart from this note). The plan's browse-row analogy does not carry over: browse rows "stay on screen" because the handler clears the cache but not the list state, while a cover's only copy lives in the cache being cleared. Criterion 2's two halves are therefore mutually exclusive under the current architecture; the last clause would require holding the drawn handle outside `ArtworkCache` (e.g. in File info panel state), touching `src/ui/screen/overlay.rs`, `src/ui/player/presentation.rs`, and `src/ui/handlers/file_info.rs` — none in the files-touched list — and adding machinery the plan excludes ("no gating machinery", "no new message"). Smallest rework: drop or reword the last clause in both places — an open panel going text-only on the clear's own redraw is harmless and matches the existing "the panel stays text-only" behavior while a fetch is in flight, and a reopen re-fetches exactly as the plan says. The rest of the plan builds cleanly: the two `clear` methods and the `clear_cache_with` seam are sound, and the temporary `ArtworkCache::clear` compiled and behaved as specified; only this contradiction blocks it.**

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
panel stays drawn until the panel reopens; the reopen re-fetches. Sign-out behavior is
unchanged on purpose: covers are public album art keyed by URL, not account-bound data like
browse rows or listening history, so the sign-out privacy design stays as it is.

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
   held, and the next File info open for that track runs the fetch again — a fake-fetch counter
   shows a new download — then draws the cover; a cover already drawn in an open panel stays
   until the panel reopens.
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

**Dedupe and scope.** Checked `## Planned` (both in-flight entries are panel keyboard row
navigation over `src/ui/views/add_to_list.rs`, `src/ui/views/bookmarks.rs`, the KeyMode
machinery, and their handlers — no cache or artwork code), `PLANS-DONE.md` (grep: the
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

## Done
