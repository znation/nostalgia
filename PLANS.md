# Plans

## Planned

### Move the OPTIONS overlay tests out of `src/ui/views/tests/chrome.rs` into a focused `options.rs` sibling module (planned 2026-12-04 by the plan role)

**Why:** `src/ui/views/tests/chrome.rs` is 870 lines — the project's largest view
test file — and holds 20 `#[test]` functions across five unrelated surfaces: the
title band and title bar, the tape-gold panel headings, the ABOUT overlay, the
OPTIONS overlay, and the JUMP-TO-TIME and SAVE-PRESET overlays. Only two of those
tests exercise `src/ui/views/options.rs`. The file's name promises chrome (band
and title-bar) tests and delivers the whole overlay suite. Every sibling view
already owns a same-named module in `src/ui/views/tests/` (`about.rs`,
`file_info.rs`, `jump_time.rs`, `equalizer.rs`), so OPTIONS is the gap; moving its
two tests follows the convention this tree already uses rather than inventing one.

**Approach:** create `src/ui/views/tests/options.rs` and move the OPTIONS block
over verbatim: the `options_overlay_element(all_on: bool)` test helper (the
`///`-documented function that draws the overlay over a blank full-space base) and
`options_overlay_draws_each_row_with_its_state` plus
`options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`. Those
two tests are contiguous in `chrome.rs` — the helper sits just after
`title_bar_centers_its_name_between_its_edge_controls`, and the second test ends
just before `transport_options_button_publishes_toggle_options` — so nothing has to
be picked out of the middle of the file. The new module needs only `use super::*;`
and keeps the existing `super::super::OptionsState` /
`super::super::view_options_overlay` paths, which resolve to the same items from a
sibling module. Widen the helper to `pub(super) fn options_overlay_element(...)`
and add `use super::options::options_overlay_element;` near the top of `chrome.rs`,
because `transport_options_button_opens_the_options_overlay_from_a_click` stays
behind and builds its base with that helper. Register the module with one line in
`src/ui/views/tests/mod.rs`: `mod options;`, placed alphabetically between
`mod now_playing;` and `mod seek_wheel;`. Retag the two pinned-by bullets in
`docs/invariants.md` under `## Options panel`, changing only their `(in …)` path to
`src/ui/views/tests/options.rs`; leave that section's third bullet,
`transport_options_button_publishes_toggle_options`, pointing at `chrome.rs`
because that test stays.

**Files touched:** `src/ui/views/tests/options.rs` (new),
`src/ui/views/tests/chrome.rs` (block removed, one `use` line added),
`src/ui/views/tests/mod.rs` (one `mod` line), `docs/invariants.md` (two bullets).

**Acceptance:**

- `src/ui/views/tests/chrome.rs` drops to 571 lines and 18 `#[test]` functions;
  the new `src/ui/views/tests/options.rs` is 301 lines holding 2 `#[test]`
  functions plus the one `pub(super)` helper.
- The two moved tests report under their new module:
  `cargo test --locked -- --list options_overlay` lists
  `ui::views::tests::options::options_overlay_draws_each_row_with_its_state` and
  `ui::views::tests::options::options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`
  and no longer lists them under `chrome`, while `--list transport_options_button`
  still lists `ui::views::tests::chrome::transport_options_button_publishes_toggle_options`.
- Nothing outside those two test files names the moved tests or the helper: a tree
  grep for `options_overlay_element`,
  `options_overlay_draws_each_row_with_its_state`, and
  `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop` finds
  only the two retagged invariants bullets, and
  `cargo test --locked -- repo_hygiene` passes.
- The OPTIONS contract is unchanged: the rows still draw `Always on top: On`, the
  library row `Library: Hidden` against the library-off base and `Library: Shown`
  against the all-on one; the click test still expects `SetAlwaysOnTop(true)`,
  `SetRepeat(true)`, `SetShuffle(true)`, `AdvanceToNextTrack`, `ClosePanel`, and a
  `Message::Ignore` from the row text, and `ToggleOptions` exactly once from the
  transport button test that stays in `chrome.rs`.
- `make check` passes, including the pinned-by scan: before retagging,
  `cargo test --locked -- repo_hygiene` fails with exactly two `does not define`
  lines naming `options_overlay_draws_each_row_with_its_state` and
  `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop`. Do
  not change any view, any assertion, or `src/ui/views/tests/mod.rs` beyond adding
  that one `mod` line.

**Verified for planning (2026-12-04, then reverted):** the split was carried out as
described — `chrome.rs` fell to 571 lines and `options.rs` was 301 lines, the
`--list` filters above matched those tests under their new module, `repo_hygiene`
failed with exactly the two lines quoted, and `make check` exited 0 after retagging
both bullets. The new files and the `chrome.rs` / `mod.rs` / `docs/invariants.md`
edits were then reverted, so this plan's only change is PLANS.md.

### Move the options-menu behavior tests out of `src/ui/tests/panels_tests.rs` into a focused `options_menu_tests.rs` module (planned 2026-12-04 by the plan role)

