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

Four sub-plans, split 2026-10-30 from the single pixel-font plan after the feature
role's **too large for one run** note (16 view modules plus 17 test modules landing
together was one run's worth of re-derived assertions too many). They cross-reference;
parts 2–4 each scope whole controls — a control's face, size and glyphs never land in
different parts, so nothing is left half-converted between merges.

### Stream bookmarks, part 2/2: Open and manage stream bookmarks from a Bookmarks panel (planned 2026-12-11 by the plan role)

**Goal.** The settings file can hold stream bookmarks; give them a surface. An OPTIONS menu row
opens a transient `BOOKMARKS` panel listing every saved stream, playing one through the existing
Play URL path, and removing one. Nothing else in the library, playback, or other panels changes.

**Approach.**

- Panel. New `src/ui/views/bookmarks.rs`: a pure `bookmark_label(url: &str) -> String` (drop a
  leading `https://`, then keep at most 28 characters, appending `…` when cut) and
  `view_bookmarks_overlay(base, bookmarks: &[String], ...)` built on `modal::modal_overlay` and
  `panel_column("BOOKMARKS")`. Draw one `Scrollable` (the Jump to File panel's pattern) holding,
  per URL, a `Row` of a chrome play button labelled `bookmark_label(url)` that publishes
  `Message::PlayUrlRemote(url.clone())` and a `Delete` button publishing
  `Message::DeleteBookmark(url.clone())`; draw `No bookmarks` when the list is empty; finish with a
  `Close` button publishing `Message::ToggleBookmarks`. Style the play button like the pick-list /
  chrome rows, and use an owned-label button helper (the existing `labeled_button` takes
  `&'static str`).
- Player/messages. `src/ui/player.rs`: add `bookmarks_open: bool` (closed at launch, not
  persisted); add it to `close_transient_panels`, `transient_panel_open`, and the “at most one of”
  field docs that enumerate the transient panels. `src/ui/message.rs`: add `ToggleBookmarks` and
  `DeleteBookmark(String)`. Route both in `src/ui/mod.rs`.
- Handlers. New `src/ui/handlers/bookmarks.rs` (registered in `handlers/mod.rs`):
  `toggle_bookmarks` closes every other transient panel, flips the flag, and restores a shaded
  window first; `delete_bookmark` removes the exact matching URL from `player.bookmarks`, leaves
  the panel open, and touches nothing else (the normal persist sweep writes the shortened file).
- Overlay/Options. `src/ui/screen/overlay.rs`: draw the panel in the existing precedence chain
  (after Play URL, before Sort) and update the precedence comment. `src/ui/message/options.rs`:
  add `OptionsRow::Bookmarks` between `PlayUrl` and `Preferences`, label `Bookmarks...`, message
  `Message::ToggleBookmarks`; update `options_row_label`, `ALL`, and the draw-order message test
  in `src/ui/message/options/tests.rs`.
- Tests. `src/ui/tests/bookmarks_tests.rs`:
  `bookmark_label_strips_the_scheme_and_clips_long_urls` (short, exactly 28, longer with `…`),
  `opening_bookmarks_closes_other_panels_and_restores_a_shaded_window`,
  `the_bookmarks_panel_lists_every_saved_url_and_an_empty_note`,
  `deleting_a_bookmark_removes_only_that_url_and_persists`,
  `playing_a_bookmark_row_publishes_play_url_remote` (view test),
  `options_row_for_bookmarks_maps_to_toggle_bookmarks`, and
  `bookmarks_is_closed_on_a_fresh_player`.
- Docs. `docs/usage.md`: add `Bookmarks...` to the OPTIONS row list (between `Play URL...` and
  `Preferences...`) and a paragraph for the panel — labels, play-through-Play-URL (a success closes
  it, a refusal leaves the Play URL panel open with its report), per-row delete, empty state,
  Close/backdrop/Escape, and that it is not persisted. `docs/invariants.md`: new
  `## Stream bookmarks` (panel guarantee + enforced/pinned), and update `## Options panel`, the
  precedence paragraph in `## Transient panel dismissal` (the flag count and panel list), and the
  panel lists in `## Play URL panel` where they enumerate the transient panels.

**Files touched.** `src/ui/views/bookmarks.rs` (new), `src/ui/views/mod.rs`, `src/ui/handlers/bookmarks.rs`
(new), `src/ui/handlers/mod.rs`, `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/screen/overlay.rs`, `src/ui/message/options.rs`, `src/ui/message/options/tests.rs`,
`src/ui/tests/mod.rs`, `src/ui/tests/bookmarks_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- The OPTIONS menu shows `Bookmarks...` directly after `Play URL...`; choosing it closes any other
  transient panel, restores a shaded window, and draws a `BOOKMARKS` panel listing every saved URL
  by `bookmark_label`, or `No bookmarks` when the settings file held none.
- Pressing a bookmark's play row takes the Play URL route: a successful play closes the panel and
  records the URL as the last-URL seed; a refused URL closes the Bookmarks panel and leaves the
  Play URL panel open with the same inline report a typed URL gets.
- A row's `Delete` removes only that URL, keeps the panel open with the other rows in order, and
  the next settings save no longer carries its `bookmark=` line; a relaunch does not reopen the
  panel.
- `Close`, the backdrop, Escape, and any other transient panel close it; with the panel closed no
  other control changes behavior, and the `## Stream bookmarks` invariant names tests that exist.
  `docs/usage.md` describes the panel and `make check` passes.

## Done
