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

### Add the right-clicked artist's songs to a saved list from the command line with `--add-artist-to-list` (planned 2026-12-12 by the plan role)

**Goal.** The Artists context row `Add artist to list` has no remote counterpart: `--add-album-to-list`
appends a selected album's songs, and `--add-all-to-list` appends what a song view draws, but a
script cannot append every song of the selected artist row. Add
`nostalgia --add-artist-to-list <name>`, which does what that row does once a list is chosen — fetch
the selected artist's songs in album order and append their ids to the named saved list — without
opening the `ADD TO LIST` panel or changing what the player shows.

**Approach.** Mirror the landed remote album append, which is the same shape one level up.

- `src/ipc/protocol/mod.rs`: add `Command::AddArtistToList(String)` beside `AddAlbumToList`,
documented as the `Add artist to list` row's remote form: it appends every song of the selected
artist row on `Artists`, in the artist fetch's album order, to the saved list whose stored name
matches ignoring ASCII case, through the same bulk append core the panel's `Save` uses; it is a
no-op off `Artists`, with no selected row, with an unknown name, or when the artist fetch fails or
returns no songs.
- `src/ipc/protocol/line.rs`: render it as `format!("add-artist-to-list {name}")`.
- `src/ipc/protocol/parse.rs`: add a `remainder_argument(trimmed, "add-artist-to-list", "saved list
name", Command::AddArtistToList)` call beside the `add-album-to-list` one, so the whole trimmed
remainder is the name and a bare, blank, or control-character-bearing one is refused.
- `src/ipc/protocol/dispatch.rs`: map `Self::AddArtistToList(name)` to the new
`Message::AddArtistToListRemote(name.clone())`.
- `src/ui/message.rs`: add `AddArtistToListRemote(String)` beside `AddAlbumToListRemote`, and
`ArtistSongsToAddRemoteLoaded { name, session, songs }` beside `AlbumSongsToAddRemoteLoaded`, with
the same documented guarantees one level up.
- `src/ui/mod.rs`: dispatch the request to
`handlers::browse::selection::add_selected_artist_to_list_remote` and the reply to
`handlers::browse::fetch::artist_songs_to_add_remote_loaded`.
- `src/ui/handlers/browse/selection.rs`: add `add_selected_artist_to_list_remote(player, name)`,
the artist twin of `add_selected_album_to_list_remote`: require `CurrentView::Artists`, a selected
row, a resolvable artist, and `save_list::saved_playlist_index(player, name)`; capture the artist
id and `apple_music_service.session()` without clearing, loading, or storing any `BrowseList`; then
`query_into` the `with_timeout(FETCH_TIMEOUT, service.get_songs_by_artist(&artist_id))` fetch,
mapping its `Option<Vec<Song>>` to `ArtistSongsToAddRemoteLoaded` with an empty list on failure.
- `src/ui/handlers/browse/fetch.rs`: extract the body of `album_songs_to_add_remote_loaded` (session
equality check, empty-fetch no-op, id mapping, `append_song_ids_to_saved_list`) into a shared
`append_remote_songs_to_saved_list(player, name, session, songs)`, have the album reply call it,
and add `artist_songs_to_add_remote_loaded` calling the same function. Both replies must keep the
current behavior: no songs stored, no view or selection change, no panel opened, and nothing
appended when the session changed or the named list was renamed or deleted mid-fetch.
- `src/cli/parse.rs`: add `"--add-artist-to-list" => return add_artist_to_list_action(&first, args)`
beside `--add-album-to-list`, with `add_artist_to_list_action` mirroring
`add_album_to_list_action` (`trimmed_remote_argument`, then `extra_or`).
- `src/cli/mod.rs` and `src/cli/errors.rs`: add `AddArtistToListArgument(Option<String>)` and
`add_artist_to_list_argument_text` beside the album pair, and `src/main.rs`: print that error for
the new variant.
- `src/cli/help.rs`: add `--add-artist-to-list <name>` beside `--add-album-to-list`.
- Tests. `src/ipc/tests.rs`: add the command to
`every_command_parses_back_from_its_wire_line` and `each_command_maps_to_its_player_message`, and
add an `an_add_artist_to_list_line_without_a_name_is_refused` test mirroring the album one (bare,
whitespace-only, control characters, trimmed match, unknown `add-artist-to-listx`), plus the `ok`
echo case beside the album echo. `src/cli/tests.rs`: assert
`run(&["--add-artist-to-list", "Morning Drive"])` and its trimmed and punctuation-bearing forms,
the `AddArtistToListArgument` cases for missing/blank/control-character values, the argument-text
wording, and the extra-argument error, beside the album assertions. Add artist twins of the remote
append UI tests: in `src/ui/tests/browse_context_tests.rs`, a remote artist append fetches the
selected artist without changing the view, and is a no-op off `Artists`, with no row, or with an
unknown name; in `src/ui/tests/save_list_tests.rs`, the artist reply appends every fetched id in
order (keeping a duplicate), appends nothing for an empty fetch or a renamed list or changed
session, and schedules one mirrored bulk Apple Music append for a signed-in list.
- Docs. `docs/usage.md`: add `--add-artist-to-list <name>` to the remote-control list, describe it
beside the `add-album-to-list` paragraph (including its no-op cases and the in-flight rename,
delete, sign-in, and sign-out rule), and add its missing/blank/control-character/extra-argument
rule beside `--add-album-to-list`. `README.md`: add the flag to the `## Usage` list beside
`--add-album-to-list`. `docs/invariants.md` `## Command line`: name the new command's wire line,
mapping, handler, reply, and the shared append helper; note that `append_song_ids_to_saved_list`
now serves both remote row appends.

