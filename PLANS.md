# Plans

## Planned

_None yet._

### Browse context menu: open File info for a song row (planned 2026-12-11 by the plan role)

**Why:** The browse row's right-click menu is Nostalgia's version of Winamp's playlist context
menu, but it offers no `File info` row: a mouse user must select the row, then reach for Alt+3.
Winamp's playlist right-click opens the file-info dialog for the pressed song. Add the same row to
the context menu on the levels whose rows are songs, reusing the existing File info panel so the
menu gains no state and no fetch of its own.

**Approach:**

- `src/ui/message/context.rs`: add `BrowseContextAction::FileInfo` beside the existing actions.
- `src/ui/handlers/browse/context.rs`: in `context_rows_for`, add a `File info` row after `Open`
  when the showing level's rows are songs — `CurrentView::Songs`, `CurrentView::AllSongs`, and
  `CurrentView::RecentlyPlayed`, the three levels `WinampPlayer::file_info_track` resolves a
  selected song from. A small predicate (for example `fn rows_are_songs(view: &CurrentView) -> bool`)
  keeps the three-way match in one place. Every other level keeps its current rows unchanged.
- `browse_context_action`: map `BrowseContextAction::FileInfo` to `Message::ToggleFileInfo`, after
  the existing menu-closing step, so the row runs exactly the Alt+3 toggle (which also closes any
  other transient panel and restores a shaded window itself). No new handler or player field.
- `docs/usage.md`'s context-menu paragraph: list `File info` among the rows and say it appears on
  the song lists (`Songs`, `All Songs`, Recently Played) and opens File info for the right-clicked
  row's song, while the album, artist, playlist, genre, year, and composer lists omit it.
- `docs/invariants.md` `## Browse row context menu`: record the row's song-level restriction and
  its `ToggleFileInfo` dispatch, and add the new tests to the `Pinned by.` list.

**Files touched:** `src/ui/message/context.rs`, `src/ui/handlers/browse/context.rs`,
`src/ui/tests/browse_context_tests.rs`, `src/ui/views/tests/browse_context.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- Right-clicking a row on the `Songs`, `All Songs`, or `Recently Played` list draws a `File info`
  row; choosing it closes the menu and opens the File info panel for the row that was
  right-clicked, showing that song's title/artist/album and not the currently playing track, with
  playback unchanged.
- The `Artists`, `Albums`, `All Albums`, `Recently Added`, `Playlists`, `Genres`, `Years`, and
  `Composers` menus draw no `File info` row, and their existing rows are unchanged.
- The new row keeps the menu's existing rules: Escape, `Close`, or the backdrop closes without
  opening File info, and every other row still closes the menu and runs its existing action.
- `docs/usage.md` names the row and its song-list levels, `docs/invariants.md` records the
  guarantee with the new tests in `Pinned by.`, and `make check` passes.

## Done
