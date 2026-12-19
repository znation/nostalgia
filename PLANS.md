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

### Mark a song-list row that carries a saved note with a trailing ` N` marker (planned 2026-12-18 by the plan role)

**Goal.** A song row on a song-level list — `Songs`, `All Songs`, `Recently Played`, in both the
docked library and the playlist editor window, which draws the same browse surface — shows a
trailing ` N` marker when the song carries a saved non-blank note, so a user's own annotations
are visible at a glance the way Apple Music's explicit rating already is through the ` E` marker.
Today a note is invisible until the user opens File info (`Alt+3`) for each row and reads the
`Notes:` line.

**Approach.**

- Marker rule: `song_row` in `src/ui/views/browse/rows/text.rs` gains a `has_note: bool` argument
  and appends ` N` to the title it renders, after any ` E` marker — an explicit noted song reads
  `Title E N`, a noted Clean or unrated song `Title N`. The marker rides on top of the cached
title exactly like ` E` does: the list's cached `titles` (built by `store_songs` in
  `src/ui/handlers/browse/fetch.rs`) stay unmarked, so Jump to File matching, the song lists'
sort keys, the `%` title-format tokens, and the `Rating:` line are unaffected.
- Note source: the song-list view arms in `src/ui/screen/library.rs` (`CurrentView::Songs`,
  `AllSongs`, `RecentlyPlayed`) already take a second `player.state.blocking_lock()` for the
current track's id; under that same guard they pass `&state.notes` (`AppState::notes`,
  `src/state.rs` — the borrowed-map pattern the current-track id already uses) plus the player's
  note revision into `views::view_songs` / `view_all_songs` / `view_recently_played` in
  `src/ui/views/browse.rs`, which pass both to `song_list` in `src/ui/views/browse/rows/mod.rs`.
  A row's `has_note` is `notes.get(&song.id)` being `Some` and non-blank after trim: `save_note`
  trims and deletes blank notes, so only a hand-edited settings file (`note-<id>=` rows held
  verbatim, `src/settings/fields.rs`) can carry a blank entry, and it draws no marker.
- Cache invalidation: `WinampPlayer` (`src/ui/player.rs`) gains a transient `note_revision: u64`,
  not persisted — the settings file format is unchanged. `save_note` in
  `src/ui/handlers/file_info.rs`, the single write point for the Edit note submit and the
  `--set-note` / `--clear-note` remotes, increments it on both its remove and insert branches.
  The revision joins `ListKey` and `RowKey` in `src/ui/views/browse/rows/mod.rs` (whatever fields
  those structs carry when the entry is implemented), so a note save rebuilds the song list's
  rows on the next view. Without it the `LazyRow` cache would reuse the pre-save row element —
  the epoch is the row text's revision and a note save bumps none — and the marker would stay
  stale until the user navigates away and back. Note saves are rare, so a one-time rebuild per
  save is the whole cost; position and playback polls change no key.
- No new chrome: the marker is row text like ` E`, drawing through today's row styling, selection
  bar, `▶` prefix, and length label. Nothing new to compare against `winamp-screenshots/`, whose
  captures no role can view (git-lfs pointers); the marker's precedent is the landed ` E` row
  text and the pinned strings in `docs/invariants.md`.

**Files touched.** `src/ui/player.rs`, `src/ui/handlers/file_info.rs`,
`src/ui/views/browse/rows/text.rs`, `src/ui/views/browse/rows/mod.rs`, `src/ui/views/browse.rs`,
`src/ui/screen/library.rs`, `src/ui/views/tests/browse_row_text.rs`,
`src/ui/tests/note_editing_tests.rs`, `docs/invariants.md` (`## Browse row labels`),
`docs/usage.md`.

**Acceptance criteria.**

1. A song with a saved non-blank note shows its row title ending in ` N` on `Songs`, `All Songs`,
   and `Recently Played`, in the docked library and the playlist editor window alike; a song with
   no note shows its title unchanged.
2. An explicit song with a note reads `Title E N` — the rating marker before the note marker; an
   explicit song without a note still reads `Title E`; a noted song that is Clean or unrated
   reads `Title N`.
3. A blank note entry — a hand-edited settings file's `note-<id>=` — draws no marker.
4. Saving a note in the File info `Edit note` box, and `--set-note` / `--clear-note`, updates the
   marker on the song row on the next view without navigating away and back, and removes it when
   the note is removed or blanked; a remote command with no target writes nothing and bumps no
   revision.
5. The marker is display-only: Jump to File matching, the song lists' sort keys, selection,
   playback, and the cached `titles` are unchanged by a row carrying it, and the settings file
   gains no new field.
6. Tests: row-text tests in `src/ui/views/tests/browse_row_text.rs` for the four marker
   combinations and the cached-title case (mirroring
   `song_row_marks_an_explicit_track_with_a_trailing_e`), and note-revision tests in
   `src/ui/tests/note_editing_tests.rs` (a save bumps the revision on both branches, the no-target
   remotes bump nothing).
7. The `docs/usage.md` passage naming the song rows' trailing ` E` marker names the ` N` marker
   and its note rule beside it, and the `docs/invariants.md` `## Browse row labels` section's
   guarantee and `Pinned by.` list carry the marker and its revision invalidation.

**Size.** Roughly 200-300 lines including tests: one player field and one increment at the single
note write point, one `song_row` argument and marker branch, one map borrow and revision threaded
through three view functions and the two cache-key structs, two documentation edits, and about six
pinned tests. Every anchor is named above; the marker's wording and order, the blank-note rule,
the revision's write point and cache role, and the absence of new chrome are fixed — no design
question is left open for the implementer.

## Done