**Files touched.** `src/ipc/protocol/{mod,line,parse,dispatch}.rs`, `src/cli/{mod,parse,errors,help}.rs`,
`src/main.rs`, `src/ui/{message,mod}.rs`, `src/ui/handlers/browse/{selection,fetch}.rs`,
`src/ipc/tests.rs`, `src/cli/tests.rs`, `src/ui/tests/{browse_context_tests,save_list_tests}.rs`,
`README.md`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- With `Artists` showing a selected artist and a saved list named `Morning Drive`, the remote
command fetches that artist's songs and appends every id, in the artist fetch's album order, to
`Morning Drive`; a song id already in the list appends a second copy; the Playlists row's count
follows; and a signed-in mirrored list sends one Apple Music bulk append carrying every appended
id.
- The same command leaves the view on `Artists`, the selected row, the showing rows, the
`ADD TO LIST` panel (closed), and playback unchanged, and stores no fetched songs in any browse
list; it is indistinguishable from the context row's append once the list name is chosen.
- With another view showing, no selected row, an unknown list name, or an artist fetch that fails,
times out, or returns no songs, nothing is appended and no Apple Music request is sent; renaming
or deleting the named list, or signing in or out, while the fetch is in flight appends nothing.
- `add-artist-to-list <name>` is the canonical wire line and parses back to the command; a bare or
blank line, or a name containing a control character, is refused with the `add-artist-to-list`
messages; `--add-artist-to-list` without a usable name, or followed by an extra argument, exits
with status 2 naming the flag and typed value without connecting.
- `--help`, the README usage list, and `docs/usage.md` name `--add-artist-to-list`; `make check`
passes, including the repo-hygiene tests tying the parser, help text, README, and usage reference
together.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `add-artist-to-list`, `AddArtistToList`, and `AddArtistToListRemote`: the
only existing pieces are the local context row and its `Message::AddArtistToListSelected` /
`ArtistSongsToAddLoaded` path; the finished Add artist plan explicitly left this remote command out
of scope, and the queued clear-search, Crop, and Play series do not touch the command vocabulary.
Out of scope: changing the context row or its panel flow, and any other artist append behavior.

**Size.** One wire variant with its line, parser, and dispatch arms; one CLI flag with its argument
classification and text; one request handler, one reply variant, and a small shared reply helper;
focused IPC, CLI, and UI tests; and three documentation updates — a few hundred changed lines
including tests, mirroring the already-landed album remote append.