**Why:** `src/ui/tests/panels_tests.rs` is 779 lines holding 17 `#[test]` functions
across two unrelated surfaces: the panel visibility toggles (`ToggleEqualizerPanel`,
`ToggleLibraryPanel`, the visualizer and time-display and autoscroll toggles, Escape
closing panels) and the whole options-menu behavior suite. The name promises panels
and delivers the menu suite too. The options menu already has a drawing module
(`src/ui/tests/overlay_tests.rs`), a view-level module
(`src/ui/views/tests/options.rs`), a rendering test in the sibling plan above, and row
behavior spread over `transport_tests.rs` / `jump_tests.rs` / `window_tests.rs` — but
no module owns the menu's own `update` behavior, which is 9 of these 17 tests. Moving
that contiguous block follows the `*_tests.rs` sibling convention `src/ui/tests/`
already uses (`overlay_tests.rs`, `transport_tests.rs`, `toggle_persist_tests.rs`).

**Approach:** create `src/ui/tests/options_menu_tests.rs` holding the trailing block of
`panels_tests.rs` verbatim — from the `// The Stop after current row arms the one-shot
and closes the menu` comment through the end of the file, i.e.
`options_stop_after_current_toggles_the_flag_and_closes_the_panel`,
`options_manual_advance_toggles_the_flag_and_closes_the_panel`,
`options_repeat_and_shuffle_toggle_shared_state_and_close_the_panel`,
`options_choice_applies_each_toggle_and_closes_the_panel`,
`options_keyboard_selection_clamps_and_activates_each_row`,
`toggle_options_opens_and_closes_and_excludes_each_other_panel`, the private
`toggle_options_count(messages: &[Message]) -> usize` helper, and
`right_press_on_the_player_panels_toggles_options`,
`right_press_on_the_library_does_not_toggle_options`,
`right_press_on_the_shade_strip_toggles_options`. The block is one run to the end of the
file, so nothing is picked out of the middle; `escape_closes_each_transient_panel_without_touching_anything_else`
is the last test that stays. The new file's prelude is `use super::window_tests::make_current_track_known;`
then `use super::*;` — the same two lines `panels_tests.rs` starts with, since the moved
half uses `make_current_track_known` (the only cross-module import it needs) and every
other name (`test_player`, `update`, `OptionsRow`, `OptionsChoice`, `views::SEEK_STRIP_ID`,
`captured_root_view_container`, `root_right_press_messages`, `player_with_window_id`,
`shade_with_known_size`, `assert_message_schedules_work`/`_no_work`, `stepping_songs`,
`Duration`) resolves through the `src/ui/tests/mod.rs` prelude and its `use support::*;`.
Keep `toggle_options_count` a private `fn` (all three call sites move with it; leaving it
behind would trip the dead-code lint) and keep `make_current_track_known` still imported
in `panels_tests.rs`, which uses it in `escape_closes_each_transient_panel_without_touching_anything_else`.
Add one line to `src/ui/tests/mod.rs`: `mod options_menu_tests;`, placed alphabetically
between `mod move_selection_tests;` and `mod overlay_tests;`. Do not name the new module
`options_tests`: `ui::message::options_tests` already exists. Leave the
`overlay_tests.rs` options-menu drawing tests and `src/ui/views/tests/options.rs` alone.
Retag the nine pinned-by bullets in `docs/invariants.md` section `## Options panel` that
name these tests, changing only their `(in …)` path to `src/ui/tests/options_menu_tests.rs`;
that section's `panels_tests.rs` bullet,
`escape_closes_each_transient_panel_without_touching_anything_else`, stays as is (it is
also cited by other sections — leave those alone).

**Files touched:** `src/ui/tests/options_menu_tests.rs` (new),
`src/ui/tests/panels_tests.rs` (block removed), `src/ui/tests/mod.rs` (one `mod` line),
`docs/invariants.md` (nine bullets).

**Acceptance:**

- `src/ui/tests/panels_tests.rs` drops to 407 lines and 8 `#[test]` functions; the new
  `src/ui/tests/options_menu_tests.rs` is 378 lines holding 9 `#[test]` functions plus
  the private `toggle_options_count` helper, with a leading `//!` line saying it covers
  the options menu through `update`.
- `cargo test --locked -- --list options_menu` lists exactly those nine tests under
  `ui::tests::options_menu_tests::`, and `--list right_press` lists the three
  right-press tests there; no test disappears — the suite still reports the same tests
  it did before, only under a new module.
- Nothing outside those two test files names the moved tests or the helper: a tree grep
  for `toggle_options_count` finds only `options_menu_tests.rs`, and
  `cargo test --locked -- repo_hygiene` passes. Before retagging, that scan fails with
  exactly nine `does not define` lines naming the nine moved tests in
  `src/ui/tests/panels_tests.rs`.
- Behavior is unchanged: the moved assertions are byte-for-byte the same, so the menu
  still arms/disarms `stop_after_current`, flips `manual_advance`, `repeat`, `shuffle`
  and each `OptionsChoice` flag exactly once per row, clamps `options_selected` to
  `0..OptionsRow::ALL.len()`, closes on `OptionsActivate`, and a right-press still
  publishes `ToggleOptions` once on the seek strip and balance slider, zero times in the
  library, and once (restoring the window from shade) on the shade strip.
- `make check` passes. Change no view, handler, message, or assertion, and
  `src/ui/tests/mod.rs` beyond that one `mod` line.

