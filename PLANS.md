# Plans

## Planned

### Keyboard: show and hide the docked library panel with `L` (planned 2026-12-11 by the plan role)

**Goal.** The docked library panel's only route today is the OPTIONS menu's `Library: Shown/Hidden`
row. The equalizer panel, by contrast, has plain/Shift-held `E`, physical Alt+G, and the
rebindable `equalizer-panel` action; the library panel has no keyboard binding and no entry in
the configurable keymap. Add plain/Shift-held `L` as the default chord for a new configurable
`library-panel` action publishing the existing `Message::ToggleLibraryPanel`. Nostalgia's docked
library has no Winamp 2.x counterpart, so `L` ("library") is this project's binding, not a
classic one; putting it in `ACTIONS` lets the settings file move or unbind it like every other
action. It is the same layout-only toggle as the OPTIONS row: it changes no playback, equalizer,
browse, search, or selection state, and it does nothing while the window is shaded (where no
library is drawn).

**Approach.**

- `src/settings/keymap.rs`: add an `ActionDef` for `library-panel` to `ACTIONS` directly after the
  `equalizer-panel` entry, with `defaults: &[chord(character('l')), shifted(character('l'))]`.
  Both defaults are needed: `bound_action` matches an action's default chords with exact
  modifier bits, and unlike the classic table's plain-letter arms it grants a new `ACTIONS`-only
  action no Shift leniency, so a lone plain chord would leave Shift+L unbound. The action can be
  moved with `key-library-panel=<keysym>` and unbound with an empty value.
- `src/ui/shortcuts.rs`: add `"library-panel" => Some(Message::ToggleLibraryPanel)` to
  `action_message`. No arm in `shortcut()` or `panel_shortcut()` is needed: `message_for_with`
  consults `ACTIONS` through `bound_action` before `classic_message_for`, so the defaults and
  saved overrides both resolve there. Extend the module doc's binding list (and the `shortcut()`
  doc's plain-letter list) to name `L` for the docked library panel, saying it is this project's
  binding and that Ctrl+L remains the Play URL toggle.
- `src/ui/shortcuts/tests.rs`: add `message_for_maps_l_to_the_library_panel` — plain and
  Shift-held `l`/`L` map to `Message::ToggleLibraryPanel`, Ctrl+L still maps
  `Message::TogglePlayUrl`, and Alt+L, Logo+L, Ctrl+Shift+L, Ctrl+Alt+L, and Ctrl+Logo+L stay
  unbound. Add `a_saved_library_panel_chord_replaces_l` — `keymap.set("library-panel",
  "ctrl+shift+u")` succeeds and that chord maps the toggle while plain and Shift-held L stop
  answering, and an empty value unbinds it. In the existing `message_for_maps_ctrl_l_to_play_url`,
  drop `Modifiers::NONE` and `Modifiers::SHIFT` from its unbound loop (plain and Shift-held L now
  map the library panel) while keeping its chord-modifier entries.
- `src/ui/tests/shortcuts_tests.rs`: add `l_toggles_the_library_panel_from_the_keyboard`, modeled
  on `e_toggles_the_equalizer_panel_from_the_keyboard`: with no overrides, map plain `L` then
  Shift-held `L` through `shortcuts::message_for`, dispatch each through `update` with
  `assert_message_schedules_no_work`, and see `library_panel_visible` flip off and back on. Add
  `l_in_shade_mode_leaves_the_library_panel_alone`, modeled on
  `e_in_shade_mode_leaves_the_equalizer_panel_alone`: on a shaded player the mapped message
  schedules no work and leaves `library_panel_visible` unchanged.
- `docs/usage.md`: in the keyboard paragraph, after the `E`/Alt+E/Alt+G sentence, say `L` (or
  Shift+L) shows and hides the docked library panel exactly like the OPTIONS menu's `Library:
  Shown/Hidden` row, changing no playback, browse, search, or selection state, and does nothing
  while the window is shaded. Add `library-panel` to the `key-<action>=` action-name list after
  `equalizer-panel`.
- `docs/invariants.md`: add `library-panel` to `## Configurable keymap`'s action-name list after
  `equalizer-panel` and the two new shortcut tests to its `Pinned by`. In `## UI layout`'s
  docked-library bullet, record that plain or Shift-held `L` dispatches the same
  `Message::ToggleLibraryPanel`, that Ctrl, Alt, and Logo chords with L stay unbound (Ctrl+L
  remains the Play URL toggle), and that shade mode leaves the flag alone; add the two new UI test
  names to that section's `Pinned by` and note the binding in its `History`.

**Files touched.** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`,
`src/ui/shortcuts/tests.rs`, `src/ui/tests/shortcuts_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance criteria.**

- With no keymap overrides, pressing `L` or Shift+L on an unshaded window hides the `NOSTALGIA
  LIBRARY` band, browse controls, search box, list, and footer, and a second press restores them,
  exactly as clicking the OPTIONS `Library: Shown/Hidden` row does; playback, equalizer state, the
  showing list, a search, and the selection are unchanged and no follow-up work is scheduled.