### Play the selected Genres, Years, or Composers row from the command line with `--play-group` (planned 2026-12-12 by the plan role)

**Goal.** The context rows `Play album`, `Play artist`, and `Play list` each have a remote command
(`--play-album`, `--play-artist`, `--open-list` plus `--play`), and the group levels' `Play genre`,
`Play year`, and `Play composer` rows landed with none: a script driving a running player cannot
start a whole group in one command. Add the no-argument remote command `play-group` (CLI
`--play-group`) that delivers the row's own message, so it loads the selected group's songs into
the shared `Songs` view and starts the first one, and is a no-op exactly where the row is.

**Approach.**

- `src/ipc/protocol/mod.rs`: add `PlayGroup` to `Command` beside `PlayArtist`, documented like that
  sibling as the row context menu's `Play genre`/`Play year`/`Play composer` on `CurrentView::Genres`,
  `CurrentView::Years`, and `CurrentView::Composers` only: it loads that group's already-fetched songs
  into the Songs view and starts the first one. It is a no-op with no selected row, on every other
  view, or on a loading or failed list, and changes no setting or saved data, never persisted.
- `src/ipc/protocol/line.rs`: render `Self::PlayGroup => "play-group".to_string()` beside
  `play-album`/`play-artist`.
- `src/ipc/protocol/parse.rs`: add `"play-group" => Command::PlayGroup` beside the other one-word
  play arms. It takes no argument, so it stays out of the `remainder_argument` block and
  `play-group now` is refused like `play-album now`.
- `src/ipc/protocol/dispatch.rs`: map `Self::PlayGroup => Message::PlayGroupSelected` beside the
  album and artist dispatches; `Message::PlayGroupSelected` and
  `handlers::browse::selection::play_selected_group` already do the work, so no handler changes.
- `src/cli/parse.rs`: add `"--play-group" => CliAction::Remote(Command::PlayGroup)` in the
  no-argument group beside `--play-album`/`--play-artist`.
- `src/cli/help.rs`: add `--play-group` to the `--remove-selected, --play-album, --play-artist, …`
  line of `HELP_TEXT`; the inventory tests then require the CLI table, help text, and wire parser
  to agree.
- Tests. `src/ipc/tests.rs`: add `Command::PlayGroup` to `every_command_parses_back_from_its_wire_line`'s
  list, add `"play-group now"` to the one-word extra-token refusals, add
  `refusal("ok play-group\n", &Command::PlayGroup)` to the accepted-echo check, and assert
  `Command::PlayGroup.message()` is `Message::PlayGroupSelected`. `src/cli/tests.rs`: assert
  `run(&["--play-group"])` is `CliAction::Remote(Command::PlayGroup)` and that
  `run(&["--play-group", "now"])` is the `--play-group` extra-argument error. `src/ui/tests/flat_lists_tests.rs`:
  make `assert_play_group_plays_first_song_and_back_returns` take the `Message` it dispatches
  (existing callers pass `Message::PlayGroupSelected`) and add
  `remote_play_group_plays_the_selected_genres_first_song`, which drives the same Genres setup with
  `Command::PlayGroup.message()`, so the remote path is pinned end to end; the Years and Composers
  tests keep exercising the shared handler those levels dispatch to.
- Docs. `docs/usage.md`'s Remote control flag list adds `--play-group` beside `--play-artist`, and
  its behavior prose gains a `play-group` sentence after the `play-artist` one naming the three
  levels, the matching context row, what it loads and starts, and its no-ops. `README.md`'s Usage
  flag list adds `--play-group` beside `--play-artist`. `docs/invariants.md` `## Browse row context
  menu` adds the remote-control `play-group` command to the group-level `Play genre`/`Play year`/
  `Play composer` sentence and its pinned test list, matching how the artist and album sentences
  name their remote commands.

**Files touched.** `src/ipc/protocol/mod.rs`, `src/ipc/protocol/line.rs`, `src/ipc/protocol/parse.rs`,
`src/ipc/protocol/dispatch.rs`, `src/cli/parse.rs`, `src/cli/help.rs`, `src/ipc/tests.rs`,
`src/cli/tests.rs`, `src/ui/tests/flat_lists_tests.rs`, `docs/usage.md`, `docs/invariants.md`,
`README.md`.