**Verified for planning (2026-12-04, then reverted):** the split was carried out as
described — `panels_tests.rs` fell to 407 lines / 8 tests, the new module was 378 lines /
9 tests, the two `--list` filters above matched those tests under
`ui::tests::options_menu_tests`, `repo_hygiene` failed with exactly the nine lines
quoted and passed after retagging, and `make check` exited 0. The code and
`docs/invariants.md` edits were then reverted, so this plan's only change is PLANS.md.

### Add the four reference captures the screenshots README still asks for (planned 2026-12-04 by the plan role)

**Why:** `winamp-screenshots/README.md` names four surfaces with no capture in
the directory: the skinned main menu (right-click on the main window), the
playlist context menu, the EQ preset load/save dialog, and the file info (ID3)
dialog. Every reference-comparison pass and every view test cites this
directory as ground truth; these four surfaces are the only ones a future plan
(context menu, preferences, media notes) cannot check a pixel against.

**Approach:** source the four captures from the archived Winamp documentation
(`media.winamp.com/screenshots` and its web.archive.org mirror, the same sources
the README already cites), save them with the directory's
`winamp-<version>-<surface>-<year>.<ext>` naming, and add a README paragraph
for each naming the source URL and what the capture shows, exactly as the
existing entries do.

**Files touched:** `winamp-screenshots/` (four images), `winamp-screenshots/README.md`.

**Acceptance:** the four files exist and open; the README's "Gaps still wanted"
sentence is replaced by the four sourced entries; no other file changes.

### Match the LCD analyzer to the reference capture's fine-grained spectrum (planned 2026-12-04 by the plan role)

**Why:** the reference analyzer in `winamp-screenshots/winamp-2.x-stack.png`
draws one-pixel-wide bars at one-pixel pitch across the analyzer field —
measured 2026-12-04: colored bar columns at x 25..89 on row y 54 with gaps of
1–3 px only where a column is silent, and the dotted background grid running to
x 102 — with white peak dashes above. Nostalgia draws ten fat bars
(`src/ui/views/now_playing/visualizer.rs`, `BAND_COUNT`-wide columns with
`LCD_VISUALIZER_BAR_GAP`), because `meter::spectrum_bands` computes only the ten
EQ-aligned bands. This is the largest remaining visible difference from the
base-skin capture.

**Approach:** compute a fine analyzer alongside the EQ bands: `SpectrumMeter`
already holds a `SPECTRUM_WINDOW`-sample window, so add a second output of
≈78 normalized log-spaced bins (one per analyzer column) next to the ten bands;
extend the `Spectrum` reply (`src/audio/meter.rs`) with a `bars` array and pass
it through the `AudioOutput::spectrum` seam unchanged in shape. In
`now_playing_visualizer_row`, drop the fixed bar width and gap and draw one
pixel-wide column per bin, reusing `visualizer_bar_segments` for the
green→yellow→red height coloring and the existing 1 px peak markers. Keep the
ten EQ bands for anything that reads them today.

**Files touched:** `src/audio/meter.rs`, `src/audio.rs` (seam doc),
`src/ui/views/now_playing/visualizer.rs`, its tests, `docs/invariants.md`
retags if the `## Preview spectrum` bullets name changed tests.

**Acceptance:** a meter test drives a sine at a known frequency and asserts the
expected analyzer bin lights while its neighbours stay low; the view test draws
the row and counts ≈78 one-pixel columns instead of ten; the click-to-toggle
behavior and peak-marker rules are unchanged; `make check` passes.

### Sort menu with per-field keys and descending order (planned 2026-12-04 by the plan role)

**Why:** the Sort button runs exactly one sort — case-insensitive alphabetical
by rendered text (`handlers/browse/ordering.rs::sort_browse` →
`BrowseList::sort_rows_by`) — and the only other orders are Reverse (Ctrl+R)
and Randomize (Ctrl+Shift+R). Winamp 2.x's playlist Sort menu offers ascending
and descending sorts by title, artist, album, track number, and length; a
library of thousands of songs is unsortable by anything but display text today.

**Approach:** make the Sort button open a SORT panel (the `modal_overlay` +
`panel_column` pattern from `src/ui/views/modal.rs`, an `OptionsRow`-style
selection list like the OPTIONS overlay) whose rows depend on the showing
level: song lists offer Title, Artist, Album, Track #, Length; album lists
Title, Artist, Year; artist/playlist/group lists Name; plus an
Ascending/Descending pair. Publish `Message::SortChoice { field, descending }`;
the handler keeps the per-level match in `handlers/browse/ordering.rs` and
builds the key function per field (`Song` already carries `album`,
`track_number`, `duration_ms`; `Album` carries `year`). For descending, reverse
the order vector inside `reorder_with` rather than chaining `reverse_rows`, so
the composed permutation `restore_library_order` inverts stays one step.

**Files touched:** `src/ui/message.rs`, `src/ui/handlers/browse/ordering.rs`,
`src/ui/views/browse.rs` (button opens the panel), a new sort panel in
`src/ui/views/`, its tests, `docs/usage.md`.

**Acceptance:** choosing Length on a songs list reorders rows by
`duration_ms` (test seeds three songs out of length order); Descending on
Title is the exact reverse of Ascending; the epoch bump still rejects a press
rendered before the sort; Escape/backdrop closes the panel without reordering;
`make check` passes.

