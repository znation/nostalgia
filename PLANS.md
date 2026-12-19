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

### List file support, part 1/2: Export the showing song list's ids to a text file from an `Export list...` OPTIONS row (planned 2026-12-18 by the plan role)

**Goal.** A saved list lives only in the settings file (`Settings::saved_playlists`,
written as `user_playlist=<name>:<id>,<id>` lines), so there is no way to keep a
list outside that file — back it up, move it to another machine, or hand it to
someone. This plan adds an `Export list...` row to the OPTIONS menu that writes
the showing song list's ids, in showing order, to a user-named text file. Part
2/2 (below) reads that format back as a saved list; this part is independently
mergeable — the file is useful to anything that reads a line-per-id text file.

**Format decision (settled here; no design question left open).** The file is
plain UTF-8 text: every line is trimmed; a blank line is skipped; a line
starting with `#` is a comment and skipped; every other line is one song id,
and the ids are read in file order. No extension is enforced and no name line
is written — the file is the id sequence, nothing else. Ids, not URLs: saved
lists store ids only, ids are the library's stable identifiers, and Apple
Music preview URLs expire, so an M3U-style URL file was ruled out.

**Approach.** UI and handler change only — no settings field, no wire command,
no CLI flag, no new key chord (the OPTIONS menu's keyboard move order follows
`OptionsRow::ALL`).

