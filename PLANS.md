# Plans

## Planned

_None yet._

### Always On Top: pin the playlist editor and visualization windows too (planned 2026-12-11 by the plan role)

**Why:** Always On Top is a Winamp-wide choice, but `handlers::window::toggle_always_on_top` calls
`iced::window::set_level` only for `WinampPlayer::window_id`. A pinned player with its playlist
editor open still lets that window fall behind other applications, and a secondary window opened
while the flag is on starts unpinned. Extend the one saved flag to every open player window, without
adding a setting or changing the OPTIONS row's meaning.

**Approach:**

- `src/ui/handlers/window.rs`: add one small helper (for example
  `set_always_on_top_levels(player: &WinampPlayer, level: iced::window::Level) -> Task<Message>`)
  that batches one `iced::window::set_level(id, level)` for each open window: the main id while
  `player.window_id` is `Some`; the playlist id while `player.playlist_window_visible` holds and
  `player.playlist_window` is `Some` (skip an id that is only waiting for its close confirmation);
  and the visualization id while `player.visualization_window` is `Some`. With no ids it returns
  `Task::none()`.
- `toggle_always_on_top`: keep flipping `player.always_on_top`, then return that batch for
  `window_level(player.always_on_top)` instead of only the main `with_window_id` call. The existing
  no-main-id behaviour stays: the flag flips and no task runs when nothing is open.
- `window_opened` (the playlist open confirmation): when the id matches the stored window and
  `playlist_window_visible` holds, return `iced::window::set_level(id, window_level(true))` while
  `player.always_on_top` holds; otherwise keep the current `Task::none()`, so a stale id is still
  left alone.
- `visualization_window_opened`: the same for the stored visualization id, so a visualization
  window opened or restored while the flag is on is pinned as soon as its open resolves.
- `window_id_resolved` keeps its existing saved-level call for the main window; boot adopts the
  saved flag before the secondary restore tasks run, so their confirmations apply it there.

**Files touched:** `src/ui/handlers/window.rs`, `src/ui/tests/window_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With only the main window open, one Always On Top toggle still pins it and a second returns it to
  normal; before the main window id resolves the flag still flips and no window task runs.
- With the playlist editor and visualization windows open too, one toggle pins all three, and a
  second returns all three to normal.
- A playlist editor or visualization window opened while Always On Top is on is pinned as soon as it
  opens; one opened while the flag is off stays normal, and toggling the flag afterward updates it
  with the others.
- A stale open confirmation, or a playlist id whose window is already waiting for close
  confirmation, is not pinned or unpinned by this change.
- `docs/usage.md` says Always On Top pins the main, playlist editor, and visualization windows, and
  `docs/invariants.md` records the batch and the open-confirmation path with the new tests in its
  `Pinned by.` lists; `make check` passes.

## Done