### Browse-row right-click context menu (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's playlist answers a right-click with its menu (Add, Load,
Save, Sort, Shuffle, etc.); Nostalgia's rows are plain `Button`s
(`src/ui/views/browse/rows.rs::row_button`) and respond only to left-click, so
every list operation is reachable only through the always-visible button row.
iced 0.14's `MouseArea` already carries `on_right_press`
(`iced_widget-0.14.2/src/mouse_area.rs:68`).

**Approach:** wrap each row's `Button` in a `MouseArea` publishing
`Message::BrowseRowContext { epoch, position }` on right press (the epoch guard
rejects a stale row exactly like selection does). The handler selects the row
and opens a context panel (`modal_overlay` pattern) whose rows map to existing
messages: Open (the row's normal selection/play), Remove (the existing
`Message::Delete` path), Clear (the `remove_all_rows` path in
`src/ui/browse/ordering.rs`), Sort (opens the Sort panel above), Save list
(`Message::ToggleSaveList`), Reload (`Message::ReloadLibrary`). Level-irrelevant
rows (Remove on the Artists list) are omitted per level. Escape, the backdrop,
and any menu row close it.

**Files touched:** `src/ui/views/browse/rows.rs`, `src/ui/message.rs`,
`src/ui/handlers/browse/` (new context arm), the context panel in
`src/ui/views/`, its tests, `docs/usage.md`.

**Acceptance:** a right press on a song row publishes `BrowseRowContext` with
the row's epoch and position and draws the panel with Open/Remove/Clear/Sort/
Save list/Reload; a right press on an artist row omits Remove; Escape closes
without side effects; `make check` passes.

### Play a URL (Add URL) (planned 2026-12-04 by the plan role)

**Why:** the audio worker already downloads and decodes any https preview URL,
so the machinery for Winamp 2.x's internet-radio/stream playback exists; only
the entry point is missing. Users cannot play anything the library does not
name.

**Approach:** add a `Play URL...` row to the OPTIONS overlay opening a naming-
panel-style text input (`views::modal::NamingPanel` pattern). Submitting
publishes `Message::PlayUrl(url)`; the handler validates through the existing
seam (`apple_music::validation::ensure_preview_url_is_valid` — https, no
internal host) and calls the `AudioOutput::play` seam directly, recording a
synthetic current track (`url:<url>`) in `AppState` and a `KnownTrack` titled
with the URL so the LCD and window title name it. Part 2: live streams — the
preview path buffers the whole body under `MAX_PREVIEW_BYTES`
(`src/audio/preview.rs:38`), which ends a never-ending stream; add a streaming
decode path (`rodio::Decoder` over the response reader) used when the response
has no `Content-Length`, so Shoutcast-style streams play.

**Files touched:** `src/ui/message.rs`, `src/ui/views/options.rs`,
`src/ui/handlers/playback/` (new url arm), `src/apple_music/playback/`
(new `play_url`), `src/audio/preview.rs` (Part 2), tests, `docs/usage.md`.

**Acceptance:** a submitted `https://` URL reaches `AudioOutput::play` (test
fake records it); an `http://` or internal-host URL is rejected with the same
report wording as an invalid preview URL; the LCD names the URL as the current
track; Part 2: a chunked test stream plays without waiting for EOF;
`make check` passes.

### Re-authenticate without a restart after an auth failure (planned 2026-12-04 by the plan role)

**Why:** `AppleMusicErrorKind::Auth` (`src/music_error.rs:46`) already names the
recovery as "signing in again", but the sign-in flow runs only at boot
(`apple_music::init_service`); when the user token expires mid-run every fetch
fails with a report and the only recovery is quitting. The failure report is
plain text (`views::browse::rows::text::browse_placeholder`), so it cannot even
offer the way out.

