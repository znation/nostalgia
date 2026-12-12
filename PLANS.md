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

_None yet._

### Rewrite a mirrored saved list's stored order when one of its songs is moved (planned 2026-12-11 by the plan role)

**Goal.** Alt+Up, Alt+Down, Alt+Shift+Up, and Alt+Shift+Down (and their context-menu rows and
remote commands) reorder a saved list's songs on screen only: reopening the list or relaunching
restores the stored order, and a signed-in list's Apple Music copy keeps the old order. After this
change, a move in a saved list's songs opened from its Playlists row rewrites that list's stored
ids to the shown order, so the new order survives a reopen and the next launch, and a signed-in
list with a recorded Apple Music id also replaces its remote copy with the new order using the
existing create-then-delete resync, under the same stale-reply guard. A move stays one-shot when
the saved list is not in stored order on screen (a sorted, reversed, or shuffled view), when a
search over the saved list is active, when the stored ids do not all resolve into rows, and on
every other list. No new message, chord, setting, or persisted field is added.

**Approach.** The mirrored-removal work, ahead of this in the queue, adds the resync helper
`resync_after_saved_list_removal`; this plan renames it generically and reuses it for a reorder.

- `src/ui/handlers/save_list/manage.rs` (or `src/ui/handlers/save_list.rs` until the pending split
  lands): rename `resync_after_saved_list_removal` to `resync_saved_list_copy`,
  `saved_list_removal_synced` to `saved_list_copy_resynced`, and
  `removal_sync_failure_report` to `saved_list_copy_failure_report`; its report reads `updating
  the Apple Music copy of saved playlist {name:?} after a change failed: {err}`. Update the
  removal call site in `src/ui/handlers/browse/ordering.rs`, `Message::SavedListRemovalSynced` to
  `SavedListCopyResynced` in `src/ui/message.rs` and its route in `src/ui/mod.rs`, and the removal
  tests that name them. The helper's stale guard is unchanged: a reply applies only while the
  list still holds the `ids` it created and `saved_playlist_remotes` still names `old_id`.
- The same module gains `pub(in crate::ui) fn showing_saved_list_in_stored_order(player:
  &WinampPlayer) -> Option<String>`: `None` unless `CurrentView::Songs`, no search is active, and
  `SongsOrigin::UserPlaylist(name)` names a saved list whose `song_ids` equal the showing
  `songs.items` ids one-for-one in order; otherwise `Some(stored_name)`, found through the
  existing case-insensitive `saved_playlist_index`. Add `pub(in crate::ui) fn
  reorder_showing_saved_list(player: &mut WinampPlayer, name: &str) -> bool`: find the list by
  name, replace its `song_ids` with the showing rows' ids in showing order, and return true; a
  missing list returns false. Row counts do not change, so no Playlists row edit is needed; the
  shared persist sweep writes the new `user_playlist=` line.
- `src/ui/handlers/browse/ordering.rs`: in `move_selected_row` and
  `move_selected_row_to_edge`, capture `showing_saved_list_in_stored_order(player)` before the
  move, then after a move that changed the selection call `reorder_showing_saved_list` with that
  name and batch
  `resync_saved_list_copy(player, &name)` with the reveal task; when the pre-move check answered
  `None`, or the move was a no-op, return the reveal or `Task::none()` exactly as today. Because
  all four chords, the four context-menu rows, and the four `move-row-*` remote commands publish
  `Message::MoveSelectedRow*`, they all take this path; a second move before a resync reply
  lands rewrites the ids again, and the stale guard deletes only the superseded copy.
- Tests in `src/ui/tests/save_list_tests.rs`, reusing `signed_in_player_showing_a_saved_lists_songs`:
  `moving_a_saved_lists_song_rewrites_its_stored_order` (signed out; move the last of `song-0`,
  `song-1`, `song-2` up, assert `user_playlist` ids become `song-0, song-2, song-1`, the row stays
  selected, and no request is issued), `moving_a_mirrored_saved_lists_song_replaces_its_apple_music_copy`
  (signed in with `p.0`, drive the task to `SavedListCopyResynced` with new id `p.9`, assert one
  POST names the new order, then one DELETE of `p.0`),
  `an_edge_move_of_a_saved_lists_song_rewrites_the_stored_order`,
  `a_move_in_a_sorted_or_reversed_saved_list_stays_one_shot` (sort or reverse the showing songs
  first; assert stored ids and recorded id unchanged and no request),
  `a_move_in_a_search_over_a_saved_list_stays_one_shot`,
  `a_saved_list_with_an_unresolved_id_keeps_a_move_one_shot` (store one id beyond the resolved
  rows), and `a_failed_reorder_resync_keeps_the_old_remote_id` (failed create leaves the new
  local order and `p.0` recorded, schedules no DELETE). Rename the removal tests' message and
  report references to the generic names and pin the new report wording.
