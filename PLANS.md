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

### Give the BOOKMARKS panel the OPTIONS menu's keyboard row navigation: while the panel is open, Up/Down moves the row highlight over the saved stream URLs, Enter plays the highlighted URL exactly as its row's play button does, and Delete removes the highlighted bookmark exactly as its Delete button does (planned 2026-12-18 by the plan role)

**Goal.** The transient row lists are now keyboard-driven one by one: the OPTIONS menu
(`## Options panel`), the Sort panel, and the BROWSE context menu got Up/Down/Enter row
navigation, and the ADD TO LIST pick list has its own planned entry. The BOOKMARKS panel
(the OPTIONS menu's `Bookmarks...` row, Ctrl+D, or the `--bookmarks` remote) is still
mouse-only: each saved URL draws a play button and a `Delete` button, the list has no
selection state, no key mapper, and no highlight, so a keyboard-only user cannot reach any
row. The panel is the last row list in the panel group whose rows are single-purpose
controls, so it takes the same navigation with one addition: `Delete` removes the
highlighted bookmark through the row's own `Delete` button route, making the panel fully
keyboard-operable.

**Approach.** Mirror the Sort panel / BROWSE context menu navigation exactly, with a
`Delete` capture on top:

1. `src/ui/player.rs`: add `bookmarks_selected: usize` beside `options_selected` and
   `sort_menu_selected`, defaulting to 0.
2. `src/ui/message.rs`: add `BookmarksSelectionUp`, `BookmarksSelectionDown`,
   `BookmarksSelectionActivate`, and `BookmarksSelectionDelete` beside the
   `SortMenuSelection*` variants.
3. `src/ui/shortcuts.rs`: add `message_for_bookmarks_with` (and the `#[cfg(test)]`
   `message_for_bookmarks` shorthand) beside `message_for_sort_menu_with`: a plain Up,
   Down, Enter, or Delete press with Control, Alt, and Logo released maps to the panel's
   four selection messages; every other event falls through to `message_for_with`, so
   Escape keeps closing the panel through the dedicated `escape_key_message` listener and
   the remaining keys keep their bindings. The mapper is self-contained — it does not
   extend or reuse `row_navigation_with`, which captures only Up/Down/Enter — so it needs
   no shared-helper change.
4. `src/ui/subscriptions/mod.rs`: extend `KeyMode` with `Bookmarks`; add a
   `bookmarks_open: bool` parameter to `subscriptions()` (the one-flag-per-panel shape)
   and append the branch after `browse_context_open` (the flags are mutually exclusive:
   `toggle_bookmarks` runs `close_transient_panels`, which clears every panel flag, and
   every other panel toggle clears `bookmarks_open` through the same closer). The
   captured-event allowance in `route_key` must admit the four new selection messages
   under `KeyMode::Bookmarks` the same way it admits the Options/SortMenu/ContextMenu
   ones, so the capture works while focus can remain in a covered search box. `Delete`
   capture matters here: in `KeyMode::Normal` the plain Delete key removes the showing
   songs list's selected row, and while the panel is open it must act on the highlighted
   bookmark instead.
5. `src/ui/mod.rs`: the `.subscription` closure passes `player.bookmarks_open`; `update`
   dispatches the four new messages to `handlers::bookmarks`.
6. Handlers beside `toggle_bookmarks` in `src/ui/handlers/bookmarks.rs` (not
   `handlers/window/panels.rs` — the panel's own handler module): movement clamps at the
   first and last row and does nothing while the panel is closed or the list is empty;
   `toggle_bookmarks` resets `bookmarks_selected` to 0 where it sets `bookmarks_open`
   true — the sole open path, since the OPTIONS row, the `bookmarks` keymap action, and
   the `--bookmarks` remote (`Command::Bookmarks` → `Message::ToggleBookmarks` in
   `src/ipc/protocol/dispatch.rs`) all arrive as `ToggleBookmarks`. Activate re-dispatches
   through `crate::ui::update` exactly as `options_activate` does: the URL at the index
   publishes `Message::PlayUrlRemote(url)`, the row's own mouse message, so the keyboard
   route is exactly the click route; an index past the drawn rows (a stale one a
   shrunken list left behind) runs nothing. Delete re-dispatches
   `Message::DeleteBookmark(url)` for the highlighted URL through the same route, then
   clamps `bookmarks_selected` to the list's new last index, so the highlight lands on
   the row that shifted into the deleted row's place — standard list-delete behavior —
   and on the new last row when the deleted row was last.
7. Views: `view_bookmarks_overlay` in `src/ui/views/bookmarks.rs` takes a `selected: usize`
   parameter; each saved URL's play button draws with
   `views::options::options_row_style(index == selected, status)` — the OPTIONS menu's row
   highlight, already reused by `views/sort_menu.rs` — while the `Delete` button, the
   `No bookmarks` note, `Clear all`, `Close`, and the modal backdrop stay exactly as they
   are. `src/ui/screen/overlay.rs`'s bookmarks branch passes
   `player.bookmarks_selected`. No scroll reveal: the panel's `Scrollable` rows have no
   fixed height constant for `reveal_row`'s geometry, and no sibling panel navigation
   reveals; the wheel keeps scrolling the list.
8. Docs: `docs/usage.md`'s Bookmarks panel paragraph and the keyboard bindings section
   state the Up/Down/Enter/Delete route while the panel is open and that with the panel
   closed Delete keeps removing the showing list's selected row; `docs/invariants.md`
   records the guarantee in `## Stream bookmarks` beside the `## Options panel` row
   navigation pin, with the new tests listed under Pinned-by.

**Files touched.** `src/ui/player.rs`, `src/ui/message.rs`, `src/ui/shortcuts.rs`,
`src/ui/subscriptions/mod.rs`, `src/ui/mod.rs`, `src/ui/handlers/bookmarks.rs`,
`src/ui/views/bookmarks.rs`, `src/ui/screen/overlay.rs`, `docs/usage.md`,
`docs/invariants.md`, `src/ui/tests/bookmarks_tests.rs` (updated for the view's new
parameter), a new `src/ui/tests/bookmarks_navigation_tests.rs` beside it (the
`sort_menu_navigation_tests.rs` shape), `src/ui/tests/subscriptions_tests.rs` (the new
`KeyMode` branch and captured-event allowance, beside the `SortMenuSelectionUp` pins),
and the mapper tests in `src/ui/tests/shortcuts_tests.rs` beside the Sort menu mapper's.

**Acceptance criteria.**

1. With the BOOKMARKS panel open over a non-empty saved list, Up and Down move the row
   highlight across the saved URL rows' play buttons, clamping at the first and last row;
   the highlighted row draws with the OPTIONS menu's row highlight; reopening the panel
   starts the highlight at the first row.
2. Enter on a highlighted row plays that URL exactly as clicking the row's play button
   does — the same Play URL route, the same Now Playing bar and marquee behavior — leaving
   the panel open, the selection and every other bookmark untouched.
3. Delete removes the highlighted bookmark exactly as its `Delete` button does: the row
   disappears, the shortened list persists through the shared save point, the panel stays
   open, and the highlight then names the row that shifted into the deleted row's place
   (or the new last row when the deleted row was last). Deleting down to the last entry
   leaves the panel open on that entry; deleting the final entry leaves the panel open on
   `No bookmarks` with Up/Down/Enter/Delete inert.
4. A highlight index left stale by a list that shrank while the panel was open — a remote
   `--delete-bookmark` or `--clear-bookmarks`, or the panel's own `Clear all` — highlights
   no row and runs nothing on Enter or Delete; Up and Down clamp back into the drawn rows.
5. While the panel is open, every key besides Up/Down/Enter/Delete routes exactly as it
   does while another transient panel is open today, and Escape still closes the panel
   without running a row; with the panel closed, plain Up/Down still nudge the volume and
   plain Delete still removes the showing songs list's selected row (regression pins).
6. The panel stays mouse-complete: clicking a row's play or `Delete` button, `Clear all`,
   `Close`, and the backdrop behave exactly as before, and playback, the Play URL panel,
   and every other panel are untouched by the navigation.
7. `docs/usage.md` and `docs/invariants.md` name the navigation; `make check` passes.

**Dedupe and scope.** Checked `## Planned` (the CLI export/import entry touches
`src/cli/`, `src/ipc/protocol/`, the save_list export/import handlers, and new dispatch
arms — no selection state, no KeyMode, no bookmarks code; the pending ADD TO LIST
navigation entry gives its own panel its own KeyMode, mapper, and messages — this entry
shares none of its files' changed regions: a self-contained mapper instead of a
`row_navigation_with` change, handlers in `handlers/bookmarks.rs` instead of
`handlers/window/panels.rs`), `PLANS-DONE.md` (grep: the navigation entries covered the
OPTIONS menu, the Sort panel, and the BROWSE context menu; no entry adds row navigation
or a `Delete` capture for the BOOKMARKS panel), and `docs/usage.md` (documents the
panel's buttons and Ctrl+D only). Out of scope: scroll reveal in the panel's scrollable,
type-ahead or multi-delete, any change to the rows' buttons, the Play URL route, or the
panel's open state and persistence, and new chords.

**Size.** Roughly 250-350 lines including tests: one state field, four messages, one
self-contained mapper, four small handlers, one `KeyMode` branch and allowance entry, one
view signature plus highlight style, two documentation surfaces, and about eight to ten
pinned tests. Every anchor is named above and the pattern is the Sort panel's own, so no
design question is left open for the implementer.

### Make `--clear-cache` empty the saved cover-art cache too: the remote drops `artwork-cache.bin` and the in-memory cover cache beside the offline browse cache, so the one command clears every persistent cache the player keeps, while sign-out keeps its current behavior (planned 2026-12-18 by the plan role)

**Goal.** `--clear-cache` empties only the offline browse cache today: the cover-art disk
cache (`artwork-cache.bin`, up to 32 covers, beside the settings file) and the in-memory
`artwork::ArtworkCache` survive it, and no other user-facing action clears the cover caches —
sign-out empties the browse rows only, and the disk tier otherwise self-clears only through
its 32-entry eviction. A user who wants a clean slate — disk space, stale or unwanted covers,
the same privacy habit `--clear-cache` serves for browse rows — gets half the job done. This
entry makes the one existing remote clear every persistent cache the player keeps.

**Approach.** Three small pieces, all behind the existing command — no new flag, no new wire
command, no new message:

1. `ArtworkDisk::clear` in `src/artwork/disk.rs`: under the store's existing lock, remove
   `CACHE_FILE_NAME` from the settings directory when the store can act — `self.path` resolved
   and `State::invalid` false, gated by the same `read_location_is_safe(path)` guard `get`
   uses, so a symlinked or unsafe location is never touched. The store reads the file fresh on
   every `get` (it holds no in-memory disk entries), so removing the file makes every read
   answer `None`; the next successful `store` repopulates it exactly like the existing
   malformed-file path ("reads as empty, and the next store repopulates it"). A missing file
   counts as success; any other delete failure prints one stderr line naming the path and the
   cause and leaves the caller unaffected, mirroring `store`'s write-failure report. With no
   settings path, or an invalid store, clear is a silent no-op.
2. `ArtworkCache::clear` in `src/artwork.rs`: empty the `entries` map and the `pending`
   in-flight set under the cache's existing locks, beside the existing `get`/`contains`/
   `begin`/`release`/`record` accessors.
3. `handlers::browse::clear_cache::clear_cache` in
   `src/ui/handlers/browse/clear_cache.rs` calls both after `player.browse_cache.clear()`,
   and its doc comment names both tiers. To keep the whole operation testable without the
   process-wide `artwork::disk::global()` store (a `OnceLock` whose first wiring wins — a test
   cannot point it at a temp directory reliably), the body moves into a
   `clear_cache_with(player, disk)` seam in the same file that takes the `&ArtworkDisk` to
   clear; `clear_cache` passes `artwork::disk::global()`. The browse-cache clear, the
   `Message::ClearCache` route, and the `--clear-cache` parse/wire arms are untouched.

Semantics to pin, so no gating machinery gets built: clear is instantaneous, and a cover fetch
already running when the clear lands may still store its cover afterward — a stored cover is
always the cover of its own URL, so unlike browse rows there is no stale state to bind a reply
to, and a later `--clear-cache` removes it again. A cover already drawn in an open File info
panel stays drawn until the panel reopens; the reopen re-fetches. Sign-out behavior is
unchanged on purpose: covers are public album art keyed by URL, not account-bound data like
browse rows or listening history, so the sign-out privacy design stays as it is.

**Files touched.** `src/artwork.rs` (the `ArtworkCache::clear` accessor and its test),
`src/artwork/disk.rs` (`ArtworkDisk::clear` and its tests beside the existing store/get pins),
`src/ui/handlers/browse/clear_cache.rs` (the seam and the handler body),
`src/ui/tests/browse_cache_tests.rs` (the new handler test beside
`remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing`),
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

1. Given a running player with a resolved settings path whose disk cache holds at least one
   cover (`artwork-cache.bin` exists beside the settings file), `nostalgia --clear-cache`
   exits 0 and the file no longer exists in that directory afterward.
2. After such a clear, the player's in-memory cover cache answers `None` for a URL it had
   held, and the next File info open for that track runs the fetch again — a fake-fetch counter
   shows a new download — then draws the cover; a cover already drawn in an open panel stays
   until the panel reopens.
3. The browse-cache behavior is unchanged: the existing
   `remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing` and
   `remote_clear_cache_without_a_settings_path_changes_nothing` tests pass unmodified, and
   with no settings path the command still exits 0 with the artwork clear a silent no-op — no
   panic, no file created.
4. A cover fetch already running when the clear lands may store its cover afterward (the file
   reappears holding that one cover), and a later `--clear-cache` removes it again; the
   usage docs state this instantaneous-clear semantics.
5. Sign-out — the remote `--sign-out` and the Preferences `Sign out` row — leaves the artwork
   caches untouched, exactly as today, and its docs are unchanged.
6. The store's 32-entry cap, oldest-first eviction, atomic writes, and directory-safety rules
   are unchanged (their existing tests pass unmodified).
7. `docs/usage.md` names the extended clear in the offline browse cache section's
   `--clear-cache` paragraph, the command-line section's `clear-cache` description, and the
   File info paragraph's `artwork-cache.bin` sentence; `docs/invariants.md` records the clear
   guarantee in `## Artwork disk cache` (with the new tests under Pinned-by and the
   `ArtworkDisk::clear`/`ArtworkCache::clear`/handler under Enforced-by) and names both tiers
   in `## Offline browse cache`'s clear sentence; the handler's doc comment matches; `make
   check` passes.

**Dedupe and scope.** Checked `## Planned` (both in-flight entries are panel keyboard row
navigation over `src/ui/views/add_to_list.rs`, `src/ui/views/bookmarks.rs`, the KeyMode
machinery, and their handlers — no cache or artwork code), `PLANS-DONE.md` (grep: the
`--clear-cache` entry added the browse-cache-only remote, and the artwork disk cache entry
added persistence, the caps, eviction, and the directory-safety rules — neither adds a clear
path for the cover caches), `BUGS.md` (no cache-clearing entry), and `docs/usage.md` (today
`--clear-cache` is documented as emptying the offline browse cache only). Out of scope: a new
flag or wire command, sign-out clearing covers, any change to the caps, eviction, the fetch
path, or the `configure`/`global` wiring, and an in-app Clear-cache row or button.

**Size.** Roughly 150-250 lines including tests: two `clear` methods, one handler extension
through a testable seam, two documentation surfaces, and four to five pinned tests. Every
anchor is named above and the clear semantics are fixed, so no design question is left open
for the implementer.

## Done