**Approach:** when a `*LoadFailed` arm carries the `Auth` kind, render a
`Sign in again` button under the placeholder (the placeholder path already
takes the caller's wording; add an optional button). The button publishes
`Message::SignInAgain`: the handler runs `music_kit_auth::authorize` on a named
thread (`threads::spawn_named`, the pattern the timer threads use) with the
service's developer token, pipes the result back through a channel
subscription, and on success calls the existing `store_session`
(`src/apple_music.rs:304`) and refetches the showing level. A second in-flight
sign-in is a no-op while one is pending.

**Files touched:** `src/apple_music.rs` (re-expose the sign-in run),
`src/ui/message.rs`, `src/ui/handlers/browse/` (failed-report arm),
`src/ui/views/browse/rows.rs`, `src/ui/subscriptions/`, tests, `docs/usage.md`.

**Acceptance:** an `Auth`-kind failure draws the button; pressing it with a
fake authorize that yields a session stores it and refetches (test asserts the
follow-up fetch runs and the rows render); a non-`Auth` failure draws no
button; `make check` passes.

### Offline browse cache (planned 2026-12-04 by the plan role)

**Why:** every browse level refetches from Apple Music on every launch, so a
run with a dead network or expired token shows only error reports even though
the library's shape is stable. The library model types already derive
`Serialize`/`Deserialize` (`src/library.rs`), so a cache is one file away.

**Approach:** after each successful `*Loaded` arm, write that level's rows as
JSON to a cache file beside the settings file (derive the path from the
`FileStore`'s resolved settings path; `NOSTALGIA_SETTINGS_PATH` moves the cache
with it; when no path resolves, skip the cache like the settings writer does).
On a `*LoadFailed`, when the cache holds rows for that level, serve them
through the existing `BrowseList::store` path and append a
`browse_placeholder` note line ("cached library — not refreshed") so the user
never mistakes stale rows for live ones. Writes go through the existing
`settings::atomic_write` seam.

**Files touched:** `src/settings/file_store.rs` (cache path), a new
`src/settings/cache.rs` (read/write rows per level), `src/ui/handlers/browse/`
(loaded/failed arms), tests, `docs/usage.md`.

**Acceptance:** a successful artists fetch writes the cache; a later failed
fetch (injected transport error) renders the cached rows plus the note line;
with no cache the failure report is unchanged; a corrupt cache file falls back
to the report; `make check` passes.

### Catalog search alongside library search (planned 2026-12-04 by the plan role)

**Why:** the search box only queries the user's library
(`RestLibrary::search_library`, `/v1/me/library/search`, `src/apple_music/rest.rs:318`),
so a song the user does not own is invisible. Apple's catalog endpoint
(`/v1/catalog/{store}/search`) returns the same song resources with playable
`previews`, so catalog hits play through the existing preview path.

**Approach:** add `RestLibrary::search_catalog(storefront, query)` reusing
`parse_search_envelope` and `into_song`; take the storefront from the user
token's JWT payload claim `storefront` (base64url-decode the middle segment —
`src/music_kit_auth.rs` already inspects the JWT shape at
`jwt_shape_problem`; a token without the claim reports a clear failure). UI:
a `Search catalog` button beside the search box's Clear button publishes the
same submitted-query path against the catalog endpoint; results replace the
songs buffer exactly like a library search (`fetch_at_top`/`fetch_level`).

**Files touched:** `src/apple_music/rest.rs`, `src/apple_music/rest/wire.rs`
(reuse), `src/music_kit_auth.rs` (claim decode), `src/ui/handlers/browse/search.rs`,
`src/ui/views/browse.rs`, tests, `docs/usage.md`.

**Acceptance:** with an injected transport fake, the catalog button issues
`/v1/catalog/us/search?term=…&types=songs` (storefront from a seeded token) and
renders the rows; a token without a storefront claim reports the failure
through the placeholder path; library search is unchanged; `make check` passes.

### Create a server playlist from Save list when signed in (planned 2026-12-04 by the plan role)

**Why:** Save list writes only to the settings file (`user_playlist=` lines),
so a saved list never reaches the user's Apple Music library. The REST layer is
read-only today — every method is a GET — while Apple's library playlist
endpoints accept `POST /v1/me/library/playlists`.

**Approach:** Part 1: give `rest/transport.rs` a POST verb (same signing, same
body caps) and add `RestLibrary::create_playlist(session, name, song_ids)`
building the `attributes.name` + `relationships.tracks.data` body; test through
the injected transport fake. Part 2: after `save_list_submitted` commits the
local save, when a session exists also POST the list and report the outcome on
the panel's line (the saved list stays local either way); a created playlist
appears in the Playlists level on Reload. Note: the POST needs a developer
token signed with the `u3` scope; a pre-signed `APPLE_MUSIC_DEVELOPER_TOKEN`
without it answers 401, which the `Auth` kind already reports as "sign in
again" — the plan reports that failure verbatim rather than retrying.

**Files touched:** `src/apple_music/rest/transport.rs`, `src/apple_music/rest.rs`,
`src/apple_music/rest/wire.rs`, `src/ui/handlers/save_list.rs`, tests,
`docs/usage.md`.

**Acceptance:** the fake transport sees one POST with the name and id list and
the panel reports success; a 401 fake reports the auth failure and the local
save still stands; signed-out runs issue no POST; `make check` passes.

### Resume position across restarts (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 6, now planned at the user's request. A
relaunch always restarts a preview at zero; the position poll already reads the
backend's position every tick, and the settings file already persists
per-song-shaped lines (`note-`-style keys are planned below; `recently_played=`
shows the id-list pattern).

**Approach:** persist `resume-<song-id>=<seconds>` for the current track on
each settings persist (skip under one second and at the preview's end), parsed
by `settings/text.rs` into an `AppState` field. In the play path
(`src/apple_music/playback/play.rs`), after the backend starts a preview whose
id carries a saved position, issue the existing `AudioOutput::seek_to` seam to
it once and clear the line when the preview plays to its end naturally.

**Files touched:** `src/settings.rs`, `src/settings/text.rs`, `src/state.rs`,
`src/apple_music/playback/play.rs`, `src/ui/player/persist.rs`, tests,
`docs/usage.md`.

**Acceptance:** a saved `resume-song-1=12` line makes the next play of
`song-1` call `seek_to(12s)` on the fake backend exactly once; a natural end
clears the line; a fresh play (no line) seeks nothing; `make check` passes.

### Gapless preview advance (planned 2026-12-04 by the plan role)

**Why:** every advance pays a full download-and-decode gap: `handle_play`
(`src/audio/player/worker.rs:388`) fetches the URL after the previous preview
ends, so Next and the auto-advance both stall in silence. rodio 0.22's
`Player::append` (`rodio-0.22.2/src/player.rs:104`) queues a source on the live
player, and the preview cache (`preview::PreviewCache`) already holds bodies.

**Approach:** add `Command::Preload(url)` to the worker: download and decode
through the existing `download_and_decode_cached` path and hold the decoded
source. The UI issues Preload right after a `TrackPlayed` commit with the
successor's preview URL (`forward_track_id` in
`src/ui/handlers/playback/stepping.rs` already names it). On the next advance,
`Play` finds a matching preload and `append`s it to the live player instead of
stopping and swapping; a superseded or mismatched preload is dropped like a
superseded play. Gapless across separate AAC preview files is not sample-exact,
but the download/decode gap disappears.