- Docs. `docs/usage.md`'s row-move paragraph gains: on a saved list's songs opened from its
  Playlists row with no search active, a move also rewrites that list's stored order, so reopening
  it and the next launch keep the move, and a signed-in list with a recorded Apple Music copy is
  replaced with the new order (create the replacement, then remove the old copy); a sorted,
  reversed, shuffled, or searched view and a list with an unresolved id stay one-shot.
  `docs/invariants.md` `## Browse row order` records the stored-order gate, the two new helpers,
  and the resync route; `## Saved playlists` gains the reorder bullet and names the renamed
  resync helper, message, report, and new tests under **Enforced by**/**Pinned by**.

**Files touched.** `src/ui/handlers/browse/ordering.rs`, `src/ui/handlers/save_list/manage.rs`
(or `src/ui/handlers/save_list.rs`), `src/ui/message.rs`, `src/ui/mod.rs`,
`src/ui/tests/save_list_tests.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a signed-out player showing the saved list `Mix` (`song-0, song-1, song-2`) from its
  Playlists row and `song-2` selected, Alt+Up shows `song-0, song-2, song-1` with `song-2` still
  selected and revealed, and the next settings save carries
  `user_playlist=Mix:song-0,song-2,song-1`; reopening `Mix` and relaunching both show that order.
  An edge move rewrites the order the same way.
- The same move while signed in with `Mix` recorded at `p.0` sends one POST whose body names `Mix`
  and lists `song-0, song-2, song-1` in that order, records the reply's new id, then sends one
  DELETE for `p.0`; a failed create logs a line naming `Mix` and the cause, leaves the new local
  order and `p.0` recorded, and sends no DELETE. A second move before the first reply lands still
  leaves one recorded id and one remote copy, because the superseded create's copy is deleted.
- A move after sorting or reversing the saved list's on-screen rows, a move in a search over the
  saved list, and a move when one stored id did not resolve into a row all leave the stored ids,
  the recorded remote id, and the settings file unchanged and send no request; so does a move on
  an album's songs.
- `docs/usage.md` describes when a move persists, the invariants name the helpers and tests that
  exist, and `make check` passes.

### Drive the Songs list's `Remove duplicates` action from the command line with `--remove-duplicates` (planned 2026-12-11 by the plan role)

**Goal.** The row context menu's `Remove duplicates` has no remote command while its neighbours
`Remove` and `Clear` have `--remove-selected` and `--remove-all`. Add `--remove-duplicates` (wire
name `remove-duplicates`) that publishes the existing `Message::RemoveDuplicatesBrowse`, so a
script runs exactly the menu row: on the showing shared **Songs** list it drops later copies of a
repeated song id and keeps the first, and on a saved list's songs opened from its Playlists row
with no search active it also shortens that list's stored ids (and, once the pending saved-list
dedupe resync plan lands, replaces the Apple Music copy through the same message). It is a no-op,
without an error, on every other view and level, on a loading/empty/failed list, and when no
duplicate exists. No new message, key binding, setting, or persisted field is added.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::RemoveDuplicates` directly after `RemoveAll`, documented
  like its neighbours as running the context menu's `Remove duplicates`; add the `line()` arm
  `"remove-duplicates"`, the `message()` arm `Message::RemoveDuplicatesBrowse`, and the
  `parse_line()` arm `"remove-duplicates" => Command::RemoveDuplicates`. Extend the `Command`
  enum's module-level doc sentence that names `remove-selected` and `remove-all`, and the
  `parse_line` doc's no-argument command list, so both name the new command and its one-shot,
  shared-Songs-only nature.
- `src/cli.rs`: add `"--remove-duplicates" => CliAction::Remote(Command::RemoveDuplicates)`
  beside `--remove-all`, and add the flag to `HELP_TEXT`'s remote-control block. The flag takes
  no argument, so the existing `extra_or` path refuses a trailing word with a usage error and
  exit status 2, like `--remove-all`.
- Tests. `src/ipc/tests.rs`: add `Command::RemoveDuplicates` to
  `every_command_parses_back_from_its_wire_line`; add its mapping assertion to
  `each_command_maps_to_its_player_message`; add `"remove-duplicates now"` to
  `an_unknown_or_malformed_line_is_refused`; add `refusal("ok remove-duplicates\n", &
  Command::RemoveDuplicates)` to `an_accepted_reply_is_not_a_refusal`. `src/cli.rs`: add the flag
  to `remote_flags_parse_to_their_commands`, the help needles in
  `help_text_names_every_flag_and_variable`, and an `ExtraArgument` case to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`.
  `src/repo_hygiene.rs`: add `"--remove-duplicates"` to
  `the_readme_documents_the_cli_flags`'s flag list, and add the flag to `README.md`'s usage
  paragraph's flag run, so the hygiene test finds it there.
- Docs. `docs/usage.md`: add the flag to both remote flag lists (the `nostalgia --...` run and
  the no-argument list), and extend the sentence that says `remove-selected`/`remove-all` remove
  the selected row or clear the list so it also says `remove-duplicates` drops later copies of a
  repeated song, keeping the first: one-shot and local, no persisted setting of its own, and a
  no-op with no duplicate, a loading/empty/failed list, or any view or level other than the
  shared `Songs` list, while a saved list's songs also get their stored ids shortened like the
  menu row. `docs/invariants.md` `## Browse row removal`'s **Enforced by** sentence that names
  the remote `remove-selected` and `remove-all` commands gains `remove-duplicates`.

**Files touched.** `src/ipc/protocol.rs`, `src/cli.rs`, `src/ipc/tests.rs`, `src/repo_hygiene.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a running player showing a Songs list whose ids repeat, `nostalgia --remove-duplicates`
  exits 0 and the player shows one row per id with each first copy kept, the same rows the
  context menu's `Remove duplicates` leaves; a saved list shown from its Playlists row also has
  its stored `user_playlist` ids shortened, surviving a reopen, and with a signed-in copy the
  same Apple Music resync the menu row schedules runs.
- `nostalgia --remove-duplicates` on the Artists, Albums, or Playlists view, on a flat song list,
  on a Songs list with no duplicate, and on a loading, empty, or failed list exits 0 and leaves
  the rows, the stored lists, the recorded Apple Music ids, and the settings file unchanged.
- `nostalgia --remove-duplicates now` prints the usage error naming `--remove-duplicates` and the
  extra word and exits 2; `nostalgia --help` lists the flag; `README.md` names it; and the wire
  word `remove-duplicates extra` is refused by the listener rather than acted on.
- `make check` passes.

### Keep a mirrored saved list's Apple Music copy in sync when duplicates are removed (planned 2026-12-11 by the plan role)

**Goal.** `Remove duplicates` on a saved list's songs already shortens that list's stored ids and
persists them, but unlike Delete and `Add to list` it leaves a recorded Apple Music copy as it was,
so a signed-in mirrored list drifts from its remote playlist until the user re-saves it. After this
change the same action also replaces the remote copy with one holding the surviving ids in stored
order, using the same create-then-record-then-delete sequence Delete uses. A signed-out list, an
unmirrored list, and a search result over a saved list stay local as today; a list with no duplicate
sends no request. No new message, chord, setting, or persisted field is added.

**Approach.**

- `src/ui/handlers/browse/ordering.rs`: in `remove_duplicates`, the captured saved-list name and
the boolean `remove_saved_list_duplicates` returns already say whether the stored ids changed. When
that call returns true, return the same removal-resync task `remove_selected` returns
(`save_list::resync_after_saved_list_removal(player, &name)`; if the queued row-move entry has
renamed that helper by build time, call its renamed equivalent); when it returns false, or no saved
list was captured, keep returning `Task::none()`. Update the handler's doc comment to say a
mirrored saved list's remote copy follows the deduplication, with the same signed-out, unmirrored,
and search-result exceptions Delete documents.
- Tests. `src/ui/tests/save_list_tests.rs`, built like the mirrored-Delete tests (a signed-in player
from `signed_in_player_with` with `StubTransport`, a saved list `Mix` storing `song-0, song-1,
song-0` and recorded at remote id `p.0`, `SongsOrigin::UserPlaylist("Mix")`, and three loaded rows
with the repeated `song-0`):
  - `removing_duplicates_from_a_mirrored_saved_list_replaces_its_apple_music_copy`: dispatch
    `Message::RemoveDuplicatesBrowse`; assert the stored ids become `song-0, song-1`, the showing
    rows match, and `saved_playlist_remotes` still maps `Mix` to `p.0` until the reply lands; assert
    the task maps onto `Message::SavedListRemovalSynced` with name `Mix`, ids `song-0, song-1`,
    old id `p.0`, and the stub's `p.9` result; drive that reply and then its cleanup, asserting the
    single POST body names `Mix` with tracks `song-0` then `song-1`, the recorded id becomes `p.9`,
    and one DELETE names `p.0`.
  - `a_duplicates_removal_on_an_unmirrored_or_signed_out_list_sends_no_request`: clear
    `saved_playlist_remotes` and assert the same dispatch shortens the stored ids with no task and
    no POST/DELETE; repeat with a signed-out player as the Delete test does.
  - `a_duplicates_removal_in_a_search_over_a_mirrored_saved_list_sends_no_request`: set
    `search_active`, show the duplicated rows, and assert the stored ids and remote id stay put and
    the stub sees no request.
- Docs. `docs/usage.md`'s `Remove duplicates` sentences gain the mirrored case: signed in with a
recorded Apple Music copy, deduplication also replaces that remote copy (create the replacement,
then remove the old copy), a failed request is logged and leaves the shortened local list and the
old remote copy, and a search result over the saved list, a signed-out list, and an unmirrored list
send nothing. `docs/invariants.md` `## Browse row removal`'s Remove-duplicates paragraph records the
resync and stale-reply guard; `## Saved playlists`' Delete bullet gains the dedupe sibling and names
the new tests under **Pinned by**.

**Files touched.** `src/ui/handlers/browse/ordering.rs`, `src/ui/tests/save_list_tests.rs`,
`docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With a signed-in player showing the saved list `Mix` from its Playlists row, `Mix` storing
  `song-0, song-1, song-0`, recorded at `p.0`, and the rows showing the same repeat, choosing
  `Remove duplicates` leaves the stored ids and rows as `song-0, song-1` and sends one POST whose
  body names `Mix` and lists `song-0` then `song-1` in that order. The reply's new id is recorded
  before one DELETE for `p.0`; until the reply lands, `p.0` is still recorded.
- A failed create logs a line naming `Mix` and the cause, leaves the shortened local list and
  `p.0` recorded, and sends no DELETE. A signed-out list, an unmirrored list, a search result over
the saved list, and a list already free of duplicates change only what they change today and send
no Apple Music request.
- `docs/usage.md` describes the mirrored deduplication, the invariants name the route and the new
tests that exist, and `make check` passes.

## Done

### Vendor and register the pixel faces the chrome's text will render in (part 1/4 of the pixel-font split) (planned 2026-10-30 by the plan role) — done 2026-10-30 by the feature role

**Goal.** Every label the app draws renders in iced's default face (the system sans;
`grep -rn '\.font(\|Font::' src/` finds none set in production — the only `Font` in
`src/` is `layout_capture.rs`'s `Font::default()`), so the chrome has none of the
bitmap-text look `winamp-screenshots/`'s captures and `docs/screenshots/`'s mockups
both show. This part vendors the faces and builds the seam so the later parts
(parts 2/4, 3/4, 4/4) can adopt them control by control; it changes nothing visible.

**Ground truth verified this run (2026-10-30) through `layout_capture::headless_renderer()`.**

1. iced 0.14 registers embedded bytes via `iced::application(...).font(impl
   Into<Cow<'static, [u8]>>)` (`iced-0.14.0/src/application.rs:234`), resolves them
   app-side through `Compositor::load_font` into the process-wide
   `iced_graphics::text::font_system()` (`iced_graphics-0.14.0/src/compositor.rs:69`)
   — the same system the headless test renderer uses, so tests see the shipped faces.
2. The renderer's default-font parameter is the same seam `.default_font` uses:
   `Headless::new(Font::with_name("Tiny5"), ...)` makes a `Font::default()` text
   resolve to Tiny5 (probed: `▶` without `.font()` drew width 8.0, crisp) — part
   4/4 builds its catch-all on this.
3. Per-glyph fallback exists and never draws tofu: a glyph the named face lacks
   falls back to a system face (probed: `▶` with `Font::with_name("Silkscreen")`
   drew the fallback's anti-aliased run, width 12.3, 24 colors). Adopting the faces
   cannot blank a glyph; the shape-glyph swaps below, done for crispness, are not
   forced by tofu risk.
4. On the 8-px grid (only multiples of 8 are crisp — sizes 14/18 produced 15–18
   blended colors in the earlier run's probe), the vendored faces measure:
   Silkscreen `H` = 12.0 px advance, `NOSTALGIA` = 100 px at size 16, at most 4
   distinct colors; Tiny5 `▶`=8.0, `◀`=8.0, `■`=10.0, `✕`=12.0, `–`=10.0, `II`=8.0,
   `□`(U+25A1)=10.0, `≡`(U+2261)=8.0 — each exactly 2 colors. Neither face renders
   `▭` or `⚡`; the parts that draw those buttons substitute `□` and `≡`.
5. Silkscreen kept as the letterform face (squared terminals were the closest
   side-by-side against `winamp-screenshots/winamp-2.x-stack.png`), Tiny5 as the
   shape-glyph face: its covered shapes are crisp where Silkscreen's `▶`/`■`/`✕`
   are not, and adopting it for the few glyph strings avoids any hand-drawn-chrome
   glyph work.

**The bytes are already vendored.** `assets/fonts/{Silkscreen-Regular.ttf,Tiny5.ttf,
OFL.txt,README.md}` landed with this split (README.md records source URLs, copyright
lines, family names, and the probed crispness numbers). Do not re-download; the
implementation has no network dependency.

**Approach.**

1. `src/ui/theme.rs`: beside the palette constants, add
   `pub const UI_FONT_FAMILY: &str = "Silkscreen";`,
   `pub const SHAPE_FONT_FAMILY: &str = "Tiny5";` and the pure helpers
   `pub fn ui_font() -> iced::Font { iced::Font::with_name(UI_FONT_FAMILY) }` and
   `pub fn shape_font() -> iced::Font { iced::Font::with_name(SHAPE_FONT_FAMILY) }`,
   so no view spells a family as a literal.
2. `src/ui/mod.rs`, on the `iced::application(...)` builder beside `.theme(...)`
   (~line 87): `.font(include_bytes!("../../assets/fonts/Silkscreen-Regular.ttf").into())`
   and the Tiny5 bytes beside it (`.font` takes `impl Into<Cow<'static, [u8]>>`,
   which `include_bytes!(...).into()` satisfies; paths in `include_bytes!` are
   file-relative).
   No `.default_font` here — part 4/4 switches the default so intermediate parts
   never re-style unconverted text implicitly.
3. `src/ui/layout_capture.rs`: inside `headless_renderer()`, behind a
   `OnceLock`-guarded helper, load both files' bytes into the global
   `font_system()` the way this run's probe did
   (`iced::advanced::graphics::text::font_system().write().expect(...).load_font(...)`),
   so every capture test can address either face with `Font::with_name` without a
   per-test load, while `Font::default()` texts keep resolving to the system face
   (probed: name-less resolution is unaffected by registration).
4. A seam test in `layout_capture.rs`'s test module proves both faces load through
   `headless_renderer()` and render their probed runs (criteria below).

**Acceptance criteria.**

- A seam test renders `NOSTALGIA` at size 16 with `theme::ui_font()` through
  `headless_renderer()` and pins the fragment width at 100.0, and renders `▶` at
  size 16 with `theme::shape_font()` pinning width 8.0 and exactly 2 distinct
  colors in the pixel capture — losing the vendored bytes or the registration
  fails a test, not just a screenshot.
- No existing test's captured numbers move: registration alone does not re-style
  name-less text (probed), and no view sets a font yet.
- `make check` passes; the summary notes nothing visible changed by design.

**Size.** Two vendored TTFs (already in repo) plus `src/ui/theme.rs`,
`src/ui/mod.rs`, `src/ui/layout_capture.rs` and one test — a few dozen lines. No
new crate; the faces are bytes, not a dependency. Out of scope: a Bold weight
(no view requests weight), and the LCD readout's 7-segment face (`numbers.bmp` —
DSEG7 Classic measured blurred through this stack in the earlier probe; needs its
own plan).