**Acceptance criteria.**

- With `Genres` showing and a two-song genre row selected, `nostalgia --play-group` exits 0, the
  player switches to `Songs` showing that genre's songs in the group's order, starts the first one,
  and the Now Playing bar names it; `Back` returns to `Genres` with that row still selected. The
  same holds for a selected `Years` row and a selected `Composers` row, each recording the matching
  origin for Back.
- With a group row selected but no songs in it, the command is accepted (the wire replies
  `ok play-group`, the CLI exits 0) and shows an empty `Songs` list without starting anything, as
  the context row does.
- On `Artists`, `Albums`, `All Albums`, `Recently Added`, `Songs`, `All Songs`, `Recently Played`,
  or `Playlists`, with no selected row on a group level, or on a loading or failed group list, the
  command is accepted (the wire replies `ok play-group`, the CLI exits 0) and changes no view,
  list, selection, origin, or playback.
- `play-group` with no argument parses as `Command::PlayGroup`; a `play-group now` wire line is
  refused with a reason naming the command and the extra token, and `nostalgia --play-group now`
  exits 2 with the `--play-group` extra-argument error, like `--play-album now`.
- `--help`, `README.md`, and `docs/usage.md` list `--play-group`, the usage sentence names the same
  effect and no-ops as the context row, and `make check` passes.

**Dedupe and scope.** Grepped `src`, `docs`, `README.md`, `PLANS.md`, `PLANS-DONE.md`, `BUGS.md`,
and `BUGS-FIXED.md` for `play-group`, `Command::PlayGroup`, `PlayGroupSelected`, and
`--play-group`: the `PlayGroup` context action, its `Message::PlayGroupSelected` handler, and the
per-level play tests are done, but no wire or CLI form reaches them. The finished group-play plan
listed a `--play-group` flag as out of scope because opening the row and pressing Play covers the
command line, and the finished `Play list` plan ruled out `--play-list` the same way. This entry
adds it anyway because that two-step route does not cover a script: `--open-selected` loads the
group into `Songs`, but `--play` only starts the showing list's selected or first row when nothing
is current, so a script driving a player that is already playing cannot start the group without a
third `--stop`. No Planned entry or pending change adds the command; the queued `crop` and
`add-artist-to-list` entries touch different vocabulary. This adds one wire/CLI spelling of the
existing row and changes no UI behavior, no saved-list rule, and no Apple Music request.

**Size.** One enum variant, one line/parse/dispatch arm each, one CLI arm plus one help line, four
focused test additions and one end-to-end remote test behind a two-line helper signature change,
and the usage/README/invariants doc updates — well under one hundred and fifty changed lines
including tests.

## Done

### Move the window-position and window-level tests from settings_tests.rs into window_tests.rs (planned 2026-11-20 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/settings_tests.rs` (848 lines) still holds eight tests
of one topic — the window's saved position, its launch clamping, and the
saved always-on-top level applied when the window id resolves — mixed in with
the sign-in-token, song-list, library-view, autoscroll, and equalizer-setting
tests. `src/ui/tests/window_tests.rs` (411 lines) already owns window
behavior: id resolution, title-bar actions, always-on-top, and the window
title. Moving these tests gives the window tests one home and continues
shrinking `settings_tests.rs`, independent of the queued `screen_tests.rs`
extractions and the pending AppState-test extraction.

**Approach and files.** Move these tests verbatim, assertions and inputs
unchanged, from `src/ui/tests/settings_tests.rs` to the end of
`src/ui/tests/window_tests.rs`, in three non-contiguous blocks:

- `window_id_resolved_applies_a_saved_always_on_top_level`, between
  `a_sessionless_run_saves_no_token_line` and the
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` comment;
- `window_moved_reaches_the_saved_snapshot` and
  `saved_window_position_is_restored_on_boot`, contiguous after
  `a_fresh_artists_reply_drops_the_saved_sort_permutation` and before
  `saved_autoscroll_choice_is_restored_on_boot`;
- `launch_position_clamps_the_saved_point_or_uses_the_default` through
  `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (five
  contiguous tests), after `toggle_autoscroll_reaches_the_saved_snapshot` and
  before the `saved_library_view` helper.