**Files touched:** `src/audio/player/worker.rs`, `src/audio/player/rodio_player.rs`
(`WorkerPlayer::append`), `src/audio.rs` (seam `preload`),
`src/ui/handlers/playback/stepping.rs`, tests.

**Acceptance:** with a fake backend, playing A then advancing issues Preload(B)
after A commits and the advance appends B without a Stop; a Preload the user
superseded (Next twice) is dropped and the second advance downloads normally;
`make check` passes.

### Title formatting string (planned 2026-12-04 by the plan role)

**Why:** the window title (`src/ui/player/presentation.rs::window_title`) and
the LCD marquee both hardcode `<number><artist> - <title>`; Winamp 2.x lets the
user name the title pattern (`%a %t` style) in Preferences.

**Approach:** settings line `title_format=` with tokens `%a` artist, `%t`
title, `%n` track number, `%l` formatted length, `%%` literal percent; the
default (no line) reproduces today's exact strings. One formatter function in
`src/ui/player/presentation.rs` feeds both `window_title` and the marquee label
path; an unknown token renders verbatim rather than failing.

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
`src/ui/player/presentation.rs`, `src/ui/player.rs` (carry the format), tests,
`docs/usage.md`.

**Acceptance:** `title_format=%t [%l]` renders the window title and marquee
from the tokens; no line keeps the current strings byte-for-byte (existing
`window_tests` still pass); `make check` passes.

### Media notes (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x stores a per-song note (the ID3 comment) and shows it in
the file info dialog; Nostalgia's File info panel is read-only and Apple's
metadata cannot carry a user note, so the note has nowhere to live.

**Approach:** settings lines `note-<song-id>=<one line>` (the writer already
flattens line breaks; `Settings` gains a `BTreeMap<String, String>` and
`settings/text.rs` parses/renders the lines like `eq_custom_preset=`). The
File info overlay (`src/ui/views/file_info.rs::view_file_info_overlay`) takes
an optional note and draws a `Notes:` line when present, plus an `Edit note`
button opening the naming-panel text input; submitting publishes
`Message::SaveNote(id, text)` (empty text deletes the line).

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
`src/ui/views/file_info.rs`, `src/ui/handlers/` (file-info arm), `src/ui/message.rs`,
tests, `docs/usage.md`.

**Acceptance:** saving a note for the current track draws the `Notes:` line in
File info and persists it through a settings round-trip; empty text removes it;
a song with no note draws no line and no stale note; `make check` passes.

### Preferences panel (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's Options menu opens a real Preferences dialog; Nostalgia's
OPTIONS overlay only flips booleans, so every non-toggle setting (title format,
fade length, output device) has no surface. This panel is the host for the
title-format plan and the natural home for the two settings that have no
control today.

**Approach:** a transient PREFERENCES overlay (`modal_overlay` + the OPTIONS
selection-list pattern) opened by an OPTIONS row `Preferences...`. Part 1:
rows for the title-format text input (the `title_format=` plan above) and fade
out length (`fade_out_secs=`, replacing the fixed `FADE_OUT_TICKS`/
`FADE_OUT_MS` in `src/ui/player.rs` and `handlers/playback/fade.rs` as the
source of truth). Part 2: an output-device pick — enumerate through the cpal
re-export (`rodio::cpal`, `rodio-0.22.2/src/lib.rs:186`;
`output_devices()` at `cpal-0.17.3/src/traits.rs:83`), persist
`audio_device=<name>`, and add `Command::SetDevice(name)` to the worker, which
reopens the sink via `DeviceSinkBuilder::with_device`
(`rodio-0.22.2/src/stream.rs:270`) and re-installs the current preview.

**Files touched:** `src/ui/views/` (new preferences panel), `src/ui/message.rs`,
`src/ui/handlers/window.rs` (options selection), `src/settings*`,
`src/ui/handlers/playback/fade.rs`, `src/audio/player/worker.rs`, tests,
`docs/usage.md`.

**Acceptance:** the OPTIONS row opens the panel; the fade row changes the fade
length the next Shift+Stop uses; Part 2: picking a device (fake enumeration)
issues `SetDevice` and the fake worker records the reopen; Escape closes;
`make check` passes.

### Configurable keymap (planned 2026-12-04 by the plan role)

**Why:** `src/ui/shortcuts.rs` hardcodes the classic Winamp table; a user on a
layout where those keys collide has no way to move a binding. (OS-level global
hotkeys — keys while the window is unfocused — need a platform key-grabber
dependency and stay out of reach; iced's media keys already work while the
window has focus.)

