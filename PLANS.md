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

### Open the browse row context menu from the keyboard with Shift+F10 (planned 2026-12-11 by the plan role)

**Goal.** Every browse row's context menu opens only from a mouse right press, so a keyboard-only
user cannot reach any menu action — `Open`, `File info`, `Remove`, `Clear`, `Save list`,
`Add to list`, `Rename list`, `Delete list`, `Sort`, or `Reload`. Add Windows' context-menu chord,
`Shift+F10`, as the keyboard route: it opens the same `BROWSE` menu for the row the showing list
already has selected, on every browse level, exactly as a right press on that row would. With no
selected row it does nothing; while another transient panel is open it closes that panel first, and
while the window is shaded it restores the window so the menu is visible. The chord is a normal
configurable action, so a `key-open-browse-context=` row in the settings file can move or unbind it.

**Approach.**

- `src/settings/keymap.rs`: add an `ActionDef` named `open-browse-context` beside `open-selected`,
  with `defaults: &[shifted(named("f10"))]`. Joining `ACTIONS` gives it the standard override,
  move, and unbind behavior and the keysym parser already knows `shift+f10`.
- `src/ui/shortcuts.rs`: add `"open-browse-context" => Some(Message::OpenBrowseContext)` to
  `action_message`, beside the `open-selected` arm. The binding then reaches the message through
  the existing default-chord table; no arm in `shortcut` or a physical-key helper is needed.
- `src/ui/message.rs`: add `Message::OpenBrowseContext`, documented as the keyboard route to the
  row context menu: it carries no epoch or index because it acts on the showing list's current
  selection, and it selects, fetches, and plays nothing.
- `src/ui/handlers/browse/context.rs`: add
  `pub(in crate::ui) fn open_browse_context(player: &mut WinampPlayer) -> Task<Message>`. Resolve
  `showing_list(player).selected()` and that list's `epoch()`; with no selection return
  `Task::none()`. Otherwise hand the pair to the existing `browse_row_context`, so the keyboard and
  right-press paths share the epoch guard, the selection set, `close_transient_panels`, and the
  `browse_context_open` flag, and wrap its task in `restore_window_before` so a shaded window is
  restored before the menu draws.
- `src/ui/mod.rs`: route `Message::OpenBrowseContext` to
  `handlers::browse::context::open_browse_context(player)` beside the `BrowseRowContext` arm.
- Tests. `src/ui/tests/shortcuts_tests.rs`: a `Shift+F10` key event maps to
  `Message::OpenBrowseContext`; the same event with `Ctrl`, `Alt`, or `Logo` held maps to nothing,
  and plain `F10` maps to nothing. `src/ui/tests/browse_context_tests.rs`: with a row selected by
  `Message::SelectRow`, `Message::OpenBrowseContext` opens the menu, keeps that selection, and
  changes no view or fetch; after `Message::MoveBrowseSelectionDown` it opens the menu for the
  newly selected row; with nothing selected it schedules no task and opens nothing; with another
  panel open it closes that panel and opens the menu; and using the `player_with_window_id` fixture
  plus `shade_with_known_size`, it restores a shaded window before opening. Reuse the existing
  `test_player`, `songs_view`, and `assert_no_task` helpers.
- `docs/usage.md`: in the browse context-menu paragraph, say `Shift+F10` opens the same menu for the
  selected row, does nothing without a selection, closes any other panel, and restores a shaded
  window; in the keyboard paragraph beside `Ctrl+Up`/`Ctrl+Down`, name the chord and its no-selection
  rule; add `open-browse-context` to the settings-file action list.
- `docs/invariants.md` `## Browse row context menu`: add the keyboard route to the guarantee (reads
  the showing list's selection and epoch, reuses `browse_row_context`, no-op without a selection,
  restores shade), add `open_browse_context` to `**Enforced by.**`, and add the new test names to
  `**Pinned by.**`.
- No `README.md` change: the README does not enumerate keyboard chords; `docs/usage.md` is its
  reference. The menu's rows, labels, and chrome do not change, so no screenshot comparison is
  needed beyond the existing overlay.

**Files touched.** `src/settings/keymap.rs`, `src/ui/shortcuts.rs`, `src/ui/message.rs`,
`src/ui/handlers/browse/context.rs`, `src/ui/mod.rs`, `src/ui/tests/shortcuts_tests.rs`,
`src/ui/tests/browse_context_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With the second row of a loaded `Songs` list selected, pressing `Shift+F10` opens the `BROWSE`
  menu, leaves that row selected, and lists the same rows a right press on that row lists; the
  view, loading state, and playback are unchanged.
- After `Ctrl+Down` moves the selection to the next row, `Shift+F10` opens the menu for that newly
  selected row, so an action such as `File info` names that row's song.
- With no selected row — a freshly loaded list or an empty, loading, or failed list — `Shift+F10`
  opens no menu and schedules no task.
- While another transient panel is open, `Shift+F10` closes it and opens the context menu; while
  the window is shaded, `Shift+F10` restores the window before the menu draws.
- `Shift+F10` maps to `Message::OpenBrowseContext`; plain `F10`, `Ctrl+F10`, `Alt+F10`, and
  `Logo+F10` map to no message. The action appears in the settings-file action list as
  `open-browse-context`, and a `key-open-browse-context=` override moves or unbinds it through the
  existing keymap path.
- `make check` passes, and `docs/usage.md` plus `docs/invariants.md` describe the keyboard route.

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