Leave `saved_autoscroll_choice_is_restored_on_boot`,
`toggle_autoscroll_reaches_the_saved_snapshot`, the library-view tests, and
every other `settings_tests.rs` test in place. No module registration changes:
`src/ui/tests/mod.rs` already lists `mod window_tests;`, and both files open
with `use super::*;`. No helper moves: the moved tests use only `test_player`,
`player_with_window_id`, `assert_message_schedules_work`,
`assert_message_schedules_no_work`, `MemorySettingsStore`, `Settings`, and
`update`, all reachable from any child of `src/ui/tests`.

In `docs/invariants.md`, retag the eight Pinned-by entries in the
`## Settings persistence` list that name moved tests from
`src/ui/tests/settings_tests.rs` to `src/ui/tests/window_tests.rs`: the seven
window-position entries (`window_moved_reaches_the_saved_snapshot`,
`saved_window_position_is_restored_on_boot`,
`launch_position_clamps_the_saved_point_or_uses_the_default`, and the four
`clamp_into_monitor_*` tests) plus
`window_id_resolved_applies_a_saved_always_on_top_level`. A pending
invariants rewrite may reshape the same list, so resolve each moved name's
real home by grepping its `fn` at merge time rather than relying on its
position; entries naming tests that stay in `settings_tests.rs` keep their
path. The guarantee wording and every other invariant section are unchanged.

**Dedupe and scope.** `window_tests.rs` defines none of these eight names,
and all eight currently live in `settings_tests.rs`. No PLANS.md entry, no
`PLANS-DONE.md` entry, and no pending plan covers moving the window-position
or always-on-top tests; the landed toggle extraction lists "window position
and clamping" as out of scope. The pending plans touch `src/state/tests.rs`,
`src/ui/tests/screen_tests.rs`, and `src/ui/tests/transport_tests.rs`, so this
move shares no file or section with them. Roughly 130 test lines across three
files; production code, fixtures, assertions, `docs/usage.md`, and
screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/window_tests.rs` defines all eight named tests with their
  original bodies, and `src/ui/tests/settings_tests.rs` no longer defines any
  of them; every remaining test in that file keeps its body.
- Test discovery lists each moved test once under `ui::tests::window_tests`
  with its original leaf name, and `make test-one TEST=window_moved`,
  `make test-one TEST=saved_window_position`,
  `make test-one TEST=launch_position_clamps`,
  `make test-one TEST=clamp_into_monitor`, and
  `make test-one TEST=window_id_resolved_applies` each run the moved test
  from the new home.
- Behavior is unchanged: a `WindowMoved(300, 200)` writes one snapshot whose
  position is `Some((300.0, 200.0))` and a repeated move writes no second
  snapshot; a saved `(10.0, -20.0)` is restored and a missing position restores
  `None`; `launch_position(Some(..))` yields
  `iced::window::Position::SpecificWith` and `launch_position(None)` yields
  `Position::Default`; the clamp keeps `(40, 60)` in bounds, snaps
  `(2000, 60)` to `(1080, 60)` and `(40, 2000)` to `(40, 620)` for a 1280×720
  monitor and 200×100 window, snaps `(-50, -1)` to the origin, and pins a
  1280×720 window on an 800×600 monitor at the origin; and resolving a window
  id schedules work while always-on-top is set and none while it is clear,
  storing the id in both cases.
- Every Pinned-by entry naming a moved test in `docs/invariants.md` resolves
  to `src/ui/tests/window_tests.rs`; no other entry's path or the section's
  guarantee wording changes.
- `make check` passes, and no production code, support helper, assertion, or
  helper signature changes.

### Extract the browse row-pitch tests from screen_tests.rs into a focused row_pitch_tests.rs module (planned 2026-11-20 by the plan role) — done 2026-11-20 by the feature role

**Goal.** `src/ui/tests/screen_tests.rs` (1350 lines) still holds the four
browse row-pitch tests and their two local helpers in the middle of general
root-view layout tests. They pin one concern — the browse list's actual row
pitch equals `BROWSE_ROW_HEIGHT`, and title line breaks do not change it —
so give them a focused module and keep shrinking `screen_tests.rs`. This is
the next cohesive block after the file-info rendering move and is independent
of the in-flight toggle extraction in `settings_tests.rs`.

**Approach and files.** Move this contiguous block verbatim, including its
leading comments, from `src/ui/tests/screen_tests.rs` into a new
`src/ui/tests/row_pitch_tests.rs` that opens with `use super::*;`:

- the private helpers `capture_songs_list_with_first_title` and
  `assert_first_song_row_pitch`
- `browse_row_height_matches_the_laid_out_row_pitch`
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch`
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch`
- `a_crlf_in_a_title_does_not_change_the_row_pitch`

The block sits between `browse_open_button_sits_above_the_browse_list` and
`transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states`;
every other `screen_tests.rs` test stays. Register `mod row_pitch_tests;`
alphabetically in `src/ui/tests/mod.rs` (after `mod reverse_tests;`). No
support move: the helpers call only `player_stepping_from`,
`captured_root_view_text_bounds`, `layout_capture`, `CurrentView`,
`display_title`, and `views::BROWSE_ROW_HEIGHT`, all already reachable from
any child of `src/ui/tests`.

In `docs/invariants.md`, retag the six Pinned-by lines that name moved tests
under `## Browse playing-row visibility` and `## Browse row caching` — the
three entries for `browse_row_height_matches_the_laid_out_row_pitch`,
`a_hard_line_break_in_a_title_does_not_change_the_row_pitch`, and
`a_carriage_return_in_a_title_does_not_change_the_row_pitch` — from
`src/ui/tests/screen_tests.rs` to `src/ui/tests/row_pitch_tests.rs`.
`a_crlf_in_a_title_does_not_change_the_row_pitch`
is not pinned. No other Pinned-by entry changes; the queued file-info move
edits different sections of the same file, and the in-flight toggle
extraction edits the settings and shade sections, so the changes merge in
any order.