**Approach:** settings lines `key-<action>=<keysym>` for the actions
`message_for` maps (transport, seek, browse sort/move, panel toggles); a
`Keymap` struct built at boot from `Settings` defaults to today's table and
`shortcuts::message_for` consults it instead of the literal match arms. A
malformed or duplicate keysym line falls back to that action's default like a
bad settings value does elsewhere.

**Files touched:** `src/settings.rs`, `src/settings/text.rs`,
`src/ui/shortcuts.rs`, `src/ui/player.rs`, tests, `docs/usage.md`.

**Acceptance:** `key-next=` (empty) unbinds Next; `key-next=j` makes `j`
publish `NextTrack` and `N` stop answering; defaults unchanged when no lines
exist; `make check` passes.

### Oscilloscope visualizer mode (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 3, now planned at the user's request. The
LCD strip shows only the spectrum; Winamp 2.x's analyzer surface cycles
spectrum and oscilloscope. `SpectrumMeter::recorded()`
(`src/audio/meter.rs:102`) already keeps the raw window, so the samples exist.

**Approach:** extend the spectrum reply with a decimated waveform (one
normalized sample per analyzer column, reusing the fine-analyzer width from the
analyzer plan); the visualizer row's click becomes a three-state cycle
spectrum → oscilloscope → hidden (`Message::CycleVisualizerMode` replacing the
toggle's role on the row; the strip's `V` letter keeps show/hide). Draw the
waveform as 1 px columns around the field's midline in the LCD green. Persist
the mode as `visualizer_mode=spectrum|scope|off` (replacing the
`visualizer_visible=` boolean's role, with a parse fallback from the old line).

**Files touched:** `src/audio/meter.rs`, `src/audio.rs`,
`src/ui/views/now_playing/visualizer.rs`, `src/ui/message.rs`,
`src/ui/handlers/window.rs`, `src/settings*`, tests, `docs/usage.md`.

**Acceptance:** one click cycles spectrum→scope→hidden→spectrum (view tests
assert the drawn shape per mode); the scope draws the seeded waveform's
columns; the persisted mode restores at boot; `make check` passes.

### CLI remote control of a running instance (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's second `winamp.exe` invocation drives the running player
(`/PLAY`, `/NEXT`, …); Nostalgia's CLI answers only `--version`/`--help`
(`src/cli.rs`) and a second instance just opens a second player.

**Approach:** the running instance listens on a Unix socket at
`$XDG_RUNTIME_DIR/nostalgia.sock` (fallback: beside the settings file; skip
with one stderr line when no path resolves) on a named thread
(`threads::spawn_named`), accepting one-line commands — `play`, `pause`,
`stop`, `next`, `prev`, `next-album`, `prev-album`, `shade`, `unshade`,
`volume <0-100>` — and piping them to `Message`s through a channel
subscription (the timer-thread pattern in `src/ui/subscriptions/`). A second
invocation with a command flag connects, sends one line, and exits 0 (1 when
no instance answers). Update the hygiene pin: `src/repo_hygiene.rs:66-73`
asserts the README's flag claims against `["--version", "--help"]` — extend
that list and the README/`docs/usage.md` flag prose in the same change.

**Files touched:** `src/cli.rs`, a new `src/ipc.rs`, `src/ui/subscriptions/`,
`src/ui/player.rs`, `src/repo_hygiene.rs`, `README.md`, `docs/usage.md`, tests.

**Acceptance:** `ipc` unit tests cover the line grammar (each command maps to
its `Message`, garbage is refused); a socket round-trip test sends `next` and
the channel yields the mapped message; `nostalgia --next` with no listener
exits 1; the hygiene test and README agree on the flag list; `make check`
passes.

### Album artwork (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 4, now planned at the user's request.
Apple's song and album resources carry `attributes.artwork.url` (a templated
`{w}x{h}` JPEG URL), but `rest/wire.rs`'s `Attributes` struct has no artwork
field and the model has nowhere to put one, so no surface can show cover art.

**Approach:** Part 1 (model + wire): add `Artwork { url, width, height }` to
the wire `Attributes`, map it in `into_song`/`into_album` into a new
`artwork_url: Option<String>` on `Song`/`Album` (`#[serde(default)]`, the
placeholder replaced with a fixed `300x300bb.jpg`); sample-library songs gain
the field as `None`. Part 2 (fetch + display): a small `src/artwork.rs` module
fetching through the bounded `http::read_capped_body` seam with an in-memory
cache keyed by URL; enable iced's `image` feature (this adds the `image` crate
as a dependency — the one new dependency this plan needs) and draw the cover
in the File info panel beside the metadata lines. Part 3 (optional, only if
the panel pass looks thin): the LCD thumbnail — skip unless asked.

**Files touched:** `src/apple_music/rest/wire.rs`,
`src/apple_music/rest/wire/mapping.rs`, `src/library.rs`, `Cargo.toml`,
a new `src/artwork.rs`, `src/ui/views/file_info.rs`, tests.

**Acceptance:** a wire fixture with an artwork URL lands in `Song::artwork_url`
with the placeholder resolved; a payload without artwork deserializes to
`None`; the File info test draws the image element when a fake fetch answers;
`make check` passes.

### Album library order (planned 2026-12-04 by the plan role)

**Why:** parked QUESTIONS.md option 5 — the user never named the desired
order, and the parked entry itself says "needs a named order". All Albums and
Albums-by-artist render whatever sequence the server returns, which is not
stable across responses. This plan picks the boring default; if the user names
another order, change the comparator and nothing else.