- On a shaded window, `L` and Shift+L leave `library_panel_visible` and the drawn window unchanged.
- Ctrl+L still opens and closes the Play URL panel, not the library panel; Alt+L, Logo+L,
  Ctrl+Shift+L, Ctrl+Alt+L, and Ctrl+Logo+L do nothing.
- With `key-library-panel=ctrl+shift+u` saved, Ctrl+Shift+U hides and restores the library panel,
  plain L and Shift+L no longer do, and the next settings save writes
  `key-library-panel=ctrl+shift+u`; with `key-library-panel=` saved, L and Shift+L do nothing and
  the settings line reads `key-library-panel=`.
- `docs/usage.md` lists `L`/Shift+L beside the other panel keys and `library-panel` among the
  rebindable action names; `docs/invariants.md`'s two sections name the new tests.
- `make check` passes.

## Done

### Share one song-grouping module between the Genres and Years lists (planned 2026-10-29 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/genres.rs` (`Genre`, `group_by_genre`) and `src/ui/years.rs` (`Year`,
`group_by_year`) are near-line-for-line copies: the same `{ name, songs }` row struct, the same
find-or-push grouping loop, the same trailing `Unknown` group and the same `song_count_label`.
Extract the shared part into one module, so a further grouped list (Composers, say) becomes a
key function instead of a third copy. This is a refactor: nothing the player shows changes.

**Approach.**
- New `src/ui/song_groups.rs` (declare `mod song_groups;` in `src/ui/mod.rs`), holding:
  - `pub(in crate::ui) struct SongGroup { pub(in crate::ui) name: String, pub(in crate::ui) songs: Vec<Song> }`
    with the derives `Genre` has today (`Debug, Clone, PartialEq`).
  - `pub(in crate::ui) fn group_songs<K: Ord>(songs: Vec<Song>, key: impl Fn(&Song) -> Option<(K, String)>) -> Vec<SongGroup>`:
    `key` returns `None` for a song with no value (it goes in the `Unknown` group) or
    `Some((sort_key, display_name))`. Songs with equal sort keys share a group named after the
    first display name seen; groups are ordered by sort key, songs keep input order inside a
    group, and an `Unknown` group (the `"Unknown"` constant moves here) is appended last only
    when non-empty. Same algorithm as today's two loops.
  - `songs_label` (moved from `genres.rs`) and `song_count_label(group: &SongGroup)`.
- `src/ui/genres.rs`: `pub(in crate::ui) type Genre = SongGroup;`, and `group_by_genre` becomes
  `group_songs(songs, |song| …)` returning `Some((trimmed.to_lowercase(), trimmed.to_string()))`
  for a non-blank trimmed genre, else `None`. Re-export `song_count_label` (`pub(in crate::ui) use`)
  or update its one caller in `src/ui/handlers/browse/fetch.rs` `genres_loaded` to import it from
  `song_groups`. Its existing tests stay and must pass unchanged.
- `src/ui/years.rs`: `pub(in crate::ui) type Year = SongGroup;`, and `group_by_year` becomes
  `group_songs(songs, |song| song.year.map(|year| (year, year.to_string())))`. Drop its
  `song_count_label` and its `use super::genres::songs_label`; point `years_loaded` in
  `fetch.rs` at `song_groups::song_count_label`. Its existing tests stay and must pass unchanged.
- Callers that name `Genre`/`Year` (`src/ui/player.rs`, `src/ui/message.rs`,
  `src/ui/views/browse.rs`, `src/ui/tests/mod.rs`, `src/ui/tests/sort_tests.rs` struct literals)
  keep compiling through the aliases; no edit is needed there beyond what the compiler demands.
- No `docs/usage.md` change (nothing visible changes). No `docs/invariants.md` change: its
  browse sections name behaviors and test names, none of which move.

**Tests.** In `src/ui/song_groups.rs`'s own `#[cfg(test)]` module, with a key over `Song::id`
or `Song::genre` built from `crate::test_support::sample_song`:
- groups are ordered by sort key, not by display name or first appearance;
- two songs with equal keys but different display names share one group named after the first;
- `None`-keyed songs form a last `Unknown` group, and no `Unknown` group appears when every song
  has a key;
- `song_count_label` reads `1 song` / `2 songs`.
Move `genres.rs`'s `count_label_pluralizes` test here, or keep it there if
`song_count_label` stays re-exported from `genres`.

**Acceptance criteria.**
- `genres.rs` and `years.rs` each contain only their alias, their key function wrapper and their
  existing behavior tests; neither has its own grouping loop or `Unknown` constant.
- The pre-existing tests in `genres.rs`, `years.rs`, `src/ui/tests/flat_lists_tests.rs`,
  `src/ui/tests/years_tests.rs` and `src/ui/tests/sort_tests.rs` pass without edits to their
  assertions; the new `song_groups` tests pass; `make check` passes.
- Independent of "Reopen the library at the Years list across launches (part 2/2)": that plan
  touches settings, `library_view` and `restore_view`, not the grouping modules.