**Dedupe and scope.** `src/ui/tests/row_pitch_tests.rs` does not exist, and all
four named tests plus both helpers currently live in `screen_tests.rs`.
Searches of PLANS.md, PLANS-DONE.md, and the pending plans found earlier
extractions from `screen_tests.rs` (count footer, footer time, and the queued
File info move) but none for this block. This is one test-only move of
roughly 100 lines across four files; production behavior, fixtures,
assertions, helper signatures, `docs/usage.md`, and screenshots are unchanged.

**Acceptance criteria.**

- `src/ui/tests/row_pitch_tests.rs` defines the two helpers and the four
  named tests with their original comments, inputs, and assertions, and
  `src/ui/tests/screen_tests.rs` no longer defines any of them; its remaining
  tests retain their bodies.
- Test discovery lists each moved test once under
  `ui::tests::row_pitch_tests` with its original leaf name, and
  `make test-one TEST=row_pitch` runs all four from the new home; the
  long-title case still asserts the title stays left of the `3:30` label, the
  `\n`, `\r`, and `\r\n` cases still assert one-space or two-space flattening
  as before, and every case asserts the first two rows one
  `BROWSE_ROW_HEIGHT` apart.
- Each of the six Pinned-by entries naming a moved test in
  `docs/invariants.md` resolves to `src/ui/tests/row_pitch_tests.rs`, and the
  invariants' guarantee wording is unchanged.
- `make check` passes, and no production code, support helper, or test
  assertion changes.

### Move `src/ui/tests/mod.rs`'s shared test helpers to `src/ui/tests/support.rs` (planned 2026-10-30 by the plan role) — done 2026-12-11 by the feature role

