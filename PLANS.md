# Plans

## Planned

_None yet._

### Playlist editor window: remember its window-shade mode across relaunches (planned 2026-12-11 by the plan role)

**Why:** The main window's rolled-up state is saved as `shade=` and reopened
rolled up, and the separate playlist editor window saves its open state and
position, but its shade flag is layout state only: closing the window resets
`WinampPlayer::playlist_window_shaded` and a relaunch reopens a saved-open
playlist window at 550×320 even when it was left as the 14px strip. A user who
keeps the playlist rolled up beside the main window (the arrangement in
`winamp-screenshots/winamp-2.05-windowshade.gif`) loses that layout on every
relaunch.

**Approach:**

- `src/settings.rs`: add a `playlist_window_shaded: bool` field beside
  `playlist_window_visible`, default `false`, with `playlist_window_shaded()`
  and `set_playlist_window_shaded(bool)` accessors, and include it in the
  `PartialEq` field list and comparison.
- `src/settings/text/encode.rs`: write `playlist_window_shaded={}` beside the
  playlist window's visible line. `src/settings/text/mod.rs`: parse a
  `playlist_window_shaded` key with the same `parse_into`/`unusable_value` arm
  as `playlist_window_visible`, so a missing or malformed value falls back to
  unshaded and reports the line.
- `src/ui/player/persist.rs`: `persist_settings_if_changed` copies
  `self.playlist_window_shaded` onto the snapshot, and `adopt_saved_settings`
  restores it from `saved.playlist_window_shaded()`.
- `src/ui/handlers/window.rs`: `playlist_window_settings` takes the shade flag
  (or the target size) and opens at `playlist_window_target_size(shaded)`.
  `restore_playlist_window` and `toggle_playlist_window` pass
  `player.playlist_window_shaded` and stop resetting it to `false`; remove the
  reset from `window_closed`'s playlist arm too, so closing and reopening a
  shaded playlist window keeps the strip. Closing still only clears the open
  state; no close path changes the shade flag.
- Tests: extend `playlist_window_state_round_trips_and_ignores_malformed_values`
  (in `src/settings/tests.rs`) for the new line, including a malformed value
  falling back to unshaded. Extend
  `saved_playlist_window_state_is_adopted_at_boot` and
  `playlist_window_settings_are_undecorated_and_fixed_size`
  (in `src/ui/tests/window_tests.rs`) for adoption and the shaded 550×14 size,
  add a boot-restore assertion that a saved-shaded window opens shaded, and
  change `closing_and_reopening_the_playlist_window_resets_the_shade` to
  expect the shade to survive. Add a playlist-shade pair beside the main
  window's `toggle_window_shade_reaches_the_saved_snapshot` and
  `saved_shade_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`).
- `docs/usage.md`: in the playlist-window paragraph, say the window remembers
  its open state, position, and rolled-up state, so a relaunch reopens it at
  its saved spot and size and closing then reopening keeps the shade; replace
  “A playlist window reopened after closing starts unshaded.” In the settings
  paragraph, add `playlist_window_shaded=` beside the playlist window's other
  saved values. `docs/invariants.md`: in `## Playlist window` replace the
  “layout state only and is not saved” sentence with the persistence
  guarantee, and in `## Settings persistence` add the saved flag and the new
  test pins.

**Files touched:** `src/settings.rs`, `src/settings/text/encode.rs`,
`src/settings/text/mod.rs`, `src/settings/tests.rs`, `src/ui/player/persist.rs`,
`src/ui/handlers/window.rs`, `src/ui/tests/window_tests.rs`,
`src/ui/tests/toggle_persist_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance:**

- With the playlist window open and unshaded, pressing its shade button rolls
  it up, and the next save writes `playlist_window_shaded=true`; rolling it
  back down and saving writes `false`.
- A settings file with `playlist_window_visible=true` and
  `playlist_window_shaded=true` opens the playlist window as the 550×14 strip
  at its saved position on the next launch, while the same file with the flag
  false opens the 550×320 list.
- Closing the shaded playlist window through its `✕`, the `PL` button, or the
  window manager and reopening it in the same run brings back the strip, not
  the full list; the strip's `□` restores the full window.
- A missing or malformed `playlist_window_shaded` value reopens unshaded and
  reports the unusable line like the other malformed settings values.
- The main window's saved `shade=` mode, position, and other windows' saved
  state keep their existing behavior.
- `make check` passes.

## Done