**Approach:** sort `RestLibrary::get_all_albums` (`src/apple_music/rest.rs:202`)
after mapping by `(title, artist)` case-insensitively — the same key the Sort
button uses — and leave Albums-by-artist in the server's track-listing order
(it is already an album-level sequence the user browses chronologically).
Document the choice in `docs/usage.md`.

**Files touched:** `src/apple_music/rest.rs`, its tests, `docs/usage.md`.

**Acceptance:** a fixture fed out of order comes back title-sorted; the
Recently Added level keeps its newest-first order untouched; `make check`
passes.

### Playlist editor as an independent window (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x's playlist editor is its own window (the
`winamp-2.x-stack.png` capture's bottom 116 rows); Nostalgia docks the library
panel inside the single main window, so `PL` trades main-window height instead
of opening the second surface the reference shows. iced 0.14 supports this:
`window::open(settings) -> (Id, Task<Id>)`, `close`, `resize`, and the
`open_events`/`close_events`/`resize_events`/`close_requests` subscriptions
(`iced_runtime-0.14.0/src/window.rs:227-309`).

**Approach:** Part 1 (plumbing): carry a second `iced::window::Id` on
`WinampPlayer`, route `view` by window id (the Program builder's closures
already receive it — `iced_program-0.14.0/src/lib.rs:124`), and keep the main
window's tree as-is. Part 2 (surface): the playlist window draws the
`play1_list.bmp` chrome geometry from the base-skin capture — title band, the
browse list, the footer transport — and `PL` opens/closes it instead of
toggling the docked panel; the docked panel stays available while unopened.
Part 3 (persistence): `playlist_window=on|off` plus a position line restored
through the existing `launch_position` clamp.

**Files touched:** `src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/screen/`,
`src/ui/views/` (playlist chrome), `src/ui/handlers/window.rs`, `src/settings*`,
tests, `docs/usage.md`.

**Acceptance:** Part 1: the update loop routes a message tagged to the second
id without touching main-window state; Part 2: `PL` publishes the open task and
the playlist window's tree contains the browse list and footer transport
(null-renderer test); Part 3: a saved `playlist_window=on` opens both windows
at boot; `make check` passes.

### Visualization window (planned 2026-12-04 by the plan role)

**Why:** Winamp 2.x runs its visualization in a separate window (fullscreen on
double-click); Nostalgia's only visualizer is the 15 px LCD strip, so the
analyzer can never be more than ten-ish rows tall. This plan builds directly on
the multi-window plumbing of the playlist-window plan.

**Approach:** Part 1: a third window id on `WinampPlayer`, opened from an
OPTIONS row `Visualization`, sized 480×270, drawing the fine analyzer (from the
analyzer plan) or the oscilloscope waveform (from that plan) scaled to the
field, driven by the same spectrum poll subscription. Part 2: double-click
toggles fullscreen through `iced::window::change_mode`
(`Fullscreen { transparent: false }`); Escape leaves it. Part 3: persist
`visualization_window=on|off`.

**Files touched:** `src/ui/mod.rs`, `src/ui/player.rs`, `src/ui/views/`
(visualization view), `src/ui/message.rs`, `src/settings*`, tests.

**Acceptance:** the OPTIONS row opens the window and its tree draws the
analyzer columns scaled to 480×270; a double press publishes the fullscreen
mode change; the spectrum poll runs only while the window is open;
`make check` passes.

### Skins: load a .wsz skin pack (planned 2026-12-04 by the plan role)

**Why:** skins are Winamp 2.x's defining feature and the one surface where
Nostalgia has nothing: every color and bevel is hardcoded in `src/ui/theme.rs`
and `src/ui/bevel.rs` for the base skin. A `.wsz` is a zip of 8bpp indexed
BMPs (`main.bmp`, `eq.bmp`, `play1_list.bmp`) with a fixed region table.

**Approach:** Part 1 (loader seam): a `src/skin.rs` module that opens a `.wsz`
(zip container — add the `zip` crate, the one new dependency; Winamp's BMPs
are uncompressed 8bpp indexed, so decode them in std) and exposes the named
regions (`c_main`, `c_titlebar`, `c_titleres`, `c_text1`–`c_text3`, `c_button`,
`c_led`, `c_led_bg`, `c_trackbar`, `c_slider`, `c_exbutton`, `c_shade`) as
pixel buffers; a malformed pack reports through the existing error-report
style. Part 2 (theme): map the regions into the `theme.rs`/`bevel.rs` builders
so panel faces, buttons, and text colors paint from the loaded skin, with the
base skin as the fallback when no pack is set. Part 3 (picker): a Preferences
row + settings `skin=<path>`, loaded at boot, one stderr line on failure.

**Files touched:** a new `src/skin.rs` (+ tests), `Cargo.toml`,
`src/ui/theme.rs`, `src/ui/bevel.rs`, `src/ui/views/`, `src/settings*`,
`docs/usage.md`.

**Acceptance:** a fixture `.wsz` (built in-test from raw BMP bytes) parses and
its `c_main` region colors a panel style; a corrupt zip falls back to the base
skin with the report line; the base-skin tests stay green with no `skin=` line;
`make check` passes.

## Done