**Goal.** `src/ui/tests/mod.rs` measures 1451 lines and holds zero tests: after its import
preamble the whole span is the shared helper block (48 top-level fns — `test_player`,
`player_with_audio`, `player_stepping_from`, `drive_playback_finished`,
`captured_root_view_text_bounds`, `root_scrollable_ids`, …), followed by the 34 sibling
`mod *_tests;` declarations. `wc -l` puts it at the codebase's second-largest source file,
and every sibling test file reads its helpers through `super`. PRINCIPLES.md pins "each file
small enough to read in one sitting," and the sibling-file pattern is settled in this same
tree (`src/audio/tests/`, `src/apple_music/tests/`, `src/ui/views/tests/`); the settings
test-move plan above applies it to `src/settings.rs`. This entry moves the helper block to
a `support.rs` sibling so `src/ui/tests/mod.rs` is a short hub again. Files are disjoint
from the settings move above, so the two run independently and in either order.

**Ground truth verified this run (2026-10-30).**

- `src/ui/tests/mod.rs` carries 0 `#[test]` fns (`grep -c '#[test]'` = 0) and 68 top-level
  `fn` helpers (48 plain, 20 async), all `fn`/`pub`-less, all with doc comments; the block
  runs from after the import preamble to just before the `mod` declarations, whose last
  entry is `mod years_tests;`. It also holds the helper structs, four consts, and two
  snapshot type aliases, which move with it.
- The 34 sibling files (the 34 `*_tests.rs` files besides `mod.rs` in `src/ui/tests/`) each
  import only via `use super::*;`; nothing outside `src/ui/tests/` names `ui::tests::`
  helpers; `docs/invariants.md` and `docs/usage.md` name no helper path.
- A grep of PLANS.md, PLANS-DONE.md, BUGS.md, BUGS-FIXED.md shows no entry covering a
  `ui/tests` helper split (the PLANS-DONE hits name `removal_tests.rs`, composer
tests, and view tests — different work).
- The import mechanics were proven with a standalone `rustc --edition 2021 -D warnings`
  scratch build mirroring this exact layout: `mod.rs` keeps its `use` preamble verbatim;
  `mod support; use support::*;` after the preamble; `support.rs` opens with
  `use super::*;` and its helpers marked `pub(super) fn`; a sibling using `use super::*;`
  resolved every helper and every name the helpers themselves pull through `mod.rs`'s
  imports — clean, with no unused-import and no dead-code diagnostic.

**Approach.**

1. Create `src/ui/tests/support.rs` holding the moved block verbatim: `use super::*;` as
   its preamble, then every helper item with its doc comment, each `fn` becoming
   `pub(super) fn`, and the consts, structs, and fields the sibling tests name becoming
   `pub(super)` too (that is the point of the `pub(super)` marker: `use support::*;` in
   `mod.rs` can pick the helpers up, and the siblings keep reaching them through their
   untouched `use super::*;`).
2. `src/ui/tests/mod.rs`: delete the moved block; insert `mod support;` and
   `use support::*;` directly after the preamble, before the first `mod *_tests;` line.
   The preamble stays exactly as it is — the moved helpers resolve their names through it
   (as verified in the scratch build), and converting it is not needed.
3. No sibling file and no non-test source file is edited; no helper body changes.

Nothing visible to the player changes, so no `winamp-screenshots/` comparison and no
`docs/usage.md` change applies. No new test ships with it — this changes no behavior;
every helper compiles and is called exactly as before.

**Acceptance criteria.**

- `src/ui/tests/mod.rs` reads in one sitting: its preamble, `mod support;`,
  `use support::*;`, and the 34 sibling `mod` declarations — no top-level `fn` remains.
- `src/ui/tests/support.rs` holds only the moved helpers with `use super::*;` as its
  preamble; no sibling `*_tests.rs` file differs from before this change.
- The test suite runs under the same names with the same helpers under `make check`, and
  `make check` passes.

**Size.** One new file (a verbatim move of the helper block with `pub(super)` added to
the helper items the sibling tests use), and one deletion plus two added lines in
`src/ui/tests/mod.rs`. No behavior change,
so no new tests; out of scope: any split of the topic files (`screen_tests.rs` at 1488,
`readouts_tests.rs`, `mixer_tests.rs`, …), any helper body or signature change, any change
to `crate::test_support`, and the settings test-move above (independent files).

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
