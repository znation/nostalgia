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

### Persist fetched cover art to a disk cache beside the settings file so File info serves covers across restarts and offline (planned 2026-12-18 by the plan role)

**Goal.** Cover art is cached per process today: `artwork::load` keeps decoded `Handle`s in the
process-wide in-memory `ArtworkCache` (`src/artwork.rs`, bounded by `MAX_ARTWORK_ENTRIES`, with
permanent failures remembered as session-scoped misses), so every relaunch refetches the covers of
every album the user reopens, and an offline launch shows none of them. The browse cache
(`browse-cache.json`) already persists beside the settings file for exactly this reason. Give the
art a matching persistence tier: a successful fetch is written to a disk cache beside the settings
file, and opening File info for a track whose cover a previous launch fetched serves it from disk
without a network fetch.

**Approach.**

1. New module `src/artwork_disk.rs`: a bounded store for one file, `artwork-cache.bin`, beside the
   settings file, resolved exactly like `BrowseCache::beside_settings` (the settings file's parent
   directory; invalid when no settings path resolves — reads answer `None` and writes do nothing,
   the same disabled degradation the browse cache takes). The store holds successful fetches only;
   permanent misses stay session-scoped in the in-memory cache, as today.
   - Format: length-prefixed binary — a version/count header, then per entry a `u64` URL length,
     the UTF-8 URL, a `u64` byte length, and the image bytes, in insertion order. Every length is
     checked against the file cap before any allocation; a truncated, oversized, or otherwise
     malformed file reads as empty (no panic, no partial entries).
   - Caps: at most `MAX_ARTWORK_ENTRIES` (32 — the constant the in-memory cache uses) entries and
     at most 64 MiB of stored bytes in total; an insert past either evicts oldest-first. A hit
     never rewrites the file (no LRU promotion).
   - Writes are serialized by one process-wide mutex (concurrent fetch completions can store at the
     same time) and land atomically as temp file plus rename in the settings directory, under the
     same directory-safety rules `src/settings/cache/safety.rs` applies there (sticky-bit ancestor
     trust, symlink refusal); a directory that cannot be made safe leaves the store invalid for
     the launch. A failed store prints one stderr line naming the path and the cause, and the
     fetch still succeeds with the decoded cover.
2. `src/artwork.rs`: restructure the blocking fetch body so the raw bytes are visible — extract
   the body of `fetch` into a function taking the URL and an injectable download closure returning
   the bounded raw bytes (`Result<Vec<u8>, ArtworkFailure>`), and decode `Handle` from the bytes.
   The body first consults the disk store (a hit decodes and returns without running the
   download); on a miss it downloads, stores the bytes, then decodes. `load`, `load_with_cap`, the
   in-flight cap, `ArtworkCache`, `handlers::file_info::request_artwork`,
   `handlers::file_info::artwork_loaded`, and `Message::ArtworkLoaded` keep their current shapes,
   so the existing `load_with_cap` seam tests and the File info flow are untouched.
3. Startup wiring at the `src/apple_music.rs` site that builds
   `BrowseCache::beside_settings(FileStore::environment_path().as_deref())`: hand the resolved
   settings path to the artwork store so the fetch path can resolve its file.
4. Docs: `docs/usage.md`'s File info section (the cover-art paragraph) states that covers persist
   across relaunches in `artwork-cache.bin` beside the settings file and serve offline; a new
   `## Artwork disk cache` section of `docs/invariants.md` pins the new guarantees with tests, and
   the `## File info panel` section's cache sentence names the disk tier. No CLI surface changes,
   so HELP_TEXT and README stay as they are.

**Files touched.** `src/artwork_disk.rs` (new), `src/artwork.rs`, `src/apple_music.rs`,
`docs/usage.md`, `docs/invariants.md`, plus tests: store unit tests beside the new module, and the
disk-path tests in the `src/artwork.rs` test module and the File info test family
(`src/ui/tests/file_info_tests.rs`).

**Acceptance criteria.**

1. A store round-trip: storing bytes under a URL and reading them back returns the same bytes, in
   a file named `artwork-cache.bin` beside the settings file.
2. Disk hit: given a cache file holding the cover for a track's `artwork_url`, opening File info
   renders the cover and the download never runs — provable with an injected counting download
   that fails the test if called, including in a no-network test.
3. Persist after miss: given no cache entry, a successful fetch (injected download) both renders
   the cover and writes the bytes to the cache file, and a later read returns them.
4. Eviction: a 33rd distinct cover evicts the first-stored one — the evicted URL reads as a miss
   on the next open while the newest entry is present; a total-bytes overrun evicts oldest-first
   the same way.
5. A truncated, malformed, or oversized cache file yields no cover and no crash, and the next
   successful fetch repopulates the file.
6. Two stores running concurrently leave a file that parses back to both entries.
7. With no settings path resolved, reads answer `None` and writes do nothing and nothing panics:
   the launch behaves exactly as it does today.
8. The panel's existing behavior is unchanged: memory-cache hits, session-scoped permanent
   misses, transient-failure retries, the 8 MiB per-image cap (`MAX_ARTWORK_BYTES`), and the
   artwork URL refusal all still hold — the existing artwork and File info tests pass.

**Size.** Roughly 500 lines including tests: one new store module (format, caps, eviction,
atomic write), one restructured fetch body with the disk consult and persist call, one startup
path hand-off, two documentation edits, and eight or nine pinned tests. Every anchor is named
above; the format, caps, eviction order, and failure behavior are fixed — no design question is
left open for the implementer.

## Done
