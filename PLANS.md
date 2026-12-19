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

### Mark an explicit track in the song lists with a trailing `E` content-rating marker (planned 2026-12-18 by the plan role)

**Goal.** Apple Music reports each song's content rating on
`Song::content_rating` (`ContentRating::Explicit` / `ContentRating::Clean`,
src/library.rs), and the app already surfaces it in two places — the File info
panel's `Rating:` line (src/ui/views/file_info.rs) and the `%r` title-format
token (`push_format_token` in src/ui/player/presentation.rs) — but the song
lists' rows (the `Songs`, `All Songs`, and `Recently Played` levels, all built
by `song_row` in src/ui/views/browse/rows/text.rs) render only
`<artist> - <title>`, so a user picking a track from a list cannot see which
ones carry explicit content without opening File info on each row. This plan
appends a trailing ` E` to an explicit track's row title so the rating is
visible at a glance where the user chooses the track; Clean and unrated tracks
stay unmarked, the convention that flags only explicit content.

**Marker decision (settled here; no design question left open).** The marker is
one space and a capital `E` appended to the row's title: an explicit track with
an artist reads `<artist> - <title> E`, one with no artist reads `<title> E`.
The marker is appended in `song_row`'s returned title only — the per-row cached
titles in `BrowseList::titles` (built by `store_songs`' `store_with_row_text`
call in src/ui/handlers/browse/fetch.rs) are NOT touched, so the Jump to File
panel's matching (src/ui/views/jump_file/matching.rs, which reads
`songs.titles`) keeps matching the unmarked title and a search naming the title
without the marker still finds the row. Only `ContentRating::Explicit` is
marked; `Clean` and `None` are unmarked.

**Approach.** One function change and its tests; no new state, no wire command,
no settings field, no CLI surface change, no cache change.

1. src/ui/views/browse/rows/text.rs: add `ContentRating` to the
   `use crate::library::{Album, Artist, Playlist, Song}` import, and in
   `song_row` append `" E"` to the returned title when
   `song.content_rating == Some(ContentRating::Explicit)`. The cached-title
   path (`Cow::Borrowed`) becomes an owned `Cow::Owned` carrying the marker for
   an explicit row only, so the extra allocation is bounded to explicit tracks
   and the list's title cache stays byte-for-byte unchanged. Update the
   function's doc comment to name the marker.
2. Tests in src/ui/views/tests/browse_row_text.rs beside the existing
   `song_row_*` tests: an explicit track's row title ends with ` E` (with an
   artist and with an empty artist), a `Clean` track's and a `None`-rating
   track's titles are unchanged, and a cached-title row for an explicit track
   returns the cached value with ` E` appended (the cache is the base, the
   marker rides on top). The existing `song_row_*` tests keep passing
   unchanged — `test_support::fixtures::sample_song` carries
   `content_rating: None`, so none of them gains a marker.
3. Docs in the same change: docs/usage.md's browse passage — the sentence that
   song rows read `artist - title` (or the title alone when the artist is
   empty) — gains the explicit marker; docs/invariants.md's browse/song-row
   guarantee gains the marker clause and the new tests in its Pinned-by list.
4. `cargo build --locked` exits 0.

**Dedupe and scope.** Grepped PLANS.md `## Planned`, PLANS-DONE.md, BUGS.md,
and BUGS-FIXED.md for existing work on content ratings or explicit markers: the
only `content_rating` / `Explicit` mentions are the File info `Rating:` line,
the `%r` title-format token, and the sample library's `content_rating: None`
fixtures — no planned or finished entry adds a list marker. The in-flight
stream-URL-naming entry and the pending `--print-signed-in` entry touch neither
the song rows nor content ratings. The File info panel, the `%r` token, the
cached titles, and Jump to File matching are unchanged; the playlist and
library windows reuse the same `song_row`, so they mark explicit rows too with
no extra change.

**Files touched.** src/ui/views/browse/rows/text.rs,
src/ui/views/tests/browse_row_text.rs, docs/usage.md, docs/invariants.md.

**Acceptance criteria.**

1. Given a song list (`Songs`, `All Songs`, or `Recently Played`) containing a
   track whose `content_rating` is `Explicit` and whose artist is non-empty,
   that track's row title is `<artist> - <title> E` — the title with one space
   and `E` appended; the row's length label and current-track `▶` marker are
   unchanged.
2. Given such a track with an empty artist, its row title is `<title> E`.
3. Given a track whose `content_rating` is `Clean`, or is `None`, its row title
   is unchanged — no marker.
4. Given an explicit track whose row was served from the list's cached title,
   the rendered title is that cached value with ` E` appended, and the list's
   cached `BrowseList::titles` entry itself carries no marker, so Jump to File
   matching is unaffected.
5. The File info panel's `Rating:` line and the `%r` title-format token render
   exactly as before.
6. The marker cases (explicit with an artist, explicit with no artist, clean,
   none, and the cached-title base) are pinned by tests in
   src/ui/views/tests/browse_row_text.rs; the existing `song_row_*` tests keep
   passing unchanged.
7. docs/usage.md and docs/invariants.md name the ` E` explicit marker on song
   rows.
8. `cargo build --locked` exits 0.

## Done