1. src/ui/message/options.rs: add an `ExportList` variant to `OptionsRow`
   after `AddToList` (bump `ALL`'s length), its `message()` giving the new
   toggle message the way `PlayUrl`/`Bookmarks` give their toggles.
2. src/ui/message.rs: add `Message::ToggleExportList`,
   `Message::ExportListChanged(String)`, and `Message::ExportListSubmitted`
   beside the Save list variants; dispatch them in src/ui/mod.rs beside the
   `ToggleSaveList` arm.
3. src/ui/player.rs: add `export_list_open: bool`, `export_list_path: String`,
   and `export_list_note: Option<String>` beside the `save_list_*` fields, and
   join every panel-open check `save_list_open` participates in (the check at
   the `save_list_open` field's neighbors), so the export panel opens, closes,
   and is replaced by another panel exactly as the Save list panel is
   (docs/invariants.md `## Transient panel dismissal`).
4. New src/ui/handlers/save_list/export.rs: the toggle opens and closes the
   panel exactly like the Save list toggle in src/ui/handlers/save_list/save.rs
   (shade restore included) and is a silent no-op — no panel, no state change —
   on any view other than Songs, All Songs, or Recently Played, and while the
   showing list is empty, loading, or failed, reusing `can_save_showing_list`
   (widened to `pub(in crate::ui)` if needed). The submit handler: an empty or
   whitespace-only path stores the note `Type a path` and keeps the panel open;
   otherwise it takes the showing list's ids through `showing_song_list` and
   `song_ids` (same module), writes them one per line in showing order with a
   trailing newline to the typed path as given (relative paths resolve against
   the process's current directory; an existing file is overwritten), and
   closes the panel. A write error stores the note `Export failed`, keeps the
   panel open, and logs the verbatim `io::Error` on stderr.
5. src/ui/views/save_list.rs: `view_export_list_overlay` reusing the shared
   `NamingPanel`/`view_naming_panel` (src/ui/views/modal.rs) — heading
   `EXPORT LIST`, placeholder `File path`, input id
   `nostalgia-export-list-path`, close `Message::ToggleExportList`, no delete
   row — stacked by src/ui/screen/overlay.rs beside the `player.save_list_open`
   branch. src/ui/views/options.rs: the row's label is `Export list...` in
   `options_row_label`.
6. Tests in a new src/ui/tests/export_list_tests.rs (registered in
   src/ui/tests/mod.rs) beside the existing save-list tests, and the OPTIONS
   view tests in src/ui/views/tests/options.rs updated for the new row: the
   row's press opens the panel on a showing Songs list and the menu lists
   `Export list...` between `Add to list` and `About Nostalgia`; the press is a
   silent no-op on an Artists level and on an empty, loading, or failed showing
   list; a successful submit writes a file whose lines are exactly the showing
   list's ids in order, one per line with a trailing newline, and closes the
   panel; an empty or whitespace path keeps the panel open with `Type a path`
   and writes nothing; an unwritable path keeps the panel open with `Export
   failed`.
7. Docs in the same change: docs/usage.md's OPTIONS menu row list gains `Export
   list...` and a short passage pins the file format (trimmed non-comment lines
   are song ids in order), the current-directory resolution of relative paths,
   and the overwrite; docs/invariants.md's `## Options panel` section gains the
   row and a new `## List file export` section carries the gate, the format,
   the two refusal notes, and the tests in its Pinned-by list.
8. `cargo build --locked` exits 0.

**Acceptance criteria.**

- Given a signed-out player showing a non-empty Songs list, pressing the
  OPTIONS `Export list...` row opens the `EXPORT LIST` panel with an empty
  `File path` box; typing a writable path and submitting writes a file whose
  non-comment lines are exactly the showing list's song ids in showing order,
  one per line with a trailing newline, and closes the panel.
- The row is a silent no-op — no panel opens — on any view other than Songs,
  All Songs, or Recently Played, and while the showing list is empty, loading,
  or failed: the same rule the `Save list` button follows.
- An empty or whitespace-only path keeps the panel open with the inline note
  `Type a path` and writes no file; a path that cannot be written keeps the
  panel open with the inline note `Export failed` and logs the verbatim
  `io::Error` on stderr.
- The file format is documented in docs/usage.md as above, and a file it
  describes parses under part 2/2's reader: trimmed non-`#` non-blank lines
  are the ids, in order.
- The tests named in step 6 pin every criterion above; docs/invariants.md
  names them too.

**Dedupe and scope.** Grepped src, docs/usage.md, docs/invariants.md, and
PLANS-DONE.md for an export/import/list-file capability: the only hits are Rust
`import`/re-export prose and the `user_playlist=` settings-line format itself —
no planned or finished entry adds a list file. The pending disk-cache entry
covers cover-art persistence only. The library band's button row is left
untouched (the open BUGS.md chrome complaint counts its buttons); the OPTIONS
menu already carries panel-opening rows (`Play URL...`, `Bookmarks...`,
`Preferences...`, `Add to list`), so this adds one row to an existing vocabulary
instead of new chrome.

### List file support, part 2/2: Import a saved list from a text file of song ids through an `Import list...` OPTIONS row (planned 2026-12-18 by the plan role; "requires part 1/2 landed")

**Goal.** The file part 1/2's `Export list...` writes can be turned back into a
saved list: an `Import list...` row in the OPTIONS menu reads a list file and
stores it under the file's stem, so an exported list is restorable on this
machine — visible in the Playlists view at once and persisted in the settings
file.

**Decisions (settled here; no design question left open).** The list's name is
the file's stem (`Path::file_stem`), validated through `naming::checked_name`
like every saved-list name. Committing replaces in place a case-insensitively
matching existing list (keeping its stored name and position) or appends a new
list at the end — the same rule the Save list panel follows. Import is
local-only: it issues no Apple Music request and touches no
`save_list_note`/`save_list_sync_epoch`, even signed in; a list's remote copy,
if any, is left alone, exactly as local row edits leave it. Ids the library no
longer answers are dropped when the list opens — the existing resolution rule
in src/ui/handlers/save_list/open.rs, unchanged. Ids are validated against the
settings line format: `user_playlist=` splits its value at the first `:` and
comma-splits the id tail, so an imported id containing `,`, any control
character, or leading/trailing whitespace is refused at import instead of
corrupting the line or shifting on the round trip.

**Approach.**

1. src/ui/message/options.rs: add an `ImportList` variant to `OptionsRow`
   after `ExportList` (bump `ALL`'s length), its `message()` giving the new
   toggle. src/ui/views/options.rs: the label is `Import list...`.
2. src/ui/message.rs: `Message::ToggleImportList`,
   `Message::ImportListChanged(String)`, `Message::ImportListSubmitted` beside
   the export variants; dispatch in src/ui/mod.rs. src/ui/player.rs:
   `import_list_open`, `import_list_path`, `import_list_note` beside the
   export fields, joining the same panel-open checks.
3. New src/ui/handlers/save_list/import.rs: the toggle opens and closes the
   panel exactly like the export/save toggles — on every browse level, since
   import reads no showing list. The submit handler: an empty path stores
   `Type a path`; an unreadable file stores `Import failed` with the verbatim
   `io::Error` on stderr; parsing trims each line, skips blank and `#`-leading
   lines, and collects the rest as ids in file order; zero ids store `The file
   holds no song ids`; any id that is empty after trimming, differs from its
   trimmed form, contains `,`, or contains any control character stores `One
   of the song ids is not plain text` — every refusal keeps the panel open and
   saves nothing. A refused stem stores `naming::checked_name`'s note (for
   example `Use it without a colon`).
4. The commit shares one helper with `commit_showing_list` (src/ui/handlers/
   save_list/save.rs): factor its local half — the `saved_playlist_index`
   replace-or-push plus `refresh_saved_playlist_rows` — into a helper taking
   `(name, ids)`, called by both the save path (behavior unchanged) and the
   import path, which closes the panel after a successful commit. No
   `sync_into` call, no epoch bump, no note on the save panel.
5. src/ui/views/save_list.rs: `view_import_list_overlay` reusing `NamingPanel`
   — heading `IMPORT LIST`, placeholder `File path`, input id
   `nostalgia-import-list-path`, close `Message::ToggleImportList`, no delete
   row — stacked by src/ui/screen/overlay.rs beside the export branch.
6. Tests in a new src/ui/tests/import_list_tests.rs (registered in
   src/ui/tests/mod.rs), and the OPTIONS view tests updated for the row: a
   hand-written fixture file (ids one per line, a `#` comment line, a blank
   line) imports under the file's stem with the file's ids in order, closes the
   panel, and refreshes the Playlists sentinel rows; a round trip — export a
   showing Songs list through part 1/2's handler, import the file back — yields
   the same ids under the exported file's stem; a comma-bearing, control-
   character-bearing, or whitespace-padded id stores `One of the song ids is
   not plain text` and saves no list; a comments-only file stores `The file
   holds no song ids`; a stem containing `:` stores `Use it without a colon`;
   importing over an existing name (case-insensitively) replaces the ids in
   place keeping the stored name and position; a signed-in player's import
   issues no request through the injectable `AppleMusicService` seam and leaves
   `save_list_note` untouched; an unreadable path stores `Import failed`; an
   empty path stores `Type a path`.
7. Docs in the same change: docs/usage.md's OPTIONS menu row list gains `Import
   list...` and the list-file passage gains the import rules (name from the
   file's stem, in-place replacement on a case-insensitive name match, id
   refusals, local-only — no Apple Music write); docs/invariants.md's `##
   Options panel` section gains the row and the `## List file export` section
   (or a sibling import section) carries the validation rules, the commit
   semantics, and the tests in its Pinned-by list.
8. `cargo build --locked` exits 0.

**Acceptance criteria.**

- Given a list file whose trimmed non-`#` lines are song ids, pressing the
  OPTIONS `Import list...` row on any browse level opens the `IMPORT LIST`
  panel; typing the file's path and submitting stores a saved list named after
  the file's stem holding exactly those ids in that order, closes the panel, and
  shows the list in the Playlists view without a restart.
- Importing over an existing list's name (ignoring ASCII case) replaces that
  list's ids in place, keeping its stored name and position; the settings file
  persists the result through the existing save pipeline (no new settings
  field).
- Every refusal above keeps the panel open, saves nothing, and shows its exact
  note; an unreadable file additionally logs the verbatim `io::Error` on
  stderr.
- A signed-in import issues no Apple Music request and writes no note or epoch
  on the Save list panel's state; an imported list's existing remote copy, if
  any, is untouched.
- The tests named in step 6 pin every criterion above, including the round
  trip against part 1/2's writer; docs/invariants.md names them too.

**Dedupe and scope.** Part 1/2 defines and implements the writer; this entry
implements the reader against the format it pins, which is why it carries the
`"requires part 1/2 landed"` clause. No other planned, pending, or finished
entry covers list files (the same grep as part 1/2: only `user_playlist=`
settings-format prose). The commit helper factor is the only touch on the save
path, and the save path's behavior is unchanged and stays pinned by its
existing tests.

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

### Make the File info panel's `Artist:` and `Album:` lines jump the library to that artist's albums or that album's songs when the name resolves in the cached browse list (planned 2026-12-18 by the plan role)

**Goal.** The File info panel draws `Artist: <name>` and `Album: <title>` as inert text. Make
each line navigate when it can: when the panel's track names an artist that a row of the cached
Artists list carries under that exact display name, the line draws as a chrome button that
closes the panel and jumps the library to that artist's albums; the `Album:` line does the same
against the album list the current view resolves. When the name resolves nowhere, the line stays
the plain text it is today — the panel never draws a control that does nothing.

**Approach.**

1. `src/ui/player/presentation.rs`: two resolvers beside `file_info_track`/`file_info_track_id`.
   - `file_info_artist_target(&self, track: &views::KnownTrack) -> Option<(u64, usize)>` — an
     empty `track.artist` answers `None`; otherwise the first index in `self.artists.items`
     whose `Artist::name` equals it exactly, paired with `self.artists.epoch`.
   - `file_info_album_target(&self, track: &views::KnownTrack) -> Option<(u64, usize)>` — the
     same against `Album::title` (the bare album title, not `display_title`), but in the list the
     current view resolves: `handlers::browse::showing_album_list`'s choice (Albums →
     `player.albums`, AllAlbums → `player.all_albums`, RecentlyAdded → `player.recently_added`)
     with `player.albums` as the fallback for every other view — the same resolution
     `selection::albums::album_at` applies, so the target's epoch always names the list the
     click's `album_selected` will read. First exact match in list order wins; a loading, failed,
     or empty list holds no rows and answers `None`.
2. `src/ui/screen/overlay.rs`'s File info branch: resolve both targets from the resolved track
   before moving it into the view, and pass them to `views::view_file_info_overlay`.
3. `src/ui/views/file_info.rs`: `view_file_info_overlay` gains `artist_target: Option<(u64,
   usize)>` and `album_target: Option<(u64, usize)>`. With `Some((epoch, index))`, the line draws
   as a chrome button whose label is byte-identical to the plain line's text
   (`format!("{ARTIST_LABEL}{}", track.artist)` / the `ALBUM_LABEL` form), in the panel's own
   button vocabulary — `theme::ui_font()` with `style::chrome_button_style`, snug width, owned
   label in the shape of `views::bookmarks::bookmark_button` — publishing `Message::FileInfoArtist
   { epoch, index }` or `Message::FileInfoAlbum { epoch, index }`. With `None`, the line stays
   the plain `Text` it is today. A line is drawn only while its field is non-empty, as today.
4. `src/ui/message.rs`: two variants `FileInfoArtist { epoch, index }` and
   `FileInfoAlbum { epoch, index }` documented as the File info panel's navigation buttons;
   `src/ui/mod.rs` dispatches them beside the `ArtistSelected`/`AlbumSelected` arms to the new
   handlers.
5. `src/ui/handlers/file_info.rs`: `file_info_artist(player, epoch, index)` and
   `file_info_album(player, epoch, index)`. Each first checks the target still resolves —
   `player.artists.select(epoch, index)` / the album resolver's list `select` — and a stale
   epoch or out-of-range index changes nothing at all: the panel stays open, no fetch is issued,
   the view stays. A live target then closes the panel and delegates to the existing row-press
   handlers `handlers::browse::selection::artist_selected` / `album_selected`, which switch the
   view and fetch the artist's albums or the album's songs under their existing staleness and
   epoch checks — navigation reuses the row-press path wholesale, so the Albums/Songs transition,
   the fetch reports, and `songs_origin` behave exactly as opening the same row from the list.
6. Panel closing: extract `toggle_file_info`'s visible branch in
   `src/ui/handlers/window/panels.rs` — flip `file_info_visible` off and clear the Edit note
   box's flag, text, refusal note, and recorded track id — into a `close_file_info(player)` in
   the same module; the toggle's close branch and both navigate handlers call it, so navigation
   closes the panel exactly as Alt+3's close does and a reopen never inherits a stale Edit note
   box.
7. Docs: `docs/usage.md`'s File info passage says the `Artist:` and `Album:` lines are buttons
   that jump the library to that artist's albums or that album's songs — closing the panel — when
   the name matches a row of the cached browse list (the view's album list on the album views,
   the artist-scoped albums list elsewhere), and stay plain text when it does not;
   `docs/invariants.md`'s `## File info panel` section gains the navigation guarantee (exact
   display-name match, first match wins, the view's album-list resolution, the stale-target
   no-op, the close matching Alt+3's) and the new tests in its Pinned by. No CLI surface changes,
   so HELP_TEXT, README, and `src/cli/inventory.rs` stay as they are.

The visible change is contained in the File info panel, a replacement component whose buttons
already draw in the panel's chrome vocabulary; the implementer keeps the line's label text
byte-identical and compares the panel against its own rendered look and the pinned strings in
`docs/invariants.md` (the reference captures in `winamp-screenshots/` and `docs/screenshots/`
are git-lfs pointers no role can view — name that in the summary rather than a pixel claim).

**Files touched.** `src/ui/player/presentation.rs`, `src/ui/screen/overlay.rs`,
`src/ui/views/file_info.rs`, `src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/file_info.rs`,
`src/ui/handlers/window/panels.rs`, `docs/usage.md`, `docs/invariants.md`, plus tests:
view tests in `src/ui/views/tests/file_info.rs` (the `file_info_element` helper's calls take the
two new parameters) and handler tests in `src/ui/tests/file_info_tests.rs`.

**Acceptance criteria.**

1. Artist jump: with `player.artists` holding an artist whose name equals the panel track's
   artist, the panel draws `Artist: <name>` as a button with that exact label; dispatching its
   message closes the panel (Edit note state cleared), switches the library to the Albums view,
   and the stub service records a fetch for that artist's id; when the fetch lands, the Albums
   list holds that artist's albums.
2. Album jump: likewise against the resolving album list — the button's message closes the
   panel, switches to the Songs view, fetches the album's songs by the album's id, and lands
   them in the songs list; from the AllAlbums view the target resolves against `all_albums`, and
   from a non-album view against `player.albums`, each at that list's epoch.
3. Unresolvable name: with the track's artist or album absent from the resolving list, or the
   list empty, loading, or failed, the line draws as the plain text it is today and no button
   exists for it.
4. Empty fields: a track with an empty artist or album leaves the line out entirely, as today.
5. Stale target: dispatching `FileInfoArtist` or `FileInfoAlbum` with an epoch the list no
   longer answers changes nothing — panel stays open, no fetch is issued, the view stays.
6. First match wins: two rows sharing the display name, the button targets the earlier row.
7. The panel's other lines, the `Edit note`/`Close` buttons, the artwork placement, and every
   existing File info test's behavior are unchanged; the existing view and handler tests pass
   with only the `view_file_info_overlay` call-shape updates.

**Size.** Roughly 350-450 lines including tests: two resolvers, two view parameters and a
button-vs-text branch, two messages and dispatch arms, two handlers, one extracted close
helper, two documentation edits, and about six pinned tests across the two existing test files.
Every anchor is named above; the match rule, list resolution, stale behavior, and close
semantics are fixed — no design question is left open for the implementer.

## Done
