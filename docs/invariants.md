# Invariants

Project guarantees that bugs have had to reconstruct, one section per subsystem. Each section
states the guarantee, names the code that enforces it, and names the tests that fail if it is
removed. When a change alters a guarantee, update its section in the same commit. A section
reconstructed from a bug fix cites the `BUGS-FIXED.md` entry it was reconstructed from.

**How to use.** Before reconstructing an invariant that a fix's `unclear-invariant` validation
gap names, read this file for the matching subsystem section — it already states the guarantee,
the enforcing code, and the tests that pin it. When a fix's gap is `unclear-invariant`, or a
change alters a guarantee that has a section here, update that section in the same commit, or add
a new section when none fits. Every `**Pinned by.**` list uses one convention throughout: one
bullet per test, reading `- `test_name` (in `path`)`, where `path` is the repository file whose
source defines that test — there is no default module to inherit, and a bare name with no path or
a path that does not define the name is a stale pin. The scan test
`every_pinned_by_entry_names_a_test_its_file_defines` in `src/repo_hygiene/invariants.rs` fails the check on
exactly that, so a rename, move, or deletion of a pinned test breaks the build until this file is
updated in the same commit. Every `## ` section must carry one of those lists: a
section that names its pins in prose is invisible to that scan, so
`every_invariant_section_has_a_pinned_by_list` in the same file fails on it.
`BUGS.md`'s header points here for the tag. For a UI geometry or
label-reflow bug, lay the real tree out through the test-only `src/ui/layout_capture/` harness,
which returns each drawn text fragment's absolute bounds and the root size; do not reconstruct a
per-test capture operation.

## Browse hierarchy

**Guarantee.** Artists is the top browse level. Every level below it has a Back action that steps
exactly one level up, and Back never falls through to the wrong level:

- Albums → Artists.
- Songs → Albums when the songs were opened from an artist's album list.
- Songs → Artists when the songs were loaded by `Play artist`.
- Songs → All Albums when the songs were opened from the All Albums list.
- Songs → Recently Added when the songs were opened from the Recently Added list.
- Songs → Playlists when the songs were opened from a playlist.
- Songs → Genres when the songs were opened from a genre.
- Songs → Years when the songs were opened from a year.
- Songs → Composers when the songs were opened from a composer.
- All Songs → Artists.
- All Albums → Artists.
- Recently Added → Artists.
- Recently Played → Artists.
- Playlists → Artists.
- Genres → Artists.
- Years → Artists.
- Composers → Artists.
- An active search's result list → Artists, not the album the search was issued from.

Artists itself has no level above it, so Back there is a no-op (and the Back button is not shown).
A plain or Shift-held Backspace key press is the keyboard route to the same single-step Back
action, and is likewise a no-op at Artists; the focused `Search library` box's `TextInput`
captures it for editing, as it does Enter for `SearchSubmitted`.

Every level also offers Reload. Reload clears an active search, returns the browse view to
Artists, and refetches the artists list through the same clear-then-issue fetch path Retry uses,
so previous artists rows and any previous failure are dropped and the loading placeholder shows
until the reply lands; the reloaded list snaps to its first row. It leaves playback, the search
box's typed text, and the other browse buffers (Songs, All Songs, All Albums, Genres, Playlists) alone.
`Message::LoadArtists` keeps its boot behavior and does not change the current browse level;
the startup sign-in's refetch goes through `Message::SessionReady` (see `## Settings
persistence`). A plain or Shift-held F5 key press takes the same `Message::ReloadLibrary`
path as the Reload button, so it performs the same refresh; Ctrl/Alt/Logo chords with F5 stay
unbound. The eight root-list buttons on Artists also have a remote route: the `view <name>`
command maps to the button's own `Message::Show*`, so a remote press opens that list exactly as
the button does, and an unknown name is refused before it reaches the player (see `## Command
line`).

Back keeps the row the child was opened from selected in the parent list and scrolls only far
enough to reveal it. A parent that had been sorted, reversed, shuffled, or row-moved returns to
library order with that row selected at its restored position; Back from a search, and Back with no
parent row selected, still snap the parent to its first row.

**Enforced by.** The `Message::Back` handler — `browse::lists::back` in `src/ui/handlers/browse/lists.rs`,
routed from the `update` dispatch table in `src/ui/mod.rs` — checks `search_active` first, then
matches on `current_view` and `songs_origin` to pick the one level up. `views::can_go_back` in
`src/ui/views/browse.rs` (re-exported by `src/ui/views/mod.rs`) decides whether the Back button is
shown; it returns false only for `CurrentView::Artists`. `shortcuts::message_for` in
`src/ui/shortcuts.rs` maps Backspace to `Message::Back`, after its Control/Alt/Logo chord guard.
`SongsOrigin::Artist`, set by `browse::selection::play_selected_artist` in
`src/ui/handlers/browse/selection/artists.rs`, is the origin that maps that play back to Artists.
`BrowseList::restore_library_order` in `src/ui/browse/ordering.rs` remaps the selected index through
the pending permutation and returns the row to reveal, which `back` passes to
`scroll::reveal_browse_row` in `src/ui/handlers/browse/scroll.rs`; it falls back to
`scroll::scroll_browse_to_top` when the restore returns `None` or the call is a search exit.
`browse::lists::reload_library` in `src/ui/handlers/browse/lists.rs`, routed from `Message::ReloadLibrary`,
clears the search flag and view and calls `fetch_at_top(fetch::load_artists(player))`;
`views::browse::view_reload_button` in `src/ui/views/browse/controls.rs` is pushed into the nav row by
`views::view_browse_nav_buttons`. `shortcuts::classic::shortcut` in `src/ui/shortcuts/classic.rs` maps F5 to
`Message::ReloadLibrary` after its Control/Alt/Logo chord guard.

**Pinned by.**
- `back_from_albums_returns_to_artists` (in `src/ui/tests/browse_navigation_tests.rs`)
- `back_from_songs_returns_to_albums` (in `src/ui/tests/browse_navigation_tests.rs`)
- `play_artist_loads_every_album_song_in_order_and_plays_the_first` (in `src/ui/tests/browse_play_add_tests.rs`)
- `back_from_artists_is_a_noop` (in `src/ui/tests/browse_navigation_tests.rs`)
- `back_from_all_songs_returns_to_the_artists_list` (in `src/ui/tests/flat_lists_tests.rs`)
- `back_from_all_albums_returns_to_the_artists_list` (in `src/ui/tests/flat_lists_tests.rs`)
- `back_from_playlists_returns_to_the_artists_list` (in `src/ui/tests/flat_lists_tests.rs`)
- `playlist_selected_in_playlists_loads_its_songs_and_back_returns_to_playlists` (in `src/ui/tests/flat_lists_tests.rs`)
- `back_from_genres_returns_to_the_artists_list` (in `src/ui/tests/genres_tests.rs`)
- `genre_selected_shows_that_genres_songs_and_back_returns_to_genres` (in `src/ui/tests/genres_tests.rs`)
- `a_stale_genre_press_does_nothing` (in `src/ui/tests/genres_tests.rs`)
- `a_track_selected_in_a_genre_plays_it` (in `src/ui/tests/genres_tests.rs`)
- `genres_loaded_stores_rows_with_song_count_labels` (in `src/ui/tests/genres_tests.rs`)
- `sort_reorders_genres_by_name` (in `src/ui/tests/sort_tests.rs`)
- `back_from_years_returns_to_the_artists_list` (in `src/ui/tests/years_tests.rs`)
- `year_selected_shows_that_years_songs_and_back_returns_to_years` (in `src/ui/tests/years_tests.rs`)
- `a_stale_year_press_does_nothing` (in `src/ui/tests/years_tests.rs`)
- `years_loaded_stores_rows_with_song_count_labels` (in `src/ui/tests/years_tests.rs`)
- `show_years_fetches_and_switches_view` (in `src/ui/tests/years_tests.rs`)
- `show_years_clears_an_active_search` (in `src/ui/tests/years_tests.rs`)
- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)
- `sort_reorders_years_by_name` (in `src/ui/tests/sort_tests.rs`)
- `groups_are_ordered_oldest_first_with_songs_in_library_order` (in `src/ui/years.rs`)
- `missing_years_form_a_last_unknown_group` (in `src/ui/years.rs`)
- `back_from_composers_returns_to_the_artists_list` (in `src/ui/tests/composers_tests.rs`)
- `composer_selected_shows_that_composers_songs_and_back_returns_to_composers` (in `src/ui/tests/composers_tests.rs`)
- `a_stale_composer_press_does_nothing` (in `src/ui/tests/composers_tests.rs`)
- `composers_loaded_stores_rows_with_song_count_labels` (in `src/ui/tests/composers_tests.rs`)
- `show_composers_fetches_and_switches_view` (in `src/ui/tests/composers_tests.rs`)
- `show_composers_clears_an_active_search` (in `src/ui/tests/composers_tests.rs`)
- `sort_reorders_composers_by_name` (in `src/ui/tests/sort_tests.rs`)
- `names_compare_case_insensitively_and_trim` (in `src/ui/composers.rs`)
- `blank_composers_form_a_last_unknown_group` (in `src/ui/composers.rs`)
- `groups_are_ordered_by_name_not_first_appearance` (in `src/ui/composers.rs`)
- `album_selected_in_all_albums_loads_its_songs_and_back_returns_to_all_albums` (in `src/ui/tests/flat_lists_tests.rs`)
- `back_leaves_an_active_search_for_the_artists_list` (in `src/ui/tests/search_tests.rs`)
- `back_reveals_the_parent_row_the_child_was_opened_from` (in `src/ui/tests/scroll_tests.rs`)
- `back_from_a_search_still_snaps_to_the_top` (in `src/ui/tests/scroll_tests.rs`)
- `back_without_a_parent_selection_still_snaps_to_the_top` (in `src/ui/tests/scroll_tests.rs`)
- `back_after_a_sorted_parent_selects_the_row_that_was_opened` (in `src/ui/tests/sort_menu_tests.rs`)
- `restore_library_order_keeps_the_selected_row_selected` (in `src/ui/browse/tests.rs`)
- `backspace_steps_back_from_albums` (in `src/ui/tests/shortcuts_tests.rs`)
- `reload_library_returns_to_artists_and_refetches_them` (in `src/ui/tests/flat_lists_tests.rs`)
- `f5_reloads_the_library_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `reload_button_is_shown_on_every_browse_level` (in `src/ui/tests/screen_tests.rs`)
- `remote_view_command_switches_to_each_root_view` (in `src/ui/tests/flat_lists_tests.rs`)
- `browse_nav_buttons_place_reload_beside_sort` (in `src/ui/tests/screen_tests.rs`)
- `message_for_maps_backspace_to_back` (in `src/ui/shortcuts/tests.rs`)
- `message_for_maps_f5_to_reload` (in `src/ui/shortcuts/tests.rs`)
- `shortcut_ignores_chord_modifiers` (in `src/ui/shortcuts/tests.rs`)
- `back_button_is_available_only_below_the_artist_list` (in `src/ui/views/tests/browse.rs`)

**History.** Reconstructed from "Browse view can only move forward — no way back from
Albums/Songs, a dead end" in `BUGS-FIXED.md`. The All Songs, All Albums, Playlists, and Genres
levels were added later and are covered here too. Reload was added to refresh the artists list without
restarting the app; F5 later became its keyboard route.

## Search focus

**Guarantee.** Ctrl+F, with or without Shift, from any normal-mode browse level moves keyboard
focus to the `Search library` box without submitting a search. Focusing changes no browse view,
list rows or order, selection, typed query, search-active flag, or playback state; typing into the
focused box edits the query exactly as a click does. Plain F and the Alt+F and Logo+F chords stay
unbound, and every other Control chord except the player's own (Ctrl+Z, Ctrl+B, Ctrl+R,
Ctrl+Shift+R, Ctrl+Shift+1, Ctrl+P, Ctrl+J, Ctrl+W, Ctrl+A, Ctrl+T, Ctrl+V, Ctrl+Shift+Delete,
Ctrl+Up, Ctrl+Down, Ctrl+S, Ctrl+D, and Ctrl+F1) remains the window manager's. Shade mode builds no
search box, so Ctrl+F there is a no-op.

**Enforced by.** `views::browse::BROWSE_SEARCH_ID` in `src/ui/views/browse/controls.rs`, passed as the `id`
argument of `views::chrome_text_input` (the shared text-input builder in `src/ui/views/mod.rs`,
which applies it with `.id(..)`) by `views::browse::view_search_box` (used by the re-exported
`views::browse::view_search_row`), gives the text input a stable focus target.
`Message::FocusSearch` in `src/ui/message.rs` is routed by `src/ui/mod.rs` to
`browse::search::focus_search` in `src/ui/handlers/browse/search.rs`, which returns
`iced::widget::operation::focus(BROWSE_SEARCH_ID)` and mutates no player state.
`shortcuts::classic::shortcut` in `src/ui/shortcuts/classic.rs` claims a Control-held `f` before its
Control/Alt/Logo chord guard, while leaving Alt+F and Logo+F to the window manager.

**Pinned by.**
- `ctrl_f_focuses_the_search_box_and_changes_no_browse_state` (in `src/ui/tests/search_tests.rs`)
- `ctrl_f_is_a_noop_in_shade_mode` (in `src/ui/tests/search_tests.rs`)
- `message_for_maps_ctrl_f_to_focus_search` (in `src/ui/shortcuts/tests.rs`)
- `view_search_box_registers_its_focus_id` (in `src/ui/views/tests/browse.rs`)

**History.** Added with the Ctrl+F keyboard affordance for the library search box.

## Library search clearing

**Guarantee.** A `Clear` button beside the `Search library` box on every normal-mode browse
level empties the typed query. With no search showing it changes only the box text: no browse
rows, view, selection, search-active flag, playback, fetch, or scroll change. While a search is
showing it leaves the search exactly as Back does — it empties the query, deactivates the search,
returns to the Artists view, restores the artists list's library order, and snaps the browse list
to its top — while leaving the search-result rows in the songs buffer and scheduling no fetch or
playback. Shade mode builds no search row, so it has no Clear button. The remote `clear-search`
command delivers the same `Message::ClearSearch`, so it is the Clear button's behavior, not a
reimplementation of it.

**Enforced by.** `Message::ClearSearch` in `src/ui/message.rs` is routed by `src/ui/mod.rs` to
`browse::search::clear_search` in `src/ui/handlers/browse/search.rs`; that handler empties
`search_query` and,
only while `search_active` is set, delegates to `handlers::browse::lists::back`, which is what makes the
active case identical to the Back button. `views::browse::view_clear_search_button` renders the
button and `views::browse::view_search_row` places it after the search box; `view_search_row` is
re-exported by `src/ui/views/mod.rs`, and the view tests import the button and box builders from
`views::browse` directly. `src/ui/screen/library.rs` builds that row where the bare search box used to sit.
The remote `clear-search` command maps to the same `Message::ClearSearch` in
`src/ipc/protocol/dispatch.rs`.

**Pinned by.**
- `clear_search_without_an_active_search_clears_only_the_query` (in `src/ui/tests/search_tests.rs`)
- `clear_search_with_an_empty_query_schedules_no_work` (in `src/ui/tests/search_tests.rs`)
- `clear_search_while_a_search_is_active_returns_to_artists_and_clears_the_query` (in `src/ui/tests/search_tests.rs`)
- `remote_clear_search_while_a_search_is_active_matches_the_clear_button` (in `src/ui/tests/search_tests.rs`)
- `remote_clear_search_without_an_active_search_clears_only_the_query` (in `src/ui/tests/search_tests.rs`)
- `view_clear_search_button_constructs` (in `src/ui/views/tests/browse.rs`)
- `view_search_row_draws_clear_after_the_search_box` (in `src/ui/views/tests/browse.rs`)

**History.** Added the one-press way to empty the library search box, reusing Back for the
active-search case so the two affordances cannot drift apart.

## Library search matching

**Guarantee.** With no Apple Music session, a library search returns every sample-library song
for which each whitespace-separated word of the query appears case-insensitively in its title,
artist, album title, genre, composer, or release year (each word free to match a different field),
in library order. A query that matches none of those fields returns an empty list, and a blank query (empty
or only whitespace) is rejected with an error rather than answered, so empty input never reads as
"everything matches". With a session, the REST search service's results are returned unchanged.

**Enforced by.** `sample_songs_matching` in `src/apple_music/sample.rs` filters the ordered
library walk, keeping songs where every folded query word matches one of title, artist, genre, composer, release year, or album title (`song_matches_word`), using `sample_album_titles_by_id` to look up each song's
album title by its `album_id`. `AppleMusicService::search_songs` in `src/apple_music/browse.rs`
trims the query, rejects a blank one, and answers through the signed-in REST client or the sample
fallback.

**Pinned by.**
- `search_songs_matches_the_sample_library_by_title_or_artist` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_matches_the_sample_library_by_album_title` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_matches_the_sample_library_by_genre_or_composer` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_matches_the_sample_library_by_release_year` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_matches_every_word_across_fields` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_rejects_a_blank_query` (in `src/apple_music/tests/browse_sample_search.rs`)
- `search_songs_uses_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_search.rs`)

**History.** Added the album-title match so typing an album name the browse lists show finds
that album's songs offline. Added the genre and composer matches so typing a name the Genres and
Composers lists show finds its songs offline. Added the release-year match so typing a year the
Years list shows finds its songs offline. Matched each word separately so a query mixing fields,
like Winamp's Media Library search, finds its songs offline.

## Catalog search

**Guarantee.** A `Search catalog` button beside the `Search library` box submits the stored
query against Apple Music's catalog — the storefront the stored user token's `storefront` claim
names — through the same fetch path as a library search: the songs buffer is replaced, the view
switches to Songs, the list is marked a search's results, and the report for a failure lands on
the songs placeholder. A blank query is a no-op, exactly as a library submit is. Without a
session the query is rejected with a sign-in report and no sample-library rows are shown: the
catalog is not the sample library, so falling back would pass the user's own rows off as catalog
hits. A stored token whose payload carries no readable `storefront` claim is rejected before any
request, naming the claim.

**Enforced by.** `Message::CatalogSearchSubmitted` in `src/ui/message.rs` is routed by
`src/ui/mod.rs` to `browse::search::catalog_search_submitted` in
`src/ui/handlers/browse/search.rs`, which shares the blank-query guard, the view switch, the
search-active flag, and the clear-before-fetch submit body with the library submit through
`submit_search`. `views::browse::view_catalog_search_button` renders the button after the Clear
button in `view_search_row`. `AppleMusicService::search_catalog_songs` in
`src/apple_music/browse.rs` trims the query, rejects a blank one, requires a session, and reads
the storefront with `user_token_storefront` in `src/music_kit_auth/payload.rs`, which
first holds the user token to the three-segment base64url JWT shape, then
base64url-decodes its canonical padding-free payload segment and takes the
`storefront` claim (no new dependency). `rest::RestLibrary::search_catalog` in `src/apple_music/rest.rs` issues
`/v1/catalog/{storefront}/search?term=…&types=songs` and parses the songs under
`results.songs` through `wire`'s `parse_catalog_search_envelope`.

**Pinned by.**
- `search_catalog_names_the_storefront_and_maps_the_catalog_envelope` (in `src/apple_music/rest/tests/search.rs`)
- `search_catalog_returns_no_songs_when_the_results_carry_no_songs` (in `src/apple_music/rest/tests/search.rs`)
- `valid_catalog_json_that_is_not_the_search_envelope_names_the_search_envelope` (in `src/apple_music/rest/tests/search.rs`)
- `search_catalog_reports_a_transport_error_bare` (in `src/apple_music/rest/tests/search.rs`)
- `search_catalog_songs_queries_the_storefront_the_user_token_names` (in `src/apple_music/tests/browse_rest_search.rs`)
- `search_catalog_songs_fails_without_a_session_and_never_touches_the_transport` (in `src/apple_music/tests/browse_rest_search.rs`)
- `search_catalog_songs_fails_when_the_user_token_has_no_storefront_claim` (in `src/apple_music/tests/browse_rest_search.rs`)
- `search_catalog_songs_rejects_a_blank_query` (in `src/apple_music/tests/browse_sample_search.rs`)
- `catalog_search_submitted_replaces_the_songs_list_with_the_catalog_matches` (in `src/ui/tests/search_tests.rs`)
- `catalog_search_submitted_with_a_blank_query_is_a_no_op` (in `src/ui/tests/search_tests.rs`)
- `catalog_search_submitted_without_a_session_reports_the_sign_in_failure` (in `src/ui/tests/search_tests.rs`)
- `view_search_row_draws_the_catalog_button_after_the_clear_button` (in `src/ui/views/tests/browse.rs`)
- `view_catalog_search_button_constructs` (in `src/ui/views/tests/browse.rs`)
- `reads_the_storefront_claim_from_a_three_segment_token` (in `src/music_kit_auth/payload.rs`)
- `reports_a_missing_storefront_claim` (in `src/music_kit_auth/payload.rs`)
- `reports_a_blank_storefront_claim` (in `src/music_kit_auth/payload.rs`)
- `reports_a_payload_that_is_not_json` (in `src/music_kit_auth/payload.rs`)
- `reports_a_payload_outside_the_base64url_alphabet` (in `src/music_kit_auth/payload.rs`)
- `reports_a_payload_with_a_one_character_final_group` (in `src/music_kit_auth/payload.rs`)
- `reports_a_payload_with_nonzero_trailing_bits` (in `src/music_kit_auth/payload.rs`)
- `reports_a_token_without_a_payload_segment` (in `src/music_kit_auth/payload.rs`)
- `reports_a_token_with_the_wrong_number_of_segments` (in `src/music_kit_auth/payload.rs`)
- `decodes_multibyte_payload_bytes` (in `src/music_kit_auth/payload.rs`)

**History.** Added with the `Search catalog` button, so a song the library does not own can be
found and played through the catalog's previews.

## Browse selection

**Guarantee.** Each browse list owns at most one selected row, and only the selected row draws the
blue `theme::row_highlight()` bar; a single press on any artist, album, song, or playlist row
selects it without changing the view, playing a song, or scheduling a fetch. On a song-level list
a first press that selected a different row also starts a drag reorder (`WinampPlayer::row_drag`),
and in the Playlists view a first press that selected a different saved list's sentinel row while
the rows are in stored order starts one too; a drop, a cancel, or a stale-epoch message ends it —
see `## Browse row order`; a second press that opens the row starts no drag. Ordinary rows draw
green text and keep the hover/press faces of the flat playlist row. The playing track's row draws
white text, keeps its `▶` marker, and draws no bar unless it is also selected; a row that is both
playing and selected keeps the bar and stays identifiable by its `▶` prefix. Ctrl+Up and Ctrl+Down
step the keyboard selection bar one row up or down over the showing list and reveal the newly
selected row; the step reorders nothing, bumps no epoch, and is a no-op with nothing selected, at
the list's first or last row, or on a loading or failed list. The remote `select-row <row>` command
selects the showing list's one-based row without opening it, revealing it when it is off screen;
selecting the already-selected row leaves it selected and opens nothing, and a row past the list,
an empty list, or a loading or failed list is a no-op. Only a matching epoch and an in-range
index can select, so a press rendered from a replaced list is a no-op. A second press on the row
that is already selected, the `Open` button, or a plain or Shift-held Enter key press dispatches the
existing artist/album/track/playlist open action, so a double-click reaches the same drill-in or
playback on its second press; the remote `open-selected` command publishes the same message; with no
selected row, Enter is a no-op that schedules no fetch or playback task. The search box's own Enter
is captured by its `TextInput::on_submit` and remains `Message::SearchSubmitted` (the keyboard
subscription delivers a shortcut only when no widget captured its event, apart from Alt+O, which the
root `OptionsShortcut` wrapper discards before any focused input can edit a query), so Enter in the
box searches rather than opening a row. The selection is cleared whenever the rows are replaced,
cleared, failed, sorted, reversed, or shuffled, because the stored index then names a different
row; restoring library order instead keeps the row it named selected at its restored position.

**Enforced by.** `BrowseList::select_row` in `src/ui/browse.rs` validates the press through
`BrowseList::select` and records it, returning `Some(true)` only for the second press on the
selected row; `BrowseList::selected` exposes it to the view, and `BrowseList::move_selection`
implements the keyboard step with its no-op rules. `browse::selection::select_row` in
`src/ui/handlers/browse/selection/rows.rs` additionally starts `WinampPlayer::row_drag` on a
song-level first press that selected a different row, and in the Playlists view on a first press
that selected a different saved list's sentinel row while `BrowseList::in_library_order` holds
(see `## Browse row order`).
`shortcuts::classic::shortcut` maps Ctrl+Up and Ctrl+Down
(Shift held included) to `Message::MoveBrowseSelectionUp`/`MoveBrowseSelectionDown` while the plain
arrows keep the volume nudge and the Alt arrows the row moves, and the remote
`move-selection-up`/`move-selection-down` commands in `src/ipc/protocol/dispatch.rs` map to the same
two messages, so a remote press runs the same handler. `browse::selection::move_browse_selection` in
`src/ui/handlers/browse/selection/rows.rs` routes the two messages over the eleven views and schedules
`scroll::reveal_browse_row` only when the selection changed; `browse::selection::select_row_remote`
implements the remote `select-row` command through the same `ShowingList` trait, refusing a zero
row and a list with no loaded rows and scheduling only the reveal for a changed selection, and
`Command::SelectRow.message` maps it to `Message::SelectRowRemote`; the tests
`message_for_maps_ctrl_arrows_to_move_the_browse_selection` (`src/ui/shortcuts/tests.rs`),
`move_selection_keeps_the_selection_at_the_edges_and_on_no_selection` (`src/ui/browse/tests.rs`),
and the module `src/ui/tests/move_selection_tests.rs` pin the mapping, the step, the reveal, and the
no-op rules. `BrowseList::selected` is dropped by `replace_rows`, `clear`, and `fail` in
`src/ui/browse.rs`, and by `sort_rows_by_text`, `reverse_rows`, and `shuffle_rows` in
`src/ui/browse/ordering.rs`, which clear it with the rows or order they change.
`restore_library_order` instead maps the selected index through the pending permutation so the same
row stays selected at its restored position. `browse::selection::select_row` and `browse::selection::open_selected` in
`src/ui/handlers/browse/selection/rows.rs` route the two messages and share `selection::rows::open_row`, which
emits the existing `ArtistSelected`, `AlbumSelected`, `TrackSelected`, or `PlaylistSelected`
message; `shortcuts::message_for` maps a plain or Shift-held Enter key press to
`Message::OpenSelected`, and `Command::OpenSelected.message` maps the remote command to it.
`style::playlist_row_style` in `src/ui/style.rs` paints an ordinary row's green text over the flat
hover/press face ladder, and `views::browse::rows::browse_row_style` adds the selected bar and white
playing/selected text. `views::browse::rows::scrollable_list` (and the production
`scrollable_list_lazy`, which shares `scrollable_list_element` with it) puts
`Message::SelectRow { epoch, index }` on every row and applies that style to each one, and
`views::view_open_button` (re-exported by `src/ui/views/mod.rs`) builds the Open button.

**Pinned by.**
- `select_row_records_a_press_and_reports_the_second_one` (in `src/ui/browse/tests.rs`)
- `select_row_rejects_a_stale_epoch_or_out_of_range_index` (in `src/ui/browse/tests.rs`)
- `replacing_clearing_or_failing_rows_drops_the_selection` (in `src/ui/browse/tests.rs`)
- `restore_library_order_keeps_the_selected_row_selected` (in `src/ui/browse/tests.rs`)
- `a_single_row_press_selects_without_opening` (in `src/ui/tests/browse_navigation_tests.rs`)
- `a_second_press_on_the_selected_row_opens_it` (in `src/ui/tests/browse_navigation_tests.rs`)
- `open_selected_opens_the_selected_song` (in `src/ui/tests/browse_navigation_tests.rs`)
- `open_selected_with_nothing_selected_is_a_noop` (in `src/ui/tests/browse_navigation_tests.rs`)
- `enter_opens_the_selected_song` (in `src/ui/tests/shortcuts_tests.rs`)
- `replacing_or_sorting_rows_clears_the_selection` (in `src/ui/tests/browse_navigation_tests.rs`)
- `reverse_bumps_the_epoch_and_clears_the_selection` (in `src/ui/tests/reverse_tests.rs`)
- `randomize_bumps_the_epoch_clears_the_selection_and_keeps_every_row` (in `src/ui/tests/randomize_tests.rs`)
- `browse_open_button_sits_above_the_browse_list` (in `src/ui/tests/screen_tests.rs`)
- `message_for_maps_enter_to_open_selected` (in `src/ui/shortcuts/tests.rs`)
- `browse_row_style_keeps_playing_rows_unbarred_with_white_text` (in `src/ui/views/tests/browse.rs`)
- `browse_row_style_paints_only_the_selected_row_blue` (in `src/ui/views/tests/browse.rs`)
- `now_playing_bar_and_browse_action_buttons_construct` (in `src/ui/views/tests/browse.rs`)
- `remote_select_row_selects_the_numbered_row_without_opening` (in `src/ui/tests/select_row_tests.rs`)
- `remote_select_row_does_not_open_the_already_selected_row` (in `src/ui/tests/select_row_tests.rs`)
- `remote_select_row_beyond_the_rows_changes_nothing` (in `src/ui/tests/select_row_tests.rs`)
- `remote_select_row_reveals_the_selected_row` (in `src/ui/tests/select_row_tests.rs`)
- `browse_open_button_constructs` (in `src/ui/views/tests/browse.rs`)
- `browse_views_construct_over_the_loaded_library` (in `src/ui/views/tests/browse.rs`)
- `browse_views_construct_over_an_empty_list` (in `src/ui/views/tests/browse.rs`)
- `a_captured_mapped_shortcut_is_dropped_while_an_ignored_one_routes` (in `src/ui/tests/subscriptions_tests.rs`)

## Browse reply freshness

**Guarantee.** A fetched browse reply — success or failure — is stored only when no newer request
has been issued for that list and no newer session has been stored. A slow reply from an abandoned
request must not overwrite the newer list or record its error over it, and a reply issued before a
re-sign-in or sign-out must not store its rows or write them to the offline cache after the session
changed. That session-stale reply does not leave its list loading forever, though: the list whose
fetch it came from is failed with the session-changed report, so the panel says the session changed
and asks the user to reopen the list instead of showing "Loading…" with no reply coming. The
failure applies only while that list is still loading the request's generation, so a newer request
issued after the session change keeps its own loading state. A selection press likewise resolves a
row only while the list that rendered it is still current: a press that outlived its list is a
no-op.

**Enforced by.** Two checks on `RequestGeneration` in `src/ui/loading.rs` and `BrowseList` in
`src/ui/browse.rs`:

- `RequestGeneration::is_current` runs on iced's executor thread when the fetch result is mapped
  to a message; a superseded result maps to `Message::Ignored` instead of a `*Loaded`/`*LoadFailed`
  message (see `loading::fetch_into`).
- `BrowseList::is_current` re-checks the same request counter at the store on the UI thread, in
  the `Message::BrowseReply` handler (`browse::fetch::browse_reply` in
  `src/ui/handlers/browse/fetch/reply.rs`),
  closing the window where a navigation issues a newer request between the executor check and
  the store.
- `AppleMusicService::session_generation`/`session_is_current` in
  `src/apple_music/session.rs` count stored-session replacements: `store_session` and `sign_out`
  bump the generation, and both `loading::fetch_into` and the saved-list `resolve_into` in
  `src/ui/handlers/save_list/open.rs` capture it with the request generation and re-check it at
  mapping and at the store, before any `*Loaded` handler can write rows or the cache.
  `loading::fetch_into` maps a session-stale browse result to the list's own `*LoadFailed`
  variant carrying `SESSION_CHANGED_FETCH_REPORT`; `browse::fetch::browse_reply` sees the stale
  session stamp and calls `fail_session_changed_reply`, which clears only the list named by that
  variant through `BrowseList::fail_superseded_fetch` (loading on the same generation), never
  serving rows or the offline cache.
- Every saved-list Apple Music write reply — create, append, rename, resync, and cleanup delete —
  goes through `loading::session_query_into`, which captures the session generation when the task
  is built and maps a reply that lands after `store_session` or `sign_out` to `Message::Ignored`.
  A reply from the previous account therefore records no playlist id and schedules no cleanup
  under the next account's session.
- `BrowseList::select` rejects a selection whose epoch no longer matches the list's epoch (the
  list was replaced after the row rendered) or whose index no longer names a row.
  `store`/`store_with_row_text` bump the epoch on replacement; `clear` deliberately leaves it alone,
  so the replacing list's epoch still differs from the cleared one's. Selection messages carry the
  epoch of the list that rendered the pressed row.

**Pinned by.**
- `a_slow_stale_browse_reply_does_not_overwrite_the_newer_list` (in `src/ui/tests/stale_replies_tests.rs`)
- `a_slow_stale_browse_failure_does_not_overwrite_the_newer_list_or_error` (in `src/ui/tests/stale_replies_tests.rs`)
- `a_reply_superseded_between_the_mapper_and_update_is_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)
- `a_stale_songs_reply_superseded_before_update_is_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)
- `a_stale_albums_reply_superseded_before_update_is_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)
- `stale_flat_list_replies_superseded_before_update_are_not_stored` (in `src/ui/tests/stale_replies_tests.rs`)
- `a_browse_reply_mapped_after_a_session_replacement_clears_loading_without_storing` (in `src/ui/tests/session_changed_reply_tests.rs`)
- `a_session_changed_reply_does_not_clear_a_newer_request` (in `src/ui/tests/session_changed_reply_tests.rs`)
- `a_session_changed_reply_clears_the_list_its_variant_names` (in `src/ui/tests/session_changed_reply_tests.rs`)
- `a_saved_list_create_reply_mapped_after_a_session_replacement_is_ignored` (in `src/ui/tests/save_sync_replies_tests.rs`)
- `a_browse_reply_that_started_before_a_re_sign_in_cannot_write_its_rows_after_it_finishes` (in `src/ui/tests/browse_cache_tests.rs`)
- `storing_and_clearing_a_session_advance_the_session_generation` (in `src/apple_music/tests/threads_and_session.rs`)
- `selection_messages_with_a_stale_epoch_or_index_do_nothing` (in `src/ui/tests/browse_navigation_tests.rs`)

**History.** Reconstructed from "A browse reply is stored after a newer request was issued, so a
navigation shows the previous level's rows" in `BUGS-FIXED.md`.

## Offline browse cache

**Guarantee.** Every successful `*Loaded` browse fetch stores that level's rows in the offline
browse cache beside the settings file (a fetch whose rows the file already holds leaves the file
untouched, since it already carries them) (`browse-cache.json`, derived from the resolved settings
path, moved by `NOSTALGIA_SETTINGS_PATH`, and skipped entirely when no settings path resolves —
like the settings writer). When a level's `*LoadFailed` fetch arrives and the cache holds
non-empty rows for that level, the failure handler serves those rows through the level's ordinary
store path instead of clearing to the report, and appends the note `cached library — not
refreshed`, which the view appends to the list's footer, so stale rows are never mistaken for
live ones. An auth-kind report is kept on the list as well, beside the served rows, so the
`Sign in again` recovery stays reachable (see "REST auth failures"); every other report is
dropped by the serve. When the cache holds nothing usable for the level — no file, a corrupt file, or no
rows — the report behavior is unchanged: the buffer empties and the report is stored. The note is
dropped by every later store, clear, or fail, so a refreshed live list never keeps the stale
marker. Writes go through `settings::atomic_write`, so a crash mid-write leaves the previous
cache intact, and the write builds a missing settings directory (and every missing component
above it) owner-only, exactly like the settings save, because a first launch's boot fetch can
write the cache before the first save runs. Each write re-serializes only the level it replaces:
the first write on a cache reads the file once into an in-memory snapshot of the other levels'
raw JSON texts, and later writes splice those untouched texts back in, so a
one-row level update on a large library does not pay for every other level's rows on the update
thread: `BrowseCache::write_level` only queues the level on a named background writer, which
performs the read-merge-rename, the lock wait, and the file and directory syncs off iced's update
thread. A burst of updates for one level leaves only its newest rows queued; different levels
stay queued independently. A clear is queued on that same writer behind every write already
queued, so it publishes the empty file after them without making the update thread wait for a
wedged write; while any clear is queued, a cached read answers nothing, so a sign-in cannot serve
the previous account's rows from the file before the empty file lands. If the writer cannot take
the clear, it runs on the caller's thread as before. A write is never moved onto the caller when
the writer thread could not start or has since died: it is skipped, because that caller is iced's
update thread and a synchronous write there could freeze the player on a wedged filesystem. The
spawn refusal is reported when the cache is built, and a worker that died for any other reason
left its panic on stderr. A write job that panics is contained and reported instead of ending the
writer: the in-memory snapshot is dropped so the next update re-reads the file, and the jobs
queued behind it keep running, so a sign-in clear cannot be stranded with its pending-clear gate
raised for the rest of the process. A clear job that panics is contained too, and its write's
failure is reported by `cache_clear_panic_report`: the empty file was not published, so the
pending-clear gate stays raised and cached reads keep answering nothing rather than serving the
previous account's rows, while the writer keeps running so later updates are written instead of
being silently dropped with a dead worker's queue. A clear job whose empty-file write fails (or
whose location guard refuses it) reports the failure through `cache_clear_failure_report` and
returns false instead of changing the gate: the old rows may still be on disk, so cached reads stay
gated exactly as after a contained panic. The degraded cache is not silent; it is
best-effort, and a later launch's successful fetch repopulates the level. The launch flow, which runs before the UI
 exists, uses `clear_blocking` instead: it waits out queued writes, under a bounded flush, and
publishes the empty file before the flow starts. A flush that does not drain within its bound is
reported by `cache_writer_flush_timeout_report`; the clear is then skipped so it cannot publish the
empty file over a write still in flight, and the pending-clear gate stays raised. The whole launch
clear runs on a named helper thread and the launch waits at most `CLEAR_TIMEOUT` (10 seconds) for
it. A clear still running at that bound, a helper that
cannot start, or one that ends without finishing is reported by `cache_clear_stall_report`; each
of those, and a clear whose empty-file write failed (reported by `cache_clear_failure_report`),
returns false, leaves the pending-clear gate raised, and makes `init_service` skip the browser
flow instead of storing a new account's session beside rows the previous account may have cached;
the abandoned helper finishes the clear and lowers the gate whenever the filesystem call returns. Dropping the cache
waits a bounded time for the worker, reporting a writer
still wedged in a file operation instead of keeping the process alive. A re-fetched level whose typed rows fingerprinted to the value this process recorded for
its last successful publish, while the file still carries the snapshot's stamp, skips
serializing the level as well as the rewrite and its syncs — the common case for a re-fetched
browse level — so a warm cache pays neither the level's JSON rendering nor the whole file's
rewrite for an unchanged answer. A level whose snapshot was loaded from the file has no
fingerprint yet, so its first unchanged write serializes once to compare against the stored
text, skips the rewrite, and records the fingerprint for the next identical write; a changed
level serializes and publishes and records its new fingerprint. A write that fails drops the
snapshot, fingerprints included, so the next write re-reads the file instead of skipping
against text the file never took. The snapshot records the file's stamp (length, modification time, and, on Unix, inode,
which each atomic write's rename changes); if the file is present with another stamp before a
write, another process rewrote the cache (a second player keeps running when its remote-control
socket fails to bind) and the snapshot is re-read first, so that process's levels are kept. On
Unix the whole read-merge-rename also runs under an advisory lock on a sibling
`browse-cache.json.lock`, created owner-only and never followed through a symlink, so two
players writing at the same instant cannot each publish a snapshot that drops the other's level;
a lock still held after a bounded wait skips that update with a cache-specific report instead of
racing the holder; because the wait runs on the cache writer, it cannot block iced's update
thread. A file deleted after the snapshot was loaded
keeps the snapshot, so a removal does not lose the levels the process already stored. A clear is
therefore not a removal: it publishes an empty cache file under the same cross-process lock a
write takes, so another player that still holds the cleared levels in memory sees the changed
file stamp and reloads the empty file before its next write, and a write already in flight cannot
rename its older snapshot over the cleared file. A clear that cannot take the lock still
publishes the empty file (keeping the previous account's rows is the worse outcome) and reports
that the writer it could not wait for may restore the rows it already read. The cache
applies the settings save's two location guards before staging a write and before every read: a
settings directory owned by another account or writable by group or other accounts is refused,
and so is a `browse-cache.json` file or symlink owned by an account other than this process's
effective user (the regular file's owner is checked on the opened handle, since the directory
walk cannot see it). The directory and symlink refusals carry a cache-specific stderr report
that leaves the link's target untouched and names its paths through `report_path` in
`src/report_text.rs`, so a control character in the derived cache path cannot reach the terminal
raw; a write that must read an owner-refused file reports through `cache_read_failure_report`.
A link the owner created in a private directory is
still followed, but only through targets whose containing directory is private: a link into a
writable target directory is refused with the directory report, and a foreign link further along
the chain or an uninspectable target directory is refused with the OS-level cause
(`settings_link_target_directory_if_unsafe`, shared with the settings save; test
`a_cache_link_into_a_group_writable_target_directory_is_refused` in
`src/settings/cache/tests/location.rs`). Once the location passes those guards, the write sweeps the
hidden staging siblings a killed cache write left behind — only this cache file's own temp prefix,
only once they are older than the settings save's stale-temp age, so a write still in flight in
another process is left alone (`sweep_stale_temporaries`, shared with the settings save; test
`a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write` in
`src/settings/cache/tests/location.rs`). A write that would publish a merged file larger than the same 16 MiB read cap is refused
before the write: the previously cached text for that level is put back in the in-memory
snapshot, the file is left untouched, and the skip is reported with the level, the size it would
have reached, and the cap, so the cache never publishes a file its own reader would refuse and no
later write splices that unreadable level in. An existing file that cannot be read at all — over
the same cap, an unreadable file, or an I/O error — is not treated as an empty cache: the write
is skipped with a cache-specific report naming the file, the level, and the cause, leaving the
file unchanged so the levels it still holds are not dropped; only an absent file, or one that
parses as no JSON object, is rewritten from an empty snapshot. A write that fails for another
reason is reported with the level whose rows were being written, the OS error, and the
consequence — that level may keep its older cached rows — so a cache that stops refreshing is
diagnosable. `read_level` serves a level from the in-memory snapshot whenever that snapshot is
loaded and its file stamp still names the file on disk, and parses only that level's own text; a
level the current snapshot lacks reads as no cache. The snapshot lock is only tried, never waited
on, so a read cannot stall iced's update thread behind the writer's file write and sync. When the
snapshot cannot answer — not loaded, a read error, a busy lock, or a removed or rewritten file —
`read_level` reads the file itself, and that read stores the file's per-level raw JSON texts in
the snapshot when the lock is free, so a cache that has never written still reads the file once
for successive level opens and parses only each level's own text after the first. The whole read —
the snapshot's stamp check and, when needed, the file read — runs on a named helper thread that
the update thread waits on for at most `CACHE_READ_TIMEOUT` (5 seconds); a read still running at
the deadline serves no cached rows and is reported, and at most four abandoned helpers for one
cache file may remain blocked on the filesystem before another read of that cache is refused
immediately with a cache-specific report, so a wedged mount neither freezes iced's update thread
indefinitely nor accumulates one thread per failed fetch. The count belongs to the cache (shared
by its clones), not the process, so a wedged file cannot spend another cache's read capacity. Every actual file
read by `read_level` or by each read `write_level` does to load or reload the file's existing
levels applies the same guards and goes through one bounded regular-file reader: the file is
opened nonblocking and
must be a regular file on the opened handle, and both its reported and actual lengths are capped
at 16 MiB, because the read path runs on iced's update thread, and a FIFO or device planted at
the cache path (which a legacy group-writable directory allows, and which can outlive a later
`chmod 700`) must neither block that thread nor be read into memory. The directory check runs
even when the cache file does not exist yet, so a writable directory cannot be raced in between
that check and the open; a refused read serves no cached rows and leaves the link and its target
alone. The cached Playlists rows
hold the library's own playlists alone (the saved
sentinel rows are not cached rows), and derived display data the model types mark `#[serde(skip)]`
(album counts, album running times) read back zeroed, with the serving store recomposing the
labels from that shape. Every browser sign-in flow clears the cache
before the flow starts: the flow can end in a different `MusicKit` account than the file's rows
came from, and a fetch that fails after signing in as another account would otherwise serve them
as that account's library. That covers the panel's flow
(`handlers::browse::sign_in::sign_in_again`, the `Sign in`/`Sign in again` rows) and the startup
flow `apple_music::init_service` runs when no usable saved token exists, which opens the browser
before `init_ui` attaches the cache. The panel flow clears again when it finishes successfully
(`sign_in_again_finished`): the previous session stays stored while the browser waits, so a fetch
that lands during the flow writes its rows back after the press-time clear, and those rows belong
to the account that was signed in when the fetch started. A reply that started before the flow is
bound to the session generation it was issued under, so one that lands after the finished flow
stored the next session is not stored: its list is failed with the session-changed report instead,
and neither its rows nor the cache are touched, even when its list was not among the levels the
finished flow refetches. The finished flow also drops the rows already stored in the shared child
buffers and returns a showing child level (`Albums`, `Songs`) or an active search to Artists:
those rows were loaded under the previous account, and `session_ready` refetches only the artists
and root flat lists. Reopening a level fetches it under the fresh session. A sign-out
(`handlers::preferences::sign_out`) clears the cache for the same reason: a signed-out fetch that
fails — the catalog search, which needs a session and has no sample fallback — must report the
missing sign-in rather than serve the account that just signed out. The remote `clear-cache`
command (`handlers::browse::clear_cache`) runs the same clear on demand, without signing out: a
user who wants the stale rows gone — after fixing the network, or when `cached library — not
refreshed` rows are in the way — empties the cache while keeping the session, and the rows on
screen stay until the next fetch replaces them. The same command also clears both cover-art
tiers — the `artwork-cache.bin` disk file and the in-memory `artwork::ArtworkCache` — so the one
command clears every persistent cache the player keeps (see `## Artwork disk cache`). The startup
saved-token reseed does not
clear: it stores the
session the saved token names, so the cache belongs to the same account. A launch with
`APPLE_MUSIC_DEVELOPER_TOKEN` unset or blank starts no flow and keeps the cache too.

**Enforced by.** `crate::settings::cache::BrowseCache` in `src/settings/cache/mod.rs` (the JSON map
read/rewrite and the bounded regular-file read in `read_cache_file` in
`src/settings/cache/read.rs`, best-effort on both sides;
the clear in `src/settings/cache/clear.rs` that drops the in-memory snapshot and publishes an empty guarded file under the
cache lock; and the clear-specific lock-failure report, which names the file and the rows an
un-waited writer may restore;
the owner-only tree build and the directory-privacy and foreign-symlink refusals in
`src/settings/cache/safety.rs`, which call `FileStore`'s `create_owner_only_dir`,
`settings_directory_is_private`, `settings_symlink_is_foreign`, and
`settings_link_target_directory_if_unsafe` and report through
`unsafe_cache_dir_report` and `foreign_cache_symlink_report` in `src/settings/cache/reports.rs`,
along with a generic write failure by `cache_write_failure_report`, an unreadable existing file by
`cache_read_failure_report`, a clear failure by
`cache_clear_failure_report`, an oversized write by
`cache_oversized_write_report`, and a lock failure by `cache_lock_failure_report`; and the advisory lock by `CacheLock::acquire` in
`src/settings/cache/lock.rs`, which opens and polls through `crate::flock` in `src/flock.rs`) and `FileStore::cache_path` in
`src/settings/file_store/mod.rs` (the path derivation). The `*Loaded` handlers in
`src/ui/handlers/browse/fetch.rs` call `BrowseCache::write_level` after storing; the
`*LoadFailed` handlers in `src/ui/handlers/browse/fetch/failures.rs` call
`fail_serving_cache`, which reads the level and either serves it
through the same store closure the success handler uses — setting `BrowseList::note` in
`src/ui/browse.rs` — or calls `BrowseList::fail` as before. `handlers::browse::sign_in::sign_in_again`
calls `BrowseCache::clear` before starting the panel's flow, and
`sign_in_again_finished` calls it again on `Ok` before the refetch; `handlers::preferences::sign_out`
calls it before reloading the sample library, so a signed-out failure cannot serve the account that
just signed out; the cache's writer
queue (`src/settings/cache/writer.rs`) runs the file work, including the panel flow's queued
clear, and contains a panicking write or clear so the jobs behind it still run; the launch flow uses `clear_blocking`, which runs the wait and the empty-file write on a named helper, waits at most
`CLEAR_TIMEOUT` for it, reports a stall through `cache_clear_stall_report`, and permits
`apple_music::init_service` to start the browser only after the clear finished. `apple_music::init_service` builds the
cache beside the environment's settings path and `init_service_with` clears it before starting the
startup browser flow (or skips that flow when the clear did not finish). `init_ui` in `src/ui/mod.rs`
attaches the cache to the player beside the settings store; `WinampPlayer::new` leaves it
disabled, which makes every write and cached serve a no-op. The view reads the note through
text::`with_cache_note` in `src/ui/views/browse/rows/text.rs`, appended to each level's footer.

**Pinned by.**
- `a_loaded_artists_fetch_writes_the_cache_and_a_later_failure_serves_it` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_failure_without_usable_cache_keeps_the_report` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_successful_load_after_a_cached_serve_clears_the_note` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_cached_playlists_serve_carries_no_saved_sentinel_rows` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_cached_serve_appends_the_note_to_the_list_footer` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_cached_serve_keeps_an_auth_failure_report_and_offers_sign_in_again` (in `src/ui/tests/browse_cache_tests.rs`)
- `each_failure_level_serves_its_own_cached_rows` (in `src/ui/tests/browse_cache_tests.rs`)
- `replacing_or_clearing_or_failing_a_list_drops_the_cache_note` (in `src/ui/browse/tests.rs`)
- `a_written_level_reads_back_through_the_same_key` (in `src/settings/cache/tests.rs`)
- `clear_empties_the_file_and_the_in_memory_levels` (in `src/settings/cache/tests/clear.rs`)
- `a_clear_invalidates_another_players_in_memory_snapshot` (in `src/settings/cache/tests/clear.rs`)
- `a_clear_waits_for_the_cache_lock_before_publishing` (in `src/settings/cache/tests/clear.rs`)
- `a_startup_clear_that_stalls_is_bounded_and_keeps_cached_reads_off` (in `src/settings/cache/tests/clear.rs`)
- `a_startup_clear_that_finishes_publishes_the_empty_file` (in `src/settings/cache/tests/clear.rs`)
- `a_startup_clear_that_ends_without_finishing_stays_gated_and_reports_it` (in `src/settings/cache/tests/clear.rs`)
- `a_startup_clear_whose_write_fails_stays_gated_and_returns_false` (in `src/settings/cache/tests/clear.rs`)
- `a_queued_clear_returns_while_the_worker_is_blocked_and_reads_no_rows` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_queued_write_returns_before_the_worker_can_take_a_held_cache_lock` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_queued_write_returns_while_its_worker_stays_inside_the_file_write` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_burst_for_one_level_queues_only_its_newest_rows_and_keeps_other_levels` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_cache_without_a_writer_skips_cache_updates_without_blocking_the_caller` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_cache_without_a_writer_still_clears_on_the_calling_thread` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_panicking_cache_write_does_not_strand_a_queued_clear` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_panicking_cache_clear_keeps_the_writer_running_and_reads_gated` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_queued_clear_whose_write_fails_keeps_reads_gated` (in `src/settings/cache/tests/writer_queue.rs`)
- `cache_writer_spawn_failure_report_names_the_cause_and_the_calling_thread` (in `src/settings/cache/tests/report_text.rs`)
- `cache_writer_close_timeout_report_names_the_bound_and_the_lost_levels` (in `src/settings/cache/tests/report_text.rs`)
- `cache_writer_flush_timeout_report_names_the_bound_and_the_skipped_clear` (in `src/settings/cache/tests/report_text.rs`)
- `dropping_a_wedged_cache_writer_returns_at_its_bound` (in `src/settings/cache/tests/writer_queue.rs`)
- `a_flush_past_a_wedged_cache_write_returns_false_at_its_bound` (in `src/settings/cache/tests/writer_queue.rs`)
- `cache_clear_lock_failure_report_names_the_file_the_cost_and_the_still_clear` (in `src/settings/cache/tests/report_text.rs`)
- `a_sign_in_flow_drops_the_previous_accounts_cached_rows` (in `src/ui/tests/browse_cache_tests.rs`)
- `signing_out_drops_the_previous_accounts_cached_rows` (in `src/ui/tests/browse_cache_tests.rs`)
- `remote_clear_cache_drops_the_cached_rows_and_a_later_failure_serves_nothing` (in `src/ui/tests/browse_cache_tests.rs`)
- `remote_clear_cache_without_a_settings_path_changes_nothing` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_rows_cached` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_finished_re_sign_in_drops_a_showing_child_level_and_returns_to_artists` (in `src/ui/tests/sign_in_tests.rs`)
- `the_startup_browser_flow_drops_the_cached_rows_before_it_starts` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `a_startup_cache_clear_that_does_not_finish_skips_the_browser_flow` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `a_reused_saved_sign_in_keeps_the_cached_rows` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `a_corrupt_cache_file_reads_as_no_cache_and_is_rewritten_on_the_next_write` (in `src/settings/cache/tests.rs`)
- `read_level_serves_a_written_level_without_rereading_the_file` (in `src/settings/cache/tests.rs`)
- `a_first_write_preserves_another_levels_raw_text` (in `src/settings/cache/tests.rs`)
- `a_cold_cache_reads_the_file_once_for_successive_levels` (in `src/settings/cache/tests.rs`)
- `a_read_after_another_cache_rewrote_the_file_serves_the_new_rows` (in `src/settings/cache/tests.rs`)
- `read_level_refuses_a_cache_file_larger_than_the_cap` (in `src/settings/cache/tests/read_guards.rs`)
- `understated_cache_lengths_still_enforce_the_read_cap` (in `src/settings/cache/tests/read_guards.rs`)
- `a_write_over_the_read_cap_is_refused_and_keeps_the_previous_file` (in `src/settings/cache/tests.rs`)
- `a_write_over_an_unreadable_cache_file_keeps_the_levels_it_holds` (in `src/settings/cache/tests.rs`)
- `cache_read_failure_report_names_the_file_the_level_and_the_kept_file` (in `src/settings/cache/tests.rs`)
- `cache_oversized_write_report_names_the_size_the_cap_and_the_loss` (in `src/settings/cache/tests/report_text.rs`)
- `read_level_refuses_a_non_regular_cache_file_without_blocking` (in `src/settings/cache/tests/read_guards.rs`)
- `a_cache_file_owned_by_another_account_is_refused` (in `src/settings/cache/tests/read_guards.rs`)
- `read_level_abandons_a_stalled_read_and_refuses_another_when_the_cap_is_spent` (in `src/settings/cache/tests/read_guards.rs`)
- `a_stalled_read_does_not_spend_another_caches_read_cap` (in `src/settings/cache/tests/read_guards.rs`)
- `a_first_launch_cache_write_creates_the_settings_tree_owner_only` (in `src/settings/cache/tests/location.rs`)
- `a_cache_write_sweeps_a_stale_temp_left_by_a_killed_write` (in `src/settings/cache/tests/location.rs`)
- `a_group_writable_settings_directory_refuses_a_planted_cache_symlink` (in `src/settings/cache/tests/location.rs`)
- `a_group_writable_settings_directory_refuses_a_planted_cache_symlink_on_read` (in `src/settings/cache/tests/location.rs`)
- `a_cache_symlink_its_owner_created_in_a_private_directory_is_still_followed` (in `src/settings/cache/tests/location.rs`)
- `a_cache_link_into_a_group_writable_target_directory_is_refused` (in `src/settings/cache/tests/location.rs`)
- `unsafe_cache_dir_report_names_the_directory_and_the_recovery` (in `src/settings/cache/tests/report_text.rs`)
- `foreign_cache_symlink_report_names_the_link_and_the_recovery` (in `src/settings/cache/tests/report_text.rs`)
- `cache_write_failure_report_names_the_level_the_error_and_the_loss` (in `src/settings/cache/tests/report_text.rs`)
- `cache_write_failure_report_escapes_terminal_controls_in_the_path` (in `src/settings/cache/tests/report_text.rs`)
- `writing_one_level_preserves_the_others` (in `src/settings/cache/tests.rs`)
- `a_later_write_keeps_the_levels_an_earlier_write_stored` (in `src/settings/cache/tests.rs`)
- `an_unchanged_level_does_not_rewrite_the_cache` (in `src/settings/cache/tests.rs`)
- `an_unchanged_level_is_not_serialized_again_after_a_reload` (in `src/settings/cache/tests.rs`)
- `an_unchanged_level_is_rewritten_when_the_file_is_gone` (in `src/settings/cache/tests.rs`)
- `a_failed_write_is_retried_for_the_same_level` (in `src/settings/cache/tests.rs`)
- `a_write_after_another_cache_rewrote_the_file_keeps_its_levels` (in `src/settings/cache/tests.rs`)
- `a_write_racing_another_cache_keeps_both_levels` (in `src/settings/cache/tests.rs`)
- `open_lock_file_creates_an_owner_only_file` (in `src/flock.rs`)
- `open_lock_file_refuses_a_symlink_planted_at_the_lock_path` (in `src/flock.rs`)
- `lock_exclusively_waits_out_a_holder_that_releases` (in `src/flock.rs`)
- `lock_exclusively_times_out_naming_the_holder_and_the_lock` (in `src/flock.rs`)
- `a_disabled_cache_reads_and_writes_nothing` (in `src/settings/cache/tests/location.rs`)
- `the_cache_file_sits_beside_the_settings_file_and_carries_every_level` (in `src/settings/cache/tests.rs`)
- `the_cache_path_follows_the_settings_path_or_is_disabled` (in `src/settings/cache/tests/location.rs`)
- `the_file_store_names_the_cache_file_beside_the_settings_file` (in `src/settings/cache/tests/location.rs`)

## Signed-out Recently Played

**Guarantee.** While no MusicKit session is stored, the Recently Played button shows the songs
whose plays committed while no session was stored, newest first, numbered like every other song
list, refreshed on every reopen. A play committed while a session was stored never enters this
list or the `recently_played=` line: it belongs to that account's own Recently Played reply, so a
sign-out (or a later account) cannot see the previous account's listening history. This holds by
the session generation the play was issued under, not the session stored when its completion lands:
a play issued while signed in and completed after a sign-out is still an account play, and a play
issued signed out and completed after a sign-in is not local history either; with nothing
played yet — and after a relaunch until the saved list's restore
answers — it shows the service seam's sample stand-in instead, and the answer restates a
showing Recently Played list from the restored rows (a boot fetch's reply that lands afterwards
is superseded and dropped). A committed play whose track is
absent from the showing list feeds the play history only. A fetch issued for the list the signed-out
store replaced cannot overwrite the played rows when its reply lands later. The list is persisted in the settings
file, one `recently_played=` line of ids newest first, written only when non-empty; a blank,
whitespace-only, or empty-token line leaves the field and the other lines alone, and repeated
valid lines replace the field. The parse keeps only the newest 512 ids of the line and stops
splitting past them, so a corrupted overlong line (a hand-edited file, a repeated-id tail) seeds
at most 512 ids instead of as many as the 1 MiB read cap allows: the clone the player makes of
the seed on every message and the one-at-a-time boot resolve stay bounded. 512 sits above the
100-row cap the restore applies, and a save composes the player's own plays ahead of the seed (a
mid-restore save's rows first, then the seed ids they do not already name), so the trim never
drops an id the player's playing wrote; a later save writes only the kept ids, shrinking the
line. An id carrying a `\r` or `\n` is written flattened to spaces,
keeping the line-based file whole (the play seams have no naming panel to refuse at). A relaunch restores it: with no stored session and a non-empty
seed, the boot resolves each saved id through the read-only `resolve_songs` (in save order, the
reply's rows lining up with the ids) and records only the answerable rows through the same
`record` the play path uses — the cap and replay dedupe apply during the merge, and a play that
committed while the restore was in flight keeps its row and its newest position, whether or not
the saved list named it: the restore reply re-records every play recorded since the boot
on top of the walk's answer, so a mid-restore play is not dropped below the restored rows. A relaunch with
a stored session restores nothing, because the view fetches the service's own list; a sign-in
racing the restore drops the restored rows and keeps the fetch. An id the launch cannot answer
is dropped from the list at the next save, exactly like a saved playlist's stale id (and a
restore whose every id went unanswerable stores nothing, so the seed keeps saving nothing too
and the view falls back to the sample stand-in until a play commits). The seed holds snapshot
parity until the restore answers, so the boot's persist rewrites nothing: a persisted line
cannot be erased by any pre-answer save — even when a play commits while the resolve is still
in flight, that save composes the seed's rows underneath the play's instead of writing the
plays alone. `PlayHistory` (Shuffle's
Previous) and `current_track=` (the last-played track) are separate: neither is touched by this
restore, and once a session is stored any later sign-in path drops the restored rows.

**Enforced by.** `transport::PlayedSongs::record` keeps one row per song id with the play
history's `HISTORY_LIMIT` cap;
`transport::PlayedSongs::restore` walks the saved-reply rows oldest first through `record`, so
replays dedupe and the cap holds mid-restore;
`handlers::playback::begin_play` captures `AppleMusicService::session_generation` into
`WinampPlayer::play_session_generation` when the play is issued, and
`handlers::playback::track_played`'s committed arm records only a track the showing list names,
only while no session is stored, and only while that captured generation is still current;
`handlers::playback::resolve::resolve_recently_played` resolves the seed only when no session is stored
and the seed is non-empty, and never re-issues at `session_ready`;
`handlers::playback::resolve::recently_played_resolved` skips a restore whose session generation
changed under it — a sign-in, even one signed out again before the reply — and
re-records the mid-restore plays on top of the walk's answer (the resolve is the only
non-live writer of the rows, so the rows standing before the reply are exactly the plays
committed since the boot), and restates a showing Recently Played list from the restored rows
with a newer request generation, so a boot fetch's reply cannot overwrite them;
`WinampPlayer::recently_played_seeded` feeds `persist_settings_if_changed` when the rows are
empty (seed parity); while `recently_played_restore_pending` stands — set at the resolve's
issue, cleared whatever the reply holds — that persist composes the seed's rows underneath
the mid-flight plays' ids (the composition the reply reproduces when every seed id still
answers), so no pre-answer persist erases the saved line; and afterwards the persist carries
`PlayedSongs::newest_first_ids`;
`handlers::browse::lists::show_recently_played` stores the run's rows (clear-then-store, epoch
bumped, any in-flight request superseded) when the service holds no session and the list is
non-empty, and fetches otherwise.

**Pinned by.**
- `played_songs_recording_a_song_again_moves_its_row_newest` (in `src/ui/transport/recently_played.rs`)
- `played_songs_drops_the_oldest_past_the_limit` (in `src/ui/transport/recently_played.rs`)
- `played_songs_newest_first_lists_rows_most_recent_first` (in `src/ui/transport/recently_played.rs`)
- `played_songs_newest_first_ids_lists_rows_newest_first` (in `src/ui/transport/recently_played.rs`)
- `played_songs_restore_records_oldest_first_and_dedupes_replays` (in `src/ui/transport/recently_played.rs`)
- `played_songs_restore_keeps_a_play_committed_mid_restore_newest` (in `src/ui/transport/recently_played.rs`)
- `played_songs_restore_honors_the_history_limit` (in `src/ui/transport/recently_played.rs`)
- `recently_played_resolved_keeps_a_play_committed_mid_restore_newest` (in `src/ui/tests/recently_played_tests.rs`)
- `a_signed_in_play_is_not_recorded_in_the_signed_out_history` (in `src/ui/tests/recently_played_tests.rs`)
- `a_play_issued_signed_in_is_not_recorded_after_it_finishes_signed_out` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_line_round_trips_and_skips_the_malformed_values` (in `src/settings/tests/tolerant_parsing.rs`)
- `a_bloated_recently_played_line_keeps_only_the_newest_ids` (in `src/settings/tests/tolerant_parsing.rs`)
- `a_full_recently_played_list_the_player_wrote_survives_the_parse` (in `src/settings/tests/tolerant_parsing.rs`)
- `a_line_broken_played_id_writes_one_whole_settings_line` (in `src/settings/tests/line_breaks.rs`)
- `signed_out_recently_played_lists_this_runs_played_songs_newest_first` (in `src/ui/tests/recently_played_tests.rs`)
- `replaying_a_song_moves_its_row_to_the_newest_played_position` (in `src/ui/tests/recently_played_tests.rs`)
- `a_played_track_absent_from_the_showing_list_adds_no_played_row` (in `src/ui/tests/recently_played_tests.rs`)
- `a_superseded_recently_played_fetch_does_not_overwrite_the_played_rows` (in `src/ui/tests/recently_played_tests.rs`)
- `signed_in_recently_played_still_fetches_the_service_list` (in `src/ui/tests/recently_played_tests.rs`)
- `resolve_recently_played_is_a_no_op_with_a_session_or_nothing_restored` (in `src/ui/tests/recently_played_tests.rs`)
- `resolve_recently_played_resolves_each_seeded_id_in_order` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_resolved_stores_the_answered_rows_in_play_order` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_resolved_drops_unanswerable_ids` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_resolved_skips_once_a_session_is_stored` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_resolved_skips_when_a_session_cycles_under_the_resolve` (in `src/ui/tests/recently_played_tests.rs`)
- `recently_played_resolved_refreshes_the_showing_restored_view` (in `src/ui/tests/recently_played_tests.rs`)
- `a_boot_sample_fetch_reply_is_dropped_after_the_restore` (in `src/ui/tests/recently_played_tests.rs`)
- `a_mid_restore_play_persists_the_seed_rows_with_the_play_on_top` (in `src/ui/tests/recently_played_tests.rs`)
- `boot_resolves_the_saved_recently_played_after_the_last_played_track` (in `src/ui/tests/recently_played_tests.rs`)
- `session_arrival_refetches_the_showing_played_list_and_drops_the_played_rows` (in `src/ui/tests/recently_played_tests.rs`)
- `saved_recently_played_is_restored_on_boot_and_seeded_until_the_answer` (in `src/ui/tests/recently_played_tests.rs`)

**History.** Added with the signed-out Recently Played run list, replacing the constant
sample stand-in that kept showing however much you played.

## Browse row order

**Guarantee.** The `Sort` button opens a transient Sort panel instead of reordering: the panel lists
one ascending and one descending row for each field the showing level can sort by, and choosing a
row reorders only the browse list currently showing by that field. A level's offered fields are
`sort_fields_for` in `src/ui/handlers/browse/ordering.rs` and the panel draws exactly those rows
through `views::sort_rows_for`, so a row on screen is always a row that reorders something, and a
field the level does not offer is a no-op that neither reorders nor bumps the epoch. Song lists sort
by Title (the rendered text), Artist, Album, Track #, and Length; album lists by Title, Artist,
Year, and Length; the artist, playlist, genre, year, and composer lists by Name. A row with no
reported track number, year, or length (`duration_ms` 0) sorts last in either direction, so a
descending sort is the exact reverse of the ascending one only where the keys differ. Ascending
sorts the rows by each row's rendered text compared case-insensitively: Artists, Playlists, and
Genres by name, Albums and All Albums by `artist - title`, and Songs and All Songs by
`artist - title`. Rows whose keys compare equal keep their library order. The song and album lists
reorder their cached titles and labels by the same permutation as their rows, so each row keeps its
own title and duration; the artists and Genres lists do the same for their cached count labels
(neither caches titles, because each name is borrowed from the row). The reorder is one-shot: it
bumps only that list's epoch, so a selection press rendered before the sort is rejected while the
post-sort indices resolve to the sorted rows, and it leaves the other lists, the current view, the
search state, and playback unchanged. Descending is applied inside the same reorder rather than as a
sort chained with a reversal, so the composed permutation Back-style restore inverts stays one step
however many sorts are composed. Navigating away and back restores the library's order; no sort flag
persists. A fresh reply that replaces the rows drops any saved permutation, so a sort cannot reorder
data stored after it. Sorting an empty, loading, or failed list is a no-op: it neither reorders rows
nor bumps the epoch. Opening the panel reorders nothing and bumps no epoch; it closes on a Sort row,
on `Close`, on the backdrop, and on Escape, and opening any other transient panel closes it.

While the panel is open, plain Up and Down (no Control, Alt, or Logo) move the layout-only
`sort_menu_selected` index, clamping at the first row and at `Close` — whose index is the field
rows' count — and Enter re-dispatches the highlighted row's own mouse message through `update`:
`Message::SortFieldSelected` for a field row and `Message::ToggleSortMenu` for `Close`, so the
keyboard route is exactly the click route. The rows and the highlight come from the same
`sort_rows_for` list the view draws. Opening the panel resets the index to zero, a closed panel
ignores the navigation messages, and an index past the drawn rows — a stale one a differently
shaped menu left behind — runs nothing and leaves the panel open. The panel's mapper,
`message_for_sort_menu_with`, captures only those three keys and lets every other event keep its
normal binding, so Escape keeps closing the panel through the shared transient-panel closer; the
selection messages join the OPTIONS menu's captured-event allowance in `subscriptions::route_key`,
so navigation still routes while focus can remain in a covered search box.

Ctrl+Shift+1 (the top-row `1` by physical key, Control and Shift held, no Alt or Logo) sends the
same `Message::SortBrowse` as the button used to: it reorders the showing list ascending by
rendered text without opening the panel.

The remote `sort <field>` and `sort-desc <field>` commands reorder the showing list through the
same `browse::ordering::sort_field_browse` a Sort panel row uses, with the same level gating,
epoch bump, selection clearing, cached-text alignment, and other-list/view/search/playback
untouched guarantee, but without the row wrapper's panel-flag edit: a closed panel stays closed
and an open one stays open. `name` is the panel's `Title` row on song and album lists and its
`Name` row on the artist, playlist, genre, year, and composer lists; `artist` and `album` are
song- and album-list fields, and `year` is an album-list field. A field the showing level does not
offer is a no-op that bumps nothing. A missing or unknown field is refused with a one-line reason
naming the six accepted words, and a token after the field is refused with a reason naming those
words and the extra token.

Ctrl+R (Control without Shift, Alt, or Logo) reverses, and Ctrl+Shift+R (Control and Shift, no Alt
or Logo) shuffles, the showing list's order under the same rules: one-shot, epoch bumped, selection
cleared, cached titles and labels reordered with the rows, other lists, view, search, and playback
unchanged, Back to the parent restoring library order (reversal, shuffle, and Sort compose), and a
no-op on an empty, loading, or failed list.

Alt+Up and Alt+Down (logical arrow keys with Alt held and Control, Shift, and Logo released) move
the showing list's selected row one place up or down. The move is one-shot like the others: cached
titles and labels follow the rows, the epoch is bumped, and it composes with Sort, reverse, and
shuffle so Back restores library order. Unlike them the moved row stays selected at its new index.
It is a no-op with no selection, at the edge the row would move past, or on a loading or failed
list. A move that changes the selection scrolls the list only far enough to show the moved row
fully (and not at all when it is already visible); a no-op move schedules no task.

Alt+Shift+Up and Alt+Shift+Down (Shift added to the one-place move, Control and Logo still
released) move the showing list's selected row all the way to its first or last row in one press.
`BrowseList::move_selected_to_edge` walks the stretch between the row and the edge with the
one-place move's exact swap pattern — `items`, cached titles and labels, and the saved library
permutation shift in step, the identity permutation allocated once when it is `None` — so it
composes with the restores Sort, reverse, and Shuffle use and a later
`restore_library_order` returns every row to library order with nothing lost or duplicated. The
selection stays on the moved row at the edge, and one press bumps the epoch once; a row already at
the target edge, an empty selection, a selection outside the rows, or a loading or failed list
changes nothing and bumps nothing, so a held-key repeat after the first press is a no-op. A move
that changes the selection reveals the row like the one-place move.

A move also keeps a saved list's stored order when its songs are showing in exactly that order:
with `CurrentView::Songs`, no search active, `SongsOrigin::UserPlaylist(name)`, and the list's
`song_ids` equal to the showing rows' ids one-for-one in order,
`save_list::showing_saved_list_in_stored_order` names the stored list, and a move that changed
the selection calls `save_list::reorder_showing_saved_list` to replace its stored ids with the
shown order and batches `save_list::resync_saved_list_copy` with the reveal, so a recorded Apple
Music copy is replaced through the same create-then-delete sequence and stale-reply guard as a
removal. A sorted, reversed, shuffled, or searched view, a list with a stored id that did not
resolve into a row, and every other origin move one-shot and leave the stored ids and the
remote copy alone. The row count does not change, so no Playlists row edit is needed; the shared
persist sweep writes the new `user_playlist=` line, so a reopen and the next launch keep the
order. All four chords, their four context-menu rows, and the four `move-row-*` remote commands
publish `Message::MoveSelectedRow*`, so they all take this path.

A song-list row also reorders by mouse drag, the classic Winamp playlist move — and so does a
saved-list row in the Playlists view. A press on a
song-level list (`BrowseRowKind::Songs` — Songs, All Songs, Recently Played) that selected a
different row, and a first press in the Playlists view that selected a different saved list's
sentinel row while `BrowseList::in_library_order` holds, starts `WinampPlayer::row_drag`, a
`RowDrag { epoch, source }` naming the showing
list's epoch at press time and the pressed row; a second press that opens the row starts no drag.
A sorted, reversed, loading, or failed Playlists view — its rows out of stored order or absent —
starts no drag, and a library-playlist row's press keeps the plain press behavior.
While the drag is active the window-level `subscriptions::row_drag_message` listener joins — only
then — mapping a left-button release to `Message::RowDragDrop` and the cursor leaving the window
to `Message::RowDragCancel`, ignoring the event status so the release is seen over any widget, and
the dragged-over rows' `MouseArea` publishes `Message::RowDragHovered { epoch, index }` as the
cursor moves over them: the rows attach that publisher only while the drag is active (the flag is
part of the `ListKey`/`RowKey` cache), so an idle cursor publishes nothing and starting or ending
a drag rebuilds the song rows once each. A hover moves the selection through the same
`BrowseList::select_row` call the press uses — no rebuild, no reveal scroll, no fetch, no
navigation — and a hover whose epoch no longer names the showing list clears the drag. A drop
whose selection moved away from the source moves the source row to the selection with
`BrowseList::move_row_from_to` — the adjacent-swap walk `move_selected_to_edge` performs, `items`,
cached titles and labels, and the library permutation in lockstep, the identity permutation
allocated on demand, the selection landing on the moved row at `to`, and one epoch bump for the
whole move — and finishes through the same `reveal_after_move` the Alt chords use, so the reveal,
the saved-list stored-order rewrite, and the Apple Music copy resync are identical; a drop whose
selection still equals the source reorders nothing and bumps no epoch. A cancel returns the
selection to the source. A drop or cancel whose epoch no longer matches the showing list, or that
arrives after the view moved off the drag levels, clears the drag and changes nothing, and a drag
whose list was replaced mid-drag dies the same way. In the Playlists view a hover moves the
selection over any playlist row, library rows included — only the drop tells them apart — and a
drop rewrites the stored order instead of the list: the epoch still matching the drag, the
selection a saved list's sentinel row other than the source, and both endpoints resolving to
stored positions (`save_list::saved_list_index_at` for the source, `save_list::selected_saved_list`
for the hovered row), the dragged list's `SavedPlaylist` leaves `player.saved_playlists` at its
stored index and re-enters it at the hovered list's stored index, so the dragged list lands
exactly where the hovered list was and the lists it passes shift up one;
`browse::refresh_saved_playlist_rows` rebuilds the rendered rows and bumps the list's epoch, and
the handler selects and reveals the dragged row's new rendered position, the library-row count
plus its stored index. No Apple Music request goes out: the saved-list order has no remote
counterpart, and the shared persist sweep writes the new `user_playlist=` order. A drop whose
selection is a library-playlist row, still equals the source, or resolves both endpoints to the
same stored position reorders nothing, bumps no epoch, and leaves the selection where the cursor
left it. Album, artist, group, and library-playlist rows start
no drag, and their selection behavior stays exactly the press behavior. No new drag chrome is
drawn: during a drag the only visible feedback is the existing selected-row highlight following
the cursor, and the drop result uses today's row styling.

**Enforced by.** `BrowseList::move_selected` and `BrowseList::move_selected_to_edge` in
`src/ui/browse/ordering.rs`, `scroll::reveal_offset` and `scroll::reveal_browse_row` in
`src/ui/handlers/browse/scroll.rs`, `browse::ordering::move_selected_row`,
`browse::ordering::move_selected_row_to_edge`, and `browse::ordering::reveal_after_move` in
`src/ui/handlers/browse/ordering.rs` (routed from `Message::MoveSelectedRowUp`,
`Message::MoveSelectedRowDown`, `Message::MoveSelectedRowToTop`, and
`Message::MoveSelectedRowToBottom`, which the remote `move-row-up`, `move-row-down`,
`move-row-to-top`, and `move-row-to-bottom` commands also map to), and
`shortcuts::classic::move_row_shortcut` in `src/ui/shortcuts/classic.rs`. The drag reorder runs
through `browse::selection::select_row`'s drag start, `BrowseList::move_row_from_to` in
`src/ui/browse/ordering.rs`, `browse::row_drag::row_drag_hovered`, `row_drag_drop`, and
`row_drag_cancel` in `src/ui/handlers/browse/row_drag.rs` (routed from
`Message::RowDragHovered`, `Message::RowDragDrop`, and `Message::RowDragCancel`), the drop's
finish through the shared `browse::ordering::reveal_after_move`, in the Playlists view through
`save_list::saved_list_index_at` and `save_list::selected_saved_list` resolving the stored
endpoints and `browse::refresh_saved_playlist_rows` rebuilding the rows (`views::view_playlists`
in `src/ui/views/browse.rs` carrying the drag flag so the playlist rows' hover publisher follows
it), `subscriptions::row_drag_message`
in `src/ui/subscriptions/listeners.rs` joined only while `WinampPlayer::row_drag` is `Some`, and
the hover publisher `views::browse::rows::row::row_button` attaches to the rows' `MouseArea` only
while the drag is active. `BrowseList::reverse_rows` and the shared
`BrowseList::apply_reorder` in `src/ui/browse/ordering.rs`, `browse::ordering::reverse_browse` in
`src/ui/handlers/browse/ordering.rs` (routed from `Message::ReverseBrowse`), and the four row-move
messages' browse context menu rows through `browse::context::browse_context_action` and
`row_move_actions`; `BrowseList::shuffle_rows` and `browse::ordering::shuffled_order` (seeded by
`transport::shuffle_roll`) with `browse::ordering::randomize_browse` (routed from
`Message::RandomizeBrowse`), the Ctrl+R and Ctrl+Shift+R arms of `shortcut`, and
`shortcuts::classic::playlist_sort_shortcut` (Ctrl+Shift+1), both in `src/ui/shortcuts/classic.rs`.
`BrowseList::sort_rows_by_text` in `src/ui/browse/ordering.rs` builds a stable index permutation
from the lowercased row keys in the direction it is given, and reorders `items`, `titles`, and
`labels` in place by it, bumping the epoch only when there are at least two rows and the list is
neither loading nor failed; it shares `BrowseList::sorted_indices` with
`BrowseList::sort_rows_by_optional_key` — the optional-key form a Sort panel row uses for Track #,
Year, and Length, where a `None` key sorts last in either direction. It also records the cumulative
permutation back to library order, and `BrowseList::restore_library_order` in
`src/ui/browse/ordering.rs` inverts it so the rows (and their cached text) return to the order they
were stored in, bumping the epoch as any index change must. `browse::ordering::sort_browse` in
`src/ui/handlers/browse/ordering.rs` is routed from `Message::SortBrowse` in the `update` dispatch
table and defers to `sort_field_browse` with `SortField::Name` in ascending order;
`browse::ordering::sort_fields_for` names the fields each level offers, and
`browse::ordering::sort_field_browse` (with its `sort_song_list` and `sort_album_list` key builders
and the `unknown_length_last` sentinel) applies a panel row's field and direction, gated on that
same field list; `browse::ordering::sort_field_selected` clears the panel flag first and
`browse::ordering::toggle_sort_menu` owns it, routed from `Message::SortFieldSelected` and
`Message::ToggleSortMenu`. `views::sort_rows_for` and `views::sort_field_label` in
`src/ui/views/sort_menu.rs` derive the panel's rows from `sort_fields_for`, and
`views::view_sort_menu_overlay` draws them through the shared `modal_overlay` chrome, stacked by
`screen::overlay::apply_overlays` on the `sort_menu_open` flag
`WinampPlayer::close_transient_panels` and `WinampPlayer::transient_panel_open` account for;
`browse::lists::back` restores that order on the list Back returns to (those lists stay in memory
while a child is open), and `views::view_browse_nav_buttons` in `src/ui/views/browse/controls.rs` pushes
`view_top_button`, `view_sort_button`, and `view_reload_button` into one `Row`, so Sort and Reload
draw beside Top.

**Pinned by.**
- `move_selected_swaps_with_the_neighbour_and_keeps_the_selection` (in `src/ui/browse/tests.rs`)
- `move_selected_swaps_cached_text_and_still_restores_library_order` (in `src/ui/browse/tests.rs`)
- `move_after_a_sort_composes_so_restore_still_returns_library_order` (in `src/ui/browse/tests.rs`)
- `move_selected_to_edge_shifts_rows_cached_text_and_permutation_in_step` (in `src/ui/browse/tests.rs`)
- `move_selected_to_edge_is_a_noop_without_a_selection_at_an_edge_while_loading_or_failed` (in `src/ui/browse/tests.rs`)
- `move_selected_to_edge_repeats_noop_once_the_row_is_at_the_edge` (in `src/ui/browse/tests.rs`)
- `move_row_from_to_shifts_rows_cached_text_and_permutation_in_step` (in `src/ui/browse/tests.rs`)
- `move_row_from_to_is_a_noop_out_of_range_same_row_while_loading_or_failed` (in `src/ui/browse/tests.rs`)
- `a_press_on_an_unselected_song_row_starts_a_drag_from_it` (in `src/ui/tests/row_drag_tests.rs`)
- `a_press_on_a_non_song_level_starts_no_drag` (in `src/ui/tests/row_drag_tests.rs`)
- `a_press_and_release_on_one_row_reorders_nothing_and_the_second_press_still_opens` (in `src/ui/tests/row_drag_tests.rs`)
- `a_hover_moves_the_selection_without_reordering_or_scheduling_work` (in `src/ui/tests/row_drag_tests.rs`)
- `a_drop_moves_the_pressed_row_to_the_hovered_row_exactly_like_the_alt_chords` (in `src/ui/tests/row_drag_tests.rs`)
- `a_drop_reveals_the_moved_row` (in `src/ui/tests/row_drag_tests.rs`)
- `a_stale_epoch_clears_the_drag_and_changes_nothing` (in `src/ui/tests/row_drag_tests.rs`)
- `a_cancel_returns_the_selection_to_the_pressed_row` (in `src/ui/tests/row_drag_tests.rs`)
- `a_drag_ends_when_the_view_moves_off_the_song_levels` (in `src/ui/tests/row_drag_tests.rs`)
- `a_cancel_after_the_view_moves_off_the_song_levels_clears_the_drag_and_changes_nothing` (in `src/ui/tests/row_drag_tests.rs`)
- `a_dragged_saved_list_row_rewrites_its_stored_order` (in `src/ui/tests/row_drag_tests.rs`)
- `a_press_on_an_unselected_saved_list_row_starts_a_drag_from_it` (in `src/ui/tests/row_drag_tests.rs`)
- `a_press_on_a_library_playlist_row_starts_no_drag` (in `src/ui/tests/row_drag_tests.rs`)
- `a_sorted_or_reversed_playlists_view_starts_no_drag` (in `src/ui/tests/row_drag_tests.rs`)
- `a_loading_or_failed_playlists_view_starts_no_drag` (in `src/ui/tests/row_drag_tests.rs`)
- `a_press_and_release_on_one_saved_row_reorders_nothing_and_the_second_press_still_opens` (in `src/ui/tests/row_drag_tests.rs`)
- `a_drop_over_a_library_playlist_row_reorders_nothing` (in `src/ui/tests/row_drag_tests.rs`)
- `a_cancel_on_the_playlists_view_returns_the_selection_to_the_pressed_row` (in `src/ui/tests/row_drag_tests.rs`)
- `a_stale_epoch_commits_nothing_on_the_playlists_view` (in `src/ui/tests/row_drag_tests.rs`)
- `a_saved_row_drop_commits_the_stored_order_and_reveals_the_dragged_row` (in `src/ui/tests/row_drag_tests.rs`)
- `a_playlist_row_drag_toggle_rebuilds_the_rows_once_each_and_idle_refreshes_build_nothing` (in `src/ui/views/tests/browse.rs`)
- `a_song_row_drag_toggle_rebuilds_the_rows_once_each_and_idle_refreshes_build_nothing` (in `src/ui/views/tests/browse_list.rs`)
- `row_drag_listener_is_subscribed_only_while_dragging_and_maps_release_and_cancel` (in `src/ui/tests/subscriptions_tests.rs`)
- `sort_then_edge_moves_restore_library_order_with_one_more_move_still_composing` (in `src/ui/browse/tests.rs`)
- `a_moved_artist_keeps_its_cached_album_label_and_back_restores_it` (in `src/ui/tests/move_row_tests.rs`)
- `reordering_moves_rows_without_cloning_them` (in `src/ui/browse/tests.rs`)
- `sort_walks_disjoint_cycles_and_keeps_cached_text_aligned` (in `src/ui/browse/tests.rs`)
- `an_edge_move_carries_the_selected_row_to_each_edge` (in `src/ui/tests/move_row_tests.rs`)
- `back_restores_library_order_after_a_sort_then_an_edge_move` (in `src/ui/tests/move_row_tests.rs`)
- `an_edge_move_with_nothing_to_do_changes_nothing` (in `src/ui/tests/move_row_tests.rs`)
- `move_selected_is_a_noop_without_a_selection_at_an_edge_or_while_loading` (in `src/ui/browse/tests.rs`)
- `message_for_maps_alt_arrows_to_move_the_selected_row` (in `src/ui/shortcuts/tests.rs`)
- `move_down_swaps_a_song_with_the_next_and_bumps_the_epoch` (in `src/ui/tests/move_row_tests.rs`)
- `two_moves_up_carry_an_artist_up_two_places` (in `src/ui/tests/move_row_tests.rs`)
- `back_restores_a_moved_artists_list_to_library_order` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_leaves_the_view_and_the_other_lists_alone` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_past_the_viewport_bottom_scrolls_the_row_into_view` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_within_the_viewport_does_not_scroll` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_above_the_viewport_top_scrolls_up_to_the_row` (in `src/ui/tests/move_row_tests.rs`)
- `a_no_op_move_schedules_no_task` (in `src/ui/tests/move_row_tests.rs`)
- `back_restores_library_order_after_a_move_then_a_reverse` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_past_either_edge_changes_nothing` (in `src/ui/tests/move_row_tests.rs`)
- `a_move_on_a_loading_or_failed_list_changes_nothing` (in `src/ui/tests/move_row_tests.rs`)
- `a_second_edge_move_after_the_first_changes_nothing` (in `src/ui/tests/move_row_tests.rs`)
- `moving_a_saved_lists_song_rewrites_its_stored_order` (in `src/ui/tests/saved_list_move_tests.rs`)
- `moving_a_mirrored_saved_lists_song_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_move_tests.rs`)
- `an_edge_move_of_a_saved_lists_song_rewrites_the_stored_order` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_move_in_a_sorted_or_reversed_saved_list_stays_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_move_in_a_search_over_a_saved_list_stays_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_saved_list_with_an_unresolved_id_keeps_a_move_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_failed_reorder_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_move_tests.rs`)
- `an_edge_move_leaves_the_view_and_the_other_lists_alone` (in `src/ui/tests/move_row_tests.rs`)
- `browse_nav_buttons_place_sort_beside_top` (in `src/ui/tests/screen_tests.rs`)
- `browse_nav_buttons_place_reload_beside_sort` (in `src/ui/tests/screen_tests.rs`)
- `sort_reorders_artists_case_insensitively` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_artists_and_keeps_their_cached_labels_aligned` (in `src/ui/tests/sort_tests.rs`)
- `sort_is_stable_for_equal_keys_and_back_restores_them` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_albums_by_their_display_title` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_playlists_by_name` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_genres_by_name` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_songs_and_keeps_their_cached_text_aligned` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_all_songs_and_keeps_their_cached_text_aligned` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_all_albums_by_their_display_title` (in `src/ui/tests/sort_tests.rs`)
- `sort_reorders_all_albums_and_keeps_their_cached_text_aligned` (in `src/ui/tests/sort_tests.rs`)
- `sort_bumps_the_epoch_so_a_pre_sort_press_is_rejected` (in `src/ui/tests/sort_tests.rs`)
- `sort_rows_for_lists_each_levels_fields_in_both_directions` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_field_label_names_each_field_and_direction` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_by_length_orders_by_duration_with_unknown_length_last` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_by_title_descending_is_the_reverse_of_ascending` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_by_artist_album_and_track_number_uses_those_fields` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_by_year_orders_albums_with_unknown_year_last` (in `src/ui/tests/sort_menu_tests.rs`)
- `a_sort_field_the_showing_level_does_not_offer_changes_nothing` (in `src/ui/tests/sort_menu_tests.rs`)
- `a_sort_bumps_the_epoch_so_a_pre_sort_press_is_rejected` (in `src/ui/tests/sort_menu_tests.rs`)
- `a_sort_restoring_library_order_is_one_step_after_descending` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_button_opens_the_panel_without_reordering` (in `src/ui/tests/sort_menu_tests.rs`)
- `a_sort_row_closes_the_panel` (in `src/ui/tests/sort_menu_tests.rs`)
- `sort_menu_overlay_draws_the_heading_and_the_levels_rows` (in `src/ui/views/tests/sort_menu.rs`)
- `sort_menu_rows_publish_their_sort_and_close_from_close_and_backdrop` (in `src/ui/views/tests/sort_menu.rs`)
- `sort_with_an_empty_or_loading_list_is_a_noop` (in `src/ui/tests/sort_tests.rs`)
- `sort_leaves_a_failed_list_holding_rows_untouched` (in `src/ui/browse/tests.rs`)
- `sort_leaves_other_lists_view_search_and_playback_untouched` (in `src/ui/tests/sort_tests.rs`)
- `back_restores_a_sorted_artists_list_to_library_order` (in `src/ui/tests/sort_back_restore_tests.rs`)
- `back_restores_sorted_artists_and_their_cached_album_labels` (in `src/ui/tests/sort_tests.rs`)
- `a_fresh_artists_reply_drops_the_saved_sort_permutation` (in `src/ui/tests/sort_tests.rs`)
- `back_from_songs_restores_a_sorted_albums_list_to_library_order` (in `src/ui/tests/sort_back_restore_tests.rs`)
- `back_from_all_albums_songs_restores_a_sorted_flat_list_to_library_order` (in `src/ui/tests/sort_back_restore_tests.rs`)
- `back_from_a_playlists_songs_restores_a_sorted_list_to_library_order` (in `src/ui/tests/sort_back_restore_tests.rs`)
- `reverse_flips_the_artists_list` (in `src/ui/tests/reverse_tests.rs`)
- `reverse_flips_songs_and_keeps_their_cached_text_aligned` (in `src/ui/tests/reverse_tests.rs`)
- `reverse_bumps_the_epoch_and_clears_the_selection` (in `src/ui/tests/reverse_tests.rs`)
- `reverse_with_an_empty_or_loading_list_is_a_noop` (in `src/ui/tests/reverse_tests.rs`)
- `back_restores_a_reversed_then_sorted_albums_list_to_library_order` (in `src/ui/tests/reverse_tests.rs`)
- `reverse_leaves_other_lists_view_search_and_playback_untouched` (in `src/ui/tests/reverse_tests.rs`)
- `message_for_maps_ctrl_r_to_reverse_the_list` (in `src/ui/shortcuts/tests.rs`)
- `remote_sort_reorders_the_showing_list_and_leaves_the_panel_alone` (in `src/ui/tests/remote_sort_tests.rs`)
- `remote_sort_field_the_level_does_not_offer_is_a_noop` (in `src/ui/tests/remote_sort_tests.rs`)
- `message_for_maps_ctrl_shift_r_to_randomize_the_list` (in `src/ui/shortcuts/tests.rs`)
- `shuffled_order_is_a_deterministic_permutation` (in `src/ui/tests/randomize_tests.rs`)
- `shuffled_order_pins_a_known_seed` (in `src/ui/tests/randomize_tests.rs`)
- `shuffled_order_varies_with_the_seed` (in `src/ui/tests/randomize_tests.rs`)
- `shuffle_rows_moves_songs_with_their_cached_text` (in `src/ui/tests/randomize_tests.rs`)
- `randomize_bumps_the_epoch_clears_the_selection_and_keeps_every_row` (in `src/ui/tests/randomize_tests.rs`)
- `randomize_with_an_empty_or_loading_list_is_a_noop` (in `src/ui/tests/randomize_tests.rs`)
- `back_restores_a_randomized_albums_list_to_library_order` (in `src/ui/tests/randomize_tests.rs`)
- `message_for_maps_ctrl_shift_1_to_sort` (in `src/ui/shortcuts/tests.rs`)
- `ctrl_shift_1_needs_exactly_control_and_shift` (in `src/ui/shortcuts/tests.rs`)
- `ctrl_shift_1_sorts_the_showing_list_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `sort_menu_up_and_down_clamp_at_the_first_and_last_row` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `sort_menu_reopening_starts_the_highlight_at_the_first_row` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `sort_menu_activate_runs_each_row_exactly_like_its_mouse_click` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `sort_menu_activate_on_close_closes_without_reordering` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `sort_menu_activate_with_a_stale_index_runs_nothing` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `sort_menu_navigation_messages_do_nothing_while_the_panel_is_closed` (in `src/ui/tests/sort_menu_navigation_tests.rs`)
- `message_for_sort_menu_maps_up_down_enter_and_falls_back` (in `src/ui/shortcuts/tests.rs`)

## Browse row removal

**Guarantee.** Delete (the plain named key, with no Control, Alt, Logo, or Shift) removes the
showing **Songs** list's selected row: the one destructive sibling of the row-order edits, and
Winamp's playlist editor's "Remove selected" on the playlist-shaped list the songs view shows. The
removal is one-shot over the shared songs buffer: it drops the row and its cached title
and label, sets the selection to `None`, and bumps only that list's epoch, so a selection press
rendered before the removal is rejected. The other lists, the current view, the search state,
playback, and the played history are left alone — the playing track is not
named by any browse-list index, so deleting the row that is playing touches neither the Now
Playing line nor the track itself. When the showing songs came from a saved list
(`SongsOrigin::UserPlaylist(name)`, with no search active), the same Delete also drops the
selected song's first stored id from that saved list in place, keeping the list's name, stored
position, and the order of its surviving ids; removing the list's last song removes the empty
saved list and its Playlists sentinel row, since an empty id list is not persisted. The removed
list's recorded remote id is forgotten with it, in the live map and any pending re-sign-in
snapshot, while the remote copy itself is left alone. That is the
one removal that persists: the shared persist sweep's next save carries the shortened
`user_playlist=` line, so reopening the saved list and the next launch show the shortened list.
When that list is signed in with a recorded Apple Music copy, the same Delete also replaces the
remote copy through `save_list::resync_saved_list_copy`: it creates a playlist holding the
surviving ids in stored order, and `save_list::saved_list_copy_resynced` records the new id and
removes the old copy only while the list still holds those ids and
`saved_playlist_remotes` still maps it to the old id; a superseded reply stores nothing and removes
the copy it created, so the list keeps one current copy. A failed create is logged through
`save_list::saved_list_copy_failure_report` and leaves the shortened local list and the old remote copy
as they were; a signed-out list, an unmirrored list, and removing the list's last song (which drops
the list) send no request and leave the remote copy alone. Every other origin — an album's, a library playlist's, a genre's, a year's, a composer's, a
search result over a saved list, All Songs, Recently Played — removes only the showing row and
changes no `saved_playlists` entry. It is a no-op returning `false`: with no selection, on a
loading or failed list, on an empty list (or a defensively out-of-range selection, which
`select_row` never produced), and on every non-Songs view, where the handler routes nowhere (Sort
on those views still reorders; nothing deletes their rows). While the `Search library` box is
focused, its `TextInput` captures Delete for editing the query, exactly as it captures
Backspace, so pressing it there removes no row. For the library-order restore the
removal keeps `library_positions` a bijection over the remaining rows: the selected entry is
dropped and every surviving entry greater than its library index is decremented, so a later
`restore_library_order` returns library order *minus* the removed row instead of collapsing or
indexing past the shortened list. Rows still in library order keep `library_positions: None`. A
removal outside a saved list does not persist: a refetch of the list or reopening it rebuilds the
rows from the library. A saved-list removal does, through the saved list's shortened ids
described above.

The widening sibling, Ctrl+Shift+Delete, is Winamp's playlist editor's "Remove all": it empties
the showing **Songs** list in place — `items`, `titles`, and `labels` clear together, the
selection drops, and `library_positions` returns to `None` (an emptied list is trivially in
library order, so no permutation survives to be restored over nothing) — bumping only that list's
epoch. It rides the Control block's no-Alt, no-Logo gate (`Message::RemoveAllBrowse`) and inherits
the same localness and no-persistence rules as "Remove selected" above: the guard is the same
`CurrentView::Songs` check, and it is a no-op returning `false` on an empty, loading, or failed
list or on any non-Songs view. Clear is always one-shot, a saved list's songs included: it
empties the showing rows and leaves every saved list's ids intact.

The context menu's `Remove duplicates` row is the third sibling, on the same shared **Songs**
buffer only. It keeps the first copy of each `Song::id` in showing order and drops every later copy
through `BrowseList::remove_duplicate_rows`: the dropped copies are removed in one pass over the
rows and their cached titles and labels, and the `library_positions` bijection is adjusted from the
removed rows' library indices, so it is the same bijection repeated single removals would leave —
the surviving rows keep their showing order, a later `restore_library_order` yields library order
minus the dropped copies (no row lost or duplicated), the selection drops, and the epoch bumps once
per dropped row so a press rendered before the shrink is rejected. A list that is
loading, failed, has fewer than two rows, or holds no repeated id changes nothing, epoch included.
When the showing rows came from a saved list (`SongsOrigin::UserPlaylist(name)`, with no search
active), the same action shortens that saved list in place through
`save_list::remove_saved_list_duplicates`, which keeps the first stored occurrence of each id and
re-syncs its Playlists row count; the list itself always survives, so unlike Delete this never
removes a saved list or its row, and the shortened ids persist through the shared settings sweep's
next save. When that list is signed in with a recorded Apple Music copy, the same action also
replaces the remote copy through `save_list::resync_saved_list_copy`, the same
create-then-record-then-delete sequence Delete uses: one create holds the surviving ids in stored
order, `save_list::saved_list_copy_resynced` records the reply's new id and removes the old copy
only while the list still holds those ids and `saved_playlist_remotes` still maps the name to the
old id, and a superseded reply stores nothing and removes the copy it created. A failed create is
logged through `save_list::saved_list_copy_failure_report` and leaves the shortened local list and the
old remote copy as they were; a signed-out list, an unmirrored list, a list with no duplicate, a
search result over that saved list, and every other origin send no request. A search result over
that saved list, and every other origin, deduplicates only the showing rows, leaves every saved
list's ids intact, and sends no request. Like Delete and Clear it is a no-op outside
`CurrentView::Songs`.

The context menu's `Crop` row directly after `Remove` is the fourth sibling, on the same shared
**Songs** buffer only. It keeps only the selected row through `BrowseList::retain_selected_row`:
every other row drops in one pass through `remove_rows_at`, so the survivors keep their order (there
is exactly one), the cached titles, labels, and `library_positions` bijection follow the same rules
as repeated single removals, and the epoch bumps once per dropped row so a press rendered before the
crop is rejected. The kept row becomes the first row and is set selected (`Some(0)`), unlike Delete
and Clear, which drop the selection. A list with no selection, fewer than two rows, a loading or
failed state, or a defensively out-of-range selection changes nothing, epoch included. When the
showing rows came from a saved list (`SongsOrigin::UserPlaylist(name)`, with no search active), the
same action shortens that saved list in place through `save_list::retain_saved_list_song`, which
keeps the list's name and stored position, replaces its ids with just the kept song when the list
stores more than that one id, and re-syncs its Playlists row count; the list always survives, so
unlike Delete this never removes a saved list or its row, and the shortened ids persist through the
shared settings sweep's next save. When that list is signed in with a recorded Apple Music copy,
the same action also replaces the remote copy through `save_list::resync_saved_list_copy`, the same
create-then-record-then-delete sequence Delete uses; a signed-out list, an unmirrored list, a
search result over the saved list, and every other origin change only the showing rows and send no
request. Like Delete and Clear it is a no-op outside `CurrentView::Songs`.

**Enforced by.** `BrowseList::remove_selected_row`, `BrowseList::remove_row_at`,
`BrowseList::remove_all_rows`, `BrowseList::remove_duplicate_rows`, and
`BrowseList::retain_selected_row` in
`src/ui/browse/removal.rs`,
`save_list::remove_saved_list_song`, `save_list::remove_saved_list_duplicates`, and
`save_list::retain_saved_list_song` in
`src/ui/handlers/save_list/manage/songs.rs`,
`save_list::resync_saved_list_copy`, `save_list::saved_list_copy_resynced`,
and `save_list::saved_list_copy_failure_report` in `src/ui/handlers/save_list/manage/sync.rs`,
`save_list::showing_saved_list_in_stored_order` and `save_list::reorder_showing_saved_list` in
`src/ui/handlers/save_list/manage/songs.rs`,
`browse::ordering::remove_selected`,
`browse::ordering::remove_all`, `browse::ordering::remove_duplicates`, and
`browse::ordering::crop_to_selected` in
`src/ui/handlers/browse/ordering.rs` (routed from
`Message::RemoveSelectedBrowse`, `Message::RemoveAllBrowse`,
`Message::RemoveDuplicatesBrowse`, and `Message::CropBrowse` in the `update` dispatch table,
guarding on `CurrentView::Songs`), the remote-control `remove-selected`, `remove-all`,
`remove-duplicates`, and `crop` commands
in `src/ipc/protocol/dispatch.rs` (which dispatch the same messages, so the guard and epoch bump are
shared, not duplicated), the plain-Delete arm of `shortcut` in `src/ui/shortcuts/classic.rs`
(which withholds the mapping from any modifier chord, Shift included, unlike the other named-key
bindings on that gate), and the Ctrl+Shift+Delete arm of the Control block in `shortcut` (which
withholds the clear from every other modifier combination, Control without Shift included).

**Pinned by.**
- `remove_all_rows_empties_the_buffers_drops_the_selection_and_bumps_the_epoch` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_all_rows_twice_sees_the_second_clear_noop` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_all_rows_is_a_noop_while_loading_or_failed` (in `src/ui/browse/tests/remove_rows.rs`)
- `message_for_maps_ctrl_shift_delete_to_remove_all` (in `src/ui/shortcuts/tests.rs`)
- `remove_all_is_a_noop_outside_the_songs_view` (in `src/ui/tests/remove_all_tests.rs`)
- `remove_all_clears_the_showing_songs_list_and_rejects_a_pre_clear_press` (in `src/ui/tests/remove_all_tests.rs`)
- `clearing_a_playing_list_leaves_playback_and_the_now_playing_line_alone` (in `src/ui/tests/remove_all_tests.rs`)
- `sort_then_clear_then_back_restores_the_parent_and_leaves_the_list_cleared` (in `src/ui/tests/remove_all_tests.rs`)
- `remove_all_on_an_emptied_loading_or_failed_list_is_a_noop` (in `src/ui/tests/remove_all_tests.rs`)
- `remove_row_at_drops_an_arbitrary_row_and_bumps_the_epoch` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_selected_row_drops_the_selection_and_bumps_the_epoch` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_selected_row_drops_the_cached_text_with_the_row` (in `src/ui/browse/tests/remove_rows.rs`)
- `removing_a_sorted_row_restores_library_order_minus_it` (in `src/ui/browse/tests/remove_rows.rs`)
- `removing_from_an_unreordered_list_leaves_no_permutation_to_adjust` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_selected_row_is_a_noop_without_a_selection_while_loading_or_failed` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_duplicates_keeps_the_first_copy_and_bumps_the_epoch` (in `src/ui/browse/tests/remove_rows.rs`)
- `remove_duplicate_rows_with_no_duplicates_is_a_noop` (in `src/ui/browse/tests/remove_rows.rs`)
- `removing_duplicates_after_a_reorder_keeps_the_restore_a_permutation` (in `src/ui/browse/tests/remove_rows.rs`)
- `removing_several_duplicates_keeps_every_buffer_and_the_permutation_aligned` (in `src/ui/browse/tests/remove_rows.rs`)
- `message_for_maps_delete_to_remove_selected` (in `src/ui/shortcuts/tests.rs`)
- `remove_selected_is_a_noop_outside_the_songs_view` (in `src/ui/tests/removal_tests.rs`)
- `remove_selected_bumps_the_epoch_so_a_pre_removal_press_is_rejected` (in `src/ui/tests/removal_tests.rs`)
- `removing_a_playing_row_leaves_playback_and_the_now_playing_line_alone` (in `src/ui/tests/removal_tests.rs`)
- `sort_then_remove_then_restore_yields_library_order_minus_the_removed_row` (in `src/ui/tests/removal_tests.rs`)
- `remove_selected_without_a_selection_or_while_loading_or_failed_is_a_noop` (in `src/ui/tests/removal_tests.rs`)
- `removing_a_row_from_a_saved_lists_songs_drops_its_id_from_that_list` (in `src/ui/tests/removal_tests.rs`)
- `removing_a_duplicated_id_from_a_saved_list_drops_one_occurrence` (in `src/ui/tests/removal_tests.rs`)
- `deleting_the_last_song_removes_the_empty_saved_list_and_its_playlists_row` (in `src/ui/tests/removal_tests.rs`)
- `clearing_a_saved_lists_songs_remains_one_shot` (in `src/ui/tests/removal_tests.rs`)
- `deleting_a_row_outside_a_saved_list_leaves_saved_lists_untouched` (in `src/ui/tests/removal_tests.rs`)
- `deleting_a_song_from_a_mirrored_saved_list_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `removing_duplicates_from_a_mirrored_saved_list_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_failed_duplicates_removal_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_duplicates_removal_on_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_duplicates_removal_in_a_search_over_a_mirrored_saved_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_delete_on_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_failed_removal_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_removal_resync_whose_remote_id_changed_removes_its_new_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `deleting_a_lists_last_song_sends_no_apple_music_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `saved_list_copy_failure_report_names_the_list_and_cause` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `remove_duplicates_keeps_the_first_copy_and_drops_the_rest` (in `src/ui/tests/removal_tests.rs`)
- `remove_duplicates_is_a_noop_outside_the_songs_view_and_without_duplicates` (in `src/ui/tests/removal_tests.rs`)
- `remove_duplicates_of_a_saved_lists_songs_drops_the_repeated_ids` (in `src/ui/tests/removal_tests.rs`)
- `removing_duplicates_from_a_search_over_a_saved_list_leaves_its_ids_alone` (in `src/ui/tests/removal_tests.rs`)
- `crop_keeps_only_the_selected_row_at_the_top_and_selected` (in `src/ui/tests/crop_tests.rs`)
- `the_context_menu_lists_crop_after_remove_and_choosing_it_crops` (in `src/ui/tests/crop_tests.rs`)
- `crop_leaves_playback_and_the_played_history_alone` (in `src/ui/tests/crop_tests.rs`)
- `crop_of_a_saved_lists_songs_shortens_and_reopens_that_list` (in `src/ui/tests/crop_tests.rs`)
- `crop_of_a_duplicated_saved_id_stores_a_single_id` (in `src/ui/tests/crop_tests.rs`)
- `crop_outside_a_saved_list_keeps_every_saved_lists_ids` (in `src/ui/tests/crop_tests.rs`)
- `crop_without_a_selection_on_one_row_or_while_loading_or_failed_is_a_noop` (in `src/ui/tests/crop_tests.rs`)
- `crop_is_a_noop_on_every_view_but_the_shared_songs_buffer` (in `src/ui/tests/crop_tests.rs`)
- `every_command_parses_back_from_its_wire_line` (in `src/ipc/tests/command_mapping.rs`)
- `each_command_maps_to_its_player_message` (in `src/ipc/tests/command_mapping.rs`)
- `an_unknown_or_malformed_line_is_refused` (in `src/ipc/tests/value_validation.rs`)
- `an_accepted_reply_is_not_a_refusal` (in `src/ipc/tests.rs`)

## Browse row context menu

**Guarantee.** A right press on a browse row selects that row and opens a transient context menu
over the showing list; it plays nothing, fetches nothing, and changes no view. The press travels as
`Message::BrowseRowContext { epoch, index }` — the same epoch/index pair the left press's
`Message::SelectRow` carries, taken from the row's cached `RowKey` — so the `BrowseList::select_row`
guard rejects a press rendered from a replaced list or an out-of-range row, and then selects nothing
and opens nothing (it schedules no task). The menu is a transient panel: opening it closes every
other transient panel, a right press on another row moves it, opening any other panel closes it, and
Escape, its `Close` row, and a backdrop click close it without running an action. The keyboard
route, `Message::OpenBrowseContext` (Shift+F10 by default through the `open-browse-context` action,
and the remote `open-browse-context` command), reads the showing list's current selection and epoch
and hands them to the same `browse_row_context` arm, so it opens the same menu for the selected row
on every level, closes another panel first, and is a no-op scheduling no task when the list has no
selected row; because the chord can fire while shaded, its arm restores the window before the menu
draws.

While the menu is open, plain Up and Down (no Control, Alt, or Logo) move the layout-only
`browse_context_selected` index, clamping at the first row and at `Close` — whose index is the
action rows' count — and Enter re-dispatches the highlighted row's own mouse message through
`update`: `Message::BrowseContextAction` for an action row and `Message::CloseBrowseContext` for
`Close`, so the keyboard route is exactly the click route. The rows the index names come from the
same `context_rows_for` list the overlay draws, through the shared `context_menu_args` the overlay
and the activate handler both call, so a highlighted row is always the row the user sees, on every
level and with the level-specific rows included. Opening the menu — by right press or by the
Shift+F10 route — resets the index to zero, a closed menu ignores the navigation messages, and an
index past the drawn rows — a stale one a differently shaped menu left behind — runs nothing and
leaves the menu open. The menu's mapper, `message_for_browse_context_with`, captures only those
three keys and lets every other event keep its normal binding, so Escape keeps closing the menu
through the shared transient-panel closer; the selection messages join the OPTIONS menu's
captured-event allowance in `subscriptions::route_key`.

The rows it lists come from `handlers::browse::context::context_rows_for` and the panel draws
exactly that list through the same function, so a row on screen always names an action the handler
accepts for the showing level (the action's own guards still apply). `Open` , `Sort` , and `Reload`
appear on every level. On
`CurrentView::Artists` , `Play artist` follows `Open` and maps to `Message::PlayArtistSelected` ,
which loads every song of the selected artist's albums in album order into the Songs view and
starts the first one; the remote-control `play-artist` command maps to the same message, so it
runs the same selected-row action; a non-Artists view or no selected row schedules nothing. Its
fetch replies through `Message::ArtistPlaybackLoaded` , guarded like the album play's reply, and
sets `SongsOrigin::Artist` so Back returns to Artists with the row still selected. An artist with
no albums stores an empty Songs list and starts nothing, and a failed fetch takes the usual
`SongsLoadFailed` path. Once at least one saved list exists, `Add artist to list` follows
`Play artist` on `Artists` under the `!player.saved_playlists.is_empty()` gate; it maps to
`Message::AddArtistToListSelected` , which runs the same selected-row fetch and Songs transition
without starting playback, and its fetch replies through `Message::ArtistSongsToAddLoaded` , which
`browse_reply` applies only while the songs list still holds the request's generation and
`CurrentView::Songs` is showing, so a reply after Back or another view is dropped without storing
rows or opening the panel. A non-Artists view or no selected row schedules nothing; an artist with
no songs stores an empty Songs list and opens no panel; a failed fetch takes the usual
`SongsLoadFailed` path and opens no panel. On the
three album levels — `CurrentView::Albums` , `CurrentView::AllAlbums` , and
`CurrentView::RecentlyAdded` — `Play album` follows `Open` and maps to `Message::PlayAlbumSelected` ,
which runs the same album fetch as `Open` and then starts the album's first row; the remote-control
`play-album` command maps to that same message, so it runs the same selected-row action; a non-album view,
a stale epoch, or no selected row schedules nothing. Its fetch replies through
`Message::AlbumPlaybackLoaded` , which `browse_reply` applies only while the songs list still holds
the request's generation and `CurrentView::Songs` is showing, so a reply after Back or another view
is dropped without storing rows or playing. An album with no songs stores an empty Songs list and
starts nothing, and a failed fetch takes the usual `SongsLoadFailed` cache/report path. Once at
least one saved list exists, `Add album to list` follows `Play album` on those same three levels
under the `!player.saved_playlists.is_empty()` gate; it maps to
`Message::AddAlbumToListSelected` , which runs the same selected-row fetch and Songs transition
without starting playback, and its fetch replies through `Message::AlbumSongsToAddLoaded` , which
`browse_reply` applies only while the songs list still holds the request's generation and
`CurrentView::Songs` is showing, so a reply after Back or another view is dropped without storing
rows or opening the panel. A non-album view or no selected row schedules nothing; an album with no
songs stores an empty Songs list and opens no panel; a failed fetch takes the usual
`SongsLoadFailed` path and opens no panel. On the `Playlists` level `Play list` follows `Open`
and maps to `Message::PlaySelectedPlaylist` , which loads the selected row's songs into the
shared `Songs` list and starts the first row. A library playlist row runs the same fetch as
`Open` and replies through `Message::PlaylistPlaybackLoaded` ; a saved list's sentinel row
resolves its stored ids through that list's own play path and replies through
`Message::UserPlaylistPlaybackLoaded` . Both replies are applied only while the songs list still
holds the request's generation and `CurrentView::Songs` is showing, so a reply after Back or
another view is dropped without storing rows or playing. An empty list stores its empty Songs
view and starts nothing, and a failed fetch takes the usual `SongsLoadFailed` path and plays
nothing. `Open` still loads a playlist without starting playback, and a non-`Playlists` view or
no selected row schedules nothing. A saved list's sentinel row also offers `Add list to list`
directly after `Play list` when the caller reports saved-list actions (a library playlist row never
has any): it maps to `Message::AddListToListSelected`, and
`handlers::save_list::open_add_list_to_list` resolves the selected row through
`selected_saved_list_song_ids`, captures that saved list's stored
song ids in stored order, and opens the `ADD TO LIST` panel through the same private
`open_add_to_list_for` core the other add rows use. It schedules no fetch and no Apple Music
request, opens no list, and leaves the view, selection, rows, shared `Songs` list, and playback
unchanged. It is a no-op off `Playlists`, on a library playlist row, with no selected row, or for a
saved list storing no ids, so none of those opens a panel. On the three group levels — `CurrentView::Genres` ,
`CurrentView::Years` , and `CurrentView::Composers` — `Play genre` , `Play year` , and
`Play composer` follow `Open` and map to `Message::PlayGroupSelected` , which
`handlers::browse::selection::play_selected_group` runs: it reads the showing group list's epoch
and selected row, stores that group's already-loaded songs through the same
`show_group_songs` transition the open path uses (setting `SongsOrigin::Genre` , `SongsOrigin::Year` ,
or `SongsOrigin::Composer` for Back), and, when the stored list is non-empty, starts row 0 through
the same `handlers::playback::track_selected` call a row press makes; the remote-control
`play-group` command maps to that same message, so it runs the same selected-row action. A
non-group view or no selected row changes no view, list, selection, or playback; a group with no
songs stores an empty Songs list and starts nothing. The rows are drawn only on those three levels
(`handlers::browse::browse_row_kind` classifies them as `BrowseRowKind::Groups`), and `a_play_group_row_closes_the_menu_and_switches_to_songs` ,
`play_genre_plays_the_selected_genres_first_song_and_back_returns_to_genres` ,
`play_year_plays_the_selected_years_first_song_and_back_returns_to_years` , and
`play_composer_plays_the_selected_composers_first_song_and_back_returns_to_composers` pin the
menu row and the per-level play/Back behavior; `remote_play_group_plays_the_selected_genres_first_song`
pins the remote route end to end. Once at least one saved list exists, `Add genre to list` ,
`Add year to list` , and `Add composer to list` follow that play row on the same three levels under
the `!player.saved_playlists.is_empty()` gate; they map to `Message::AddGroupToListSelected` , which
`handlers::save_list::open_add_group_to_list` runs: it reads the showing group list's epoch and
selected row, resolves the group through the list's `select` , and opens the `ADD TO LIST` panel
with that group's already-loaded `songs` ids in stored order through the shared private
`open_add_to_list_for` , clearing the typed name and note and focusing the name box. It schedules
no fetch and no Apple Music request, and leaves the view, selection, showing rows, shared `Songs`
list, and playback unchanged. A non-group view, no selected row, a stale epoch, or a group with no
songs is a no-op. `an_add_group_to_list_row_opens_the_panel_for_the_selected_groups_songs` and
`an_add_group_to_list_row_is_a_no_op_off_a_group_view_with_no_selection_or_with_no_songs` pin the
row, its panel contents, its unchanged state, and its no-ops;
`a_group_append_panel_submits_every_group_id_in_order` pins the append and one mirrored bulk
request. `File info`
appears on the three song levels — `CurrentView::Songs` , `CurrentView::AllSongs` , and
`CurrentView::RecentlyPlayed` , the same levels `WinampPlayer::file_info_track` resolves a selected
song from — and maps to the Alt+3 toggle `Message::ToggleFileInfo` , so it opens the panel for the
row the menu was opened on and leaves playback unchanged. On those same three song levels
`Play next` follows `File info` ; it queues the selected row for the next forward step and is
labelled `Cancel play next` when that row is already queued (see [Play next queue](#play-next-queue)
). Note that `Remove` , `Crop` , `Clear` , and `Remove duplicates` appear only on the shared **Songs**
buffer, the same `CurrentView::Songs` restriction `handlers::browse::ordering::remove_selected` ,
`crop_to_selected` , `remove_all` , and `remove_duplicates` put on those actions, with
`Crop` drawn directly after `Remove` and `Remove duplicates` drawn directly after `Clear` . `Save list` follows
`save_list::can_save_showing_list` and so appears on all three song levels. `Add to list` follows
`Save list` on those same song levels only while at least one saved list exists (
`!player.saved_playlists.is_empty()` ); with none the row is absent, so the menu never offers an
append that would find no list. `Add all to list` follows `Add to list` under the same gate: it
opens the `ADD TO LIST` panel carrying every song id the showing list draws, in showing order,
without needing a selected row. The selected row's `Move row up` , `Move row down` ,
`Move row to top` , and `Move row to bottom` follow `Add all to list` and precede `Sort` on every level.
`context::row_move_actions` reads the showing list through `row_move_actions_for` without cloning
it: `None` while the list is loading, failed, or has no selected row; otherwise `index > 0` offers
`Move row up` , `index + 1 < len` offers `Move row down` , `index > 1` offers `Move row to top` ,
and `index + 2 < len` offers `Move row to bottom` , so a to-edge row is omitted when the one-place
row already reaches that edge. They map to `Message::MoveSelectedRowUp` ,
`Message::MoveSelectedRowDown` , `Message::MoveSelectedRowToTop` , and
`Message::MoveSelectedRowToBottom` , the same messages the Alt chords and remote `move-row-*`
commands publish. `screen::overlay::apply_overlays` passes `None` for them when
`selected_saved_list` names a saved-list sentinel, so its persistent `Move list up` /
`Move list down` rows never share the menu with the generic row moves. `Rename list` ,
`Move list up` , `Move list down` , `Move list to top` , `Move list to bottom` , and `Delete list`
appear only on the Playlists level when the right-pressed row is a saved list's sentinel
( `row.id == SAVED_PLAYLIST_ROW_ID` ); a library playlist row and every other level draw no such
row. `screen::overlay::apply_overlays` builds the menu's `SavedListActions` from
`handlers::save_list::selected_saved_list` and `BrowseList::in_library_order` : `Rename list` and
`Delete list` always appear for that sentinel, `Move list up` only while the rows are in stored
order and the list has an earlier neighbour, `Move list down` only while they are in stored order
and it has a later neighbour, `Move list to top` only while they are in stored order and the list
is more than one place from the start ( `index > 1` ), and `Move list to bottom` only while they
are in stored order and it is more than one place from the end ( `index + 2 < len` ), because the
one-place row already reaches an adjacent edge. `Rename list`
maps to `Message::RenameSelectedSavedList` , which opens the naming panel in rename mode prefilled
with that list's stored name; its handler re-checks the Playlists view, the selected row, its
sentinel id, and that a saved list still carries the row's name, so a stale row or another view
changes nothing. `Move list up` , `Move list down` , `Move list to top` , and `Move list to bottom`
map to `Message::MoveSelectedSavedListUp` , `Message::MoveSelectedSavedListDown` ,
`Message::MoveSelectedSavedListToTop` , and `Message::MoveSelectedSavedListToBottom` , the same
messages the remote `move-list-up` , `move-list-down` , `move-list-to-top` , and
`move-list-to-bottom` commands deliver; `handlers::save_list::move_selected_saved_list` re-checks
the same saved-row state and the stored-order gate, takes its `SavedListMove` destination (the
neighbouring index for `Up`/`Down`, `0` for `Top`, `len - 1` for `Bottom`), no-ops when that
destination is the current index, rotates the stored slice between the two positions one step so
the lists it passes keep their relative order, rebuilds the sentinel rows through
`refresh_saved_playlist_rows` , and re-selects the moved row at its new index. It schedules no
fetch, Apple Music request, playback, or view change, and the shared persist sweep stores the new
`user_playlist=` order. `Delete list` maps to `Message::DeleteSelectedSavedList` ,
the same message the remote `delete-list` command delivers, whose handler re-checks the Playlists
view, the selected row, its sentinel id, and that a saved list still carries the row's name, so a
stale row or another view changes nothing. It removes exactly that saved list and its row through
`BrowseList::remove_selected_row` , schedules no fetch or Apple Music request, and the shared
persist sweep stores the shortened list. Choosing a row closes the menu and re-dispatches the
message that action publishes elsewhere — `OpenSelected` , `ToggleFileInfo` , `RemoveSelectedBrowse` ,
`RemoveAllBrowse` , `RemoveDuplicatesBrowse` , `ToggleSortMenu` , `ToggleSaveList` ,
`AddToListSelected` , `AddAllToListSelected` , `MoveSelectedSavedListUp` , `MoveSelectedSavedListDown` , `ReloadLibrary` — so
a menu row cannot drift from its action, and each action keeps its own guards (a `Save list` row
over a loading list opens no panel, a `Clear` row bumps the epoch, an `Open` row dispatches that
level's artist/album/track/playlist open message). The row moves re-dispatch their existing
messages, so they keep the chord's one-shot, local reorder that bumps only that list's epoch, keeps
the moved row selected, and leaves the view, search, other lists, playback, and settings unchanged.
The menu adds no gate of its own: outside the drawn menu the same messages behave the same way. The
menu is layout-only and is never persisted.

**Enforced by.** `views::browse::rows::row::row_button` wraps the row's `Button` in an
`iced::widget::MouseArea` whose `on_right_press` publishes `Message::BrowseRowContext` from the
row's cached `RowKey` epoch and position; iced only asks a widget that did not capture the event, so
the left press still reaches the `Button` and the area sees the right press.
`handlers::browse::context` holds the four arms ( `browse_row_context` , `open_browse_context` ,
`browse_context_action` , `close_browse_context` ) and `context_rows_for` ; `row_move_actions` ,
`row_move_actions_for` , and `RowMoveActions` supply the selected row's move rows to that list;
`handlers::browse::selection::play_selected_album` and `album_songs` are the `Play album` row's
selection and shared fetch, `handlers::browse::selection::play_selected_artist` is the `Play
artist` row's selection, and `handlers::browse::fetch::songs_playback_loaded` stores and starts
the replied songs for both plays; `handlers::browse::selection::play_selected_playlist` and
`playlist_songs` are the `Play list` row's selection and shared fetch,
`handlers::browse::fetch::playlist_playback_loaded` stores and starts a library playlist's songs,
and `handlers::save_list::{play_saved_list, user_playlist_playback_loaded}` resolve and play a saved
list; `handlers::browse::selection::add_selected_album_to_list` is the
`Add album to list` row's selection and `handlers::browse::fetch::songs_to_add_loaded`
stores the replied songs and opens the panel through `handlers::save_list::open_add_all_to_list` ;
`handlers::browse::selection::add_selected_artist_to_list` is the
`Add artist to list` row's selection and the same `songs_to_add_loaded` stores the replied
songs and opens the panel through the same `open_add_all_to_list` opener;
`views::browse_context::view_browse_context_overlay` draws the panel through
`views::modal::modal_overlay` and `panel_heading` ;
`handlers::save_list::delete_selected_saved_list` is the `Delete list` row's handler,
`handlers::save_list::move_selected_saved_list` is the move rows' handler,
`handlers::save_list::selected_saved_list` and `BrowseList::in_library_order` feed its
`SavedListActions` , `handlers::save_list::rename_list_selected` is the `Rename list` row's handler,
`handlers::save_list::rename_selected_saved_list` performs the remote `rename-list` command's direct
rename, and `handlers::save_list::open_add_to_list` is the `Add to list` row's handler,
`handlers::save_list::open_add_all_to_list` is the `Add all to list` row's handler,
`handlers::save_list::open_add_list_to_list` is the `Add list to list` row's handler, and
`handlers::save_list::open_add_group_to_list` is the `Add genre to list` , `Add year to list` , and
`Add composer to list` row's handler;
`WinampPlayer::browse_context_open` is the flag `screen::overlay::apply_overlays` reads (and skips
while shaded), and `close_transient_panels` and `transient_panel_open` are its closer and its read
side.

**Pinned by.**
- `a_right_press_selects_the_row_and_opens_the_menu` (in `src/ui/tests/browse_context_tests.rs`)
- `a_right_press_rejects_a_stale_epoch_and_an_out_of_range_row` (in `src/ui/tests/browse_context_tests.rs`)
- `a_right_press_replaces_the_menu_from_another_and_closes_the_other_panels` (in `src/ui/tests/browse_context_tests.rs`)
- `the_close_row_and_escape_close_the_menu_without_running_an_action` (in `src/ui/tests/browse_context_tests.rs`)
- `shift_f10_maps_to_the_browse_context_menu` (in `src/ui/tests/shortcuts_tests.rs`)
- `open_browse_context_opens_the_menu_for_the_selected_row_without_navigating` (in `src/ui/tests/browse_context_open_tests.rs`)
- `open_browse_context_follows_the_moved_selection` (in `src/ui/tests/browse_context_open_tests.rs`)
- `open_browse_context_with_no_selection_opens_no_menu` (in `src/ui/tests/browse_context_open_tests.rs`)
- `open_browse_context_closes_another_panel_before_opening` (in `src/ui/tests/browse_context_open_tests.rs`)
- `open_browse_context_restores_a_shaded_window` (in `src/ui/tests/browse_context_open_tests.rs`)
- `context_rows_for_lists_each_levels_actions` (in `src/ui/tests/browse_context_level_rows_tests.rs`)
- `row_move_rows_follow_the_selection_and_edges` (in `src/ui/tests/browse_context_move_row_tests.rs`)
- `choosing_a_move_row_moves_the_selected_row_like_the_chord` (in `src/ui/tests/browse_context_move_row_tests.rs`)
- `row_move_rows_draw_between_add_to_list_and_sort_and_fit_the_window` (in `src/ui/views/tests/browse_context.rs`)
- `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `move_rows_draw_only_for_a_side_with_a_stored_neighbour` (in `src/ui/views/tests/browse_context.rs`)
- `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `a_rename_list_row_opens_the_prefilled_naming_panel_and_closes_the_menu` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `a_rename_list_row_changes_nothing_for_a_library_row_or_no_selection` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `an_add_list_to_list_row_opens_the_panel_for_the_saved_lists_stored_ids` (in `src/ui/tests/browse_context_tests.rs`)
- `add_list_to_list_submitted_appends_every_source_id_to_the_named_target` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `add_list_to_list_submitted_sends_one_bulk_append_for_a_mirrored_target` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `add_list_to_list_is_a_noop_off_playlists_on_a_library_row_with_no_selection_or_for_an_empty_list` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `a_selected_saved_playlist_draws_its_list_rows` (in `src/ui/views/tests/browse_context.rs`)
- `move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected` (in `src/ui/tests/saved_list_order_tests.rs`)
- `move_selected_saved_list_to_edges_shifts_and_reselects` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_to_edge_commands_shift_and_reselect` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_to_edge_commands_are_noops_off_playlists_at_edges_and_out_of_order` (in `src/ui/tests/saved_list_order_tests.rs`)
- `move_selected_saved_list_is_a_noop_without_a_neighbour_or_in_stored_order` (in `src/ui/tests/saved_list_order_tests.rs`)
- `delete_selected_saved_list_removes_the_row_and_the_saved_entry` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `a_deleted_saved_lists_in_flight_resolution_does_not_reopen_it` (in `src/ui/tests/saved_list_open_tests.rs`)
- `deleting_another_saved_list_keeps_a_pending_resolution` (in `src/ui/tests/saved_list_open_tests.rs`)
- `an_open_row_plays_the_selected_song_and_closes_the_menu` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_file_info_row_opens_the_panel_for_the_right_clicked_song_and_closes_the_menu` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_remove_row_drops_the_selected_song_and_closes_the_menu` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_clear_row_empties_the_showing_songs_and_closes_the_menu` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_remove_duplicates_row_dedupes_the_songs_and_closes_the_menu` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_sort_row_closes_the_menu_and_opens_the_sort_panel` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_save_list_row_closes_the_menu_and_opens_the_naming_panel` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_save_list_row_opens_on_the_flat_song_lists` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_save_list_row_is_a_noop_where_the_button_is_one` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `an_add_to_list_row_closes_the_menu_and_opens_the_panel_for_the_right_clicked_song` (in `src/ui/tests/browse_context_tests.rs`)
- `an_add_all_to_list_row_opens_the_panel_for_the_whole_showing_list` (in `src/ui/tests/browse_context_tests.rs`)
- `add_to_list_draws_after_save_list_only_when_saved_lists_exist` (in `src/ui/views/tests/browse_context.rs`)
- `a_reload_row_closes_the_menu_and_refetches` (in `src/ui/tests/browse_context_row_action_tests.rs`)
- `a_menu_row_on_a_closed_menu_still_runs_its_action` (in `src/ui/tests/browse_context_tests.rs`)
- `a_right_press_on_a_song_row_publishes_its_epoch_and_position` (in `src/ui/tests/browse_context_tests.rs`)
- `a_right_press_works_on_every_browse_level` (in `src/ui/tests/browse_context_tests.rs`)
- `a_right_press_on_a_failed_or_empty_list_opens_no_menu` (in `src/ui/tests/browse_context_tests.rs`)
- `context_menu_draws_the_heading_and_the_levels_rows` (in `src/ui/views/tests/browse_context.rs`)
- `context_rows_publish_their_action_and_close_from_close_and_backdrop` (in `src/ui/views/tests/browse_context.rs`)
- `play_next_draws_after_file_info_on_song_levels_and_flips_to_cancel` (in `src/ui/views/tests/browse_context.rs`)
- `a_play_album_row_closes_the_menu_and_switches_to_songs` (in `src/ui/tests/browse_context_play_add_tests.rs`)
- `a_play_artist_row_closes_the_menu_and_switches_to_songs` (in `src/ui/tests/browse_context_play_add_tests.rs`)
- `play_artist_loads_every_album_song_in_order_and_plays_the_first` (in `src/ui/tests/browse_play_add_tests.rs`)
- `play_artist_is_a_no_op_off_artists_or_with_no_selected_row` (in `src/ui/tests/browse_play_add_tests.rs`)
- `play_artist_with_no_songs_plays_nothing` (in `src/ui/tests/browse_play_add_tests.rs`)
- `an_artist_playback_reply_after_leaving_songs_is_dropped` (in `src/ui/tests/browse_play_add_tests.rs`)
- `a_play_list_row_closes_the_menu_and_loads_the_playlists_songs` (in `src/ui/tests/browse_context_play_add_tests.rs`)
- `play_list_loads_the_library_playlists_songs_and_plays_the_first` (in `src/ui/tests/browse_play_add_tests.rs`)
- `play_album_loads_the_albums_songs_and_plays_the_first` (in `src/ui/tests/browse_play_add_tests.rs`)
- `play_album_from_each_album_list_fetches_that_albums_songs` (in `src/ui/tests/browse_play_add_tests.rs`)
- `play_album_with_no_songs_plays_nothing` (in `src/ui/tests/browse_play_add_tests.rs`)
- `a_play_album_reply_after_leaving_songs_is_dropped` (in `src/ui/tests/browse_play_add_tests.rs`)
- `open_playlist_still_loads_without_playing` (in `src/ui/tests/browse_play_add_tests.rs`)
- `a_playlist_play_reply_after_leaving_songs_is_dropped` (in `src/ui/tests/browse_play_add_tests.rs`)
- `an_add_album_to_list_row_fetches_the_album_and_opens_the_panel_for_its_songs` (in `src/ui/tests/browse_context_play_add_tests.rs`)
- `an_add_album_to_list_row_is_a_no_op_off_the_album_levels_and_with_no_selection` (in `src/ui/tests/browse_context_play_add_tests.rs`)
- `an_album_append_reply_after_back_or_another_view_opens_no_panel` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `an_album_append_panel_submits_every_album_id_in_order` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `browse_context_up_and_down_clamp_at_the_first_and_last_row` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `browse_context_reopening_starts_the_highlight_at_the_first_row` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `browse_context_activate_runs_each_row_exactly_like_its_mouse_click` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `browse_context_activate_on_close_closes_without_acting` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `browse_context_activate_with_a_stale_index_runs_nothing` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `browse_context_navigation_messages_do_nothing_while_the_menu_is_closed` (in `src/ui/tests/browse_context_navigation_tests.rs`)
- `message_for_browse_context_maps_up_down_enter_and_falls_back` (in `src/ui/shortcuts/tests.rs`)

## Play next queue

**Guarantee.** The browse context menu's `Play next` row on the three song levels — `Songs`, `All
Songs`, and `Recently Played` — and the Jump to File panel's `Enqueue` button (see
`## Jump to File panel`) queue exactly one row to play on the next forward step, both writing
through `handlers::browse::context::queue_play_next`. Choosing the menu's row changes no selection,
view, playback, or setting; choosing it again on the same row clears the queue.
`handlers::browse::context::queue_play_next` stores the queue for both routes, refusing a
missing list, a mismatched epoch, or an index with no row. The pending queue is
`WinampPlayer::play_next: Option<PlayNext>`, binding the showing view, that song list's epoch, the
row index, and the row's `Song::id`.
`handlers::browse::context::play_next_matches_selection` reports whether all four still name the
selected row, which the menu uses to label the row `Cancel play next`. The remote-control
`play-next` command maps to the same `Message::PlayNextSelected` and `play_next_selected` handler
the menu row calls, just as the remote-control `play-album` command maps to the menu's `Play album`
message.
`handlers::playback::stepping::take_play_next` consumes the queue and returns its `(epoch, index)`
only while the view matches, the epoch matches the showing list, and the row at that index still
carries the stored id; otherwise it drops the queue and returns `None`. `step_track` calls it on a
forward step after the Previous restart branch and before the Shuffle/Repeat arithmetic, so the
queued row wins over Shuffle, Repeat, and the list's end; Previous never calls it.
`handlers::playback::preview::playback_finished` calls it after the Stop after current and Manual
advance early stops and before the Shuffle-round-end and `url:` stops, so a natural end selects the
queued row, while those two settings still stop and leave it queued for a later Next. The queue is
layout-only and never persisted, so a relaunch has none; a view change, list epoch change, or
changed row id drops it unplayed and the ordinary arithmetic runs. On `Songs`, `All Songs`, and
`Recently Played`, the queued row's right-aligned length label reads `Next` before the length
(`Next  3:30`, or `Next  --:--` when the length is unknown); queueing another row moves the
marker, cancelling or consuming the queue removes it, and a queue whose view, epoch, index, or
song id no longer names a row in the showing list draws no marker. The marker is derived each
frame from the queue and the showing list, never stored: it changes no row height, pitch, colors,
selection, or playing marker, adds no queue state or setting, and appears on no other browse
level.

**Enforced by.** `WinampPlayer::play_next` and the `PlayNext` binding live in `player`, and
`PlayNext::current_index` is the one test for whether the queue still names a row in the showing
list; `handlers::browse::context::{queued_row, play_next_matches_selection, play_next_selected,
queue_play_next}` expose the queued row, capture and toggle the queue, and the Jump to File
`Enqueue` handler writes through `queue_play_next`; `Command::PlayNext.message` maps the
remote-control `play-next` command to `Message::PlayNextSelected`;
`views::browse_context::view_browse_context_overlay` receives the match flag from
`screen::overlay::apply_overlays` and draws the label through `context_rows_for`;
`screen::library::view_library` derives the row marker once per frame and threads it through
`views::browse::{view_songs, view_all_songs, view_recently_played}` into
`views::browse::rows::scrollable_list`, which composes the `Next` label;
`handlers::playback::stepping::take_play_next` is the consume-and-drop guard `step_track` and
`handlers::playback::preview::playback_finished` call.

**Pinned by.**
- `play_next_draws_after_file_info_on_song_levels_and_flips_to_cancel` (in `src/ui/views/tests/browse_context.rs`)
- `choosing_play_next_changes_nothing_until_the_next_forward_step` (in `src/ui/tests/play_next_tests.rs`)
- `a_queued_last_row_wins_next_over_repeat_off_and_shuffle` (in `src/ui/tests/play_next_tests.rs`)
- `a_queued_row_on_a_flat_song_list_plays_that_lists_row` (in `src/ui/tests/play_next_tests.rs`)
- `the_step_after_a_queued_row_follows_the_normal_rule` (in `src/ui/tests/play_next_tests.rs`)
- `a_finished_preview_selects_the_queued_row` (in `src/ui/tests/play_next_tests.rs`)
- `reopening_the_menu_on_the_queued_row_cancels_it` (in `src/ui/tests/play_next_tests.rs`)
- `queueing_another_row_replaces_the_pending_one` (in `src/ui/tests/play_next_tests.rs`)
- `a_view_change_discards_the_queue_unplayed` (in `src/ui/tests/play_next_tests.rs`)
- `a_reload_epoch_change_discards_the_queue_unplayed` (in `src/ui/tests/play_next_tests.rs`)
- `a_changed_row_id_discards_the_queue_unplayed` (in `src/ui/tests/play_next_tests.rs`)
- `queued_row_tracks_the_pending_queue` (in `src/ui/tests/play_next_tests.rs`)
- `queued_row_hides_a_stale_queue` (in `src/ui/tests/play_next_tests.rs`)
- `scrollable_list_marks_the_queued_row` (in `src/ui/views/tests/browse_list.rs`)
- `root_view_draws_the_next_marker_on_the_queued_row_of_each_song_level` (in `src/ui/tests/root_view_levels_tests.rs`)
- `scrollable_list_reuses_unchanged_rows_and_rebuilds_only_changed_keys` (in `src/ui/views/tests/browse_list.rs`)
- `stop_after_current_stops_a_natural_end_and_keeps_the_queue_for_next` (in `src/ui/tests/play_next_tests.rs`)
- `manual_advance_stops_a_natural_end_and_keeps_the_queue_for_next` (in `src/ui/tests/play_next_tests.rs`)
- `previous_never_consumes_the_queue` (in `src/ui/tests/play_next_tests.rs`)
- `a_fresh_player_has_no_pending_row` (in `src/ui/tests/play_next_tests.rs`)
- `play_next_is_a_noop_without_a_selected_row_or_on_another_level` (in `src/ui/tests/play_next_tests.rs`)

## Browse playing-row visibility

**Guarantee.** When Next, Previous (including Shuffle's retrace of the tracks actually played),
the preview-end advance, a Ctrl+Z / Ctrl+B edge jump, or a keypad 1/3 ten-song jump lands on a
song while a song list (`CurrentView::Songs`, `CurrentView::AllSongs`, or
`CurrentView::RecentlyPlayed`) is showing, the update loop reveals that row in the browse list —
scrolling only as far as needed to show it fully: to the row's top when the row is above the
viewport, to its bottom edge when it is below, and not at all when it is already fully visible —
in addition to scheduling the existing `TrackSelected`.
Row `index` spans from `BROWSE_LIST_PADDING + index * BROWSE_ROW_HEIGHT` for one
`BROWSE_ROW_HEIGHT`. `BROWSE_ROW_HEIGHT` is the laid-out vertical pitch between consecutive browse
rows: every shared row title stays on one line — hard line breaks are flattened to spaces and a
title wider than its column is clipped there — so no title can make its row taller or draw under the
right-aligned label. `BROWSE_LIST_PADDING` is the list's top padding, which the row geometry
includes. A later row therefore cannot drift out of view from a stale constant; iced clamps a
reveal that would pass the list's top or end. A direct row press does not scroll — the pressed row
is already in view — and stepping while another browse level is showing does not scroll, since
only a song list carries the `▶` playing marker. Top, Back, and every list-opening navigation keep
their existing snap-to-top behavior, and playback, selection, sorting, row text, and audio behavior
are unchanged.

**Enforced by.** `views::BROWSE_ROW_HEIGHT` and `views::BROWSE_LIST_PADDING` in
`src/ui/views/browse/rows/` are the one pitch and padding `scrollable_list` lays its rows
out with, and `scrollable_list` flattens title line breaks and clips each title to its
column, so every row keeps that pitch and stays inside its column;
`handlers::browse::scroll::reveal_browse_row` in `src/ui/handlers/browse/scroll.rs` reads the
list's current offset and viewport height and schedules the minimal absolute offset computed by
`reveal_offset` from the browse row's top and height, and
`handlers::browse::scroll::scroll_browse_to_playing_row` gates it on the
current view, and `handlers::playback::select_landed_track` batches that
reveal with `TrackSelected`. The stepping handlers —
`handlers::playback::stepping::step_track`,
`handlers::playback::stepping::jump_to_edge_track`,
`handlers::playback::stepping::jump_ten_tracks`, and
`handlers::playback::stepping::step_album` — and
`handlers::playback::preview::playback_finished` all land through that helper,
so Next, Previous, a shuffled retrace, an edge jump, a ten-song jump, an album
step, and a natural preview end all follow the landed row.

**Pinned by.**
- `scrollable_list_clips_an_overlong_title_to_its_column` (in `src/ui/views/tests/browse_list.rs`)
- `browse_row_height_matches_the_laid_out_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_crlf_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `next_and_previous_reveal_the_landed_row_only_when_it_leaves_the_viewport` (in `src/ui/tests/stepping_tests.rs`)
- `edge_jumps_scroll_the_showing_song_list` (in `src/ui/tests/stepping_tests.rs`)
- `a_finished_preview_scrolls_the_song_list_to_the_advanced_row` (in `src/ui/tests/preview_end_tests.rs`)
- `a_finished_preview_within_the_viewport_does_not_scroll` (in `src/ui/tests/preview_end_tests.rs`)
- `a_ten_song_jump_reveals_the_landed_row` (in `src/ui/tests/jump_tests.rs`)
- `a_row_above_the_viewport_reveals_at_its_top` (in `src/ui/handlers/browse/scroll.rs`)
- `a_row_below_the_viewport_reveals_at_its_bottom` (in `src/ui/handlers/browse/scroll.rs`)
- `a_visible_row_needs_no_scroll` (in `src/ui/handlers/browse/scroll.rs`)
- `a_row_above_a_viewport_shorter_than_one_row_reveals_at_its_top` (in `src/ui/handlers/browse/scroll.rs`)
- `a_row_below_a_viewport_shorter_than_one_row_reveals_at_its_bottom` (in `src/ui/handlers/browse/scroll.rs`)
- `a_row_flush_with_either_viewport_edge_needs_no_scroll` (in `src/ui/handlers/browse/scroll.rs`)
- `reveal_offset_uses_the_callers_row_geometry` (in `src/ui/handlers/browse/scroll.rs`)
- `stepping_while_another_browse_level_shows_does_not_scroll` (in `src/ui/tests/stepping_tests.rs`)
- `a_row_press_does_not_scroll_the_list` (in `src/ui/tests/scroll_tests.rs`)

## Browse keyboard scrolling

**Guarantee.** A plain or Shift-held `Home` key press snaps the showing browse list to its first
row, exactly like the `Top` button, and `End` snaps it to its last row. `Page Up` and `Page Down`
(plain or Shift-held) instead scroll that list one page of `BROWSE_PAGE_HEIGHT` — eight
`BROWSE_ROW_HEIGHT` rows — in the matching direction, relative to the list's current offset.
Every one of these keys is a view-scroll operation only: they change no current view, rows or row
order, selection, typed query, search-active flag, or playback state, and they schedule no fetch
or playback task. The remote `scroll-top`, `scroll-bottom`, `scroll-page-up`, and
`scroll-page-down` commands publish these same four messages, so a remote press scrolls the
showing list exactly like the local control. In shade mode, and while the `PL` button has hidden the library section, no
browse list is built, so the scroll operation has no target and nothing moves; iced clamps the
offset at the list's bounds, so paging past either end leaves
the list at that end and a short list stays put. While the `Search library` box is focused, its
`TextInput` captures Home and End for editing the query rather than scrolling the list, as it
captures Backspace. Ctrl/Alt/Logo chords with Home, End, Page Up, or Page Down stay unbound.

**Enforced by.** `shortcuts::classic::shortcut` in `src/ui/shortcuts/classic.rs` maps `Home` to
`Message::ScrollBrowseToTop`, `End` to `Message::ScrollBrowseToBottom`, `Page Down` to
`Message::ScrollBrowsePageDown`, and `Page Up` to `Message::ScrollBrowsePageUp` after its
Control/Alt/Logo chord guard. `src/ui/mod.rs` routes the four messages to
`handlers::browse::scroll::scroll_browse_to_top`/`_bottom` and `scroll_browse_page_up`/`_down`.
The snap handlers in `src/ui/handlers/browse/scroll.rs` share a `snap_to` call, while the page
handlers share
`scroll_browse_by`, which calls iced's `scroll_by` with `y = ±views::BROWSE_PAGE_HEIGHT`; both
target the stable `views::BROWSE_LIST_ID` that every `views::browse::scrollable_list` carries.

**Pinned by.**
- `scroll_browse_to_bottom_schedules_a_scroll_task` (in `src/ui/tests/scroll_tests.rs`)
- `scroll_browse_page_keys_schedule_page_sized_scrolls` (in `src/ui/tests/scroll_tests.rs`)
- `remote_scroll_commands_schedule_the_showing_lists_scrolls` (in `src/ui/tests/scroll_tests.rs`)
- `shade_mode_builds_no_browse_scroll_target` (in `src/ui/tests/shade_tests.rs`)
- `toggle_library_panel_hides_and_restores_the_library_section` (in `src/ui/tests/panels_tests.rs`)
- `message_for_maps_home_and_end_to_browse_scroll` (in `src/ui/shortcuts/tests.rs`)
- `message_for_maps_page_keys_to_browse_paging` (in `src/ui/shortcuts/tests.rs`)
- `shortcut_ignores_chord_modifiers` (in `src/ui/shortcuts/tests.rs`)

**History.** Added with the Home and End keyboard scrolling alongside the existing Top button;
extended with the Page Up and Page Down one-page scrolling, then with the four remote scroll
commands.

## Configurable keymap

**Guarantee.** The settings file's `key-<action>=<keysym>` rows may move a configurable classic
binding or, with an empty value, unbind it. The action names are the settings keymap's table
(`previous`, `previous-album`, `play`, `pause`, `stop`, `fade-out`, `next`, `next-album`, `repeat`, `shuffle`, `always-on-top`,
`time-display`, `equalizer-panel`, `library-panel`, `preferences`, `jump-file`, `play-url`, `save-list`, `bookmarks`, `visualization-window`, `open-selected`, `open-browse-context`, `back`, `remove-selected`,
`scroll-top`, `scroll-bottom`, `scroll-page-down`, `scroll-page-up`, `reload-library`,
`volume-up`, `volume-down`, `balance-left`, `balance-right`, `seek-backward`, `seek-forward`, `search`, `first-track`,
`last-track`, `reverse-browse`, `randomize-browse`, `window-shade`, `jump-time`,
`stop-after-current`, `remove-all`, `move-browse-selection-up`, `move-browse-selection-down`,
`about`, `move-row-up`, `move-row-down`, `move-row-to-top`, `move-row-to-bottom`); a keysym is one
non-whitespace, non-control character or a named key (`enter`, `backspace`, `delete`, `home`, `end`,
`pageup`, `pagedown`, `up` (`arrowup`), `down` (`arrowdown`), `left` (`arrowleft`),
`right` (`arrowright`), `f1`–`f12`) with optional `ctrl+` (`control+`
may spell it), `shift+`, `alt+`, and `logo+` (`cmd+` may spell it) prefixes, each at most once (a
repeated modifier, including two spellings of the same one such as
`ctrl+control`, is malformed); a character keysym is folded to ASCII lowercase, so `J` and `j` are the same chord and
one cannot be claimed while the other is saved. An override wins a collision with another action's untouched default, and once an
action is moved its old default chord publishes nothing — including the classic table's
Shift-tolerant form of that chord (Shift+S after S, Ctrl+Shift+Up after Ctrl+Up), except where
that shifted chord is itself another action's binding (Shift+V still fades out after Stop moves,
and Ctrl+Shift+R still shuffles after Ctrl+R moves). The album steps are the case that proves the
rule: Shift+B and Shift+Z are `next-album`'s and `previous-album`'s own exact defaults, extending
plain B and Z with a step to the first song of the next or previous contiguous artist-and-album
run, so moving or unbinding either album action stops its shifted chord instead of falling back
to a one-track Next or Previous. With no rows, every classic binding
stays exactly as before. An unknown action, malformed keysym, or keysym another override already
claims leaves that action with the binding it already had — its classic one unless an earlier
row moved it — and reports the line, like every other unusable settings value, with the report
naming which of the three rules it broke (and, for an already-claimed keysym, the action whose
override holds it). The Preferences panel's key row is a second editor for the same map: its
`Current:` line renders a saved chord as its canonical keysym, `Unbound` for a saved empty value,
and `<chord> (default)` for an action with no override (two classic chords joined with `or`);
`Set` calls `Keymap::set` with the same three refusal rules, `Clear` writes an empty value,
`Default` calls `Keymap::clear_override`, and `Reset all` calls `Keymap::clear_overrides`. The
remote `reset-keys` command calls the same `Keymap::clear_overrides` step without opening,
reading, or writing the panel: it works while the panel is closed, leaves an open panel and its
key row's box text and note untouched, and its emptied map reaches the settings snapshot like
any other change. The remote `set-key` command calls the same `Keymap::set` step on the value's
`action=keysym` pair split on its first `=` with both sides trimmed, without opening, reading,
or writing the panel: it works while the panel is closed, leaves an open panel and its key row's
box text and note untouched, and an accepted binding reaches the settings snapshot like any other
change. A value the keymap refuses — an unknown action, a malformed keysym, a chord another saved
override claims, or a value with no `=` — leaves the map untouched and prints one stderr line
naming the problem. Before the socket is resolved, `--set-key` refuses the same rules client-side
plus a blank side around the pair's first `=`, and — only when the settings file loads and proves
it — a chord another saved override already claims, naming the claiming action; with no readable
settings file the command rides the wire unchanged and the running instance's handler answers.
An accepted panel change updates the running window's map at once and reaches
the settings snapshot through the same save point as every other setting. Bindings the
mapper matches by physical key position (Alt+E, Alt+G,
Alt+O, Alt+P, Alt+3, Ctrl+Shift+1), the top-row percent digits (`1`–`9` and `0`), keypad digits, media
keys, and the transient panels' own Up/Down/Enter captures stay fixed.

**Enforced by.** `src/settings/keymap/mod.rs` parses and stores the overrides, its
`actions` child holds the classic default table, and its
`binding_text`, `clear_override`, and `clear_overrides` helpers render and edit the saved map for
the Preferences panel; the key-row handlers in `src/ui/handlers/preferences/keys.rs` call
`Keymap::set` (the same validator) and are reached by the `Message::PreferencesKeyActionPicked`,
`PreferencesKeyBindingChanged`, `PreferencesKeyBindingSubmitted`,
`PreferencesKeyBindingCleared`, `PreferencesKeyBindingDefaulted`, and `PreferencesKeymapReset`
variants; the remote `reset_keys_remote` handler in the same file calls
`Keymap::clear_overrides` with no panel guard and no panel-state writes, and is reached by
`Message::ResetKeysRemote`; the remote `set_key_remote` handler in the same file calls
`Keymap::set` on the pair's trimmed sides with no panel guard and no panel-state writes, reports
a refusal on one stderr line through its pure `set_key_pair_report` and `set_key_refusal_report`
helpers, and is reached by `Message::SetKeyRemote`; `cli::set_key_refusal` in `src/cli/errors.rs`
applies the pair shape, the action vocabulary, the keysym grammar, and — against a loaded settings
file — the saved overrides' claims before the socket is resolved, from the
`Remote` arm's pre-send guard in `src/cli/remote.rs`; `shortcuts::message_for_with` in `src/ui/shortcuts.rs` checks saved
overrides first, then the untouched classic defaults, then suppresses a moved action's old
defaults before falling through to `classic_message_for`. The subscription carries the adopted keymap into its recipe
(`KeyboardListener` in `src/ui/subscriptions/mod.rs`), and its identity includes the keymap so a
changed table is a new subscription. The local `--print-actions` flag is the command-line
listing of this table: it prints every action name, one per line in table order, and exits 0
without reading anything, so the names `--set-key` accepts never depend on the docs keeping
step with the table.

**Pinned by.**
- `keysyms_parse_and_render_canonically` (in `src/settings/keymap/tests.rs`)
- `a_character_keysym_is_folded_to_lowercase` (in `src/settings/keymap/tests.rs`)
- `every_parsed_keysym_renders_back_to_itself` (in `src/settings/keymap/tests.rs`)
- `every_named_key_uses_one_canonical_spelling` (in `src/settings/keymap/tests.rs`)
- `the_arrow_aliases_render_as_the_canonical_arrow_names` (in `src/settings/keymap/tests.rs`)
- `rebinding_an_action_releases_its_old_chord` (in `src/settings/keymap/tests.rs`)
- `malformed_keysyms_are_rejected` (in `src/settings/keymap/tests.rs`)
- `an_empty_value_unbinds_and_a_bad_action_is_rejected` (in `src/settings/keymap/tests.rs`)
- `a_second_override_for_the_same_keysym_is_rejected` (in `src/settings/keymap/tests.rs`)
- `set_reports_which_rule_refused_the_binding` (in `src/settings/keymap/tests.rs`)
- `an_already_claimed_refusal_names_the_claiming_action` (in `src/settings/keymap/tests.rs`)
- `binding_text_names_a_saved_chord_an_unbind_and_the_classic_default` (in `src/settings/keymap/tests.rs`)
- `clear_override_restores_one_action_and_clear_overrides_restores_every_action` (in `src/settings/keymap/tests.rs`)
- `overrides_are_listed_in_action_name_order` (in `src/settings/keymap/tests.rs`)
- `keymap_lines_round_trip_and_report_their_bad_forms` (in `src/settings/tests.rs`)
- `a_saved_keymap_rebinds_and_unbinds_next_without_changing_the_default_table` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `a_saved_visualization_window_chord_replaces_ctrl_shift_e` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `message_for_maps_l_to_the_library_panel` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_library_panel_chord_replaces_l` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_chord_replaces_its_actions_default` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `a_moved_letter_action_swallows_its_shifted_default` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `message_for_maps_shift_b_and_shift_z_to_the_album_steps` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `a_moved_album_action_leaves_its_shifted_chord_unbound` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `the_album_actions_render_their_defaults_and_round_trip_overrides` (in `src/settings/keymap/tests.rs`)
- `shift_b_and_shift_z_presses_step_between_albums` (in `src/ui/tests/stepping_tests.rs`)
- `a_moved_named_key_action_swallows_its_shifted_default` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `every_configurable_default_chord_publishes_its_action` (in `src/ui/shortcuts/tests.rs`)
- `each_transient_menu_mapper_routes_a_saved_override_and_swallows_its_old_chord` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `a_named_key_override_does_not_move_the_transient_menus_own_capture` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `the_jump_file_mapper_routes_a_saved_override_and_swallows_its_old_chord` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `the_jump_file_panel_keeps_capturing_its_four_keys_under_a_saved_keymap` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `the_keymap_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_keymap_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_preferences_seeds_the_first_key_action_and_an_empty_box` (in `src/ui/tests/preferences_key_tests.rs`)
- `picking_a_key_action_moves_the_row_and_clears_the_box_and_note` (in `src/ui/tests/preferences_key_tests.rs`)
- `setting_a_binding_applies_live_and_reaches_the_saved_snapshot` (in `src/ui/tests/preferences_key_tests.rs`)
- `an_empty_set_shows_the_type_a_key_note_and_changes_nothing` (in `src/ui/tests/preferences_key_tests.rs`)
- `a_malformed_keysym_shows_the_note_and_leaves_the_keymap_alone` (in `src/ui/tests/preferences_key_tests.rs`)
- `a_claimed_keysym_names_the_claiming_action_and_changes_nothing` (in `src/ui/tests/preferences_key_tests.rs`)
- `clear_unbinds_the_selected_action_and_leaves_the_others_alone` (in `src/ui/tests/preferences_key_tests.rs`)
- `default_restores_one_classic_binding_and_keeps_the_other_overrides` (in `src/ui/tests/preferences_key_tests.rs`)
- `reset_all_clears_every_override_and_the_next_snapshot` (in `src/ui/tests/preferences_key_tests.rs`)
- `reset_keys_remote_clears_every_override_with_the_panel_closed` (in `src/ui/tests/preferences_key_tests.rs`)
- `reset_keys_remote_with_the_panel_open_leaves_the_panel_and_row_alone` (in `src/ui/tests/preferences_key_tests.rs`)
- `reset_keys_remote_with_no_overrides_writes_nothing` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_takes_one_non_blank_action_keysym_value` (in `src/cli/tests.rs`)
- `set_key_argument_text_names_the_shape_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `set_key_pair_text_names_the_pair_rule_and_escapes_the_value` (in `src/cli/tests/flag_argument_text.rs`)
- `set_key_unknown_action_text_names_the_rule_and_the_nearest_action` (in `src/cli/tests/flag_argument_text.rs`)
- `set_key_malformed_keysym_text_names_the_action_and_the_grammar` (in `src/cli/tests/flag_argument_text.rs`)
- `set_key_claimed_text_names_the_pair_and_the_claiming_action` (in `src/cli/tests/flag_argument_text.rs`)
- `set_key_refusal_applies_the_pair_action_keysym_and_claim_rules_in_order` (in `src/cli/tests/flag_argument_text.rs`)
- `the_set_key_action_vocabulary_is_pinned_literally` (in `src/cli/tests/flag_argument_text.rs`)
- `a_set_key_line_without_a_value_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `every_command_parses_back_from_its_wire_line` (in `src/ipc/tests/command_mapping.rs`)
- `set_key_remote_binds_one_action_with_the_panel_closed` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_remote_with_the_panel_open_leaves_the_panel_and_row_alone` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_remote_trims_the_pairs_sides` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_remote_with_an_empty_keysym_unbinds_through_the_maps_own_rule` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_remote_with_no_equals_sign_changes_nothing` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_remote_refusals_leave_the_map_alone` (in `src/ui/tests/preferences_key_tests.rs`)
- `the_set_key_remote_reports_name_the_value_and_the_broken_rule` (in `src/ui/tests/preferences_key_tests.rs`)
- `set_key_without_a_value_refusal_prints_the_pair_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `set_key_without_an_equals_sign_refusal_prints_the_pair_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `set_key_with_an_unknown_action_refusal_suggests_the_nearest_action_and_exits_2` (in `tests/refusal_arms.rs`)
- `set_key_with_a_malformed_keysym_refusal_prints_the_grammar_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `set_key_refuses_a_chord_a_saved_override_already_claims_before_the_socket` (in `tests/set_key_claim_diagnostic.rs`)
- `the_claiming_actions_own_pair_rides_the_wire` (in `tests/set_key_claim_diagnostic.rs`)
- `a_different_chord_rides_the_wire_even_when_another_action_holds_one` (in `tests/set_key_claim_diagnostic.rs`)
- `an_unbound_action_holds_no_chord_to_claim` (in `tests/set_key_claim_diagnostic.rs`)
- `an_adopted_saved_binding_seeds_the_current_line` (in `src/ui/tests/preferences_key_tests.rs`)
- `key_row_handlers_are_noops_while_the_panel_is_closed` (in `src/ui/tests/preferences_key_tests.rs`)
- `preferences_key_row_draws_its_labels_and_buttons_publish_their_messages` (in `src/ui/views/tests/preferences.rs`)

**History.** Added with the configurable-keymap plan on 2026-12-11; before it the classic table
was hardcoded and only the settings file could edit it. The refused-row report was changed on
2026-12-11 to name the broken rule (unknown action, malformed keysym, or an already-claimed
keysym) instead of the generic unusable-value wording. Later that day the already-claimed report
began naming the action whose override holds the chord, and the refused-row guarantee was
corrected to say the action keeps the binding it already had (not necessarily its classic one).
On 2026-12-12 the parser stopped accepting a modifier twice (`ctrl+ctrl+j`, or `cmd+logo+j`)
and started refusing a whitespace or control character as the key half; the keysym grammar said
so, including the `control+` and `cmd+` spellings.
Later that day the Preferences panel gained a key row that edits the same map live: it shows the
current binding, binds through the same validator, unbinds with `Clear`, restores one action with
`Default`, and drops every override with `Reset all`. On 2026-12-17 the remote `reset-keys`
command joined it, running the same clear step with the panel closed or open and no panel-state
writes. Later that day the remote `set-key` command joined it, binding one action through the
same `Set` validator with the panel closed or open, refusing a broken pair before the socket on
the pair shape, the action vocabulary, the keysym grammar, and — against a loaded settings file —
the saved overrides' claims.

## Media keys

**Guarantee.** A plain or Shift-held system media Play/Pause key press maps to
`Message::PlayPause`; Play to `Message::Play`, Pause to `Message::Pause`, Stop to
`Message::Stop`, Next track to `Message::NextTrack`, and Previous track to
`Message::PreviousTrack`. The Play, Pause, and Stop mappings are the same explicit messages the
classic X, C, and V letters send, and Play and Pause are also what the on-screen Play and Pause
controls send; Next and Previous map to the same messages the B and Z keys send, not to the
on-screen buttons' `Message::NextButton` / `Message::PreviousButton`, so the buttons' Ctrl+click
edge jump stays a button-only behavior and never leaks into a media key. Each of those keys obeys
that control's existing Shuffle, Repeat, and end-of-list rules and changes no browse, search, or
LCD state beyond what the control already changes; the media Play/Pause key instead toggles
playback through `Message::PlayPause`, which no on-screen control or letter dispatches.
`Message::Pause` resumes a paused preview rather than keeping it paused. Ctrl/Alt/Logo chords with
these keys stay unbound, and a key release binds nothing.

**Enforced by.** `shortcuts::classic::shortcut` in `src/ui/shortcuts/classic.rs` maps the six `key::Named::Media…`
variants to those messages after its Control/Alt/Logo chord guard.

**Pinned by.**
- `message_for_maps_media_keys_to_the_transport` (in `src/ui/shortcuts/tests.rs`)
- `media_play_pause_key_toggles_playback` (in `src/ui/tests/shortcuts_tests.rs`)
- `shortcut_ignores_chord_modifiers` (in `src/ui/shortcuts/tests.rs`)
- `pause_while_paused_resumes_the_preview` (in `src/apple_music/tests/transport.rs`)

**History.** Added with the system media-key transport bindings; extended when Pause became a
toggle that resumes a paused preview, since the media Pause key sends the same `Message::Pause`.

## List edge jumps

**Guarantee.** With the window focused, Ctrl+Z (also with Shift) maps to `Message::FirstTrack` and
Ctrl+B to `Message::LastTrack`. They play the first and last song of the list the current view
draws from (`all_songs` in the flat All Songs view, `recently_played` in the flat Recently Played view, `songs` otherwise), whatever Shuffle, Repeat,
the current track, and the playback position are, and, while a song list shows, reveal that row in
the browse list, scrolling only as far as needed and not at all when it is already visible. An
empty list schedules nothing. Plain and Shift Z/B keep stepping, and Alt or Logo chords with them stay unbound.
A Ctrl-held click on the Previous or Next button (transport row, shade strip, library footer) does
the same jump; a plain click steps one song. Losing window focus clears the held Control.

**Enforced by.** `shortcuts::classic::shortcut` in `src/ui/shortcuts/classic.rs` checks the two Control chords
before its chord guard; `handlers::playback::stepping::jump_to_edge_track` picks the edge row and
epoch from the showing list without reading shared state or touching the play history.
`stepping::previous_button` / `next_button` choose between it and `step_track` from
`WinampPlayer::control_held`, which `Message::ModifiersHeld` (from `listeners::modifiers_message`) keeps current.

**Pinned by.**
- `message_for_maps_ctrl_z_and_ctrl_b_to_the_list_edges` (in `src/ui/shortcuts/tests.rs`)
- `shortcut_ignores_chord_modifiers` (in `src/ui/shortcuts/tests.rs`)
- `first_track_selects_the_first_song` (in `src/ui/tests/stepping_tests.rs`)
- `last_track_selects_the_last_song` (in `src/ui/tests/stepping_tests.rs`)
- `edge_jumps_ignore_shuffle_and_repeat` (in `src/ui/tests/stepping_tests.rs`)
- `edge_jumps_with_no_songs_loaded_do_nothing` (in `src/ui/tests/stepping_tests.rs`)
- `edge_jumps_in_all_songs_use_the_flat_list` (in `src/ui/tests/stepping_tests.rs`)
- `edge_jumps_scroll_the_showing_song_list` (in `src/ui/tests/stepping_tests.rs`)
- `ctrl_click_previous_plays_the_first_song` (in `src/ui/tests/ctrl_click_tests.rs`)
- `ctrl_click_next_plays_the_last_song` (in `src/ui/tests/ctrl_click_tests.rs`)
- `plain_button_clicks_step_one_song` (in `src/ui/tests/ctrl_click_tests.rs`)
- `control_release_restores_plain_steps` (in `src/ui/tests/ctrl_click_tests.rs`)
- `modifiers_message_tracks_control_and_focus_loss` (in `src/ui/tests/ctrl_click_tests.rs`)

**History.** Added with the Ctrl+Z / Ctrl+B list-edge shortcuts.

## Ten-song jumps

**Guarantee.** `JumpTracksBack` (keypad 1) and `JumpTracksForward` (keypad 3) play the song ten
places before or after the current track in the list the current view draws from (`all_songs` in the
flat All Songs view, `recently_played` in the flat Recently Played view, `songs` otherwise), clamped to its first or last song and never wrapping, and, while a song list shows, reveal that row in
the browse list, scrolling only as far as needed and not at all when it is already visible. With
no current track, or one not in the list, forward plays the first song and backward the last. Shuffle, Repeat, and the playback position do not change the result, and
`play_history` is untouched. An empty list schedules nothing.

**Enforced by.** `transport::jumped_track_index` computes the index;
`handlers::playback::stepping::jump_ten_tracks` reads the current track under the state lock and
schedules the selection and scroll.

**Pinned by.**
- `jump_moves_ten_songs_either_way` (in `src/ui/transport.rs`)
- `jump_clamps_at_the_list_ends` (in `src/ui/transport.rs`)
- `jump_without_a_known_current_uses_the_step_entry_points` (in `src/ui/transport.rs`)
- `jump_over_an_empty_list_is_none` (in `src/ui/transport.rs`)
- `jump_forward_selects_ten_songs_on` (in `src/ui/tests/jump_tests.rs`)
- `jump_back_selects_ten_songs_back` (in `src/ui/tests/jump_tests.rs`)
- `jumps_clamp_at_the_list_ends` (in `src/ui/tests/jump_tests.rs`)
- `jumps_ignore_shuffle_and_repeat` (in `src/ui/tests/jump_tests.rs`)
- `jumps_with_no_songs_loaded_do_nothing` (in `src/ui/tests/jump_tests.rs`)
- `jumps_in_all_songs_use_the_flat_list` (in `src/ui/tests/jump_tests.rs`)
- `a_ten_song_jump_reveals_the_landed_row` (in `src/ui/tests/jump_tests.rs`)
- `message_for_maps_the_numpad_transport_digits` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)

**History.** Added with the keypad 1 / 3 ten-song jumps.

## Numpad keys

**Guarantee.** With the window focused and NumLock on, keypad 4, 5, 6, 7, 9, 8, 2, 1, and 3 (plain
or with Shift) map to `PreviousTrack`, `Play`, `NextTrack`, `SeekBackward`, `SeekForward`,
`VolumeUp`, `VolumeDown`, `JumpTracksBack`, and `JumpTracksForward` — the first seven are the
messages Z, X, B, and the arrows send, so they follow those messages' rules (see `## Ten-song jumps`
for the last two). Keypad 0 and the keypad operators, and Ctrl/Alt/Logo chords with the keypad stay
unbound; top-row digits seek instead (see `## Percent seek keys`). With NumLock off the keypad sends
arrow keys, which keep their arrow bindings.

**Enforced by.** `shortcuts::classic::numpad_shortcut` in `src/ui/shortcuts/classic.rs` matches on
`Location::Numpad`, and `shortcuts::message_for` tries it before `shortcut`.

**Pinned by.**
- `message_for_maps_the_numpad_transport_digits` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)
- `message_for_leaves_other_digits_unbound` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)
- `message_for_ignores_numpad_chords` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)
- `message_for_maps_numpad_arrows_like_the_arrow_keys` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)

**History.** Added with the Winamp numpad bindings.

## Percent seek keys

**Guarantee.** With the window focused, the top-row digits `1` through `9` seek the loaded preview
to 10% through 90% of its known length, and `0` seeks to its end (100%). A digit is a no-op while
no preview length is known, when the known length is zero, or while a transport transition (a
Play, Pause, Stop, track selection, or URL play) is still reaching the backend, so a press racing
a Stop cannot revive the discarded preview. Control, Alt, or Logo with a top-row digit maps to
nothing; Shift is allowed, and Ctrl+Shift+1 keeps its sort binding. Keypad digits keep their own
transport bindings.

**Enforced by.** `shortcuts::classic::seek_percent_shortcut` in `src/ui/shortcuts/classic.rs` matches
`Location::Standard` and is tried after `numpad_shortcut`;
`handlers::playback::preview::seek_to_percent` scales `player.playback_duration` with integer
`Duration` arithmetic and shares `seek_preview_to` with the seek bar's release.

**Pinned by.**
- `message_for_maps_top_row_digits_to_percent_seeks` (in `src/ui/shortcuts/tests/digit_keys_tests.rs`)
- `seek_to_percent_seeks_to_the_requested_fraction` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_to_percent_one_hundred_seeks_to_the_end` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_to_percent_without_a_known_length_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_to_percent_with_a_zero_length_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_to_percent_during_a_transport_transition_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_to_percent_invalidates_an_in_flight_position_reply` (in `src/ui/tests/seek_preview_tests.rs`)

**History.** Added with the top-row percent seek keys.

## Browse row labels

**Guarantee.** Each artist row shows the number of albums the loaded library holds for that
artist at the right: `1 album` for one, `N albums` for more, and no label at all for an artist
with none. The count is display data only — the row still selects the artist by index and epoch,
and Sort still orders artists by name. A signed-out service answers from the sample library,
whose counts are `2`, `1`, and `0` in artist order. A signed-in service reads the artist list
first and, when it is non-empty, the whole albums collection second (one extra paginated
request), counts albums by exact `Album::artist` display name (skipping albums whose artist name
is empty), and matches an artist by `Artist::name`; an empty artist list skips the albums
read because there is nothing to count, and a failure in either request surfaces as the
existing artists load failure and its Retry path. `Artist::album_count` is derived data,
not an Apple Music field: it is skipped by serde and deserializes to `0`. The loaded Artists list caches each row's
album-count label at store time through `BrowseList::store_with_labels` (`artists_loaded` in
`src/ui/handlers/browse/fetch.rs`), and `artist_row` borrows it, falling back to composing the
label for an index without a cached value, so a view refresh does not reformat every count. The
cache holds only labels; each row's name stays borrowed from the artist, so no names are cloned.

A saved list's Playlists row shows the number of song ids it stores at the right: `1 song` for
one, `N songs` for any other count including `0 songs`, and the `View Songs` hint for a library
playlist, whose source reports no count. The count is display data derived from
`SavedPlaylist::song_ids`: `Playlist::song_count` is skipped by serde, so a counted row still
serializes as `{id,name}`, a payload without the key deserializes to `None`, and the REST mapping
and sample library both leave it `None`. `saved_playlist_rows` fills it for both a fresh
Playlists fetch and `refresh_saved_playlist_rows`, and `sync_saved_playlist_row_count` rewrites a
cached sentinel row's count in place after an `Add to list` append and after a removal that leaves
the list alive, so the cached row never goes stale and its selection and epoch stay untouched.
Removing the last id still deletes the saved list and its row. The count changes no press, sort,
or playback behavior.

Each song row on the song lists — `Songs`, `All Songs`, and `Recently Played` — shows the
song's display title (`<artist> - <title>`, or the title alone when the source supplies no
artist), with a trailing ` E` content-rating marker appended when Apple Music reports the song
as explicit (`Song::content_rating` is `Some(ContentRating::Explicit)`); Clean and unrated
tracks stay unmarked. A trailing ` N` note marker appends when the song carries a saved note:
`AppState::notes` holds a non-blank-after-trim entry for the song id, and a blank entry — only
a hand-edited settings file can hold one, because `save_note` trims and deletes blanks — draws
no marker; the rating marker comes first, so an explicit noted song reads `Title E N` and a
noted Clean or unrated song reads `Title N`. The markers are display data only, riding on top of
the row's cached
title: the cached `BrowseList::titles` entry (built by `store_songs` in
`src/ui/handlers/browse/fetch.rs` through `BrowseList::store_with_row_text`) keeps the
unmarked display title, so Jump to File matching reads it unchanged, and the row's length
label and `▶` playing marker, the lists' sort keys, the File info panel's `Rating:` line, and
the `%r` title-format token are all unaffected. A note save rebuilds the song lists' rows on
the next view, so the marker follows the save without navigating away and back: `save_note` —
the single write point for the Edit note box's submit and the `--set-note` / `--clear-note`
remotes — bumps `WinampPlayer::note_revision` on both its branches, and the revision joins the
browse list's and row's cache keys (see `## Browse row caching`). The note data reaches the
row builder as an owned snapshot of noted ids (`file_info::noted_song_ids` in
`src/ui/handlers/file_info.rs`), because the shared state lock only hands out short-lived
guards while the built rows outlive the arm that took it.

**Enforced by.** `Artist::album_count` in `src/library.rs`;
`library::album_counts_by_artist` counts non-empty `Album::artist` names;
`AppleMusicService::get_favorite_artists` in `src/apple_music/browse.rs` fills the counts from
the sample library or from the signed-in requests, skipping the albums read when the artist
list is empty; and
`views::browse::rows::text::album_count_label` in `src/ui/views/browse/rows/text.rs` renders the
singular, plural, and empty labels that `artist_row` uses as its secondary text, and
`scrollable_list` pins every row's secondary label to the right edge. The artists fetch stores
those labels through `BrowseList::store_with_labels`, so `artist_row` can borrow one per row.
`views::browse::rows::text::song_row` in `src/ui/views/browse/rows/text.rs` appends the ` E`
marker to the rendered row title — the cached title included — for a song whose
`content_rating` is `Some(ContentRating::Explicit)`, and appends the ` N` marker after it for a
row whose song id the noted-id snapshot names — `song_list` in `src/ui/views/browse/rows/mod.rs`
computes the flag from the snapshot `handlers::file_info::noted_song_ids` builds under the state
lock — leaving the list's cached titles unmarked. `save_note` in `src/ui/handlers/file_info.rs`
bumps `WinampPlayer::note_revision` on both its branches, and `song_list` passes the revision to
the list builders, so a note save revises both cache keys.

**Pinned by.**
- `artist_row_uses_name_and_album_count` (in `src/ui/views/tests/browse_row_text.rs`)
- `artist_row_prefers_the_lists_cached_album_count` (in `src/ui/views/tests/browse_row_text.rs`)
- `album_count_label_singular_plural_and_none` (in `src/ui/views/tests/browse_row_text.rs`)
- `artist_row_puts_its_album_count_at_the_right_edge` (in `src/ui/views/tests/browse_row_text.rs`)
- `playlist_count_label_singular_plural_and_none` (in `src/ui/views/tests/browse_row_text.rs`)
- `playlist_row_uses_name_and_its_song_count` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_marks_an_explicit_track_with_a_trailing_e` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_marks_an_explicit_track_with_no_artist` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_leaves_clean_and_unrated_tracks_unmarked` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_appends_the_marker_to_a_cached_title_for_an_explicit_track` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_marks_a_noted_track_with_a_trailing_n` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_marks_a_noted_clean_track_with_n_alone` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_marks_an_explicit_noted_track_with_e_before_n` (in `src/ui/views/tests/browse_row_text.rs`)
- `song_row_appends_the_note_marker_to_a_cached_title` (in `src/ui/views/tests/browse_row_text.rs`)
- `view_songs_marks_noted_rows_and_rebuilds_when_the_note_revision_moves` (in `src/ui/views/tests/browse_list.rs`)
- `a_note_save_bumps_the_note_revision_on_both_branches` (in `src/ui/tests/note_editing_tests.rs`)
- `the_note_remotes_bump_the_note_revision_on_their_writes` (in `src/ui/tests/note_editing_tests.rs`)
- `noted_song_ids_skip_blank_notes` (in `src/ui/tests/note_editing_tests.rs`)
- `a_saved_note_draws_the_row_marker_on_the_showing_list` (in `src/ui/tests/note_editing_tests.rs`)
- `playlist_song_count_is_not_serialized_and_defaults_to_none` (in `src/library/tests.rs`)
- `saved_playlist_rows_show_and_keep_their_song_counts` (in `src/ui/tests/save_list_tests.rs`)
- `artists_loaded_populates_list` (in `src/ui/tests/browse_tests.rs`)
- `sort_reorders_artists_and_keeps_their_cached_labels_aligned` (in `src/ui/tests/sort_tests.rs`)
- `back_restores_sorted_artists_and_their_cached_album_labels` (in `src/ui/tests/sort_tests.rs`)
- `a_moved_artist_keeps_its_cached_album_label_and_back_restores_it` (in `src/ui/tests/move_row_tests.rs`)
- `sample_library_artists_carry_their_album_counts` (in `src/sample_library/tests.rs`)
- `get_favorite_artists_uses_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_favorite_artists.rs`)
- `get_favorite_artists_counts_albums_by_artist_name_from_the_rest_library` (in `src/apple_music/tests/browse_rest_favorite_artists.rs`)
- `get_favorite_artists_skips_the_albums_request_for_an_empty_artist_list` (in `src/apple_music/tests/browse_rest_favorite_artists.rs`)
- `album_counts_by_artist_counts_non_empty_names` (in `src/library/tests.rs`)
- `artist_album_count_is_not_serialized_and_defaults_to_zero` (in `src/library/tests.rs`)

## Browse row caching

**Guarantee.** A non-empty browse list's built scrollable, its column, and each row's built widget are
reused across view rebuilds while the browse level, list epoch, row count, queued position, playing
row, empty-list wording, and — for the song lists — the player's note revision stay the same; the selected position joins them only for a caller that
passes no shared selection cell. Every production browse list passes the player's shared
`SelectionCell`, whose rows read the selected index at draw time, so a selection move reuses the
built list and every row and only the footer rebuilds, while a playback or position poll reply that
changes none of the key fields does not rebuild the list's row wrappers or any row's button, text,
or containers. A reused row also keeps its
resolved layout when the parent hands it the same limits, so an unchanged row does not measure its
text again on every refresh. The epoch is the list's row-text
revision as well: `BrowseList` bumps it on every store and reorder, together with the cached titles
and labels, so stored text changes revise the key within that list. A changed key rebuilds that row, so
the rendered text, layout, press message, and style remain the ones the current list and selection
describe. The cache lives in the iced widget slots of the library column, so each refresh of the
same browse level diffs new keys against those slots instead of allocating fresh rows. Switching to
or from Artists changes the buttons pushed above the list (Back, Retry, and the flat-list buttons
depend on the view), which shifts the list's position in the column and builds its rows anew; every
level below Artists pushes the same buttons, so a direct switch between them keeps the list's slot
and rebuilds its rows because the browse level in each key changes. Hiding the library panel or shading the window stops
building the column and drops the cached rows with it.

**Enforced by.** `views::browse::rows::scrollable_list` (the test-only builder) and the production
`views::browse::rows::scrollable_list_lazy` wrap the whole scrollable in
`views::browse::rows::lazy::LazyRow`, keyed by `ListKey` (browse-level discriminant, epoch, row
count, queued position, first playing row, the empty-list wording, the song lists' note
revision — `0` for a list that draws no note marker — and the selected position
for a caller that passes no shared cell), and wrap every row in a second `LazyRow` keyed by
`RowKey` (browse-level discriminant, epoch, position, playing and queued flags, the list's note
revision, and the selected
flag whose draw-time cell read replaces it when a cell is passed); `LazyRow` builds its element
from its key and keeps it while
the key is equal, and keeps the element's resolved `layout::Node` alongside it, reusing the node
while the element is unchanged and the parent's `layout::Limits` match. The
key deliberately does not include the row's title and label: hashing or comparing them rescanned
the whole list's text
on every refresh even though `BrowseList::replace_rows` and the reorder methods already bump the
epoch whenever cached text changes. `LazyRow` stores the key and compares it by value instead of
hashing each refresh's key: a large list has one key per row, and the hash's rounds dominated a
poll's diff of it. A row reports the browse button's full-width, content-height
size before its element is built, so `Column::push` sees the same hint the uncached button gave it.

**Pinned by.**
- `scrollable_list_reuses_its_built_list_until_a_marker_moves` (in `src/ui/views/tests/browse_list.rs`)
- `view_songs_moves_its_shared_selection_without_rebuilding_the_list` (in `src/ui/views/tests/browse_list.rs`)
- `view_albums_moves_its_shared_selection_without_rebuilding_the_list` (in `src/ui/views/tests/browse_list.rs`)
- `view_songs_clears_its_shared_selection_when_the_selection_drops` (in `src/ui/views/tests/browse_list.rs`)
- `root_view_sets_the_shared_cell_from_each_browse_levels_selection` (in `src/ui/tests/showing_list_tests.rs`)
- `scrollable_list_reuses_unchanged_rows_and_rebuilds_only_changed_keys` (in `src/ui/views/tests/browse_list.rs`)
- `view_songs_marks_noted_rows_and_rebuilds_when_the_note_revision_moves` (in `src/ui/views/tests/browse_list.rs`)
- `an_unchanged_row_reuses_its_resolved_layout` (in `src/ui/views/tests/browse_list.rs`)
- `switching_lists_at_the_same_epoch_rebuilds_cached_rows` (in `src/ui/views/tests/browse_list.rs`)
- `reuses_the_element_until_the_dependency_changes` (in `src/ui/views/browse/rows/lazy.rs`)
- `an_unbuilt_row_reports_a_full_width_content_height_hint` (in `src/ui/views/browse/rows/lazy.rs`)
- `browse_row_height_matches_the_laid_out_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_hard_line_break_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_carriage_return_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)
- `a_crlf_in_a_title_does_not_change_the_row_pitch` (in `src/ui/tests/row_pitch_tests.rs`)

## Browse list footer caching

**Guarantee.** The count-and-time footer beneath a non-empty browse list is built only when its
key changes: the browse level, the list epoch, the selected index, or the offline-cache note. A
position or spectrum poll changes none of them, so it reuses the footer's built text and resolved
layout instead of summing every song's or album's duration (or every artist's album count) again.
The epoch is the rows' revision — `BrowseList` bumps it on every store, reorder, and removal — the
selection and note are key fields of their own because they change the wording without touching the
rows, and the browse level keeps the same key from serving one list's footer under another. A
changed key rebuilds the footer, so its total and selected length always describe the current rows
and selection. Callers skip the footer for an empty list, whose placeholder stays alone.

**Enforced by.** `views::browse::rows::summary_footer` wraps the footer `Text` in
`views::browse::rows::lazy::LazyRow`, keyed by `SummaryKey` (browse-level discriminant, epoch,
selected index, and note); the duration and album-count sums run inside `LazyRow`'s build closure,
whose owned text outlives the borrowed list slices. `views::browse::rows::footer::with_footer` keeps the
uncached path for the item-count-only Playlists footer, where no sum runs.

**Pinned by.**
- `song_list_reuses_its_summary_footer_until_the_key_changes` (in `src/ui/views/tests/browse_footers.rs`)
- `album_list_reuses_its_summary_footer_until_the_key_changes` (in `src/ui/views/tests/browse_footers.rs`)
- `artist_list_reuses_its_summary_footer_until_the_key_changes` (in `src/ui/views/tests/browse_footers.rs`)
- `a_rebuilt_footer_describes_the_current_rows_and_selection` (in `src/ui/views/tests/browse_footers.rs`)

## LCD visualizer row caching

**Guarantee.** The Now Playing LCD's visualizer row reuses its built analyzer columns and their
resolved layout across view rebuilds while the drawing mode, the reported bars and peaks, and the
scope waveform stay the same. The main window is rebuilt for every message, including the position
and marquee polls, which cannot change the bars; those rebuilds no longer build the
`ANALYZER_BINS` one-pixel columns and their ramp segments again. A spectrum reply changes the key
and rebuilds the row, so the drawn heights are always the ones the stored spectrum describes, and
the row keeps its fixed height either way.

**Enforced by.** `views::now_playing::visualizer::now_playing_visualizer_row` wraps the row
`lcd_visualizer_row` builds in `views::browse::rows::lazy::LazyRow`, keyed by `VisualizerRowKey`
(the mode and the drawn levels, compared by value since `Spectrum` derives `PartialEq`). The row
passes `LazyRow::with_size_hint` its own shrink-width,
fixed-`LCD_VISUALIZER_HEIGHT` hint, so a parent `Column::push` sees the same size hint the uncached
row gave it.

**Pinned by.**
- `now_playing_visualizer_row_reuses_its_layout_until_the_spectrum_changes` (in `src/ui/views/tests/visualizer.rs`)
- `a_custom_unbuilt_hint_is_reported_until_the_element_is_built` (in `src/ui/views/browse/rows/lazy.rs`)
- `now_playing_visualizer_row_keeps_its_height_without_a_spectrum` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_draws_one_pixel_wide_column_per_bin` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_row_press_publishes_the_mode_cycle` (in `src/ui/views/tests/visualizer.rs`)

## Equalizer response curve caching

**Guarantee.** The equalizer's response curve row reuses its built trace columns, dim guide, and
band markers and their resolved layout across view rebuilds while the stored band gains stay the
same. The main window is rebuilt for every message, including the position, spectrum, and marquee
polls, which cannot move the curve; those rebuilds no longer build the
`RESPONSE_CURVE_COLUMNS` trace columns, the equal number of guide dots, and the band markers
again. A gain change — a slider drag or wheel, a preset pick, or a remote command — changes the
key and rebuilds the row, so the drawn trace is always the one the stored gains describe, and the
row keeps its fixed `RESPONSE_CURVE_HEIGHT` for every curve either way.

**Enforced by.** `views::equalizer::response_curve_row` wraps the row
`build_response_curve_row` builds in `views::browse::rows::lazy::LazyRow`, keyed by
`ResponseCurveKey` (the `[f32; BAND_COUNT]` gains, compared by value). The row passes
`LazyRow::with_size_hint` its own `BAND_ROW_WIDTH`-wide, fixed-`RESPONSE_CURVE_HEIGHT` hint, and
the built element carries that same fixed width as its own, so a parent
`Column::push` sees the same size hint the uncached row gave it.

**Pinned by.**
- `response_curve_row_reuses_its_layout_until_the_bands_change` (in `src/ui/views/tests/equalizer.rs`)
- `response_curve_row_keeps_its_height_and_draws_one_segment_per_column` (in `src/ui/views/tests/equalizer.rs`)
- `response_curve_guide_draws_the_zero_db_line_and_band_markers_behind_the_trace` (in `src/ui/views/tests/equalizer.rs`)

## Browse album running times

**Guarantee.** Each album row in the per-artist Albums view and the flat All Albums view shows the
summed running time of the songs the library reports for that album at the right (`10:30`), or the
`--:--` placeholder when it reports none, instead of the old `View Songs` hint. The time is
display data only — the row still selects the album by index and epoch, and Sort, Back, and
selection are unchanged. A signed-out service answers from the sample library, whose derived
totals are `10:30` for `First Record`, `1:35` for `Second Record`, and `3:20` for `Debut`. A
signed-in service reads the album collection first and derives the running times from the same
cached whole-library songs read the flat song lists use (see `## Whole-library reads`), so an
album load and a flat list share one paginated walk per library refresh instead of each reading the
collection. The totals group the songs by exact `(album title, artist display name)` and sum their
durations with `saturating_add`; a song without a non-blank `albumName` is skipped, an album with no
matching song is `0`, and a failure in either request surfaces as the existing album-load failure and
its Retry path. Later album loads reuse those in-memory totals, so browsing between artists does not
repeat the paginated songs read; the artists fetch that boot, Reload, and a new sign-in issue drops
them, so the next album load reads fresh totals. A totals read that was already in flight when that
fetch landed is not cached: the next album load derives fresh totals instead of serving the reply
that started before the refresh. The songs read is skipped entirely when the album
collection came back empty, because there is nothing to fill; a non-empty collection pays for the
shared songs read on the first load after a refresh if no flat list has already filled it. An absent
or unusable duration — negative,
fractional, or above `u64` — counts as `0` instead of failing the response. `Album::duration_ms`
is derived data, not an Apple Music album field: it is skipped by serde and deserializes to `0`.
When `Album::year` is known (from the album's `releaseDate`, or the sample albums' 2001, 2003 and
2005) the row label puts it before the time with two spaces (`2001  10:30`); without one the label is
the time alone.

**Enforced by.** `Album::duration_ms` in `src/library.rs`; `SampleLibrary::new` in
`src/sample_library.rs` derives each sample album's total from its indexed songs;
`RestLibrary::get_album_durations` in `src/apple_music/rest.rs` groups and sums the library songs,
and `RestLibrary::cached_album_durations` keeps those totals until
`RestLibrary::get_favorite_artists` drops them;
`browse::with_album_durations` in `src/apple_music/browse.rs` fills the signed-in album lists
from the cached totals, skipping the songs read when the list is empty;
`get_favorite_artists` in `src/apple_music/browse.rs` likewise skips the whole albums read when
there are no artists to count. `views::browse::rows::text::album_row` in
`src/ui/views/browse/rows/text.rs` renders the
album label (the year when known, then the formatted time or placeholder) as the row's secondary
text, built by `views::album_row_label` in
`src/ui/views/mod.rs`. The loaded album lists cache each
row's display title and album label (the year when known, then the formatted time) through
`BrowseList::store_with_row_text`
(`store_albums` in `src/ui/handlers/browse/fetch.rs`), and `album_row` borrows them, falling back
to composing the title and the album label for an index without a cached value, so a view
refresh does not re-join and reformat every row.

**Pinned by.**
- `album_row_uses_title_and_duration` (in `src/ui/views/tests/browse_row_text.rs`)
- `album_row_prefers_the_lists_cached_title_and_running_time` (in `src/ui/views/tests/browse_row_text.rs`)
- `album_row_shows_the_release_year_before_the_running_time` (in `src/ui/views/tests/browse_row_text.rs`)
- `album_row_shows_the_title_alone_when_the_artist_is_empty` (in `src/ui/views/tests/browse_row_text.rs`)
- `album_row_shows_a_placeholder_when_the_duration_is_unknown` (in `src/ui/views/tests/browse_row_text.rs`)
- `albums_loaded_populates_list` (in `src/ui/tests/browse_tests.rs`)
- `all_albums_loaded_stores_the_flat_list` (in `src/ui/tests/flat_lists_tests.rs`)
- `all_albums_loaded_caches_the_year_and_running_time_labels` (in `src/ui/tests/flat_lists_tests.rs`)
- `albums_carry_their_songs_total_durations` (in `src/sample_library/tests.rs`)
- `album_duration_is_not_serialized_and_defaults_to_zero` (in `src/library/tests.rs`)
- `album_round_trips_its_year` (in `src/library/tests.rs`)
- `get_all_albums_maps_the_release_year` (in `src/apple_music/rest/tests/all_albums.rs`)
- `get_all_albums_skips_the_songs_request_for_an_empty_album_list` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_album_durations_groups_and_sums_library_songs` (in `src/apple_music/rest/tests/whole_library.rs`)
- `get_album_durations_counts_an_unusable_duration_as_zero` (in `src/apple_music/rest/tests/whole_library.rs`)
- `album_durations_are_cached_until_the_artists_load_refreshes_them` (in `src/apple_music/rest/tests/whole_library.rs`)
- `an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached` (in `src/apple_music/rest/tests/whole_library.rs`)
- `get_albums_by_artist_uses_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_albums_by_artist_skips_the_songs_request_for_an_empty_album_list` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_albums_by_artist_fails_when_the_albums_request_fails` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_albums_by_artist_fails_when_the_album_durations_request_fails` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_all_albums_uses_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_all_albums_leaves_an_album_without_matching_songs_at_zero_duration` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_all_albums_fails_when_the_albums_request_fails` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_all_albums_fails_when_the_album_durations_request_fails` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `get_recently_added_albums_skips_the_songs_request_for_an_empty_album_list` (in `src/apple_music/tests/browse_rest_albums.rs`)

## Whole-library reads

**Guarantee.** A signed-in client reads the whole-library songs collection once per library refresh,
not once per flat list or album load. The All Songs, Genres, Years, and Composers levels all build
from that collection, and the album running times derive from the same rows (see `## Browse album
running times`), so after any one of them loads the others reuse its rows instead of repeating the
paginated request and parse. The artists fetch that boot, Reload, and a new sign-in issue drops the
cached songs, so the next read sees the library's current contents; the same fetch also drops the
album-duration totals. Storing a session — boot's reseed, a browser sign-in, or `Sign in again` —
drops both caches before the new session becomes visible, so a flat list refetch racing the artists
refresh after an account change cannot answer from the previous account's rows. A read that was
already in flight when that fetch landed cannot repopulate
either cache: it snapshots a library generation before fetching and publishes only while that
generation is still current, so the next read sees the refreshed library rather than the older
reply. A failed songs read is not cached, so Retry reads the collection again rather than showing an
empty library for the rest of the process. The whole-library albums collection is cached on the
same refresh boundary: the artists load reads it to count each artist's albums, and opening All
Albums afterwards reuses those rows instead of repeating the paginated request and sort. A failed
albums read is not cached either. The other song queries — an album's tracks, a playlist's tracks,
recently played, search, and one song by id — keep their own reads and are unaffected. The cached
rows are the same mapped values a fetch returns, so a flat list's rows, labels, and order do not
change; the album totals skip the rows whose album name is blank, as before.

**Enforced by.** `RestLibrary::get_all_songs` in `src/apple_music/rest.rs` returns the cached rows
through `cached_all_songs`, and `RestLibrary::get_all_albums` returns the cached albums through
`cached_all_albums`; all three whole-library caches go through the private `cached_read`, which
fills a cache only after a successful load and only while the library generation it started under
is still current;
`RestLibrary::read_album_durations` groups the cached songs;
`RestLibrary::get_favorite_artists` calls `clear_library_caches`, which bumps the generation before
clearing the songs, albums, and album-duration caches, before its fetch, and
`AppleMusicService::get_favorite_artists` reads the albums collection through `get_all_albums` so
that read fills the cache; `AppleMusicService::store_session` calls `clear_library_caches` before
making a new session visible.

**Pinned by.**
- `all_songs_are_cached_until_the_artists_load_refreshes_them` (in `src/apple_music/rest/tests/whole_library.rs`)
- `a_failed_all_songs_read_is_not_cached` (in `src/apple_music/rest/tests/whole_library.rs`)
- `all_albums_are_cached_until_the_artists_load_refreshes_them` (in `src/apple_music/rest/tests/all_albums.rs`)
- `a_failed_all_albums_read_is_not_cached` (in `src/apple_music/rest/tests/all_albums.rs`)
- `get_all_albums_reuses_the_artists_loads_whole_library_read` (in `src/apple_music/tests/browse_rest_albums.rs`)
- `album_durations_and_all_songs_share_one_whole_library_read` (in `src/apple_music/rest/tests/whole_library.rs`)
- `a_songs_read_in_flight_when_the_artists_load_refreshes_is_not_cached` (in `src/apple_music/rest/tests/whole_library.rs`)
- `an_album_durations_read_in_flight_when_the_artists_load_refreshes_is_not_cached` (in `src/apple_music/rest/tests/whole_library.rs`)
- `storing_a_new_session_drops_the_previous_whole_library_cache` (in `src/apple_music/tests/browse_rest_albums.rs`)

## UI layout

**Guarantee.** The root `view`'s layout keeps these geometry guarantees:

- The browse navigation row lays Sort and Reload beside Top, not stacked below them: all three
  share the same `y`, Sort starts at or after Top's right edge, and Reload starts at or after
  Sort's right edge.
- The transport row draws, in order, Previous, Play, Pause, Stop, and Next as the compact glyphs
  `◀◀`, `▶`, `II`, `■`, and `▶▶`, each with a word hover tooltip (`Previous`, `Play`, `Pause`,
  `Stop`, `Next`). Play dispatches `Message::Play` and Pause `Message::Pause`, the same explicit
  calls as the X and C keys; no drawn glyph dispatches `Message::PlayPause`. The five glyph
  buttons draw at `GLYPH_SIZE` (24 px, on the 8 px grid) and are pinned to fixed widths 48, 36,
  36, 39, and 48 px — each the glyph's own advance at that size plus iced's 20 px side padding
  plus slack — and the row is playback-independent, so it cannot reflow when playback starts.
  Repeat and Shuffle are glyph-only square buttons built by `repeat_toggle`/`shuffle_toggle`
  through the shared `state_glyph_button` builder, pinned to 44 and 40 px (their state swap is a
  glyph color change, not a label, so it cannot reflow the row; the pins leave room for each
  glyph's measured advance, so a narrowing pin fails
  `repeat_and_shuffle_glyphs_fit_their_pinned_faces`); each carries only its glyph (`↻` for
  Repeat, `⇄` for Shuffle), drawn in `theme::led_on()` while its flag is on and the engraved
  `theme::button_text()` while off, while the chrome stays raised `theme::button_face()` at rest
  in either state (pressing still sinks it, through `style::chrome_button_style`). The volume and
  balance sliders draw the classic sunken groove and chrome thumb
  (`style::chrome_slider_style`) with no level tint on the rail; the level tint lives only on the
  shade-mode volume slider. The shade strip and the library footer build their five buttons
  from the same glyph spec at iced's default text size.
- The main transport row's fixed-width `EQ` toggle follows the balance slider in every playback
  state and is sunken while the equalizer panel is shown, ordinary chrome while it is hidden.
  Plain or Shift-held `E` dispatches the same `Message::ToggleEqualizerPanel` from the keyboard;
  Alt+G dispatches the same message by physical key, and the remote `--equalizer` command sends
  it from the socket; Ctrl, Alt, and Logo chords with E stay
  unbound for the equalizer, and shade mode changes nothing because the toggle leaves the flag
  alone while `WinampPlayer::shaded` holds. The root `view` draws the
  `NOSTALGIA EQUALIZER` band and `view_equalizer` exactly when
  `WinampPlayer::eq_panel_visible` holds. Hiding them moves the `NOSTALGIA LIBRARY` band and the
  browse list up into the freed height without resizing the window, and leaves the equalizer's
  on/off state, preamp, band gains, preset, and audio forwarding untouched.
- The main transport row's fixed-width `PL` toggle follows `EQ` directly in every playback state
  and is sunken while the playlist editor window is open. Pressing it
  (`Message::TogglePlaylistWindow`) opens that separate, undecorated 550×320 window when none is
  open and closes the open one on a second press; Alt+E publishes the same message by physical
  key, its other modifier chords stay unbound, and shade mode changes nothing because the toggle
  never reads `WinampPlayer::shaded`. The daemon draws `screen::playlist::view_playlist` — the
  `NOSTALGIA PLAYLIST` title bar over the shared browse surface (see `## Playlist window`) — for
  the id in `WinampPlayer::playlist_window`, and the main tree for every other id; the window's
  iced title is `NOSTALGIA PLAYLIST` for that id and `WinampPlayer::window_title` otherwise.
  Closing the
  playlist window through the window manager (`Message::WindowClosed`) clears the id and the
  pressed state without ending the daemon, while the main window's close request still exits.
- The options menu's `Visualization window: Shown/Hidden` row opens and closes a separate
  visualization window, independent of the playlist window and of the docked library. Opening
  (`Message::ToggleVisualizationWindow`) opens an undecorated, resizable window at the stored
  size (480×270 initially, never below 240×135) that stores its id in
  `WinampPlayer::visualization_window` at once; a second press, its `✕`
  (`Message::CloseVisualizationWindow`), or a window-manager close
  (`Message::WindowClosed`) clears the id without ending the daemon, and the main window's close
  request still exits. The daemon draws `screen::visualization::view_visualization` — a
  `NOSTALGIA VISUALIZATION` title band over the shared analyzer field — for that id; the band's
  drag region emits `Message::VisualizationWindowDragged`, which drags only that window, and the
  window's move is ignored by the saved main-window position. Its iced title is
  `NOSTALGIA VISUALIZATION` for that id.
- The main window's docked library section is independent of the playlist window: the options
  menu's `Library: Shown/Hidden` row, the remote `--library` command, and plain or Shift-held `L`
  keep `Message::ToggleLibraryPanel`. `L` is this project's own binding, not a Winamp one;
  Ctrl+L remains the Play URL toggle, while Alt+L, Logo+L, Ctrl+Shift+L, Ctrl+Alt+L, and
  Ctrl+Logo+L stay unbound. The
  root `view`
  draws the whole normal-mode library column — the `NOSTALGIA LIBRARY` band, the
  Back/Retry/Open/Top/Sort/Reload and flat-list buttons, the search row, the browse list, and
  the library footer — exactly when `WinampPlayer::library_panel_visible` holds. The library
  section is open on a first launch, the flag is saved per `## Settings persistence`, and hiding it
  keeps the title bar, Now Playing bar, seek bar, transport row, and equalizer section drawn without
  changing any playback, equalizer, browse, search, selection, or window-size state. Shade mode
  leaves the flag alone.
- The main transport row's fixed-width options button (`≡`, the glyph part 2/4 of the
  pixel-font split swapped the lightning `⚡` in for so the shape face draws it crisp)
  follows `PL`, separated by the row's
  usual gap, and publishes `Message::ToggleOptions`, the same message as the LCD strip's `O`.
  The root `view` draws the options menu only while `WinampPlayer::options_visible` holds outside
  shade mode, so the button never changes playback, browse, search, equalizer audio, volume, or
  balance.
- The equalizer band row puts the vertical preamp slider leftmost, then the `+12 DB` / `0 DB` /
  `-12 DB` scale, then the ten band sliders. The scale reads top to bottom beside the rail's top,
  middle, and bottom, and the preamp label shares the band labels' text row. The ten band columns
  share one pinned width (`EQ_BAND_COLUMN_WIDTH`, the widest frequency label's advance plus slack),
  so the band row is `BAND_ROW_WIDTH` wide and the preamp column — whose `Preamp` label is wider
  than any band label — keeps its natural width. The response curve
  above them starts at the first band, not over the preamp and scale, and spans exactly the band
  row's width: its plot pins to `BAND_ROW_WIDTH`, its left edge sits on the first band's column,
  its right edge on the last band's column, and every band marker lands over its band's slider,
  never over empty panel beside the row. The curve draws a dim
  `theme::lcd_green_dim()` guide behind its `theme::lcd_green()` trace: a dotted line on the 0 dB
  midline and one full-height marker at each band position, evenly spaced from the plot's left
  edge to its right edge. The trace passes exactly through each band's gain and is eased between
  adjacent bands with a cubic smoothstep, so it meets every band at a zero slope rather than
  leaving the corners straight segments would.
- The equalizer header's `EQ` and `AUTO` toggles draw the sunken `theme::button_face_pressed()`
  chrome while on and the raised `theme::button_face()` while off, with plain `EQ` and `AUTO`
  labels that carry no state word in either state, built by
  `views::equalizer::eq_toggle` (via `toggle_button`) and `views::equalizer::auto_toggle`.
- The equalizer's preset field is a small sunken well — a `theme::lcd_background()` groove with a
  `theme::panel_edge_dark()` outline — showing the applied preset's name, or `Custom` when
  `AppState::eq_preset` is `None`, drawn in `theme::text()` so a hand-tuned curve reads as a value
  rather than an empty control, and opening the preset menu on press — or on Alt+P — with no
  dropdown arrow. The preset menu is a transient modal panel: its rows are the current
  `preset_choices` list, rebuilt every refresh; the opening highlight sits on the applied
  preset's row, or on `Save preset…` when the curve reads `Custom`; Up/Down move it clamping at
  the drawn rows; Enter activates the highlighted row through the same
  `Message::EqPresetSelected` a click sends, and the update arm closes the menu on every pick;
  the menu closes on activation, on a backdrop press, on Escape, and on opening any other panel.
- The root `view` draws the browse level named by `CurrentView` from that level's own buffer and
  cached row text, with its loading, failure, or empty-search placeholder chosen from that same
  level's flags, and marks the playing row only in the Songs, All Songs, and Recently Played lists.
- The root `view` draws Back on every level below Artists and Retry while the showing list's
  fetch has failed on Artists or one of the eight flat root lists (All Songs, All Albums,
  Recently Added, Recently Played, Playlists, Genres, Years, Composers). It draws no Retry for a
  failed album's or song list, whose fetch is issued through a parent row and recovers by Back
  and reopening. The All Songs, All Albums, Playlists, Genres, Years, Composers, Recently Added,
  and Recently Played buttons appear only on Artists, in one row. That row, the three first-launch sample artist rows, their footer, and the library transport strip all fit the fixed 1024×768 main window while the equalizer is open.
- The app bar and the two section bands are `TITLE_BAR_HEIGHT` tall. The app bar centers
  `NOSTALGIA` between gold tapes with its M and shade/minimize/close controls pinned at the
  edges. Normal mode draws `NOSTALGIA EQUALIZER` immediately above the equalizer and
  `NOSTALGIA LIBRARY` immediately above the browse controls; the section bands emit no messages
  and are absent in shade mode.
- The shade/minimize/close window buttons draw their `□`/`–`/`✕` glyphs at
  `TITLE_BAR_WINDOW_GLYPH_SIZE` (5), whose painted ink stays inside the `TITLE_BAR_HEIGHT` band's
  face rows with at least one clean margin row; iced measures a pixel-font `Text` inside a
  `Button` with a degenerate ~2px height and the renderer paints the ink a few pixels below that
  box, so at 8 the strokes landed on the bar's bottom bevel and read as cut off. The `M` menu
  button keeps the letterform face's native 8px stock under `TITLE_BAR_MENU_GLYPH_SIZE`.

**Enforced by.** `views::view_browse_nav_buttons` in `src/ui/views/browse/controls.rs` pushes the Top, Sort,
and Reload buttons into one `Row`; `views::view_flat_list_buttons` in the same module pushes the
eight flat-list buttons into one `Row`. `views::view_transport_controls`,
`views::transport::transport_buttons`, and `views::transport::transport_glyphs` in
`src/ui/views/transport.rs` build the glyph row from `views::fixed_width_sized_button`s at
`GLYPH_SIZE`, with Repeat and Shuffle built by `repeat_toggle`/`shuffle_toggle` through the
transport module's own `state_glyph_button` builder, whose glyph text carries
`theme::led_on()`/`theme::button_text()` (`src/ui/theme.rs`), and
`iced::widget::Tooltip`s; `views::transport::eq_panel_toggle` and
`views::transport::playlist_window_toggle` spec the EQ and PL toggles, which
`views::transport::panel_toggle_button` builds and `style::toggle_button_style`
in `src/ui/style.rs` sinks while its panel is shown,
`handlers::window::toggle_equalizer_panel`, `handlers::window::toggle_library_panel`, and
`handlers::window::toggle_playlist_window` flip the layout and window state; `shortcuts::classic::shortcut` in
`src/ui/shortcuts/classic.rs` maps plain and Shift-held E to that same message; `view` pushes the
equalizer section only while that flag holds; `screen::view_for` in `src/ui/screen/mod.rs`
routes the playlist editor's id to `screen::playlist::view_playlist` and every other id to
`view`; `views::mini_transport::mini_transport_controls`
projects the same glyph spec for the shade strip and the library footer.
`views::equalizer::eq_toggle` (through `toggle_button`) and `views::equalizer::auto_toggle`
(through `fixed_width_toggle_button`) sink the header's EQ and AUTO toggles while on;
`views::equalizer::preamp_column`, `views::equalizer::db_scale_column`,
`views::equalizer::response_curve_offsets`, `views::equalizer::response_curve_row`, and
`views::view_equalizer`
in `src/ui/views/equalizer.rs` build the equalizer band row, ease the trace between bands, and
align the curve with it;
`views::view_equalizer` draws the preset field as a button whose label resolves through
`views::equalizer::preset_pick_list_label` and which publishes `Message::ToggleEqPresetMenu`,
painting the well with `style::eq_preset_field_button_style` in `src/ui/style.rs`;
`handlers::mixer::toggle_eq_preset_menu`, `eq_preset_selection_up`,
`eq_preset_selection_down`, and `eq_preset_selection_activate` own the menu flag, its opening
highlight, and the keyboard rows, the `Message::EqPresetSelected` update arm closes the menu on
every pick, `screen::overlay::apply_overlays` draws `views::view_eq_preset_menu_overlay` while
the flag holds, and `KeyMode::EqPresets` in `src/ui/subscriptions/mod.rs` installs the menu's
Up/Down/Enter mapper. The browse
and transport layout tests lay out the whole root `view` through the test-only
`src/ui/layout_capture/` harness; the equalizer layout test lays out `view_equalizer` directly.
`view_library` in `src/ui/screen/library.rs` matches on `CurrentView` and passes each arm that level's buffer, caches,
and current-track id, reads the showing level's own failure with `showing_list_error`, and gates
its Back, Retry, and flat-list buttons on `can_go_back`, `can_retry_list`, and a
`CurrentView::Artists` match; `handlers::browse::lists::retry_showing_list` re-issues only the
showing direct-fetch list's own fetch (Artists or a flat root list) and is a no-op on an album's
or song list, which recovers by Back and reopening. `views::view_title_band` and
`views::title_bar::title_tape` in `src/ui/views/title_bar.rs` build the
section bands and the app bar's tape/label row from `theme::title_tape()` and
`theme::title_tape_shadow()`; the modal panels' headings — including the Rename list, Rename preset,
and Edit note modes — draw their own heading from the shared `views::modal::panel_heading` in that
same tape gold, most of them through the shared `views::modal::panel_column`; the Options menu
(`views::options::view_options_overlay`), the Sort panel
(`views::view_sort_menu_overlay`), the equalizer preset menu
(`views::view_eq_preset_menu_overlay`), and the browse context menu
(`views::view_browse_context_overlay`) share the heading but keep their own tighter row spacing.
`view_player_panels` in `src/ui/screen/player_panels.rs` and `view_library` in
`src/ui/screen/library.rs` push their section bands into the normal-mode tree only. The harness records each drawn text fragment's absolute bounds with iced's headless
tiny-skia renderer.

**Pinned by.**
- `browse_nav_buttons_place_sort_beside_top` (in `src/ui/tests/screen_tests.rs`)
- `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (in `src/ui/views/tests/chrome.rs`)
- `repeat_and_shuffle_toggles_stay_raised_in_either_state` (in `src/ui/views/tests/transport.rs`)
- `eq_and_auto_toggles_sink_while_on` (in `src/ui/views/tests/equalizer.rs`)
- `browse_nav_buttons_place_reload_beside_sort` (in `src/ui/tests/screen_tests.rs`)
- `transport_row_keeps_play_and_pause_glyphs_fixed_across_playback_states` (in `src/ui/tests/transport_tests.rs`)
- `root_view_draws_the_transport_glyph_row` (in `src/ui/tests/transport_tests.rs`)
- `retry_button_is_available_on_a_failed_flat_list_but_not_a_child_level` (in `src/ui/views/tests/browse.rs`)
- `root_view_offers_back_retry_and_flat_list_buttons_only_where_they_belong` (in `src/ui/tests/screen_tests.rs`)
- `retry_browse_list_refetches_the_failed_flat_list_in_place` (in `src/ui/tests/loading_tests.rs`)
- `first_launch_artists_view_fits_its_rows_footer_and_transport_in_the_window` (in `src/ui/tests/screen_tests.rs`)
- `root_view_draws_the_current_browse_levels_own_rows` (in `src/ui/tests/root_view_levels_tests.rs`)
- `root_view_draws_each_browse_levels_own_placeholder` (in `src/ui/tests/root_view_levels_tests.rs`)
- `root_view_draws_the_equalizer_and_library_title_bands_in_order` (in `src/ui/tests/screen_tests.rs`)
- `title_bar_window_button_glyphs_draw_inside_the_bar_face` (in `src/ui/tests/title_bar_glyph_fit_tests.rs`)
- `toggle_equalizer_panel_hides_and_restores_the_section` (in `src/ui/tests/panels_tests.rs`)
- `toggle_library_panel_hides_and_restores_the_library_section` (in `src/ui/tests/panels_tests.rs`)
- `e_toggles_the_equalizer_panel_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `e_in_shade_mode_leaves_the_equalizer_panel_alone` (in `src/ui/tests/shortcuts_tests.rs`)
- `l_toggles_the_library_panel_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `l_in_shade_mode_leaves_the_library_panel_alone` (in `src/ui/tests/shortcuts_tests.rs`)
- `alt_e_toggles_the_playlist_window_and_back` (in `src/ui/tests/shortcuts_tests.rs`)
- `alt_e_in_shade_mode_still_toggles_the_playlist_window` (in `src/ui/tests/shortcuts_tests.rs`)
- `alt_g_toggles_the_equalizer_panel` (in `src/ui/tests/shortcuts_tests.rs`)
- `toggle_playlist_window_opens_then_closes` (in `src/ui/tests/playlist_window_tests.rs`)
- `toggle_playlist_window_reopens_before_the_close_confirmation` (in `src/ui/tests/playlist_window_tests.rs`)
- `close_waits_for_a_pending_playlist_window_open` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `close_waits_for_a_pending_visualization_window_open` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `a_late_open_confirmation_clears_a_closed_windows_pending_open` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `playlist_window_settings_size_to_the_saved_window_while_the_visualization_takes_its_own_size` (in `src/ui/tests/playlist_window_tests.rs`)
- `the_playlist_window_is_titled_for_its_id_only` (in `src/ui/tests/playlist_window_tests.rs`)
- `view_for_routes_the_playlist_window_to_its_own_tree` (in `src/ui/tests/playlist_window_tests.rs`)
- `shaded_root_view_draws_no_section_title_bands` (in `src/ui/tests/shade_tests.rs`)
- `title_band_centers_its_label_at_the_title_bar_height` (in `src/ui/views/tests/chrome.rs`)
- `title_bar_centers_its_name_between_its_edge_controls` (in `src/ui/views/tests/chrome.rs`)
- `transport_glyphs_match_the_mockup_order_and_widths` (in `src/ui/views/tests/transport.rs`)
- `transport_buttons_keep_a_fixed_width_across_label_changes` (in `src/ui/views/tests/transport.rs`)
- `transport_buttons_keep_their_measured_face_widths` (in `src/ui/views/tests/transport.rs`)
- `repeat_and_shuffle_glyphs_fit_their_pinned_faces` (in `src/ui/views/tests/transport.rs`)
- `transport_row_sliders_draw_the_neutral_groove_not_a_level_tint` (in `src/ui/views/tests/transport.rs`)
- `eq_panel_toggle_targets_the_visibility_flag` (in `src/ui/views/tests/transport.rs`)
- `playlist_window_toggle_targets_the_playlist_window` (in `src/ui/views/tests/transport.rs`)
- `main_transport_and_shade_strip_share_glyphs_order_and_widths` (in `src/ui/views/tests/shade.rs`)
- `equalizer_preamp_and_db_scale_sit_left_of_the_band_sliders` (in `src/ui/views/tests/equalizer.rs`)
- `equalizer_pick_list_shows_custom_for_a_hand_tuned_curve` (in `src/ui/views/tests/equalizer.rs`)
- `eq_and_auto_buttons_draw_plain_labels_in_both_states` (in `src/ui/views/tests/equalizer.rs`)
- `preset_field_is_a_sunken_dark_well_in_the_header_band` (in `src/ui/views/tests/equalizer.rs`)
- `eq_preset_field_button_style_is_a_dark_sunken_well` (in `src/ui/style/tests.rs`)
- `pressing_the_preset_field_opens_the_preset_menu` (in `src/ui/views/tests/equalizer.rs`)
- `eq_preset_menu_overlay_draws_every_choice_row_and_publishes_picks` (in `src/ui/views/tests/equalizer.rs`)
- `eq_preset_menu_opens_on_the_applied_built_ins_row` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_opens_on_the_save_row_for_a_custom_curve` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_reopening_starts_the_highlight_at_the_applied_row` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_up_and_down_clamp_at_the_first_and_last_row` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_activate_runs_each_row_exactly_like_its_mouse_click` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_activate_with_a_stale_index_runs_nothing` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_a_mouse_row_pick_closes_the_menu` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_and_other_transient_panels_are_mutually_exclusive` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `escape_closes_the_eq_preset_menu` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `eq_preset_menu_opens_from_a_shaded_window_after_restoring_it` (in `src/ui/tests/eq_preset_menu_tests.rs`)
- `alt_p_toggles_the_eq_preset_menu_and_back` (in `src/ui/tests/shortcuts_tests.rs`)
- `eq_preset_shortcut_maps_alt_p_and_rejects_other_chords` (in `src/ui/shortcuts/tests.rs`)
- `message_for_eq_presets_maps_up_down_enter_and_falls_back` (in `src/ui/shortcuts/tests.rs`)
- `eq_preset_menu_navigation_joins_the_captured_event_allowance` (in `src/ui/tests/subscriptions_tests.rs`)
- `response_curve_offsets_follow_the_band_gains` (in `src/ui/views/tests/equalizer.rs`)
- `response_curve_guide_draws_the_zero_db_line_and_band_markers_behind_the_trace` (in `src/ui/views/tests/equalizer.rs`)
- `response_curve_spans_exactly_the_band_row_underneath_it` (in `src/ui/views/tests/equalizer.rs`)
- `every_band_label_fits_its_pinned_column` (in `src/ui/views/tests/equalizer.rs`)
- `toggle_button_style_sinks_while_on` (in `src/ui/style/tests.rs`)

**History.** Reconstructed from "Sort renders below Top instead of beside it, contradicting the
documented layout" and "Transport buttons resize to their label text, so pressing Play/Pause
reflows the whole control row" in `BUGS-FIXED.md`. Both carried a `real-run-needed` validation
gap; the shared harness closes it. The E key joined the `EQ` toggle as the same message
(2026-10-24). The `PL` toggle joined the row beside `EQ` as a layout-only gate on the whole
library column (2026-10-24). The response curve gained its dim 0 dB and band guide behind the
trace (2026-10-26). Its spans are eased between adjacent bands with a cubic smoothstep, so the
trace meets every band at a zero slope (2026-10-26). The transport row's combined Play/Pause
glyph split into separate Play and Pause buttons that dispatch the explicit messages the X and C
keys use, leaving the row playback-independent (2026-10-26).
Split root assembly into branch modules, retaining the shared LCD/footer snapshot and the
outer OptionsShortcut wrapper (2026-10-26 by the feature role).
Repeat and Shuffle sink while on, through `fixed_width_toggle_button` (2026-10-27; superseded
2026-10-30: the faces traded the `Repeat/Shuffle: On/Off` text labels for the base skin's square
LED markers, lit `theme::led_on()` while the flag is on, with the chrome raised at rest in either
state — the options menu keeps its `Repeat: On/Off` and `Shuffle: On/Off` text rows through
`repeat_label`/`shuffle_label`; superseded again 2026-12-18: the faces are glyph-only square
buttons whose glyph lights `theme::led_on()` while the flag is on and engraves
`theme::button_text()` while off, and the volume and balance sliders draw the neutral groove
because the base skin's row carries grooved sliders with no colored rail).
The equalizer's EQ and AUTO buttons sink while on, through `eq_toggle` and `auto_toggle` (2026-10-27).
The band columns share one pinned width and the response curve's plot pins to the band row's width,
so the curve spans the sliders beneath it instead of the panel (2026-12-18).
Plain and Shift-held L joined the docked library section's toggle as the same message through the
configurable `library-panel` action (2026-12-11).

## Playlist window

**Guarantee.** The playlist editor window draws the same browse surface as the main window's
docked library, from the same `WinampPlayer` state:

- `screen::playlist::view_playlist` stacks the `NOSTALGIA PLAYLIST` title bar above
  `screen::library::view_library`, so the window shows the current browse level's
  `NOSTALGIA LIBRARY` band, its Back/Retry/Open/Top/Sort/Reload and flat-list buttons, the search
  row, the rows, and the compact transport footer. The footer comes from
  `screen::player_panels::view_library_footer`, which resolves the readout from the shared state
  the same way the docked library does, so a selection or playback in either window appears in
  the other on the next view. A `Row` places `views::view_playlist_resize_grip` after the footer,
  so the 12px grip sits at the window's bottom-right and the volume slider ends just left of it.
  The grip is a `MouseArea` over `theme::window_background()` whose press publishes
  `Message::PlaylistWindowResizeDragged`; `handlers::window::playlist_window_resize_dragged`
  turns that into `iced::window::drag_resize(id, Direction::SouthEast)` only while the playlist
  id is stored and the window is unshaded, and returns `Task::none()` otherwise.
- The unshaded playlist window is resizable with a 550×320 minimum. `WinampPlayer::playlist_window_size`
  starts at `PLAYLIST_WINDOW_SIZE`; `handlers::window::window_resized` replaces it only when the
  resized id is the stored playlist window, `playlist_window_shaded` is false, and the reported
  height is at least `PLAYLIST_WINDOW_SIZE.height` within one pixel of DPI-rounding slack, so the
  main window's and the shade strip's resize reports change nothing even when a strip resize lands
  after an unshade has cleared the flag, while a windowed visualization report stores the
  visualization size independently. The minimum height, not
  the strip's exact `views::SHADED_HEIGHT`, is the bound because a fractional scale factor makes
  the strip report slightly more than 14: at 125% a 14px strip is 17.5 physical pixels, rounded
  to 18 and converted back to 14.4 logical pixels.
  `playlist_window_target_size(shaded, size)` clamps the stored size to at least 550×320 when
  unshaded and uses that width at `views::SHADED_HEIGHT` when shaded, and
  `playlist_window_settings(position, shaded, size)` opens the unshaded window `resizable: true`
  with `min_size: Some(PLAYLIST_WINDOW_SIZE)` and the strip `resizable: false` with no minimum.
- The playlist window's title bar draws `NOSTALGIA PLAYLIST` between the same gold tapes as the
  app bar. A press on it publishes `Message::PlaylistWindowDragged`, which drags the playlist
  window through `iced::window::drag` only while `WinampPlayer::playlist_window` holds an id; its
  `✕` button publishes `Message::ClosePlaylistWindow`, which clears the PL button's pressed
  state and then asks the window system to close that window. `Message::WindowClosed` then
  clears the stored id, exactly as the window manager's close does; clearing the flag in the
  close message keeps that message's save point from recording the window as open. While that
  confirmation is outstanding the id stays stored but the pressed state is clear, so a press on
  the PL button, Alt+E, or the OPTIONS row reopens a fresh window rather than closing the
  already-closing one. `window_opened` accepts only the id the open request stored, so a stale
  confirmation from an earlier open cannot replace a newer id after a close and reopen.
- The window rolls up to the base skin's 14px strip. Its title bar's `□` button and a double-click
  on its drag band publish `Message::TogglePlaylistWindowShade`, as do the strip's own `□` and
  double-click; `handlers::window::toggle_playlist_window_shade` flips
  `WinampPlayer::playlist_window_shaded` and, while the playlist id is stored, resizes that window
  to `playlist_window_target_size(shaded, playlist_window_size)` — the stored size (never below
  550×320) unshaded, that width at `views::SHADED_HEIGHT` shaded. The remote
  `playlist-window-shade`/`playlist-window-unshade` commands map to
  `Message::SetPlaylistWindowShade`, whose handler
  `handlers::window::set_playlist_window_shade` returns `Task::none()` when
  `playlist_window_shaded` already matches the request and otherwise calls the same toggle, so a
  repeated same-direction command changes nothing while the local `□` still flips both ways. The
  shade batch clears the
  minimum before resizing and removes resizability after, and the unshade batch resizes before
  restoring the minimum and resizability, so the old 320px minimum cannot clamp the 14px strip.
  While the flag holds, `view_playlist` draws only
  `views::view_playlist_shade_strip` with the current track's number, artist, label, and total
  time, so the browse rows and footer are dropped. The strip's `✕` closes through
  `Message::ClosePlaylistWindow`. The OPTIONS menu's `Playlist window: Shown/Hidden` row reads
  `WinampPlayer::playlist_window_visible` — the pressed-state flag the `PL` button draws — through
  `OptionsState::playlist_window_visible`, so a close reads `Hidden` at once even while the window
  system is still confirming it, and publishes the same shared
  `Message::TogglePlaylistWindow` as the `PL` button, Alt+E, and the remote `playlist-window`
  command. Opening and closing the window
  keeps the shade flag: neither `toggle_playlist_window`, `restore_playlist_window`, nor a
  `WindowClosed` reset clears `playlist_window_shaded`, so closing a rolled-up window and
  reopening it brings back the strip, and the strip's `□` restores the full window.
- The window's open state, position, size, and rolled-up state survive a relaunch: `playlist_window_visible`
  is saved as `playlist_window_visible=<bool>`, `playlist_window_shaded` as
  `playlist_window_shaded=<bool>`, `playlist_window_position` as
  `playlist_window_position=<x>,<y>` (no line until a position is known), and
  `playlist_window_size` as `playlist_window_size=<w>,<h>` (no line until a resize leaves the size
  different from the 550×320 default; a malformed, zero, negative, or larger-than-65,535 pair is
  reported and ignored, so a damaged file cannot ask the window system for an enormous window).
  Opening, closing, or
  shading the window keeps those flags in sync, and boot restores them through
  `adopt_saved_settings`, then `restore_playlist_window` reopens the window at
  `playlist_window_settings(playlist_launch_position, saved shade, playlist_window_size)`, whose
  position is clamped inside the monitor like the main window's and whose size is
  `playlist_window_target_size`: the saved size (never below 550×320) or its width at the
  14px strip. The resized size survives a relaunch through the saved `playlist_window_size=` line, as
  well as a close and reopen in the same run. A move of the playlist window stores only
  `playlist_window_position`; a move of the main window stores only `window_position`.

  `playlist_window_settings` sets `exit_on_close_request: false`, so a window-manager close
  reaches `window_close_requested`, which clears the pressed state before the close task runs;
  the default would close directly and leave the close request's save point recording it open.

  A quit (`Message::CloseWindow`, also reached by a window-manager close of the main window)
  that arrives while either secondary window's `window::open` task is still unresolved is
  deferred in `WinampPlayer::quit_pending`: it records the opening ids and exits from
  `window_opened` or `visualization_window_opened` (or `window_closed`) once they confirm.
  Exiting inside iced's window-creation handler resumes its already-completed runner future
  and panics, so the quit must wait for the open to settle.

**Enforced by.** `screen::playlist::view_playlist` in `src/ui/screen/playlist.rs` stacks
`views::view_playlist_title_bar` over `screen::library::view_library` with the footer from
`screen::player_panels::view_library_footer` followed by `views::view_playlist_resize_grip` in a
`Row`; `views::playlist::view_playlist_title_bar` in
`src/ui/views/playlist.rs` builds the band from `views::title_bar::title_band_content` inside
`MouseArea::on_press(Message::PlaylistWindowDragged)` with a
`views::title_bar::title_bar_glyph_button` publishing `Message::ClosePlaylistWindow`.
`views::playlist::view_playlist_resize_grip` delegates to the shared
`views::view_resize_grip` in `src/ui/views/resize_grip.rs` with
`Message::PlaylistWindowResizeDragged`, so the playlist and
visualization grips draw the same 12px corner inside a `MouseArea`;
`handlers::window::playlist_window_resize_dragged` calls
`iced::window::drag_resize(id, Direction::SouthEast)` only for a stored unshaded playlist id and
`handlers::window::window_resized` stores the reported size only for that same window.
`handlers::window::playlist_window_dragged` and `handlers::window::close_playlist_window` act on
the stored playlist id and return `Task::none()` with none open; `screen::view_for` routes the
playlist id to `view_playlist`. `handlers::window::window_moved` routes the playlist id to
`playlist_window_position`; `handlers::window::restore_playlist_window` opens the window at boot
through `playlist_window_settings(playlist_launch_position(saved), saved_shaded, playlist_window_size)`,
and `init_ui` batches it with the boot tasks; `playlist_launch_position` clamps through the same `clamp_into_monitor` as
`launch_position`. `views::playlist::view_playlist_shade_strip` builds the 14px strip inside
`MouseArea::on_press(Message::PlaylistWindowDragged)` and
`on_double_click(Message::TogglePlaylistWindowShade)` with `□` and `✕` glyph buttons;
`handlers::window::toggle_playlist_window_shade` flips the flag, resizes through
`playlist_window_target_size`, and batches `iced::window::set_min_size` and
`iced::window::set_resizable` around the resize; `screen::playlist::view_playlist` swaps the strip
in while `playlist_window_shaded` holds; `OptionsChoice::PlaylistWindow`,
`OptionsRow::PlaylistWindow`, and `views::options::playlist_window_label` route the menu row
through `Message::TogglePlaylistWindow`.

**Pinned by.**
- `playlist_title_bar_names_the_playlist_window` (in `src/ui/views/tests/playlist.rs`)
- `playlist_title_bar_close_button_publishes_close_message` (in `src/ui/views/tests/playlist.rs`)
- `playlist_title_bar_drag_publishes_drag_message` (in `src/ui/views/tests/playlist.rs`)
- `playlist_title_bar_shade_button_publishes_shade_toggle` (in `src/ui/views/tests/playlist.rs`)
- `playlist_title_bar_double_click_toggles_shade` (in `src/ui/views/tests/playlist.rs`)
- `playlist_shade_strip_draws_the_track_and_its_length` (in `src/ui/views/tests/playlist.rs`)
- `playlist_shade_strip_publishes_drag_restore_and_close` (in `src/ui/views/tests/playlist.rs`)
- `playlist_resize_grip_press_publishes_the_resize_drag` (in `src/ui/views/tests/playlist.rs`)
- `playlist_window_settings_size_to_the_saved_window_while_the_visualization_takes_its_own_size` (in `src/ui/tests/playlist_window_tests.rs`)
- `window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `a_late_strip_resize_after_unshade_keeps_the_unshaded_size` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `a_strip_resize_rounded_up_by_fractional_scaling_keeps_the_unshaded_size` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `saved_playlist_window_state_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `a_playlist_window_resize_reaches_the_saved_snapshot_once` (in `src/ui/tests/toggle_persist_tests.rs`)
- `playlist_window_size_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `playlist_window_resize_dragged_schedules_work_only_for_an_open_unshaded_id` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `playlist_window_view_draws_the_shared_browse_list_and_footer` (in `src/ui/tests/playlist_window_tests.rs`)
- `shaded_playlist_window_draws_the_strip_and_no_browse_rows` (in `src/ui/tests/playlist_window_tests.rs`)
- `playlist_window_target_size_keeps_the_width_and_shades_to_14px` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `toggle_playlist_window_shade_flips_the_flag_and_resizes_only_when_open` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `set_playlist_window_shade_is_idempotent` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `set_playlist_window_shade_without_an_open_window_flips_only_the_flag` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `closing_and_reopening_the_playlist_window_keeps_the_shade` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `toggle_playlist_window_shade_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `set_playlist_window_shade_saves_only_when_the_state_changes` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_playlist_window_shade_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `main_window_view_keeps_the_main_title_bar` (in `src/ui/tests/playlist_window_tests.rs`)
- `playlist_window_drag_schedules_work_only_with_an_open_playlist_id` (in `src/ui/tests/playlist_window_tests.rs`)
- `close_playlist_window_schedules_work_only_with_an_open_playlist_id` (in `src/ui/tests/playlist_window_tests.rs`)
- `the_playlist_close_button_saves_the_window_closed_at_once` (in `src/ui/tests/playlist_window_tests.rs`)
- `window_opened_ignores_a_stale_playlist_id` (in `src/ui/tests/playlist_window_tests.rs`)
- `a_playlist_close_confirmation_releases_a_quit_waiting_on_its_open` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `a_foreign_close_confirmation_keeps_a_deferred_quit_waiting` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `window_opened_pins_a_playlist_window_only_while_always_on_top_holds` (in `src/ui/tests/always_on_top_tests.rs`)
- `playlist_window_restore_opens_only_when_the_saved_flag_holds` (in `src/ui/tests/playlist_window_tests.rs`)
- `saved_playlist_window_state_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `window_moved_stores_the_playlist_and_main_positions_independently` (in `src/ui/tests/window_tests.rs`)
- `playlist_launch_position_clamps_the_saved_point_or_uses_the_default` (in `src/ui/tests/launch_position_tests.rs`)
- `playlist_window_state_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `options_playlist_window_row_opens_and_closes_the_window` (in `src/ui/tests/options_menu_tests.rs`)
- `options_playlist_row_hides_the_window_during_the_close_confirmation` (in `src/ui/tests/options_menu_tests.rs`)

## Visualization window

**Guarantee.** The separate visualization window is opened, routed, dragged, and closed
independently of the main and playlist windows. `handlers::window::toggle_visualization_window`
opens `visualization_window_settings()` — an undecorated, resizable window at the stored size
(480×270 initially, never below 240×135) — and stores
the id `iced::window::open` returns immediately in `WinampPlayer::visualization_window`, so a
second choice closes it before the open task lands; closing clears the id at once and
`Message::WindowClosed` confirms it. `visualization_window_opened` accepts only the stored id: a
confirmation for a different id is a late open from before a close and reopen and leaves the
newer id (or the closed state) alone, so a late task can neither reopen a closed window nor
replace a newer one.
`Message::VisualizationWindowDragged` schedules `iced::window::drag` for the stored id and is a
no-op without one; `Message::CloseVisualizationWindow` closes only that window. Closing the
visualization window through the window manager leaves the main window running, while the main
window's close request still exits. `visualization_window_settings` sets
`exit_on_close_request: false`, so that window-manager close reaches
`window_close_requested`, which clears the stored id before the close task runs; the default
would close directly and leave the close request's save point recording it open. `screen::view_for` draws
`screen::visualization::view_visualization` for the stored visualization id and the main tree for
every other id, and `handlers::window::window_title` names that id `NOSTALGIA VISUALIZATION`. The
options menu's `Visualization window: Shown/Hidden` row reads the id through
`OptionsState::visualization_window_visible` and applies the same
`Message::ToggleVisualizationWindow` toggle as the local controls and the remote
`visualization-window` command. The configurable `visualization-window` action
(`shortcuts::keymap::action_message`) binds Ctrl+Shift+E by default and publishes the same
`Message::ToggleVisualizationWindow`, so the chord, the row, and the remote command run the one handler. The window's open state is persisted (see
`## Settings persistence`): the boot closure calls
`handlers::window::restore_visualization_window` with the loaded
`visualization_window_visible` value, which opens the window through
`visualization_window_settings()` and stores the id at once only when the saved value is true,
and schedules nothing for a saved-closed window; because it runs before the first update, the
restored id is in place before the first settings snapshot is written.

The window's screen position is saved and restored the same way (see
`## Settings persistence`): `Message::WindowMoved` stores a moved visualization window's point
in `WinampPlayer::visualization_window_position` when the moved id is the visualization window's
and `visualization_fullscreen` is clear, so a move leaves the main and playlist positions alone
and theirs leave it alone; a move reported while the window is fullscreen is ignored, since some
window systems report the fullscreen placement as a move and saving it would replace the windowed
spot with the screen origin, while a move reported after the flag clears is saved normally.
`toggle_visualization_window` and `restore_visualization_window` open through
`visualization_window_settings(visualization_launch_position(position), visualization_window_size)`,
whose saved point is clamped inside the monitor the window opens on by `clamp_into_monitor`, so
closing and reopening during the run uses the last reported windowed position instead of the
window system's default.

The window's bottom-right corner carries a resize grip while it is windowed:
`screen::visualization::view_visualization` overlays `views::view_visualization_resize_grip`
inside a `Fill`/`Fill` container aligned end/end over the title band and field, and omits the
grip while `visualization_fullscreen` holds. The grip is the shared `views::view_resize_grip`,
a 12px-wide, `MINI_TRANSPORT_HEIGHT`-tall `MouseArea` whose press publishes
`Message::VisualizationWindowResizeDragged`;
`handlers::window::visualization_window_resize_dragged` turns that into
`iced::window::drag_resize(id, Direction::SouthEast)` only while the visualization id is stored
and the window is not fullscreen, and returns `Task::none()` otherwise. The window opens
`resizable: true` with `VISUALIZATION_WINDOW_MIN_SIZE` as its minimum.
`WinampPlayer::visualization_window_size` starts at `VISUALIZATION_WINDOW_SIZE` (480×270) and
`handlers::window::window_resized` replaces it only when the resized id is the stored
visualization window and `visualization_fullscreen` is clear, so the playlist and main sizes are
left alone, a fullscreen resize report is ignored, and closing and reopening the window in the
same run keeps the windowed size. The size is persisted beside the position: see
`## Settings persistence` for the `visualization_window_size=` line; `adopt_saved_settings`
restores a saved pair or the 480×270 default, and `persist_settings_if_changed` writes the line
only when the size differs from the default. `visualization_window_settings` raises each saved
axis to `VISUALIZATION_WINDOW_MIN_SIZE` before opening it, so a hand-edited size below 240×135
still opens at that floor.

The field below the 12 px title band fills the window — 480×258 at the windowed 480×270 size and
the fullscreen screen otherwise — and draws the same stored spectrum as the LCD, sharing one poll
rather than running a second analyzer: `views::view_visualization_field_filling` wraps
`views::view_visualization_field_sized` in iced's responsive widget, so the field's columns divide
its actual width and its bars and scope rows scale to its actual height. It builds one
bottom-aligned column per analyzer bin, each `width / ANALYZER_BINS` wide
(`VISUALIZATION_COLUMN_WIDTH = 480.0 / ANALYZER_BINS` in the windowed field). In `VisualizerMode::Spectrum` each column
draws `bar_segments_for`'s twelve-step ramp from green at the rail to orange at the top and
`visualizer_peak_marker_bottom_for`'s one-pixel gray peak marker; in `VisualizerMode::Scope` each
column draws a one-pixel `theme::lcd_green()` marker at `scope_marker_top_for`'s row around the
field midline; in `VisualizerMode::Off` the field stays black. The field keeps its size
without a spectrum, so the title band never moves. The field is wrapped in a `MouseArea` whose
double click publishes `Message::ToggleVisualizationFullscreen`: the handler flips
`WinampPlayer::visualization_fullscreen` and schedules `iced::window::set_mode` for the stored id —
`Mode::Fullscreen` when the flag holds, `Mode::Windowed` otherwise — and only flips the flag when
no window id is stored. The remote `visualization-fullscreen` and `visualization-windowed`
commands publish `Message::SetVisualizationFullscreen(true)` and `(false)`, whose
`handlers::window::set_visualization_fullscreen` is the idempotent form: it returns `Task::none()`
when no window id is stored (leaving the flag clear so the next open starts windowed) or when the
flag already equals the requested mode, and otherwise stores the flag and schedules
`set_mode(id, Mode::Fullscreen)` or `set_mode(id, Mode::Windowed)` for the stored id; it touches
neither the saved windowed position nor size. While the flag holds, `subscriptions` installs
`listeners::visualization_escape_message`, whose plain or Shift-held Escape press publishes
`Message::ExitVisualizationFullscreen`; that clears the flag and schedules
`set_mode(id, Mode::Windowed)`. `toggle_visualization_window`, `close_visualization_window`,
`window_closed`, and `window_close_requested` clear the flag, so the next open starts windowed.
The LCD row keeps its own 24 px geometry:
`visualizer_bar_heights`, `visualizer_bar_segments`, `scope_marker_top`, and
`visualizer_peak_marker_bottom` are wrappers over the parameterized helpers at
`LCD_VISUALIZER_HEIGHT`.

**Enforced by.** `handlers::window::{visualization_window_settings,
toggle_visualization_window, visualization_window_opened, visualization_window_dragged,
close_visualization_window, toggle_visualization_fullscreen, set_visualization_fullscreen,
exit_visualization_fullscreen,
restore_visualization_window, visualization_launch_position, window_closed,
window_close_requested, window_title}`;
`listeners::visualization_escape_message`; `WinampPlayer::visualization_window`,
`WinampPlayer::visualization_window_position`, `WinampPlayer::visualization_window_size`, and
`WinampPlayer::visualization_fullscreen`; `VISUALIZATION_WINDOW_SIZE` and
`VISUALIZATION_WINDOW_MIN_SIZE`; `visualization_window_resize_dragged`; `screen::view_for` and
`screen::visualization::view_visualization`; `views::view_visualization_title_bar`,
`views::view_visualization_resize_grip`, `views::view_resize_grip`, and
`views::view_visualization_field`; `views::now_playing::visualizer::{bar_heights_for,
bar_segments_for, scope_marker_top_for, visualizer_peak_marker_bottom_for, bar_column_for,
scope_column_for, peak_marker_color}`;
`OptionsChoice::VisualizationWindow`, `OptionsRow::VisualizationWindow`, and
`views::options::visualization_window_label`; the `VisualizationWindowOpened`,
`VisualizationWindowDragged`, `VisualizationWindowResizeDragged`, `ToggleVisualizationWindow`,
`CloseVisualizationWindow`, `ToggleVisualizationFullscreen`, `SetVisualizationFullscreen`, and
`ExitVisualizationFullscreen` messages.

**Pinned by.**

- `visualization_window_settings_are_undecorated_and_resizable` (in `src/ui/tests/visualization_window_tests.rs`)
- `toggle_visualization_window_opens_then_closes` (in `src/ui/tests/visualization_window_tests.rs`)
- `message_for_maps_ctrl_shift_e_to_the_visualization_window` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `ctrl_shift_e_opens_and_closes_the_visualization_window` (in `src/ui/tests/shortcuts_tests.rs`)
- `visualization_window_opened_ignores_a_stale_id` (in `src/ui/tests/visualization_window_tests.rs`)
- `visualization_window_opened_pins_it_only_while_always_on_top_holds` (in `src/ui/tests/always_on_top_tests.rs`)
- `window_closed_clears_the_visualization_id_and_ignores_foreign_ids` (in `src/ui/tests/visualization_window_tests.rs`)
- `a_visualization_close_confirmation_releases_a_quit_waiting_on_its_open` (in `src/ui/tests/window_quit_deferral_tests.rs`)
- `a_close_request_for_the_visualization_window_closes_only_it` (in `src/ui/tests/visualization_window_tests.rs`)
- `the_close_button_closes_only_the_visualization_window` (in `src/ui/tests/visualization_window_tests.rs`)
- `dragging_the_title_band_needs_an_open_visualization_window` (in `src/ui/tests/visualization_window_tests.rs`)
- `visualization_resize_grip_press_publishes_the_resize_drag` (in `src/ui/views/tests/visualization.rs`)
- `visualization_window_resize_dragged_schedules_work_only_for_an_open_windowed_id` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `window_resized_stores_the_unshaded_playlist_and_windowed_visualization_sizes` (in `src/ui/tests/playlist_visualization_shade_tests.rs`)
- `playlist_window_settings_size_to_the_saved_window_while_the_visualization_takes_its_own_size` (in `src/ui/tests/playlist_window_tests.rs`)
- `the_visualization_window_is_titled_for_its_id_only` (in `src/ui/tests/visualization_window_tests.rs`)
- `view_for_routes_the_visualization_window_to_its_own_tree` (in `src/ui/tests/visualization_window_tests.rs`)
- `opening_and_closing_the_visualization_window_reaches_the_saved_snapshot` (in `src/ui/tests/visualization_window_tests.rs`)
- `the_saved_visualization_state_ignores_the_playlist_window` (in `src/ui/tests/visualization_window_tests.rs`)
- `restore_visualization_window_opens_only_when_saved_visible` (in `src/ui/tests/visualization_window_tests.rs`)
- `saved_visualization_window_position_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `saved_visualization_window_size_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `a_visualization_window_resize_reaches_the_saved_snapshot_once` (in `src/ui/tests/toggle_persist_tests.rs`)
- `visualization_window_size_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `window_moved_stores_the_visualization_position_independently` (in `src/ui/tests/window_tests.rs`)
- `a_fullscreen_visualization_move_keeps_the_windowed_saved_position` (in `src/ui/tests/window_tests.rs`)
- `visualization_launch_position_clamps_the_saved_point_or_uses_the_default` (in `src/ui/tests/launch_position_tests.rs`)
- `double_clicking_the_visualization_field_toggles_fullscreen` (in `src/ui/tests/visualization_window_tests.rs`)
- `double_click_toggles_between_fullscreen_and_windowed_modes` (in `src/ui/tests/visualization_window_tests.rs`)
- `remote_fullscreen_sets_and_clears_the_open_windows_mode` (in `src/ui/tests/visualization_window_tests.rs`)
- `remote_fullscreen_without_an_open_window_changes_nothing` (in `src/ui/tests/visualization_window_tests.rs`)
- `fullscreen_without_an_open_window_only_flips_the_flag` (in `src/ui/tests/visualization_window_tests.rs`)
- `escape_leaves_fullscreen_and_restores_the_windowed_mode` (in `src/ui/tests/visualization_window_tests.rs`)
- `every_visualization_close_path_clears_fullscreen` (in `src/ui/tests/visualization_window_tests.rs`)
- `the_visualization_escape_listener_runs_only_while_fullscreen` (in `src/ui/tests/subscriptions_tests.rs`)
- `visualization_window_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `visualization_window_position_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `view_visualization_field_spans_the_window_with_one_column_per_bin` (in `src/ui/views/tests/visualization.rs`)
- `view_visualization_field_scales_its_columns_and_bars_to_a_larger_window` (in `src/ui/views/tests/visualization.rs`)
- `filling_visualization_field_fills_the_available_space` (in `src/ui/views/tests/visualization.rs`)
- `view_visualization_field_spectrum_draws_a_ramp_bar_per_column` (in `src/ui/views/tests/visualization.rs`)
- `view_visualization_field_draws_a_gray_peak_marker_above_a_fallen_bar` (in `src/ui/views/tests/visualization.rs`)
- `view_visualization_field_scope_draws_the_waveform_markers` (in `src/ui/views/tests/visualization.rs`)
- `view_visualization_field_off_draws_a_black_field` (in `src/ui/views/tests/visualization.rs`)
- `bar_heights_for_scales_levels_to_any_field_height` (in `src/ui/views/tests/visualizer_field_scaling.rs`)
- `bar_segments_for_divides_any_field_height_into_twelve_ramp_steps` (in `src/ui/views/tests/visualizer_field_scaling.rs`)
- `scope_marker_top_for_maps_samples_inside_any_field` (in `src/ui/views/tests/visualizer_field_scaling.rs`)
- `visualizer_peak_marker_bottom_for_keeps_the_marker_inside_any_field` (in `src/ui/views/tests/visualizer_field_scaling.rs`)
- `options_visualization_window_row_opens_and_closes_the_window` (in `src/ui/tests/options_menu_tests.rs`)
- `visualization_window_label_mirrors_the_window_state` (in `src/ui/views/options.rs`)
- `options_rows_map_to_mouse_messages_in_draw_order` (in `src/ui/message/options/tests.rs`)
## Window docking

**Guarantee.** The playlist editor and windowed visualization windows dock to the main window when
the user drags one against it:

- `handlers::window::snap_to_main` compares each axis independently: a moved window whose near edge
  is within `WINDOW_SNAP_DISTANCE` (12 logical pixels) of the main window's opposite edge moves
  flush to that edge, on the left, right, top, or bottom, while an axis just beyond the distance
  keeps its coordinate. The boundary is inclusive, and the main window never moves in response.
- `handlers::window::window_move_checked` snaps a moved playlist window by
  `playlist_window_target_size(playlist_window_shaded, playlist_window_size)` — the saved width at
  `views::SHADED_HEIGHT` while rolled up — and a windowed visualization window by
  `WinampPlayer::visualization_window_size`. It reads the main window's visible size as
  `MAIN_WINDOW_SIZE` (1024×768), or its width at `views::SHADED_HEIGHT` while the main window is
  shaded. The snapped point is stored in that window's own position field, so the next settings
  snapshot saves it, and `iced::window::move_to` is scheduled only when the snapped point differs
  from the reported one. The snap task's own flush report stores the same point and schedules
  nothing further. Main-window moves keep their existing path and move no other window, and the
  two secondary windows never snap to each other.
- A fullscreen visualization move is still ignored, so it is neither snapped nor saved. A launch
  with no known main-window point leaves secondary moves unsnapped, exactly as before: the
  `window_position` field stays `None` on Wayland and until a point is known.
- The main window opens with `MAIN_WINDOW_SIZE` set explicitly on its `Settings`, so the snap
  geometry is the window's real size rather than iced's undocumented default. Boot's resolved
  window id bumps `WinampPlayer::window_position_epoch` and schedules
  `iced::window::position(id)` mapped to `Message::MainWindowPositionResolved`; its handler adopts
  `Some(point)` only while the epoch still matches. A main-window move bumps the epoch too, so a
  boot reply that lands after the user moved the window is dropped instead of replacing the newer
  point, and a `None` reply leaves the remembered point alone.

**Enforced by.** `handlers::window::{snap_to_main, snap_secondary_window, window_move_checked,
main_window_position_resolved}`; `WinampPlayer::window_position_epoch`; `MAIN_WINDOW_SIZE`,
`WINDOW_SNAP_DISTANCE`, and the `MainWindowPositionResolved` message; `init_ui` setting the main
window's `size`.

**Pinned by.**

- `snap_to_main_docks_each_side_at_the_distance_boundary` (in `src/ui/tests/window_dock_tests.rs`)
- `snap_to_main_leaves_a_point_just_beyond_the_distance_alone` (in `src/ui/tests/window_dock_tests.rs`)
- `a_near_playlist_window_docks_and_schedules_a_move` (in `src/ui/tests/window_dock_tests.rs`)
- `a_far_playlist_window_keeps_the_reported_point` (in `src/ui/tests/window_dock_tests.rs`)
- `a_shaded_playlist_window_docks_by_its_strip_height` (in `src/ui/tests/window_dock_tests.rs`)
- `a_shaded_main_window_is_a_14px_strip_for_docking` (in `src/ui/tests/window_dock_tests.rs`)
- `a_windowed_visualization_move_docks_to_the_main_window` (in `src/ui/tests/window_dock_tests.rs`)
- `a_playlist_move_before_the_main_window_point_is_known_stays_unsnapped` (in `src/ui/tests/window_dock_tests.rs`)
- `a_visualization_move_before_the_main_window_point_is_known_stays_unsnapped` (in `src/ui/tests/window_dock_tests.rs`)
- `a_fullscreen_visualization_move_is_not_snapped` (in `src/ui/tests/window_dock_tests.rs`)
- `window_moved_stores_the_playlist_and_main_positions_independently` (in `src/ui/tests/window_tests.rs`)
- `main_window_position_resolved_adopts_only_the_current_epoch` (in `src/ui/tests/window_tests.rs`)
- `window_id_resolved_queries_the_main_window_position` (in `src/ui/tests/window_tests.rs`)

## Display well

**Guarantee.** The LCD's display recess and the playlist editor's well paint the base skin's
display surface, not one flat near-black field: `bevel::lcd_well` fills the LCD recess with the
window face color (`theme::window_background()`), and the display's pure-black block is the
visualizer block: a `Length::Fill` inset around `now_playing_visualizer_row` at the top of the
readout stack, filled with `theme::lcd_inset_black()` (pure black). The elapsed readout's former
time block left the stack when the LCD adopted the base skin's readout order — the right-end time
readout draws plain on the well face. The browse list's well
(`style::playlist_scrollable_style`), shared with the playlist editor and the Jump to File match
list, paints `theme::playlist_background()`: the base skin's pure black, or the installed pack's
`pledit.txt` `NormalBG`. The neutral `theme::lcd_background()` groove is untouched and stays behind the
seek bar, the equalizer preamp, and the equalizer response curve. The well's sunken bevel edges
and every readout, bar, and text color are unchanged.

**Enforced by.** `bevel::lcd_well` and `bevel::lcd_inset` over `bevel::well_style` in
`src/ui/bevel.rs`; `views::now_playing` in `src/ui/views/now_playing.rs`;
`style::playlist_scrollable_style` in `src/ui/style.rs`.

**Pinned by.**
- `lcd_well_fills_with_the_face_and_the_inset_with_pure_black` (in `src/ui/bevel.rs`)
- `lcd_well_constructs_with_intrinsic_height` (in `src/ui/bevel.rs`)
- `panel_recess_and_row_highlight_keep_their_base_skin_colors` (in `src/ui/theme/tests.rs`)
- `base_skin_colors_keep_their_documented_literal_values` (in `src/ui/theme/tests.rs`)
- `from_skin_maps_the_pack_colors_and_derives_the_chrome` (in `src/ui/theme/tests.rs`)
- `from_skin_with_only_main_bmp_keeps_the_base_fallbacks` (in `src/ui/theme/tests.rs`)
- `playlist_scrollable_style_sinks_the_well_and_raises_the_scroller` (in `src/ui/style/tests.rs`)

**History.** Reconstructed from "The display well is a flat near-black field; the base skin's
display area is face-colored with black insets" in `BUGS-FIXED.md`. The suite previously pinned
the flat `#0D0D0D` field itself as the recess contract, so confirming the fix meant
reconstructing which app rows are the base skin's display surface, blocks, and playlist well
(carrying a `unclear-invariant` validation gap).

## Skin packs

**Guarantee.** A settings file's `skin=<path>` line names a `.wsz` pack, and the launch installs
that pack's palette before the first view reads a chrome color; with no `skin=` line the documented
base-skin colors are installed unchanged. A readable pack's `main.bmp` dominant color becomes the
window face, its bevels, title-bar fill, button faces and text are derived from that face by the
fractions in `Colors::from_skin`, `numbers.bmp` supplies the LCD/LED glyph color, `volume.bmp` the
shade volume slider's groove fill, and `pledit.txt`'s `Normal`, `Current`, `SelectedBG` and
`NormalBG` the text, playing-row, highlight and playlist-well colors; a 24-row `viscolor.txt` supplies every even row as the analyzer
ramp and the last row as its peak. Missing images and tables keep the base values, and the title
tape always keeps the base ribbon because a classic pack has no reliable source for it. A path
that cannot be read or parsed installs the base palette and prints exactly one stderr report
naming the path, the reason, and the base-skin fallback, so a bad hand-edited line never prevents
the launch from drawing. The report debug-escapes control characters in the saved path and in any
pack entry name it quotes, because both are file text another account can choose (a legacy
settings directory can be left group-writable) and a raw terminal escape sequence would drive the
user's terminal. The pack file is read without trusting its path: the open is nonblocking
on Unix, the metadata comes from the opened handle, and a non-regular file (a planted FIFO or a
device such as `/dev/zero`) or a file larger than 64 MiB is refused as unreadable instead of being
waited on or loaded whole. The launch's read runs before the iced application is built; the Preferences panel's check runs as a task on iced's executor, not inside `update`, because the read
can involve up to 64 MiB and the unzip and BMP decode run over every recognized entry. The launch
and Preferences loads go through `skin::run_load_within`, which runs the load on a named helper
thread and waits at most `skin::LOAD_TIMEOUT` (30 s); a load still running at the deadline is
abandoned (it exits when the filesystem call returns) and reported as unreadable, so a wedged
mount cannot hang the launch or leave the Preferences row on `Checking the skin pack` forever.
The abandoned helpers are capped process-wide: once 16 loads are still outstanding, another load
is refused at once with the cap named instead of starting another helper, and the next slot frees
when a stalled load finally returns. A load helper the OS refuses to start, or one that ends
without a result, reports that failure and frees the slot it took instead of leaking the cap.
The remote `--set-skin` command's canonicalize-and-load runs the same bounded way, in the command
process, so a wedged mount refuses the pack with status 2 instead of holding the command forever. While a submitted non-empty
path is checked the row shows `PREFERENCES_SKIN_PENDING_NOTE`; each submit bumps
`WinampPlayer::preferences_skin_epoch` and its reply carries that count, so a reply a newer submit
superseded changes no saved path or note. A Preferences submit saves the canonical absolute path
its check read and decoded, so a relative path typed in the panel still names the pack at the next
launch from another directory. A Preferences skin path carrying a line break is refused
with `PREFERENCES_SKIN_LINE_BREAK_NOTE` (`Use one line`) before the bounded check starts:
the settings file stores the path on one `skin=` row, so the writer would otherwise flatten the
break and the next launch would read back a different path. The refusal bumps the same epoch, so a
check an earlier submit started cannot overwrite its note. A remote `set-skin` saves the same
canonical absolute path after the command process read and decoded it; a pack that cannot be read or
decoded is refused with status 2 before the socket is resolved, so it changes nothing. Both routes
refuse a canonical path that is not valid UTF-8, because the command line and the `skin=` line
are text: converting it lossily would save a path the next launch cannot reopen. They also refuse
a canonical path carrying a control character for the same reason: the settings file stores one
`skin=` row and the socket line carries one command, so a symlink target that adds a line break
(or another control) would otherwise save a flattened path or split the wire line. A remote
`clear-skin` drops the saved path. Neither touches the Preferences panel, and each bumps
`WinampPlayer::preferences_skin_epoch`, so a check already in flight cannot overwrite the remote
pick or restore a path after a clear. The player-owned path — seeded from the adopted line and replaced by the
Preferences panel's `Skin file:` box — is carried onto every save snapshot, so a save that
changes another setting keeps the `skin=` line instead of dropping it; an unchanged launch writes
nothing. A skin submit trims the box: an empty box clears the line, a readable pack saves its
path, and a path that cannot be read or parsed keeps the previous path with the row's failure
note. The palette is installed before the first view, so an accepted or cleared path shows the
row's restart note and applies at the next launch; the panel stays open either way.

**Enforced by.** `theme::boot_colors` and `theme::install_colors` in `src/ui/theme/boot.rs`, called by
`init_ui` in `src/ui/mod.rs` before the iced application is built; `Colors::from_skin` in
`src/ui/theme/skin.rs`; `Skin::load_file`, `skin::run_load_within`, and
`skin::canonical_pack_path` in `src/skin/mod.rs`; the bounded helper wait
`threads::run_bounded` in `src/threads.rs`, which the skin load and the
output-device open and enumeration share; `WinampPlayer::persist_settings_if_changed` in
`src/ui/player/persist.rs`; `WinampPlayer::{skin_path,
preferences_skin_note, preferences_skin_epoch}`, `handlers::preferences::{preferences_skin_submitted,
preferences_skin_settled}`, and `views::view_preferences_overlay`; `Settings::skin` and the `skin=` codec in
`src/settings/fields.rs` and `src/settings/text/{encode,mod}.rs`.

**Pinned by.**
- `from_skin_maps_the_pack_colors_and_derives_the_chrome` (in `src/ui/theme/tests.rs`)
- `from_skin_with_only_main_bmp_keeps_the_base_fallbacks` (in `src/ui/theme/tests.rs`)
- `scale_multiplies_channels_and_keeps_the_alpha` (in `src/ui/theme/tests.rs`)
- `lighten_clamps_each_channel_at_full_intensity` (in `src/ui/theme/tests.rs`)
- `darken_removes_its_fraction_and_clamps_at_zero` (in `src/ui/theme/tests.rs`)
- `contrast_picks_black_for_a_bright_face_and_white_for_a_dark_one` (in `src/ui/theme/tests.rs`)
- `boot_colors_without_a_path_is_the_base_palette` (in `src/ui/theme/tests.rs`)
- `boot_colors_reports_a_missing_pack_and_keeps_the_base_palette` (in `src/ui/theme/tests.rs`)
- `boot_colors_reports_an_unparseable_pack_and_keeps_the_base_palette` (in `src/ui/theme/tests.rs`)
- `boot_colors_escapes_terminal_controls_in_a_skin_path` (in `src/ui/theme/tests.rs`)
- `boot_colors_maps_a_readable_pack_without_a_report` (in `src/ui/theme/tests.rs`)
- `reads_a_pack_from_the_path_it_is_given` (in `src/skin/tests.rs`)
- `dominant_color_breaks_a_tie_by_the_smallest_rgb_color` (in `src/skin/tests.rs`)
- `dominant_color_except_of_a_one_color_image_is_none` (in `src/skin/tests.rs`)
- `dominant_color_of_an_empty_image_is_none` (in `src/skin/tests.rs`)
- `load_file_names_a_missing_path` (in `src/skin/tests.rs`)
- `load_file_names_a_malformed_pack_path` (in `src/skin/tests.rs`)
- `a_skin_error_escapes_terminal_controls_in_an_entry_name` (in `src/skin/tests.rs`)
- `load_file_refuses_a_pack_file_larger_than_the_cap` (in `src/skin/tests.rs`)
- `a_skin_check_does_not_block_the_update_thread` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_skin_submit_saves_the_canonical_path_not_the_typed_link` (in `src/ui/tests/preferences_skin_tests.rs`)
- `a_superseded_skin_check_cannot_overwrite_a_newer_pick` (in `src/ui/tests/preferences_skin_tests.rs`)
- `canonical_pack_path_resolves_a_readable_pack_to_an_absolute_path` (in `src/skin/tests.rs`)
- `canonical_pack_path_names_a_path_it_cannot_read` (in `src/skin/tests.rs`)
- `canonical_pack_path_refuses_a_canonical_path_that_is_not_utf8` (in `src/skin/tests.rs`)
- `canonical_pack_path_refuses_a_canonical_path_with_a_control_character` (in `src/skin/tests.rs`)
- `canonical_pack_path_reports_a_pack_load_that_does_not_finish` (in `src/skin/tests.rs`)
- `set_skin_with_a_pack_that_cannot_be_read_is_refused_before_the_socket_and_exits_2` (in `tests/set_skin_command_diagnostic.rs`)
- `set_skin_sends_the_canonical_absolute_path_the_command_process_read` (in `tests/set_skin_command_diagnostic.rs`)
- `remote_skin_sets_and_clears_without_touching_the_panel` (in `src/ui/tests/preferences_panel_tests.rs`)
- `load_file_refuses_a_non_regular_pack_file_without_blocking` (in `src/skin/tests.rs`)
- `run_load_within_returns_a_load_that_finishes` (in `src/skin/tests.rs`)
- `run_load_within_reports_a_load_that_does_not_finish` (in `src/skin/tests.rs`)
- `a_load_refuses_another_when_the_cap_is_spent_on_stalls` (in `src/skin/tests.rs`)
- `a_load_that_ends_without_a_result_reports_it_and_frees_its_slot` (in `src/skin/tests.rs`)
- `a_refused_load_spawn_frees_its_slot` (in `src/skin/tests.rs`)
- `boot_colors_reports_a_pack_load_that_does_not_finish` (in `src/ui/theme/tests.rs`)
- `a_skin_check_that_does_not_finish_is_reported_and_keeps_the_previous_pick` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_skin_submit_refuses_a_line_break_without_checking_the_pack` (in `src/ui/tests/preferences_skin_tests.rs`)
- `a_line_break_refusal_supersedes_a_pending_skin_check` (in `src/ui/tests/preferences_skin_tests.rs`)
- `skin_path_round_trips_and_defaults_to_none` (in `src/settings/tests.rs`)
- `last_play_url_round_trips_and_defaults_to_none` (in `src/settings/tests.rs`)
- `a_launch_skin_is_carried_into_the_saved_snapshot` (in `src/ui/tests/settings_tests.rs`)
- `preferences_open_seeds_the_skin_box_from_the_saved_path` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_skin_submit_accepts_a_readable_pack_and_saves_the_path` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_skin_submit_rejects_a_missing_pack_and_keeps_the_previous_path` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_skin_submit_clears_the_saved_path_from_an_empty_box` (in `src/ui/tests/preferences_skin_tests.rs`)
- `preferences_overlay_draws_the_skin_row_and_its_note` (in `src/ui/views/tests/preferences.rs`)

**History.** Added 2026-12-12 by the robustness role: the remote `--set-skin` command
canonicalized and loaded the pack synchronously with no wall bound, so a regular file on a wedged
mount could hold the command forever; that step now runs under `skin::LOAD_TIMEOUT` and reports
an unreadable pack at the deadline.

Updated 2026-12-12 by the robustness role: a wedged mount also left one abandoned load helper per
launch, Preferences check, or remote `--set-skin` attempt; the outstanding helpers are now capped
and further loads are refused instead of spawning without bound.

## Settings persistence

**Guarantee.** The values the user sets that outlive a track — volume, balance, Repeat, Shuffle, Manual playlist advance, the
equalizer's on/off state, AUTO choice, preamp, ten band gains, and selected preset, the LCD time readout's
elapsed/remaining choice, the visualizer's spectrum/scope/off mode, the equalizer and library panels'
shown/hidden choices, the playlist and visualization windows' open states, the playlist window's
  rolled-up state, the LCD strip's always-on-top choice, the window's shade mode, the main and
  playlist windows' last screen positions, the last-played track, the last URL a Play URL call
  succeeded with (the panel's submit refuses a trimmed URL over 4096 bytes before playing it, so
  its own writes stay below the one-MiB cap), the stream bookmarks saved from the Play URL panel (`bookmark=<url>` rows, oldest
  first; a `bookmark=` value carrying a control character is skipped and reported like any other
  unusable value, matching the Play URL panel and remote `bookmark` command that never save one;
  the player saves a fresh bookmark only while the list holds fewer than 256 entries and only when
  the URL is at most 2048 bytes, refusing one past either bound with an inline note, so its own
  additions stay well below the one-MiB cap),
  the current track's whole-second resume position, the saved MusicKit sign-in's user token, and the library's top-level browse list — are
loaded once before the first view is drawn and rewritten after any update that changes their snapshot. The write runs
on one background worker thread, which lets a burst of changes — a slider drag, a window drag, or key
repeat — settle for a short quiet window (`WRITER_COALESCE_QUIET`, 50 ms) before writing the burst's newest
snapshot, bounded by `WRITER_COALESCE_LONGEST` (500 ms) so a continuous stream still writes periodically rather
than holding every change until the gesture ends. A burst therefore costs one whole-file rewrite instead of one
per change, and dropping the writer flushes the pending snapshot at once without waiting out the window
(`a_settling_burst_stays_queued_until_the_window_ends`, `a_lone_save_is_written_without_dropping_the_writer`,
`a_burst_of_saves_collapses_to_the_latest_snapshot`, and
`a_continuous_stream_of_saves_still_writes_periodically` in `src/settings/writer/tests.rs`), so intermediate
snapshots may be skipped and only the newest written. One save skips that wait: the save
carrying a sign-out's token removal calls the writer's bounded `flush`, which writes the pending
snapshot at once and returns only after it reached the store (or after the bound expires, reported
by `writer_flush_timeout_report` and treated as not written), so a process killed before the burst
window ends cannot leave the signed-in token in the file. An update that leaves the snapshot
unchanged writes nothing. Reads and writes go through the state's clamped
setters, so out-of-range values from a file cannot push shared state outside its documented ranges.
The path is `NOSTALGIA_SETTINGS_PATH` when set and non-empty, else an absolute `$XDG_CONFIG_HOME`'s
`nostalgia/settings.ini`, else `$HOME/.config/nostalgia/settings.ini`, else persistence is
disabled; a relative `XDG_CONFIG_HOME` is ignored per the XDG spec. A launch with no resolvable
path prints one stderr line saying settings are not saved and naming the three variables that
would resolve a path and the recovery (`disabled_persistence_report` in
`src/settings/file_store/reports.rs`), so settings that quietly stop surviving relaunches are explained
rather than silent. A launch can also be asked where settings would save, or that the report line
would print, without starting: `--settings-path` prints exactly one stdout line — the resolved path
or the report's own text (`FileStore::settings_location_line`) — and exits. `--print-lists` also
reads the resolved file without starting: `FileStore::environment_path()` plus `FileStore::at(path)`'s
`load()`, and prints each saved playlist's name, one per line.
A missing file, or a malformed line (including a `NaN` number and bytes that are not UTF-8,
which are decoded lossily so they spoil only their own line), is skipped per key without failing
startup: a key an earlier line already set keeps that earlier value, and any other key keeps its
default; each line the parse cannot use — a non-blank line without `=`, an unknown key, or a
value its field cannot take — also prints one stderr line naming the line number, what was
wrong, and the echoed offending text (the key, or the value it could not use)
(`not_a_key_value_line_report`, `unknown_key_report`, and `unusable_value_report` in
`src/settings/text/reports.rs`, printed by `FileStore::load_with`, with an echoed line, key,
and value Debug-escaped before they reach the terminal and each echo cut at 80 characters
plus a truncation marker so a bloated line, key, or value cannot fill the report), capped at the first 20 with one
closing line summing the rest (`line_reports_capped_report`), while a whitespace-only line and an
all-empty `recently_played=` value (a valid empty list) stay silent; an unreadable file
falls back the same way and prints one stderr line naming the path (`read_failure_message` in
`src/settings/file_store/reports.rs`, which stays silent for a missing file; every path the
settings reports name is debug-escaped by `report_path` in `src/report_text.rs`, so a control
character in a configured path cannot reach the terminal raw), and because its values are
unknown the store then refuses every later save for the rest of the run, printing one line per
refusal that names the file and says to repair or remove it and restart, so a file the app could
not read is never replaced by a snapshot built from defaults; a missing file records no failure,
so a first run still creates the file. A path that is not a regular file (a FIFO or device, say)
and a regular file larger than 1 MiB are treated as unreadable too: the non-regular path is
refused using metadata from the opened handle, with a nonblocking open on Unix so a FIFO
cannot wait for a writer even when the path changes during load. The read is capped at 1 MiB
plus one detection byte so an oversized file is not loaded whole. The whole load — the directory
and symlink guards, the stale-temp sweep, and the read — runs on one named helper thread behind a
wall bound (`LOAD_TIMEOUT`, 10 s), so a filesystem call on a wedged mount cannot keep the window
from opening: a load that exceeds the bound, whose helper cannot start, or whose helper ends
without a result prints one stderr line and is treated like an unreadable file — this run uses
defaults and refuses later saves, leaving the file for a later launch. A helper still inside a
stuck call is abandoned and ends when the mount answers; a helper that unwinds never sends a
result, so the load is recorded as failed at once instead of waiting out the bound
(`a_settings_load_that_stalls_is_bounded_and_leaves_the_file_alone` and
`a_load_that_ends_without_a_result_records_a_failed_read_and_leaves_the_file_alone` in
`src/settings/file_store/tests/read_guards.rs`). The save side enforces the
same cap: a snapshot whose encoded text exceeds it is refused before anything is staged, with
one line naming the file, the attempted size and the limit (`oversized_settings_save_report`),
leaving any previous file in place — so a save can never produce a file the next launch would
treat as unreadable, reset to defaults, and refuse to overwrite. A merge can carry more than
either file it read — this process's large saved list beside another player's large bookmark
list, say — so the merged snapshot's encoded text is re-checked against the cap before it is
written and refused the same way when it no longer fits
(`a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone` in
`src/settings/file_store/tests/save_merge.rs`). Because a second player may be
running against the same file, a save merges field by field with the file currently on disk: a
field whose value differs from the store's merge base keeps this process's value, and a
field this process left alone takes the on-disk value, so two players changing different
settings keep each other's changes (`FileStore`'s `merged_for_save` and
`Settings::merged_with`; tests
`a_save_keeps_a_setting_another_store_changed_since_this_store_loaded` and
`a_save_keeps_a_visualization_window_size_another_store_changed_since_this_store_loaded` in
`src/settings/file_store/tests/save_merge.rs`), and the last-played URL merges as one more field
(`a_save_keeps_a_last_play_url_another_store_changed_since_this_store_loaded`). The whole
read-merge-rename runs under an advisory lock on a sibling `<settings file>.lock`
(`SettingsLock` in `src/settings/file_store/lock.rs`, opened and polled through `crate::flock` in
`src/flock.rs`), created
owner-only and never followed through a symlink, so two players saving at the same instant cannot
each compute a merge from the old file and then publish a snapshot that drops the other's change
(`a_save_racing_another_save_keeps_both_values` in `src/settings/file_store/tests/save_merge.rs`). A lock
still held after a bounded wait does not discard this process's save: it proceeds without the lock
and prints `settings_lock_failure_report`, so the setting is still written while a possible
concurrent loss is reported rather than silent. The base starts as the loaded snapshot and advances to the
merged snapshot every successful save writes, so a field changed back to the value the store
loaded — after an intervening save wrote the changed one — is this process's edit again and
keeps its reverted value instead of taking the file's earlier one
(`a_value_changed_back_to_its_loaded_value_after_a_save_is_saved` in
`src/settings/file_store/tests/save_merge.rs`); a write that fails before its rename leaves the base alone,
since the file did not take that snapshot, while a write whose rename published the new file and
then failed the directory sync still advances it, because the new file is already in place
(`the_merge_base_advances_when_a_published_write_fails_its_directory_sync` in
`src/settings/file_store/tests/save_merge.rs`). An unknown key — a newer player's setting, or a typo — does
not skip the merge: every recognized field still parsed, so the newer player's known values merge
instead of reverting to this process's stale copy
(`a_save_keeps_a_known_setting_when_the_file_has_an_unknown_key` in
`src/settings/file_store/tests/save_merge.rs`). A save whose existing file cannot be read for the merge — any error other than
the file being absent — is refused and reported with `settings_merge_read_report`, leaving the
file byte for byte, because writing this process's whole snapshot would silently drop whatever
the other player wrote (`a_save_refuses_to_overwrite_a_file_it_cannot_read_for_the_merge` and
`settings_merge_read_report_names_the_file_cause_and_loss` in
`src/settings/file_store/tests/save_merge.rs`). A save whose existing file holds a recognized line that cannot be
applied — a line without an `=`, a value its field cannot use, or a refused key binding — skips
the merge instead, keeping this process's whole snapshot, because that field could read as a
default and replace a value this process kept
(`a_save_with_a_damaged_known_line_does_not_merge_the_files_other_values` in
`src/settings/file_store/tests/save_merge.rs`). A save whose merge leaves the snapshot unchanged — the
steady state, where the file still holds this process's own last save — writes the text already
rendered for the cap check instead of rendering the same snapshot again, so a snapshot carrying
large saved lists is not encoded twice per save
(`a_save_with_nothing_to_merge_renders_the_snapshot_once` and
`a_save_that_merges_another_store_renders_the_merged_snapshot` in
`src/settings/file_store/tests/save_merge.rs`). A save whose file still holds, byte for byte, the text this
store last published is this process's own last save, so it skips parsing that text back into a
snapshot and merging it field by field; a file another store rewrote no longer matches and takes
the full merge path, keeping both players' changes
(`a_save_whose_file_still_holds_this_stores_write_skips_the_merge` and
`a_save_after_another_store_rewrote_the_file_merges_again` in
`src/settings/file_store/tests/save_merge.rs`). An
unwritable file is logged
rather than crashing the player. Each save stages the whole snapshot in
a sibling temp file of the file it writes — opened exclusively, so an entry already sitting at a
drawn sibling name (a killed save's stale temp, or one planted at the predictable name) is never
truncated or written through, and the save retries with the next sibling name, giving up only
after its bound of draws — flushes it to disk, gives the staged file an owner-only mode
(the target's owner bits kept, every group and world bit dropped, owner read/write set), and
renames it over that target and then syncs its directory, so a failed,
interrupted, or crashed write leaves the previous file intact instead of a truncated one; the
staged file is created with the mode it will end up with, so the staged bytes are never readable
beyond the mode the rename publishes them under; a failed
write or rename removes the temp file, and a load sweeps temp files a killed save left behind once
they are old enough not to belong to an in-flight save (only this settings file's own temp
siblings are swept, and a temp whose modified time is ahead of the clock is kept). A symlinked settings file in a private
settings directory that its owner created stays a link: the
save, the directory sync, and the stale-temp sweep all follow it to the file and directory it points
at, so the link is never replaced; a dangling link or a missing file is used as the path given, and a brand-new file is created
and published owner-only (`0o600` on Unix, whatever the umask): the settings file can carry
the `music_kit_user_token=` sign-in token, so it is readable by its owner alone like the
sign-in bootstrap files (`src/settings/atomic_write.rs`'s `open_staged_file` and
`set_staged_mode`, tests
`a_new_settings_file_is_written_owner_only_whatever_the_umask` and
`saving_over_a_world_readable_file_republishes_it_owner_only`), so an older
target that was group- or world-readable cannot publish a newly saved token to
other accounts. The load applies the same owner-only rule before reading: a
regular settings file carrying any group or world permission bit is tightened
on the already-open handle to owner read/write (`(mode & 0o700) | 0o600`,
`tighten_settings_file_permissions` in `src/settings/file_store/safety.rs`), so
a token restored from a backup or written by another tool cannot stay readable
by other local accounts until some later save happens to replace the file; a
mode that cannot be tightened makes the load refuse the file, so the value is
not used and the save leaves it alone. Ownership is checked as well as the
mode: a regular settings file owned by another account is refused even when
its mode is already owner-only, because a legacy group-writable settings
directory let that account create the file before the directory was tightened
and `0600` leaves nothing for the mode check to drop, so its saved
`music_kit_user_token=` could seed a session for that account; the check reads
the opened handle's owner (`settings_file_owner_is_trusted` in
`src/settings/file_store/safety.rs`; test
`a_settings_file_owned_by_another_account_is_refused` in
`src/settings/file_store/tests/read_guards.rs`). The settings
directory the save has to create (and every component above it the save
creates) is itself made owner-only at creation (`0o700` on Unix, whatever the
umask — `src/settings/file_store/safety.rs`'s `create_owner_only_dir`, tests
`file_store_creates_a_missing_settings_directory_owner_only` and
`file_store_leaves_an_existing_settings_directory_mode_alone` in
`src/settings/file_store/tests.rs`), so a permissive
umask cannot make the directory holding the token-bearing file and its staged
replacements group- or world-accessible. The offline browse cache's write
builds a missing settings tree the same way, because on a first launch the
boot fetch's cache write can land before the first save
(`src/settings/cache/safety.rs`'s `prepare_cache_write` calls the same
`create_owner_only_dir`; test
`a_first_launch_cache_write_creates_the_settings_tree_owner_only` in
`src/settings/cache/tests/location.rs`). The remote-control listener builds its fallback socket
directory the same way: when the socket sits beside the settings file, the listener can start
before the first save, so an umask-default directory it created would leave the later
save's owner-only guard refusing to write (`src/ipc/unix.rs`'s `bind` calls the same
`create_owner_only_dir`; test `a_listener_created_socket_directory_is_owner_only` in
`src/ipc/tests/socket_path.rs`). The listener also applies the save's privacy check to an existing directory and
refuses to bind in one owned by another account or writable by group or other accounts, so
another account cannot replace the socket path that `bind`'s path-based permission change follows
or answer its clients
(`settings_directory_is_private`; tests `a_listener_refuses_a_socket_directory_other_accounts_can_write`
and `a_listener_refuses_a_socket_path_through_a_group_writable_ancestor`
in `src/ipc/tests/socket_path.rs`). It is stricter still about search permission: `bind` creates the socket with
the umask's mode and only then chmods it to `0600`, so a directory group or other accounts can
search would let one of them connect during that window and keep the descriptor after the chmod.
The listener therefore refuses a directory with any group or other execute bit as well
(`socket_directory_is_private`; tests
`a_listener_refuses_a_socket_directory_other_accounts_can_search` in `src/ipc/tests/socket_path.rs`
and `socket_directory_privacy_refuses_each_group_or_other_search_bit` in
`src/settings/file_store/tests/privacy.rs`). A
client applies the same directory rule before it connects
(`trusted_socket_destination` in `src/ipc/unix.rs`), so a `--flag` invocation started with a
different `XDG_RUNTIME_DIR` cannot hand its command to a socket another account bound at the same
path or believe that account's forged `ok`; it also refuses a symlink at the socket path, which
`bind` never creates, and a socket file owned by another account (tests
`a_client_refuses_a_socket_in_a_directory_another_account_can_control`,
`a_client_refuses_a_socket_path_that_is_a_symlink`, and
`a_client_refuses_a_socket_file_owned_by_another_account` in
`src/ipc/tests/connection_io.rs`). An
existing directory's mode is left untouched, but a
save whose parent directory is owned by another account or is writable by group
or other accounts is refused before anything is staged and prints one stderr
line naming the directory, why it stopped, and the `chmod 700` recovery: such a
directory lets another account plant a `settings.ini` symlink that the save
would follow and publish the token through, and the prior `0o600` file mode
cannot stop the redirection. Ownership matters as well as the mode: a directory
owned by another account is writable by that account even with mode `0755`
(`settings_directory_is_private` in `src/settings/file_store/safety.rs` and
`unsafe_settings_dir_report` in `src/settings/file_store/reports.rs`; tests
`file_store_refuses_a_group_writable_settings_directory` in
`src/settings/file_store/tests.rs`,
`settings_directory_is_private_refuses_a_directory_owned_by_another_account` and
`directory_privacy_requires_the_effective_owner_and_no_group_or_other_write` in
`src/settings/file_store/tests/privacy.rs`, and
`unsafe_settings_dir_report_names_the_directory_and_the_recovery` in
`src/settings/file_store/tests/report_text.rs`). The check covers the whole path, not just the final
directory: the textual ancestors must each be owned by this process's effective user or root and
be unwritable by group or other accounts (or sticky, so those accounts cannot replace their
entries), and the canonical target's ancestors must pass the same rule. A private final directory
reached through a group-writable ancestor would otherwise let another account replace a component
with a link to a directory of its choosing, and the final directory's own mode would not reveal
that redirection; a link this account created through a safe tree is still followed
(`path_is_private` in `src/settings/file_store/safety.rs`; tests
`file_store_refuses_a_settings_path_through_a_group_writable_ancestor`,
`an_owner_created_directory_link_in_a_private_tree_is_still_private`, and
`a_sticky_ancestor_component_is_trusted_despite_group_and_other_write` in
`src/settings/file_store/tests/privacy.rs`). The listener's directory guard applies the same path check
before it binds. A bare relative settings name with no
directory component — `NOSTALGIA_SETTINGS_PATH=settings.ini`, say — lives in
the process's current directory, so that directory is checked exactly like an
explicit parent rather than skipped as an empty one: a load or save in a
working directory owned by another account or writable by group or other
accounts is refused (`settings_parent`; tests
`settings_parent_checks_a_bare_file_name_in_the_current_directory` in
`src/settings/file_store/tests/path_resolution.rs` and
`file_store_refuses_a_bare_file_name_in_a_group_writable_current_directory` in
`src/settings/file_store/tests.rs`). A settings symlink whose owner is not this
process's effective user is refused the same way, with a report naming the link
and the removal recovery, so a link another account planted — including the
owner of a foreign settings directory, whose link ownership matches the
directory but not this process — cannot redirect a later save; a link this
account created is still followed (`settings_symlink_is_foreign` in `src/settings/file_store/safety.rs` and
`foreign_settings_symlink_report` in `src/settings/file_store/reports.rs`; tests
`a_settings_symlink_is_foreign_only_when_another_account_owns_it`,
`a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign`, and
`file_store_still_saves_through_a_symlink_its_owner_created` in
`src/settings/file_store/tests/privacy.rs`, and
`foreign_settings_symlink_report_names_the_link_and_the_recovery` in
`src/settings/file_store/tests/report_text.rs`). The follow stays inside the private tree
the directory guard checked: a link this account created is followed one hop
at a time, each relative target resolved against the directory holding the
link that names it, and a target whose containing directory is not private is
refused before anything is staged or read, with the same directory report
naming that target directory, because canonicalizing first would hide a link
planted in a writable target directory behind its safe final target. A foreign link further
along the chain, or a target directory that cannot be inspected, refuses the
save and the load too and reports the OS-level cause, and a chain longer than
the guard's hop cap is refused as invalid input rather than walked forever
(`settings_link_target_directory_if_unsafe` in `src/settings/file_store/safety.rs`;
tests `file_store_refuses_a_settings_link_into_a_group_writable_target_directory`,
`settings_link_target_directory_if_unsafe_resolves_relative_link_targets`, and
`settings_link_target_directory_if_unsafe_refuses_a_chain_past_the_hop_cap`
in `src/settings/file_store/tests/privacy.rs`). The load applies the same two guards
before it sweeps or reads, and checks the directory whether or not the file
exists: a settings file (or one another account creates after a missing-file
check) in a directory owned by another account or writable by group or other
accounts, or behind a symlink another account owns, is not read and the
stale-temp sweep does not run, so a planted file is never applied and a link
cannot redirect a deletion into a directory of its owner's choosing; the launch
uses defaults with one stderr line (`unsafe_settings_load_report` and
`foreign_settings_load_report`), records the failed load so later saves keep
refusing, and needs the same fix plus a restart (tests
`file_store_refuses_to_load_a_settings_file_in_a_group_writable_directory` and
`a_missing_settings_file_in_a_group_writable_directory_is_not_read` in
`src/settings/file_store/tests.rs`). The last-played track is a plain `apply_to` field,
not one of the UI-owned values: the id is held in `AppState` (`current_track`), `from_state`
carries it straight from the snapshot, and the boot `apply_to` restores the track stopped with a
blank elapsed readout, the state Stop leaves; a track change or stop rewrites the line on the
next message's save. The current track's resume position rides beside it as another
`AppState`-held value: `persist_settings_if_changed` records the poll's reported position for the
current track id under the same state lock the snapshot is built from — a position under one
second records nothing (the opening of a fresh play carries nothing worth resuming), at or past
one second it replaces the map's contents with that one entry (so the file carries the current
track's line alone, an id the play moved away from falling out at the next recorded position like
a stale saved-playlist id), and an unchanged whole second saves nothing. The natural preview end
(`handlers::playback::preview::playback_finished`) is the only path that discards the entry: every
reply that passes its checks removes the ended song's id, clears the readout's live position
before the same message's persist can re-record the last polled seconds, and invalidates the
ended preview's other in-flight poll replies, so a position reply from the same batched poll
cannot restore the live position and let the next persist re-add the line. A replay (a Repeat
wrap, a replay after the Stop path, the relaunch's Play) therefore starts from the beginning; a
dropped reply (stale epoch, transition in flight, paused or stopped) removes nothing. A play whose id
carries saved seconds seeks the fresh preview there exactly once through the existing
`AudioOutput::seek_to` seam after the backend accepts the preview (`play_track` in
`src/apple_music/playback/play.rs`); a failed seek is reported on stderr, naming the track, the
saved seconds, and the backend's cause, and is dropped rather than failing the committed play, so
its preview still sounds from the beginning. A play whose id carries no saved seconds — or whose
selection has no preview — seeks nothing. The writer flattens a `\r`/`\n` in the saved id to spaces, keeping the
line-based file whole, like the `recently_played=` ids above. A `resume-<id>=` line's codec: the
seconds value is a non-negative whole number, a non-number (or empty) value and an id-less key
are unusable lines reported like every other, a repeated id loads as the later row, and a file
without the line boots with no resume position. Each user note rides beside it as another
`AppState`-held value (`notes`): the File info panel's `Edit note` box dispatches
`Message::SaveNote { id, text }`, whose handler (`handlers::file_info::save_note`) stores the
trimmed text for that song's id under the shared state lock — an empty or blank text removes
the entry — and the persist after the message saves the map as `note-<song-id>=<one line>` rows,
one per noted song, in id order (a note equal to the saved one writes nothing, like every
unchanged message). The box's submit refuses a `\r`/`\n` in the trimmed text before dispatching
(keeping the box open with `views::file_info::NOTE_EDIT_LINE_BREAK_NOTE`) and a trimmed text over
`settings::MAX_NOTE_BYTES` bytes (keeping it open with `views::file_info::NOTE_EDIT_TOO_LONG_NOTE`),
so it sends only the one line the file can carry and no note that could push the file over the
loader's read cap and make every later save refuse; the writer's flattening below stays as the
guard for a note no panel authored. Unlike the resume position, the map keeps every entry when the play moves.
A `note-<id>=` line's codec: the value is the note text kept verbatim (the writer flattens a
line break to spaces, like the id rows), an empty value and an id-less key are unusable lines
reported like every other, a repeated id loads as the later row, and a file without the rows
boots with no notes. The restored id is resolved into a `known_tracks` entry at launch
(`Message::ResolveCurrentTrack` →
`handlers::playback::resolve::resolve_current_track` and
`handlers::playback::resolve::current_track_resolved`; `AppleMusicService::resolve_song` answers
a sample-library id immediately and an Apple Music id once a session is stored, through
`rest::RestLibrary::get_library_song`; a failed fetch, an unknown id, or a track resolved
another way leaves the state untouched and keeps the id-fallback label), and the entry records
no playlist `number` and resets the marquee like `track_selected`'s does. The resolution is
bound to the session it was issued under: it goes through
`loading::session_query_into`, so a lookup started under account A that lands after a re-sign-in
stored B maps to `Message::Ignored` instead of `Message::CurrentTrackResolved`. A successful
`sign_in_again_finished` also clears `known_tracks` before `session_ready` re-resolves the
current id against B, so the Now Playing bar and window title cannot keep naming A's track;
when B's library does not hold the id, the usual raw-id fallback stands. Pinned by
`a_finished_re_sign_in_drops_the_previous_accounts_known_track` and
`a_current_track_resolve_from_before_a_re_sign_in_is_dropped`
(`src/ui/tests/sign_in_tests.rs`). A missing or empty `current_track` line — or a stale id no longer in the
library, which degrades through the existing id-fallback label — leaves no track. The restored
track is playable from no row: when the transport holds no preview and remembers no URL (a fresh
launch), Play and the media-key play/pause resolve the saved id through the service seam
(`get_song_by_id`) and replay it through the row-press machinery (`begin_play`), so it comes back
playing from its saved resume position when the file carries one and from its beginning otherwise,
with its title recorded; a reply a newer selection superseded — its
issued play generation is no longer current, so a selection made while the resolve was in flight
wins — or a stale id the library does not know, logged — is dropped, leaving the transport stopped.
The
section's tests pin only the snapshot round-trip; the replay at launch is pinned by
`play_replays_the_track_restored_at_boot`,
`play_pause_toggles_start_of_a_replay_from_stopped`,
`a_replay_reply_a_newer_selection_superseded_is_dropped`, and
`a_replay_of_a_stale_unresolvable_id_leaves_the_transport_stopped`, and
`a_failed_signed_in_replay_lookup_leaves_the_transport_stopped` (a signed-in
lookup that errors rather than answering "no such id")
(`src/ui/tests/replay_tests.rs`),
with the seam itself pinned by `get_song_by_id_finds_a_sample_song_by_its_exact_id`,
`get_song_by_id_answers_none_for_an_id_outside_the_library`,
`get_song_by_id_rejects_a_blank_id` (`src/apple_music/tests/browse_sample.rs`), and
`get_song_by_id_uses_the_rest_library_when_signed_in` (which pins the one
id-scoped `GET /v1/me/library/songs/<id>` call, so the lookup never follows the
whole-library songs pages) and `get_song_by_id_fails_when_the_signed_in_lookup_fails`
(`src/apple_music/tests/song_resolution.rs`), and the marquee reset that resolved
entry applies — offset back to zero, a title drag in progress dropped, and
neither touched by a resolution the handler drops — by
`current_track_resolved_resets_the_marquee_and_drops_a_title_drag`
(`src/ui/tests/file_info_tests.rs`). The transport half of that
"holds no preview and remembers no URL" test itself — the service predicate the
Play arm reads beside `has_loaded_preview` — is pinned by
`has_remembered_preview_stays_true_across_a_stop`,
`has_remembered_preview_answers_true_while_a_transition_holds_the_lock`,
`a_rejected_preview_load_forgets_the_remembered_url`, and
`a_selection_without_a_preview_forgets_the_remembered_url`
(`src/apple_music/tests/transport.rs`): a Stop keeps the URL, a preview the
backend refused leaves none, and a preview-less selection overwrites the
remembered URL with none.
The readout mode, the visualizer's spectrum/scope/off mode, the title's autoscroll choice, the two panel choices, the playlist window's open state, the always-on-top choice, and the shade mode are persisted
values not held in `AppState`: they live on `WinampPlayer::time_display`,
`WinampPlayer::visualizer_visible` and `WinampPlayer::visualizer_scope` (the two flags
`WinampPlayer::visualizer_mode` reads as one mode), `WinampPlayer::marquee_autoscroll`,
`WinampPlayer::eq_panel_visible`,
`WinampPlayer::library_panel_visible`, `WinampPlayer::playlist_window_visible`,
`WinampPlayer::always_on_top`, and
`WinampPlayer::shaded`, `main` passes the loaded snapshot through to
`WinampPlayer::adopt_saved_settings` (which restores them all before the first view), and
`persist_settings_if_changed` copies them into the snapshot before comparing and saving. A
malformed duplicate of a key an earlier line already set keeps that earlier value (the line is
skipped and reported); otherwise a missing
or malformed `time_display` line falls back to elapsed, a missing or malformed `always_on_top` line
falls back to unpinned, a missing or malformed `shade` line falls back to unshaded, and a missing
or malformed `visualizer_mode` line falls back to the spectrum (an unknown word is rejected, and a
file written before the three-state mode still parses its legacy `visualizer_visible=true|false`
line as spectrum or hidden), a missing or malformed `autoscroll`, `eq_panel_visible`,
`library_panel_visible`, or `playlist_window_visible` line falls back to shown, autoscrolling, or
closed respectively. The main window's screen position (`WinampPlayer::window_position`), the
playlist editor window's (`WinampPlayer::playlist_window_position`), and the visualization
window's (`WinampPlayer::visualization_window_position`) are UI-owned values restored
by `adopt_saved_settings`: `Message::WindowMoved`, fed by `window_event_message` from iced's
`Moved` window event, stores the main position when the moved window is the main window's id, the
playlist position when it is the playlist window's id, and the visualization position when it is
the visualization window's id and that window is not fullscreen (a fullscreen placement report is
not a windowed move), unless iced reports that window minimized (a parked minimized window is not
a placement the user chose), so a move of any window leaves the other two saved points alone.
The update loop saves them as `window_position=<x>,<y>`, `playlist_window_position=<x>,<y>`, and
`visualization_window_position=<x>,<y>`, each line written only once that window's position is
known. A missing line, or one that is not two finite numbers (`abc`, `10`, `NaN,5`, `inf,5`),
leaves that position unset and the window opens where the window system puts it; a set value is
passed through `launch_position` for the main window, `playlist_launch_position` for the playlist
window, or `visualization_launch_position` for the visualization window as
`Position::SpecificWith`, whose callbacks (`clamped_saved_position` for the main window,
`clamped_playlist_position` for the playlist window, and `clamped_visualization_position` for the
visualization window) clamp the point inside the monitor the window opens on at open time via
`clamp_into_monitor` (each axis independently: beyond an edge snaps to monitor extent
minus window extent, below zero snaps to zero, a monitor smaller than the window pins the axis at
zero; the monitor's own origin is not queried). At boot `init_ui` batches
`handlers::window::restore_playlist_window` and
`handlers::window::restore_visualization_window` with the other boot tasks; when the restored
`playlist_window_visible` flag holds the first opens the playlist window at
`playlist_launch_position(playlist_window_position)`, and otherwise leaves it closed, and when the
restored `visualization_window_visible` flag holds the second opens the visualization window at
`visualization_launch_position(visualization_window_position)`, and otherwise leaves it closed.
Wayland reports no moves, so none of these position lines is written there. The classic `A` key and Winamp's Ctrl+A reach
`Message::ToggleAlwaysOnTop` through `shortcuts::message_for`, so they flip the flag and schedule
the same `set_always_on_top_levels` batch as the on-screen A controls: one `iced::window::set_level`
for the main window while its id is resolved, for the playlist editor while
`playlist_window_visible` holds and its id is stored (an id only waiting for its close confirmation
is skipped), and for the visualization window while its id is stored. `window_opened` and
`visualization_window_opened` apply the saved level when their matching open confirms while
`always_on_top` holds, so a playlist editor or visualization window opened later is pinned as it
opens; a stale confirmation is left alone. The saved always-on-top level still
waits for the main window's id: `window_id_resolved` stores the id, then
schedules `iced::window::set_level` when the restored flag holds. A restored shade mode waits for
the same id: no pre-shade size was captured at boot, so `window_id_resolved` also schedules
`iced::window::size`, and the resulting measurement stores the launch size before rolling the
window up (see `## Window shade`). The library's top-level browse list is another UI-owned value: `WinampPlayer::library_view` maps
the current view to a `settings::library_view::LibraryView` (an active search counts as Artists, a
Songs view as the list it was opened from), `persist_settings_if_changed` saves it as
`library_view=<key>`, and an unknown or missing line leaves Artists. At launch `init_ui` batches
`handlers::browse::lists::restore_view` with the boot task to open that list; when the startup sign-in
stores a session, `Message::SessionReady` (`handlers::browse::lists::session_ready`) refetches the artists
list and any flat list showing (Genres included, saved as `genres`, as is a genre's Songs; Years likewise, saved as `years`, as is a year's Songs; Composers likewise, saved as `composers`, as is a composer's Songs), unless a search is active. The saved MusicKit sign-in's user token is another UI-owned value: it is not stored on the player at all — `persist_settings_if_changed` reads it from the shared `AppleMusicService`'s session (`session_user_token`) on every snapshot — falling back, while no session is stored, to the value the launch adopted from the settings file — so a browser sign-in's first persist after it lands records the session's token (replacing an adopted stale one) with no dedicated save call, a no-session run with no adopted token stores none (no `music_kit_user_token` line at all, unlike `current_track`'s always-line), a no-session run whose launch adopted a saved token keeps that token in every write (a persist before the sign-in lands, or after it fails or is skipped, cannot erase the saved line) unless the Preferences panel's `Sign out` latched `WinampPlayer::signed_out`, which makes the snapshot carry no token at all, and a seeded launch's snapshot equals the saved one and rewrites nothing. The codec stores the value verbatim — a blank value or a missing line parses to no token, and the shape check (a non-empty, three-segment base64url JWT) happens at boot, not in the codec: a non-blank valid saved token plus the developer token seeds the session through `init_service`'s reseed arm (`seed_session` → `store_session`, the same insert site the browser flow uses), an invalid or blank one falls through to the browser flow with the saved line left alone, and the browser path's first save records the new token. The token is a bearer value stored in plaintext next to volume and the last-played id in the user's own XDG config file (the settled design; a keyring dependency was deliberately not added), and no log line, error message, or settings-file echo carries it — the developer token is never saved at all. Printing a `Settings` snapshot cannot leak it either: the field holds a `Secret` (`src/settings/secret.rs`) whose `Debug` renders `Some("<redacted>")`, the same stance `MusicKitSession`'s hand-written `Debug` takes for the live session, so an `assert_eq!` failure or panic payload over a snapshot names the field without its value while equality and the `music_kit_user_token=` line still see the real token. The `FileStore` that keeps the exact text of its last published save — the same token-bearing file text — has a hand-written `Debug` for the same reason: it names the path and whether a baseline snapshot and last write are held, but never renders either copy, so a debug print or panic payload of the store cannot carry the token. The track-name format is another UI-owned value: `WinampPlayer::title_format` holds the `title_format=` line's value the launch adopted (`adopt_saved_settings`) and `persist_settings_if_changed` writes back, and an absent line keeps the built-in `<number><artist> - <title>` naming the window title and the LCD marquee have always shown. The tokens (`%a` artist, `%t` title, `%n` playlist-number prefix, `%l` formatted length, `%b` album, `%y` release year, `%g` genre, `%c` composer, `%d` disc number, `%r` content rating as `Explicit` or `Clean`, `%%` a literal percent) render through `presentation::format_track_text` in `src/ui/player/presentation.rs`, which both the window title and the bar's label path feed, so the two cannot drift; an unknown token and a trailing lone `%` render verbatim, and with a format set the bar's artist and number resolvers hand the view empty strings so the formatted label carries the whole naming. A missing album, genre, or composer renders as the empty string and a missing year, disc number, or rating renders as nothing rather than `None` or `0`. The codec stores the value verbatim (`non_empty`, so an empty line clears it), like every other string the file carries, but refuses a value carrying a control character (`carries_control`), leaving the previous format in place. The Preferences box refuses a trimmed format carrying a line break, keeping the panel open with `Use one line`, rather than letting the writer flatten it to a space, refuses any other control character with `Use plain text`, and refuses a trimmed format over `settings::MAX_TITLE_FORMAT_BYTES` (4096) bytes with `Format is too long`: the file store refuses a save that would carry the file over the loader's one-MiB read cap, so an unbounded format could make every later save refuse. A remote `set-title-format` carrying a control character changes nothing, and the format text the wire can carry is below the box's cap (see `## Command line`), so the remote route needs no refusal of its own. The format the box or a command accepts is therefore one the next launch reads back. The keyboard overrides are likewise UI-owned: `WinampPlayer::keymap` holds the `key-<action>=<keysym>` lines the launch adopted (`adopt_saved_settings`) and `persist_settings_if_changed` writes back, so a launch with no such lines keeps the classic table and writes none, and each saved override is re-emitted in canonical keysym form (an empty value stays the unbound action). The main window's size is not persisted. Playback position beyond the current track's whole-second
resume line above, any browse level below the top-level list, and the search box are
deliberately not persisted.

**Enforced by.** `src/main.rs` resolves the path with
`settings::file_store::FileStore::from_environment`, loads it once with `FileStore::load`, applies
the result with `settings::Settings::apply_to`, and
passes the store and the loaded snapshot (or a `Settings::from_state` snapshot when the file is
absent) to `ui::init_ui`. The loaded
file's text is parsed by `Settings::from_text_with_reports`, which ignores unknown keys and
malformed values per key and reports each line it cannot use, and `apply_to` writes through
`AppState::set_volume`, `set_balance`, `set_eq_preamp`, and
`set_eq_band` before restoring a preset through `apply_eq_preset`. `ui::init_ui` attaches the
store to `WinampPlayer` and restores the snapshot through
`WinampPlayer::adopt_saved_settings`, which restores `time_display`, the visualizer mode
(`visualizer_visible` and `visualizer_scope`), `marquee_autoscroll`, `eq_panel_visible`,
`library_panel_visible`, `playlist_window_visible`, `always_on_top`, `shaded`,
`window_position`, `playlist_window_position`, `playlist_window_size`,
`visualization_window_position`, `visualization_window_size`, and `title_format` and records
the snapshot; `update` calls
`WinampPlayer::persist_settings_if_changed` after every message that can
change the snapshot (the backend position and spectrum polls and the marquee's
own ticks skip it, since their handlers change no persisted value), and that
method copies
the player-owned values onto the snapshot `Settings::from_state` builds, then compares that
snapshot against the last one before calling `settings::seam::SettingsWriter::save`. It also copies
`WinampPlayer::visualization_window.is_some()` and
`WinampPlayer::visualization_window_position` onto the snapshot as
`visualization_window_visible` and `visualization_window_position`, and
`WinampPlayer::visualization_window_size` as `visualization_window_size` when it differs from
480×270, and `init_ui`'s boot closure
restores the loaded values through `handlers::window::restore_visualization_window` before the
first update. The autoscroll choice pinning lives
in `saved_autoscroll_choice_is_restored_on_boot` (`src/ui/tests/toggle_persist_tests.rs`) and
`toggle_autoscroll_reaches_the_saved_snapshot` (`src/ui/tests/toggle_persist_tests.rs`) and
`autoscroll_round_trips_and_ignores_malformed_values` (`src/settings/tests/display_and_window_fields.rs`). Production wraps the store
in `settings::writer::BackgroundWriter`, so that `save` stores the snapshot in a one-slot mailbox
and wakes its worker instead of writing on the update thread; the worker writes the newest queued
snapshot with the wrapped store's blocking `save`, and dropping the writer closes the mailbox
and waits up to `WRITER_CLOSE_WAIT` (5s) for the worker to write any pending snapshot and exit.
A worker still saving past that bound — a save wedged in an fsync on a hung mount, or waiting on
the settings lock — is reported once (`writer_close_timeout_report` in `src/settings/writer.rs`)
and left running while shutdown proceeds, so a wedged save cannot keep the process alive after
the user asked it to quit; the file's previous contents remain intact because the write is atomic,
but the newest snapshot may not reach it, and the report says so. A refused spawn is reported
once when the writer is built (`writer_spawn_failure_report` in `src/settings/writer.rs`), and
that refusal is the case where the snapshot is written on the calling thread instead. A save
that panics is contained to that snapshot (`writer_save_panic_report`, same file) and the worker
continues with the snapshots queued behind it, so a panicking save cannot turn every later change
into a synchronous write on the update thread; the snapshot whose save panicked may be lost, the
report says so, and the drop writes what a worker that died outside a contained save left
queued instead of losing it. Boot's `WindowIdResolved` is
handled by
`handlers::window::window_id_resolved`, which applies the restored level through
`window_level` once the id exists and, when the restored shade mode is still waiting for its
launch size, batches in the `iced::window::size` query.
`settings::file_store::FileStore`'s `SettingsWriter` impl renders the snapshot once
(`Settings::to_text`), refuses it through `oversized_settings_save_report` when it exceeds
`MAX_SETTINGS_BYTES`, creates the parent directory, serializes its read-merge-write through
`SettingsLock::acquire`;
`Settings::to_text` renders the note and saved-list blocks once per shared `Arc` value (a
thread-local segment cache stores only the rendered text and a `Weak` key), so the per-second
resume-position saves do not rescan every note and saved id, while replacing either shared value
re-renders that block,
stages the text with `write_atomically`, and on a failed create
or write logs a line naming the path, the OS
error, what the user loses (settings return to their defaults, or the changes since the last saved
file are lost) and how to recover (make that path writable, or point `NOSTALGIA_SETTINGS_PATH`
at a writable file path). `FileStore::load` reads through
`read_settings_file`, which opens nonblocking on Unix and checks the opened handle's metadata
(refusing one that is not a regular file), then the shared `regular_file::read_bounded` caps
the read at `MAX_SETTINGS_BYTES` plus one detection byte. The store records a failed
read in a flag shared across the store's clones (an `Arc<AtomicBool>`, so the `BackgroundWriter`'s
clone sees it), and `save` checks it before creating a directory or a temp file and refuses with
`unreadable_settings_save_report`.
With no store attached the method returns before taking the state lock, so tests keep the default
no-op behavior. `shortcuts::message_for` maps `A` and Ctrl+A to `Message::ToggleAlwaysOnTop`, the
arm those controls press.

**Pinned by.**
- `settings_neutral_poll_and_drag_messages_skip_the_save_point` (in `src/ui/tests/save_point_tests.rs`)
- `a_finished_reply_still_runs_the_save_point` (in `src/ui/tests/save_point_tests.rs`)
- `a_marquee_tick_during_a_fade_still_runs_the_save_point` (in `src/ui/tests/save_point_tests.rs`)
- `resume_position_lines_round_trip_and_skip_the_malformed_values` (in `src/settings/tests/resume_and_notes.rs`)
- `bookmarks_round_trip_in_saved_order` (in `src/settings/tests/bookmarks.rs`)
- `a_bookmark_line_with_a_control_character_is_skipped_and_reported` (in `src/settings/tests/bookmarks.rs`)
- `merged_with_keeps_the_bookmarks_this_process_added_and_takes_anothers` (in `src/settings/tests/bookmarks.rs`)
- `bookmarking_the_box_url_stores_it_and_shows_the_note` (in `src/ui/tests/bookmark_tests.rs`)
- `a_url_over_the_byte_bound_or_a_full_list_is_refused` (in `src/ui/tests/bookmark_tests.rs`)
- `adding_past_the_bookmark_count_bound_is_refused` (in `src/ui/tests/bookmark_tests.rs`)
- `a_blank_bookmark_box_asks_for_a_url` (in `src/ui/tests/bookmark_tests.rs`)
- `a_refused_bookmark_uses_the_play_seams_wording` (in `src/ui/tests/bookmark_tests.rs`)
- `a_duplicate_bookmark_is_refused_without_a_second_entry` (in `src/ui/tests/bookmark_tests.rs`)
- `a_saved_bookmark_seeds_the_player_and_the_next_snapshot` (in `src/ui/tests/bookmark_tests.rs`)
- `bookmarking_is_a_no_op_while_the_panel_is_closed` (in `src/ui/tests/bookmark_tests.rs`)
- `note_lines_round_trip_and_skip_the_malformed_values` (in `src/settings/tests/resume_and_notes.rs`)
- `a_later_note_line_replaces_an_earlier_one_for_the_same_id` (in `src/settings/tests/resume_and_notes.rs`)
- `note_edit_submit_refuses_a_line_break_and_saves_nothing` (in `src/ui/tests/note_editing_tests.rs`)
- `note_edit_submit_refuses_a_note_past_the_cap_and_saves_nothing` (in `src/ui/tests/note_editing_tests.rs`)
- `the_note_cap_measures_the_trimmed_text` (in `src/ui/tests/note_editing_tests.rs`)
- `a_later_resume_line_replaces_an_earlier_one_for_the_same_id` (in `src/settings/tests/resume_and_notes.rs`)
- `a_saved_resume_position_seeks_the_fresh_preview_once` (in `src/apple_music/tests/play_track.rs`)
- `a_refused_resume_seek_is_reported_without_failing_the_play` (in `src/apple_music/tests/play_track.rs`)
- `resume_seek_failure_report_names_the_track_the_position_and_the_cause` (in `src/apple_music/tests/play_track.rs`)
- `a_saved_position_for_another_song_seeks_nothing` (in `src/apple_music/tests/play_track.rs`)
- `a_selection_without_a_preview_never_seeks` (in `src/apple_music/tests/play_track.rs`)
- `a_save_racing_another_save_keeps_both_values` (in `src/settings/file_store/tests/save_merge.rs`)
- `the_playing_position_reaches_the_saved_snapshot` (in `src/ui/tests/resume_position_tests.rs`)
- `a_position_under_one_second_records_no_resume_line` (in `src/ui/tests/resume_position_tests.rs`)
- `a_new_current_track_replaces_the_saved_resume_position` (in `src/ui/tests/resume_position_tests.rs`)
- `a_saved_resume_position_survives_the_persist_round_trip` (in `src/ui/tests/resume_position_tests.rs`)
- `preview_end_clears_the_ended_song_saved_resume_position` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_that_stops_clears_the_saved_resume_position_too` (in `src/ui/tests/preview_end_tests.rs`)
- `a_position_reply_from_the_ended_polls_tick_cannot_restore_the_resume_line` (in `src/ui/tests/preview_end_tests.rs`)
- `library_view_round_trips_and_ignores_unknown_words` (in `src/settings/tests.rs`)
- `keys_round_trip_for_every_variant` (in `src/settings/library_view.rs`)
- `unknown_keys_are_none` (in `src/settings/library_view.rs`)
- `library_view_reaches_the_saved_snapshot` (in `src/ui/tests/library_view_tests.rs`)
- `restore_view_opens_the_saved_list` (in `src/ui/tests/library_view_tests.rs`)
- `session_ready_refetches_only_the_flat_list_showing` (in `src/ui/tests/library_view_tests.rs`)
- `to_text_round_trips_every_field` (in `src/settings/tests.rs`)
- `repeated_renders_reuse_the_saved_list_and_note_segments` (in `src/settings/tests.rs`)
- `music_kit_user_token_round_trips_and_defaults_to_none` (in `src/settings/tests.rs`)
- `window_position_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `playlist_window_state_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `window_moved_reaches_the_saved_snapshot` (in `src/ui/tests/window_tests.rs`)
- `a_minimized_window_move_is_not_saved` (in `src/ui/tests/window_tests.rs`)
- `a_resolved_window_id_checks_for_minimized_before_recording_a_move` (in `src/ui/tests/window_tests.rs`)
- `window_moved_stores_the_playlist_and_main_positions_independently` (in `src/ui/tests/window_tests.rs`)
- `saved_playlist_window_state_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `playlist_window_restore_opens_only_when_the_saved_flag_holds` (in `src/ui/tests/playlist_window_tests.rs`)
- `saved_window_position_is_restored_on_boot` (in `src/ui/tests/window_tests.rs`)
- `window_event_message_maps_move_and_resize_events` (in `src/ui/tests/ctrl_click_tests.rs`)
- `launch_position_clamps_the_saved_point_or_uses_the_default` (in `src/ui/tests/launch_position_tests.rs`)
- `clamp_into_monitor_passes_an_in_bounds_point_through` (in `src/ui/tests/launch_position_tests.rs`)
- `clamp_into_monitor_snaps_points_beyond_each_edge_independently` (in `src/ui/tests/launch_position_tests.rs`)
- `clamp_into_monitor_snaps_a_negative_coordinate_to_zero` (in `src/ui/tests/launch_position_tests.rs`)
- `clamp_into_monitor_pins_a_monitor_smaller_than_the_window_at_zero` (in `src/ui/tests/launch_position_tests.rs`)
- `time_display_round_trips_both_words_and_ignores_unknown_values` (in `src/settings/tests/display_and_window_fields.rs`)
- `visualizer_mode_round_trips_and_reads_the_legacy_boolean` (in `src/settings/tests/display_and_window_fields.rs`)
- `panel_visibility_round_trips_and_ignores_malformed_values` (in `src/settings/tests/display_and_window_fields.rs`)
- `visualization_window_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `visualization_window_position_round_trips_and_ignores_malformed_values` (in `src/settings/tests/window_state.rs`)
- `opening_and_closing_the_visualization_window_reaches_the_saved_snapshot` (in `src/ui/tests/visualization_window_tests.rs`)
- `the_saved_visualization_state_ignores_the_playlist_window` (in `src/ui/tests/visualization_window_tests.rs`)
- `restore_visualization_window_opens_only_when_saved_visible` (in `src/ui/tests/visualization_window_tests.rs`)
- `saved_visualization_window_position_is_adopted_at_boot` (in `src/ui/tests/window_tests.rs`)
- `window_moved_stores_the_visualization_position_independently` (in `src/ui/tests/window_tests.rs`)
- `always_on_top_round_trips_and_ignores_malformed_values` (in `src/settings/tests/display_and_window_fields.rs`)
- `shade_round_trips_and_ignores_malformed_values` (in `src/settings/tests/tolerant_parsing.rs`)
- `from_text_ignores_malformed_and_unknown_lines` (in `src/settings/tests/tolerant_parsing.rs`)
- `from_text_ignores_nan_numbers` (in `src/settings/tests/tolerant_parsing.rs`)
- `from_text_reports_each_unusable_line_and_still_loads_the_others` (in `src/settings/tests/parse_reports.rs`)
- `a_malformed_duplicate_keeps_the_earlier_value_and_reports_the_skip` (in `src/settings/tests/parse_reports.rs`)
- `from_text_caps_the_line_reports_and_sums_the_rest` (in `src/settings/tests/parse_reports.rs`)
- `from_text_reports_exactly_the_cap_whole_and_summarizes_the_first_hidden_line` (in `src/settings/tests/parse_reports.rs`)
- `from_text_echoes_a_line_of_exactly_the_report_limit_whole` (in `src/settings/tests/parse_reports.rs`)
- `from_text_truncates_a_line_past_the_report_limit_and_marks_it` (in `src/settings/tests/parse_reports.rs`)
- `from_text_escapes_terminal_control_characters_in_reports` (in `src/settings/tests/parse_reports.rs`)
- `from_text_echoes_and_bounds_the_unusable_value` (in `src/settings/tests/parse_reports.rs`)
- `from_text_reports_nothing_for_the_text_the_player_wrote` (in `src/settings/tests/parse_reports.rs`)
- `from_text_keeps_an_all_empty_recently_played_value_silent` (in `src/settings/tests/parse_reports.rs`)
- `from_text_matches_the_reports_form` (in `src/settings/tests/parse_reports.rs`)
- `apply_to_clamps_out_of_range_values_through_the_state_setters` (in `src/settings/tests.rs`)
- `apply_to_restores_a_saved_preset` (in `src/settings/tests.rs`)
- `eq_auto_round_trips_and_ignores_malformed_values` (in `src/settings/tests/tolerant_parsing.rs`)
- `manual_advance_round_trips_and_ignores_malformed_values` (in `src/settings/tests/tolerant_parsing.rs`)
- `a_printed_settings_snapshot_omits_the_saved_user_token` (in `src/settings/tests.rs`)
- `printing_a_file_store_never_carries_the_saved_user_token` (in `src/settings/file_store/tests.rs`)
- `a_stored_secret_never_prints_its_value` (in `src/settings/secret.rs`)
- `an_absent_secret_prints_as_none_and_stays_comparable` (in `src/settings/secret.rs`)
- `settings_path_resolves_override_then_xdg_then_home_then_none` (in `src/settings/file_store/tests/path_resolution.rs`)
- `settings_path_ignores_a_relative_xdg_config_home` (in `src/settings/file_store/tests/path_resolution.rs`)
- `settings_location_line_renders_the_path_or_the_no_path_report` (in `src/settings/file_store/tests/path_resolution.rs`)
- `file_store_save_then_load_returns_the_same_settings` (in `src/settings/file_store/tests.rs`)
- `file_store_tightens_a_group_or_world_readable_settings_file_on_load` (in `src/settings/file_store/tests.rs`)
- `a_save_keeps_a_setting_another_store_changed_since_this_store_loaded` (in `src/settings/file_store/tests/save_merge.rs`)
- `a_save_keeps_a_known_setting_when_the_file_has_an_unknown_key` (in `src/settings/file_store/tests/save_merge.rs`)
- `a_save_with_a_damaged_known_line_does_not_merge_the_files_other_values` (in `src/settings/file_store/tests/save_merge.rs`)
- `a_save_refuses_to_overwrite_a_file_it_cannot_read_for_the_merge` (in `src/settings/file_store/tests/save_merge.rs`)
- `settings_merge_read_report_names_the_file_cause_and_loss` (in `src/settings/file_store/tests/save_merge.rs`)
- `file_store_saves_and_loads_a_bare_file_name_in_the_current_directory` (in `src/settings/file_store/tests.rs`)
- `file_store_keeps_the_previous_file_when_the_replacement_cannot_be_staged` (in `src/settings/file_store/tests.rs`)
- `file_store_refuses_a_group_writable_settings_directory` (in `src/settings/file_store/tests.rs`)
- `file_store_refuses_a_settings_path_through_a_group_writable_ancestor` (in `src/settings/file_store/tests/privacy.rs`)
- `file_store_refuses_a_settings_link_into_a_group_writable_target_directory` (in `src/settings/file_store/tests/privacy.rs`)
- `an_owner_created_directory_link_in_a_private_tree_is_still_private` (in `src/settings/file_store/tests/privacy.rs`)
- `a_sticky_ancestor_component_is_trusted_despite_group_and_other_write` (in `src/settings/file_store/tests/privacy.rs`)
- `a_listener_created_socket_directory_is_owner_only` (in `src/ipc/tests/socket_path.rs`)
- `a_listener_refuses_a_socket_directory_other_accounts_can_write` (in `src/ipc/tests/socket_path.rs`)
- `a_listener_refuses_a_socket_directory_other_accounts_can_search` (in `src/ipc/tests/socket_path.rs`)
- `a_listener_refuses_a_socket_path_through_a_group_writable_ancestor` (in `src/ipc/tests/socket_path.rs`)
- `a_client_refuses_a_socket_in_a_directory_another_account_can_control` (in `src/ipc/tests/connection_io.rs`)
- `a_client_refuses_a_socket_path_that_is_a_symlink` (in `src/ipc/tests/connection_io.rs`)
- `a_client_refuses_a_socket_file_owned_by_another_account` (in `src/ipc/tests/connection_io.rs`)
- `two_launches_replacing_the_same_stale_socket_leave_one_live_listener` (in `src/ipc/tests/connection_io.rs`)
- `file_store_still_saves_through_a_symlink_its_owner_created` (in `src/settings/file_store/tests/privacy.rs`)
- `a_settings_symlink_is_foreign_only_when_another_account_owns_it` (in `src/settings/file_store/tests/privacy.rs`)
- `a_settings_symlink_owned_by_a_foreign_directory_owner_is_still_foreign` (in `src/settings/file_store/tests/privacy.rs`)
- `settings_directory_is_private_refuses_a_directory_owned_by_another_account` (in `src/settings/file_store/tests/privacy.rs`)
- `directory_privacy_requires_the_effective_owner_and_no_group_or_other_write` (in `src/settings/file_store/tests/privacy.rs`)
- `socket_directory_privacy_refuses_each_group_or_other_search_bit` (in `src/settings/file_store/tests/privacy.rs`)
- `file_store_sweeps_a_stale_temp_file_left_by_a_killed_save` (in `src/settings/file_store/tests.rs`)
- `the_sweep_covers_a_bare_file_name_in_the_current_directory` (in `src/settings/file_store/tests.rs`)
- `the_sweep_follows_a_symlink_to_the_targets_directory` (in `src/settings/file_store/tests.rs`)
- `sweep_removes_a_stale_temp_and_keeps_fresh_or_unrelated_files` (in `src/settings/atomic_write.rs`)
- `sweep_keeps_a_temp_whose_modified_time_is_ahead_of_the_clock` (in `src/settings/atomic_write.rs`)
- `a_failed_half_write_leaves_the_previous_settings_file_intact` (in `src/settings/atomic_write.rs`)
- `staged_settings_are_synced_before_the_rename_and_a_failed_sync_keeps_the_old_file` (in `src/settings/atomic_write.rs`)
- `saving_through_a_symlink_updates_its_target_and_publishes_owner_only` (in `src/settings/atomic_write.rs`)
- `saving_over_a_world_readable_file_republishes_it_owner_only` (in `src/settings/atomic_write.rs`)
- `the_directory_sync_follows_a_symlink_to_the_target` (in `src/settings/atomic_write.rs`)
- `a_planted_link_at_the_staged_sibling_name_is_never_followed` (in `src/settings/atomic_write.rs`)
- `a_taken_staged_sibling_name_does_not_block_the_save` (in `src/settings/atomic_write.rs`)
- `a_settings_file_owned_by_another_account_is_refused` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_settings_file_that_could_not_be_read_is_not_overwritten` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_writer_clone_shares_the_failed_read_and_refuses_to_overwrite` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_missing_settings_file_still_allows_the_first_save` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_save_keeps_a_setting_another_store_changed_since_this_store_loaded` (in `src/settings/file_store/tests/save_merge.rs`)
- `a_value_changed_back_to_its_loaded_value_after_a_save_is_saved` (in `src/settings/file_store/tests/save_merge.rs`)
- `the_merge_base_advances_when_a_published_write_fails_its_directory_sync` (in `src/settings/file_store/tests/save_merge.rs`)
- `an_oversized_settings_file_is_refused_without_being_read_or_overwritten` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_settings_load_that_stalls_is_bounded_and_leaves_the_file_alone` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_load_that_ends_without_a_result_records_a_failed_read_and_leaves_the_file_alone` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_save_over_the_read_cap_is_refused_and_leaves_the_file_alone` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_merged_snapshot_over_the_cap_is_refused_and_leaves_the_file_alone` (in `src/settings/file_store/tests/save_merge.rs`)
- `oversized_settings_save_report_names_the_file_the_size_and_the_cap` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_non_regular_settings_path_is_treated_as_unreadable` (in `src/settings/file_store/tests/read_guards.rs`)
- `a_fifo_settings_path_does_not_wait_for_a_writer` (in `src/settings/file_store/tests/read_guards.rs`)
- `understated_settings_lengths_still_enforce_the_read_cap` (in `src/settings/file_store/tests/read_guards.rs`)
- `open_regular_file_returns_the_opened_file_and_its_metadata` (in `src/regular_file.rs`)
- `open_regular_file_refuses_a_directory_with_the_callers_message` (in `src/regular_file.rs`)
- `open_regular_file_propagates_a_missing_path` (in `src/regular_file.rs`)
- `read_bounded_refuses_a_reported_length_over_the_cap_without_reading` (in `src/regular_file.rs`)
- `read_bounded_reads_up_to_the_cap_whole` (in `src/regular_file.rs`)
- `read_bounded_propagates_a_read_error` (in `src/regular_file.rs`)
- `unreadable_settings_save_report_names_the_file_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `disabled_persistence_report_names_the_variables_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `settings_dir_create_report_names_the_directory_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `unsafe_settings_dir_report_names_the_directory_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `foreign_settings_symlink_report_names_the_link_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `settings_write_report_names_the_file_and_the_recovery` (in `src/settings/file_store/tests/report_text.rs`)
- `settings_write_report_escapes_terminal_controls_in_the_path` (in `src/settings/file_store/tests/report_text.rs`)
- `report_path_escapes_terminal_controls_in_a_path` (in `src/report_text.rs`)
- `the_disabled_persistence_report_matches_an_unresolvable_environment` (in `src/settings/file_store/tests/report_text.rs`)
- `a_burst_of_saves_collapses_to_the_latest_snapshot` (in `src/settings/writer/tests.rs`)
- `a_settling_burst_stays_queued_until_the_window_ends` (in `src/settings/writer/tests.rs`)
- `a_lone_save_is_written_without_dropping_the_writer` (in `src/settings/writer/tests.rs`)
- `a_continuous_stream_of_saves_still_writes_periodically` (in `src/settings/writer/tests.rs`)
- `dropping_the_writer_flushes_the_pending_snapshot` (in `src/settings/writer/tests.rs`)
- `a_refused_writer_thread_falls_back_to_saving_on_the_caller` (in `src/settings/writer/tests.rs`)
- `the_settings_writer_thread_is_named_nostalgia_settings_writer` (in `src/settings/writer/tests.rs`)
- `a_panicking_save_does_not_kill_the_settings_writer` (in `src/settings/writer/tests.rs`)
- `a_snapshot_queued_behind_a_panicking_save_is_still_written` (in `src/settings/writer/tests.rs`)
- `the_newest_save_still_wins_after_a_contained_panic` (in `src/settings/writer/tests.rs`)
- `the_writer_save_panic_report_names_the_loss_and_continuation` (in `src/settings/writer/tests.rs`)
- `the_writer_spawn_failure_report_names_the_cause_and_fallback` (in `src/settings/writer/tests.rs`)
- `the_writer_death_report_names_the_fallback` (in `src/settings/writer/tests.rs`)
- `a_wedged_save_does_not_hold_up_shutdown` (in `src/settings/writer/tests.rs`)
- `the_writer_close_timeout_report_names_the_wait_and_the_possible_loss` (in `src/settings/writer/tests.rs`)
- `a_flush_writes_the_pending_snapshot_before_the_coalesce_window_ends` (in `src/settings/writer/tests.rs`)
- `a_flush_past_a_wedged_save_returns_false_at_its_bound` (in `src/settings/writer/tests.rs`)
- `the_writer_flush_timeout_report_names_the_wait_and_the_possible_loss` (in `src/settings/writer/tests.rs`)
- `a_changed_setting_is_saved_once_and_unchanged_updates_are_not` (in `src/ui/tests/save_point_tests.rs`)
- `repeat_and_equalizer_changes_reach_the_saved_snapshot` (in `src/ui/tests/settings_tests.rs`)
- `toggle_time_display_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_time_display_mode_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_visualizer_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_visualizer_visibility_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `cycled_visualizer_mode_reaches_the_saved_snapshot_and_restores` (in `src/ui/tests/toggle_persist_tests.rs`)
- `remote_visualizer_mode_reaches_the_saved_snapshot_and_restores` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_panels_reach_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_panel_visibility_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `shaded_eq_toggle_saves_nothing` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_always_on_top_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_always_on_top_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_window_shade_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_shade_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_playlist_window_shade_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_playlist_window_shade_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `toggle_eq_auto_reaches_the_saved_snapshot` (in `src/ui/tests/eq_persist_tests.rs`)
- `saved_eq_auto_is_restored_through_apply_to` (in `src/ui/tests/eq_persist_tests.rs`)
- `window_level_selects_always_on_top` (in `src/ui/tests/window_tests.rs`)
- `the_stored_sessions_token_reaches_the_saved_snapshot` (in `src/ui/tests/session_token_tests.rs`)
- `an_unchanged_token_writes_nothing` (in `src/ui/tests/session_token_tests.rs`)
- `a_sessionless_run_saves_no_token_line` (in `src/ui/tests/session_token_tests.rs`)
- `a_sessionless_run_keeps_the_adopted_saved_token` (in `src/ui/tests/session_token_tests.rs`)
- `the_landed_sessions_token_replaces_the_adopted_one` (in `src/ui/tests/session_token_tests.rs`)
- `window_id_resolved_applies_a_saved_always_on_top_level` (in `src/ui/tests/window_tests.rs`)
- `toggle_always_on_top_flips_the_flag_and_sets_the_window_level` (in `src/ui/tests/always_on_top_tests.rs`)
- `one_toggle_sets_the_level_of_every_open_window` (in `src/ui/tests/always_on_top_tests.rs`)
- `one_toggle_skips_a_playlist_window_waiting_for_its_close_confirmation` (in `src/ui/tests/always_on_top_tests.rs`)
- `a_toggles_always_on_top_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `message_for_maps_ctrl_a_and_ctrl_t_to_the_classic_toggles` (in `src/ui/shortcuts/tests.rs`)
- `title_format_round_trips_and_defaults_to_none` (in `src/settings/tests.rs`)
- `the_title_format_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_title_format_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `window_title_follows_the_title_format_tokens` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_renders_missing_album_year_and_genre_empty` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_renders_missing_composer_disc_and_rating_empty` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_renders_unknown_tokens_and_percents_verbatim` (in `src/ui/tests/window_title_tests.rs`)
- `the_title_format_feeds_the_now_playing_bar` (in `src/ui/tests/readouts_tests.rs`)
- `the_title_preview_renders_composer_disc_and_rating` (in `src/ui/tests/preferences_title_tests.rs`)
- `the_title_token_hint_names_the_composer_disc_and_rating_tokens` (in `src/ui/views/tests/preferences.rs`)
- `preferences_title_submit_saves_the_format_and_empty_restores_builtin` (in `src/ui/tests/preferences_title_tests.rs`)
- `preferences_title_submit_keeps_an_unknown_token_verbatim` (in `src/ui/tests/preferences_title_tests.rs`)
- `preferences_title_submit_refuses_a_line_break_and_saves_nothing` (in `src/ui/tests/preferences_title_tests.rs`)
- `preferences_title_submit_refuses_a_control_character_and_saves_nothing` (in `src/ui/tests/preferences_title_tests.rs`)
- `preferences_title_submit_refuses_a_format_past_the_cap_and_saves_nothing` (in `src/ui/tests/preferences_title_tests.rs`)
- `the_title_format_cap_measures_the_trimmed_text` (in `src/ui/tests/preferences_title_tests.rs`)
- `toggle_preferences_seeds_the_title_box_and_title_changes_clear_the_note` (in `src/ui/tests/preferences_title_tests.rs`)
- `keymap_lines_round_trip_and_report_their_bad_forms` (in `src/settings/tests.rs`)
- `the_keymap_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_keymap_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)

**History.** Added with the settings-persistence plan on 2026-10-23; the player previously kept
these values in memory only and started every launch at `AppState::default()`. The readout's
elapsed/remaining mode and the always-on-top choice joined the file later the same day. The
visualizer's shown/hidden choice joined it with the same plan, restoring before the first view
while the stored spectrum and its poll stay transient. The equalizer and library panels'
shown/hidden choices joined it on 2026-10-24; both previously reopened on every launch. Saves
became temp-then-rename the same day, after a failed write could truncate the only copy. On
2026-10-25 a save began following a symlinked settings file to its target and keeping that target's
mode, where replacing the link would have silently detached a dotfile setup. On 2026-10-26 the
production writer moved its blocking write to a background thread, because a slider drag changed
the snapshot on every movement and each synchronous save fsyncs the file and its directory, so the
update thread stalled on the disk repeatedly during a drag. On 2026-10-26 the window's shade
mode joined the file, so a saved-shaded launch opens rolled up and its first unshade restores the
launch size; the window's size and position were then unpersisted (the position joined on 2026-10-28). On 2026-10-26 the equalizer's
AUTO choice joined the file as `eq_auto`, restoring the genre-matched preset behavior at launch.
On 2026-10-26 a settings file that exists but cannot be read began refusing later saves for that
run, because the app starts from defaults in that case and the first settings change would
otherwise overwrite the still-intact file with those defaults. On 2026-10-26 the load also began
refusing a path that is not a regular file and capping the file at 1 MiB, with a nonblocking
open on Unix to avoid waiting for a FIFO writer and a read bound independent of reported length.
On 2026-12-04 a launch where no settings path resolves began printing one stderr line naming the
three variables that would give one and the recovery, because such a launch otherwise returned
every setting to its default in silence. On 2026-12-05 the two save failure lines (settings
directory could not be created, settings file could not be written) began naming what the user
loses and how to recover instead of only the OS error, since a bare `fs` error left no way to act
on it. On 2026-12-11 the track-name format joined the file as `title_format=`, naming the current
track in the window title and the LCD marquee through one formatter (`presentation::format_track_text`)
so the two cannot drift; the line was settings-file-only until the Preferences panel's
`Title format:` box became its editor on 2026-12-11, which saves the trimmed text, keeps the
panel open with `Use one line` when the trimmed text carries a line break, or clears the line
when the trimmed box is empty. On 2026-12-11 the formatter gained `%b`, `%y`, and `%g` for the
current track's album, release year, and genre, so the same format can name all three in both
surfaces, and `%c`, `%d`, and `%r` for the composer, disc number, and content rating, rendering
empty when the source supplies none. On
2026-12-11 the keyboard overrides joined the file as `key-<action>=<keysym>` rows, the
keyboard overrides; they likewise have no menu editor. On 2026-12-11 the save's read-merge-rename
began running under a cross-process lock, after the field-by-field merge was found to still lose a
concurrent player's change when both saves interleaved between the read and the rename. On 2026-12-11 the remote-control
listener's fallback socket directory began using the settings save's owner-only tree build,
because under a permissive umask a directory the listener created before the first save was
group-writable and the save then refused to write the token-bearing file. On 2026-12-11 the
store's `Debug` became hand-written and redacted: the derived form printed the exact last-published
settings text, including the token, if the store ever reached a log line or panic payload. On
2026-12-11 the writer's drop wait became bounded: joining the worker with no deadline let a save
wedged on a hung filesystem or lock keep the process from exiting, so a worker still saving after
`WRITER_CLOSE_WAIT` is now reported and left to finish on its own while shutdown proceeds. On
2026-12-12 a save began republishing an existing settings file owner-only — the target's owner
bits kept and every group and world bit dropped — instead of keeping the target's whole mode, so
a file an older build or another tool left group- or world-readable cannot hand a newly saved
`music_kit_user_token=` to another local account.

## Equalizer slider chrome

**Guarantee.** The ten band sliders and the vertical preamp slider in the equalizer band row all
draw the shared base-skin slider chrome — `style::chrome_slider_style`'s dark sunken groove and
blocky chrome thumb — untinted by the gain they carry: a band's position reads from the thumb
alone, and no rail pixel varies with the stored gain. The panel's on/off state is carried by the
chrome, not by words, the same way: the `EQ` and `AUTO` buttons keep plain `EQ` and `AUTO` labels
in either state and sink while on.

**Enforced by.** `views::equalizer::eq_slider_column` in `src/ui/views/equalizer.rs` styles every
EQ slider with `style::chrome_slider_style`, and `views::equalizer::eq_toggle` /
`views::equalizer::auto_toggle` draw the plain `EQ_LABEL` / `AUTO_LABEL` constants through
`style::toggle_button_style`.

**Pinned by.**
- `equalizer_sliders_draw_neutral_grooves_not_gain_tints` (in `src/ui/views/tests/equalizer.rs`)
- `eq_rails_draw_no_gain_tint_stop_at_flat_or_full_boost` (in `src/ui/views/tests/equalizer.rs`)
- `eq_and_auto_buttons_draw_plain_labels_in_both_states` (in `src/ui/views/tests/equalizer.rs`)
- `eq_and_auto_toggles_sink_while_on` (in `src/ui/views/tests/equalizer.rs`)

**History.** The band tint (green at a full cut through yellow at flat to red at a full boost) was
presentation-only decoration the classic EQ panel does not carry; it was removed with the rest of
the panel's chrome alignment to the base skin (2026-12-18, BUGS.md). The palette still carries the
three tint stops — a skin pack maps its analyzer ramp onto them — but no EQ groove reads them.

## Equalizer scale shortcuts

**Guarantee.** A press on an equalizer dB scale label (`+12 DB`, `0 DB`, `-12 DB`) or the remote
`eq-bands <db>` command stores that gain in all ten bands, clears the preset selection, leaves the
preamp, the on/off flag, the AUTO flag, panel visibility, and the LCD readout untouched, and
forwards the curve to the audio backend.

**Enforced by.** `db_scale_column` in `src/ui/views/equalizer.rs`,
`handlers::mixer::eq_bands_set_all`, `AppState::set_all_eq_bands`, and the `eq-bands`
`Command` in `src/ipc/protocol/`, whose dispatch maps to the label's own
`Message::EqBandsSetAll`.

**Pinned by.**
- `set_all_eq_bands_clamps_every_band_and_clears_the_preset` (in `src/state/tests.rs`)
- `eq_scale_click_sets_every_band_and_keeps_the_preamp` (in `src/ui/tests/mixer_tests.rs`)
- `pressing_a_db_scale_label_sets_every_band_to_its_gain` (in `src/ui/views/tests/equalizer.rs`)
- `remote_eq_bands_sets_every_band_and_leaves_the_rest_alone` (in `src/ui/tests/remote_eq_bands_tests.rs`)
- `remote_eq_bands_zero_flattens_bands_without_the_flat_preset` (in `src/ui/tests/remote_eq_bands_tests.rs`)
- `an_eq_bands_gain_outside_or_not_a_whole_number_is_refused` (in `src/ipc/tests/value_validation.rs`)

## Auto-load presets

**Guarantee.** While AUTO is on, selecting a track whose trimmed primary genre matches a preset
name case-insensitively applies that preset's whole curve — preamp and all ten bands — names it in
the preset field, and forwards the curve to the running preview through the equalizer's existing
forwarding path. A blank or unmatched genre changes nothing, and AUTO off never changes the curve
on selection. The AUTO button flips only `AppState::eq_auto`, schedules no work, and leaves the
gains, preset, and equalizer on/off state alone.

**Enforced by.** `equalizer::preset_for_genre` in `src/equalizer.rs`, `AppState::eq_auto` and
`AppState::toggle_eq_auto` in `src/state.rs`, `handlers::mixer::toggle_eq_auto` and
`handlers::mixer::apply_auto_preset` in `src/ui/handlers/mixer.rs`, the
`apply_auto_preset` call in `handlers::playback::track_selected`, and `views::equalizer::auto_toggle`
with the `AUTO_LABEL` constant and `AUTO_BUTTON_WIDTH` in `src/ui/views/equalizer.rs`.

**Pinned by.**
- `preset_for_genre_matches_trimmed_case_insensitive_names` (in `src/equalizer.rs`)
- `toggle_eq_auto_flips_only_the_auto_flag_and_keeps_the_curve` (in `src/state/tests.rs`)
- `toggle_eq_auto_flips_only_the_auto_flag` (in `src/ui/tests/auto_preset_tests.rs`)
- `auto_on_applies_a_genre_matched_preset_on_track_selection` (in `src/ui/tests/auto_preset_tests.rs`)
- `eq_and_auto_buttons_draw_plain_labels_in_both_states` (in `src/ui/views/tests/equalizer.rs`)

**History.** Added with the AUTO-toggle plan on 2026-10-26; the panel previously applied a preset
only when the user picked one, so a song's genre never reached the equalizer.

## Level slider fill

**Guarantee.** The shade-mode volume slider paints both halves of
its rail `style::volume_level_color(volume)`: `theme::eq_gain_low()` (green) at 0.0,
`theme::volume_slider_fill()` (the mockup's orange) exactly at 0.5, and `theme::eq_gain_high()` (red)
at 1.0. It is the one level slider that keeps the tint: the transport row's volume and balance
sliders paint the neutral `theme::lcd_background()` groove like the seek bar, because the base
skin's transport row carries grooved sliders with no colored rail. Both rail halves carry
the fill in every interaction status, so no gray segment remains on either side of the thumb.
The chrome thumb, the 4px rail width, the 1px dark rail border, and the square geometry are
unchanged from `chrome_slider_style`, and hover and drag still change only the handle face.

**Enforced by.** `style::level_slider_style` in `src/ui/style/slider_style.rs`, used by
`views::mini_transport::mini_volume_slider` in `src/ui/views/mini_transport.rs` with the fill
computed in `src/ui/style/level_tint.rs`; the transport row's neutral sliders build through
`views::chrome_slider` in `src/ui/views/mod.rs`.

**Pinned by.**
- `base_skin_colors_keep_their_documented_literal_values` (in `src/ui/theme/tests.rs`)
- `level_slider_style_paints_both_rail_halves_and_keeps_the_chrome_thumb` (in `src/ui/style/slider_style.rs`)
- `volume_color_hits_its_three_stops_exactly` (in `src/ui/style/level_tint.rs`)
- `volume_color_clamps_and_maps_nan_to_silence` (in `src/ui/style/level_tint.rs`)
- `volume_color_between_stops_lies_between_neighbours` (in `src/ui/style/level_tint.rs`)
- `level_colors_are_opaque` (in `src/ui/style/level_tint.rs`)
- `transport_row_sliders_draw_the_neutral_groove_not_a_level_tint` (in `src/ui/views/tests/transport.rs`)

**History.** The fill is presentation-only: slider ranges, steps, messages, thumb geometry, and
playback behavior are unchanged.

## Volume wheel

**Guarantee.** A wheel roll over the player panels (the title bar, Now Playing bar, seek strip,
transport row, equalizer title band, and equalizer panel, plus the title bar and shade strip in
shade mode) moves the volume by exactly one `views::VOLUME_STEP` in the roll's vertical
direction: a positive `y` raises it through `handlers::mixer::volume_up`, a negative `y` lowers it
through `handlers::mixer::volume_down`, and both go through `AppState::nudge_volume` and the same
audio-backend forward as the arrow keys, so the clamp and the step cannot drift from them. Only
the sign of the delta matters, so one line or pixel event is one step. The browse list is outside
that area, so its `Scrollable` keeps the wheel and the volume is unchanged; a horizontal-only
roll or a zero direction changes no volume and schedules no work. A drawn seek slider is one
exception: it seeks instead (see `## Seek wheel`). The balance slider, the equalizer preamp, and
each equalizer band are the others: a roll over one moves that slider instead (see
`## Slider wheel`). Each nudge (key or wheel) also shows the `Volume: N%` readout in the LCD title's
place for `MIXER_FLASH_TICKS` (four) marquee ticks, about a second; a balance or equalizer wheel
roll replaces it with that slider's readout, a mixer drag readout takes precedence, and the title's scroll pauses meanwhile.

**Enforced by.** `views::volume_wheel_message` and its `views::wheel_direction` sign mapping in
`src/ui/views/mod.rs`, `Message::VolumeWheel` in `src/ui/message.rs`,
`handlers::mixer::volume_wheel` in `src/ui/handlers/mixer.rs` (the zero/NaN no-op), and the two
`MouseArea::on_scroll` wrappers in `src/ui/screen/normal.rs` and `src/ui/screen/shade.rs` (which also carry the options right-press), which the
balance, preamp, and band wrappers nest inside; the flash is held by
`WinampPlayer::mixer_flash_ticks` and counted down by `handlers::playback::marquee_tick`.

**Pinned by.**
- `volume_wheel_message_maps_a_vertical_roll_to_a_direction` (in `src/ui/views/tests/transport.rs`)
- `volume_wheel_message_zeroes_a_horizontal_only_roll` (in `src/ui/views/tests/transport.rs`)
- `volume_wheel_nudges_by_one_slider_step_and_ignores_zero` (in `src/ui/tests/volume_input_tests.rs`)
- `volume_wheel_clamps_at_the_ends` (in `src/ui/tests/volume_input_tests.rs`)
- `a_key_nudge_shows_the_level_in_the_title_s_place` (in `src/ui/tests/volume_flash_tests.rs`)
- `the_readout_lasts_four_ticks_then_the_title_returns` (in `src/ui/tests/volume_flash_tests.rs`)
- `the_flash_pauses_a_scrolling_title` (in `src/ui/tests/volume_flash_tests.rs`)
- `the_wheel_flashes_but_a_zero_or_nan_roll_does_not` (in `src/ui/tests/volume_flash_tests.rs`)
- `a_slider_roll_and_a_volume_nudge_replace_each_other` (in `src/ui/tests/volume_flash_tests.rs`)
- `a_drag_readout_takes_precedence_over_the_flash` (in `src/ui/tests/volume_flash_tests.rs`)

## Balance keys

**Guarantee.** Shift+Left and Shift+Right move the balance by exactly one `views::BALANCE_STEP`
toward the left or right through `AppState::nudge_balance` and the same clamped setter and
audio-backend forward as a balance drag, so the keyboard, the wheel, and the drag share one range
and granularity. Each press also flashes the balance readout (`Balance: Center`,
`Balance: 1% Right`, `Balance: 100% Left`) in the LCD title's place for `MIXER_FLASH_TICKS`
marquee ticks and leaves `WinampPlayer::mixer_drag` alone. Repeated presses clamp at `-1.0` and
`1.0`. The plain arrows keep their seek and volume roles, and a `key-balance-left=` or
`key-balance-right=` row moves or unbinds the action through the configurable keymap, with a
moved action's old Shift+arrow chord publishing nothing.

**Enforced by.** `balance-left` and `balance-right` in `src/settings/keymap/actions.rs`; `shortcuts::keymap::action_message` in
`src/ui/shortcuts/keymap.rs` and `shortcuts::message_for_with` in `src/ui/shortcuts.rs`; `Message::BalanceLeft` and
`Message::BalanceRight` in `src/ui/message.rs`; `handlers::mixer::{balance_left, balance_right}`
in `src/ui/handlers/mixer.rs`; and `AppState::nudge_balance` in `src/state.rs`.

**Pinned by.**
- `message_for_maps_shift_arrows_to_the_balance` (in `src/ui/shortcuts/tests.rs`)
- `a_saved_balance_chord_replaces_shift_left` (in `src/ui/shortcuts/tests.rs`)
- `balance_keys_nudge_by_one_slider_step` (in `src/ui/tests/balance_input_tests.rs`)
- `balance_keys_show_the_side_in_the_title_s_place_for_four_ticks` (in `src/ui/tests/balance_input_tests.rs`)
- `repeated_balance_keys_clamp_at_both_ends` (in `src/ui/tests/balance_input_tests.rs`)
- `balance_messages_forward_to_the_audio_backend` (in `src/ui/tests/mixer_backend_tests.rs`)
- `nudge_balance_moves_by_the_delta_and_clamps` (in `src/state/tests.rs`)
- `nudge_balance_with_a_nan_delta_falls_to_center_like_set_balance` (in `src/state/tests.rs`)

## Seek wheel

**Guarantee.** A wheel roll over a *drawn* seek slider, in the Now Playing seek strip or the shade
strip, seeks instead of nudging the volume: a positive `y` publishes `Message::SeekForward` and a
negative `y` publishes `Message::SeekBackward` (the arrow keys' five-second step), and the roll
does not also reach the volume area around it. A horizontal-only, zero, or non-finite roll
publishes `Message::Ignored`. Only a drawn slider captures the wheel: a blank seek strip (no
position or no preview length) and every other player panel keep the volume nudge.

**Enforced by.** `seek_wheel_message` and the `MouseArea::on_scroll` around the slider in
`view_seek_bar` (`src/ui/views/seek_bar.rs`), and the same wrapper inside `MINI_SEEK_ID` in
`views::shade::shade_drag_region` (`src/ui/views/shade.rs`).

**Pinned by.**
- `seek_wheel_message_maps_a_vertical_roll_to_a_direction` (in `src/ui/views/tests/seek_wheel.rs`)
- `seek_wheel_message_ignores_a_horizontal_only_roll` (in `src/ui/views/tests/seek_wheel.rs`)
- `wheel_over_the_shade_seek_slider_seeks` (in `src/ui/views/tests/seek_wheel.rs`)
- `wheel_over_the_root_seek_slider_seeks_without_nudging_the_volume` (in `src/ui/tests/seek_wheel_tests.rs`)
- `wheel_over_a_blank_seek_strip_still_nudges_the_volume` (in `src/ui/tests/seek_wheel_tests.rs`)

## Slider wheel

**Guarantee.** A plain wheel roll over the balance slider moves the balance by exactly one
`views::BALANCE_STEP` in the roll's vertical direction; a roll over the equalizer's preamp or any
band moves only that gain by exactly one `views::EQ_STEP` the same way. The sign mapping is
`views::wheel_direction`, so a positive `y` raises/moves right, a negative `y` lowers/moves left,
and a magnitude never counts as more than one step. Each move goes through the same clamped
setter and audio-backend forward as that slider's drag, so it cannot drift from the drag's range
or granularity; a hand move also clears the equalizer preset selection, as a drag does. These
rolls never set `WinampPlayer::mixer_drag`; the LCD shows the slider's readout for
`MIXER_FLASH_TICKS` marquee ticks through `WinampPlayer::mixer_flash`. A
zero, horizontal-only, or `NaN` roll and an out-of-range band index are no-ops that schedule no
work, and these wrappers keep the roll from reaching the volume area around them. Every other
player panel still nudges the volume (see `## Volume wheel`), and the drawn seek slider still
seeks (see `## Seek wheel`).

**Enforced by.** `views::balance_wheel_message`, `views::eq_preamp_wheel_message`, and
`views::eq_band_wheel_message` (all through `views::wheel_direction`) in
`src/ui/views/mod.rs`; the `BalanceWheel`, `EqPreampWheel`, and `EqBandWheel` variants in
`src/ui/message.rs`; `handlers::mixer::{balance_wheel, eq_preamp_wheel, eq_band_wheel}` in
`src/ui/handlers/mixer.rs`; and the `MouseArea::on_scroll` wrappers around the balance slider in
`src/ui/views/transport.rs` and around the preamp and band sliders in
`src/ui/views/equalizer.rs`.

**Pinned by.**
- `balance_wheel_message_maps_a_vertical_roll_to_a_direction` (in `src/ui/views/tests/transport.rs`)
- `equalizer_wheel_messages_map_the_roll_direction_and_band` (in `src/ui/views/tests/equalizer.rs`)
- `balance_wheel_nudges_by_one_step_and_ignores_zero_and_nan` (in `src/ui/tests/slider_wheel_tests.rs`)
- `eq_preamp_wheel_nudges_by_one_db_and_ignores_zero_and_nan` (in `src/ui/tests/slider_wheel_tests.rs`)
- `eq_band_wheel_nudges_only_its_band_and_ignores_zero_nan_and_an_out_of_range_index` (in `src/ui/tests/slider_wheel_tests.rs`)
- `slider_wheels_forward_their_new_values_to_the_audio_backend` (in `src/ui/tests/slider_wheel_tests.rs`)
- `wheel_over_the_balance_slider_nudges_the_balance_not_the_volume` (in `src/ui/tests/slider_wheel_routing_tests.rs`)
- `wheel_over_the_preamp_and_every_band_nudges_that_slider_not_the_volume` (in `src/ui/tests/slider_wheel_routing_tests.rs`)

## Now Playing label

**Guarantee.** The Now Playing bar shows the current track's human-readable title and artist, not
its internal id, whenever the id is in the known-track index:

- A known id renders that track's title and artist, borrowed from the index.
- A known id also renders the playlist number prefix (`<n>. `) cached in `KnownTrack::number`,
  drawn before the artist/title — the classic title line carries only the scrolling track title,
  with no static caption. The number is the 1-based
  position of the row that selected the track, so every new selection (Next/Previous and the
  preview-end advance included) records the new row's number, and re-playing the same id from
  another row or list refreshes it. It persists across browsing to another list and Stop, and a
  Play after Stop that replays the same track keeps it (the replay names no row, so `begin_play`
  keeps the recorded number); a launch-restored id with no row records none.
- A `url:`-prefixed synthetic stream id — the marker `AppleMusicService::play_url` commits for a
  Play URL play, and which never enters the index — is named by its URL alone wherever the track is
  named: the label, the window title, and the `now-playing` query all show the URL with exactly one
  leading `url:` prefix stripped (`views::stream_url` strips the prefix only when a non-empty
  remainder follows), and a saved `title_format` never renders against it — a stream has no number,
  artist, or title fields for the format's tokens. A bare `url:` with no remainder (unreachable
  through `play_url`, which validates a non-blank URL before commit) and every other unknown id
  fall back to the raw id for the label, the empty string for the artist, and no number prefix.
- No current track renders the label "Nothing", an empty artist, and no number prefix.
- Stop keeps the interrupted track's title and number (the current track is not cleared by Stop).
- The iced application window's title mirrors a known current track through
  `WinampPlayer::window_title`, using the same index and number prefix as the LCD, so it reads
  `<number>Artist - Title - nostalgia` and omits an empty number or artist. It ends in
  ` [Paused]` while paused and ` [Stopped]` while stopped, and nothing while playing. It keeps the
  interrupted track across Stop (then ending in ` [Stopped]`), names a `url:`-prefixed stream by its
  URL alone in the same shape (the mode suffixes apply, and a saved `title_format` never renders
  against a stream), and falls back to the plain `nostalgia`, never suffixed, for no current track
  or an unknown non-stream id.
- The number prefix counts toward the marquee character budget alongside the artist and title,
  and an overlong line's scrolling window includes it, so it neither overflows the LCD nor stays
  fixed while the rest of the line scrolls.
- An overlong title can be scrolled by hand: a left press on it (`Message::TitleDragPressed`) starts
  a drag, `needs_marquee` is false while `title_drag` is set, and `title_drag_message` is
  subscribed only while one is active. The first cursor move anchors, later moves set the offset one
  character per 10 px (wrapping on the line plus its gap), a left release or `CursorLeft` ends the
  drag, and a new selection clears it. A title that fits is not a drag target. Pinned by
  `dragged_marquee_offset_follows_the_pointer_and_wraps`,
  `marquee_cycle_len_is_the_line_plus_its_gap`,
  `the_overlong_title_publishes_a_drag_press_and_a_fitting_one_does_not`,
  `the_marquee_pauses_while_the_title_is_dragged_and_resumes_from_there`
  (`src/ui/tests/title_drag_tests.rs`),
  `a_new_selection_clears_a_title_drag`, and
  `title_drag_listener_is_subscribed_only_while_dragging_and_maps_pointer_events`. Autoscroll off
  pinning lives in `autoscroll_off_silences_the_marquee_and_the_drag_guard_wins`
  (`src/ui/tests/subscriptions_tests.rs`).
- The LCD carries one time readout, at the right end of the title line: by
  default it shows the backend's reported position as zero-padded `MM:SS` (for example `00:53`).
  Clicking it switches it to the track's remaining time as `-MM:SS` (for example `-02:37`) and
  clicking again returns to elapsed. A known track with no reported position (no preview loaded, a
  failed start, or a backend that cannot answer) reads `00:00`; no current track, or an unknown id,
  reads `--:--`. Pause keeps the stored position, so the paused player's frozen elapsed value stays
  on the bar; Stop and a new selection clear it immediately to `00:00`. While the transport is
  stopped the readout for the current track draws transparent in both time modes and both blink
  phases whenever its text is not the `--:--` placeholder, keeping its bounds and its clickability
  off, so a stopped player shows no elapsed or remaining time other than the placeholder; the
  stored value is still the `00:00` Stop clears it to, and Play draws it again. The `--:--`
  placeholder still shows while stopped when no track is current, the id is unknown, or a known
  track in `Remaining` mode has no length, since it reports that there is no time to clear. A
  position reply issued before a Stop or a new selection is dropped rather than restoring the
  previous elapsed value, and the poll stays suspended while any backend transport transition is in
  flight, so it cannot read the previous player under the new epoch. A selection whose song has no
  preview stops the previous preview, so the backend reports no position for the new track and the
  readout reads `00:00`. The plain cached total (for example `3:30`) no longer rides the LCD: the
  compact strips — the library footer, the shade strip, and the playlist strip — keep showing it
  through `views::now_playing::now_playing_time`.
- The chosen time mode is presentation-only and persists across Pause, Stop, Next/Previous, and a
  new selection until the readout is clicked again. In remaining mode a known track counts down
  from its own length, treating a missing position as zero and saturating at `-00:00` when the
  position is past the total; a known track whose source supplied no length (`duration_ms == 0`)
  and any unknown or absent track read `--:--` at the right end. The compact readouts in the
  library footer and the shade strip share this mode and
  its `views::now_playing::elapsed_readout_clickable` stopped guard, so clicking either can flip
  elapsed and remaining while playing or paused. The classic `T` key and Winamp's Ctrl+T reach the
  same `Message::ToggleTimeDisplay` through `shortcuts::message_for` in every transport state; the
  stopped readout's click guard makes only the readout inert, not the key.
- The LCD's small status row always draws both `MONO` and `STEREO` labels side by side in that
  order at its right edge and keeps its fixed height. A loaded preview whose backend reports a
  format draws the average bitrate and sample-rate prefix (`256 KBPS  44 KHZ`) at the row's left
  edge, lights the reported channel mode `theme::lcd_green()`, and dims the other label
  `theme::lcd_green_dim()`. The bitrate is
  derived from the downloaded body's length and the decoded source's own duration and is omitted,
  leaving `44 KHZ`, when either is unknown; the sample rate and channel values come from the
  backend's own decoded source. With no reported format both labels stay dim and the prefix is
  absent. Pause keeps the reported format; Stop and a new selection clear it. A format reply issued
  before a Stop or a new selection, or landing while a transport transition is in flight, is
  dropped. The poll asks for the format and the preview length only while the value it supplies is
  missing, so a steady preview's tick queries the position and the finished state alone: both are
  read once from the decoded source, and Stop or a new selection clears them.
- The LCD's visualizer row draws one fixed-width slot per analyzer bin (`ANALYZER_BINS`), left to
  right in increasing-frequency order, bottom-aligned inside a fixed-height strip at the top of the
  readout stack — the classic analyzer field, above the title line. The row draws one of three modes, held by `WinampPlayer::visualizer_visible`
  plus `WinampPlayer::visualizer_scope` and read as one `VisualizerMode` through
  `WinampPlayer::visualizer_mode`: the spectrum's bars, the oscilloscope, or nothing. In the
  spectrum mode each non-empty bar is shaded bottom to top in up to twelve 2 px ramp steps, from
  dark green at the rail through yellow to orange at its peak; the step is an absolute row above
  the rail, so the color follows the bar's height rather than being stretched over the bar. The bar
  heights come from the loaded preview's stored spectrum, each bin clamped to `0.0..=1.0`; no
  reported spectrum, including the silent fallback, draws zero-height bars while keeping the row's
  height, so loading a preview does not move the title or status text. In the scope mode each
  column draws a one-pixel `theme::lcd_green()` marker at the row
  `views::now_playing::visualizer::scope_marker_top` resolves from that column's waveform sample
  (`Spectrum::wave`, decimated by `audio::meter::spectrum_waveform`) around the strip's midline:
  +1.0 draws at the top row, -1.0 at the bottom, and NaN on the midline. The off mode draws no
  marker or bar while keeping the row's height. A silent bin still reserves its fixed-width slot.
  The row is a mouse area whose left press publishes `Message::CycleVisualizerMode`, walking
  spectrum → scope → off → spectrum in every playback state, pinned by
  `visualizer_row_press_publishes_the_mode_cycle`; `handlers::playback::cycle_visualizer` applies
  the walk. The indicator strip's `V` publishes `Message::ToggleVisualizer`, which hides or shows
  the current drawing without forgetting whether it was the spectrum or the scope. Hiding changes
  only what the LCD draws, keeping both the stored spectrum and the poll, so showing it again
  draws the current levels. Pause keeps the last drawing frozen, while Stop and a new selection
  clear it. A spectrum reply issued before a Stop or a new selection, or landing while a transport
  transition is in flight, is dropped. The spectrum poll is subscribed only while playback is
  running and shade mode has not rolled the bars out of every window's reach: hiding the
  visualizer keeps it running, so showing the drawing again shows the current levels, but shade
  mode drops it while no visualization window is open, because the shade strip draws no visualizer;
  unshading re-subscribes it, and the stored bars update on the next tick.
  Each band with a positive peak also draws a 1 px gray marker above its bar: it never sits
  inside its bar and always stays inside the strip (`visualizer_peak_marker_bottom`, pinned by
  `visualizer_peak_marker_bottom_sits_on_or_above_its_bar_inside_the_strip` and
  `now_playing_visualizer_row_draws_a_gray_peak_marker_above_a_fallen_bar`, with
  `now_playing_visualizer_row_keeps_its_height_with_peaks` for the row height). The peaks are
  `WinampPlayer::spectrum_peaks`, advanced by `next_spectrum_peaks` (hold the higher of the bin
  and the previous peak less 0.125; pinned by
  `next_spectrum_peaks_follows_a_rising_band_and_falls_slowly_after_it`) inside the same reply
  guard as the spectrum (`a_stale_spectrum_reply_leaves_the_peaks_alone`,
  `spectrum_reply_stores_the_bars_and_lets_a_quieter_band_fall`). Pause keeps them and Stop
  clears them (`stop_clears_the_spectrum_while_pause_keeps_it`), and hiding the visualizer hides
  them while keeping the stored levels
  (`toggle_visualizer_hides_and_shows_the_bars_without_clearing_the_spectrum`). The drawn bars
  are `WinampPlayer::spectrum`, advanced by `next_spectrum_bars` (the higher of the bin and the
  previous bar less 0.25; pinned by
  `next_spectrum_bars_rise_at_once_and_fall_a_quarter_per_reply`) inside the same reply guard.
  The peaks fall slower (0.125), so a peak is never below its bar.
- The LCD's left edge always draws the five classic indicator letters `O`, `A`, `I`, `D`, `V`,
  in that order, at a fixed width, in every playback state including the empty `--:--` bar. `O`,
  `A`, `I`, and `V` are mouse areas: pressing `O` publishes `Message::ToggleOptions` (the same
  options menu as the transport row's `≡` button), pressing `A` publishes
  `Message::ToggleAlwaysOnTop` (the LCD strip's own always-on-top control), pressing `I`
  publishes `Message::ToggleFileInfo` (the same panel as Alt+3), and pressing `V` publishes
  `Message::ToggleVisualizer`, which flips only the LCD's display flag. `D` stays decorative and
  publishes nothing. Each live letter draws `theme::lcd_green()` exactly while its mode holds (`O`
  for `WinampPlayer::options_visible`, `A` for `WinampPlayer::always_on_top`, `I` for
  `file_info_visible`, `V` for `visualizer_visible`), and every other letter, including the
  decorative `D` and an inactive live letter, draws `theme::lcd_green_dim()`. The strip keeps its
  fixed width and letter order, so the content beside it does not move.
- A transport glyph leads the title row in a fixed `LCD_TRANSPORT_WIDTH` slot, so the title's start
  keeps its x position as the glyph changes: green `▶` while playing, green
  `II` while paused, and red `■` while stopped. Pause of a playing loaded preview sets the shared
  paused mode while Play and Stop clear it, and Pause of a paused one clears it again, resuming the
  preview; a pause with no loaded preview does not set it, so a Paused readout always has a preview
  Play can resume. `AppState::is_playing` alone no longer distinguishes
  Pause from Stop. `state::TransportMode` and `AppState::transport_mode` resolve the mode,
  `views::now_playing::transport_glyph` and `transport_glyph_color` choose the glyph and color, and
  `views::now_playing::now_playing_row` draws the slot. While the mode is `Paused`, the
  time readout blinks at the frozen position: `handlers::playback::preview::position_tick` flips
  `WinampPlayer::blink_visible` on each one-second position poll, and
  `views::now_playing::elapsed_readout_color` draws the text transparent when the phase is hidden or
  the transport is stopped and the text is not the `--:--` placeholder instead of removing it, and
  `views::now_playing::elapsed_readout_clickable` turns off its click while stopped, so the text
  keeps its bounds and the title, total, and status row do not move. A poll after Play or Stop holds
  the phase visible, so playing always shows the readout and the stopped view clears it unless it is
  the `--:--` placeholder, which still shows while stopped. The compact readout in the shade strip
  and library footer blinks in the same phase: `views::mini_transport::compact_readout_color` draws
  it transparent in the hidden phase without removing it, so the strip's controls do not move. The
  blink adds no timer or subscription.
  Pinned by `transport_glyph_names_and_colors_each_mode`,
  `now_playing_row_keeps_the_elapsed_readout_in_place_across_transport_modes`,
  `now_playing_content_draws_the_indicator_strip_beside_the_title`,
  `elapsed_readout_color_blinks_when_paused_and_clears_when_stopped`,
  `elapsed_readout_color_keeps_the_placeholder_visible_while_stopped`,
  `elapsed_readout_is_clickable_only_while_not_stopped`,
  `elapsed_readout_toggles_only_while_not_stopped`,
  and `now_playing_row_keeps_the_elapsed_bounds_when_the_blink_hides_it` in
  `src/ui/views/tests/now_playing.rs`, and
  `compact_readout_toggles_time_display_only_while_not_stopped`,
  `compact_readout_color_blinks_only_while_paused`, and
  `compact_readout_keeps_its_bounds_when_the_blink_hides_it` in `src/ui/views/tests/shade.rs`;
  `lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert` and
  `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i` in
  `src/ui/views/tests/lcd_display.rs`;
  `toggle_visualizer_hides_and_shows_the_bars_without_clearing_the_spectrum` in
  `src/ui/tests/panels_tests.rs`; `position_tick_blinks_the_elapsed_readout_only_while_paused` in
  `src/ui/tests/position_tick_tests.rs`; and `toggle_playing_switches_between_playing_and_paused` and
  `pause_sets_the_paused_mode_while_play_and_stop_clear_it` in `src/state/tests.rs`; and
  `pause_stops_playing_but_keeps_current_track`,
  `pause_without_a_loaded_preview_leaves_the_transport_stopped`,
  `toggle_without_a_loaded_preview_stops_the_transport`,
  `pause_after_stop_leaves_the_transport_stopped`, `resume_resumes_the_audio_backend`,
  `pause_while_paused_resumes_the_preview`,
  `stop_stops_the_audio_backend`, `toggle_play_pause_pauses_while_playing`, and
  `resume_after_stop_restarts_the_preview` in `src/apple_music/tests/transport.rs`.
- The seek slider rides inside the LCD's readout stack and measures the backend-reported preview
  length, not the catalog track's length the compact strips show. Its thumb follows the stored
  position, or the drag in progress while one is held; the thumb and the LCD time readout both
  resolve their position through `WinampPlayer::readout_position`, so an in-progress drag wins in
  both time modes and the readout previews its target time (counting down from it in remaining
  mode). Only a release sends `AudioOutput::seek_to`, exactly once, with the
  dragged position. The backend clamps that absolute seek to the preview length. A successful
  seek records the position optimistically and bumps `position_epoch`, so position and duration
  replies already in flight are dropped; a failed seek is logged and lets the next poll correct
  the thumb. Stop, a new selection, and a Play URL submit clear the length, any drag, and the
  reported position through `reset_position_readout`, so the readout returns to the cleared state
  (`00:00` in elapsed mode for a known track) rather than falling back to a reported position. The strip stays
  blank and keeps its fixed height until the backend reports both a position and a positive preview
  length.
- A number-prefixed artist/title line longer than `MARQUEE_WIDTH` characters is windowed by
  `views::now_playing::marquee_text`, advanced one character per `Message::MarqueeTick` unless a
  mixer flash is counting down, and reset to the start by `TrackSelected`; the window wraps through
  `MARQUEE_SEPARATOR` (`  ***  `), and a line that fits is shown whole and borrowed, never with the
  separator.
- The marquee timer is subscribed while the LCD needs a tick: `WinampPlayer::needs_lcd_tick`
  combines `needs_marquee` (which measures the same number, label, and artist the bar renders),
  `mixer_flash_ticks`, and `fade_out_ticks`, so a line that fits with no flash and no fade leaves the
  timer out (every message makes iced rebuild the whole visible screen, the library panel included
  while it shows), and the OPTIONS menu's `Autoscroll song name: Off` choice leaves it out for a
  too-long line too: `marquee_autoscroll` false short-circuits `needs_marquee` ahead of the measure,
  so the roller coasts to a stop at its last offset instead of resetting, and turning autoscroll
  back on resumes the scroll from there. The autoscroll choice gates only `needs_marquee`; the
  hand-scroll title drag and the LCD tick's mixer-flash and fade-out duties still run. While
  `WinampPlayer::shaded` holds, the shade strip draws no title, so the marquee is left out too; the
  flash and fade-out duties still run, since the fade must stop the transport and the flash keeps
  counting down so its timing does not freeze while the window is rolled up. The choice persists as
  `autoscroll=`; a missing or malformed line falls back to autoscrolling.
- The position poll is subscribed only while there is a position to refresh:
  `WinampPlayer::needs_position_poll` includes it while playback is running, the backend still holds
  a preview (paused, even before its first position reply, so a seek can still move it), or a stored
  position is still shown, and leaves it out for a stopped player, whose view clears its current
  track's readout while stopped so there is nothing to poll. Without the gate, every tick and
  reply would rebuild the whole screen twice a second for an unchanged readout.

**Enforced by.** `views::now_playing_label`, `views::now_playing_artist`, and the id-only
`views::stream_url` in
`src/ui/views/now_playing/text.rs` (re-exported by `src/ui/views/mod.rs`), pure functions over the
known-track index and the current-track id. `WinampPlayer::now_playing_label` and
`WinampPlayer::now_playing_artist` in
`src/ui/player/presentation.rs` resolve against `known_tracks`, so the bar keeps naming a playing
track after
browsing to another album replaced the visible song list. `views::now_playing::now_playing_elapsed`
(through `format_lcd_elapsed` for elapsed mode and `format_lcd_remaining` for remaining mode)
formats the LCD's time readout as chosen by `views::now_playing::TimeDisplay`, while
`views::now_playing::now_playing_time` returns the plain cached total for the compact strips; the
`playback_position` field on `WinampPlayer` stores the reply the `PlaybackPosition` handler
received, which is stamped with `position_epoch`, and `WinampPlayer::readout_position` prefers an
in-progress seek drag over that value so the time readout and the seek thumb share one position
source; `reset_position_readout` bumps that epoch and clears the value on Stop, on a new
selection, and on a Play URL submit. `pending_position_transitions` counts the backend transport
transitions that are still in flight: every transport handler in `src/ui/handlers/playback.rs` that
schedules one begins a transition, and the completion that reports that same transition ends it;
`handlers::play_url::play_url_submitted` begins one for its URL play, ended by its
`play_url_settled` completion; while the count is nonzero the `handlers::playback::preview` poll
handlers issue no query and its reply handlers store no reply. `AppleMusicService::play_track`
stops the backend's previous preview when a selection has no preview URL.
`views::now_playing::indicator::lcd_indicator_strip` draws
`views::now_playing::indicator::LCD_INDICATOR_LABELS` down the LCD's left edge in a fixed-width
column, coloring each letter through `views::now_playing::indicator::indicator_label_color` from
the `views::now_playing::indicator::IndicatorModes` flags `views::view_now_playing` passes
(`options_visible`, `always_on_top`, `file_info_visible`, and `visualizer_visible`); its `O`,
`A`, `I`, and `V` cells publish `Message::ToggleOptions`, `Message::ToggleAlwaysOnTop`,
`Message::ToggleFileInfo`, and
`Message::ToggleVisualizer` through `views::now_playing::indicator::lcd_indicator_message`,
while `D` publishes nothing. `views::now_playing::visualizer::visualizer_bar_heights` scales
and clamps the stored spectrum, and `views::now_playing::visualizer::now_playing_visualizer_row`
draws its `ANALYZER_BINS` one-pixel-wide bars or scope markers inside the row
`views::view_now_playing` places between the title and status rows. The `Spectrum` handler in `src/ui/handlers/playback/preview.rs` stores
the reply under the same epoch and pending-transition guards as the position, format, and duration,
`spectrum_tick` schedules the backend query, and `reset_position_readout` clears the bars on Stop,
a new selection, and a Play URL submit. `ui::subscriptions::subscriptions` subscribes
`spectrum_ticks` only while `WinampPlayer::needs_spectrum_poll` reports that playback is running
and shade mode has not put the bars out of every window's reach (a hidden visualizer still polls,
and so does shade mode while a visualization window is open).
`views::now_playing::now_playing_number` resolves `KnownTrack::number`,
`handlers::playback::track_selected` records the selecting row's 1-based number, and
`views::now_playing::now_playing_row` draws it (separately when the line fits, inside the window
when it scrolls). `views::now_playing::marquee_text` windows an overlong line, and
`WinampPlayer::marquee_offset` carries the advance through `Message::MarqueeTick`. The
`WinampPlayer::time_display` field holds the readout's mode, and
`handlers::playback::toggle_time_display` (routed from `Message::ToggleTimeDisplay`, pressed by the
`MouseArea` wrapping the readout in `now_playing_row` and mapped from the classic `T` key (and
Ctrl+T) by `shortcuts::message_for`) flips it without touching playback state.
`views::now_playing::display_len` and `views::now_playing::needs_marquee` measure the line, and
`ui::subscriptions::subscriptions` subscribes `marquee_ticks` only while that measure exceeds
`MARQUEE_WIDTH`, a volume flash counts down, or a fade-out is running (through
`WinampPlayer::needs_lcd_tick`), and `position_ticks` only while
`WinampPlayer::needs_position_poll` reports a preview whose position can still change.
`audio::PlaybackFormat` carries the preview's sample rate,
channel count, and average bitrate; `audio::preview::DecodedPreview` hands the download's encoded
byte count to `format_for_source` in `src/audio/player/format.rs`, which reads the rate and channels
from the decoded `rodio` source and computes the bitrate through `preview_bitrate_kbps` from the
source's own total duration, and
`views::now_playing::text::format_playback_prefix`/`text::channel_mode_label` format them, and
`views::now_playing::status::CHANNEL_LABELS`/`status::channel_label_color`/`status::now_playing_status_row`
render them in the LCD's status row built by `views::view_now_playing`. The `PlaybackFormat` handler
in `src/ui/handlers/playback/preview.rs` stores the reply beside the position under the same epoch
and pending-transition guards, and `reset_position_readout` clears the format on Stop, a new
selection, and a Play URL submit; `position_tick` queries the position and the finished state on
every tick, and the format and the preview's length only while each is still unknown.
`views::seek_bar::seek_bar_value` resolves the thumb and scale from the position and the
`playback_duration` field, and `views::view_seek_bar` builds the strip: a full-width
`Message::SeekPreviewChanged`/`Message::SeekPreviewReleased` slider when that scale exists, or an
empty fixed-height stand-in otherwise. The `PlaybackDuration` handler stores that reply under the
same epoch and pending-transition guards as the position and format, `seek_preview_changed` stores
the drag without reaching the backend, and `seek_preview_released` calls
`AppleMusicService::seek_output_to`, which forwards to `AudioOutput::seek_to`; the `duration` query
reaches it through `AudioOutput::duration`. `reset_position_readout` clears the duration and the
drag on Stop, a new selection, and a Play URL submit, and `RodioOutput::seek_to`/`duration` query
the worker, whose `RodioPlayer` records the decoded source's length and clamps each absolute seek
to it.

The scrolling timer's stream is built by `ui::subscriptions::ticks::tick_stream` in `src/ui/subscriptions/ticks.rs`, and its
thread starts through `spawn_marquee_thread` in `src/ui/subscriptions/marquee.rs`, which delegates
to `crate::threads::spawn_named`, the fallible `std::thread::Builder::spawn` every worker in the app
uses (the settings writer through `spawn_named_joined`, which returns a handle it joins on drop). `std::thread::spawn` panics when
the OS refuses a thread, and iced builds the subscription's stream on its main thread while it
updates the subscriptions, so a refused timer thread is reported and the title stops scrolling
rather than the panic unwinding the event loop.

**Pinned by.**
- `now_playing_label_resolves_known_track_to_title` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_falls_back_to_id_when_track_not_in_tracks` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_falls_back_to_id_when_tracks_is_empty` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_names_a_url_stream_by_its_url` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_keeps_a_bare_url_prefix_verbatim` (in `src/ui/views/tests/now_playing_text.rs`)
- `stream_url_strips_exactly_one_leading_prefix` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_shows_nothing_with_no_current_track` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_artist_resolves_known_track_to_artist` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_artist_is_empty_when_track_not_in_tracks` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_artist_is_empty_with_no_current_track` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_label_borrows_the_title_and_nothing_literal` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_artist_borrows_the_artist` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_number_resolves_known_track_to_its_cached_prefix` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_time_resolves_known_track_to_cached_label` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_time_returns_the_plain_total_even_with_a_position` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_elapsed_reads_placeholder_zero_or_position` (in `src/ui/views/tests/now_playing_text.rs`)
- `now_playing_elapsed_remaining_counts_down_from_the_total` (in `src/ui/views/tests/now_playing_text.rs`)
- `format_lcd_elapsed_pads_minutes_and_seconds` (in `src/ui/views/tests/now_playing_text.rs`)
- `format_lcd_remaining_prefixes_a_minus_and_pads` (in `src/ui/views/tests/now_playing_text.rs`)
- `toggle_time_display_switches_to_remaining_and_persists` (in `src/ui/tests/panels_tests.rs`)
- `toggle_time_display_with_no_track_keeps_the_placeholder` (in `src/ui/tests/panels_tests.rs`)
- `t_toggles_the_time_display_from_the_keyboard` (in `src/ui/tests/shortcuts_tests.rs`)
- `marquee_text_keeps_a_line_that_fits` (in `src/ui/views/tests/marquee.rs`)
- `marquee_text_windows_from_the_offset` (in `src/ui/views/tests/marquee.rs`)
- `marquee_text_wraps_through_the_separator_to_the_start` (in `src/ui/views/tests/marquee.rs`)
- `marquee_text_counts_characters_not_bytes` (in `src/ui/views/tests/marquee.rs`)
- `display_len_counts_the_number_the_label_the_artist_and_the_separator` (in `src/ui/views/tests/marquee.rs`)
- `needs_marquee_only_for_a_line_too_long_for_the_lcd` (in `src/ui/views/tests/marquee.rs`)
- `overlong_now_playing_line_renders_a_new_window_as_the_offset_advances` (in `src/ui/views/tests/marquee.rs`)
- `now_playing_row_draws_the_number_before_the_artist` (in `src/ui/views/tests/now_playing.rs`)
- `an_overlong_now_playing_line_windows_the_number_with_the_title` (in `src/ui/views/tests/now_playing.rs`)
- `now_playing_row_draws_no_number_when_none_is_known` (in `src/ui/views/tests/now_playing.rs`)
- `now_playing_label_keeps_the_track_name_after_browsing_to_another_album` (in `src/ui/tests/readouts_tests.rs`)
- `window_title_names_the_current_track` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_marks_a_paused_or_stopped_track` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_names_a_stream_by_its_url_in_every_mode` (in `src/ui/tests/window_title_tests.rs`)
- `window_title_names_a_restored_stream_stopped_by_its_url` (in `src/ui/tests/window_title_tests.rs`)
- `now_playing_number_survives_browsing_to_another_album` (in `src/ui/tests/readouts_tests.rs`)
- `track_selected_records_the_selected_rows_number` (in `src/ui/tests/readouts_tests.rs`)
- `replaying_a_track_from_another_row_updates_its_number` (in `src/ui/tests/readouts_tests.rs`)
- `a_replay_after_stop_keeps_the_rows_playlist_number` (in `src/ui/tests/replay_tests.rs`)
- `the_player_knows_when_the_now_playing_line_needs_the_marquee` (in `src/ui/tests/subscriptions_tests.rs`)
- `now_playing_time_shows_the_played_tracks_duration_after_browsing_to_another_album` (in `src/ui/tests/readouts_tests.rs`)
- `now_playing_elapsed_shows_the_position_while_it_is_known` (in `src/ui/tests/readouts_tests.rs`)
- `now_playing_elapsed_previews_the_seek_drag` (in `src/ui/tests/readouts_tests.rs`)
- `pause_keeps_the_stored_elapsed_readout` (in `src/ui/tests/readouts_tests.rs`)
- `a_position_reply_after_a_seek_updates_the_readout` (in `src/ui/tests/readouts_tests.rs`)
- `track_selected_clears_the_elapsed_readout` (in `src/ui/tests/readouts_tests.rs`)
- `stop_clears_the_elapsed_readout` (in `src/ui/tests/readouts_tests.rs`)
- `position_replies_store_and_stale_ones_are_dropped` (in `src/ui/tests/position_poll_tests.rs`)
- `position_poll_waits_for_a_stop_to_reach_the_backend` (in `src/ui/tests/position_poll_tests.rs`)
- `position_poll_waits_for_a_selected_tracks_play_to_settle` (in `src/ui/tests/position_poll_tests.rs`)
- `an_unrelated_transport_completion_keeps_the_poll_waiting` (in `src/ui/tests/position_poll_tests.rs`)
- `position_tick_schedules_a_query` (in `src/ui/tests/position_tick_tests.rs`)
- `position_tick_skips_the_format_and_length_once_both_are_known` (in `src/ui/tests/position_tick_tests.rs`)
- `position_tick_queries_only_the_missing_value` (in `src/ui/tests/position_tick_tests.rs`)
- `position_tick_stream_emits_position_ticks` (in `src/ui/tests/subscriptions_tests.rs`)
- `a_refused_position_thread_ends_the_tick_stream_instead_of_panicking` (in `src/ui/tests/timer_thread_tests.rs`)
- `a_refused_position_thread_reports_the_cause_and_the_loss` (in `src/ui/tests/timer_thread_tests.rs`)
- `the_position_thread_is_named_nostalgia_position_poll` (in `src/ui/tests/timer_thread_tests.rs`)
- `the_position_timer_runs_only_while_there_is_a_position_to_refresh` (in `src/ui/tests/subscriptions_tests.rs`)
- `a_paused_preview_needs_the_position_poll_before_its_first_reply` (in `src/ui/tests/readouts_tests.rs`)
- `play_track_without_a_preview_url_stops_the_previous_preview` (in `src/apple_music/tests/play_track.rs`)
- `position_query_reports_none_when_nothing_is_loaded` (in `src/audio/tests/preview_queries.rs`)
- `a_seek_is_reflected_by_the_next_position_query` (in `src/audio/tests/preview_queries.rs`)
- `a_pause_keeps_the_loaded_player_reporting_its_position` (in `src/audio/tests/preview_queries.rs`)
- `format_for_source_reads_sample_rate_and_channels` (in `src/audio/tests/sources.rs`)
- `preview_bitrate_kbps_computes_encoded_bits_over_the_preview_length` (in `src/audio/tests/sources.rs`)
- `preview_bitrate_kbps_rounds_to_the_nearest_kilobit_and_rejects_overflow` (in `src/audio/tests/sources.rs`)
- `playback_format_query_returns_the_loaded_players_format` (in `src/audio/tests/preview_queries.rs`)
- `playback_format_query_reports_none_when_nothing_is_loaded` (in `src/audio/tests/preview_queries.rs`)
- `rodio_output_asks_the_worker_for_its_format` (in `src/audio/tests/rodio_output.rs`)
- `silent_output_reports_no_playback_format` (in `src/audio/tests/rodio_output.rs`)
- `playback_format_forwards_the_audio_output_format` (in `src/apple_music/tests/audio_forwarding.rs`)
- `format_playback_prefix_formats_khz_and_bitrate` (in `src/ui/views/tests/now_playing.rs`)
- `channel_mode_label_names_the_reported_channels` (in `src/ui/views/tests/lcd_display.rs`)
- `channel_label_color_lights_only_the_reported_mode` (in `src/ui/views/tests/lcd_display.rs`)
- `now_playing_status_row_lights_the_reported_channel_mode` (in `src/ui/views/tests/lcd_display.rs`)
- `lcd_indicator_strip_draws_each_label_in_order_at_a_fixed_width` (in `src/ui/views/tests/lcd_display.rs`)
- `indicator_label_color_lights_only_the_active_mode` (in `src/ui/views/tests/lcd_display.rs`)
- `lcd_indicator_strip_lights_the_active_letters_and_dims_the_rest` (in `src/ui/views/tests/lcd_display.rs`)
- `now_playing_content_draws_the_indicator_strip_beside_the_title` (in `src/ui/views/tests/now_playing.rs`)
- `seek_bar_value_clamps_the_thumb_and_hides_without_a_length` (in `src/ui/views/tests/lcd_display.rs`)
- `view_seek_bar_constructs_with_and_without_a_length` (in `src/ui/views/tests/lcd_display.rs`)
- `playback_duration_reply_stores_the_loaded_previews_length` (in `src/ui/tests/readouts_tests.rs`)
- `playback_duration_reply_with_a_stale_epoch_or_a_pending_transition_is_dropped` (in `src/ui/tests/readouts_tests.rs`)
- `stop_and_track_selection_clear_the_playback_duration` (in `src/ui/tests/browse_tests.rs`)
- `seek_preview_changed_tracks_the_drag_without_touching_the_backend` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_preview_released_seeks_once_to_the_dragged_position` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_preview_released_without_a_drag_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_preview_released_invalidates_an_in_flight_position_reply` (in `src/ui/tests/seek_preview_tests.rs`)
- `seek_preview_released_backend_failure_leaves_the_position_alone` (in `src/ui/tests/seek_preview_tests.rs`)
- `position_tick_queries_position_and_duration` (in `src/ui/tests/position_tick_tests.rs`)
- `playback_duration_forwards_the_audio_output_duration` (in `src/apple_music/tests/audio_forwarding.rs`)
- `seek_output_to_forwards_an_absolute_position` (in `src/apple_music/tests/audio_forwarding.rs`)
- `seek_output_to_propagates_an_audio_backend_failure` (in `src/apple_music/tests/audio_forwarding.rs`)
- `silent_output_reports_no_playback_duration` (in `src/audio/tests/rodio_output.rs`)
- `duration_for_source_reads_a_samples_buffers_length` (in `src/audio/tests/seeking.rs`)
- `clamp_seek_clamps_to_the_preview_length_and_passes_through_without_one` (in `src/audio/tests/seeking.rs`)
- `rodio_output_asks_the_worker_for_its_duration` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_reports_none_when_the_duration_reply_times_out` (in `src/audio/tests/rodio_output.rs`)
- `seek_to_command_reaches_the_loaded_player` (in `src/audio/tests/preview_queries.rs`)
- `duration_query_returns_the_loaded_players_duration` (in `src/audio/tests/preview_queries.rs`)
- `duration_query_reports_none_when_nothing_is_loaded` (in `src/audio/tests/preview_queries.rs`)
- `playback_format_reply_stores_the_loaded_previews_format` (in `src/ui/tests/readouts_tests.rs`)
- `playback_format_reply_with_a_stale_epoch_or_a_pending_transition_is_dropped` (in `src/ui/tests/readouts_tests.rs`)
- `stop_clears_the_playback_format_while_pause_keeps_it` (in `src/ui/tests/readouts_tests.rs`)
- `track_selected_clears_the_playback_format` (in `src/ui/tests/readouts_tests.rs`)
- `position_tick_queries_position_and_format` (in `src/ui/tests/position_tick_tests.rs`)
- `marquee_tick_advances_the_offset` (in `src/ui/tests/subscriptions_tests.rs`)
- `marquee_ticks_keep_ticking_when_the_receiver_falls_behind` (in `src/ui/tests/subscriptions_tests.rs`)
- `visualizer_bar_heights_scale_and_clamp_the_reported_bands` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_bar_heights_maps_a_nan_band_to_empty` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_bar_segments_ramp_from_dark_green_to_orange` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_keeps_its_height_without_a_spectrum` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_draws_one_pixel_wide_column_per_bin` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_paints_its_ramp_from_green_to_orange` (in `src/ui/views/tests/visualizer.rs`)
- `scope_marker_top_maps_samples_around_the_midline` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_scope_draws_the_waveform_columns` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_off_draws_nothing` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_row_press_publishes_the_mode_cycle` (in `src/ui/views/tests/visualizer.rs`)
- `spectrum_reply_stores_the_bars_and_lets_a_quieter_band_fall` (in `src/ui/tests/spectrum_tests.rs`)
- `spectrum_reply_with_a_stale_epoch_or_a_pending_transition_is_dropped` (in `src/ui/tests/spectrum_tests.rs`)
- `stop_clears_the_spectrum_while_pause_keeps_it` (in `src/ui/tests/spectrum_tests.rs`)
- `spectrum_tick_queries_spectrum_and_carries_the_epoch` (in `src/ui/tests/subscriptions_tests.rs`)
- `the_spectrum_timer_runs_only_while_playback_runs` (in `src/ui/tests/subscriptions_tests.rs`)
- `a_refused_spectrum_thread_ends_the_tick_stream_instead_of_panicking` (in `src/ui/tests/timer_thread_tests.rs`)
- `a_refused_spectrum_thread_reports_the_cause_and_the_loss` (in `src/ui/tests/timer_thread_tests.rs`)
- `the_spectrum_thread_is_named_nostalgia_spectrum_poll` (in `src/ui/tests/timer_thread_tests.rs`)
- `playback_spectrum_forwards_the_audio_output_spectrum` (in `src/apple_music/tests/audio_forwarding.rs`)
- `the_marquee_timer_runs_only_while_the_lcd_needs_a_tick` (in `src/ui/tests/subscriptions_tests.rs`)
- `shading_leaves_the_marquee_out_while_a_fade_still_counts_down` (in `src/ui/tests/subscriptions_tests.rs`)
- `track_selected_resets_the_marquee_offset` (in `src/ui/tests/subscriptions_tests.rs`)
- `a_refused_marquee_thread_ends_the_tick_stream_instead_of_panicking` (in `src/ui/tests/timer_thread_tests.rs`)
- `a_refused_marquee_thread_reports_the_cause_and_the_loss` (in `src/ui/tests/timer_thread_tests.rs`)
- `the_marquee_thread_is_named_nostalgia_marquee` (in `src/ui/tests/timer_thread_tests.rs`)
- `dropping_the_receiver_ends_the_tick_thread` (in `src/ui/subscriptions/ticks.rs`)

**History.** Reconstructed from "Now Playing bar shows the track id instead of the song title" in
`BUGS-FIXED.md`.

## Window shade

**Guarantee.** Rolling the window up into shade mode keeps playback controllable:

- Ctrl+W (Control, with optional Shift, and without Alt or Logo) publishes
  `Message::ToggleWindowShade`, the same message as the shade button; plain W stays unbound.
  Pinned by `message_for_maps_ctrl_w_to_toggle_window_shade` and
  `ctrl_w_rolls_the_window_up_and_back`.

- A launch whose settings say the window was shaded opens rolled up: `adopt_saved_settings`
  restores `WinampPlayer::shaded` before the first view, so the root draws the shade bar;
  once `WindowIdResolved` lands, `window_id_resolved` schedules `iced::window::size`
  (batched with a saved always-on-top level when both apply), and `WindowShadeMeasured` stores
  the launch size before resizing to `SHADED_HEIGHT`, so the first unshade restores it. An
  unshaded launch schedules no measurement, and the size itself stays
  unpersisted.

- Shade mode builds exactly the title bar's single 14px shade bar, and the window is resized to
  that same height (`SHADED_HEIGHT = TITLE_BAR_HEIGHT + 2.0`: the bar row plus the root view's two
  1px window-edge rings). The bar reuses the title bar's own chrome row — no second strip row —
  and normal mode builds no shade bar.
- The bar shows Previous, Play, Pause, Stop, Next, the elapsed-over-total time readout, a seek
  slider while a preview position and length are known, and a volume slider, sharing the row with
  the `M`, shade, minimize, and close buttons. Its five buttons
  emit the same messages as their full transport-row twins
  (`Message::PreviousButton`, `Message::Play`, `Message::Pause`, `Message::StopButton`,
  `Message::NextButton`), each pinned to a fixed width so the row cannot reflow. The strip builds
  them from the shared compact row's `mini_transport_controls`, which projects the full row's
  `transport_glyphs` spec, so the shade bar, the library footer, and the full row share the
  same glyphs, order, widths, and messages (the bar draws them at the title bar buttons' 8px
  size so they fit the 12px row); the row is playback-independent and always draws both `▶` and
  `II`. Without a seek slider a blank drag-region filler defines the chrome a double-click
  restores from, and the volume slider sits left of the window buttons, pinned by
  `views::shade::SHADE_VOLUME_RIGHT_INSET`.
- The time readout joins the same `WinampPlayer::now_playing_elapsed` and
  `WinampPlayer::now_playing_time` strings the Now Playing bar draws as `<elapsed>/<total>`, so
  the elapsed/remaining choice and the track's total carry into shade mode. When the total is the
  `--:--` placeholder the readout is just the elapsed string, never `--:--/--:--`. The volume
  slider writes `Message::VolumeChange` and reads the shared volume.
- While the backend reports both a playback position and a non-zero preview length, the bar
  draws a seek slider between the time readout and the volume slider, over that preview length
  rather than the catalog track's length, with its thumb clamped into `0..=length`. It comes from
  `views::seek_bar::seek_slider`, the same constructor the Now Playing bar uses, so it emits only
  `Message::SeekPreviewChanged` while dragging and `Message::SeekPreviewReleased` on release: the
  Now Playing bar's backend seek path. The slider rides inside the bar's drag region, so a
  pressed slider captures the drag and never moves the window or restores the window. A held
  drag previews through the shaded readout because the caller resolves the time string through
  `WinampPlayer::readout_position`. With no position, no length, or a zero length, no seek
  slider is drawn. The library footer builds no seek slider.
- While playing or paused, the time readout is a click target that publishes
  `Message::ToggleTimeDisplay`, flipping the same `WinampPlayer::time_display` mode the LCD uses;
  while stopped a single press publishes nothing and a double-click publishes only the no-op
  `Message::Ignored`, so a stopped press cannot silently switch the persisted mode. Because shade
  mode builds no LCD, this is the only time toggle available there. The shared row applies the
  LCD's own `views::now_playing::elapsed_readout_clickable` guard rather than a second rule.
- A double-click on the bar's blank chrome (its drag region) publishes the same
  `Message::ToggleWindowShade` as the shade button, restoring the window through
  `handlers::window::toggle_window_shade`; a single click publishes `Message::WindowDragged` and
  moves the window, like the title bar's drag region. The bar's five buttons, `M`, time readout,
  seek slider, and volume slider keep their own presses, drags, toggles, and wheel behavior
  because `MouseArea` forwards events to its content first and stops when the content captures
  them; the inert stopped readout swallows the double-click through its own no-op handler instead
  of restoring.
- Opening the About panel while shaded restores the window first through the same
  `handlers::window::toggle_window_shade`, so the shade tree stays the single shade bar and
  never draws the panel.

**Enforced by.** `views::shade::view_shade_strip` builds the title bar's own 12px chrome row
(`views::title_bar::title_bar_glyph_button`s on `style::title_bar_style` behind
`bevel::raised_panel`) with the shared compact spec's controls,
`views::shade::shade_drag_region`'s `MouseArea::on_press(Message::WindowDragged)` and
`on_double_click(Message::ToggleWindowShade)` carrying the seek slider inside itself;
`views::mini_transport::mini_transport_controls` projects
`views::transport::transport_glyphs` into the
compact buttons; `views::mini_transport::mini_transport_readout` joins the elapsed and total
strings and keeps a single time string when the total is unknown;
`views::shade` tags its seek container `views::mini_transport::MINI_SEEK_ID` and builds the
slider from `views::seek_bar::seek_slider`, which returns `None` unless
`views::seek_bar::seek_bar_value` resolves a position and non-zero length; the shared
`views::mini_transport::mini_transport_row_with_optional_seek` wraps the library footer's readout
in a `MouseArea::on_press(Message::ToggleTimeDisplay)` only when
`views::now_playing::elapsed_readout_clickable` holds for its mode, and wraps a stopped readout
in `MouseArea::on_double_click(Message::Ignored)` so its press cannot reach a restore with a
no-op (the shade bar's `views::shade::shade_readout` applies the same pair);
`views::mini_transport::mini_volume_spec` fixes the slider's shared range
and `Message::VolumeChange`; `views::mini_transport::MINI_TRANSPORT_HEIGHT` owns the library
footer's height, and `views::shade::SHADED_HEIGHT` is the title bar row plus the two window-edge
rings; `handlers::window::resize_to_shade` resizes to `handlers::window::shade_target_size`,
which reads `SHADED_HEIGHT`; `handlers::window::window_id_resolved` additionally schedules the
launch-size query for a restored shade and batches it with the saved always-on-top level when
both apply. `views::view_shade_strip` is re-exported by `src/ui/views/mod.rs`.

**Pinned by.**
- `transport_controls_draw_play_and_pause_in_every_playback_state` (in `src/ui/views/tests/shade.rs`)
- `shade_controls_map_to_transport_messages_and_keep_fixed_widths` (in `src/ui/views/tests/shade.rs`)
- `main_transport_and_shade_strip_share_glyphs_order_and_widths` (in `src/ui/views/tests/shade.rs`)
- `shade_height_pins_the_rolled_up_window` (in `src/ui/views/tests/shade.rs`)
- `shade_volume_slider_spec_matches_the_shared_volume_range_and_message` (in `src/ui/views/tests/shade.rs`)
- `shade_strip_draws_the_time_readout_and_puts_the_volume_slider_at_the_right_edge` (in `src/ui/views/tests/shade.rs`)
- `shade_strip_shows_a_seek_slider_only_when_position_and_length_are_known` (in `src/ui/views/tests/shade.rs`)
- `shade_strip_double_click_restores_the_window` (in `src/ui/views/tests/shade.rs`)
- `shade_strip_double_clicks_on_controls_do_not_restore_the_window` (in `src/ui/views/tests/shade.rs`)
- `shade_strip_single_press_moves_the_window` (in `src/ui/views/tests/shade.rs`)
- `mini_transport_readout_appends_the_known_total` (in `src/ui/views/tests/shade.rs`)
- `compact_readout_toggles_time_display_only_while_not_stopped` (in `src/ui/views/tests/shade.rs`)
- `view_shade_strip_keeps_its_fixed_height_in_both_playback_states` (in `src/ui/views/tests/shade.rs`)
- `shaded_root_view_is_the_title_bar_plus_the_strip` (in `src/ui/tests/shade_tests.rs`)
- `shade_strip_draws_only_while_shaded` (in `src/ui/tests/shade_tests.rs`)
- `shade_root_readout_previews_the_seek_drag` (in `src/ui/tests/shade_tests.rs`)
- `shade_target_size_is_the_title_bar_plus_the_strip` (in `src/ui/tests/shade_tests.rs`)
- `title_bar_height_pins_the_shade_strip` (in `src/ui/tests/shade_tests.rs`)
- `root_view_footer_shows_elapsed_over_total` (in `src/ui/tests/root_view_border_footer_tests.rs`)
- `window_id_resolved_measures_a_restored_shade` (in `src/ui/tests/window_shade_tests.rs`)
- `window_id_resolved_batches_a_saved_level_with_a_restored_shade_measurement` (in `src/ui/tests/window_shade_tests.rs`)
- `toggle_window_shade_reaches_the_saved_snapshot` (in `src/ui/tests/toggle_persist_tests.rs`)
- `saved_shade_is_restored_on_boot` (in `src/ui/tests/toggle_persist_tests.rs`)

**History.** Added with the window-shade transport strip; the earlier shade mode built the title
bar alone. The strip's controls now come from the shared compact row the library footer uses; the
shade strip additionally draws the Now Playing bar's seek slider from `seek_bar::seek_slider`.
A double-click on the strip now restores the window, matching the title bar's double-click. Opening
About now restores the window first, so the panel never draws in shade mode (2026-10-24). A saved
shade mode now restores at boot: the rolled-up tree draws from the first view, the launch size is
measured once the window id resolves, and the first unshade restores it (2026-10-26). The
separate strip row is gone: the shade view is now the title bar's own 12px row with the compact
controls on it, so the whole rolled-up window is the base skin's 14px bar (the fix for the
"rolled-up shade strip renders 52 px tall" bug), and the bar's drag region now moves the window
like the title bar's (2026-10-30, bugfix role).

## About panel

**Guarantee.** The app bar's leftmost `M` button opens a transient, unpersisted About panel:

- `views::view_title_bar` draws `M` in the left slot and publishes `Message::ToggleAbout` on a
  press. The LCD strip's `A` keeps publishing `Message::ToggleAlwaysOnTop`; the title bar no longer
  has an always-on-top control.
- `shortcuts::classic::shortcut` maps Ctrl+F1 (Control with optional Shift, no Alt or Logo) to
  `Message::ToggleAbout`, so About has a keyboard route like the `M` button; Ctrl+Alt+F1 and
  Ctrl+Logo+F1 stay unbound.
- `handlers::window::toggle_about` flips `WinampPlayer::about_visible`. Opening it while
  `WinampPlayer::shaded` holds first calls `toggle_window_shade` and returns that task, so the
  window restores before the panel draws; the flag is layout-only and not persisted.
- While the flag holds outside shade mode, `views::view_about_overlay` stacks the panel over the
  otherwise unchanged normal-mode base: `views::about::ABOUT_VERSION` (a `v`-prefixed
  `CARGO_PKG_VERSION`), `ABOUT NOSTALGIA`, the mockup tagline, the active library source from
  `views::about::library_source_label`, and a `Close` button. The heading is the shared tape-gold
  `views::modal::panel_heading` and the panel's content starts from the shared
  `views::modal::panel_column` the modal panels open with, while the Options
  menu, the Sort panel, and the browse context menu build their own column
  around the heading. The label reads
  `Library: Apple Music` when the service has a stored session and `Library: Sample library`
  otherwise, and the overlay assembly in `src/ui/screen/overlay.rs` passes the current
  `AppleMusicService::session()` result on every rebuild, so a sign-in that lands while the panel is
  open updates it without a new message or stored UI state. `Close` and the full-window backdrop
  each publish one `Message::ToggleAbout`; a press on the panel's own chrome publishes
  `Message::Ignored` and leaves it open. The shade branch never draws the panel.
- A plain or Shift-held Escape press also closes it (see `## Transient panel dismissal`).

**Enforced by.** `views::title_bar::view_title_bar`, `views::about::view_about_overlay` and
`views::about::library_source_label` (over `views::modal::modal_overlay`, with the heading from
`views::modal::panel_heading`), the `AppleMusicService::session()` read in the overlay assembly in
`src/ui/screen/overlay.rs`, `Message::ToggleAbout`, `handlers::window::toggle_about`,
`WinampPlayer::about_visible`, and the overlay selection in `src/ui/screen/overlay.rs`, which wraps
the base tree only while `about_visible && !shaded` holds.

**Pinned by.**
- `title_bar_m_button_publishes_toggle_about` (in `src/ui/views/tests/chrome.rs`)
- `about_overlay_draws_the_name_version_tagline_and_library_source` (in `src/ui/views/tests/chrome.rs`)
- `about_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome` (in `src/ui/views/tests/chrome.rs`)
- `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (in `src/ui/views/tests/chrome.rs`)
- `library_source_label_names_the_signed_in_and_sample_libraries` (in `src/ui/views/about.rs`)
- `message_for_maps_ctrl_f1_to_about` (in `src/ui/shortcuts/tests.rs`)
- `toggle_about_shows_and_hides_the_panel_without_touching_playback` (in `src/ui/tests/window_tests.rs`)
- `toggle_about_while_shaded_restores_the_window_first` (in `src/ui/tests/window_tests.rs`)
- `view_constructs_over_the_apps_full_input_space` (in `src/ui/tests/screen_tests.rs`)
- `view_constructs_when_the_window_is_shaded` (in `src/ui/tests/shade_tests.rs`)
- `about_panel_names_the_active_library_source` (in `src/ui/tests/screen_tests.rs`)
- `title_bar_constructs_for_both_about_states` (in `src/ui/tests/screen_tests.rs`)
- `the_escape_listener_runs_only_while_a_transient_panel_is_open` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_key_message_maps_escape_but_not_its_chords_or_other_keys` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)

**History.** Added the library-source line (2026-10-26): it reads the service's current session on
each rebuild rather than caching the source in UI state.

## Options panel

**Guarantee.** The LCD strip's `O`, the transport row's `≡` button, and a right-press on the player
panels or shade strip (not the library) open a transient, unpersisted options menu listing the app's
existing on/off choices plus the Stop with fadeout row, the Manual playlist advance row, the 10
songs back, 10 songs forward, Back 5 seconds, Fwd 5 seconds, Start of list and End of list rows, the
Jump to time, Jump to file, Play URL, Bookmarks, Preferences, Playlist window, File info, Add to list, Export list, Import list, About, and Close:

- Alt+O (without Control, Shift, or Logo) toggles the menu, as does a right-press on the player
  panels (`MouseArea::on_right_press(Message::ToggleOptions)`, attached in normal mode only while no
  transient panel is open, so the right-press never opens the menu behind another panel's back; the
  shade strip always carries it because shade mode never draws a panel); with the menu drawn the base
  is ignored, so a second right-press does nothing. Opening resets the layout-only
  `options_selected` index to zero. Up/Down clamp the highlight to the first/last row; Enter invokes
  the highlighted row through its existing mouse handler. Closed-menu navigation messages do
  nothing. The selected row uses blue `theme::row_highlight()` and white `theme::playing_row_text()`
  in each button status; unselected rows retain chrome styling. The root `OptionsShortcut` wrapper
  keeps Alt+O from reaching focused inputs, preserving the search query before the subscription
  toggles the menu. Alt+O receives captured key events with the menu open or closed, as does menu
  navigation while open; messages from the covered base are discarded, so a focused search box
  cannot submit behind the menu.
- Ctrl+P (Control held, without Shift, Alt, or Logo) is the `Preferences...` row's keyboard route:
  it publishes `Message::TogglePreferences`, so it opens and closes the panel exactly like the row
  (restoring a shaded window before it opens). Ctrl+Shift+P, Alt+P, Logo+P, Ctrl+Alt+P, Ctrl+Logo+P,
  and plain P leave the panel untouched.
- `handlers::window::toggle_options` flips `WinampPlayer::options_visible`. Opening it first calls
  `close_transient_panels`, and while `WinampPlayer::shaded` holds it first calls
  `toggle_window_shade`, so the window restores before the menu draws. The flag is layout-only and
  not persisted; the menu adds no setting.
- `views::view_options_overlay` stacks an `OPTIONS` panel over the otherwise unchanged normal-mode
  base through `views::modal::modal_overlay`, its heading drawn by the shared
  `views::modal::panel_heading` (the menu keeps its own tighter row spacing, so it builds its own
  `Column` around that heading). Its rows are `Always on Top: On/Off`, `Time: Remaining/Elapsed`,
  `Autoscroll song name: On/Off`, `Visualizer: Shown/Hidden`, `Visualization window: Shown/Hidden`,
  `Playlist window: Shown/Hidden`, `Equalizer: Shown/Hidden`, `Library: Shown/Hidden`,
  `Stop with fadeout`, `Stop after current: On/Off`, `Repeat: On/Off`, `Shuffle: On/Off`,
  `Manual playlist advance: On/Off`, `10 songs back`, `10 songs forward`, `Back 5 seconds`,
  `Fwd 5 seconds`, `Start of list`, `End of list`, `Jump to time`, `Jump to file`, `Play URL...`,
  `Bookmarks...`, `Preferences...`, `File info`, `Add to list`, `Export list...`, `Import list...`, `About Nostalgia`, and `Close`,
  with the labels
  resolved from the passed current state on every rebuild (the Stop with fadeout, Back 5 seconds,
  Fwd 5 seconds, Start of list, End of list, Play URL, Bookmarks, and Preferences labels are fixed).
  Each choice row publishes `Message::OptionsChoice(..)`; the Play URL row publishes
  `Message::TogglePlayUrl`, the Bookmarks row publishes `Message::ToggleBookmarks`, the Preferences
  row publishes `Message::TogglePreferences`, the Export list row publishes
  `Message::ToggleExportList`, the Import list row publishes
  `Message::ToggleImportList`, and the About row publishes `Message::ToggleAbout`;
  `Close`, the full-window backdrop, and Escape close the menu.
- `screen::view` stacks the modal overlays outside the `Length::Shrink` container that carries
  the window-edge border, so the menu's `Stack` fills the whole main window even while the base
  content is shorter than it: with the equalizer hidden the base ends far above the window bottom,
  and the menu must still draw every row through `Close` inside 1024×768 (the menu has no
  scrollbar, so a panel laid out to the content height would lose its last ten rows). The same
  layering keeps the shade bar at `SHADED_HEIGHT` because `screen::overlay::apply_overlays`
  returns the base untouched while `WinampPlayer::shaded` holds.
- `handlers::window::options_choice` clears `options_visible` first, then dispatches to the existing
  `toggle_always_on_top`, `handlers::playback::toggle_time_display`, `Message::ToggleAutoscroll`
  (re-dispatched through `update`, because the OPTIONS menu row is that toggle's only publisher),
  `handlers::playback::toggle_visualizer`, `Message::ToggleVisualizationWindow` (re-dispatched
  through `update` for the same reason), `Message::TogglePlaylistWindow` (re-dispatched through
  `update` for the same reason), `handlers::window::toggle_equalizer_panel`, or
  `handlers::window::toggle_library_panel`, `handlers::playback::fade::fade_out_and_stop`,
  `handlers::playback::toggle_stop_after_current`, `handlers::playback::toggle_repeat`,
  `handlers::playback::toggle_shuffle`, `handlers::playback::toggle_manual_advance`,
  `handlers::playback::stepping::jump_ten_tracks` (back or forward, pinned by
  `options_ten_song_rows_jump_like_the_keypad`), `handlers::mixer::seek_backward` and
  `handlers::mixer::seek_forward` (the arrows' five-second step, pinned by
  `options_back_and_fwd_seconds_rows_seek_like_the_arrows`),
  `handlers::playback::stepping::jump_to_edge_track` (first or last song, pinned by
  `options_start_and_end_of_list_rows_jump_like_the_keys`), `handlers::jump::toggle_jump_time`,
  `handlers::jump::toggle_jump_file`, `handlers::window::toggle_file_info` (pinned by
  `options_file_info_row_opens_the_panel_or_just_closes`), or
  `handlers::save_list::open_current_track_add_to_list` (pinned by
  `options_add_to_list_opens_the_panel_for_the_current_track`) and returns its task, so each row's
  non-menu behavior is exactly that toggle's. The Add to list row opens the `ADD TO LIST` panel
  carrying the current track (`AppState::current_track`, whether playing, paused, or restored
  stopped) rather than the browse selection; it is a no-op that still closes the menu with no saved
  list, with no current track, or when the current track is a synthetic `url:` stream (pinned by
  `options_add_to_list_is_a_noop_without_a_current_track_a_url_track_or_a_saved_list`).
- `handlers::window::options_activate` invokes the highlighted row through the same message its
  mouse button publishes: an `OptionsChoice` goes through `options_choice`, and a row message that
  is not an `OptionsChoice` (`TogglePlayUrl`, `ToggleBookmarks`, `TogglePreferences`,
  `ToggleAbout`, or `ToggleOptions`) is re-dispatched through `update`, so keyboard activation cannot silently skip a
  row whose message is not an `OptionsChoice` (pinned by
  `options_activate_on_play_url_opens_the_panel_and_closes_the_menu`).
- The overlay assembly in `src/ui/screen/overlay.rs` wraps the base tree only while
  `options_visible && !shaded` holds and passes the current always-on-top, elapsed/remaining,
  autoscroll, visualizer, visualization-window, playlist-window, equalizer panel, library panel,
  stop-after-current, repeat, shuffle, and manual-advance state (repeat, shuffle, and manual advance
  read from the shared state) through `views::OptionsState`; the shade branch never draws it.
- The menu's 28 rows use a compact pitch (`OPTIONS_ROW_SPACING = 1.0` between rows and
  `OPTIONS_ROW_PADDING = [2.0, 10.0]` on every row button) so every label from `OPTIONS` through
  `Close` draws fully inside the default 1024×768 main window with nonzero height instead of the
  lower rows being squeezed away, pinned by `options_overlay_fits_every_row_in_the_main_window`.
- A plain or Shift-held Escape press also closes it (see `## Transient panel dismissal`).

**Enforced by.** `views::options::view_options_overlay`, its label helpers (including
`playlist_window_label`) and row-pitch constants, and `Message::ToggleOptions` and
`Message::OptionsChoice`; `handlers::window::toggle_options` and `handlers::window::options_choice`;
`WinampPlayer::options_visible`; the LCD strip's `O` mapping and the transport row's
`options_button`; the two `on_right_press` wrappers in `src/ui/screen/normal.rs` and
`src/ui/screen/shade.rs` — the normal wrapper guarded by `transient_panel_open`, the shade wrapper
unconditional because shade mode draws no panel — and the overlay assembly in
`src/ui/screen/overlay.rs`. `OptionsRow::ALL` and `OptionsRow::message` share row order and
messages; `options_row_label` and `options_row_style` draw them.
`handlers::playback::toggle_autoscroll` flips `WinampPlayer::marquee_autoscroll`. `options_shortcut`
and `message_for_options_with` map the keys; `options_selection_up`, `options_selection_down`, and
`options_activate` handle navigation. The subscription chooses Jump to File first, then the
`options_open` mapper, then normal shortcuts.

**Pinned by.**
- `an_alt_o_press_stops_at_the_wrapper_and_its_release_is_forwarded` (in `src/ui/screen/options_shortcut.rs`)
- `a_press_mapping_to_a_non_options_message_is_forwarded` (in `src/ui/screen/options_shortcut.rs`)
- `options_shortcut_maps_alt_o_and_rejects_other_chords` (in `src/ui/shortcuts/tests.rs`)
- `alt_o_routes_captured_text_with_options_open_or_closed` (in `src/ui/tests/subscriptions_tests.rs`)
- `options_navigation_routes_captured_search_keys_without_submitting` (in `src/ui/tests/subscriptions_tests.rs`)
- `message_for_options_maps_up_down_enter_and_falls_back` (in `src/ui/shortcuts/tests.rs`)
- `options_rows_map_to_mouse_messages_in_draw_order` (in `src/ui/message/options/tests.rs`)
- `options_row_style_highlights_selection_in_each_status` (in `src/ui/views/options.rs`)
- `autoscroll_label_mirrors_the_flag` (in `src/ui/views/options.rs`)
- `toggle_autoscroll_flips_the_flag_and_gates_needs_marquee` (in `src/ui/tests/panels_tests.rs`)
- `options_stop_with_fadeout_row_fades_or_stops_and_closes` (in `src/ui/tests/fade_tests.rs`)
- `options_back_and_fwd_seconds_rows_seek_like_the_arrows` (in `src/ui/tests/seek_message_tests.rs`)
- `options_jump_rows_open_their_panels_or_just_close` (in `src/ui/tests/jump_tests.rs`)
- `options_file_info_row_opens_the_panel_or_just_closes` (in `src/ui/tests/window_tests.rs`)
- `options_keyboard_selection_clamps_and_activates_each_row` (in `src/ui/tests/options_menu_tests.rs`)
- `options_activate_on_play_url_opens_the_panel_and_closes_the_menu` (in `src/ui/tests/options_menu_tests.rs`)
- `options_choice_applies_each_toggle_and_closes_the_panel` (in `src/ui/tests/options_menu_tests.rs`)
- `options_overlay_draws_each_row_with_its_state` (in `src/ui/views/tests/options.rs`)
- `options_overlay_highlights_only_the_selected_row` (in `src/ui/views/tests/options.rs`)
- `options_overlay_fits_every_row_in_the_main_window` (in `src/ui/views/tests/options.rs`)
- `playlist_window_label_mirrors_the_window_state` (in `src/ui/views/options.rs`)
- `options_playlist_window_row_opens_and_closes_the_window` (in `src/ui/tests/options_menu_tests.rs`)
- `options_playlist_row_hides_the_window_during_the_close_confirmation` (in `src/ui/tests/options_menu_tests.rs`)
- `options_overlay_publishes_each_choice_and_closes_from_close_and_backdrop` (in `src/ui/views/tests/options.rs`)
- `options_add_to_list_opens_the_panel_for_the_current_track` (in `src/ui/tests/add_to_list_tests.rs`)
- `options_add_to_list_is_a_noop_without_a_current_track_a_url_track_or_a_saved_list` (in `src/ui/tests/add_to_list_tests.rs`)
- `transport_options_button_publishes_toggle_options` (in `src/ui/views/tests/chrome.rs`)
- `stop_after_current_label_mirrors_the_flag` (in `src/ui/views/options.rs`)
- `manual_advance_label_mirrors_the_flag` (in `src/ui/views/options.rs`)
- `repeat_and_shuffle_labels_mirror_their_flags` (in `src/ui/views/options.rs`)
- `options_repeat_and_shuffle_toggle_shared_state_and_close_the_panel` (in `src/ui/tests/options_menu_tests.rs`)
- `options_stop_after_current_toggles_the_flag_and_closes_the_panel` (in `src/ui/tests/options_menu_tests.rs`)
- `options_manual_advance_toggles_the_flag_and_closes_the_panel` (in `src/ui/tests/options_menu_tests.rs`)
- `lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert` (in `src/ui/views/tests/lcd_display.rs`)
- `indicator_label_color_lights_only_the_active_mode` (in `src/ui/views/tests/lcd_display.rs`)
- `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i` (in `src/ui/views/tests/lcd_display.rs`)
- `toggle_options_opens_and_closes_and_excludes_each_other_panel` (in `src/ui/tests/options_menu_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)
- `toggle_options_while_shaded_restores_the_window_first` (in `src/ui/tests/window_tests.rs`)
- `right_press_on_the_player_panels_toggles_options` (in `src/ui/tests/options_menu_tests.rs`)
- `right_press_on_the_library_does_not_toggle_options` (in `src/ui/tests/options_menu_tests.rs`)
- `right_press_behind_an_open_panel_does_not_open_options` (in `src/ui/tests/options_menu_tests.rs`)
- `right_press_on_the_shade_strip_toggles_options` (in `src/ui/tests/options_menu_tests.rs`)
- `right_press_on_the_shade_strip_opens_options_with_a_panel_flag_left_set` (in `src/ui/tests/options_menu_tests.rs`)
- `options_panel_draws_over_the_player_and_drops_out_in_shade_mode` (in `src/ui/tests/screen_tests.rs`)
- `options_panel_fits_the_window_with_the_equalizer_shown_or_hidden` (in `src/ui/tests/screen_tests.rs`)
- `toggle_preferences_opens_seeded_and_closes_the_others` (in `src/ui/tests/preferences_panel_tests.rs`)
- `options_activate_on_preferences_opens_the_panel_and_closes_the_menu` (in `src/ui/tests/preferences_panel_tests.rs`)
- `preferences_overlay_draws_its_heading_label_and_close` (in `src/ui/views/tests/preferences.rs`)
- `preferences_overlay_draws_a_stored_note_and_closes_from_close_and_backdrop` (in `src/ui/views/tests/preferences.rs`)
- `message_for_maps_ctrl_p_to_preferences` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_preferences_chord_replaces_ctrl_p` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `ctrl_p_opens_and_closes_the_preferences_panel` (in `src/ui/tests/shortcuts_tests.rs`)

**History.** Added 2026-10-26 with the Winamp-style options menu; the menu is transient and
unpersisted because every row reuses an existing toggle. Keyboard access and the transient row
highlight added 2026-10-26 by the feature role. The `Autoscroll song name: On/Off` row, the
persisted `WinampPlayer::marquee_autoscroll` flag, and the `autoscroll=` settings line added
2026-10-29 by the feature role. The `Preferences...` row and the Preferences panel added 2026-12-11
by the feature role. The Ctrl+P keyboard route for that row added 2026-12-11 by the feature role.
The Play URL row's keyboard route through `options_activate` fixed 2026-12-11 by the bugfix role.
The `Add to list` row, opening the `ADD TO LIST` panel for the current track, added 2026-12-12 by
the feature role.

## File info panel

**Guarantee.** Alt+3 flips a transient, unpersisted File info panel for the track it names — the
showing song list's selected row, otherwise the current track:

- `shortcuts::classic::file_info_shortcut` maps the top-row `3` (by physical key, `Location::Standard`) with
  Alt held and Control, Shift, and Logo released to `Message::ToggleFileInfo`; Ctrl+Alt+3,
  Shift+Alt+3, Logo+Alt+3, keypad 3 with Alt, and a plain `3` map to nothing.
- Pressing the LCD strip's `I` publishes the same `Message::ToggleFileInfo` as Alt+3 and goes
  through the same `handlers::window::toggle_file_info` gate, so it does not open without either
  a known current track or a selected song row.
- `handlers::window::toggle_file_info` flips `WinampPlayer::file_info_visible`. Opening needs
  either a current track found in `known_tracks` or a selected song row in the showing song list
  (album songs, All Songs, or Recently Played), both resolved through
  `WinampPlayer::file_info_track`: the row's entry is built by `KnownTrack::from_song(song,
  String::new())` — an ephemeral entry never stored into `known_tracks` — and the current track
  falls back to `WinampPlayer::current_known_track`. The `playback_format` part, which renders
  the `Format:` line, is `Some` only under the current-track fallback. With neither source the
  flag stays false. Opening closes every other transient panel through
  `WinampPlayer::close_transient_panels`, and opening any other top-level panel clears
  `file_info_visible`.
  Opening while `shaded` holds first calls `toggle_window_shade`; the returned task batches that
  with the fetch `handlers::file_info::request_artwork` returns, when it returns one, which starts
  one fetch for the resolved track's
  `KnownTrack::artwork_url` unless the URL is already in `WinampPlayer::artwork` (a cached
  success or a remembered permanent failure). `ui::update` also runs `request_artwork` after
  every message while `file_info_visible` holds, because the track the panel names can change
  under it — the next track commits, or a different song row is selected — so an open panel
  fetches the art of the track it now names, not only the one it opened on. The fetch runs on
  the `nostalgia-artwork` thread
  and reports `Message::ArtworkLoaded { url, result }`; `handlers::file_info::artwork_loaded`
  records the handle, or a permanent failure as a cache miss, keyed by URL, and prints one
  report through `handlers::file_info::artwork_failure_report` naming the escaped URL, the
  cause, and whether the next open will retry it — the only notice a failed cover gets, since
  the panel itself stays text-only. A transient failure
  (a timeout, a reset connection, a 5xx, 408, 429, an unreadable body, or a worker that could not
  start) only releases the in-flight claim without recording a miss, so the panel's next open
  retries it instead of hiding the cover for the rest of the session. An artwork URL is untrusted API input at a
  network sink: `artwork::fetch` refuses it through `apple_music::artwork_url_problem` — the
  preview URL rule (absolute `https`, no local/private/internal/legacy-numeric host) — before
  any request, and the artwork agent carries `ARTWORK_TIMEOUT`, follows no redirect, disables
  the proxy, and resolves through `PublicAddressResolver`, so a hostname that resolves to an
  internal address is refused before the connection. The body is read through the bounded
  `crate::http::read_capped_body` seam (`artwork::MAX_ARTWORK_BYTES`), and before an iced handle
  is built `artwork::accept_artwork_body` reads the dimensions from the allowlisted JPEG or PNG
  header and refuses any side above `artwork::MAX_ARTWORK_DIMENSION` (4096), so a small
  compressed body cannot expand into an unbounded decoded image. A panel reopened or re-checked
  while a fetch is in flight schedules no second fetch, and a permanently failed URL is not
  retried. The cache retains at most
  `artwork::MAX_ARTWORK_ENTRIES` (32) entries, evicting the oldest recorded URL first, so a long
  session that opens File info for many albums cannot keep every downloaded cover in memory.
  Successful fetches also persist to the disk store beside the settings file (see
  `## Artwork disk cache`), so a cover a previous launch fetched is served from disk without a
  network fetch and an offline launch shows the covers it has; permanent misses stay session-scoped
  in this in-memory cache, and only successful fetches reach the disk store.
  At most `artwork::MAX_IN_FLIGHT_FETCHES` (16) `nostalgia-artwork` helpers may be alive at once;
  a further fetch is refused at once with a retryable failure naming the cap, so a resolver call
  that never returns cannot leave one abandoned thread per open, and a slot frees when a fetch
  returns, its helper fails or ends without a result, or its spawn is refused (each of the last
  two reported as a retryable failure rather than a cached miss).
- A plain or Shift-held Escape press also closes it (see `## Transient panel dismissal`).
- While the flag holds outside shade mode and the resolution (`WinampPlayer::file_info_track`)
  returns a track, `views::view_file_info_overlay`
  stacks `FILE INFO`, `Title: …`, `Artist: …` (left out for an empty artist), `Album: …` (left
  out for an empty album), `Year: …` (left out when `KnownTrack::year` is `None`), `Genre: …`
  (left out when `KnownTrack::genre` is empty), `Track #: …` (left out when
  `KnownTrack::track_number` is `None`), `Disc #: …` (left out when `KnownTrack::disc_number` is
  `None`), `Composer: …` (left out when `KnownTrack::composer` is
  empty), `Rating: Explicit` / `Rating: Clean` (left out when `KnownTrack::content_rating` is
  `None`), `Length: …`,
  and a `Close` button over the base through `views::modal::modal_overlay`, the chrome About
  shares. `KnownTrack::year` is copied from `Song::year`, which `Resource::into_song` parses from
  the resource's `releaseDate` (only its leading four ASCII-digit year is kept).
  `KnownTrack::genre` is copied from `Song::genre`, which `Resource::into_song` takes from the
  resource's `attributes.genreNames` through `primary_genre` — the first non-blank entry, trimmed,
  or `""` when the array is absent, empty, or all blank.
  `KnownTrack::track_number` is copied from `Song::track_number`, which `Resource::into_song`
  takes from the resource's `attributes.trackNumber` with an absent, `null`, non-positive,
  fractional or exponent, or above-`u32::MAX` number mapped to `None`.
  `KnownTrack::disc_number` is copied from `Song::disc_number`, which `Resource::into_song` takes
  from the resource's `attributes.discNumber` with the same absent, `null`, non-positive,
  fractional or exponent, or above-`u32::MAX` → `None` rule as the track number.
  `KnownTrack::composer` is copied from `Song::composer`, which `Resource::into_song` takes from
  the resource's `attributes.composerName` with an absent or whitespace-only name mapped to `""`.
  `KnownTrack::content_rating` is copied from `Song::content_rating`, which `Resource::into_song`
  takes from the resource's `attributes.contentRating` through `content_rating_from` — trimmed,
  ASCII-case-insensitive `explicit` or `clean`; an absent, blank, or unknown value is `None`.
  Between `Length:` and `Close`, it also draws one `Format: …` line (`256 KBPS  44 KHZ STEREO`,
  or `44 KHZ MONO` when the backend reports no bitrate) only while
  `WinampPlayer::playback_format` is `Some`, formatted from
  `views::now_playing::format_playback_prefix` and `views::now_playing::channel_mode_label`;
  with `None` the panel draws no format line. Between the format line (or the length, when no
  format draws) and the button row, it also draws one `Notes: …` line only while
  `WinampPlayer::file_info_note()` answers a saved note for the track the panel names; with none
  the panel draws no note line, so a noteless track never shows a stale one. When
  `WinampPlayer::file_info_artwork()` returns a cached handle, the metadata column is drawn
  beside a fixed 120×120 image wrapped in the `ARTWORK_ID` container; without one the panel is
  text-only. `KnownTrack::artwork_url` is copied from `Song::artwork_url`, which
  `Resource::into_song` maps from `attributes.artwork.url` (and `Resource::into_album` maps the
  same field onto `Album::artwork_url`) through `artwork_url`, which resolves Apple's `{w}x{h}`
  template to the fixed `300x300` size and maps an absent or blank URL to `None`. The button row
  holds an `Edit note` button beside `Close`.
- The `Edit note` button publishes one `Message::ToggleNoteEdit`, which
  `handlers::file_info::toggle_note_edit` maps to a flip of `WinampPlayer::note_edit_open` (the
  File info flag stays up underneath, so closing the box lands back on File info). Opening
  needs the id `WinampPlayer::file_info_track_id` resolves — the same selection-or-current-track
  resolution `file_info_track` names — and without one the flag stays as it was. Opening
  prefills `WinampPlayer::note_edit_text` with the named track's saved note (an empty box when
  none is saved) and focuses and selects the box. A keystroke stores the text through
  `Message::NoteEditChanged` and clears `WinampPlayer::note_edit_note`. While the flag holds,
  `views::view_note_edit_overlay` — the shared naming panel (`EDIT NOTE` heading, no `Delete`
  row, since a cleared box submitted is the deletion) — stacks over the panel: `Close` and the
  backdrop each publish one `Message::ToggleNoteEdit`, and `Save` and Enter in the box publish
  one `Message::NoteEditSubmitted`. A trimmed text carrying a `\n` or `\r` keeps the box open,
  stores `views::file_info::NOTE_EDIT_LINE_BREAK_NOTE` in `WinampPlayer::note_edit_note` (which
  the overlay draws under the box), and dispatches nothing: the settings file stores each note
  on one `note-<song-id>=` row. A trimmed text over `settings::MAX_NOTE_BYTES` (4096) bytes keeps
  the box open the same way with `views::file_info::NOTE_EDIT_TOO_LONG_NOTE` instead: the settings
  store refuses a save that would carry the file over the loader's one-MiB read cap, so the box —
  the only entry that can carry an unbounded note — refuses one this long before it can make
  every later save refuse; the remote `set-note` text is bounded below that cap by the listener's
  command cap (see `## Command line`), so the remote route needs no refusal of its own. Any other
  submit closes the box and dispatches
  `Message::SaveNote { id, text }` for the id opening resolved (kept in
  `WinampPlayer::note_edit_track_id`, so the note stays with the song the box named even if a
  track advance or a list refetch lands while the box holds), whose handler
  (`handlers::file_info::save_note`) stores the trimmed text as that song's note under the
  shared state lock or removes the song's note when the text is empty or blank; the persist
  after the message writes the file's `note-<song-id>=` row (see `## Settings persistence`).
  Opening the box and a successful submit clear the refusal note, as does every close —
  including File info itself (`Alt+3` again, or Escape through `close_transient_panels`), which
  also clears the box's flag and text.
- The same note write is remote: `Command::SetNote(text)` and `Command::ClearNote` dispatch
  `Message::SetNoteRemote(text)` and `Message::ClearNoteRemote`, whose handlers
  (`handlers::file_info::set_note_remote` and `clear_note_remote`) resolve
  `WinampPlayer::file_info_track_id` and call `save_note` with the text or an empty string. They
  never touch `file_info_visible`, `note_edit_open`, `note_edit_text`, `note_edit_note`, the view, a
  selection, or playback; a missing target is a no-op, as is `clear-note` on a track with no note,
  and only a changed note map reaches the persist that writes the `note-<song-id>=` row.
- The `Artist:` and `Album:` lines are navigation buttons when the track's names resolve in the
  cached browse list. `WinampPlayer::file_info_artist_target` answers the first index in
  `WinampPlayer::artists` whose `Artist::name` equals the track's artist exactly, paired with that
  list's epoch — an empty artist resolves to nothing, and of two rows sharing the display name the
  earlier row wins. `WinampPlayer::file_info_album_target` applies the same exact-match resolution
  against `Album::title` (the bare album title) in the list the current view resolves —
  `handlers::browse::showing_album_list`'s choice (`Albums` → `albums`, `AllAlbums` →
  `all_albums`, `RecentlyAdded` → `recently_added`), with `albums` as the fallback for every other
  view, the same resolution `handlers::browse::selection::albums::album_at` applies — so the
  target's epoch always names the list the click's delegated press reads; a loading, failed, or
  empty list holds no rows and resolves to nothing. The overlay branch of `ui::screen::view`
  resolves both targets from the resolved track before it moves the track into the view and passes
  them to `views::view_file_info_overlay`, which draws each line as a chrome button — the
  `ui_font` face, `style::chrome_button_style`, snug width, owned label byte-identical to the
  plain line's text — publishing `Message::FileInfoArtist { epoch, index }` or
  `Message::FileInfoAlbum { epoch, index }`; with no target the line stays the plain text it is
  otherwise, and each line is drawn only while its field is non-empty, as above. The handlers
  (`handlers::file_info::file_info_artist` / `file_info_album`) re-check the target against the
  resolving list first — a stale epoch or an out-of-range index changes nothing at all: the panel
  stays open, no fetch is issued, the view stays — and a live target closes the panel through
  `handlers::window::close_file_info` (the close Alt+3's uses, Edit note state included, which
  `toggle_file_info`'s close branch also calls) and delegates to
  `handlers::browse::selection::artist_selected` / `album_selected`, so the Albums/Songs
  transition, the fetch reports, and `songs_origin` behave exactly as opening the same row from
  the list.
- `Close` and the backdrop each publish one
  `Message::ToggleFileInfo`; a press on the panel's
  chrome publishes `Message::Ignored`. The shade branch never draws the panel.

**Enforced by.** `shortcuts::classic::file_info_shortcut`,
`views::now_playing::indicator::lcd_indicator_message`, `handlers::window::toggle_file_info`,
`WinampPlayer::file_info_track_id`, `WinampPlayer::file_info_note`,
`WinampPlayer::note_edit_note`, `WinampPlayer::note_edit_track_id`,
`views::file_info::NOTE_EDIT_LINE_BREAK_NOTE`, `views::file_info::NOTE_EDIT_TOO_LONG_NOTE`,
`settings::MAX_NOTE_BYTES`,
`views::file_info::view_file_info_overlay`, `views::file_info::view_note_edit_overlay`,
`views::modal::modal_overlay`, `views::modal::view_naming_panel`,
`views::now_playing::format_playback_prefix`, `views::now_playing::channel_mode_label`,
`handlers::file_info::{request_artwork, artwork_loaded, toggle_note_edit, note_edit_changed,
note_edit_submitted, save_note, set_note_remote, clear_note_remote, file_info_artist,
file_info_album}`, `WinampPlayer::file_info_artist_target`,
`WinampPlayer::file_info_album_target`, `handlers::window::close_file_info`,
`artwork::{ArtworkCache, ArtworkFailure, load}`,
`library::Song::artwork_url`,
`library::Album::artwork_url`, and the overlay branch of `ui::screen::view`.

**Pinned by.**
- `message_for_maps_alt_3_to_file_info` (in `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`)
- `lcd_indicator_message_arms_o_a_i_and_v_and_leaves_d_inert` (in `src/ui/views/tests/lcd_display.rs`)
- `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i` (in `src/ui/views/tests/lcd_display.rs`)
- `toggle_file_info_shows_and_hides_the_panel_without_touching_playback` (in `src/ui/tests/window_tests.rs`)
- `toggle_file_info_needs_a_known_current_track` (in `src/ui/tests/window_tests.rs`)
- `file_info_and_about_close_each_other` (in `src/ui/tests/window_tests.rs`)
- `toggle_file_info_while_shaded_restores_the_window_first` (in `src/ui/tests/window_tests.rs`)
- `file_info_overlay_draws_the_title_artist_album_and_length` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_cover_art_when_a_handle_is_available` (in `src/ui/views/tests/file_info.rs`)
- `fetch_refuses_an_unsafe_artwork_url_before_any_request` (in `src/artwork.rs`)
- `accept_artwork_body_refuses_an_image_over_the_dimension_cap` (in `src/artwork.rs`)
- `accept_artwork_body_refuses_a_format_whose_dimensions_it_cannot_check` (in `src/artwork.rs`)
- `accept_artwork_body_accepts_jpeg_and_png_at_the_cap` (in `src/artwork.rs`)
- `jpeg_dimensions_finds_the_frame_header_after_an_app_segment` (in `src/artwork/decode.rs`)
- `jpeg_dimensions_skips_fill_bytes_and_a_standalone_marker` (in `src/artwork/decode.rs`)
- `jpeg_dimensions_ignores_a_non_frame_marker_in_the_sof_range` (in `src/artwork/decode.rs`)
- `the_artwork_agent_refuses_a_hostname_that_resolves_to_loopback` (in `src/artwork.rs`)
- `the_cache_keeps_at_most_the_cap_and_evicts_the_oldest` (in `src/artwork.rs`)
- `a_fetch_refuses_another_when_the_cap_is_spent_on_a_stalled_fetch` (in `src/artwork.rs`)
- `a_fetch_that_ends_without_a_result_reports_it_and_frees_its_slot` (in `src/artwork.rs`)
- `a_refused_fetch_spawn_reports_it_and_frees_its_slot` (in `src/artwork.rs`)
- `only_a_server_error_timeout_or_throttled_status_is_retryable` (in `src/artwork.rs`)
- `a_transient_failure_can_be_claimed_again_while_a_permanent_one_stays_known` (in `src/artwork.rs`)
- `a_transient_artwork_failure_is_retried_on_a_reopen_and_a_permanent_one_is_not` (in `src/ui/tests/file_info_tests.rs`)
- `note_edit_submit_refuses_a_line_break_and_saves_nothing` (in `src/ui/tests/note_editing_tests.rs`)
- `note_edit_submit_refuses_a_note_past_the_cap_and_saves_nothing` (in `src/ui/tests/note_editing_tests.rs`)
- `the_note_cap_measures_the_trimmed_text` (in `src/ui/tests/note_editing_tests.rs`)
- `note_edit_overlay_draws_a_stored_refusal_note` (in `src/ui/views/tests/file_info.rs`)
- `artwork_failure_report_names_the_url_and_whether_it_will_be_retried` (in `src/ui/handlers/file_info.rs`)
- `artwork_failure_report_escapes_control_characters_in_the_url` (in `src/ui/handlers/file_info.rs`)
- `opening_the_file_info_panel_requests_the_tracks_artwork` (in `src/ui/tests/file_info_tests.rs`)
- `a_track_without_an_artwork_url_schedules_no_fetch` (in `src/ui/tests/file_info_tests.rs`)
- `a_failed_artwork_fetch_leaves_the_panel_text_only_and_is_not_retried` (in `src/ui/tests/file_info_tests.rs`)
- `an_open_panel_requests_artwork_for_a_track_that_changes_under_it` (in `src/ui/tests/file_info_tests.rs`)
- `songs_from_album_maps_the_artwork_url_at_the_fixed_panel_size` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_no_artwork_when_absent_or_blank` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_keeps_an_artwork_url_without_the_size_template` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `get_all_albums_maps_the_artwork_url_at_the_fixed_panel_size` (in `src/apple_music/rest/tests/all_albums.rs`)
- `file_info_overlay_draws_the_saved_note_and_omits_it_without_one` (in `src/ui/views/tests/file_info.rs`)
- `note_edit_overlay_draws_its_heading_and_row` (in `src/ui/views/tests/file_info.rs`)
- `edit_note_saves_and_draws_the_note` (in `src/ui/tests/note_editing_tests.rs`)
- `edit_note_prefills_the_saved_note_and_a_blank_submit_removes_it` (in `src/ui/tests/note_editing_tests.rs`)
- `closing_the_note_edit_box_returns_to_the_file_info_panel` (in `src/ui/tests/note_editing_tests.rs`)
- `set_note_remote_saves_the_selected_rows_note_without_opening_the_panel` (in `src/ui/tests/note_editing_tests.rs`)
- `set_note_remote_falls_back_to_the_current_track` (in `src/ui/tests/note_editing_tests.rs`)
- `clear_note_remote_removes_only_the_targets_note_and_is_idempotent` (in `src/ui/tests/note_editing_tests.rs`)
- `note_remote_commands_are_noops_without_a_target` (in `src/ui/tests/note_editing_tests.rs`)
- `a_note_saved_after_a_track_advance_stays_with_the_song_the_box_named` (in `src/ui/tests/note_editing_tests.rs`)
- `file_info_overlay_omits_the_album_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_year` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_year_line_without_one` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_genre` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_genre_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_track_number` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_track_number_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_disc_number` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_disc_number_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_composer` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_composer_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_tracks_content_rating` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_content_rating_line_when_the_source_supplied_none` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_draws_the_loaded_previews_format` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_omits_the_format_line_without_a_loaded_preview` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_closes_from_close_and_backdrop_but_ignores_its_chrome` (in `src/ui/views/tests/file_info.rs`)
- `known_tracks_record_the_played_songs_year` (in `src/ui/tests/readouts_tests.rs`)
- `known_tracks_record_the_played_songs_genre` (in `src/ui/tests/readouts_tests.rs`)
- `known_tracks_record_the_played_songs_track_number` (in `src/ui/tests/readouts_tests.rs`)
- `known_tracks_record_the_played_songs_disc_number` (in `src/ui/tests/readouts_tests.rs`)
- `known_tracks_record_the_played_songs_composer` (in `src/ui/tests/readouts_tests.rs`)
- `known_tracks_record_the_played_songs_content_rating` (in `src/ui/tests/readouts_tests.rs`)
- `file_info_track_resolves_the_selected_song_row` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_track_falls_back_to_the_current_track_without_a_selection` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_overlay_names_the_selected_rows_song` (in `src/ui/tests/file_info_tests.rs`)
- `songs_from_album_maps_the_content_rating` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_blank_or_unknown_content_rating_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `song_round_trips_its_content_rating` (in `src/library/tests.rs`)
- `song_content_rating_defaults_to_none_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `songs_from_album_maps_the_disc_number` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_zero_negative_or_oversized_disc_number_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `song_round_trips_its_disc_number` (in `src/library/tests.rs`)
- `song_disc_number_defaults_to_none_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `songs_carry_the_documented_disc_numbers` (in `src/sample_library/tests.rs`)
- `songs_from_album_maps_the_composer` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_or_blank_composer_to_empty` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `song_round_trips_its_composer` (in `src/library/tests.rs`)
- `song_composer_defaults_to_empty_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `songs_carry_the_documented_composers` (in `src/sample_library/tests.rs`)
- `release_date_maps_to_the_song_year` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `release_date_absent_or_malformed_maps_to_no_year` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_the_genre` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_or_blank_genre_to_empty` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_the_track_number` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_or_zero_track_number_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_negative_track_number_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_an_oversized_track_number_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_fractional_or_exponent_track_number_to_none` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `song_round_trips_its_year` (in `src/library/tests.rs`)
- `song_year_defaults_to_none_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `song_round_trips_its_genre` (in `src/library/tests.rs`)
- `song_genre_defaults_to_empty_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `song_round_trips_its_track_number` (in `src/library/tests.rs`)
- `song_track_number_defaults_to_none_when_the_payload_omits_it` (in `src/library/tests.rs`)
- `songs_from_album_maps_the_album_name` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_from_album_maps_a_missing_or_blank_album_name_to_empty` (in `src/apple_music/rest/tests/song_attributes.rs`)
- `songs_carry_the_documented_genres` (in `src/sample_library/tests.rs`)
- `songs_carry_the_documented_track_numbers` (in `src/sample_library/tests.rs`)
- `file_info_panel_draws_the_loaded_previews_format` (in `src/ui/tests/file_info_tests.rs`)
- `view_constructs_when_the_window_is_shaded` (in `src/ui/tests/shade_tests.rs`)
- `root_view_draws_the_file_info_panel_for_a_known_current_track` (in `src/ui/tests/file_info_tests.rs`)
- `the_escape_listener_runs_only_while_a_transient_panel_is_open` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_key_message_maps_escape_but_not_its_chords_or_other_keys` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)
- `file_info_overlay_draws_resolved_artist_and_album_lines_as_navigation_buttons` (in `src/ui/views/tests/file_info.rs`)
- `file_info_overlay_keeps_unresolved_artist_and_album_lines_plain_text` (in `src/ui/views/tests/file_info.rs`)
- `file_info_artist_button_closes_the_panel_and_jumps_to_the_artists_albums` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_album_button_closes_the_panel_and_jumps_to_the_albums_songs` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_album_button_resolves_against_the_views_album_list` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_navigation_with_a_stale_target_changes_nothing` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_navigation_resolvers_need_an_exact_name_in_a_row` (in `src/ui/tests/file_info_tests.rs`)
- `file_info_album_target_resolves_the_view_album_list` (in `src/ui/tests/file_info_tests.rs`)

## Artwork disk cache

**Guarantee.** Every successful cover-art fetch is persisted to one disk cache file,
`artwork-cache.bin`, in the settings file's directory (derived from the resolved settings path,
moved by `NOSTALGIA_SETTINGS_PATH`, and skipped entirely when no settings path resolves — like
the browse cache). The fetch body (`artwork::fetch_with`, which `artwork::fetch` calls with the
process-wide store from `artwork::disk::global`) consults the store before downloading: a hit
decodes the stored bytes and returns without running the download, and a miss
downloads, decodes, and stores the bytes only when the decode accepts them, so
a refused body is never persisted. Both paths decode through `artwork::accept_artwork_body`, so a stored
body still passes the image-form and dimension checks. Covers therefore persist across relaunches
and an offline launch shows the covers a previous launch fetched. Only successful fetches reach
the disk store; a permanent miss stays session-scoped in the in-memory `artwork::ArtworkCache`.

The store holds at most `artwork::MAX_ARTWORK_ENTRIES` (32) entries and at most 64 MiB of stored
bytes in total; an insert past either evicts oldest-first, and a hit never rewrites the file (no
LRU promotion). The format is length-prefixed binary — a `u32` version and `u64` count header,
then per entry a `u64` URL length, the UTF-8 URL, a `u64` byte length, and the image bytes, in
insertion order — and every length is checked against the file cap before any allocation; a
truncated, oversized, or otherwise malformed file reads as empty, with no panic and no partial
entries, and the next successful fetch repopulates it.

Writes are serialized by one mutex per store — concurrent fetch completions can store at the same
time — and land atomically as a temp file plus rename in the settings directory, published
owner-only, under the same directory-safety rules the browse cache applies: a missing settings
tree is built owner-only, a directory writable by group or other accounts is refused, and a
symlink at the cache file owned by another account or pointing into an unsafe target directory is
refused. A directory that cannot be made safe leaves the store invalid for the launch — later
reads answer `None` and later writes do nothing. A failed store prints one stderr line naming the
path and the cause, and the fetch still succeeds with the decoded cover. With no settings path
resolved, reads answer `None`, writes do nothing, and nothing panics, so the launch behaves
exactly as it does without the disk tier.

The remote `clear-cache` command (`handlers::browse::clear_cache`) empties this store beside the
in-memory `artwork::ArtworkCache` and the offline browse cache, so the one command clears every
persistent cache the player keeps: `ArtworkDisk::clear` removes the cache file under the store's
lock, gated by the same `read_location_is_safe` guard the reads use, so an invalid store or an
unsafe location is never touched; a missing file counts as success, and any other delete failure
prints one stderr line naming the path and the cause and leaves the caller unaffected. The store
reads the file fresh on every `get`, so the removal makes every read answer `None`, and the next
successful `store` repopulates the file exactly like the malformed-file path. A cover fetch
already running when the clear lands may still store its cover afterward — a stored cover is
always the cover of its own URL, so unlike browse rows there is no stale state to bind a reply
to — and a later clear removes it again. Sign-out does not clear the cover caches: covers are
public album art keyed by URL, not account-bound data like browse rows.

**Enforced by.** `artwork::disk::ArtworkDisk`, `artwork::disk::ArtworkDisk::beside_settings`,
`artwork::disk::ArtworkDisk::get`, `artwork::disk::ArtworkDisk::store`,
`artwork::disk::ArtworkDisk::clear`, `artwork::ArtworkCache::clear`,
`handlers::browse::clear_cache` (whose `clear_cache_with` seam takes the `&ArtworkDisk` so a test
can point the clear at a scratch directory instead of the process-wide store), `artwork::disk::configure`,
`artwork::disk::global`, `artwork::disk::CACHE_FILE_NAME`, `artwork::fetch`, `artwork::fetch_with`,
and the `apple_music::init_service` startup wiring that hands the resolved settings path to
`artwork::disk::configure`.

**Pinned by.**
- `storing_a_cover_writes_the_cache_file_beside_the_settings_file_and_reads_back` (in `src/artwork/disk.rs`)
- `a_store_rebuilt_over_the_same_file_serves_a_previous_launch_s_cover` (in `src/artwork/disk.rs`)
- `the_store_holds_at_most_the_entry_cap_and_evicts_the_oldest_first` (in `src/artwork/disk.rs`)
- `a_total_bytes_overrun_evicts_oldest_first` (in `src/artwork/disk.rs`)
- `a_malformed_or_oversized_file_reads_as_empty_and_the_next_store_repopulates_it` (in `src/artwork/disk.rs`)
- `two_concurrent_stores_leave_a_file_that_parses_back_to_both_entries` (in `src/artwork/disk.rs`)
- `with_no_settings_path_reads_answer_none_and_writes_do_nothing` (in `src/artwork/disk.rs`)
- `a_group_writable_settings_directory_invalidates_the_store_for_the_launch` (in `src/artwork/disk.rs`)
- `a_well_formed_file_parses_back_to_its_entries_in_insertion_order` (in `src/artwork/disk.rs`)
- `clear_removes_the_cache_file_and_a_later_store_repopulates_it` (in `src/artwork/disk.rs`)
- `clear_is_a_silent_no_op_without_a_settings_path` (in `src/artwork/disk.rs`)
- `clear_never_deletes_through_an_unsafe_location_or_an_invalid_store` (in `src/artwork/disk.rs`)
- `clear_empties_the_entries_and_the_in_flight_claims` (in `src/artwork.rs`)
- `clear_cache_empties_all_three_caches_and_the_next_open_redraws_the_cover` (in `src/ui/tests/browse_cache_tests.rs`)
- `clear_cache_without_a_settings_path_leaves_the_artwork_clear_silent` (in `src/ui/tests/browse_cache_tests.rs`)
- `a_disk_hit_serves_the_cover_without_running_the_download` (in `src/artwork.rs`)
- `a_miss_persists_the_downloaded_bytes_and_a_later_read_returns_them` (in `src/artwork.rs`)
- `a_malformed_cache_file_reads_as_a_miss_and_the_next_fetch_repopulates_it` (in `src/artwork.rs`)
- `a_refused_body_is_never_persisted_to_the_disk_store` (in `src/artwork.rs`)
- `file_info_renders_a_cover_the_disk_cache_holds_without_a_download` (in `src/ui/tests/file_info_tests.rs`)

## Jump to time panel

**Guarantee.** Ctrl+J flips a transient, unpersisted Jump to time panel that seeks the loaded
preview:

- `shortcuts::classic::shortcut` maps `j` or `J` with Control held and Shift, Alt, and Logo released to
  `Message::ToggleJumpTime`; Ctrl+Shift+J, Ctrl+Alt+J, and Ctrl+Logo+J map to nothing (plain
  `j`/`J` opens Jump to File instead, see `## Jump to File panel`).
- `handlers::jump::toggle_jump_time` flips `WinampPlayer::jump_time_visible`. Opening needs
  `playback_duration` to be `Some`; without it the flag stays false. Opening sets the query to
  `format_minutes_seconds` of `playback_position` (cleared when that is `None`), focuses and selects
  the box, and closes every other transient panel through
  `WinampPlayer::close_transient_panels`; opening any other top-level panel clears
  `jump_time_visible`. Opening while `shaded`
  holds first calls `toggle_window_shade`. Stop and a new selection close it through
  `playback::reset_position_readout`, which clears the `playback_duration` the overlay needs to
  draw, so the flag never stays set on an undrawable panel.
- A current `PlaybackDuration` reply of `None` closes the panel: `handlers::playback::preview::
  playback_duration` clears `jump_time_visible` beside the length, since the overlay needs a
  length to draw and would otherwise stay open unseen. A reply the freshness guard rejects
  changes neither.
- A plain or Shift-held Escape press also closes it (see `## Transient panel dismissal`).
- `handlers::jump::parse_jump_time` accepts ASCII-digit seconds or `M:SS`; `jump_time_submitted`
  seeks through `playback::preview::seek_preview_to` (clamped to the length), bumping
  `position_epoch`, and closes the panel. An unparsable query seeks nothing, keeps the panel open,
  and stores an inline note: `Type a time` when the trimmed query is empty, `Use a time like 95 or
  1:35` otherwise. `jump_time_changed` stores the text and clears that note, and opening clears it
  too, so a refusal never outlives the query it describes.
- `views::view_jump_time_overlay` stacks `JUMP TO TIME`, `Track length: …`, the time box, and
  `Jump` and `Close` buttons through `modal_overlay`, drawing the stored note (if any) between the
  box and the buttons. `Close` and the backdrop each publish one
  `ToggleJumpTime`; `Jump` publishes `JumpTimeSubmitted`. The shade branch never draws it.

**Enforced by.** `handlers::jump`, `handlers::playback::preview::seek_preview_to`,
`views::jump_time::view_jump_time_overlay`, the overlay branch of `ui::screen::view`, and
`handlers::playback::preview::playback_duration`.

**Pinned by.**
- `parses_seconds_and_minutes_seconds` (in `src/ui/handlers/jump.rs`)
- `rejects_malformed_times` (in `src/ui/handlers/jump.rs`)
- `message_for_maps_ctrl_j_to_jump_time` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `toggle_opens_holding_the_current_position` (in `src/ui/tests/jump_time_tests.rs`)
- `toggle_opens_holding_zero_at_the_start` (in `src/ui/tests/jump_time_tests.rs`)
- `submitting_the_prefilled_query_seeks_to_the_current_position` (in `src/ui/tests/jump_time_tests.rs`)
- `a_duration_reply_without_a_length_closes_the_panel` (in `src/ui/tests/jump_time_tests.rs`)
- `an_unparsable_query_shows_the_time_format_note` (in `src/ui/tests/jump_time_tests.rs`)
- `an_empty_box_shows_the_type_a_time_note` (in `src/ui/tests/jump_time_tests.rs`)
- `typing_clears_the_refused_seek_note` (in `src/ui/tests/jump_time_tests.rs`)
- `a_successful_seek_clears_the_note_and_reopening_shows_none` (in `src/ui/tests/jump_time_tests.rs`)
- `jump_time_overlay_draws_its_heading_length_and_buttons` (in `src/ui/views/tests/chrome.rs`)
- `jump_time_overlay_draws_a_refused_seek_note` (in `src/ui/views/tests/chrome.rs`)
- `jump_time_overlay_buttons_and_backdrop_publish_their_messages` (in `src/ui/views/tests/chrome.rs`)
- `view_constructs_when_the_window_is_shaded` (in `src/ui/tests/shade_tests.rs`)
- `the_escape_listener_runs_only_while_a_transient_panel_is_open` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_key_message_maps_escape_but_not_its_chords_or_other_keys` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)

## Jump to File panel

**Guarantee.** Plain J flips a transient, unpersisted Jump to File panel over the showing song list:

- `shortcuts::classic::shortcut` maps plain `j` or `J`, with Shift allowed and Control, Alt, and Logo
  released, to `Message::ToggleJumpFile`; Ctrl+J still maps to `ToggleJumpTime`, and Ctrl+Shift+J
  stays unbound. While the panel is open, `ui::subscriptions` installs
  `shortcuts::message_for_jump_file_with`, which maps Up, Down, Page Up, and Page Down (Shift
  allowed, Control, Alt, and Logo released) to `JumpFileSelectionUp`/`JumpFileSelectionDown` and
  `JumpFileSelectionPageUp`/`JumpFileSelectionPageDown`, and falls through to `message_for_with`
  under the launch's saved keymap for every other event; with the panel closed those keys keep
  their volume and browse-scroll mappings, and Home and End stay with the focused filter box.
  The panel's filter box holds focus, so a focused `TextInput` captures printable keys (including
  `j`) and the
  `ui::subscriptions` keyboard listener drops a shortcut whose event a focused widget captured;
  typing therefore
  filters, and `Close` or the backdrop closes the panel.
- `handlers::jump::song_list` names the cached titles and epoch of the showing list: the browsed
  Songs buffer, the flat All Songs buffer, or the flat Recently Played buffer, and no list on every other view. `toggle_jump_file`
  opens only when that list exists; opening clears the query, closes every other transient panel
  through `WinampPlayer::close_transient_panels`, and while `shaded` first calls
  `toggle_window_shade`. Opening any other top-level panel closes Jump to File, and the flag is
  never persisted. Navigation that changes the showing view
  (Reload, Back, search, and the All Songs/All Albums/Playlists/Genres buttons) clears it, so a panel left
  open cannot reappear over a later song list. A plain or Shift-held Escape press also closes it (see
  `## Transient panel dismissal`).
- `views::jump_file::jump_file_matches` splits the query on whitespace; an index matches when its
  title contains every word as a case-insensitive substring, in any order. A blank query has no
  words and matches every index. Matches come in list order. `handlers::jump` filters through it
  once per query and list revision and stores the result in `WinampPlayer::jump_file_matches`
  (`views::jump_file::MatchCache`), keyed by the showing list, its epoch, its title count, and the
  query. The view (through `MatchCache::current`), the highlight moves, and the submit handler read
  that one cached result, so the rows drawn and the row Enter plays agree without a highlight move
  rescanning the whole title list. A query that starts with the cached one — the user typing on —
  checks only the cached matches, because every title matching the longer query also matches its
  prefix; any other changed query, list epoch, or title count filters the whole list again.
  `MatchCache` also keeps the current list revision's titles lowercased, built on the first
  non-blank query and reused until the list epoch or title count changes, so typing on does not
  lowercase each candidate title again. A blank query matches every index without lowercasing a
  title, and closing the panel releases the lowercased copy while the cached matches and labels
  stay for a reopen with the same revision and query.
- `views::jump_file::jump_file_row_label` prefixes a row with `index + 1`, the source position the
  same 0-based index has in the showing list, followed by `". "` and the cached title. Filtering
  therefore keeps each match's original number instead of renumbering the shown rows.
- `views::jump_file::jump_file_highlighted` resolves the highlighted match: `jump_file_selected`
  when it is still one of the filtered matches, otherwise the first match, and `None` for an
  empty match list. Opening the panel or typing a new query resets the selection to `None`, so
  the first match is highlighted until Up, Down, Page Up, or Page Down moves it; Up and Down move
  one match and Page Up and Page Down move `views::JUMP_FILE_PAGE_ROWS` matches (five, the rows
  that fit the fixed `JUMP_FILE_LIST_HEIGHT`), all clamped at the first and last match without
  wrapping and storing the match's source index.
- Every highlight move returns `reveal_jump_file_row`, which scrolls the match list only as far
  as needed to show the landed row and not at all when the row is already fully visible. The row
  geometry comes from `views::JUMP_FILE_LIST_PADDING`, `JUMP_FILE_ROW_HEIGHT`, and
  `JUMP_FILE_ROW_SPACING`, and the minimal-reveal arithmetic is the browse list's shared
  `handlers::browse::scroll::reveal_offset`, so the list is not scrolled past what the move needs.
  A closed panel or an empty match list schedules no scroll.
- `views::jump_file::jump_file_row_style` draws the highlighted row — the row Enter or `Jump`
  plays — with the browse selection style, the blue `theme::row_highlight()` bar behind white
  `theme::playing_row_text()`; every other row keeps the flat green `style::playlist_row_style`
  colors and its hover/press face ladder.
- `jump_file_submitted` plays the highlighted match through `Message::TrackSelected { epoch,
  index }` and closes the panel; no match changes nothing. `jump_file_row_selected` dispatches the
  clicked source index the same way. The existing `TrackSelected` epoch/index guards reject a
  stale press.
- `jump_file_enqueued` (the panel's `Enqueue` button) resolves the highlight exactly as
  `jump_file_submitted` does and passes its epoch and source index to
  `handlers::browse::context::queue_play_next`, the helper the browse menu's `Play next` row also
  uses, so both routes bind the one-row `PlayNext` queue the same way. On success it closes the
  panel through `close_jump_file`, plays nothing now, changes no selection or view, and schedules
  no work. No match, a closed panel, a mismatched epoch, or a missing row leaves the panel, the
  query, and any pending queue as they were.
- `views::view_jump_file_overlay` stacks `JUMP TO FILE`, the `Filter songs` box, one numbered row per
  match, and `Jump`, `Enqueue`, and `Close` buttons through `modal_overlay`. An empty list reads
  `No songs`; a list with no match reads `No matching songs`, and neither draws a row. `Close` and
  the backdrop publish `ToggleJumpFile`, `Jump` publishes `JumpFileSubmitted`, `Enqueue` publishes
  `JumpFileEnqueued`, and each row publishes `JumpFileRowSelected`. The shade branch never draws
  it. The match rows are built through
  `views::browse::rows::lazy::LazyRow`. The production view hands the overlay
  `MatchCache::highlight_cell`, a shared cell holding the resolved highlight: the view writes the
  current `jump_file_highlighted` result into it on every refresh and each cached row's style reads
  it when drawn, so the list key is `MatchListKey` (list epoch, hash of the typed query, and title
  count) and `MatchRowKey` is (epoch, source index) alone. A moved highlight therefore rebuilds
  neither the list nor any row. A caller that passes no cell keeps the selection in `MatchListKey`
  and the highlighted flag in `MatchRowKey`, so a moved highlight rebuilds only the row it left and
  the row it landed on. Either way, a view rebuild caused by a playback poll or marquee tick reuses
  the built rows instead of re-filtering every title and formatting every row, and a changed filter
  or list epoch rebuilds the list. `MatchCache` also caches each match's numbered label as an
  `Arc<str>`, rebuilt once when the filter result changes instead of formatting every match's label
  again. The overlay takes the player's cached indices and labels as
  `Option<(&[usize], &[Arc<str>])>`; a `None` (no current cache for this list revision and query)
  makes the rows filter themselves through `jump_file_matches` and format their labels.

**Enforced by.** `handlers::jump`, `handlers::browse`,
`handlers::browse::context::queue_play_next`, `handlers::browse::scroll::reveal_offset`,
`ui::subscriptions`, `shortcuts::message_for_jump_file_with`,
`views::jump_file::view_jump_file_overlay`, and the jump-file branch of `ui::screen::view`.

**Pinned by.**
- `matches_blank_all_case_insensitive_trimmed_in_order` (in `src/ui/views/tests/jump_file.rs`)
- `matches_every_whitespace_separated_word_in_any_order` (in `src/ui/views/tests/jump_file.rs`)
- `jump_file_row_label_numbers_the_showing_list_position` (in `src/ui/views/tests/jump_file.rs`)
- `jump_file_highlighted_prefers_a_selected_match_and_falls_back_to_first` (in `src/ui/views/tests/jump_file.rs`)
- `jump_file_row_style_highlights_only_the_highlighted_row` (in `src/ui/views/tests/jump_file.rs`)
- `jump_file_page_step_fits_the_visible_list` (in `src/ui/views/tests/jump_file.rs`)
- `overlay_draws_the_heading_matching_rows_and_buttons` (in `src/ui/views/tests/jump_file.rs`)
- `overlay_highlights_the_selected_row` (in `src/ui/views/tests/jump_file.rs`)
- `a_shared_highlight_highlights_the_selected_row` (in `src/ui/views/tests/jump_file.rs`)
- `row_and_buttons_publish_their_messages` (in `src/ui/views/tests/jump_file.rs`)
- `empty_and_no_match_lists_have_their_own_wording` (in `src/ui/views/tests/jump_file.rs`)
- `the_match_list_reuses_its_rows_until_the_filter_or_highlight_changes` (in `src/ui/views/tests/jump_file.rs`)
- `extending_a_query_filters_only_the_previous_matches` (in `src/ui/views/tests/jump_file.rs`)
- `a_moved_highlight_rebuilds_only_the_rows_whose_highlight_changed` (in `src/ui/views/tests/jump_file.rs`)
- `a_shared_highlight_reuses_every_row_on_a_highlight_move` (in `src/ui/views/tests/jump_file.rs`)
- `message_for_maps_j_to_jump_file` (in `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`)
- `message_for_maps_ctrl_j_to_jump_time` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `message_for_jump_file_maps_up_and_down_and_falls_back` (in `src/ui/shortcuts/tests/jump_file_and_alt_panels_tests.rs`)
- `submit_matches_the_artist_and_title_words_together` (in `src/ui/tests/jump_file_tests.rs`)
- `enqueue_queues_the_first_match_and_closes_without_playing` (in `src/ui/tests/jump_file_tests.rs`)
- `enqueue_queues_the_moved_highlight_not_the_first_match` (in `src/ui/tests/jump_file_tests.rs`)
- `a_no_match_enqueue_leaves_the_panel_and_the_existing_queue_alone` (in `src/ui/tests/jump_file_tests.rs`)
- `enqueueing_another_row_replaces_the_pending_one` (in `src/ui/tests/jump_file_tests.rs`)
- `page_up_and_down_move_the_highlight_by_one_page_and_clamp` (in `src/ui/tests/jump_file_tests.rs`)
- `a_highlight_move_reveals_only_the_landed_row_in_the_match_list` (in `src/ui/tests/jump_file_tests.rs`)
- `jump_file_row_top_starts_at_the_padding_and_steps_by_one_row_and_gap` (in `src/ui/tests/jump_file_tests.rs`)
- `the_escape_listener_runs_only_while_a_transient_panel_is_open` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_key_message_maps_escape_but_not_its_chords_or_other_keys` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)
- `a_captured_mapped_shortcut_is_dropped_while_an_ignored_one_routes` (in `src/ui/tests/subscriptions_tests.rs`)

## Save preset panel

**Guarantee.** The equalizer pick list's `Save preset…` row (`PresetChoice::Save`) flips a
transient, unpersisted Save preset panel that saves the equalizer's applied curve under a typed
name:

- `handlers::mixer::eq_preset_selected` routes `PresetChoice::Save` to
  `handlers::save_preset::toggle_save_preset`, which flips `WinampPlayer::save_preset_open`.
  Opening closes every other transient panel through `close_transient_panels`, focuses the name
  box, and while `shaded` holds first calls `toggle_window_shade`. Opening any other transient
  panel closes the Save preset panel, and the flag is never persisted. A plain or Shift-held Escape press also closes it (see
  `## Transient panel dismissal`). The built-in and custom picks apply curves instead and never
  open the panel; a built-in pick (and `handlers::mixer::apply_auto_preset`) clears
  `WinampPlayer::applied_custom_preset`, while a custom pick stores that saved custom's name in
  it. `PresetChoice::Rename` routes to `handlers::save_preset::open_rename_preset` instead (see
  the rename bullet below), and `PresetChoice::Delete` routes to
  `handlers::save_preset::open_delete_preset` (see the delete-row bullet below).
- `save_preset_submitted` (Enter or the panel's `Save` button) is a no-op while
  `rename_preset_target` is set, so the plain panel never renames; otherwise it saves nothing
  and keeps the panel
  open with an inline note when the trimmed name is empty (`Type a name`), matches a built-in
  preset's name case-insensitively (`Already a preset`), contains `:` (`Use it without a
  colon`, because the settings line's separator is the colon), carries a `\n` or `\r` (`Use
  one line`, since the settings file is line-based and a multi-line paste can put one in the
  box), carries any other control character (`Use plain text`, the remote commands' rule), or is
  over `settings::MAX_NAME_BYTES` (4096) bytes after trimming (`Use a shorter name`); a
  keystroke in the box clears the note. On success it saves the applied curve — the
  shared state's stored preamp and band gains — as a `CustomPreset` built through `from_curve`,
  which clamps every gain; an existing save of the same name (case-insensitive) is replaced in
  place, its stored name kept, otherwise the curve pushes onto the end of the list. The saved
  curve is never applied by saving: the shared state keeps holding it, and the closed pick-list
  label keeps reading `Custom`.
- `delete_preset_submitted` (the panel's `Delete` button) removes the saved custom matching
  the trimmed typed name and closes the panel, refusing the same shapes as the save path: an
  empty name keeps the panel open with `Type a name`, a name containing `:` shows `Use it
  without a colon`, a line break shows `Use one line`, any other control character shows `Use
  plain text`, a trimmed name over `settings::MAX_NAME_BYTES` (4096) bytes shows `Use a shorter
  name`, a name matching a built-in's
  case-insensitively shows `Already a preset` and refuses the name (built-ins refuse
  deletion), and a name matching no saved custom shows `No such preset` while keeping the
  panel open. A matching custom is removed exactly, in stored order, from
  `WinampPlayer::custom_eq_presets` — every other preset keeps its position — and reaches the
  settings file through the same shared persist sweep as the shortened
  `eq_custom_preset=` list. Deleting the currently applied custom's name touches only the
  saved list: the shared state keeps the applied curve, the closed pick-list label keeps
  reading `Custom`, and AUTO, `eq_preset=`, and the live sliders are untouched. It also clears
  `applied_custom_preset` when it removes that applied preset, so the pick list's
  `Rename preset…` row disappears; deleting any other custom leaves the applied name alone. The
  message is a no-op while `rename_preset_target` is set, since `Delete` is not part of the
  rename panel, and it
  acts only while the panel is open and is not persisted.
- `delete_preset_by_name` (`Message::DeleteNamedPreset`, the remote `delete-preset` command)
  trims the name and changes nothing for an empty remainder; otherwise it shares the panel
  delete path's `remove_custom_preset` helper, so the first saved custom whose stored name
  matches ignoring ASCII case is removed in stored order, `applied_custom_preset` is cleared
  only when it named the removed entry, and a built-in, unknown, or colon-bearing name changes
  nothing. It never reads or writes `save_preset_open`, `save_preset_name`, `save_preset_note`,
  or `rename_preset_target`, so the panel stays as it was and a stale rename target is left to
  the rename submit's own handling; the shortened list reaches the settings file through the
  shared persist sweep, and the shared curve and every equalizer setting stay untouched.
- `save_preset_by_name` (`Message::SavePresetAsRemote`, the remote `save-preset-as` command)
  trims and validates the name with `naming::checked_name` (so a blank, colon-bearing,
  control-character-bearing, or over-cap name changes nothing) and shares `store_custom_preset` with
  `save_preset_submitted`: it reads the live preamp and band gains from the shared state, builds
  a `CustomPreset` through `from_curve`, and either replaces the first saved custom whose name
  matches ignoring ASCII case — keeping its stored name and position — or appends a new one.
  A built-in's name (any ASCII case) changes nothing. It never reads or writes
  `save_preset_open`, `save_preset_name`, `save_preset_note`, `delete_preset_open`, or
  `rename_preset_target`, never applies the saved curve, and changes no live curve, ON/AUTO,
  `eq_preset`, applied custom, pick-list label, backend call, playback, or other saved preset;
  the changed list reaches the settings file through the shared persist sweep.
- `rename_applied_preset` (`Message::RenameAppliedPreset`, the remote `rename-preset`
  command) trims and validates the name with `naming::checked_name` (so blank, `:`,
  control-character-bearing, and over-cap names change nothing), changes nothing unless `applied_custom_preset` names a
  preset still in `custom_eq_presets` exactly, and then shares `rename_saved_preset` with
  `rename_preset_submitted`: the target's name changes in place keeping its preamp, bands, and
  stored position, `applied_custom_preset` follows when it named the target, and a built-in's or
  another saved custom's name is ignored. It never reads or writes `save_preset_open`,
  `save_preset_name`, `save_preset_note`, or `rename_preset_target`, so any panel state stays as
  it was, and the renamed list reaches the settings file through the shared persist sweep.
- `open_rename_preset` (`PresetChoice::Rename`, the pick list's `Rename preset…` row) is a no-op
  unless `applied_custom_preset` names a preset still in `custom_eq_presets`; a stale name clears
  the field and opens nothing. On success it uses the Save panel's open path — closing every
  other transient panel, restoring a shaded window, focusing and selecting the name box — then
  sets `rename_preset_target` and `save_preset_name` to the stored name and clears the note. The
  panel is drawn as `RENAME PRESET` with the `New name` placeholder and no `Delete` button.
  `rename_preset_submitted` (Enter or `Save`) is a no-op unless `save_preset_open` and
  `rename_preset_target` are both set; a target that has disappeared closes the panel and changes
  nothing. It refuses the save flow's blank, `:`, control-character, and built-in names plus a name that
  case-insensitively matches a *different* saved custom (`A preset has that name`), each keeping
  the panel open and changing neither `custom_eq_presets` nor the target. Otherwise it changes
  the target entry's name in place — keeping its preamp, bands, and stored position — updates
  `applied_custom_preset` when it named the target, and closes the panel; renaming to the same
  name in new casing is accepted and creates no second row. `toggle_save_preset` clears
  `rename_preset_target` in both branches and `close_transient_panels` clears it too, so any
  close or other panel opener drops rename mode. The renamed list reaches the settings file
  through the same shared persist sweep, and no Apple Music request is scheduled.
- `open_delete_preset` (`PresetChoice::Delete`, the pick list's `Delete preset…` row) is a no-op
  unless `applied_custom_preset` names a preset still in `custom_eq_presets`; a stale name clears
  the field and opens nothing. On success it uses the Save panel's open path — closing every
  other transient panel, restoring a shaded window, focusing and selecting the name box — then
  sets `delete_preset_open` and `save_preset_name` to the stored name and clears the note. The
  panel is drawn as `DELETE PRESET` with the `Preset name` placeholder, the prefilled name, and
  `Save`, `Delete`, `Close` buttons; `Save`, `Delete`, and Enter all publish
  `DeletePresetSubmitted`, so they share `delete_preset_submitted` with the plain Save panel.
  Opening the panel plain or in rename mode clears `delete_preset_open` through
  `open_naming_panel`, `toggle_save_preset` clears it in both branches, and
  `close_transient_panels` clears it, so Escape, `Close`, the backdrop, or another panel opener
  all leave the plain Save panel next time. The flag is layout-only and never persisted.
- The new or replaced list reaches the settings file through the shared
  `persist_settings_if_changed` sweep, as repeated `eq_custom_preset=<name>:<preamp>,<band>,…,<band>`
  lines; parsing trims the name and skips a line without a `:`, a
  whitespace-only name, the wrong field count, or a malformed-or-NaN gain, and `from_curve`
  clamps what a valid line keeps. The field scan
  stops one field past the expected curve, so a damaged line's long tail is not split or
  collected. A relaunch adopts the
  list through `adopt_saved_settings`, and an applied custom relaunches with the closed label
  `Custom` and its curve restored through the `eq_preamp`/`eq_band_*` lines, the saved
  `eq_preset=` name never resolving to a custom.
- `views::view_save_preset_overlay` stacks `SAVE PRESET`, the name box, the panel's inline note
  when one is stored, and `Save`, `Delete`, and `Close` buttons through
  `views::modal::view_naming_panel` (which wraps `views::modal::modal_overlay`); the Save list
  panel draws the same shape from the same helper. When `delete_preset_open` is set the overlay
  branch draws `views::view_delete_preset_overlay` first: `DELETE PRESET`, the same box
  prefilled with the applied custom's stored name, the note, and only `Delete` and `Close`;
  its `Delete` and Enter publish `DeletePresetSubmitted`. Otherwise, when
  `rename_preset_target` is set the overlay
  branch draws `views::view_rename_preset_overlay` instead: `RENAME PRESET`, the same box, the
  note, and only `Save` and `Close`. The Save panel's `Close` and the backdrop each publish one
  `ToggleSavePreset`; its `Save` and Enter publish `SavePresetSubmitted`; its `Delete` publishes
  `DeletePresetSubmitted`. The rename panel's `Save` and Enter publish `RenamePresetSubmitted`,
  and its `Close` and the backdrop publish `ToggleSavePreset`.
  The shade branch never draws any of them.

**Enforced by.** `equalizer::CustomPreset`, `equalizer::PresetChoice`, and
`equalizer::{SAVE_PRESET_LABEL, RENAME_PRESET_LABEL, DELETE_PRESET_LABEL}`,
`handlers::mixer::{eq_preset_selected, apply_auto_preset}`,
`handlers::save_preset::{toggle_save_preset, open_rename_preset, open_delete_preset,
save_preset_name_changed,
save_preset_submitted, rename_preset_submitted, delete_preset_submitted, delete_preset_by_name,
save_preset_by_name, store_custom_preset, rename_applied_preset, rename_saved_preset,
remove_custom_preset}`,
`naming::checked_name`, `WinampPlayer::{custom_eq_presets, applied_custom_preset,
rename_preset_target, delete_preset_open, close_transient_panels,
transient_panel_open, persist_settings_if_changed, adopt_saved_settings}`, `Settings`'s
`eq_custom_presets` field and `settings::text`'s `eq_custom_preset` line handling, and
`views::save_preset::{view_save_preset_overlay, view_rename_preset_overlay,
view_delete_preset_overlay, PRESET_TAKEN_NAME_NOTE}`.

**Pinned by.**
- `from_curve_clamps_the_whole_curve` (in `src/equalizer.rs`)
- `preset_choices_render_their_own_labels` (in `src/equalizer.rs`)
- `a_custom_choice_applies_the_whole_curve_and_keeps_the_selection_none` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `the_save_row_opens_the_panel_and_closes_the_other_panels` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `a_closed_save_panel_ignores_its_submit` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `save_preset_submitted_saves_the_applied_curve_under_the_typed_name` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `saving_over_an_existing_custom_replaces_only_its_curve` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `save_preset_submitted_refuses_empty_builtin_and_colon_names` (in `src/ui/tests/save_preset_validation_tests.rs`)
- `save_preset_submitted_refuses_a_name_with_a_line_break` (in `src/ui/tests/save_preset_validation_tests.rs`)
- `checked_name_refuses_a_control_character_the_remote_commands_refuse` (in `src/ui/naming.rs`)
- `checked_name_refuses_a_trimmed_name_over_the_cap` (in `src/ui/naming.rs`)
- `checked_name_measures_the_name_cap_in_bytes_not_characters` (in `src/ui/naming.rs`)
- `save_preset_as_remote_saves_the_live_curve_with_the_panel_closed` (in `src/ui/tests/named_preset_tests.rs`)
- `save_preset_as_remote_replaces_a_matching_custom_and_keeps_its_stored_name` (in `src/ui/tests/named_preset_tests.rs`)
- `save_preset_as_remote_is_a_noop_for_a_builtin_or_an_unusable_name` (in `src/ui/tests/named_preset_tests.rs`)
- `save_preset_as_remote_leaves_the_equalizer_and_other_presets_alone` (in `src/ui/tests/named_preset_tests.rs`)
- `delete_preset_submitted_removes_the_named_custom_preset` (in `src/ui/tests/delete_preset_tests.rs`)
- `delete_preset_submitted_refuses_empty_builtin_colon_and_unknown_names` (in `src/ui/tests/delete_preset_tests.rs`)
- `delete_preset_submitted_is_a_no_op_with_the_panel_closed` (in `src/ui/tests/delete_preset_tests.rs`)
- `delete_named_preset_removes_the_matching_custom_in_place` (in `src/ui/tests/delete_preset_tests.rs`)
- `delete_named_preset_clears_only_the_applied_name` (in `src/ui/tests/delete_preset_tests.rs`)
- `delete_named_preset_is_a_no_op_for_neither_entry_nor_panel` (in `src/ui/tests/delete_preset_tests.rs`)
- `deleting_the_applied_custom_leaves_the_applied_curve_untouched` (in `src/ui/tests/delete_preset_tests.rs`)
- `deleting_another_custom_leaves_the_applied_name_alone` (in `src/ui/tests/delete_preset_tests.rs`)
- `the_rename_row_opens_the_prefilled_panel_for_an_applied_custom` (in `src/ui/tests/rename_preset_tests.rs`)
- `the_rename_row_is_a_noop_without_an_applied_custom` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_preset_submitted_renames_in_place_keeping_curve_and_order` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_preset_submitted_accepts_the_same_name_in_new_casing` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_preset_submitted_refuses_blank_colon_line_break_builtin_and_taken_names` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_applied_preset_renames_in_place_keeping_curve_and_order` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_applied_preset_accepts_the_same_name_in_new_casing` (in `src/ui/tests/rename_preset_tests.rs`)
- `rename_applied_preset_is_a_no_op_for_every_refused_case` (in `src/ui/tests/rename_preset_tests.rs`)
- `closing_or_reopening_the_panel_drops_the_rename_mode` (in `src/ui/tests/rename_preset_tests.rs`)
- `the_delete_row_opens_the_prefilled_delete_panel_for_an_applied_custom` (in `src/ui/tests/delete_preset_tests.rs`)
- `the_delete_row_is_a_noop_without_an_applied_custom_or_a_stale_name` (in `src/ui/tests/delete_preset_tests.rs`)
- `confirming_the_delete_panel_removes_only_the_named_custom_and_closes` (in `src/ui/tests/delete_preset_tests.rs`)
- `closing_the_delete_panel_removes_nothing` (in `src/ui/tests/delete_preset_tests.rs`)
- `saving_a_preset_reaches_the_saved_snapshot` (in `src/ui/tests/eq_persist_tests.rs`)
- `the_saved_custom_presets_are_adopted_at_launch` (in `src/ui/tests/eq_persist_tests.rs`)
- `eq_custom_preset_lines_round_trip_and_skip_the_malformed_ones` (in `src/settings/tests/tolerant_parsing.rs`)
- `eq_custom_curve_parse_stops_at_one_field_past_the_curve` (in `src/settings/text/keys.rs`)
- `preset_choices_list_save_then_the_builtins_then_the_saved_customs` (in `src/ui/views/tests/equalizer.rs`)
- `preset_choices_offer_rename_only_with_an_applied_custom` (in `src/ui/views/tests/equalizer.rs`)
- `preset_choices_offer_delete_only_with_an_applied_custom` (in `src/ui/views/tests/equalizer.rs`)
- `save_preset_overlay_draws_its_heading_note_and_buttons` (in `src/ui/views/tests/save_preset.rs`)
- `save_preset_overlay_buttons_and_backdrop_publish_their_messages` (in `src/ui/views/tests/save_preset.rs`)
- `rename_preset_overlay_draws_its_heading_note_and_buttons` (in `src/ui/views/tests/save_preset.rs`)
- `rename_preset_overlay_uses_the_new_name_placeholder_and_prefills_the_name` (in `src/ui/views/tests/save_preset.rs`)
- `rename_preset_overlay_buttons_and_backdrop_publish_their_messages` (in `src/ui/views/tests/save_preset.rs`)
- `delete_preset_overlay_draws_its_heading_prefilled_name_and_buttons` (in `src/ui/views/tests/save_preset.rs`)
- `delete_preset_overlay_buttons_and_backdrop_publish_their_messages` (in `src/ui/views/tests/save_preset.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)

## Play URL panel

**Guarantee.** The OPTIONS menu's `Play URL...` row (`OptionsRow::PlayUrl`, between `Jump to file`
and `Bookmarks...`) publishes `Message::TogglePlayUrl`, flipping a transient, unpersisted Play URL
panel that plays a URL directly through the merged
`AppleMusicService::play_url` (`src/apple_music/playback/url.rs`) entry point — a URL the
library does not name, such as an internet radio stream:

- `handlers::play_url::toggle_play_url` flips `WinampPlayer::play_url_open`. Opening closes every
  other transient panel through `close_transient_panels`, seeds the box from
  `WinampPlayer::last_play_url` (empty when it is `None`), focuses the box, and while `shaded`
  holds first calls `toggle_window_shade`; the flag is layout-only and
  never persisted, and opening any other panel closes it. Ctrl+L is the row's keyboard route:
  the configurable keymap's `play-url` action defaults to it, and `shortcuts::keymap::action_message`
  maps the action to `Message::TogglePlayUrl`, so the chord and any saved override publish the
  same toggle as the menu row.
- The panel draws through the shared `views::modal::view_naming_panel` with no `Delete` message
  (`views::modal::NamingPanel`'s `delete` field is `Option<Message>`; the two Save panels wrap
  theirs in `Some`) and an extra `Bookmark` button (`NamingPanel::extra`), so its button row
  reads `Save`, `Bookmark`, `Close`. `Save` and Enter publish `Message::PlayUrlSubmitted`,
  `Bookmark` publishes `Message::BookmarkUrl`, and `Close` and the backdrop publish
  `Message::TogglePlayUrl`. The heading is `PLAY URL`, the box's placeholder is `https:// URL`,
  and the box's widget id is `views::play_url::PLAY_URL_INPUT_ID`.
- `handlers::play_url::bookmark_url` saves the box's trimmed URL as a stream bookmark without
  playing it. It is a no-op while `play_url_open` is false. A blank box shows
  `views::play_url::PLAY_URL_EMPTY_NOTE`; a URL `apple_music::playable_url_refusal` refuses shows
  that seam's own `Display` wording, exactly as a refused play does; a URL already in
  `WinampPlayer::bookmarks` shows `views::play_url::BOOKMARK_DUPLICATE_NOTE` and adds nothing; a
  URL longer than the bookmark URL bound shows `views::play_url::BOOKMARK_TOO_LONG_NOTE`; a list
  already holding the most bookmarks shows `views::play_url::BOOKMARKS_FULL_NOTE`; otherwise the
  URL is appended in saved order and the panel shows `views::play_url::BOOKMARK_SAVED_NOTE`.
  Every branch keeps the panel open and changes no playback, window, or other panel state; the
  shared save point then writes the list as one `bookmark=<url>` row per entry (see
  `## Settings persistence`).
- `handlers::play_url::play_url_submitted` with a blank box keeps the panel open with the inline
  `views::play_url::PLAY_URL_EMPTY_NOTE` note (`Type a URL`), calls nothing, and schedules no
  work; with a trimmed URL over `settings::MAX_PLAY_URL_BYTES` (4096) bytes it keeps the panel
  open with the inline `views::play_url::PLAY_URL_TOO_LONG_NOTE` note (`URL is too long`), calls
  nothing, schedules no work, records no last-played URL, and begins no position transition — a
  successful play would store the URL verbatim as the `last_play_url=` line, so an unbounded URL
  could carry the file past the loader's one-MiB read cap and make every later save refuse. The
  remote `play-url` route needs no refusal of its own: its wire line must fit the command cap with
  the command name, its space, and the newline, so the URL it can carry is below this bound (see
  `## Command line`). A keystroke in the box (`Message::PlayUrlChanged`) stores the typed URL and
  clears the note. With any other text it runs `AppleMusicService::play_url` over the trimmed URL as a
  `Task::perform` mapped to `Message::PlayUrlSettled { submission, url, result }` — the
  trimmed URL the task plays, the error's `Display` text, and the id of the panel session that
  submitted it — echoing a failure to
  stderr first through `loading::play_url_failure_report` (the same report shape the transport
  failures use). Opening the panel and each accepted submit bump `play_url_epoch`, so a reopen or
  a newer submit makes the older task's id stale. Each accepted submit also issues a
  `loading::RequestGeneration` over `WinampPlayer::plays_generation`, exactly as a row selection
  does. The service's `play_url` checks that guard while holding the transport and state locks:
  a submit whose task reaches the lock after a newer request must return without committing the
  track or starting its URL, because two submits' tasks can reach the lock in either order. Its
  backend-failure rollback is guarded the same way, so an older failure cannot clear a newer
  play's playing flag.
- A non-blank submit takes the steps a row selection takes before its play: it ends a running
  fade-out through `fade::cancel_fade_out` and re-sends the saved volume, then resets the
  position readout through `reset_position_readout` (bumping `position_epoch`, so in-flight poll
  replies the previous source issued cannot land, and clearing position, format, duration,
  spectrum, and seek preview) and begins a position transition (`pending_position_transitions`),
  so the one-second poll waits out the play. `play_url_settled` ends that transition
  unconditionally, refusal or success or superseded submit, so the count cannot stick above zero;
  a refusal's readout then re-fills from whatever the backend still plays within one tick, the
  same self-healing a refused row selection's readout gets.
- On a matching `PlayUrlSettled { result: Ok(()), .. }` whose `generation` still matches
  `WinampPlayer::plays_generation` the panel closes with an empty box and the message's `url`
  becomes `WinampPlayer::last_play_url`, the seed the next open uses; the committed synthetic
  track is named by its URL alone in every display site — the Now Playing bar, the window title,
  and the `now-playing` query (see `## Now Playing label`) — while the saved `current_track=` line,
  saved-list membership, and the stream-end stop keep the `url:` prefix as data;
  on a matching `Err(..)` it
  stays open with the error text as its inline note and the previous last-played URL stays, the
  browse panel's show-the-report behavior. A settled result whose `submission` no longer matches
  `WinampPlayer::play_url_epoch` changes no panel state, including the last-played URL: it cannot
  close a panel the user closed
  and reopened (or a newer submit replaced), surface that old refusal, or clear the open box. An
  `Ok` whose `generation` no longer matches changes nothing either: `play_url` answers `Ok(())`
  without playing when a newer play, such as a row selection or transport step, has superseded
  the task, so the panel stays open and no URL is recorded (`a_url_superseded_by_a_newer_play_records_nothing` in `src/ui/tests/play_url_last_played_tests.rs`).
- A remote `play-url` command arrives as `Message::PlayUrlRemote(url)` and
  `handlers::play_url::play_url_remote` opens the panel exactly as the local toggle does — every
  other transient panel closes, a shaded window is restored first, the box is seeded, the note
  clears, and the epoch bumps — then calls `play_url_submitted`, so the remote route plays through
  the same task, close-on-success, and inline-report-on-failure path as a typed URL, and its
  success records the last-played URL the same way.

**Enforced by.** `handlers::play_url::{toggle_play_url, play_url_changed, play_url_submitted,
bookmark_url, bookmark_stream_url, play_url_remote, play_url_settled}`; `apple_music::playable_url_refusal`;
`views::play_url::{view_play_url_overlay, BOOKMARK_SAVED_NOTE, BOOKMARK_DUPLICATE_NOTE,
PLAY_URL_TOO_LONG_NOTE}`, `settings::MAX_PLAY_URL_BYTES`, and the
naming-panel generalization in `views::modal`;
`WinampPlayer::{play_url_open, play_url_url, play_url_note, play_url_epoch, bookmarks}`;
`OptionsRow::PlayUrl` and its keyboard activation through `handlers::window::options_activate`;
and the overlay assembly in `src/ui/screen/overlay.rs`.

**Pinned by.**
- `toggle_play_url_opens_the_panel_and_closes_the_others` (in `src/ui/tests/play_url_tests.rs`)
- `toggle_play_url_closes_the_options_menu` (in `src/ui/tests/play_url_tests.rs`)
- `options_activate_on_the_play_url_row_opens_the_panel` (in `src/ui/tests/play_url_tests.rs`)
- `play_url_row_publishes_toggle_between_jump_file_and_file_info` (in `src/ui/tests/play_url_tests.rs`)
- `message_for_maps_ctrl_l_to_play_url` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_play_url_chord_replaces_ctrl_l` (in `src/ui/shortcuts/tests/saved_keymap_tests.rs`)
- `ctrl_l_opens_and_closes_the_play_url_panel` (in `src/ui/tests/shortcuts_tests.rs`)
- `play_url_changed_stores_the_text_and_clears_the_note` (in `src/ui/tests/play_url_tests.rs`)
- `blank_submit_keeps_the_panel_open_and_plays_nothing` (in `src/ui/tests/play_url_tests.rs`)
- `an_over_long_url_submit_keeps_the_panel_open_with_the_too_long_note` (in `src/ui/tests/play_url_tests.rs`)
- `an_url_at_the_play_bound_plays_and_is_recorded` (in `src/ui/tests/play_url_tests.rs`)
- `a_played_url_resets_the_position_readout_the_previous_song_filled` (in `src/ui/tests/play_url_tests.rs`)
- `a_blank_submit_leaves_the_position_readout_alone` (in `src/ui/tests/play_url_tests.rs`)
- `submitted_with_the_panel_closed_is_a_noop` (in `src/ui/tests/play_url_tests.rs`)
- `https_submit_plays_and_the_settled_success_closes_the_panel` (in `src/ui/tests/play_url_tests.rs`)
- `http_submit_keeps_the_panel_open_with_play_url_s_wording` (in `src/ui/tests/play_url_tests.rs`)
- `settled_after_the_panel_closed_is_a_noop` (in `src/ui/tests/play_url_tests.rs`)
- `a_settle_after_the_panel_closed_still_ends_the_position_hold` (in `src/ui/tests/play_url_tests.rs`)
- `a_settle_from_before_a_reopen_changes_nothing_in_the_new_session` (in `src/ui/tests/play_url_tests.rs`)
- `settled_from_a_superseded_panel_session_or_submit_is_a_noop` (in `src/ui/tests/play_url_tests.rs`)
- `settled_failure_keeps_the_panel_open_with_the_report` (in `src/ui/tests/play_url_tests.rs`)
- `a_late_earlier_submit_does_not_override_the_newer_url` (in `src/ui/tests/play_url_tests.rs`)
- `play_url_overlay_draws_its_heading_and_buttons_without_delete` (in `src/ui/views/tests/chrome.rs`)
- `play_url_overlay_draws_a_stored_note` (in `src/ui/views/tests/chrome.rs`)
- `bookmarking_the_box_url_stores_it_and_shows_the_note` (in `src/ui/tests/bookmark_tests.rs`)
- `a_url_over_the_byte_bound_or_a_full_list_is_refused` (in `src/ui/tests/bookmark_tests.rs`)
- `adding_past_the_bookmark_count_bound_is_refused` (in `src/ui/tests/bookmark_tests.rs`)
- `a_blank_bookmark_box_asks_for_a_url` (in `src/ui/tests/bookmark_tests.rs`)
- `a_refused_bookmark_uses_the_play_seams_wording` (in `src/ui/tests/bookmark_tests.rs`)
- `a_duplicate_bookmark_is_refused_without_a_second_entry` (in `src/ui/tests/bookmark_tests.rs`)
- `a_saved_bookmark_seeds_the_player_and_the_next_snapshot` (in `src/ui/tests/bookmark_tests.rs`)
- `bookmarking_is_a_no_op_while_the_panel_is_closed` (in `src/ui/tests/bookmark_tests.rs`)
- `play_url_overlay_buttons_and_backdrop_publish_their_messages` (in `src/ui/views/tests/chrome.rs`)
- `panel_headings_draw_in_tape_gold_not_the_chrome_text_color` (in `src/ui/views/tests/chrome.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)
- `remote_play_url_opens_the_panel_and_plays_it` (in `src/ui/tests/play_url_tests.rs`)
- `remote_play_url_with_an_invalid_scheme_keeps_the_panel_open_with_the_report` (in `src/ui/tests/play_url_tests.rs`)
- `opening_the_play_url_panel_seeds_the_last_played_url` (in `src/ui/tests/play_url_last_played_tests.rs`)
- `a_successful_submit_records_the_last_played_url` (in `src/ui/tests/play_url_last_played_tests.rs`)
- `a_failed_submit_keeps_the_previous_last_played_url` (in `src/ui/tests/play_url_last_played_tests.rs`)
- `a_stale_success_does_not_record_the_last_played_url` (in `src/ui/tests/play_url_last_played_tests.rs`)
- `a_url_superseded_by_a_newer_play_records_nothing` (in `src/ui/tests/play_url_last_played_tests.rs`)
- `play_url_propagates_an_audio_backend_failure` (in `src/apple_music/tests/play_url.rs`)
- `play_url_rollback_leaves_a_newer_plays_flag_alone` (in `src/apple_music/tests/play_url.rs`)
- `a_superseded_url_play_leaves_the_newer_url_in_place` (in `src/apple_music/tests/play_url.rs`)
- `play_url_does_not_start_the_url_when_the_volume_cannot_be_set` (in `src/apple_music/tests/play_url.rs`)
- `play_url_does_not_start_the_url_when_the_balance_cannot_be_set` (in `src/apple_music/tests/play_url.rs`)
- `play_url_does_not_start_the_url_when_the_equalizer_cannot_be_set` (in `src/apple_music/tests/play_url.rs`)

## Stream bookmarks

**Guarantee.** The OPTIONS menu's `Bookmarks...` row (`OptionsRow::Bookmarks`, between `Play URL...`
and `Preferences...`) publishes `Message::ToggleBookmarks`, flipping a transient, unpersisted
`BOOKMARKS` panel that lists and manages the stream URLs saved from the Play URL panel:

- `handlers::bookmarks::toggle_bookmarks` flips `WinampPlayer::bookmarks_open`. Opening closes every
  other transient panel through `close_transient_panels`, and while `shaded` holds first calls
  `toggle_window_shade`; closing only clears the flag. Opening also resets the layout-only
  `bookmarks_selected` index to zero. The flag is layout-only and never persisted, so a relaunch
  does not reopen the panel.
- While the panel is open, the keyboard drives the same routes the row buttons do: a
  `KeyMode::Bookmarks` branch of the window keyboard subscription installs
  `shortcuts::message_for_bookmarks_with` — a plain Up, Down, Enter, or Delete press (Shift
  allowed, Control, Alt, and Logo released) maps to `Message::BookmarksSelectionUp`,
  `BookmarksSelectionDown`, `BookmarksSelectionActivate`, and `BookmarksSelectionDelete`,
  and every other event keeps its normal binding through
  `message_for_with`, so Escape keeps closing the panel through the dedicated Escape listener and
  the remaining keys keep their bindings. `route_key`'s captured-event allowance admits the four
  selection messages under this mode, so navigation works while focus can remain in a covered
  search box, and plain Delete acts on the highlighted bookmark instead of the showing songs
  list's selected row. The mapper is self-contained — it does not extend `row_navigation_with`,
  which captures only Up, Down, and Enter. `handlers::bookmarks::bookmarks_selection_up` and
  `bookmarks_selection_down` move `WinampPlayer::bookmarks_selected`, clamping at the first and
  last saved row and doing nothing while the panel is closed or the list is empty;
  `bookmarks_selection_activate` re-dispatches the highlighted URL's
  `Message::PlayUrlRemote` — the row's play button's message — through `update`, so the keyboard
  route is exactly the click route, and an index past the drawn rows runs nothing;
  `bookmarks_selection_delete` re-dispatches the highlighted URL's `Message::DeleteBookmark`
  through the same route and then clamps the highlight to the list's new last index — the row
  that shifted into the deleted row's place, or the new last row when the deleted row was last.
  A list that shrinks while the panel is open — a remote `delete-bookmark` or
  `clear-bookmarks`, or the panel's own `Clear all` — can leave the index stale: it then
  highlights no row, runs nothing on Enter or Delete, and Up and Down clamp back into the drawn
  rows.
- `views::view_bookmarks_overlay` draws through `views::modal::panel_column("BOOKMARKS")` and
  `views::modal::modal_overlay`, with a fixed-height `Scrollable` holding one row per saved URL.
  Each row's chrome play button is labelled `views::bookmark_label(url)` — its leading `https://`
  dropped, and a label longer than 28 characters clipped to 28 total with a trailing `…` — and
  publishes `Message::PlayUrlRemote(url)`, while its `Delete` button publishes
  `Message::DeleteBookmark(url)`. The play button draws with
  `views::options::options_row_style(index == selected, status)` — the OPTIONS menu's row
  highlight, the same style the Sort panel reuses — so `selected` highlights the keyboard row
  without changing the labels, the mouse messages, or the other controls; an index past the
  drawn rows highlights nothing. A `Clear all` button beside `Close` publishes
  `Message::ClearBookmarks` and is drawn on an empty list too. An empty list
  draws `No bookmarks`; `Close` and the backdrop
  publish `Message::ToggleBookmarks`.
- `handlers::bookmarks::delete_bookmark` removes the exact matching URL from
  `WinampPlayer::bookmarks`, leaves the panel open with the other rows in saved order, and changes
  nothing else; it is a no-op while the panel is closed. The shared save point writes the shortened
  list as one `bookmark=<url>` row per remaining entry (see `## Settings persistence`).
- `handlers::bookmarks::clear_bookmarks` empties the saved stream list in one press of the
  panel's `Clear all` button through the shared `clear_saved_bookmarks` step, leaving the panel open on `No bookmarks` and touching no playback
  state, the Play URL panel or its box, or another panel; it is a no-op while the panel is
  closed. The shared save point then writes no `bookmark=` rows and an exact-duplicate check
  reads the now-empty list, so a cleared URL can be saved again.
- A remote `bookmark <url>` command arrives as `Message::BookmarkStreamUrl(url)` and
  `handlers::play_url::bookmark_stream_url` saves it through the shared
  `handlers::play_url::save_stream_bookmark` core the panel's `Bookmark` button uses: the same
  trim, `apple_music::playable_url_refusal` validation, and exact-duplicate rule, so a blank,
  play-refused, or already-saved URL changes nothing. Unlike the button it reads and writes no
  panel flag or note, plays nothing, records no last-played URL, and schedules no work, so it
  works with any panel open or closed.
- `handlers::bookmarks::delete_bookmark_remote` trims the remote command's URL and, when it is
  non-blank, removes matching entries through the same `remove_bookmark` helper `delete_bookmark`
  uses. It never reads or writes `bookmarks_open` or another panel field, so it works while the
  panel is closed and leaves an open panel open; the other saved URLs keep their order, an unknown
  or blank URL is a silent no-op, and the shared save point persists the shortened list.
- `handlers::bookmarks::clear_bookmarks_remote` empties the saved stream list through the same
  `clear_saved_bookmarks` step `clear_bookmarks` uses. It never reads or writes `bookmarks_open`
  or another panel field, so it works while the panel is closed and leaves an open panel open on
  `No bookmarks`; playback, the Play URL panel and its box, the last-played URL, and every other
  setting are untouched, an already-empty list is a no-op, and the shared save point writes no
  `bookmark=` rows at the next settings write.
- A pressed play row takes the remote Play URL route: `handlers::play_url::play_url_remote` closes
  the Bookmarks panel with the other transient panels, opens the Play URL panel seeded with the URL,
  and submits it, so a successful play closes the panel and records the URL as
  `WinampPlayer::last_play_url`, while a refused URL leaves the Play URL panel open with the same
  inline report a typed URL gets (see `## Play URL panel`).
- The overlay assembly in `src/ui/screen/overlay.rs` draws the panel after Play URL and before Sort;
  every other transient panel closes it, and with the panel closed no other control changes
  behavior.
- The configurable `bookmarks` action (default Ctrl+D, Nostalgia's own binding; Ctrl+B stays Last
  Track) publishes the same `Message::ToggleBookmarks`, so it opens and closes the panel through
  exactly the handler the OPTIONS row uses.

**Enforced by.** `handlers::bookmarks::{toggle_bookmarks, delete_bookmark,
clear_bookmarks, clear_bookmarks_remote, delete_bookmark_remote, bookmarks_selection_up,
bookmarks_selection_down, bookmarks_selection_activate, bookmarks_selection_delete}`;
`handlers::play_url::bookmark_stream_url`;
`shortcuts::message_for_bookmarks_with`; `KeyMode::Bookmarks` in
`src/ui/subscriptions/mod.rs`; `views::bookmarks::{view_bookmarks_overlay, bookmark_label}`;
`Message::{ToggleBookmarks, DeleteBookmark, ClearBookmarks, ClearBookmarksRemote, BookmarkStreamUrl, DeleteBookmarkRemote, BookmarksSelectionUp, BookmarksSelectionDown, BookmarksSelectionActivate, BookmarksSelectionDelete}`;
`WinampPlayer::{bookmarks_open, bookmarks_selected}`; `OptionsRow::Bookmarks`; the `bookmarks` entry of
`ACTIONS` in `src/settings/keymap/actions.rs` and `action_message` in `src/ui/shortcuts/keymap.rs`; and the overlay
assembly in `src/ui/screen/overlay.rs`.

**Pinned by.**
- `message_for_maps_ctrl_d_to_the_bookmarks_panel` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_bookmarks_chord_replaces_ctrl_d` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `bookmarks_is_pickable_and_seeds_its_default_binding` (in `src/ui/tests/preferences_key_tests.rs`)
- `bookmark_label_strips_the_scheme_and_clips_long_urls` (in `src/ui/tests/bookmarks_tests.rs`)
- `opening_bookmarks_closes_other_panels_and_restores_a_shaded_window` (in `src/ui/tests/bookmarks_tests.rs`)
- `the_bookmarks_panel_lists_every_saved_url_and_an_empty_note` (in `src/ui/tests/bookmarks_tests.rs`)
- `pressing_clear_all_publishes_the_clear_message` (in `src/ui/tests/bookmarks_tests.rs`)
- `clearing_bookmarks_empties_the_list_stays_open_and_persists` (in `src/ui/tests/bookmarks_tests.rs`)
- `clear_bookmarks_is_a_no_op_while_the_panel_is_closed` (in `src/ui/tests/bookmarks_tests.rs`)
- `clearing_an_empty_bookmarks_list_keeps_the_panel_open_on_the_empty_note` (in `src/ui/tests/bookmarks_tests.rs`)
- `clear_bookmarks_accepts_a_previously_saved_url_again` (in `src/ui/tests/bookmarks_tests.rs`)
- `deleting_a_bookmark_removes_only_that_url_and_persists` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_delete_removes_only_the_matching_url_with_the_panel_closed` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_delete_keeps_an_open_panel_open_and_its_other_rows` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_clear_empties_the_list_with_the_panel_closed` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_clear_keeps_an_open_panel_open_and_leaves_play_url_alone` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_clear_on_an_empty_list_changes_nothing` (in `src/ui/tests/bookmarks_tests.rs`)
- `playing_a_bookmark_row_publishes_play_url_remote` (in `src/ui/tests/bookmarks_tests.rs`)
- `bookmarks_up_and_down_clamp_at_the_first_and_last_row` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_reopening_starts_the_highlight_at_the_first_row` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_navigation_messages_do_nothing_while_the_panel_is_closed` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_navigation_is_inert_on_an_empty_list` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_activate_plays_the_highlighted_url_exactly_like_its_row_click` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_activate_with_a_stale_index_runs_nothing` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_delete_removes_the_highlighted_row_like_its_button_and_clamps` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_delete_on_the_last_row_clamps_to_the_new_last_row` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_delete_on_the_final_entry_leaves_the_panel_open_on_no_bookmarks` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_delete_with_a_stale_index_runs_nothing` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `remote_delete_leaves_a_stale_highlight_that_navigation_clamps_back` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `clear_all_leaves_a_stale_highlight_that_runs_nothing` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `the_highlight_does_not_change_the_rows_drawn_text_or_messages` (in `src/ui/tests/bookmarks_navigation_tests.rs`)
- `bookmarks_navigation_joins_the_captured_event_allowance` (in `src/ui/tests/subscriptions_tests.rs`)
- `message_for_bookmarks_maps_up_down_enter_and_delete_and_falls_back` (in `src/ui/shortcuts/tests.rs`)
- `options_row_for_bookmarks_maps_to_toggle_bookmarks` (in `src/ui/tests/bookmarks_tests.rs`)
- `bookmarks_is_closed_on_a_fresh_player` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_bookmark_saves_the_trimmed_url_without_opening_panels` (in `src/ui/tests/bookmark_tests.rs`)
- `a_repeated_blank_or_refused_remote_bookmark_changes_nothing` (in `src/ui/tests/bookmark_tests.rs`)
- `a_remote_bookmark_leaves_an_open_play_url_panel_alone` (in `src/ui/tests/bookmark_tests.rs`)
- `the_remote_bookmark_command_adds_the_url_through_update` (in `src/ui/tests/bookmark_tests.rs`)

## Saved playlists

**Guarantee.** The browse button row's `Save list` button opens a naming panel that saves the
showing song list by name, as ids only, in a `Settings::saved_playlists` entry:

- The toggle saves the list under `CurrentView::Songs`, `CurrentView::AllSongs`, or
  `CurrentView::RecentlyPlayed` and is a no-op on every other level and while the showing list
  is empty, loading, or failed — no panel opens, nothing is persisted, and no fetch is
  disturbed. The saved ids are the shown list's ids in showing order.
- Ctrl+S (Control held, without Shift, Alt, or Logo) is the `Save list` button's keyboard
  route: it publishes `Message::ToggleSaveList`, so it opens and closes the panel exactly
  like the button (restoring a shaded window before it opens). Ctrl+Shift+S, Alt+S, Logo+S,
  Ctrl+Alt+S, and Ctrl+Logo+S leave the panel untouched; plain S and Shift+S still toggle
  Shuffle.
- `save_list_submitted` refuses an empty name inline (`Type a name`, panel stays open) and a
  name containing `:` (`Use it without a colon`, the settings line's separator), always with no
  save; a keystroke in the box clears the note. A save under a name equal case-insensitively to
  an existing one replaces that list's ids in place and keeps its stored name as first saved;
  otherwise the list pushes onto the end. The showing list is untouched by saving (Winamp's save
  clears nothing in the playlist editor). A name carrying a `\n` or `\r` is refused the same
  way, with `Use one line`, any other control character with `Use plain text`, and a trimmed
  name over `settings::MAX_NAME_BYTES` (4096) bytes with `Use a shorter name`, like the Save
  preset panel's refusal. A signed-out save
  closes the panel with the save and issues no request; a signed-in save keeps the panel open
  while the list is also offered to the user's Apple Music library — one POST of the name and
  the ids in saved order through `AppleMusicService::create_playlist` and
  `RestLibrary::create_playlist`, never retried, the local save never rolled back — with the
  panel's note line reporting the outcome: `Saving to Apple Music…` in flight, then
  `Saved to Apple Music`, `Apple Music save failed — sign in again` for the `Auth` kind
  (Apple Music answering 401/403), or `Apple Music save failed` otherwise, the verbatim failure
  logged on stderr. A note stored after the panel closed is cleared by the next open.
  A sync reply writes that note only while its `save_list_sync_epoch` is still current:
  opening the panel (the `Save list` toggle or the Playlists `Rename list` row) and each
  accepted save bump the epoch, so a reply from a save issued before the panel was closed
  and reopened, superseded by a newer save, or issued before a rename panel opened, changes
  the note line not at all (a failure is still logged on stderr).
- `save_showing_list_as` (a remote `save-list-as` command) saves the showing song list's
  ids, in showing order, under the trimmed argument through the same private
  `commit_showing_list` core `save_list_submitted` calls after its panel and name checks: an
  existing saved list whose name matches ignoring ASCII case is replaced in place (keeping its
  stored name, stored position, and recorded Apple Music id), otherwise the list appends, and
  the Playlists sentinel rows update. A signed-in player schedules the same `sync_into` create
  (setting `save_list_note` and bumping `save_list_sync_epoch`), while a signed-out player saves
  locally and sends no request. It never writes `save_list_open`, `save_list_name`, or
  `rename_list_target`, and it is a silent no-op that schedules nothing for a name
  `naming::checked_name` refuses — blank, colon-bearing, control-character-bearing, or over
  `settings::MAX_NAME_BYTES` — a view other than `Songs`, `All Songs`, or
  `Recently Played`, or an empty, loading, or failed list.
- A successful signed-in save's create reply names the Apple Music playlist it made:
  `wire::parse_created_playlist_id` decodes the documented `{"data":[{"id":"…"}]}` reply
  into that id, while an empty `data` array, a blank id, or a body that is not that envelope is
  an `AppleMusicError` rather than an empty id. A successful create made a real playlist, so
  `save_list_synced` accounts for it whether or not its reply is still current: while its
  `save_list_sync_epoch` is still current it stores the id as
  `WinampPlayer::saved_playlist_remotes` under the saved list's stored name, replacing any
  earlier id; a failed create leaves the prior id in place and schedules no cleanup. A stale
  reply — from a closed-and-reopened panel, a superseded save, or a save issued before a rename
  panel opened — writes no note and replaces no recorded id, but it still accounts for the copy
  it made: a saved list that still carries the submitted name and has no recorded id adopts the
  id (the create is that list's only remote copy), while a list that already records a
  different id, or no longer carries the name (deleted or renamed away), has the created
  playlist removed. So a create whose reply the epoch guard keeps from the note line is never
  left as an unreferenced duplicate in the user's library. The new id is stored before any
  cleanup runs.
- When a successful create replaced a list's stored remote id with a different one,
  `save_list_synced` returns a task that calls `AppleMusicService::delete_playlist` for the
  captured old id after the create succeeded, and `RestLibrary::delete_playlist` sends one
  `DELETE /me/library/playlists/{id}` through `HttpTransport::delete` (no body, the id as one
  percent-encoded path segment, never retried). So re-saving updates a list's single Apple Music
  copy instead of adding another. A first save or a save whose old id equals the new one
  schedules no delete; a stale success that created an unreferenced copy returns the same
  cleanup task naming that copy instead (see the previous bullet). `save_list_old_copy_removed`
  reports a failed removal through `remote_copy_removal_report` (the saved list's name, the old
  id, and the cause) while the new id stays recorded and the panel note stays `Saved to Apple
  Music`; neither the local save nor the new remote copy is rolled back, and a failed removal is
  not retried. Renaming a list moves its entry to the new name and, when signed in with a
  recorded id, renames the remote copy as the rename bullet describes; deleting it through the
  panel or the Playlists context menu removes its entry. So no remote-id line survives for a
  list that is gone, and deleting touches no existing remote playlist (an in-flight create's
  stale reply still removes the copy that create made).
- `open_add_to_list` (the browse context menu's `Add to list` row) opens the `ADD TO LIST`
  naming panel for the selected row of `CurrentView::Songs`, `CurrentView::AllSongs`, or
  `CurrentView::RecentlyPlayed`, capturing that row's `Song::id` as the one id in
  `add_to_list_songs`;
  no-op on every other level and with no selected row, and it never falls back to the playing
  track. Opening closes every other transient panel, clears the box and note, and schedules only
  the focus/select work. `add_to_list_name_changed` stores the typed name and clears the note.
  `add_to_list_submitted` is a no-op with the panel closed or no captured song id, refuses like
  the save flow — `Type a name`, `Use it without a colon`, `Use one line`, `Use plain text`, and
  `Use a shorter name` each keep the panel open and change no list — and shows `No such
  playlist` for a name no saved
  list carries. On
  success it appends the captured id to exactly that list's `song_ids`, keeping the list's name
  and stored position, its earlier ids' order, and every other saved list untouched; a duplicate
  id appends a second copy. The panel then closes and clears its song, name, and note. The
  target list's stored name (whose casing may differ from the typed name) keys the lookup in
  `saved_playlist_remotes`: when a session is stored and that map holds an id,
  `add_to_list_submitted` also schedules `append_into`, which calls
  `AppleMusicService::add_playlist_tracks` and `RestLibrary::add_playlist_tracks` to send one
  `POST /me/library/playlists/{id}/tracks` whose body
  (`wire::add_playlist_tracks_body`) carries the one `songs` entry; the request is never
  retried, and `SavedListAppendSynced` reports its outcome through
  `saved_list_append_synced`. A failure is logged with `append_failure_report` and then repairs
  the half-done mirror: `resync_saved_list_copy` replaces the remote copy from the list's stored
  ids through the same create-then-record-then-delete sequence and stale-reply guard a removal
  or reorder uses, so the local copy the failed append already committed is not left missing
  from Apple Music. A success changes no state and schedules nothing. A signed-out player or a
  list with no recorded id sends no Apple Music request and schedules no sync task, so that
  remote copy waits for the next save. Either way the local append and panel close are
  committed first and are never rolled back by a failed request, and no browse fetch is
  scheduled; the shared persist sweep stores the changed `user_playlist=` line. The showing
  rows, selection, playback, and current view are untouched.
- `open_add_all_to_list` (the browse context menu's `Add all to list` row) opens the same
  `ADD TO LIST` panel for the whole showing song level: on `CurrentView::Songs`,
  `CurrentView::AllSongs`, or `CurrentView::RecentlyPlayed` it captures every row's `Song::id` in
  showing order as `add_to_list_songs`, needing no selected row. It is a no-op on every other
  level and while the showing list is loading, failed, or empty, so an incomplete list opens no
  panel and changes no list. Opening closes every other transient panel, clears the box and
  note, and schedules only the focus/select work. `add_to_list_submitted` appends the whole
  captured list to exactly the named saved list, keeping its name and stored position and its
  earlier ids' order, with the appended ids following in showing order and a duplicate id
  appending a second copy. The append is local first, the list's Playlists sentinel count
  follows once, and the panel then closes and clears its ids. A signed-in list with a recorded
  Apple Music id schedules one bulk request: `append_songs_into` calls
  `AppleMusicService::add_playlist_tracks` once with every id, whose one
  `POST /me/library/playlists/{id}/tracks` body carries the ids in showing order. The request is
  never retried, and `SavedListBulkAppendSynced` reports its outcome through
  `saved_list_bulk_append_synced`: a success changes no state and schedules nothing, while a
  failure is logged with `bulk_append_failure_report` (the list's name, the appended count, and
  the cause) and resyncs that list's copy once through the same create-then-record-then-delete
  guard a removal uses. A signed-out player or an unmirrored list sends nothing. The shared
  persist sweep stores the changed `user_playlist=` line; the local append and panel close are
  never rolled back, and no browse fetch runs.
- `add_selected_to_list` (a remote-control `add-to-list` command) appends the selected row of
  `CurrentView::Songs`, `CurrentView::AllSongs`, or `CurrentView::RecentlyPlayed` to the saved list
  whose stored name matches the given name ignoring ASCII case, through the shared
  `append_song_ids_to_saved_list` core `add_to_list_submitted` uses after it finds the list: the id appends last,
  a duplicate appends a second copy, the Playlists sentinel row's count follows, and a signed-in
  list with a recorded Apple Music id schedules the same one `append_into` request. It is a no-op
  with no selected row, off those three views, or with an unknown name, and is a no-op with no
  saved list carrying the name; it never falls back to the playing track. It opens no panel (the
  `ADD TO LIST` panel stays closed), changes no view, selection, or setting, and a refused remote
  name changes no list and sends no Apple Music request.
- `add_current_to_list` (a remote-control `add-current-to-list` command) appends the current
  track (`AppState::current_track`, playing, paused, or restored stopped) to the saved list whose
  stored name matches the given name ignoring ASCII case, through the shared `append_song_ids_to_saved_list`
  core the OPTIONS menu's `Add to list` row feeds and `add_to_list_submitted` uses after it finds
  the list: the id appends last, a duplicate appends a second copy, the Playlists sentinel row's
  count follows, and a signed-in list with a recorded Apple Music id schedules the same one
  `append_into` request. It is a no-op with no current track, when the current track is a synthetic
  `url:` stream, or with an unknown name; it never falls back to a selected row. It opens no panel
  (the `ADD TO LIST` panel stays closed), changes no view, selection, showing rows, playback, or
  setting, and a refused remote name changes no list and sends no Apple Music request.
- `add_all_to_list` (a remote-control `add-all-to-list` command) appends every song id the showing
  level of `CurrentView::Songs`, `CurrentView::AllSongs`, or `CurrentView::RecentlyPlayed` draws, in
  showing order, to the saved list whose stored name matches the given name ignoring ASCII case,
  through the shared `append_song_ids_to_saved_list` core `add_to_list_submitted` uses after it finds the
  list: the ids append last in showing order, a duplicate appends a second copy, the Playlists
  sentinel row's count follows once, and a signed-in list with a recorded Apple Music id schedules
  the same one `append_songs_into` request carrying every appended id. It is a no-op off those three
  views, while the showing list is loading, failed, or empty, or with an unknown name; it never
  falls back to the playing track. It opens no panel (the `ADD TO LIST` panel stays closed), changes
  no view, selection, playback, or setting, and a refused remote name changes no list and sends no
  Apple Music request.
  no view, selection, playback, or setting, and a refused remote name changes no list and sends no
  Apple Music request.
- `add_list_to_list` (a remote-control `add-list-to-list` command) appends every stored song id of the
  selected `Playlists` saved list, in stored order, to the saved list whose stored name matches the given
  name ignoring ASCII case. It resolves the source through the same private `selected_saved_list_song_ids`
  the context menu's `Add list to list` opener uses and clones its ids before appending through the shared
  `append_song_ids_to_saved_list` core `add_to_list_submitted` uses after it finds the list: the ids append last in stored
  order, a duplicate appends a second copy, a target named the same as the source gains the cloned ids after
  its existing ones, the Playlists sentinel row's count follows once, and a signed-in list with a recorded
  Apple Music id schedules the same one `append_songs_into` request carrying every appended id. It is a
  no-op off `Playlists`, on a library playlist row, with no selected row, for a source list storing no ids,
  or with an unknown name; it schedules no fetch. It opens no panel (the `ADD TO LIST` panel stays closed),
  changes no view, selection, showing rows, or playback, and a refused remote name changes no list and sends
  no Apple Music request. Pinned by the remote `add_list_to_list` tests in
  `src/ui/tests/add_list_to_list_tests.rs`.
- `add_group_to_list` (a remote-control `add-group-to-list` command) appends every song id of the
  selected `Genres`, `Years`, or `Composers` row, in the group's stored order, to the saved list
  whose stored name matches the given name ignoring ASCII case. It resolves the row through the
  same private `selected_group_song_ids` the context menu's `Add genre to list` opener uses, then
  appends through the shared `append_song_ids_to_saved_list` core `add_to_list_submitted` uses after it
  finds the list: the ids append last in stored order, a duplicate appends a second copy, the
  Playlists sentinel row's count follows once, and a signed-in list with a recorded Apple Music id
  schedules the same one `append_songs_into` request carrying every appended id. It is a no-op off
  those three views, with no selected row, on a stale epoch, for a group with no songs, or with an
  unknown name; it schedules no fetch. It opens no panel (the `ADD TO LIST` panel stays closed),
  changes no view, selection, showing rows, or playback, and a refused remote name changes no list
  and sends no Apple Music request.
- `append_song_ids_to_saved_list` is the target-resolution core every remote `add-*-to-list` command
  and the remote `add-album-to-list` and `add-artist-to-list` replies share: given a saved-list name
  and a non-empty id list, it finds the saved list whose stored name matches ignoring ASCII case and
  pushes the ids last through the same private `append_songs_at` core `add_to_list_submitted` uses, so a duplicate adds another
  copy, the Playlists sentinel row's count follows once, and a signed-in list with a recorded
  Apple Music id schedules the same one `append_songs_into` request carrying every appended id.
  An empty id list or an unknown name changes no list and schedules nothing. The album command's
  fetch (`selection::add_selected_album_to_list_remote`) resolves the selected album row on
  `Albums`, `All Albums`, or `RecentlyAdded`, captures the stored session, and fetches the
  album's songs without clearing, loading, or storing any `BrowseList`; its reply
  (`fetch::album_songs_to_add_remote_loaded`) appends only while the stored session still equals
  the captured one and the named list still exists. The artist command's fetch
  (`selection::add_selected_artist_to_list_remote`) resolves the selected row on `Artists` the
  same way and fetches the artist's songs in album order, and its reply
  (`fetch::artist_songs_to_add_remote_loaded`) shares the same append and session/name checks
  through `fetch::append_remote_songs_to_saved_list`, so a sign-in, sign-out, rename, or delete
  during either fetch appends nothing. Pinned by the remote album and artist append tests in
  `src/ui/tests/browse_context_tests.rs` and `src/ui/tests/saved_list_bulk_append_tests.rs`.
- A mistyped `--add-…-to-list` name is refused client-side before the socket is resolved: when
  the settings file is readable and the name matches no saved list ignoring ASCII case — the
  server's own `saved_playlist_index` rule — the command exits with status 2 and
  `--<flag> takes a saved list name, not "<name>"`, naming the nearest saved list when one is
  within two edits, over the saved lists in stored order; there is no built-in list name table,
  so every refusal names a saved list or none. When no settings file is readable the command is
  sent exactly as before, the loader's own stderr reports stand, and each handler's no-op for an
  unknown name is unchanged.
- The recorded remote playlist ids are account-bound. Boot adoption restores
  `saved_playlist_remotes` only when the stored session's user token equals the saved
  `music_kit_user_token=` line — the saved-token reseed, the one arrival path that names the
  same account the ids came from. A browser sign-in that already replaced the session, a
  sign-out, or a launch that stored no session leaves no such proof, so adoption keeps the
  saved lists but starts with no remote ids. The panel's `Sign in again`/`Sign in` press and
  its `Sign out` row also clear the map: the flow may reach another account, and a command
  that lands after the new session is stored must not append, rename, or delete the previous
  account's playlist. The press keeps the cleared map, so a failed flow (which stores no fresh
  session) restores it, and while the flow is pending a settings save writes that press-time
  snapshot (merged under any id a save recorded during the flow) instead of the cleared map, so
  a player killed or closed before the reply cannot leave the file without ids the failed flow
  would restore. A list deleted or renamed while the flow is pending updates that snapshot too,
  so the pending save cannot keep a stale line and a failed flow cannot restore an id for a list
  that is gone or under its old name. A successful flow leaves it cleared because the new session may name another
  account, clearing it again because a save or resync reply that landed while the flow waited
  ran under the previous session and may have recorded an id after the press-time clear.
  The local lists always stay and can be saved again.
- `delete_list_submitted` (the panel's `Delete` button) removes the saved list matching the
  trimmed typed name case-insensitively, exactly that entry in stored position, and persists via
  the shared persist sweep; it refuses like the save flow — an empty name shows `Type a name`, a
  name containing `:` shows `Use it without a colon`, a name carrying a `\n` or `\r` (a
  multi-line paste) shows `Use one line`, any other control character shows `Use plain text`, and
  a trimmed name over `settings::MAX_NAME_BYTES` (4096) bytes shows `Use a shorter name`
  — each with no removal, a name no saved list
  carries shows `No such playlist` with the panel staying open and the typed name kept, and the
  button acts only while the panel is open. Deleting a list whose songs are currently showing
  touches only the saved list: the showing rows, the playing track, and the transport are
  untouched, like a removed preset's applied curve. When the deleted list's ids are still
  resolving after the user backed out of its Songs view, that resolution is cancelled through
  `cancel_pending_resolution` exactly as `delete_selected_saved_list` cancels it (the hidden
  songs buffer is stored empty and the songs generation moves on), so a reply that lands after
  the entry is gone cannot switch back to Songs and show the deleted list; a different saved
  list's pending resolution is left alone.
- `delete_selected_saved_list` (the Playlists context menu's `Delete list` row and the remote
  `delete-list` command) removes the saved
  list the selected sentinel row names, and that row, through
  `BrowseList::remove_selected_row`. It acts only while `CurrentView::Playlists` shows, the
  selected row exists, its id is `SAVED_PLAYLIST_ROW_ID`, and a saved list still carries the
  row's name; a library playlist row, no selection, or another view changes nothing. It
  schedules no work and opens no panel, and the shared persist sweep stores the shortened list.
- `move_selected_saved_list` (the Playlists context menu's `Move list up`, `Move list down`,
  `Move list to top`, and `Move list to bottom` rows, and the remote `move-list-up`,
  `move-list-down`, `move-list-to-top`, and `move-list-to-bottom` commands) moves the selected
  saved list to its `SavedListMove` destination: the neighbouring stored position for `Up`/`Down`,
  `0` for `Top`, or `len - 1` for `Bottom`. It rebuilds the sentinel rows and re-selects the moved
  row at its new position, rotating the stored slice between the current and destination
  positions so every other saved list keeps its relative order. It acts only under the same
  selected-sentinel gate as `delete_selected_saved_list`, only while
  `BrowseList::in_library_order` is true, and only when the destination differs from the current
  index; a library playlist row, an edge row, a lone saved list, another view, or a
  sorted/reversed/shuffled/row-moved Playlists list changes nothing. Remote ids and pending
  resolutions are keyed by name, so the move leaves them alone, and the shared persist sweep
  stores the new `user_playlist=` order.
  When the deleted list's ids are still resolving, `cancel_pending_resolution` invalidates that
  resolution (the shared songs list's generation moves on and its hidden buffer is stored
  empty), so a reply that lands after the row is gone cannot switch back to Songs and show the
  deleted list; a different saved list's pending resolution is left alone. The panel's typed-name
  `Delete` cancels the same way. The showing songs, playback, the
  current view, the played history, the browse cache, every other saved list, and the library's
  playlists are untouched, and no Apple Music request is sent.
- `rename_list_selected` (the Playlists context menu's `Rename list` row) opens the naming panel
  in rename mode for the saved list the selected sentinel row names. It acts only while
  `CurrentView::Playlists` shows, the selected row exists, its id is `SAVED_PLAYLIST_ROW_ID`, and
  a saved list still carries the row's name; no selection, a library playlist row, or another
  view changes nothing. Opening closes every other transient panel, seeds the box with the row's
  exact stored name (selected so typing replaces it), records that name as
  `WinampPlayer::rename_list_target`, starts a fresh Apple Music sync session
  (`save_list_sync_epoch` bumps, so a save reply issued before this panel opened changes no
  note), and schedules only the focus/select work.
- `rename_list_submitted` commits rename mode: it is a no-op with the panel closed or no target,
  and refuses like the save flow — an empty name (`Type a name`), a name containing `:`
  (`Use it without a colon`), a line-break name (`Use one line`), any other control
  character (`Use plain text`), and a trimmed name over `settings::MAX_NAME_BYTES` (4096) bytes
  (`Use a shorter name`) each keep the panel open and change nothing. A target whose saved list has disappeared closes the panel and changes nothing,
  and a new name case-insensitively matching a *different* saved list shows `A list has that
  name` and changes nothing. Otherwise the target entry takes the trimmed name in place, keeping
  its song ids and stored position, and the showing Playlists sentinel row with the old name is
  renamed while library rows are left alone; renaming to the target's own name in a new casing is
  accepted. The panel then closes with the target cleared. When the player is signed in, the new
  name differs exactly from the entry's stored name, and `saved_playlist_remotes` holds an id
  under that stored name, `rename_list_submitted` also schedules `rename_remote`, which calls
  `AppleMusicService::rename_playlist` to send one `PATCH /me/library/playlists/{id}` through
  `RestLibrary::rename_playlist` and `HttpTransport::patch` — the id as one percent-encoded path
  segment, the new name in `wire::rename_playlist_body`, never retried; `SavedListRenamed`
  reports its outcome through `saved_list_renamed`. A failure is logged with
  `rename_failure_report` and schedules nothing. A success whose list now carries a newer local
  name (two renames of one list can be in flight together and finish out of order) schedules
  one reconciliation rename to that current name, so the remote copy converges on the newest
  local name even when an older request lands last; a success whose name is still current
  schedules nothing. A signed-out player, an unmirrored list, a
  case-only rename, and an identical name schedule no request. Either way the local rename, the
  moved remote id, and the panel close are committed first and are never rolled back by a failed
  request, no fetch is scheduled, and the shared persist sweep stores the renamed
  `user_playlist=` line. If the renamed list's ids are still
  resolving, the pending resolution is re-recorded under the new name, so deleting the renamed
  list still cancels that reply.
- `rename_selected_saved_list` (the remote `rename-list` command) renames the saved list the
  selected Playlists sentinel row names to its trimmed argument through the same commit as
  `rename_list_submitted`, but without opening or prefilling the naming panel. It acts only
  while `CurrentView::Playlists` shows, the selected row's id is `SAVED_PLAYLIST_ROW_ID`, and a
  saved list still carries the row's name; another view, no selection, a library playlist row,
  and a stale sentinel change nothing. The entry keeps its song ids and stored position, its
  sentinel row and `saved_playlist_remotes` id move to the new name, and a pending resolution is
  re-recorded under it. A casing-only change to the target's own name is accepted; an empty,
  colon-bearing, or control-character-bearing name and a name another saved list carries change nothing
  and draw no note. Signed in with a recorded remote id and a changed name it schedules the same
  `rename_remote` request; signed out or unmirrored it renames only locally. It opens no panel,
  schedules no fetch, and leaves the panel's box, note, target, and sync epoch untouched.
- The persisted form is a `user_playlist=<name>:<id>,<id>,…` line per saved list; the file is
  line-based, so the writer flattens `\r`/`\n` to spaces in both a saved list's name and its
  song ids (the naming panel refuses a control-character name outright and the loader skips a
  hand-edited one; the ids are copied verbatim from the showing list with no panel to refuse
  at, so the writer guard is their only defense). Parsing trims the name and skips a line
  without a `:`, a whitespace-only name, a name carrying a control character, or an empty id
  list, keeps a whole list round-tripping through `to_text` → `from_text` untouched,
  and keeps only the leading 4,096 ids of a single
  `user_playlist=` line, stopping the split past them. The line is unbounded up to the settings
  file's 1 MiB read cap, so a damaged or hand-edited row could otherwise seed hundreds of
  thousands of ids; 4,096 sits above the 1,000 rows a full browse fetch can read (`MAX_PAGES` ×
  Apple's 100-item page cap), so no list the player wrote is ever cut, and the next save writes
  only the kept ids. Each saved list whose signed-in save created a playlist also has a
  `user_playlist_remote=<name>:<playlist-id>` line, written after every `user_playlist=` line
  in the map's name order and only for a non-empty name and id; both halves are flattened
  through `one_line`. Parsing trims both halves and skips a line without a `:`, a whitespace-only
  name or id, a name or id carrying a control character, or a name no
  already-parsed `user_playlist=` line carries — so a remote line placed before its saved-list
  line is skipped, and a file the writer produced reads back — and a later line for the same
  name replaces an earlier one.
- Every Playlists fetch that lands appends one sentinel row (`id: SAVED_PLAYLIST_ROW_ID`, the
  saved name) per saved list after the library's rows; the rows render with continued numbering
  and the footer counts them. A failed fetch stores the report instead, so no sentinel exists
  against a list that never landed.
- Opening a saved list clears the songs buffer, issues a songs-request generation, resolves each
  id in saved order through `try_resolve_songs` (a batch above
  `WHOLE_LIBRARY_RESOLVE_THRESHOLD` first resolves against one whole-library read and requests
  only the ids that read omits), drops the ids Apple Music answers 404 for, and
  stores the songs through the group path under `SongsOrigin::UserPlaylist(name)`, where `name`
  is the saved list's stored name, wrapped in
  `BrowseReply` so a newer songs request supersedes the reply. The remote `open-list` command
  reaches this same path through `handlers::save_list::open_saved_list`, matching the stored name
  ignoring ASCII case and using the stored casing as the origin; a name no saved list carries
  changes nothing and schedules no task. The list's name and that
  generation are recorded as the pending resolution while it runs and cleared when its reply is
  stored, so deleting the list can invalidate exactly that reply; renaming the list updates the
  recorded name once the stored list is renamed, so the delete check still matches after a rename. The whole resolution is bounded by
  `SAVED_LIST_RESOLVE_TIMEOUT` (the browse fetches' `FETCH_TIMEOUT`): a resolution still running
  when the bound expires maps to `Message::SongsLoadFailed` carrying the fetch timeout's report
  naming the saved list, echoed to stderr, so the songs panel shows a failed list instead of
  loading forever. A lookup that fails for any other reason (a transport error, a timeout, an
  unreadable reply) fails the list the same way through `fetch_failure_report`, naming the saved
  list and the failed id, rather than opening a shortened list with no error. Back returns to the Playlists
  view, and the rows play, sort, reverse, shuffle, and report exactly like a genre's songs.
  The panel is modal and its flag is never persisted.
- The Playlists level's `Play list` row on a saved list's sentinel resolves the list through the
  same clear-then-issue path with playback: `handlers::save_list::play_saved_list` matches the
  stored name ignoring ASCII case, routes through the saved row's shared body, and maps a
  successful resolution to `Message::UserPlaylistPlaybackLoaded` (a timeout still maps to
  `Message::SongsLoadFailed`). That reply is applied only while the songs list still holds the
  request's generation and `CurrentView::Songs` is showing, exactly like
  `Message::UserPlaylistLoaded`; it stores the songs under `SongsOrigin::UserPlaylist(name)`
  through the group path and starts row 0 through the playback handler. An empty list stores its
  empty Songs view and starts nothing, and a failed or timed-out resolution reports the failed
  songs list and plays nothing. A name no saved list carries, a non-`Playlists` view, and no
  selected row schedule nothing. The remote `play-list` command reaches this same
  `handlers::save_list::play_saved_list` handler, matching the stored name ignoring ASCII case and
  using the stored casing as the origin; a name no saved list carries changes nothing and
  schedules no task.
- Delete on a saved list's songs edits that saved list. With the list's songs showing under
  `SongsOrigin::UserPlaylist(name)` and no search active, the selected row's removal also drops
  the song's first stored id from the saved list named `name`
  (`handlers::save_list::remove_saved_list_song`), keeping the list's name, stored position, and
  the order of its surviving ids. A duplicated id loses one occurrence; removing the last song
  removes the whole saved list and its Playlists sentinel row, since an empty id list is not
  persisted. The shared persist sweep stores the shortened `user_playlist=` line, so reopening
  the list and the next launch show the shortened list. When the list is signed in with a
  recorded Apple Music copy, the same Delete also replaces that remote copy through
  `resync_saved_list_copy`: one create holds the surviving ids in stored order, and
  `saved_list_copy_resynced` records the reply's new id and removes the old copy only while the
  list still holds those ids and `saved_playlist_remotes` still maps the name to the old id; a
  superseded reply stores nothing and removes the copy it created, so the list keeps one current
  copy. A failed create is logged through `saved_list_copy_failure_report` and leaves the shortened
  local list and the old remote copy as they were; a signed-out list, an unmirrored list, and a
  removal that drops the list send no request and leave the remote copy alone. A search result
  over the list, every other origin, and Ctrl+Shift+Delete leave every saved list's ids untouched.
  `Remove duplicates` on the same saved list's songs is Delete's sibling: when
  `remove_saved_list_duplicates` actually shortens the stored ids and the list is signed in with a
  recorded Apple Music copy, it replaces the remote copy through the same
  `resync_saved_list_copy` create-then-record-then-delete sequence and stale-reply guard;
  a signed-out list, an unmirrored list, a list with no duplicate, and a search result over the
  list send no request. `Crop` on the same saved list's songs is Delete's sibling too: when
  `retain_saved_list_song` actually shortens the stored ids and the list is signed in with a
  recorded Apple Music copy, it replaces the remote copy through the same
  `resync_saved_list_copy` sequence and stale-reply guard; a signed-out list, an unmirrored list,
  a list already holding only that song, and a search result over the list send no request.
- A row move on a saved list's songs keeps the move: with the list showing in stored order
  (`CurrentView::Songs`, no search active, `SongsOrigin::UserPlaylist(name)`, and its `song_ids`
  equal to the showing rows' ids one-for-one in order),
  `handlers::save_list::showing_saved_list_in_stored_order` names the list and a move that changed
  the selection calls `handlers::save_list::reorder_showing_saved_list` to replace its stored ids
  with the shown order. The row count does not change, so no Playlists sentinel edit is needed,
  and the shared persist sweep stores the new `user_playlist=` line, so reopening the list and the
  next launch keep the move. When the list is signed in with a recorded Apple Music copy, the
  move batches `resync_saved_list_copy` with the reveal, so the copy is replaced through the same
  create-then-delete sequence and stale guard as a removal: a second move before the first reply
  lands rewrites the ids again, and the superseded create's copy is removed so one recorded id
  and one remote copy remain. A sorted, reversed, shuffled, or searched view, a list with a stored
  id that did not resolve into a row, and every other origin move one-shot and leave the stored
  ids, the recorded remote id, and the settings unchanged with no request.
- The `ADD TO LIST` panel draws its saved-list pick list beneath the box:
  `views::view_add_to_list_overlay` passes `WinampPlayer::saved_playlists` to
  `views::modal::view_naming_panel_with`, which draws the shared naming rows with that content
  after the note line and before the button row. With no saved list stored it draws no pick
  list; otherwise it draws a `Saved lists` label and one chrome button per saved list in stored
  order, each publishing `Message::AddToListNameChanged` with the list's full stored name
  (`views::saved_list_pick_label` clips a drawn label longer than 28 characters to 27 plus
  `…`). The rows sit in a fixed-height `playlist_scrollable_style` scroller, so a long
  saved-list set scrolls while the `Save`/`Close` row stays drawn. A pick changes only the box
  and clears the note through the existing name-change handler; it appends nothing and closes
  nothing, and typing still replaces the picked name.
- While the `ADD TO LIST` panel is open, plain Up and Down (no Control, Alt, or Logo) move the
  `WinampPlayer::add_to_list_selected` highlight over the stored lists and fill the box with the
  highlighted list's full stored name — exactly what a click does — clearing the note: from
  `None`, Down takes the first list and Up the last, and a move steps one row and clamps at both
  ends, re-clamped against the stored lists' current count so a stale index names no missing row.
  Each move schedules the pick list's minimal reveal — the same rule the browse list uses, over
  the list's widget id and row geometry — so the highlighted row scrolls fully into view only
  when it is not already fully visible. The panel's mapper, `message_for_add_to_list_with`,
  captures only those two keys: Enter is never captured, because it is the name box's submit path
  (`chrome_text_input`'s submit to `Message::AddToListSubmitted`), and Escape keeps closing the
  panel through the shared transient-panel closer. The two selection messages join the OPTIONS
  menu's captured-event allowance in `subscriptions::route_key`, so navigation routes while the
  name box has focus. A keystroke in the box, closing the panel, and reopening it clear the
  highlight; a submit — refused or successful — leaves it alone. The highlighted row draws with
  the OPTIONS menu's row-highlight style, while a mouse pick carries no highlight. A closed panel
  or an empty saved-list set ignores both moves, and a pick move never appends: after a Down
  fills the box, one Enter appends the captured songs exactly once.

**Enforced by.** `Settings::saved_playlists` and `Settings::saved_playlist_remotes` (with their
`set_` setters) and `settings::text`'s `user_playlist` and `user_playlist_remote` line handling
(`parse_user_playlist`, `parse_user_playlist_remote`, capped by `parse_ids_capped`),
`wire::parse_created_playlist_id`, `WinampPlayer::saved_playlist_remotes`,
`WinampPlayer::adopt_saved_settings`, `handlers::preferences::sign_out`,
`handlers::browse::sign_in::sign_in_again`, `Message::SavedListCopyResynced`,
`AppleMusicService::delete_playlist`, `RestLibrary::delete_playlist`,
`HttpTransport::delete`, `AppleMusicService::add_playlist_tracks`,
`RestLibrary::add_playlist_tracks`, `wire::add_playlist_tracks_body`,
`AppleMusicService::rename_playlist`, `RestLibrary::rename_playlist`,
`HttpTransport::patch`, `wire::rename_playlist_body`,
`naming::checked_name`, `handlers::save_list::{toggle_save_list, save_list_name_changed, save_list_submitted,
save_showing_list_as, commit_showing_list,
sync_into, save_list_synced, save_list_old_copy_removed, remote_copy_removal_report,
sync_failure_report, append_into, saved_list_append_synced, append_failure_report,
resync_saved_list_copy, saved_list_copy_resynced, saved_list_copy_failure_report,
showing_saved_list_in_stored_order, reorder_showing_saved_list,
rename_remote, saved_list_renamed, rename_failure_report,
delete_list_submitted,
delete_selected_saved_list, move_selected_saved_list, rename_list_selected,
rename_list_submitted, rename_selected_saved_list, open_add_to_list,
add_to_list_name_changed, add_to_list_selection_up,
add_to_list_selection_down, add_to_list_submitted,
close_add_to_list, add_selected_to_list, add_current_to_list, add_all_to_list, append_song_ids_to_saved_list,
add_selected_album_to_list_remote, album_songs_to_add_remote_loaded, append_song_at,
saved_playlist_index, user_playlist_selected,
user_playlist_selected_with, play_saved_list,
user_playlist_loaded, user_playlist_playback_loaded, remove_saved_list_song,
resolve_into, resolve_into_with, SAVED_LIST_RESOLVE_TIMEOUT}`,
`handlers::browse::{selection::{playlist_selected, play_selected_playlist,
playlist_songs, show_group_songs}, switch_view}`,
`handlers::browse::fetch::{playlists_loaded, playlist_playback_loaded}`, and
`browse::BrowseReply`'s re-check for `Message::UserPlaylistLoaded`,
`Message::UserPlaylistPlaybackLoaded`, `Message::PlaylistPlaybackLoaded`, and
`Message::SongsLoadFailed`.

**Pinned by.**
- `a_failed_saved_list_lookup_fails_the_songs_list_instead_of_shortening_it` (in `src/ui/tests/saved_list_resolution_tests.rs`)
- `ctrl_s_opens_and_closes_the_save_list_panel` (in `src/ui/tests/save_list_tests.rs`)
- `ctrl_s_is_a_noop_without_a_saveable_songs_list` (in `src/ui/tests/save_list_tests.rs`)
- `toggle_save_list_is_a_noop_without_a_saveable_flat_song_list` (in `src/ui/tests/save_list_tests.rs`)
- `the_save_list_panel_opens_on_the_flat_song_lists` (in `src/ui/tests/save_list_tests.rs`)
- `save_list_submitted_saves_the_flat_song_lists_ids` (in `src/ui/tests/save_list_tests.rs`)
- `save_showing_list_as_saves_the_showing_ids_without_the_panel` (in `src/ui/tests/save_list_tests.rs`)
- `save_showing_list_as_saves_the_flat_song_lists_ids` (in `src/ui/tests/save_list_tests.rs`)
- `save_showing_list_as_replaces_the_named_list_in_place` (in `src/ui/tests/save_list_tests.rs`)
- `save_showing_list_as_is_a_noop_for_every_refused_case` (in `src/ui/tests/save_list_tests.rs`)
- `a_signed_in_save_list_as_posts_once_and_records_the_created_playlist` (in `src/ui/tests/save_list_remote_tests.rs`)
- `message_for_maps_ctrl_s_to_save_list` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `a_saved_save_list_chord_replaces_ctrl_s` (in `src/ui/shortcuts/tests/panel_shortcuts_tests.rs`)
- `delete_selected_saved_list_removes_the_row_and_the_saved_entry` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `delete_selected_saved_list_is_a_noop_off_the_playlists_view_or_without_a_saved_selection` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `a_deleted_saved_lists_in_flight_resolution_does_not_reopen_it` (in `src/ui/tests/saved_list_open_tests.rs`)
- `deleting_another_saved_list_keeps_a_pending_resolution` (in `src/ui/tests/saved_list_open_tests.rs`)
- `deleting_a_list_whose_resolution_was_superseded_keeps_the_newer_fetch` (in `src/ui/tests/saved_list_open_tests.rs`)
- `rename_list_selected_prefills_the_panel_with_the_rows_name` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_list_submitted_renames_in_place_keeping_ids_and_order` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_list_submitted_changes_only_its_own_name_case` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_list_submitted_refuses_blank_colon_line_break_and_taken_names` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `checked_name_refuses_a_trimmed_name_over_the_cap` (in `src/ui/naming.rs`)
- `checked_name_measures_the_name_cap_in_bytes_not_characters` (in `src/ui/naming.rs`)
- `rename_list_submitted_is_a_noop_with_the_panel_closed_or_a_stale_target` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_selected_saved_list_renames_in_place_without_the_panel` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_selected_saved_list_changes_only_its_own_name_case` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_selected_saved_list_refuses_taken_and_invalid_names` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `rename_selected_saved_list_is_a_noop_off_a_live_saved_sentinel` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `a_signed_in_remote_rename_of_a_mirrored_list_renames_the_remote_playlist` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_remote_rename_of_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `the_add_to_list_row_opens_the_panel_for_the_selected_song` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_selected_is_a_noop_on_other_views_or_without_a_selection` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_submitted_appends_the_id_keeping_name_and_order` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_submitted_appends_a_second_copy_of_an_existing_id` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_submitted_refuses_blank_colon_line_break_and_unknown_names` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_submitted_is_a_noop_with_the_panel_closed_or_no_target` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_all_to_list_opens_the_panel_carrying_every_showing_id` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_is_a_noop_on_a_loading_failed_or_empty_song_list` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_submitted_appends_every_id_in_showing_order` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_submitted_appends_a_second_copy_of_an_existing_id` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_selected_to_list_appends_the_selected_id_case_insensitively` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_selected_to_list_appends_a_second_copy_of_an_existing_id` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_selected_to_list_updates_the_showing_playlists_sentinel_count` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_selected_to_list_schedules_the_mirrored_append_when_signed_in` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_selected_to_list_sends_no_request_when_signed_out` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_selected_to_list_is_a_noop_for_unknown_names_other_views_or_no_selection` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_current_to_list_remote_appends_the_current_id_with_the_panel_closed` (in `src/ui/tests/add_to_list_current_tests.rs`)
- `add_current_to_list_remote_keeps_a_duplicate_and_the_targets_casing` (in `src/ui/tests/add_to_list_current_tests.rs`)
- `add_current_to_list_remote_is_a_noop_without_a_current_track_a_url_track_or_an_unknown_name` (in `src/ui/tests/add_to_list_current_tests.rs`)
- `add_current_to_list_remote_schedules_one_remote_append_and_none_signed_out` (in `src/ui/tests/add_to_list_current_tests.rs`)
- `add_all_to_list_remote_appends_every_showing_id_with_the_panel_closed` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_remote_keeps_a_duplicate_and_the_showing_order` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_remote_is_a_noop_for_unknown_names_other_views_and_empty_lists` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_all_to_list_remote_schedules_one_bulk_remote_append_and_none_signed_out` (in `src/ui/tests/add_to_list_all_tests.rs`)
- `add_list_to_list_remote_appends_every_source_id_with_the_panel_closed` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `add_list_to_list_remote_keeps_a_duplicate_and_appends_a_self_target_after_itself` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `add_list_to_list_remote_schedules_one_bulk_append_and_none_signed_out` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `add_list_to_list_remote_is_a_noop_off_playlists_on_a_library_row_with_no_selection_an_empty_source_or_an_unknown_target` (in `src/ui/tests/add_list_to_list_tests.rs`)
- `a_remote_album_append_fetches_the_selected_album_without_changing_the_view` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `a_remote_album_append_is_a_no_op_off_the_album_levels_with_no_row_or_an_unknown_name` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `an_album_append_remote_reply_appends_every_album_id_in_order` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `an_album_append_remote_reply_keeps_a_duplicate_and_appends_nothing_when_empty` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `an_album_append_remote_reply_drops_a_renamed_list_or_a_changed_session` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `an_album_append_remote_reply_mirrors_one_bulk_request` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `a_signed_in_append_to_a_mirrored_list_posts_the_song` (in `src/ui/tests/saved_list_song_append_tests.rs`)
- `adopting_saved_settings_restores_the_remote_ids` (in `src/ui/tests/save_list_remote_tests.rs`)
- `adopting_saved_settings_drops_remote_ids_the_stored_session_does_not_own` (in `src/ui/tests/save_list_remote_tests.rs`)
- `preferences_sign_out_clears_the_session_and_the_saved_token` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `signing_in_again_after_signing_out_restores_the_session_and_the_panel` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `an_append_to_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_song_append_tests.rs`)
- `append_failure_report_names_the_song_list_and_cause` (in `src/ui/tests/saved_list_song_append_tests.rs`)
- `a_failed_append_replaces_the_mirrored_lists_apple_music_copy` (in `src/ui/tests/saved_list_song_append_tests.rs`)
- `a_signed_in_bulk_append_posts_every_id_in_one_request` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `a_bulk_append_to_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `bulk_append_failure_report_names_the_list_count_and_cause` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `a_failed_bulk_append_resyncs_the_mirrored_lists_copy_once` (in `src/ui/tests/saved_list_bulk_append_tests.rs`)
- `a_signed_in_rename_of_a_mirrored_list_renames_the_remote_playlist` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_rename_to_the_same_name_sends_no_request` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_rename_of_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_refused_rename_sends_no_request` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_failed_rename_keeps_the_local_rename_and_schedules_nothing` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `an_older_rename_success_reconciles_the_remote_to_the_current_name` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_rename_success_for_a_removed_playlist_id_schedules_nothing` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `a_rename_success_after_sign_out_schedules_nothing` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `rename_failure_report_names_the_list_and_cause` (in `src/ui/tests/saved_list_remote_rename_tests.rs`)
- `add_playlist_tracks_posts_through_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_playlist_writes.rs`)
- `add_playlist_tracks_without_a_session_is_an_auth_error_and_issues_no_request` (in `src/apple_music/tests/browse_rest_playlist_writes.rs`)
- `add_playlist_tracks_body_carries_the_ids_in_order` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `add_playlist_tracks_posts_to_the_encoded_playlist_tracks_endpoint` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `add_playlist_tracks_reports_an_auth_failure_without_retrying` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `add_playlist_tracks_surfaces_a_transport_failure_verbatim` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `closing_the_panel_clears_its_song_name_and_note` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_overlay_draws_its_heading_note_and_buttons` (in `src/ui/views/tests/chrome.rs`)
- `add_to_list_overlay_lists_saved_lists_and_a_pick_fills_the_box` (in `src/ui/views/tests/chrome.rs`)
- `add_to_list_overlay_draws_no_pick_list_without_saved_lists` (in `src/ui/views/tests/chrome.rs`)
- `a_long_saved_list_name_draws_clipped_and_a_pick_fills_the_full_name` (in `src/ui/views/tests/chrome.rs`)
- `add_to_list_overlay_save_and_close_publish_their_messages` (in `src/ui/views/tests/chrome.rs`)
- `add_to_list_overlay_highlights_only_the_selected_pick_row` (in `src/ui/views/tests/chrome.rs`)
- `add_to_list_first_down_fills_and_highlights_the_first_list` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_selection_steps_clamp_at_both_ends` (in `src/ui/tests/add_to_list_tests.rs`)
- `a_keystroke_in_the_box_clears_the_highlight_and_the_next_down_starts_over` (in `src/ui/tests/add_to_list_tests.rs`)
- `add_to_list_selection_is_a_noop_with_the_panel_closed_or_no_lists` (in `src/ui/tests/add_to_list_tests.rs`)
- `a_stale_highlight_index_never_names_a_missing_row` (in `src/ui/tests/add_to_list_tests.rs`)
- `enter_after_a_pick_appends_the_captured_songs_exactly_once` (in `src/ui/tests/add_to_list_tests.rs`)
- `a_refused_submit_leaves_the_pick_highlight_alone` (in `src/ui/tests/add_to_list_tests.rs`)
- `message_for_add_to_list_maps_up_down_and_leaves_enter_to_the_box` (in `src/ui/shortcuts/tests.rs`)
- `add_to_list_navigation_joins_the_captured_event_allowance` (in `src/ui/tests/subscriptions_tests.rs`)
- `pick_row_top_starts_at_the_padding_and_steps_by_one_row_and_gap` (in `src/ui/handlers/save_list/append/panel.rs`)
- `a_pick_row_above_the_viewport_reveals_at_its_top` (in `src/ui/handlers/save_list/append/panel.rs`)
- `a_pick_row_below_the_viewport_reveals_at_its_bottom` (in `src/ui/handlers/save_list/append/panel.rs`)
- `a_visible_pick_row_needs_no_scroll` (in `src/ui/handlers/save_list/append/panel.rs`)
- `closing_or_reopening_the_naming_panel_drops_the_rename_mode` (in `src/ui/tests/saved_list_rename_tests.rs`)
- `the_root_view_draws_the_rename_panel_for_a_rename_target` (in `src/ui/tests/overlay_tests.rs`)
- `context_rows_for_offers_list_actions_only_for_a_selected_saved_playlist` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `move_rows_draw_only_for_a_side_with_a_stored_neighbour` (in `src/ui/views/tests/browse_context.rs`)
- `a_delete_list_row_removes_the_selected_saved_playlist_and_closes_the_menu` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `a_delete_list_row_changes_nothing_for_a_library_row_or_no_selection` (in `src/ui/tests/browse_context_saved_list_rows_tests.rs`)
- `a_selected_saved_playlist_draws_its_list_rows` (in `src/ui/views/tests/browse_context.rs`)
- `move_selected_saved_list_swaps_neighbours_and_keeps_the_moved_row_selected` (in `src/ui/tests/saved_list_order_tests.rs`)
- `move_selected_saved_list_to_edges_shifts_and_reselects` (in `src/ui/tests/saved_list_order_tests.rs`)
- `move_selected_saved_list_is_a_noop_without_a_neighbour_or_in_stored_order` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_commands_reorder_the_selected_saved_list` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_to_edge_commands_shift_and_reselect` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_commands_are_noops_without_a_saved_neighbour` (in `src/ui/tests/saved_list_order_tests.rs`)
- `remote_move_list_to_edge_commands_are_noops_off_playlists_at_edges_and_out_of_order` (in `src/ui/tests/saved_list_order_tests.rs`)
- `a_moved_saved_list_persists_its_new_order` (in `src/ui/tests/saved_list_persist_tests.rs`)
- `a_hung_saved_list_resolution_reports_a_failed_songs_list` (in `src/ui/tests/saved_list_resolution_tests.rs`)
- `the_saved_list_resolution_shares_the_browse_fetch_bound` (in `src/ui/tests/saved_list_resolution_tests.rs`)
- `remote_open_list_opens_the_named_saved_list` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_open_list_matches_ignoring_case_and_is_a_noop_unknown` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_play_list_plays_the_named_saved_list` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_play_list_is_a_noop_for_an_unknown_name` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_play_list_of_an_empty_saved_list_starts_nothing` (in `src/ui/tests/saved_list_open_tests.rs`)
- `a_sentinel_play_row_plays_the_saved_lists_first_song` (in `src/ui/tests/saved_list_open_tests.rs`)
- `playing_an_empty_saved_list_shows_no_rows_and_starts_nothing` (in `src/ui/tests/saved_list_open_tests.rs`)
- `a_saved_list_play_reply_after_back_starts_nothing` (in `src/ui/tests/saved_list_open_tests.rs`)
- `user_playlist_lines_round_trip_and_skip_the_malformed_ones` (in `src/settings/tests/saved_lists.rs`)
- `user_playlist_remote_lines_round_trip_and_skip_the_malformed_ones` (in `src/settings/tests/saved_lists.rs`)
- `parse_created_playlist_id_reads_the_created_playlists_id` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `parse_created_playlist_id_refuses_replies_without_a_playlist_id` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `parse_created_playlist_id_reports_a_parse_failure` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `a_save_sync_for_a_deleted_list_stores_no_remote_id_and_removes_the_copy` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `a_resave_replaces_the_remote_id_and_a_failed_resave_keeps_it` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `adopting_saved_settings_restores_the_remote_ids` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_bloated_user_playlist_line_keeps_only_the_leading_ids` (in `src/settings/tests/saved_lists.rs`)
- `a_player_sized_user_playlist_survives_the_parse` (in `src/settings/tests/saved_lists.rs`)
- `a_line_broken_playlist_name_writes_one_whole_settings_line` (in `src/settings/tests/line_breaks.rs`)
- `a_line_broken_playlist_song_id_writes_one_whole_settings_line` (in `src/settings/tests/line_breaks.rs`)
- `a_saved_song_list_reaches_the_saved_snapshot` (in `src/ui/tests/saved_list_persist_tests.rs`)
- `a_saved_lists_remote_id_reaches_the_saved_snapshot` (in `src/ui/tests/saved_list_persist_tests.rs`)
- `removing_a_saved_list_song_reaches_the_saved_snapshot` (in `src/ui/tests/saved_list_persist_tests.rs`)
- `saved_song_lists_are_restored_on_boot` (in `src/ui/tests/saved_list_persist_tests.rs`)
- `removing_a_row_from_a_saved_lists_songs_drops_its_id_from_that_list` (in `src/ui/tests/removal_tests.rs`)
- `removing_a_duplicated_id_from_a_saved_list_drops_one_occurrence` (in `src/ui/tests/removal_tests.rs`)
- `deleting_the_last_song_removes_the_empty_saved_list_and_its_playlists_row` (in `src/ui/tests/removal_tests.rs`)
- `clearing_a_saved_lists_songs_remains_one_shot` (in `src/ui/tests/removal_tests.rs`)
- `deleting_a_row_outside_a_saved_list_leaves_saved_lists_untouched` (in `src/ui/tests/removal_tests.rs`)
- `deleting_a_song_from_a_mirrored_saved_list_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `removing_duplicates_from_a_mirrored_saved_list_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_failed_duplicates_removal_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_duplicates_removal_on_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_duplicates_removal_in_a_search_over_a_mirrored_saved_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_delete_on_an_unmirrored_or_signed_out_list_sends_no_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_failed_removal_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `a_removal_resync_whose_remote_id_changed_removes_its_new_copy` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `deleting_a_lists_last_song_sends_no_apple_music_request` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `saved_list_copy_failure_report_names_the_list_and_cause` (in `src/ui/tests/saved_list_song_removal_tests.rs`)
- `moving_a_saved_lists_song_rewrites_its_stored_order` (in `src/ui/tests/saved_list_move_tests.rs`)
- `moving_a_mirrored_saved_lists_song_replaces_its_apple_music_copy` (in `src/ui/tests/saved_list_move_tests.rs`)
- `an_edge_move_of_a_saved_lists_song_rewrites_the_stored_order` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_move_in_a_sorted_or_reversed_saved_list_stays_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_move_in_a_search_over_a_saved_list_stays_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_saved_list_with_an_unresolved_id_keeps_a_move_one_shot` (in `src/ui/tests/saved_list_move_tests.rs`)
- `a_failed_reorder_resync_keeps_the_old_remote_id` (in `src/ui/tests/saved_list_move_tests.rs`)
- `the_save_list_button_lays_out_in_the_nav_row` (in `src/ui/tests/save_list_tests.rs`)
- `delete_list_submitted_removes_the_named_saved_list` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `delete_list_submitted_refuses_blank_colon_line_break_and_unknown_names` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `delete_list_submitted_is_a_noop_with_the_panel_closed` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `deleting_the_showing_saved_list_leaves_the_showing_rows_untouched` (in `src/ui/tests/saved_list_delete_tests.rs`)
- `a_signed_out_save_closes_the_panel_and_issues_no_post` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_signed_in_save_posts_once_and_reports_the_created_playlist` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_save_sync_from_a_closed_and_reopened_panel_changes_no_note` (in `src/ui/tests/save_sync_replies_tests.rs`)
- `an_older_save_sync_does_not_replace_a_newer_saves_note` (in `src/ui/tests/save_sync_replies_tests.rs`)
- `a_superseded_save_sync_removes_the_duplicate_copy_it_created` (in `src/ui/tests/save_sync_replies_tests.rs`)
- `a_save_sync_from_before_a_rename_panel_opened_changes_no_note` (in `src/ui/tests/save_sync_replies_tests.rs`)
- `a_401_save_reports_the_auth_failure_and_keeps_the_local_save` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_superseded_sync_reply_is_dropped` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_sync_reply_after_reopening_the_panel_is_dropped` (in `src/ui/tests/save_list_remote_tests.rs`)
- `the_sync_failure_report_names_the_playlist_and_carries_the_error` (in `src/ui/tests/save_list_remote_tests.rs`)
- `a_resave_creates_the_replacement_then_deletes_the_old_remote_copy` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `a_failed_old_copy_removal_keeps_the_new_copy_and_its_id` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `the_old_copy_removal_report_names_the_list_and_the_old_id` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `delete_playlist_deletes_the_encoded_library_playlist_endpoint` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `delete_playlist_reports_an_auth_failure_without_retrying` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `delete_playlist_surfaces_a_transport_failure_verbatim` (in `src/apple_music/rest/tests/playlist_writes.rs`)
- `delete_playlist_deletes_through_the_rest_library_when_signed_in` (in `src/apple_music/tests/browse_rest_playlist_writes.rs`)
- `delete_playlist_without_a_session_is_an_auth_error_and_issues_no_request` (in `src/apple_music/tests/browse_rest_playlist_writes.rs`)
- `a_delete_carries_the_tokens_and_no_body` (in `src/apple_music/rest/tests/transport.rs`)
- `add_to_list_unknown_name_text_suggests_the_nearest_saved_list` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_unknown_name_text_has_no_suffix_for_a_far_name` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_unknown_name_text_has_no_suffix_for_an_empty_saved_set` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_unknown_name_text_names_the_flag_it_was_given` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_unknown_name_text_end_to_end_for_add_to_list` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_target_covers_every_add_flag_and_no_other_command` (in `src/cli/tests/flag_argument_text.rs`)
- `add_to_list_refusal_refuses_only_a_name_the_loaded_settings_prove_unknown` (in `src/cli/tests/flag_argument_text.rs`)

## List file export

**Guarantee.** The OPTIONS menu's `Export list...` row opens a naming panel that writes the
showing song list's ids to a user-named text file — a list kept outside the settings file, to
back up, move to another machine, or hand to anything that reads a line-per-id text file:

- The toggle (`Message::ToggleExportList`) opens the panel under `CurrentView::Songs`,
  `CurrentView::AllSongs`, or `CurrentView::RecentlyPlayed` and is a silent no-op — no panel, no
  state change — on every other level and while the showing list is empty, loading, or failed, by
  the same `save_list::can_save_showing_list` gate the Save list toggle follows. Opening closes
  every other transient panel, starts with an empty box and no note, and focuses and selects the
  box; while shaded it first restores the window. Closing only clears the flag; the flag is
  layout-only and not persisted.
- The file the panel writes is plain UTF-8 text: the showing list's song ids in showing order, one
  per line with a trailing newline, and nothing else — no extension is enforced and no name line is
  written. Ids, not URLs: saved lists store ids only, ids are the library's stable identifiers, and
  Apple Music preview URLs expire. The typed path is written as given — a relative path resolves
  against the process's current directory, and an existing file is overwritten.
- `export_list_submitted` refuses an empty or whitespace-only path inline (`Type a path`, panel
  stays open, nothing written) and a path that cannot be written with `Export failed` (panel stays
  open), logging the verbatim `io::Error` on stderr through `save_list::export_failure_report`;
  a keystroke in the box clears the note. A successful write closes the panel with no note.
- The remote `export-list` command (`Message::ExportListRemote`, the `--export-list <path>` flag)
  performs the same file work without opening a panel: the same bytes as the panel's submit for
  the same list — the shared `save_list::export_contents` composition — with the typed path
  written as given (a relative path resolving against the player's current directory) and an
  existing file overwritten. The gate is the toggle's own `can_save_showing_list` predicate: when
  the showing list is not exportable the command writes nothing, changes no state, and prints one
  player-stderr line from the pure `save_list::showing_list_not_exportable_report` where the
  panel's press is a silent no-op; a write failure prints the existing `export_failure_report`
  line. The client still exits 0; the Export list panel's box text and note are never read or
  written, and selection, view, and playback are unchanged.
- The panel's open flag joins every panel-open check `save_list_open` participates in:
  `WinampPlayer::close_transient_panels` clears it and `WinampPlayer::transient_panel_open` reads
  it, so opening any other panel, Escape, and the remote `dismiss` command close it like the
  other panels (see `## Transient panel dismissal`).

**Enforced by.** `OptionsRow::ExportList` (between `AddToList` and `ImportList`, publishing
`Message::ToggleExportList`), `Message::ToggleExportList`, `Message::ExportListChanged`,
`Message::ExportListSubmitted`, `Message::ExportListRemote`,
`handlers::save_list::{toggle_export_list, export_list_path_changed, export_list_submitted,
export_failure_report, export_list_remote, export_contents,
showing_list_not_exportable_report}`, `save_list::can_save_showing_list`,
`WinampPlayer::{export_list_open, export_list_path, export_list_note}`,
`views::view_export_list_overlay` — the shared `views::modal::NamingPanel`/`view_naming_panel`
with heading `EXPORT LIST`, placeholder `File path`, input id `nostalgia-export-list-path`, close
`Message::ToggleExportList`, and no delete row — stacked by `screen::overlay::apply_overlays`
beside the `save_list_open` branch.

**Pinned by.**
- `toggle_export_list_is_a_noop_without_a_saveable_songs_list` (in `src/ui/tests/export_list_tests.rs`)
- `toggle_export_list_is_a_noop_on_a_parent_level` (in `src/ui/tests/export_list_tests.rs`)
- `the_export_list_panel_opens_on_every_saveable_list` (in `src/ui/tests/export_list_tests.rs`)
- `toggle_export_list_while_shaded_restores_the_window_first` (in `src/ui/tests/export_list_tests.rs`)
- `options_row_for_export_list_maps_to_toggle_export_list` (in `src/ui/tests/export_list_tests.rs`)
- `options_activate_on_export_list_opens_the_panel_and_closes_the_menu` (in `src/ui/tests/export_list_tests.rs`)
- `export_list_submitted_writes_the_showing_ids_and_closes_the_panel` (in `src/ui/tests/export_list_tests.rs`)
- `export_list_submitted_refuses_an_empty_or_whitespace_path` (in `src/ui/tests/export_list_tests.rs`)
- `export_list_submitted_keeps_the_panel_open_on_a_write_failure` (in `src/ui/tests/export_list_tests.rs`)
- `the_export_failure_report_names_the_path_and_carries_the_error` (in `src/ui/tests/export_list_tests.rs`)
- `the_export_remote_writes_byte_identically_to_the_panel_and_touches_no_panel_state` (in `src/ui/tests/export_list_tests.rs`)
- `the_export_remote_writes_nothing_when_the_showing_list_is_not_exportable` (in `src/ui/tests/export_list_tests.rs`)
- `the_export_remote_writes_nothing_on_a_write_failure` (in `src/ui/tests/export_list_tests.rs`)
- `the_not_exportable_report_names_the_showing_list_and_the_untouched_file` (in `src/ui/tests/export_list_tests.rs`)
- `reopening_the_export_list_panel_clears_the_path_and_note` (in `src/ui/tests/export_list_tests.rs`)
- `options_rows_map_to_mouse_messages_in_draw_order` (in `src/ui/message/options/tests.rs`)

## List file import

**Guarantee.** The OPTIONS menu's `Import list...` row opens a naming panel that reads a text file of
song ids — the format `## List file export`'s writer produces — and stores the ids as a saved list
under the file's stem, so an exported list is restorable on this machine without a restart:

- The toggle (`Message::ToggleImportList`) opens the panel on every browse level — import reads no
  showing list, so there is no saveable-view gate, unlike the Save and Export list toggles — and the
  second press closes it. Opening closes every other transient panel, starts with an empty box and no
  note, and focuses and selects the box; while shaded it first restores the window. Closing only
  clears the flag; the flag is layout-only and not persisted.
- The reader takes exactly the writer's format: every line is trimmed for the blank and `#`-comment
  check, blank lines and `#`-leading lines are skipped, and every other line is one song id read in
  file order. The collected id keeps its surrounding whitespace on purpose: the id validation below
  refuses a padded id rather than trimming it silently, so an id the settings line would carry
  shifted on the round trip never reaches the file. `str::lines` splits on `\n` and strips a
  trailing `\r`, so a CRLF file's lines carry no line-break control character.
- The commit is local-only and shares the save path's local half
  (`save_list::commit_saved_list`): an existing list whose name matches ignoring ASCII case is
  replaced in place, keeping its stored name, position, and recorded remote copy; otherwise the list
  pushes onto the end; the cached Playlists sentinel rows refresh so the list shows without a
  restart. No Apple Music request is issued and no Save list panel state (`save_list_note`,
  `save_list_sync_epoch`) is touched, even signed in; an imported list's existing remote copy, if
  any, is left alone. The settings file persists the result through the existing save pipeline — no
  new settings field.
- The list's name is the file's stem (`Path::file_stem`), validated through `naming::checked_name`
  like every saved-list name; a path whose stem cannot be read as text is refused as an empty name.
  Every refusal keeps the panel open and saves nothing: an empty or whitespace-only path stores
  `Type a path`; an unreadable file stores `Import failed` and logs the verbatim `io::Error` on
  stderr through `save_list::import_failure_report`; a file whose lines hold no song ids stores
  `The file holds no song ids`; an id that is empty after trimming, differs from its trimmed form,
  contains `,`, or contains any control character stores `One of the song ids is not plain text`; a
  refused stem stores that refusal's note (for example `Use it without a colon`). A keystroke in the
  box clears the note. A successful import closes the panel with no note.
- The remote `import-list` command (`Message::ImportListRemote`, the `--import-list <path>` flag)
  performs the same file work without opening a panel: the file's ids stored under the file's stem
  through the same `save_list::commit_saved_list`, with no gate — every browse level imports — and
  every refusal storing nothing and printing exactly one player-stderr line: an unreadable file the
  existing `import_failure_report` line, a file holding no song ids
  (`save_list::import_no_ids_report`), an id the settings line cannot carry
  (`save_list::import_bad_id_report`), a stem `naming::checked_name` refuses (its refusal note is
  the line). The client still exits 0; the Import list panel's box text and note are never read or
  written, no Apple Music request is issued even signed in, no Save list panel state changes, and
  any existing remote copy is left alone.
- The panel's open flag joins every panel-open check `save_list_open` participates in:
  `WinampPlayer::close_transient_panels` clears it and `WinampPlayer::transient_panel_open` reads
  it, so opening any other panel, Escape, and the remote `dismiss` command close it like the other
  panels (see `## Transient panel dismissal`).

**Enforced by.** `OptionsRow::ImportList` (between `ExportList` and `About`, publishing
`Message::ToggleImportList`), `Message::ToggleImportList`, `Message::ImportListChanged`,
`Message::ImportListSubmitted`, `Message::ImportListRemote`,
`handlers::save_list::{toggle_import_list, import_list_path_changed, import_list_submitted,
import_failure_report, commit_saved_list, import_list_remote, import_no_ids_report,
import_bad_id_report}`,
`WinampPlayer::{import_list_open, import_list_path, import_list_note}`,
`views::view_import_list_overlay` — the shared `views::modal::NamingPanel`/`view_naming_panel`
with heading `IMPORT LIST`, placeholder `File path`, input id `nostalgia-import-list-path`, close
`Message::ToggleImportList`, and no delete row — stacked by `screen::overlay::apply_overlays`
beside the `export_list_open` branch.

**Pinned by.**
- `the_import_list_panel_opens_on_every_browse_level` (in `src/ui/tests/import_list_tests.rs`)
- `toggle_import_list_while_shaded_restores_the_window_first` (in `src/ui/tests/import_list_tests.rs`)
- `options_row_for_import_list_maps_to_toggle_import_list` (in `src/ui/tests/import_list_tests.rs`)
- `options_activate_on_import_list_opens_the_panel_and_closes_the_menu` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_imports_a_fixture_file_under_its_stem` (in `src/ui/tests/import_list_tests.rs`)
- `an_exported_showing_list_imports_back_under_its_file_stem` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_refuses_an_id_the_settings_line_cannot_carry` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_refuses_a_file_without_song_ids` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_refuses_a_colon_bearing_stem` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_replaces_an_existing_list_in_place` (in `src/ui/tests/import_list_tests.rs`)
- `a_signed_in_import_issues_no_request_and_touches_no_save_list_state` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_keeps_the_panel_open_on_a_read_failure` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_refuses_an_empty_or_whitespace_path` (in `src/ui/tests/import_list_tests.rs`)
- `reopening_the_import_list_panel_clears_the_path_and_note` (in `src/ui/tests/import_list_tests.rs`)
- `an_imported_list_reaches_the_saved_snapshot` (in `src/ui/tests/import_list_tests.rs`)
- `import_list_submitted_accepts_a_crlf_file` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_stores_the_file_under_its_stem_without_panel_state` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_replaces_an_existing_list_in_place` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_stores_nothing_on_an_unreadable_file` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_stores_nothing_on_a_file_holding_no_song_ids` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_stores_nothing_on_an_id_the_settings_line_cannot_carry` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_stores_nothing_on_a_refused_stem` (in `src/ui/tests/import_list_tests.rs`)
- `a_signed_in_import_remote_issues_no_request_and_touches_no_save_list_state` (in `src/ui/tests/import_list_tests.rs`)
- `an_import_remote_list_reaches_the_saved_snapshot` (in `src/ui/tests/import_list_tests.rs`)
- `the_import_remote_refusal_reports_name_the_path_and_the_problem` (in `src/ui/tests/import_list_tests.rs`)
- `options_rows_map_to_mouse_messages_in_draw_order` (in `src/ui/message/options/tests.rs`)

## Transient panel dismissal

**Guarantee.** A plain or Shift-held Escape press closes whichever transient panel is showing —
About, Options, File info, Jump to time, Preferences, Save preset, Save list, Export list, Import list, Add to list, Play URL,
Bookmarks, Sort, Jump to File, or the browse context menu — including while its filter, name, or
time box has focus. It changes only the visibility flags, plus clearing the Edit note box's text;
no query, selection, playback, transport,
mixer, browse, or settings state changes, no work is scheduled, and nothing is persisted. Escape
with Control, Alt, or Logo held, and Escape releases, map to nothing. With no panel open the
listener is not subscribed, so Escape stays unbound there and a focused `Search library` box keeps
it for clearing its own focus; `Message::EscapePressed` is still a no-op. The remote `dismiss`
command publishes that same `Message::EscapePressed`, so a command-line dismiss runs this one
closer and cannot drift from the key.

- `WinampPlayer::transient_panel_open` is the read side of the same visibility
  flags `WinampPlayer::close_transient_panels` clears, so the subscription gate and the closer
  share one set.
- `ui::subscriptions::escape_key_message` maps the press through `iced::event::listen_with`, ignoring the
  event status so a focused `TextInput` that captures Escape cannot swallow it;
  `ui::subscriptions::subscriptions` adds that listener only while `transient_panel_open` holds.
- `Message::EscapePressed` routes to `handlers::window::escape_pressed`, which calls
  `close_transient_panels` and schedules nothing. It is not a toggle, so it never opens a panel.
- `shortcuts::message_for` still returns `None` for a plain Escape press, leaving every existing
  keyboard and media-key binding unchanged.

**Enforced by.** `WinampPlayer::transient_panel_open`, `WinampPlayer::close_transient_panels`,
`ui::subscriptions::escape_key_message`, `ui::subscriptions::subscriptions`, `Message::EscapePressed`,
`handlers::window::escape_pressed`, and `ipc::Command::Dismiss`'s mapping to `Message::EscapePressed`.

**Pinned by.**
- `the_escape_listener_runs_only_while_a_transient_panel_is_open` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_key_message_maps_escape_but_not_its_chords_or_other_keys` (in `src/ui/tests/subscriptions_tests.rs`)
- `escape_closes_each_transient_panel_without_touching_anything_else` (in `src/ui/tests/panels_tests.rs`)
- `escape_closes_the_bookmark_add_and_note_panels` (in `src/ui/tests/panels_tests.rs`)
- `remote_dismiss_closes_the_showing_panel_like_escape` (in `src/ui/tests/panels_tests.rs`)
- `the_close_row_and_escape_close_the_menu_without_running_an_action` (in `src/ui/tests/browse_context_tests.rs`)
- `message_for_ignores_unbound_keys_and_non_press_events` (in `src/ui/shortcuts/tests.rs`)

## Song-list footer

**Guarantee.** A non-empty song list draws a footer beneath its rows. With no selection it reads
`<count> song(s) - <total>`. While the list's own `selected` index names a song, it reads
`<count> song(s) - <selected length>/<total>`, for example `2 songs - 3:30/4:15`; a total that
covers a song with no known length (`duration_ms` 0) and an unknown-length selection get a trailing
`+` (`2 songs - 3:30+`, `0:00+/3:30+`), like Winamp. An index past the list falls back to the plain form.

**Enforced by.** `views::browse::rows::text::song_list_summary` formats both forms;
`views::browse::rows::song_list` passes its `selected` argument to it.

**Pinned by.**
- `song_list_summary_counts_songs_and_sums_durations` (in `src/ui/views/tests/browse_footers.rs`)
- `song_list_summary_puts_the_selected_length_before_the_total` (in `src/ui/views/tests/browse_footers.rs`)
- `song_list_summary_marks_an_unknown_selected_length` (in `src/ui/views/tests/browse_footers.rs`)
- `song_list_summary_marks_a_total_that_skips_unknown_durations` (in `src/ui/views/tests/browse_footers.rs`)
- `song_list_summary_ignores_a_selection_past_the_list` (in `src/ui/views/tests/browse_footers.rs`)

**History.** Added with the selected-length footer, like Winamp's playlist status line.

## Album-list footer

**Guarantee.** A non-empty album list (Albums, All Albums, Recently Added) draws a footer beneath
its rows. With no selection it reads `<count> album(s) - <total>`. While the list's own `selected`
index names an album, it reads `<count> album(s) - <selected running time>/<total>`, for example
`3 albums - 10:30/45:30`; a total covering an album with no known running time (`duration_ms` 0)
and an unknown-length selection get a trailing `+`. An index past the list falls back to the plain
form.

**Enforced by.** `views::browse::rows::text::album_list_summary` formats both forms;
`views::browse::rows::album_list` passes its `selected` argument to it.

**Pinned by.**
- `album_list_summary_counts_albums_and_sums_their_running_time` (in `src/ui/views/tests/browse_footers.rs`)
- `album_list_summary_puts_the_selected_running_time_before_the_total` (in `src/ui/views/tests/browse_footers.rs`)
- `album_list_summary_marks_an_unknown_selected_running_time` (in `src/ui/views/tests/browse_footers.rs`)
- `album_list_summary_ignores_a_selection_past_the_list` (in `src/ui/views/tests/browse_footers.rs`)
- `root_view_album_footer_shows_the_selected_running_time` (in `src/ui/tests/count_footer_tests.rs`)

**History.** Added with the selected-running-time footer, like the song-list footer.

## Grouped list Unknown group

**Guarantee.** In the Genres and Composers lists, each song joins a group named after its
field's trimmed spelling compared case-insensitively; a song whose field is blank or spells
`unknown` in any case instead joins the single sentinel group named `Unknown`, which comes
after every named group and only when non-empty. A grouped list therefore shows at most one
row named `Unknown`, and it is last.

**Enforced by.** `song_groups::trimmed_text_key` returns `None` for blank text and for text
spelling `unknown` case-insensitively; `song_groups::group_songs` files keyless songs in the
`Unknown` group forced last.

**Pinned by.**
- `genres_spelled_unknown_merge_into_the_last_unknown_group` (in `src/ui/genres.rs`)
- `composers_spelled_unknown_merge_into_the_last_unknown_group` (in `src/ui/composers.rs`)
- `unknown_spelled_text_is_keyless_like_blank_text` (in `src/ui/song_groups.rs`)
- `keyless_songs_form_a_last_unknown_group_only_when_present` (in `src/ui/song_groups.rs`)
- `empty_input_produces_no_groups` (in `src/ui/song_groups.rs`)
- `blank_genres_form_a_last_unknown_group` (in `src/ui/genres.rs`)

**History.** Reconstructed from "A song tagged literally `Unknown` shows a second `Unknown`
row in Genres or Composers" in `BUGS-FIXED.md`: the key was written to key only blank text,
leaving a spelled `Unknown` to sort under "u".

## Grouped-list footer

**Guarantee.** A non-empty Genres, Years, or Composers list draws a footer beneath its rows. With
no selection it reads `<count> <noun> - <total>`. While the list's own `selected` index names a
group, it reads `<count> <noun> - <selected playing time>/<total>`, for example
`2 genres - 3:30/7:10`; a group with a song of unknown length (`duration_ms` 0) gets a trailing
`+` on its time. An index past the list falls back to the plain form.

**Enforced by.** `song_groups::group_list_summary` formats both forms; `views::browse::grouped_list`
passes its `selected` argument to it.

**Pinned by.**
- `list_summary_counts_groups_and_totals_every_song` (in `src/ui/song_groups.rs`)
- `list_summary_puts_the_selected_group_time_before_the_total` (in `src/ui/song_groups.rs`)
- `list_summary_marks_an_unknown_selected_group_time` (in `src/ui/song_groups.rs`)
- `list_summary_ignores_a_selection_past_the_list` (in `src/ui/song_groups.rs`)
- `root_view_genres_footer_shows_the_selected_group_time` (in `src/ui/tests/count_footer_tests.rs`)

**History.** Added with the selected-group-time footer, like the song-list footer.

## Artists footer

**Guarantee.** A non-empty Artists list draws a footer beneath its rows. With no selection it
reads `<count> artist(s) - <total> album(s)`, or just `<count> artist(s)` when the summed
`album_count` is `0`. While `selected` names an artist with a non-zero `album_count`, it reads
`<count> artist(s) - <selected>/<total> album(s)`, for example `3 artists - 2/5 albums`. A selected
artist with `0` albums, or an index past the list, gives the plain form.

**Enforced by.** `artist_list_summary` (`src/ui/views/browse/rows/text.rs`) formats both forms;
`view_artists` passes its `selected` argument to it and draws no footer for an empty list.

**Pinned by.**
- `artist_list_summary_counts_artists_and_totals_their_albums` (in `src/ui/views/tests/browse_footers.rs`)
- `artist_list_summary_puts_the_selected_album_count_before_the_total` (in `src/ui/views/tests/browse_footers.rs`)
- `artist_list_summary_keeps_the_plain_form_for_a_selected_artist_without_albums` (in `src/ui/views/tests/browse_footers.rs`)
- `artist_list_summary_ignores_a_selection_past_the_list` (in `src/ui/views/tests/browse_footers.rs`)
- `root_view_artists_footer_totals_the_album_counts` (in `src/ui/tests/count_footer_tests.rs`)
- `root_view_artists_footer_shows_the_selected_album_count` (in `src/ui/tests/count_footer_tests.rs`)

**History.** Added with the selected-artist album count, like the song-list footer.

## Library footer

**Guarantee.** While the library panel is shown in normal mode, it draws exactly one compact
transport row beneath the browse list; the transport row's `PL` toggle gates the whole library
column, so hiding it drops this footer with the rest of the section. The footer itself:

- The row is exactly `MINI_TRANSPORT_HEIGHT` tall and sits on the window face's raised chrome
  below the browse list.
- It shows Previous, Play, Pause, Stop, Next, the elapsed-over-total time readout, and a volume
  slider. The five buttons emit `Message::PreviousButton`, `Message::Play`, `Message::Pause`,
  `Message::StopButton`, and `Message::NextButton`, and the row is playback-independent, drawing both
  `▶` and `II` in every mode. The time label joins
  the same `WinampPlayer::now_playing_elapsed` and `WinampPlayer::now_playing_time` strings the
  LCD shows as `<elapsed>/<total>`, so the elapsed/remaining choice and the total cannot disagree
  between the two; when the total is the `--:--` placeholder the readout is just the elapsed
  string, never `<elapsed>/--:--`.
- The volume slider is tagged `MINI_VOLUME_ID`, pinned to `MINI_VOLUME_WIDTH` at the row's right
  edge, and writes `Message::VolumeChange`. No new message, handler, or playback path exists.
- The footer and the shade strip build from the same compact row, so a glyph, order, width,
  message, or volume-slider change shows up in both; the shade strip adds only its seek slider,
  which the footer never builds. Normal mode draws no shade strip, and shade mode draws no
  library footer.
- While playing or paused, the footer's time readout is a click target that publishes
  `Message::ToggleTimeDisplay`, flipping the same `WinampPlayer::time_display` mode the LCD uses;
  while stopped a single press publishes nothing and a double-click publishes only the no-op
  `Message::Ignored`. The shared row applies the LCD's own
  `views::now_playing::elapsed_readout_clickable` guard rather than a second rule.

**Enforced by.** `views::mini_transport::view_library_strip` wraps
`views::mini_transport::mini_transport_strip` for normal mode;
`views::mini_transport::mini_transport_controls` and
`views::mini_transport::mini_volume_spec` are the shared control and slider specs;
`views::mini_transport::mini_transport_readout` joins the elapsed and total strings and keeps a
single time string when the total is unknown;
`views::mini_transport::mini_transport_row_with_optional_seek` wraps the readout in a
`MouseArea::on_press(Message::ToggleTimeDisplay)` only when
`views::now_playing::elapsed_readout_clickable` holds for the strip's mode, and wraps a stopped
readout in `MouseArea::on_double_click(Message::Ignored)` so it captures a press with a no-op;
`views::mini_transport::MINI_TRANSPORT_HEIGHT`, `MINI_VOLUME_WIDTH`, and
`MINI_VOLUME_ID` own the geometry and test seam. The normal branch of `ui::screen::view` builds the
library column, including the footer, and pushes it onto the screen only while
`WinampPlayer::library_panel_visible` holds — hiding the panel skips building the whole column,
so an unseen browse list of any length costs nothing per frame — with clones of the LCD's elapsed
and total strings; its shaded branch returns before that push.

**Pinned by.**
- `view_library_strip_keeps_its_fixed_height` (in `src/ui/views/tests/shade.rs`)
- `library_strip_draws_the_five_controls_time_and_right_edge_volume` (in `src/ui/views/tests/shade.rs`)
- `mini_transport_readout_appends_the_known_total` (in `src/ui/views/tests/shade.rs`)
- `compact_readout_toggles_time_display_only_while_not_stopped` (in `src/ui/views/tests/shade.rs`)
- `main_transport_and_shade_strip_share_glyphs_order_and_widths` (in `src/ui/views/tests/shade.rs`)
- `normal_root_view_draws_the_library_strip_beneath_the_browse_list` (in `src/ui/tests/root_view_border_footer_tests.rs`)
- `shade_strip_draws_only_while_shaded` (in `src/ui/tests/shade_tests.rs`)
- `root_view_footer_shows_elapsed_over_total` (in `src/ui/tests/root_view_border_footer_tests.rs`)
- `toggle_library_panel_hides_and_restores_the_library_section` (in `src/ui/tests/panels_tests.rs`)

**History.** Added 2026-10-23 with the mockups' library-panel transport row; the shade strip was
refactored onto the same shared row in the same change.

## Command line

**Guarantee.** With no arguments launch is unchanged. A flag (`--version`/`-V`, `--help`/`-h`,
`--settings-path`, `--print-eq-presets`, `--print-sort-fields`) or an unrecognized argument is handled at the top of `main`, before settings load,
sign-in, or the window; an unrecognized argument exits with status 2. `--settings-path` prints
exactly one line on stdout — the resolved settings file path, or the same line the persistence-disabled
stderr report uses when none resolves — and exits with status 0 without loading settings, contacting a
running player, or opening a window: `FileStore::settings_location_line` in
`src/settings/file_store/mod.rs` renders the resolved path, and its no-path branch is
`disabled_persistence_report`'s own text, so the diagnostic and the launch report cannot drift. `--print-lists`
is likewise answered at the top of `main`, before sign-in or the window, but reads the settings file
read-only: it prints every saved playlist's name — one per line on stdout, in stored order — and exits
with status 0 without a window, sign-in, socket contact, or settings write: it reads the file with
`FileStore::load_from_environment()` — the silent resolver `FileStore::environment_path()` (so no
persistence-disabled report) plus `FileStore::at(path).load()` — so a missing file prints nothing and
a malformed or unreadable file carries only the loader's own stderr report. `cli::saved_list_names_text` in `src/cli/print.rs`
renders the names — empty for `None` or no saved lists — pure in the loaded settings.
`--print-bookmarks` is likewise answered at the top of `main`, before sign-in or the window, and
reads the settings file read-only: it prints every saved stream bookmark URL — one per line on
stdout, in saved order, oldest first, including URLs never played — and exits with status 0
without a window, sign-in, socket contact, or settings write, reading the file through
`FileStore::load_from_environment()` so a missing file prints nothing and a malformed or
unreadable file carries only the loader's own stderr report. `cli::saved_bookmark_urls_text` in
`src/cli/print.rs` renders the URLs — empty for `None` or no saved bookmarks — pure in the loaded
settings; the loader skips and reports an empty-value line and a control-character line, so the
saved list holds only usable URLs; the shared `lines_text` renderer still
debug-escapes every item through `report_text::escape_terminal_text`, a no-op for these.
`--print-recently-played` is likewise answered at the top of `main`, before sign-in or the window,
and reads the settings file read-only: it prints every saved Recently Played song id — one per line
on stdout, in stored order, newest first, the order the signed-out Recently Played view shows — and
exits with status 0 without a window, sign-in, socket contact, or settings write, reading the file
through `FileStore::load_from_environment()` so a missing file prints nothing and a malformed or
unreadable file carries only the loader's own stderr report. `cli::saved_recently_played_ids_text`
in `src/cli/print.rs` renders the ids — empty for `None` or an empty field — pure in the loaded
settings; the `recently_played=` arm emits no reports — blank id tokens skip silently, and an empty
or all-empty line leaves the field at its default empty list, pinned by
`from_text_keeps_an_all_empty_recently_played_value_silent` — while a file damaged in some other
field still reports that damage; the loader keeps the surviving ids verbatim, capped at the newest
`RECENTLY_PLAYED_LIMIT` (512), so the shared `lines_text` renderer's debug escape through
`report_text::escape_terminal_text` is what keeps a control character in a hand-edited id off the
terminal raw. The flag is distinct from the `recently-played` word `--view` accepts and that
`--print-views` prints — a vocabulary word for a browse view, not this saved list.
`--print-notes` is likewise answered at the top of `main`, before sign-in or the window, and
reads the settings file read-only: it prints every saved per-song note as `<song-id>: <note>` —
one per line on stdout, in song-id order (the loaded map's `BTreeMap` order) — and exits with
status 0 without a window, sign-in, socket contact, or settings write, reading the file through
`FileStore::load_from_environment()` so a missing file prints nothing and a malformed or
unreadable file carries only the loader's own stderr report. `cli::saved_notes_text` in
`src/cli/print.rs` renders the notes — empty for `None` or no saved notes — pure in the loaded
settings; the loader skips and reports an empty-id and an empty-value `note-` row and a repeated
id is the later row, so the map holds only usable notes; the id and the note themselves are
kept verbatim by the loader, so the shared `lines_text` renderer debug-escapes every item
through `report_text::escape_terminal_text` — the guard that keeps a control character in a
hand-edited or seam-fed row from reaching the terminal raw via `--print-notes`.
`--print-list-remotes` and `--print-resume-positions` are likewise answered at the top of
`main`, before sign-in or the window, and read the settings file read-only: the first prints
every saved list's Apple Music remote playlist id as `<name>: <id>` — the
`user_playlist_remote=` lines a signed-in save created — one per line on stdout, in name order
(the loaded map's `BTreeMap` order); the second prints every saved resume position as
`<song-id>: <seconds>`, one per line on stdout, in song-id order, the seconds the stored `u64`
decimal — and each exits with status 0 without a window, sign-in, socket contact, or settings
write, reading the file through `FileStore::load_from_environment()` so a missing file prints
nothing and a malformed or unreadable file carries only the loader's own stderr report.
`cli::saved_list_remotes_text` and `cli::saved_resume_positions_text` in `src/cli/print.rs`
render the two maps — each empty for `None` or an empty map — pure in the loaded settings; the
remotes loader refuses a blank, colon-less, or control-character-bearing name or id and skips a
remote line whose name names no saved list, each with its own stderr report, so the rendered
remotes hold only usable ids, while the resume loader keeps the song id verbatim and reports a
non-whole-number seconds value, so the shared `lines_text` renderer's debug escape through
`report_text::escape_terminal_text` is what keeps a control character in a hand-edited resume id
off the terminal raw via `--print-resume-positions`.
`--print-keys` is likewise answered at the top of `main`, before sign-in or the window, and
reads the settings file read-only: it prints every saved keyboard override — `<action> <keysym>`
or `<action> unbound` for an override saved with an empty value — one per line on stdout, in
action-name order (the keymap's `BTreeMap` order), the keysym in KeyChord's canonical `Display`
form the settings writer stores, and exits with status 0 without a window, sign-in, socket
contact, or settings write, reading the file through `FileStore::load_from_environment()` so a
missing file prints nothing and a malformed or unreadable file carries only the loader's own
stderr report. `cli::saved_key_overrides_text` in `src/cli/print.rs` renders the overrides — empty
for `None` or no saved overrides, the default table never listed — pure in the loaded settings;
the loader refuses an unknown action, a malformed keysym, and a chord another override already
claims with its own stderr report and leaves the action's default alone, so the keymap holds only
usable overrides; the shared `lines_text` renderer still debug-escapes every item through
`report_text::escape_terminal_text`, a no-op for these.
`--print-title-format` and `--print-skin` are likewise answered at the top of `main`, before
sign-in or the window, and read the settings file read-only: each prints the saved scalar
setting — the `title_format=` line, the same string the Preferences title-format box shows and
`--set-title-format` stores, or the `skin=` line `--set-skin` stores — on one line on stdout,
and exits with status 0 without a window, sign-in, socket contact, or settings write, reading
the file through `FileStore::load_from_environment()`. `cli::saved_setting_value_text` in
`src/cli/print.rs` renders the value — `None` (no settings file, no such line, or an empty value,
the loader's `non_empty` rule) renders nothing, the family's empty case rather than the
`--print-list` refusal shape — pure in the value; the loader refuses a control-character
`title_format=` line at load and keeps a `skin=` line's text verbatim, so the renderer's
`report_text::escape_terminal_text` escape is the guard that keeps a control character in a
hand-edited `skin=` line from reaching the terminal raw.
`--print-current-track` is likewise answered at the top of `main`, before sign-in or the window,
and reads the settings file read-only: it prints the saved last-played track id — the
`current_track=` line every save writes and the next launch resumes from — on one line on stdout,
and exits with status 0 without a window, sign-in, socket contact, or settings write, reading the
file through `FileStore::load_from_environment()`. `cli::saved_setting_value_text` in
`src/cli/print.rs` renders the value — `None` (no settings file, no such line, or an empty value,
the loader's `non_empty` rule) renders nothing, the family's empty case rather than the
`--print-list` refusal shape — pure in the value; the loader keeps a `current_track=` line's text
verbatim, so the renderer's `report_text::escape_terminal_text` escape is the guard that keeps a
control character in a hand-edited id from reaching the terminal raw. The flag is distinct from the
`--now-playing` remote query, which needs a running player and answers from its state.
`--print-last-play-url` is likewise answered at the top of `main`, before sign-in or the window,
and reads the settings file read-only: it prints the saved last-played stream URL — the
`last_play_url=` line a successful `--play-url <url>` play records — on one line on stdout, and
exits with status 0 without a window, sign-in, socket contact, or settings write, reading the file
through `FileStore::load_from_environment()`. `cli::saved_setting_value_text` in `src/cli/print.rs`
renders the value — `None` (no settings file, no such line, or an empty value, the loader's
`non_empty` rule) renders nothing, the family's empty case rather than the `--print-list` refusal
shape — pure in the value; the loader keeps a `last_play_url=` line's text verbatim, so the
renderer's `report_text::escape_terminal_text` escape is the guard that keeps a control character in
a hand-edited URL from reaching the terminal raw. The flag is distinct from the `--now-playing`
remote query, which answers from a running player's state, and from the `--play-url <url>` command,
which plays a URL and records it.
`--print-visualization-window-position` is likewise answered at the top of `main`, before sign-in or the window,
and reads the settings file read-only: it prints the saved visualization-window position — the
`visualization_window_position=` pair the boot's launch restore hands
`visualization_launch_position` in `src/ui/handlers/window/visualization.rs` — as `x,y` on one line on
stdout, and exits with status 0 without a window, sign-in, socket contact, or settings write, reading
the file through `FileStore::load_from_environment()`. `cli::saved_window_position_text` in
`src/cli/print.rs` renders the pair — `None` (no settings file, no such line, or a malformed line the
loader's `parse_window_position` reports and skips) renders nothing, the family's empty case rather
than the `--print-list` refusal shape — pure in the loaded pair; the loader only assigns finite f32
pairs, so the rendered text is digits, commas, and at most one minus sign, the writer's own `{x},{y}`
vocabulary, and no terminal escape is needed. Negative coordinates are accepted — a monitor left of
or above the primary.
`--print-eq` is likewise answered at the top of `main`, before sign-in or the window, and reads
the settings file read-only: it prints the saved equalizer state — `eq on|off`, `auto on|off`,
`preset <name>|none`, `preamp <g> dB`, then the ten `band <n> <g> dB` lines with bands numbered
1–10 to match `--eq-band <1-10>` and the GUI, the file's 0-based `eq_band_0`..`eq_band_9` lines —
and exits with status 0 without a window, sign-in, socket contact, or settings write, reading the
file through `FileStore::load_from_environment()` so a missing file prints the defaults the next
launch resumes with (`eq off`, `auto off`, `preset none`, `preamp 0 dB`, every band `0 dB`) and a
malformed or unreadable file carries only the loader's own stderr report. `cli::eq_state_text` in
`src/cli/print.rs` renders the state — pure in the loaded settings; each gain uses the settings
writer's f32 `Display` format, so the printed values round-trip with the file text.
`--print-list` is likewise answered at the top of `main`, before sign-in or the window, and
reads the settings file read-only: it prints one saved list's song ids — one per line on stdout,
in stored order — and exits with status 0 without a window, sign-in, socket contact, or settings
write, reading the file through `FileStore::load_from_environment()`. `cli::print_list_text` in
`src/cli/print.rs` decides the outcome — pure in the loaded settings and the typed name: a name
matching a saved list `eq_ignore_ascii_case`, the handler's own `saved_playlist_index` rule,
first match wins, renders that list's ids — each debug-escaped by the shared `lines_text`
renderer (`report_text::escape_terminal_text`), since the loader keeps id tokens verbatim; a name no saved list carries renders
`cli::print_list_unknown_name_text`'s two lines — naming the nearest saved list when one is
within the suggestion distance — and with no settings loaded at all renders the same refusal with
no candidates, since the settings file is the only authority on names a local diagnostic can
check; the `PrintList` arm of `src/cli/dispatch.rs` prints the refusal and exits with status 2. A missing,
whitespace-only, or control-character-bearing name is `cli::print_list_argument_text`'s shared
free-text error, exit 2, and the flag has no wire command.
`--print-eq-presets` prints every preset name the equalizer would accept — the built-ins in
`PRESETS` order, then the saved customs in stored order, one per line — and exits with status 0
without opening a window, signing in, or contacting a running player: `equalizer::preset_names` in
`src/equalizer.rs` pins that ordering, and the flag reads the settings file through
`FileStore::load_from_environment()` (`FileStore::at` over `FileStore::environment_path()`), so no
resolved path or a failed load prints the built-ins alone; the loader's own stderr reports stand as they are and the flag adds
nothing to stderr. `--print-preset` is likewise answered at the top of `main`, before sign-in or
the window, and reads the settings file read-only: it prints one saved custom preset's persisted
curve — `preset <name>` in the stored spelling, the name debug-escaped through
`report_text::escape_terminal_text` — the loader's `carries_control` gate rejects only
`char::is_control`, so a hand-edited `eq_custom_preset=` line can save a name carrying a Unicode
format character, and the escape is the guard that keeps it off the terminal raw — `preamp <g> dB`, then the ten `band <n> <g> dB`
lines numbered 1–10 — and exits with status 0 without a window, sign-in, socket contact, or
settings write. `cli::print_preset_text` in `src/cli/print.rs` decides the outcome — pure in the
loaded settings and the typed name: a name matching a saved custom `eq_ignore_ascii_case`, the
`--delete-preset` guard's own rule, first match wins, renders that curve with the settings
writer's f32 `Display` format, so the printed values round-trip with the file text; a name no
saved custom carries renders `cli::print_preset_unknown_name_text`'s two lines — naming the
nearest saved custom when one is within the suggestion distance — and with no settings loaded at
all renders the same refusal with no candidates, since the settings file is the only authority on
names a local diagnostic can check; the `PrintPreset` arm of `src/cli/dispatch.rs` prints the refusal and
exits with status 2. A missing, whitespace-only, or control-character-bearing name is
`cli::print_preset_argument_text`'s shared free-text error, exit 2, and the flag has no wire
command. `--print-views` prints every word `--view` accepts — the `ViewName::ALL` keys
in `ALL` order, one per line on stdout — and exits with status 0; the vocabulary is a
compile-time constant, so the flag reads no state, opens no window, signs in, contacts a running
player, or writes settings, has no failure mode, and adds nothing to stderr in any outcome. The rendered list is pinned end to end by
`print_views_prints_the_eight_view_words_one_per_line_and_exits_0` (in
`tests/print_views_diagnostic.rs`), beside the vocabulary's own literal pin
(`view_name_keys_are_the_eight_root_words_in_all_order` in `src/ipc/protocol/values.rs`).
`--print-sort-fields` prints every word `--sort`/`--sort-desc` accepts — each
`SortField` key in `SortField::ALL` order, one per line — and exits with status 0 without a window,
sign-in, socket contact, or settings read: the vocabulary is a compile-time constant, so the flag
reads no state, has no failure mode, and adds nothing to stderr in any outcome; `src/cli/tests.rs`
pins the six literal words in `ALL` order, and
`print_sort_fields_prints_the_six_field_words_one_per_line_and_exits_0` (in
`tests/print_sort_fields_diagnostic.rs`) pins the rendered list end to end. `--print-visualizers` prints the three mode words
`--visualizer` accepts — `spectrum`, `scope`, `off`, `VisualizerMode::ALL`'s keys in order, one
per line — and exits with status 0 without reading anything: the vocabulary is a compile-time
constant, so the flag has no load step, no window, no sign-in, no socket, and adds nothing to
stderr in any outcome. The rendered list is pinned end to end by
`print_visualizers_prints_the_three_mode_words_one_per_line_and_exits_0` (in
`tests/print_visualizers_diagnostic.rs`), beside the vocabulary's own literal pin
(`all_names_the_three_words_the_cli_accepts` in `src/settings/visualizer_mode.rs`).
`--print-actions` prints every action name `--set-key` accepts — the keymap's `ACTIONS` table
rendered one name per line in table order — and exits with status 0 without reading anything:
the vocabulary is a compile-time constant, so the flag has no load step, no window, no sign-in,
no socket, and adds nothing to stderr in any outcome; the saved overrides stay `--print-keys`'s
output and the default bindings stay in the docs, so the two flags stay orthogonal. The rendered
list is pinned end to end by
`print_actions_prints_every_action_name_one_per_line_in_table_order_and_exits_0` (in
`tests/print_actions_diagnostic.rs`), beside the table's own literal vocabulary pin
(`the_set_key_action_vocabulary_is_pinned_literally` in `src/cli/tests/flag_argument_text.rs`).
`--print-devices` is likewise answered at the top of `main`, before sign-in or the window, but
reads no settings file and contacts no socket: it prints the host's output device names — one
per line on stdout, in the host's enumeration order, the names `--set-output-device` matches
against and the Preferences device row lists — and exits with status 0 without a window,
sign-in, socket contact, or settings write, running `audio::output_device_names`, the same
bounded host enumeration the audio worker runs for the Preferences device row.
`cli::output_device_names_text` in `src/cli/print.rs` renders the names — empty when the host
reports no devices — pure in the enumerated names; the shared `lines_text` renderer
debug-escapes every name through `report_text::escape_terminal_text`, the guard that keeps a
control character in a device description from reaching the terminal raw via
`--print-devices`. An enumeration that fails — a platform error, a missed
`DEVICE_QUERY_TIMEOUT` bound, the stalled-helper cap, a refused helper — reports the
enumeration's error on stderr and exits with status 1 with empty stdout, the environment-failure
code the socket-contact paths use, not the status-2 typed-argument refusal.
The saved fade-out length and the picked output device are likewise
answered at the top of `main` with the read-only settings load `--print-lists` uses, so no window,
sign-in, socket contact, or settings write happens. `--print-fade-out` prints the saved
`fade_out_secs` as a decimal on one line and exits with status 0: the loader's `parse_fade_out_secs`
guarantees a value inside `MIN_FADE_OUT_SECS..=MAX_FADE_OUT_SECS` and falls back to
`DEFAULT_FADE_OUT_SECS` otherwise, so a missing file, a missing line, or an unusable one prints the
default the next launch resumes with and the flag always prints a number; `cli::saved_fade_out_secs_text`
in `src/cli/print.rs` renders it, pure in the seconds. `--print-output-device` prints the saved
`audio_device` name on one line and exits with status 0; an unset, empty, or missing device prints
nothing, the family's empty case, the `--print-lists` no-saved-lists shape, not a refusal. The
loader keeps the `audio_device=` line's text verbatim, so `cli::saved_output_device_text`
debug-escapes the name through `report_text::escape_terminal_text` — the escape the shared
`lines_text` renderer applies — before printing, the guard that keeps a control character in a
hand-edited line from reaching the terminal raw.
The saved mixer volume and stereo balance — the last two saved scalars with a valued setter
command — are answered the same way at the top of `main` with the same read-only settings load.
`--print-volume` prints the saved `volume` fraction as a 0–100 level on one line and exits with
status 0; `--print-balance` prints the saved `balance` fraction as a 0–100 level with `50` at
center. Both print the level in the vocabulary the `--volume`/`--balance` setters accept — the
exact inverse of the wire mappings in `src/ipc/protocol/dispatch.rs` — rounded to the nearest whole
level, so a stored level prints back as itself. `cli::saved_mixer_level_text` in `src/cli/print.rs`
renders both, pure in the loaded fraction and the channel's mapping, which carries the clamp
`crate::state::clamp_volume` and `crate::state::clamp_balance` apply at restore, so a hand-edited
out-of-range line prints the level the player would actually hold; the rendered text is decimal
digits only, so no terminal escape is needed. No settings file prints nothing and exits 0, the
family's empty case; a file that loads always prints a number — a missing or unusable
`volume=`/`balance=` line is skipped by the loader, leaving the default half volume and centered
balance, so `50` prints, and the loader's own stderr reports stand as they are.
The saved repeat and shuffle toggles — the two persisted transport toggles with remote setters but
no other query path — are likewise answered at the top of `main` with the same read-only settings
load. `--print-repeat` prints `repeat on` or `repeat off` on one line and exits with status 0;
`--print-shuffle` prints `shuffle on` or `shuffle off` — the exact wording `eq_state_text` uses
for `eq on`/`eq off` and `auto on`/`auto off`, since the file stores Rust booleans the flags
print as the family's on/off words. `cli::repeat_state_text` and `cli::shuffle_state_text` in
`src/cli/print.rs` render them over the shared `toggle_state_text` helper, pure in the loaded
settings; the text is words only, so no terminal escape is needed. No settings file, a missing
`repeat=`/`shuffle=` line, or an unusable one prints `off` — the default the next launch resumes
with, which `Settings::apply_to` restores at boot — the `--print-eq` no-file shape, not
`--print-title-format`'s empty case, because repeat and shuffle are `bool`s the snapshot always
restores; the loader's own stderr reports for a malformed line stand as they are.

The saved Manual playlist advance flag is answered the same way at the top of `main` with the same
read-only settings load. `--print-manual-advance` prints `manual advance on` or
`manual advance off` on one line and exits with status 0: the phrase matches the `--manual-advance`
wire command's own name, and the `on`/`off` words are the ones `eq_state_text` uses for
`eq on`/`eq off`. The file stores a Rust boolean (`true`/`false`); `cli::manual_advance_state_text`
in `src/cli/print.rs` renders it, pure in the loaded settings. With no settings file — or with the
`manual_advance=` line missing or malformed, the loader skipping the line with its own stderr
report standing — the default the next launch restores prints, `manual advance off`: the
`eq_state_text` no-settings shape rather than the family's empty case, because `manual_advance` is
a `bool` `apply_to` always restores.

The saved autoscroll choice is answered the same way at the top of `main` with the same read-only
settings load. `--print-autoscroll` prints `autoscroll on` or `autoscroll off` on one line and
exits with status 0: the flag defaults to on, so a missing file, a missing `autoscroll=` line, or
an unusable one prints `autoscroll on`, the default the next launch resumes with, and the loader's
own stderr report for a malformed line stands as it is; `cli::autoscroll_state_text` in
`src/cli/print.rs` renders it, pure in the loaded settings, and the text is words only, so no
terminal escape is needed.

The saved Now Playing time-display mode is answered the same way with the same read-only settings
load. `--print-time-display` prints `time display remaining` or `time display elapsed` on one line
and exits with status 0: the two words are the file's own `time_display=` values, so a saved mode
prints back with the word the file carries. The field is a `bool` — `time_display_remaining`,
default `false`, elapsed — and `cli::time_display_state_text` in `src/cli/print.rs` renders it,
pure in the loaded settings, so no bool-to-word mapping is invented outside the file's format. With
no settings file — or with the `time_display=` line missing or malformed, the loader skipping the
line with its own stderr report standing — the default the next launch resumes with prints,
`time display elapsed`: the `eq_state_text` no-settings shape rather than the family's empty case,
because the mode is a `bool` the player's boot restore (`adopt_saved_settings` in
`src/ui/player/persist.rs`) always applies.

The saved always-on-top toggle is answered the same way — a read-only
settings load in its `src/cli/dispatch.rs` arm, no window, socket contact, or settings write.
`--print-always-on-top` prints `always on top on` or `always on top
off` on one line and exits with status 0: the subject is spelled out from the `--always-on-top`
wire command's own name, the way `--print-manual-advance` spells `manual advance` from its own,
and the state is always the line's last word. The file stores a Rust boolean (`true`/`false`);
`cli::always_on_top_state_text` in `src/cli/print.rs` renders it over the shared
`toggle_state_text` helper, pure in the loaded settings, and the text is words only, so no
terminal escape is needed. No settings file, a missing `always_on_top=` line, or an unusable one
prints `always on top off` — the default the next launch resumes with, the `--print-eq`
no-file shape, not `--print-title-format`'s empty case, because always-on-top is a `bool` the
snapshot always restores; the loader's own stderr reports for a malformed line stand as they are.

The saved window-shade flag is answered the same way at the top of `main` with the same read-only
settings load. `--print-shade` prints `shade on` or `shade off` on one line and exits with status
0: the phrase matches the `--shade` wire command's own name, de-hyphenated exactly as
`--print-manual-advance` renders `manual advance on`/`manual advance off`, and the `on`/`off` words
are the ones `eq_state_text` uses for `eq on`/`eq off`. The file stores a Rust boolean
(`true`/`false`); `cli::shade_state_text` in `src/cli/print.rs` renders it, pure in the loaded
settings. With no settings file — or with the `shade=` line missing or malformed, the loader
skipping the line with its own stderr report standing — the default the next launch restores
prints, `shade off`: the `eq_state_text` no-settings shape rather than the family's empty case,
because `shade` is a `bool` `apply_to` always restores.

The saved visualizer mode is answered the same way at the top of `main` with the same read-only
settings load. `--print-visualizer-mode` prints `visualizer <word>` on one line and exits with
status 0: the subject is spelled from the `--visualizer` wire command's own name, and the word is
the saved mode's own `VisualizerMode::key()` word — the file's `visualizer_mode=` word — always
the line's last word, following the `<setting> <value word>` shape `time_display_state_text`
uses; `visualizer off` is the saved mode word (the mode that hides the visualizer), not a toggle
state. The file stores the mode under `visualizer_mode=` (`spectrum`/`scope`/`off`); the legacy
`visualizer_visible=true`/`false` line maps to `spectrum`/`off` at load, so the flag reports what
the file actually holds after the mapping. `cli::visualizer_mode_state_text` in `src/cli/print.rs`
renders it, pure in the loaded settings, and the text is words only, so no terminal escape is
needed. No settings file, a missing `visualizer_mode=` line, or an unusable one prints `visualizer
spectrum` — the default the next launch resumes with, the `--print-eq` no-file shape, not
`--print-title-format`'s empty case, because the mode is a value the boot restore always applies;
the loader's own stderr reports for a malformed line stand as they are. `--print-visualizers`
stays distinct: it reads no file and prints the three words `--visualizer` accepts.

The saved MusicKit sign-in is answered the same way at the top of `main` with the same read-only
settings load. `--print-signed-in` prints `signed in` or `not signed in` on one line and exits
with status 0 — the two fixed lines are the whole contract, and no part of the saved token ever
reaches stdout: the renderer reads the token only as a presence check through the public
`Settings::music_kit_user_token` accessor, never as text, and `Secret`'s `Debug` stays redacted.
The file stores the token under `music_kit_user_token=`; with no settings file, no such line, or
an empty value, `not signed in` prints — the `--print-eq` no-file shape, not
`--print-title-format`'s empty case, because the default snapshot holds no token — and the
loader's own stderr reports stand as they are. The rendered lines are pinned end to end through
the binary by `print_signed_in_prints_signed_in_when_the_saved_file_holds_a_token_and_exits_0`,
`print_signed_in_prints_not_signed_in_when_the_saved_file_holds_no_token_and_exits_0`, and
`print_signed_in_prints_not_signed_in_with_no_settings_file_and_exits_0` (in
`tests/print_signed_in_diagnostic.rs`), beside the renderer's in-process pins in `src/cli/tests.rs`.

The saved playlist editor window open state is answered the same way at the top of `main` with the
same read-only settings load. `--print-playlist-window` prints `playlist window on` or
`playlist window off` on one line and exits with status 0: the state the `--playlist-window` wire
command toggles, in the `on`/`off` words `eq_state_text` uses for `eq on`/`eq off`. The file
stores a Rust boolean (`playlist_window_visible=true`/`false`); `cli::playlist_window_state_text`
in `src/cli/print.rs` renders it through the shared `toggle_state_text` helper, pure in the loaded
settings. With no settings file — or with the `playlist_window_visible=` line missing or malformed,
the loader skipping the line with its own stderr report standing — the default the next launch
resumes with prints, `playlist window off`: the `eq_state_text` no-settings shape rather than the
family's empty case, because `playlist_window_visible` is a `bool` the boot restore always
applies.

The saved playlist-window shade flag is answered the same way at the top of `main` with the same
read-only settings load. `--print-playlist-window-shade` prints `playlist window shade on` or
`playlist window shade off` on one line and exits with status 0: the phrase matches the
`--playlist-window-shade` wire command's own name, de-hyphenated exactly as
`--print-manual-advance` renders `manual advance on`/`manual advance off`, and the `on`/`off` words
are the ones `eq_state_text` uses for `eq on`/`eq off`. The file stores a Rust boolean
(`true`/`false`) as `playlist_window_shaded=`; `cli::playlist_window_shade_state_text` in
`src/cli/print.rs` renders it over the shared `toggle_state_text` helper, pure in the loaded
settings. With no settings file — or with the `playlist_window_shaded=` line missing or malformed,
the loader skipping the line with its own stderr report standing — the default the next launch
restores prints, `playlist window shade off`: the `eq_state_text` no-settings shape rather than the
family's empty case, because `playlist_window_shaded` is a `bool` the boot restore always applies.

The saved window positions are answered the same way at the top of `main` with the same read-only
settings load. `--print-window-position` prints the main window's saved `x,y` pair — the
`window_position=` line the player writes when the window moves and `handlers::window::launch_position`
restores at boot (`src/ui/mod.rs`) — and `--print-playlist-window-position` prints the playlist
window's, the `playlist_window_position=` line `restore_playlist_window` reopens it at, each on
one line in the f32 vocabulary the writer emits for the pair (`window_position={x},{y}` in
`src/settings/text/encode.rs`), so a saved position prints back as the file carries it.
`cli::saved_window_position_text` in `src/cli/print.rs` renders the pair, pure in the loaded
`Option<(f32, f32)>`; the loader only ever assigns finite f32 pairs, so the text is digits, a
decimal point, and at most one minus sign, and needs no terminal escape. With no settings file,
no position line, or a line the loader reports as unusable and leaves the field unset — a pair
that does not parse as two finite numbers, negatives included — the flag prints nothing: the
family's empty case, `None` rendering nothing like `--print-title-format` with no value, rather
than the toggle printers' default-states shape, because the position is optional and the boot
restore falls back to the window system's choice when none was saved. The loader's own stderr
reports for a malformed line stand as they are.

The saved playlist-window and visualization-window sizes are answered the same way at the top of
`main` with the same read-only settings load. `--print-playlist-window-size` prints the saved
playlist-window `width,height` pair — the size the playlist editor resumes at — and
`--print-visualization-window-size` the visualization-window pair, each on one line and exiting
with status 0. The files store the pairs as `playlist_window_size=900,500` and
`visualization_window_size=640,480`; `cli::saved_window_size_text` in `src/cli/print.rs` renders
them in the f32 `Display` vocabulary the writer emits, pure in the loaded pair. The loader's
`parse_window_size` assigns only positive finite pairs no larger than `MAX_WINDOW_DIMENSION` —
unlike a position, a size cannot be zero, negative, or oversized — so the rendered text is
digits, commas, and at most one decimal point, never a minus sign, and no terminal escape is
needed. With no settings file — or with the line missing or malformed, the loader skipping the
line with its own stderr report standing and leaving the field unset — the flag prints nothing:
the family's empty case rather than a refusal.

The saved visualization-window open flag is answered the same way at the top of `main` with the same
read-only settings load. `--print-visualization-window` prints `visualization window on` or
`visualization window off` on one line and exits with status 0: the subject is spelled out from the
`--visualization-window` wire command's own name, the way `--print-manual-advance` spells `manual advance`
from its own, and the state is always the line's last word. The file stores a Rust boolean
(`true`/`false`) under `visualization_window_visible=`; `cli::visualization_window_state_text` in
`src/cli/print.rs` renders it over the shared `toggle_state_text` helper, pure in the loaded settings,
and the text is words only, so no terminal escape is needed. No settings file, a missing
`visualization_window_visible=` line, or an unusable one prints `visualization window off` — the
default the next launch resumes with, the `--print-eq` no-file shape, not `--print-title-format`'s
empty case, because the player's boot restore reopens the visualization window from the saved flag
(`restore_visualization_window` in `src/ui/mod.rs`'s boot); the loader's own stderr reports for a
malformed line stand as they are.

The saved docked-panel visibility flags are answered the same way at the top of `main` with the
same read-only settings load. `--print-eq-panel` prints `eq panel on` or `eq panel off` on one
line and exits with status 0, and `--print-library-panel` prints `library panel on` or
`library panel off`: the states the `--equalizer` and `--library` wire commands toggle, in the
`on`/`off` words `eq_state_text` uses for `eq on`/`eq off`, each subject spelled out from its
flag's own name the way `--print-manual-advance` spells `manual advance`. The files store Rust
booleans (`eq_panel_visible=true`/`false`, `library_panel_visible=true`/`false`);
`cli::eq_panel_state_text` and `cli::library_panel_state_text` in `src/cli/print.rs` render them
through the shared `toggle_state_text` helper, pure in the loaded settings. Both fields default to
true — the player's boot restore always applies them, and `src/ui/player/persist.rs` copies the
panel states onto the snapshot before saving — so with no settings file, or with the line missing
or malformed, the loader skipping the line with its own stderr report standing, the default the
next launch resumes with prints, `on`: the `eq_state_text` no-settings shape rather than the
family's empty case, and the `--print-autoscroll` no-file direction — together with autoscroll,
the only printed booleans whose no-value case prints `on`.

The saved library view is answered the same way at the top of `main` with the same read-only
settings load. `--print-library-view` prints `library view <word>` on one line and exits with
status 0: the word is the file's own `library_view=` value — one of `artists`, `all_songs`,
`all_albums`, `recently_added`, `recently_played`, `playlists`, `genres`, `years`, or
`composers` — so a saved view prints back with the word the file carries, and the flag prints
which view the file holds rather than the vocabulary `--print-views` prints. The field is a
`LibraryView` enum whose `#[default]` is `Artists`, and `cli::library_view_state_text` in
`src/cli/print.rs` renders it through `LibraryView::key()`, pure in the loaded settings, so no
word is hardcoded outside the enum's own match. With no settings file — or with the
`library_view=` line missing, or holding an unusable word the loader's `from_key` arm reports and
skips — the default the next launch resumes with prints, `library view artists`: the
`eq_state_text` no-settings shape rather than the family's empty case, because the player's boot
restore reopens the library from the saved view (`restore_view` in
`src/ui/handlers/browse/lists.rs`, called from `src/ui/mod.rs`).

An unrecognized argument that begins with `--` and
is within two character edits of a flag `parse` accepts also names that flag as the likely intended
one, on the same line; an argument that is not a near miss, or does not begin with `--`, gets no
suggestion. A refused `--view`, `--sort`/`--sort-desc`, or `--visualizer` value within two
character edits of an accepted word also names that word as the likely intended one, on the same
line. An argument after a recognized flag exits
with status 2 too and is reported as an unexpected argument naming both it and the flag, never as
an unrecognized one — `HELP_TEXT` lists that word as a flag, so calling it unrecognized sends the
reader to fix the wrong argument. Both messages echo the offending argument through
`unrecognized_text`, which `Debug`-escapes it, so a control character (a newline that would forge a
second output line, an escape sequence) or a Unicode format character in an argument cannot
rewrite the terminal or split the message, which stays two lines. A non-UTF-8 argument is reported lossily
rather than panicking, because `main` reads `std::env::args_os()`. The parser's flag vocabulary and
`ipc::protocol::parse_line`'s command vocabulary are cross-checked: every long flag except
`--help`, `--version`, `--settings-path`, `--print-lists`, `--print-list`, `--print-bookmarks`, `--print-notes`,
`--print-list-remotes`, `--print-resume-positions`,
`--print-keys`, `--print-eq`, `--print-eq-presets`, `--print-preset`,
`--print-views`, `--print-sort-fields`, `--print-title-format`, `--print-skin`,
`--print-visualizers`, `--print-actions`, `--print-devices`, `--print-fade-out`, `--print-volume`,
`--print-balance`, `--print-repeat`, `--print-shuffle`, `--print-always-on-top`, `--print-manual-advance`, `--print-autoscroll`, `--print-time-display`, `--print-shade`, `--print-playlist-window`, `--print-playlist-window-shade`, `--print-visualization-window`, `--print-eq-panel`, `--print-library-panel`, `--print-library-view`, `--print-visualizer-mode`, `--print-current-track`, `--print-last-play-url`, `--print-recently-played`, `--print-window-position`, `--print-playlist-window-position`, `--print-visualization-window-position`, `--print-playlist-window-size`, `--print-visualization-window-size`, `--print-signed-in`, and `--print-output-device` names a wire
command, and every wire command names one of
those flags, so a remote flag cannot be added to one side alone. A remote-control command's
failure line distinguishes three cases: a socket path this account does not control (its directory
is another account's or writable/searchable by group or other, or the socket file is a symlink or
another account's), reported as a refusal to use the destination; a socket no player answered (the
connection error is named); and a player that answered and refused the command (the listener's
reason is named). A
refusal is never reported as an absent player, and an empty or unexpected reply is a refusal with
an unexpected reply `Debug`-escaped. A listener's `error:` reason is escaped the same way: a
control or Unicode format character in it cannot reach the terminal raw, while printable text
(including the quotes this program's listener uses around a `Debug`-formatted argument) is kept
readable. Every socket path a client or listener failure line names goes through
`report_path` in `src/report_text.rs`, so a control character in
`XDG_RUNTIME_DIR`, `NOSTALGIA_SETTINGS_PATH`, or the settings location cannot reach the
terminal raw. A remote `seek` takes one non-negative whole number of
seconds with no artificial upper bound; a missing, negative, fractional, too-large, or extra argument is
refused in the same one-line style as a malformed `volume` level, and an accepted seek answers
`ok seek <seconds>`. It seeks only a loaded preview, through the same path as the seek bar's
release; with no preview loaded it changes nothing, and it is ignored while any transport
transition (a Play, Pause, Stop, track selection, or URL play) is still reaching the backend. That
in-flight guard is needed because
`has_loaded_preview` answers `true` across a held transition: a seek that raced a Stop would
otherwise queue a seek for the preview being discarded and restore the position Stop had just
cleared, where no position poll runs to clear it again. `--seek` parses its argument as a
non-negative whole number of seconds, and a missing or unusable one exits with status 2 before the
socket is resolved, exactly as `--volume` does. The window commands `playlist-window` and
`visualization-window` take no argument; each parses back from its wire line and maps to the
shared toggle message (`Message::TogglePlaylistWindow`, `Message::ToggleVisualizationWindow`), so
a remote toggle runs the same path as the local control, and an argument after either is refused
by the same extra-argument check. The visualization mode commands `visualization-fullscreen` and
`visualization-windowed` take no argument, parse back from their wire lines, and map to
`Message::SetVisualizationFullscreen(true)` and `(false)`, whose handler is idempotent, does
nothing with no visualization window open (leaving the flag clear so the next open is windowed)
or when the window is already in that mode, and refuses an argument after either with the same
extra-argument check. The playlist shade commands `playlist-window-shade` and
`playlist-window-unshade` take no argument, parse back from their wire lines, and map to
`Message::SetPlaylistWindowShade(true)` and `Message::SetPlaylistWindowShade(false)`, whose
handler returns `Task::none()` when the window is already in that mode and otherwise runs the
local toggle, so the pair is idempotent unlike the local control; an argument after either is
refused by the same extra-argument check. The panel commands `equalizer` and `library` follow the same
rule: each takes no argument, parses back from its wire line, and maps to
`Message::ToggleEqualizerPanel` and `Message::ToggleLibraryPanel`, so a remote toggle runs the
local handler and persists through the existing snapshot; an argument after either is refused by
the same extra-argument check. The equalizer processing and AUTO commands `eq-processing` and
`eq-auto` also take no argument, parse back from their wire lines, and map to
`Message::ToggleEqualizer` and `Message::ToggleEqAuto`, so a remote toggle runs the same handler
as the equalizer panel's ON and AUTO buttons: `eq-processing` flips `AppState::eq_enabled` and
forwards the resulting curve through `mutate_equalizer`, while `eq-auto` flips only
`AppState::eq_auto` and schedules no backend work; both persist through the existing settings
snapshot, and neither changes the docked equalizer section's shown/hidden state, curve, or
preset. An argument after either is refused by the same extra-argument check. The `eq-bands`
command carries one whole number of decibels from -12 through 12: `parse_line` reads the next
token as a whole number and refuses a missing or fractional argument with a one-line reason
naming the -12..12 whole-dB rule, an integer outside that range with `eq-bands gain … is out of
range; it must be a whole number of decibels from -12 to 12`, and an extra argument by the same
trailing-token check. Its wire line is `eq-bands <db>` and it maps to
`Message::EqBandsSetAll(f32::from(db))`, the dB scale label's own message, whose handler
`handlers::mixer::eq_bands_set_all` stores the gain in all ten bands through
`AppState::set_all_eq_bands`, clearing the preset selection while leaving the preamp, the on/off
and AUTO flags, panel visibility, playback, and every list alone; it opens no panel and adds no
persisted setting. `--eq-bands` parses the same range and exits with status 2 before the socket
is resolved for a missing, fractional, out-of-range, or extra value. The `eq-preset`
command carries a preset name: `parse_line` handles that name before the whitespace split and
takes the whole trimmed remainder, so a name's own spaces and punctuation survive, while a bare or
blank `eq-preset`, or a name containing a control character, is refused with `eq-preset needs a
preset name` / `eq-preset takes a preset name with no control characters`. Its wire line is
`eq-preset <name>` and it maps to `Message::ApplyNamedEqPreset(name)`, whose handler
`handlers::mixer::apply_named_preset` compares the trimmed name ignoring ASCII case against the
built-in `PRESETS` table through `equalizer::preset_by_name` and then the player's saved
`custom_eq_presets`, and routes a match through the pick list's own `eq_preset_selected` with
`PresetChoice::BuiltIn` or `PresetChoice::Custom`: a built-in match stores the whole curve and the
selected preset and clears the applied custom (so a settings write records the built-in name), a
saved custom match stores its clamped preamp and bands and the applied-custom name while leaving
the selection `None` (so the closed pick list reads `Custom`), and a name matching neither changes
no curve, selection, applied custom, saved preset, or setting and schedules no work. The
`eq-preamp` and `eq-band` commands set one equalizer gain. `parse_line` reads `eq-preamp` as one
signed whole number of decibels in `GAIN_MIN_DB`..=`GAIN_MAX_DB` and `eq-band` as a one-based band
number in `1..=BAND_COUNT` followed by a signed whole gain in that range: a missing value is
refused with `eq-preamp needs a gain in whole decibels from -12 to 12` / `eq-band needs a band
number from 1 to 10 and a gain from -12 to 12`, a fractional one with `eq-preamp gain … is not a
whole number from -12 to 12` / `eq-band band … is not a whole number from 1 to 10` / `eq-band gain
… is not a whole number from -12 to 12`, a whole number outside the range with `eq-preamp gain … is
out of range; it must be a whole number from -12 to 12` / `eq-band band … is out of range; it must
be a whole number from 1 to 10` / `eq-band gain … is out of range; it must be a whole number from
-12 to 12`, and an extra argument by the same trailing-token check.
Their wire lines render `eq-preamp <gain>` and `eq-band <band> <gain>` with the band always
one-based, while `Command::EqBand` stores the zero-based slider index `AppState::set_eq_band`
takes. They map to `Message::EqPreampRemote(gain)` and `Message::EqBandRemote(band, gain)`, whose
handlers `eq_preamp_remote` and `eq_band_remote` set exactly that gain through
`AppState::set_eq_preamp` / `AppState::set_eq_band` and forward the resulting curve through
`mutate_equalizer` — the same clamped setter and backend forward as the local slider. A hand move
clears `eq_preset`, and the handlers leave the other gains, `applied_custom_preset`, the ON/AUTO
flags, the panel's shown/hidden state, and the saved preset table alone, while setting no
`mixer_drag` and starting no LCD readout flash. `--eq-preamp` and `--eq-band` parse the same values
before the socket is resolved: a missing or unusable value, or a value followed by an extra
argument, exits with status 2, and `--eq-band`'s error names whether the band or the gain is the
part it could not use. The
`rename-preset` command carries the applied saved custom's new name: `parse_line` handles it
before the whitespace split and takes the whole trimmed remainder, so a name's own spaces and
punctuation survive, while a bare or blank `rename-preset`, or a name containing a control
character, is refused with `rename-preset needs a preset name` / `rename-preset takes a preset
name with no control characters`. Its wire line is `rename-preset <name>` and it maps to
`Message::RenameAppliedPreset(name)`, whose handler `handlers::save_preset::rename_applied_preset`
validates the name with `naming::checked_name` and, only when `applied_custom_preset` still names
a saved custom, shares `rename_saved_preset` with the rename panel's `Save`: the target keeps its
stored position, preamp, and bands, the applied name follows, and a built-in, taken, stale, empty,
colon-bearing, or control-character-bearing name changes nothing and schedules no work. It never opens, closes,
or edits the Save preset panel or its fields. `--rename-preset` takes one non-blank preset name
with surrounding whitespace trimmed and no control character (matching `parse_line` and the
handler), so the client's `ok` comparison sees the same name the listener echoed: a missing or
whitespace-only value, a value containing a control character, or a value followed by an extra
argument exits with status 2 before the socket is resolved. `--eq-preset`
takes one non-blank preset name with surrounding whitespace trimmed and no control character
(matching `parse_line` and the handler), so the client's `ok` comparison sees the same name the
listener echoed: a missing or whitespace-only value, a value containing a control character, or a
value followed by an extra argument exits with status 2 before the socket is resolved. A name
matching neither the built-in `PRESETS` table nor a saved custom is refused client-side before the
socket path resolves: `equalizer::preset_name_is_accepted` states the player's matching rule — a
built-in through `preset_by_name`, then the saved customs ignoring ASCII case — the customs come
from the same read-only settings load `--print-eq-presets` uses, and the refusal is
`--eq-preset takes a built-in or saved preset name, not "…"`, naming the nearest accepted name
over `equalizer::preset_names` when one is a near miss, and exits with status 2; when no settings
file is readable the command is sent as before and the loader's own stderr reports stand.
The transient-menu commands `options` and `sort-menu` also take no
argument, parse back from their wire lines, and map to `Message::ToggleOptions` and
`Message::ToggleSortMenu`, so a remote toggle runs the local handler: it opens with every other
transient panel closed, restores a shaded window first, and is not saved; an argument after either
is refused by the same extra-argument check. The `sort` and `sort-desc` commands each carry one of
the six field words and map to `Message::SortFieldRemote` with the matching field and direction;
`parse_line` refuses a missing or unknown field with a one-line reason naming all six, and a token
after the field with a reason naming those six words and the extra token. The receiving handler is the Sort panel's
own `browse::ordering::sort_field_browse`, without the panel row wrapper's `sort_menu_open` edit,
so a remote sort leaves a closed panel closed and an open one open. `--sort` and `--sort-desc` take
the same field and exit with status 2 before the socket is resolved for a missing or unusable one,
while a second value is reported as an unexpected argument after the flag. The transient-panel commands `file-info` and `preferences` also
take no argument, parse back from their wire lines, and map to `Message::ToggleFileInfo` and
`Message::TogglePreferences`, so a remote toggle runs the local handler: it closes the other
transient panels, restores a shaded window first, opens for a resolved selected song row or
current track (and does nothing for `file-info` when neither resolves), and is not saved; an
argument after either is refused by the same extra-argument check. The remote note commands
`set-note` and `clear-note` act on the song the File info panel would name: `parse_line` takes
`set-note`'s whole trimmed remainder (refusing a bare, blank, or control-bearing line with
`set-note needs a note` / `set-note takes a note with no control characters`) and accepts
`clear-note` with no argument, mapping them to `Message::SetNoteRemote(text)` and
`Message::ClearNoteRemote`; their handlers resolve `WinampPlayer::file_info_track_id` and share
the File info panel's `save_note`, so the trimmed text replaces or, for `clear-note`, removes
exactly that song's note without opening, closing, or editing either note panel, moving the
selection or view, or changing playback. No target, and for `clear-note` no saved note, is a
no-op; `--set-note` takes one non-blank note with surrounding whitespace trimmed and no control
character, while `--clear-note` takes no value, and a missing or unusable value or an extra
argument exits with status 2 before the socket is resolved. The note text the wire can carry is
below `settings::MAX_NOTE_BYTES` — the cap the Edit note box's submit enforces — so the remote
route stores what the box would, with no refusal of its own. The remote title-format commands
`set-title-format` and `clear-title-format` write the same saved setting the Preferences title
box saves: `parse_line` takes `set-title-format`'s whole trimmed remainder (refusing a bare,
blank, or control-bearing line with `set-title-format needs a format` / `set-title-format takes a
format with no control characters`) and accepts `clear-title-format` with no argument, mapping
them to `Message::SetTitleFormatRemote(text)` and `Message::ClearTitleFormatRemote`; their
handlers store the trimmed text as `WinampPlayer::title_format` (or `None` for blank text) and
clear it, so the next window title, Now Playing label, and marquee render through the format and
the shared persist sweep writes or drops the file's `title_format=` line. A direct message whose
trimmed text carries a control character (a line break included) changes nothing, matching the
box's and the codec's refusal. The format text the wire can carry is below
`settings::MAX_TITLE_FORMAT_BYTES` — the cap the Preferences title box's submit enforces — so
the remote route stores what the box would, with no refusal of its own. The names the
name-carrying commands deliver are below `settings::MAX_NAME_BYTES` — the cap the shared
`naming::checked_name` rule enforces — so a remote name passes that rule with no refusal of its
own. Neither command opens, closes, or edits the Preferences panel or
its box text and note;
`--set-title-format` takes one non-blank format with surrounding whitespace trimmed and no
control character, while `--clear-title-format` takes no value, and a missing or unusable value
or an extra argument exits with status 2 before the socket is resolved. The remote output-device commands
`set-output-device` and `clear-output-device` write the same saved `audio_device=` setting the
Preferences device row saves, with the panel closed: `parse_line` takes `set-output-device`'s whole
trimmed remainder (refusing a bare, blank, or control-bearing line with `set-output-device needs a
device name` / `set-output-device takes a device name with no control characters`) and accepts
`clear-output-device` with no argument, mapping them to `Message::SetOutputDeviceRemote(name)`
and `Message::SetOutputDeviceRemote(String::new())`. Their handler shares the row press's
panel-independent request path, including the same-device no-op, the epoch bump, the pending
note, and the backend forward, but omits the row's `preferences_open` gate; the settled reply is
bound to its epoch, so a success saves the pick, a timeout saves it with the pending note, and a
refusal keeps the old device exactly as a row press does. Neither command opens, closes, or edits
the Preferences panel or its device row and note; `--set-output-device` takes one non-blank device
name with surrounding whitespace trimmed and no control character, while `--clear-output-device`
takes no value, and a missing or unusable value or an extra argument exits with status 2 before
the socket is resolved. A name no enumerated output device carries exactly — matched
case-sensitively, the device open's own rule, over the same bounded enumeration the Preferences
device row uses — is refused client-side with `output_device_unknown_name_text`'s two lines,
naming the nearest device name when one is within the suggestion distance, and exits with status 2
before the socket is resolved; when the enumeration fails or returns no names the command is sent
exactly as before, the running host the only authority either way. The remote skin-pack commands `set-skin` and `clear-skin` write the same
saved `skin=` setting the Preferences skin row saves, with the panel closed: `parse_line` takes
`set-skin`'s whole trimmed remainder (refusing a bare, blank, or control-bearing line with
`set-skin needs a skin pack path` / `set-skin takes a skin pack path with no control characters`)
and accepts `clear-skin` with no argument, mapping them to `Message::SetSkinRemote(path)` and
`Message::ClearSkinRemote`. Their handlers store the canonical absolute path the client validated
with `skin::canonical_pack_path` (or drop it) and bump `WinampPlayer::preferences_skin_epoch`, so
a Preferences check in flight changes neither the saved path nor a note; a canonical path that is
not valid UTF-8 is refused rather than saved lossily, since the wire line and the `skin=` line are
text, and a canonical path carrying a control character is refused for the same reason. The shared persist sweep
writes or drops the file's `skin=` line, and the next launch installs or clears the palette.
Neither opens, closes, or edits the Preferences panel or its skin box and note;
`--set-skin` takes one non-blank path with surrounding whitespace trimmed and no control
character, while `--clear-skin` takes no value. A missing or unusable value, a value followed by
an extra argument, or a pack the command cannot read or decode exits with status 2 before the
socket is resolved; the refused pack prints a second two-line error naming `--set-skin`, the
typed path, and the load reason. The transient-panel command
`jump-time`, `jump-file`, `about`, and `bookmarks` take no argument, parse back from their wire
lines, and map to `Message::ToggleJumpTime`, `Message::ToggleJumpFile`, `Message::ToggleAbout`,
and `Message::ToggleBookmarks`, so each remote toggle runs the same handler as Ctrl+J, J, the
title bar's `M` button, and the OPTIONS `Bookmarks...` row, including its guard (a known preview
length, a showing song list, or none), its close of every other transient panel, and its shade
restore; an argument after any of them is refused by the same extra-argument check. The naming-panel toggles `save-list` and `save-preset` take no argument,
parse back from their wire lines, and map to `Message::ToggleSaveList` and
`Message::ToggleSavePreset`, so each remote toggle runs the local handler: `save-list` opens only
while the shared Songs view shows a loaded, failed-free, non-empty list and does nothing
otherwise, `save-preset` always opens, and both start with an empty name box, close every other
transient panel, restore a shaded window first, and save nothing on open; an argument after
either is refused by the same extra-argument check. The `play-album` command takes no argument,
parses back from its wire line, and maps to `Message::PlayAlbumSelected`, the message the row context
menu's `Play album` row publishes, so a remote press plays the selected row on `Albums`,
`All Albums`, or `Recently Added` exactly like that row and does nothing on every other level, with
no selected row, or on a loading or failed list, changing no setting or saved data; an argument
after it is refused by the same extra-argument check. The `play-artist` command takes no argument,
parses back from its wire line, and maps to `Message::PlayArtistSelected`, the message the row
context menu's `Play artist` row publishes, so a remote press plays the selected row on `Artists`
exactly like that row and does nothing on every other level, with no selected row, or on a loading
or failed list, changing no setting or saved data; an argument after it is refused by the same
extra-argument check. The `play-group` command takes no argument, parses back from its wire line,
and maps to `Message::PlayGroupSelected`, the message the row context menu's `Play genre`,
`Play year`, and `Play composer` rows publish, so a remote press plays the selected row on
`Genres`, `Years`, or `Composers`, loading that group's songs into the Songs view and starting the
first one, and does nothing on every other level, with no selected row, or on a loading or failed
list, changing no setting or saved data; an argument after it is refused by the same extra-argument
check. The `play-next` command takes no argument,
parses back from its wire line, and maps to `Message::PlayNextSelected`, which the update dispatch
routes to `handlers::browse::context::play_next_selected` — the handler the row context menu's
`Play next` row calls — so a remote press queues or clears the showing song list's selected row on
`Songs`, `All Songs`, and `Recently Played`, changing no selection, view, playback, or setting,
persisting nothing, and doing nothing with no selection, off those views, or on a loading or failed
list; an argument after it is refused by the same extra-argument check. The flag toggles `repeat`, `shuffle`, `stop-after-current`, `manual-advance`, and `always-on-top`
follow the same rule: each takes no argument, parses back from its wire line, and maps to
`Message::ToggleRepeat`, `Message::ToggleShuffle`, `Message::ToggleStopAfterCurrent`,
`Message::ToggleManualAdvance`, and `Message::ToggleAlwaysOnTop`, so a remote toggle redraws and
persists through the same path as the local control: the `R`/`S`/`A` keys and the `Repeat`,
`Shuffle`, and `Always on Top` OPTIONS rows for the first, second, and last; Ctrl+V and the
`Stop after current` row for the one-shot; and the `Manual playlist advance` row for the saved
manual-advance flag, which goes through the same handler that row calls. An argument after any of
those flags is refused by the same extra-argument check. The edge jumps `first-track` and
`last-track` take no argument, parse back from their wire lines, and map to `Message::FirstTrack`
and `Message::LastTrack`, so a remote jump runs the same `jump_to_edge_track` path as Ctrl+Z,
Ctrl+B, and the OPTIONS `Start of list` and `End of list` rows; an argument after either is refused
by the same extra-argument check. The display toggles
`time-display` and `autoscroll` follow the same rule: each takes no argument, parses back from its
wire line, and maps to `Message::ToggleTimeDisplay` and `Message::ToggleAutoscroll`, so a remote
toggle runs the same handler as the local control and persists through the existing settings
snapshot as `time_display=remaining|elapsed` and `autoscroll=true|false`; neither carries the panel
toggles' shade guard, so both work while the window is rolled up, and an argument after either is
refused by the same extra-argument check. The `fade-stop` command takes no argument, parses back
from its wire line `fade-stop`, and maps to `Message::FadeOutAndStop` — the same message Shift+V,
a Shift-held Stop click, and the OPTIONS `Stop with fadeout` row publish — so a remote fade runs
the local handler: it fades the playing preview over the saved fade length and then stops,
restores and leaves the saved volume alone, acts as Stop while paused or stopped, and does not
restart a countdown already under way. An argument after it is refused by the same extra-argument
check. The `fade-out` command takes one whole number from 1 to 10 seconds, checked against
`MIN_FADE_OUT_SECS`..=`MAX_FADE_OUT_SECS`, parses back from its wire line `fade-out <seconds>`,
and maps to `Message::RemoteFadeOut(seconds)`. Its handler stores that value as `fade_out_secs`
and then runs the same `fade_out_and_stop` handler, so a remote fade uses the stored length and
leaves a running fade's total alone. A missing value, a value outside 1 to 10, a fractional or
non-numeric value, or an argument after the value is refused, and an accepted command answers
`ok fade-out <seconds>`. The `seek-back` and `seek-forward` commands take no argument, parse back
from their wire lines `seek-back` and `seek-forward`, and map to `Message::SeekBackward` and
`Message::SeekForward` — the same messages the Left and Right arrows, keypad 7 and 9, and the
OPTIONS `Back 5 seconds` and `Fwd 5 seconds` rows publish — so a remote step forwards the same
signed five-second offset as the arrows and changes nothing with no preview loaded. An argument
after either is refused by the same extra-argument check. The `back-10` and `forward-10` commands
take no argument, parse back from their wire lines `back-10` and `forward-10`, and map to
`Message::JumpTracksBack` and `Message::JumpTracksForward` — the same messages keypad 1 and 3 and
the OPTIONS `10 songs back` and `10 songs forward` rows publish — so a remote ten-song jump runs
the same `jump_ten_tracks` path, clamps at the list ends, and changes nothing with no song list
showing. An argument after either is refused by the same extra-argument check. The `back` and
`reload-library` commands take no argument, parse back from their wire lines `back` and
`reload-library`, and map to `Message::Back` and `Message::ReloadLibrary` — the same messages the
`Back` button and Backspace and the `Reload` button and F5 publish — so a remote press runs the
same browse handler as the local control: `back` steps up one browse level (a search's songs
return to Artists and clear the active search, and Artists is a no-op), and `reload-library`
refetches the artists list and returns to Artists, clearing the active search while keeping the
typed query and leaving the other lists and playback untouched. An argument after either is
refused by the same extra-argument check. The `view` command takes exactly one of the eight
root-view words — `all-songs`, `all-albums`, `recently-added`, `recently-played`, `playlists`,
`genres`, `years`, or `composers` — through `ViewName::from_key`, so the wire words and the
`--view` flag cannot drift. It parses back from its wire line `view <name>` and maps to the
existing `Message::ShowAllSongs`, `Message::ShowAllAlbums`, `Message::ShowRecentlyAdded`,
`Message::ShowRecentlyPlayed`, `Message::ShowPlaylists`, `Message::ShowGenres`,
`Message::ShowYears`, and `Message::ShowComposers` — the eight root-view buttons' own messages —
so a remote press runs the button's handler: it switches the view, clears an active search,
closes Jump to File, and fetches that list at its top, leaving the browsed songs, the other
lists, the current track, playback, and saved settings alone. A missing or unknown word, a
wrongly-cased one, or a word followed by an extra argument is refused in the same one-line style
as a malformed `volume` level; `--view` takes the same one word, and a missing or unknown name
exits with status 2 before the socket is resolved. The list-reorder commands `reverse-browse` and
`randomize-browse` take no argument, parse back from their wire lines, and map to
`Message::ReverseBrowse` and `Message::RandomizeBrowse` — the same messages Ctrl+R and
Ctrl+Shift+R and the rebindable `reverse-browse` and `randomize-browse` actions publish — so each
runs the same one-shot handler: it reorders only the showing list's loaded rows, bumps that
list's epoch, clears its selection, and leaves the current view, the search state, the other
lists, playback, and settings alone; a loading, failed, empty, or single-row list is a no-op. An
argument after either is refused by the same extra-argument check. The `move-selection-up` and
`move-selection-down` commands take no argument, parse back from their wire lines, and map to
`Message::MoveBrowseSelectionUp` and `Message::MoveBrowseSelectionDown` — the same messages
Ctrl+Up, Ctrl+Down, and the rebindable `move-browse-selection-up` and `move-browse-selection-down`
actions publish — so each remote press runs the same one-shot handler: it steps only the showing
list's selection bar one row, keeps the rows and that list's epoch as they were, reveals the landed
row only as far as needed, and leaves the current view, the search state, the other lists,
playback, and settings alone; no selection, the edge the step would pass, a loading or failed
list, and a repeat at an edge are no-ops. An argument after either is refused by the same
extra-argument check. The `move-row-up`,
`move-row-down`, `move-row-to-top`, and `move-row-to-bottom` commands take no argument, parse back
from their wire lines, and map to `Message::MoveSelectedRowUp`, `Message::MoveSelectedRowDown`,
`Message::MoveSelectedRowToTop`, and `Message::MoveSelectedRowToBottom` — the same messages the Alt
row-move chords and the rebindable `move-row-up`, `move-row-down`, `move-row-to-top`, and
`move-row-to-bottom` actions publish — so each remote press runs the same one-shot handler: it
reorders only the showing list's loaded rows, bumps that list's epoch, keeps the moved row selected
and reveals it, and leaves the current view, the search state, the other lists, playback, and
settings alone; no selection, the edge a one-place move would pass, a loading or failed list, and a
repeat at an edge are no-ops. An argument after any of them is refused by the same extra-argument
check. The `volume-up` and `volume-down` commands take no argument, parse back from their wire
lines, and map to `Message::VolumeUp` and `Message::VolumeDown` — the same messages the Up and Down
arrows, keypad 8 and 2, and the rebindable `volume-up` and `volume-down` actions publish — and the
`balance-left` and `balance-right` commands likewise take no argument, parse back from their wire
lines, and map to `Message::BalanceLeft` and `Message::BalanceRight` — the same messages Shift+Left
and Shift+Right and the rebindable `balance-left` and `balance-right` actions publish. Each remote
press runs the same `handlers::mixer::{volume_up, volume_down, balance_left, balance_right}` path as
its local control: one `views::VOLUME_STEP` or `views::BALANCE_STEP` toward the named end through
the same clamped setter and audio-backend forward, the same `Volume: N%` or
`Balance: N% Left|Right` readout for the same four marquee ticks, the changed level saved through
the same settings snapshot, and clamping at the ends. An argument after any of them is refused by
the same extra-argument check. The browse-open commands
`open-selected` and `open-browse-context` take no argument, parse back from their wire lines, and
map to `Message::OpenSelected` and `Message::OpenBrowseContext` — the same messages the `Open`
button and Enter and Shift+F10 publish — so each runs the same handler: `open-selected` opens the
showing list's selected row through `browse::selection::open_selected`, drilling into an artist,
album, playlist, genre, year, or composer or playing a song and doing nothing without a selection,
while `open-browse-context` opens the selected row's menu through
`browse::context::open_browse_context`, changing no view or playback, closing another transient
panel first, restoring a shaded window, and opening nothing without a selection. An argument
after either is refused by the same extra-argument check. The `dismiss` command takes no
argument, parses back from its wire line, and maps to `Message::EscapePressed` — the same
message a plain or Shift-held Escape press publishes — so a remote dismiss closes whichever
transient panel is showing (including the browse context menu) through the shared
`WinampPlayer::close_transient_panels` path, changes nothing else, and is a no-op with none
open; an argument after it is refused by the same extra-argument check. The `move-list-up`, `move-list-down`,
`move-list-to-top`, and `move-list-to-bottom` commands take no argument, parse back from their
wire lines, and map to `Message::MoveSelectedSavedListUp`,
`Message::MoveSelectedSavedListDown`, `Message::MoveSelectedSavedListToTop`, and
`Message::MoveSelectedSavedListToBottom` — the Playlists move rows' own messages — so each remote
press runs `handlers::save_list::move_selected_saved_list` with the same selected-sentinel and
stored-order guards, moving the selected saved list to the requested neighbour or edge, rebuilding
the sentinel rows, keeping the moved row selected, and persisting the new `user_playlist=` order;
a library playlist row, an edge row, a lone saved list, another view, and a sorted or otherwise
reordered Playlists list are no-ops, while a to-top move from index 1 and a to-bottom move from the
next-to-last position still change the order because only a one-place row already reaches those
edges. An argument after any of them is refused by the same extra-argument check. The
`delete-list` command takes no argument, parses back from its wire line, and maps to
`Message::DeleteSelectedSavedList` — the Playlists context menu's `Delete list` row's own
message — so each remote press runs `handlers::save_list::delete_selected_saved_list` with the
same selected-sentinel guard, removing exactly that saved list and its row, cancelling a pending
resolution of its ids, dropping its recorded remote id, and persisting the shortened
`user_playlist=` lines; another view, no selection, a library playlist row, and a stale sentinel
whose saved list is gone are no-ops, and no Apple Music request is sent. An argument after it is
refused by the same extra-argument check. The
browse-scroll commands `scroll-top`,
`scroll-bottom`, `scroll-page-up`, and `scroll-page-down` take no argument, parse back from their
wire lines, and map to `Message::ScrollBrowseToTop`, `Message::ScrollBrowseToBottom`,
`Message::ScrollBrowsePageUp`, and `Message::ScrollBrowsePageDown` — the same messages Home, End,
Page Up, Page Down, and the `Top` button publish — so each runs `handlers::browse::scroll` and
moves only the showing list's scroll offset: snapping to the first or last row, or scrolling one
`views::BROWSE_PAGE_HEIGHT` page in the matching direction, with the rows, selection, view, search
state, other lists, playback, and settings unchanged, and nothing moving while the window is
shaded or the library section is hidden. An argument after any of them is refused by the same
extra-argument check. The `quit` command takes no argument,
parses back from its wire line `quit`, and maps to `Message::CloseWindow` — the same message the title bar's
`✕` publishes — so a remote quit exits through the existing close path. Its `ok quit` reply is
written before `Message::CloseWindow` is queued, so a client never reports a refusal for a player
that is already exiting; every other command keeps the queued-then-reply order, so no reply accepts
a command the UI will not receive. An argument after `quit` is refused by the same extra-argument
check. The `balance`
command takes one whole number from 0 to 100 (0 hard left, 50 center, 100 hard right), parses back
from its wire line `balance <level>`, and maps to `Message::BalanceChange` with the level scaled as
`f32::from(level) / 50.0 - 1.0`, the same message the balance slider sends, so a remote balance
reaches the backend and is saved through the local path; a missing, above-100, negative,
fractional, or extra argument is refused like a malformed `volume` level. The `visualizer`
command takes exactly one of the three words the settings file stores — `spectrum`, `scope`, or
`off` — through `VisualizerMode::from_key`, so the wire words cannot drift from the saved
`visualizer_mode=` values. It parses back from its wire line `visualizer <word>` and maps to
`Message::SetVisualizerMode`, which `handlers::playback::set_visualizer_mode` applies to the same
two display flags the row's cycle writes through it, so `off` keeps the stored spectrum and its
poll; a missing or unknown word, or an argument after it, is refused in the same one-line style
as a malformed `volume` level. The `play-url` command carries a URL: `parse_line` handles that
name before the whitespace split and takes the whole trimmed remainder as the URL, so a URL's own
punctuation and inner spaces survive, while a bare or blank `play-url`, or a URL containing a
control character, is refused: the line carries one command, so the URL cannot carry a newline,
and the socket is reachable by any local process and an acceptance echoes the URL, so no other
control may ride the line into the UI or the reply. Its wire line is
`play-url <url>` and it maps to `Message::PlayUrlRemote(url)`, which opens the Play URL panel
seeded with the URL and submits it through the panel's own path, so a success closes the panel and
a refusal leaves it open with the same inline report a typed URL gets. Because the URL rides the
line, the listener's cap is 4096 bytes (`MAX_COMMAND_BYTES`) and the client's reply cap is
`MAX_COMMAND_BYTES + 16` (`MAX_REPLY_BYTES`), since an acceptance echoes `ok <line>`; both stay
bounded, a line over the command cap is refused by the listener with a report naming that cap, and the client refuses one whose
wire line (with its newline) would exceed the cap before it checks or opens the socket, reporting
`SendFailure::Oversized` with the line's size and the cap. `--play-url` takes one
non-blank URL with surrounding whitespace trimmed and no control character (matching `parse_line`
and the panel's submit), so the client's `ok` comparison sees the same URL the listener echoed: a
missing or whitespace-only value, a value containing a control character, or a value followed by an
extra argument exits with status 2 before the socket is resolved. The URL the wire can carry is
below `settings::MAX_PLAY_URL_BYTES` — the cap the Play URL panel's submit enforces — so the
remote route delivers what the box would accept, with no refusal of its own. The `bookmark` command carries a
URL the same way: `parse_line` handles that name before the whitespace split and takes the whole
trimmed remainder, so the URL's own punctuation and inner spaces survive, while a bare or blank
`bookmark`, or a URL containing a control character, is refused with `bookmark needs a URL` /
`bookmark takes a URL with no control characters`. Its wire line is `bookmark <url>` and it maps
to `Message::BookmarkStreamUrl(url)`, whose handler
`handlers::play_url::bookmark_stream_url` saves it through the same shared save core as the Play
URL panel's `Bookmark` button, so a blank, play-refused, or already-saved URL changes nothing and
no panel opens and nothing plays. `--bookmark` takes one non-blank URL with surrounding whitespace
trimmed and no control character (matching `parse_line` and the save core): a missing or
whitespace-only value, a value containing a control character, or a value followed by an extra
argument exits with status 2 before the socket is resolved. The `delete-bookmark` command
carries a URL the same way: `parse_line` takes the whole trimmed remainder as the URL, so a URL's
punctuation and inner spaces survive, while a bare or blank `delete-bookmark`, or a URL containing a
control character, is refused with `delete-bookmark needs a URL` / `delete-bookmark takes a URL with
no control characters`. Its wire line is `delete-bookmark <url>` and it maps to
`Message::DeleteBookmarkRemote(url)`, whose handler
`handlers::bookmarks::delete_bookmark_remote` removes only saved entries equal to the trimmed URL
through the same helper as the BOOKMARKS row's `Delete`, so the other URLs keep their order and the
shortened list persists; it neither reads nor changes the panel flag, so it works while the panel is
closed and leaves an open panel open, and an unknown URL is a silent no-op. `--delete-bookmark`
takes one non-blank URL with surrounding whitespace trimmed and no control character (matching
`parse_line` and the handler): a missing or whitespace-only value, a value containing a control
character, or a value followed by an extra argument exits with status 2 before the socket is
resolved. The `clear-bookmarks` command takes no argument, parses back from its wire line, and
maps to `Message::ClearBookmarksRemote`, whose handler
`handlers::bookmarks::clear_bookmarks_remote` empties the saved stream list through the same
clear step as the BOOKMARKS panel's `Clear all` without reading or changing the panel flag, so it
works while the panel is closed and leaves an open panel open on `No bookmarks`; the Play URL
panel and its box, the last-played URL, playback, and every other setting stay untouched, an
already-empty list is a no-op, and the cleared list persists as no `bookmark=` rows at the next
settings write. `--clear-bookmarks` takes no value; a value after it exits with status 2 before
the socket is resolved. The `open-list` command carries a
saved list's name: `parse_line` handles that name before the whitespace split and takes the whole
trimmed remainder, so a name's own spaces and punctuation survive, while a bare or blank
`open-list`, or a name containing a control character, is refused with `open-list needs a saved
list name` / `open-list takes a saved list name with no control characters`. Its wire line is
`open-list <name>` and it maps to `Message::OpenSavedList(name)`, whose handler
`handlers::save_list::open_saved_list` finds the saved list whose stored name matches ignoring
ASCII case and hands that entry's stored name to `user_playlist_selected`, so the clear-then-issue
fetch, saved-order resolution, stored-name origin, pending-resolution record, timeout, and Back
destination are the Playlists row's; a name no saved list carries touches no view, songs buffer,
search state, or selection and schedules no task. `--open-list` takes one non-blank saved list
name with surrounding whitespace trimmed and no control character (matching `parse_line` and the
handler), so the client's `ok` comparison sees the same name the listener echoed: a missing or
whitespace-only value, a value containing a control character, or a value followed by an extra
argument exits with status 2 before the socket is resolved. A name the settings file proves unknown —
loaded read-only through the same seam `--print-lists` uses and matched with the handler's own
`eq_ignore_ascii_case` rule — is refused client-side with `open_list_unknown_name_text`'s two lines,
naming the nearest saved list when one is within the suggestion distance, and exits with status 2
before the socket is resolved; a saved list's name in any ASCII case passes, and when no settings
file is readable the command is sent exactly as before, the loader's own stderr reports standing
unchanged. The `play-list` command carries a
saved list's name the same way: `parse_line` handles that name before the whitespace split and
takes the whole trimmed remainder, so a name's own spaces and punctuation survive, while a bare or
blank `play-list`, or a name containing a control character, is refused with `play-list needs a
saved list name` / `play-list takes a saved list name with no control characters`. Its wire line
is `play-list <name>` and it maps to `Message::PlaySavedList(name)`, whose handler
`handlers::save_list::play_saved_list` finds the saved list whose stored name matches ignoring
ASCII case and plays it exactly as the Playlists `Play list` row does: the clear-then-issue fetch,
saved-order resolution, stored-name origin, pending-resolution record, timeout, and Back
destination are the row's, and a non-empty list's first row is started. A name no saved list
carries touches no view, songs buffer, search state, or selection and schedules no task; an empty
list shows an empty Songs view and starts nothing. `--play-list` takes one non-blank saved list
name with surrounding whitespace trimmed and no control character (matching `parse_line` and the
handler), so the client's `ok` comparison sees the same name the listener echoed: a missing or
whitespace-only value, a value containing a control character, or a value followed by an extra
argument exits with status 2 before the socket is resolved. Against a readable settings file the
client also refuses a `--play-list` name no saved list carries before the socket path resolves: the
same read-only `FileStore::load_from_environment()` load `--print-lists` uses — no window, sign-in,
socket contact, or settings write, and the loader's own stderr reports stand unchanged — matched
with `eq_ignore_ascii_case` against `settings.saved_playlists()` by
`cli::play_list_name_is_known`, the server's own rule, and a name it does not know is printed as
`cli::play_list_unknown_name_text`'s two lines — naming the nearest saved list name when one is a
near miss — and exits with status 2 without contacting a socket, so a mistyped name fails the same
way with no player running. When no settings file loads — no path resolves, the file is missing, or
the load fails — the command is sent exactly as it is today, and the server's silent no-op for an
unknown name stays as it is. The `add-current-to-list` command
carries a saved list's name the same way: `parse_line` handles it before the whitespace split and
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or
blank `add-current-to-list`, or a name containing a control character, is refused with
`add-current-to-list needs a saved list name` / `add-current-to-list takes a saved list name with
no control characters`. Its wire line is `add-current-to-list <name>` and it maps to
`Message::AddCurrentToListRemote(name)`, whose handler
`handlers::save_list::add_current_to_list` appends the current track through the shared
`append_song_ids_to_saved_list` core the OPTIONS menu's `Add to list` row feeds and the panel's `Save` uses, so a
duplicate id adds another copy, a signed-in mirrored list sends one Apple Music append carrying
the current id, and a failed remote append leaves the local append in place and is reported on
stderr. It never opens the panel, works whatever view is showing, and changes no view, selection,
showing rows, playback, or setting; no current track, a synthetic `url:` current track, and an
unknown name change nothing. `--add-current-to-list` takes one non-blank saved list name with
surrounding whitespace trimmed and no control character (matching `parse_line` and the handler):
a missing or whitespace-only value, a value containing a control character, or a value followed
by an extra argument exits with status 2 before the socket is resolved. The `add-all-to-list` command carries a
saved list's name the same way: `parse_line` handles it before the whitespace split and takes the
whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or blank
`add-all-to-list`, or a name containing a control character, is refused with `add-all-to-list needs
a saved list name` / `add-all-to-list takes a saved list name with no control characters`. Its wire
line is `add-all-to-list <name>` and it maps to `Message::AddAllToListRemote(name)`, whose handler
`handlers::save_list::add_all_to_list` appends every id the showing `Songs`, `All Songs`, or
`Recently Played` list draws in showing order through the shared `append_song_ids_to_saved_list` core the panel's
bulk `Save` uses, so a duplicate id adds another copy, a signed-in mirrored list sends one Apple
Music append carrying every id, and a failed remote append leaves the local append in place and is
reported on stderr. It opens no panel and changes no view, selection, playback, or setting; an
unknown name, another view, and a loading, failed, or empty list change nothing. `--add-all-to-list`
takes one non-blank saved list name with surrounding whitespace trimmed and no control character
(matching `parse_line` and the handler): a missing or whitespace-only value, a value containing a
control character, or a value followed by an extra argument exits with status 2 before the socket
is resolved. The `add-album-to-list` command carries a saved list's name the same way: `parse_line`
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or blank
`add-album-to-list`, or a name containing a control character, is refused with
`add-album-to-list needs a saved list name` / `add-album-to-list takes a saved list name with no
control characters`. Its wire line is `add-album-to-list <name>` and it maps to
`Message::AddAlbumToListRemote(name)`, whose handler
`handlers::browse::selection::add_selected_album_to_list_remote` resolves the selected album row on
`Albums`, `All Albums`, or `Recently Added` and fetches its songs without touching any `BrowseList`;
the reply `Message::AlbumSongsToAddRemoteLoaded` is applied by
`handlers::browse::fetch::album_songs_to_add_remote_loaded` through the same `append_songs_at` core
the panel's bulk `Save` uses, so a duplicate id adds another copy, a signed-in mirrored list sends
one Apple Music append carrying every album id, and a failed remote append leaves the local append in
place and is reported on stderr. It opens no panel and changes no view, selection, playback, or
setting; a failed or timed-out album fetch replies through
`Message::RemoteSongsToAddFailed`, whose handler
`handlers::browse::fetch::remote_songs_to_add_failed` reports it on stderr and appends nothing, and
an unknown name, no selected row, another view, an album with no songs, and a rename, delete,
sign-in, or sign-out during the fetch change nothing. `--add-album-to-list`
takes one non-blank saved list name with surrounding whitespace trimmed and no control character
(matching `parse_line` and the handler): a missing or whitespace-only value, a value containing a
control character, or a value followed by an extra argument exits with status 2 before the socket
is resolved. The `add-artist-to-list` command carries a saved list's name the same way: `parse_line`
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or blank
`add-artist-to-list`, or a name containing a control character, is refused with
`add-artist-to-list needs a saved list name` / `add-artist-to-list takes a saved list name with no
control characters`. Its wire line is `add-artist-to-list <name>` and it maps to
`Message::AddArtistToListRemote(name)`, whose handler
`handlers::browse::selection::add_selected_artist_to_list_remote` resolves the selected artist row
on `Artists` and fetches its songs in album order without touching any `BrowseList`; the reply
`Message::ArtistSongsToAddRemoteLoaded` is applied by
`handlers::browse::fetch::artist_songs_to_add_remote_loaded` through the shared
`fetch::append_remote_songs_to_saved_list` and the same `append_songs_at` core the panel's bulk
`Save` uses, so a duplicate id adds another copy, a signed-in mirrored list sends one Apple Music
append carrying every artist id, and a failed remote append leaves the local append in place and is
reported on stderr. It opens no panel and changes no view, selection, playback, or setting; a failed
or timed-out artist fetch replies through `Message::RemoteSongsToAddFailed`, whose handler
`handlers::browse::fetch::remote_songs_to_add_failed` reports it on stderr and appends nothing, and
an unknown name, no selected row, another view, an artist with no songs, and a rename, delete,
sign-in, or sign-out during the fetch change nothing. `--add-artist-to-list` takes
one non-blank saved list name with surrounding whitespace trimmed and no control character (matching
`parse_line` and the handler): a missing or whitespace-only value, a value containing a control
character, or a value followed by an extra argument exits with status 2 before the socket is
resolved. The `add-list-to-list` command carries a saved list's name the same way: `parse_line`
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or blank
`add-list-to-list`, or a name containing a control character, is refused with
`add-list-to-list needs a saved list name` / `add-list-to-list takes a saved list name with no
control characters`. Its wire line is `add-list-to-list <name>` and it maps to
`Message::AddListToListRemote(name)`, whose handler `handlers::save_list::add_list_to_list` resolves
the source through `selected_saved_list_song_ids` and appends its stored ids through the shared
`append_song_ids_to_saved_list` core the panel's bulk `Save` uses, so a duplicate id adds another copy, a
self-target appends after its existing ids, a signed-in mirrored target sends one Apple Music append
carrying every id, the source and every other saved list are unchanged, and the target's Playlists
row count follows. It opens no panel and changes no view, selection, showing rows, playback, or
setting, schedules no fetch, and off `Playlists`, on a library row, with no selected row, for an
empty source, and with an unknown name changes nothing. `--add-list-to-list` takes one non-blank
saved list name with surrounding whitespace trimmed and no control character (matching `parse_line`
and the handler): a missing or whitespace-only value, a value containing a control character, or a
value followed by an extra argument exits with status 2 before the socket is resolved. The
`add-group-to-list` command carries a saved list's name the same way: `parse_line`
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or blank
`add-group-to-list`, or a name containing a control character, is refused with
`add-group-to-list needs a saved list name` / `add-group-to-list takes a saved list name with no
control characters`. Its wire line is `add-group-to-list <name>` and it maps to
`Message::AddGroupToListRemote(name)`, whose handler `handlers::save_list::add_group_to_list`
appends every id of the selected `Genres`, `Years`, or `Composers` row in stored order through the
shared `append_song_ids_to_saved_list` core the panel's bulk `Save` uses, so a duplicate id adds another copy, a
signed-in mirrored list sends one Apple Music append carrying every id, and a failed remote append
leaves the local append in place and is reported on stderr. It opens no panel and changes no view,
selection, playback, or setting; an unknown name, no selected row, another view, and a group with
no songs change nothing. `--add-group-to-list` takes one non-blank saved list name with surrounding
whitespace trimmed and no control character (matching `parse_line` and the handler): a missing or
whitespace-only value, a value containing a control character, or a value followed by an extra
argument exits with status 2 before the socket is resolved. The `rename-list` command carries a
saved list's new name the same way: `parse_line` takes the whole trimmed remainder, so a name's
spaces and punctuation survive, while a bare or blank `rename-list`, or a name containing a
control character, is refused with `rename-list needs a saved list name` / `rename-list takes a
saved list name with no control characters`. Its wire line is `rename-list <name>` and it maps to
`Message::RenameSelectedSavedListTo(name)`, whose handler
`handlers::save_list::rename_selected_saved_list` re-checks the Playlists view, the selected
sentinel row, and that a saved list still carries the row's name, then performs the same in-place
rename, remote-id move, pending-resolution rename, and sentinel-row rename as
`rename_list_submitted`, including the signed-in mirrored `rename_remote` request; a casing-only
change to the target's own name is accepted, while a taken name, a colon-bearing name, another
view, no selection, a library playlist row, and a stale sentinel are no-ops, and it opens no
panel. `--rename-list` takes one non-blank saved list name with surrounding whitespace trimmed and
no control character (matching `parse_line` and the handler), so the client's `ok` comparison sees
the same name the listener echoed: a missing or whitespace-only value, a value containing a
control character, or a value followed by an extra argument exits with status 2 before the socket
is resolved. The `save-list-as` command carries a saved list's name the same way: `parse_line`
takes the whole trimmed remainder, so a name's spaces and punctuation survive, while a bare or
blank `save-list-as`, or a name containing a control character, is refused with `save-list-as needs
a saved list name` / `save-list-as takes a saved list name with no control characters`. Its wire
line is `save-list-as <name>` and it maps to `Message::SaveListAsRemote(name)`, whose handler
`handlers::save_list::save_showing_list_as` trims the name, refuses a blank, colon-bearing, or
control-character-bearing name, and saves through the same `commit_showing_list` core the panel uses: it never
opens, closes, or edits the Save list panel, a non-song view and an empty, loading, or failed list
are no-ops, and a signed-in player schedules the same Apple Music create the panel does.
`--save-list-as` takes one non-blank saved list name with surrounding whitespace trimmed and no
control character (matching `parse_line` and the handler): a missing or whitespace-only value, a
value containing a control character, or a value followed by an extra argument exits with status 2
before the socket is resolved. The `save-preset-as` command carries a preset name the same way:
`parse_line` takes the whole trimmed remainder, so a name's spaces and punctuation survive, while
a bare or blank `save-preset-as`, or a name containing a control character, is refused with
`save-preset-as needs a preset name` / `save-preset-as takes a preset name with no control
characters`. Its wire line is `save-preset-as <name>` and it maps to
`Message::SavePresetAsRemote(name)`, whose handler
`handlers::save_preset::save_preset_by_name` validates the name with `naming::checked_name` and
shares `store_custom_preset` with the Save panel's `Save`: an existing saved custom matching
ignoring ASCII case has only its curve replaced in place, keeping its stored name and position,
otherwise a new custom is appended, and a built-in, blank, colon-bearing, or
control-character-bearing name changes nothing and schedules no work. It never opens, closes, or edits the Save preset panel,
applies the saved curve, or changes the live curve, ON/AUTO, `eq_preset`, the applied custom, the
pick-list label, playback, or any other saved preset. `--save-preset-as` takes one non-blank
preset name with surrounding whitespace trimmed and no control character (matching `parse_line`
and the handler): a missing or whitespace-only value, a value containing a control character, or
a value followed by an extra argument exits with status 2 before the socket is resolved. The
`delete-preset` command carries a
preset name: `parse_line` handles it before the whitespace split and takes the whole trimmed
remainder, so a saved custom's name with spaces and punctuation survives, while a bare or blank
`delete-preset`, or a name containing a control character, is refused with `delete-preset needs a
preset name` / `delete-preset takes a preset name with no control characters`. Its wire line is
`delete-preset <name>` and it maps to `Message::DeleteNamedPreset(name)`, whose handler
`handlers::save_preset::delete_preset_by_name` trims the name and shares `remove_custom_preset`
with the panel's `Delete` button: it removes the first saved custom whose stored name matches
ignoring ASCII case, in stored order, clears `applied_custom_preset` only when it named the
removed entry (so the pick list's `Rename preset…` row disappears), and leaves the shared curve,
`Custom` label, AUTO, `eq_preset=`, and live sliders untouched, the shortened list reaching the
settings file through the shared persist sweep. It never opens, closes, or edits the Save preset
panel or its rename target, and a built-in, unknown, colon-bearing, or empty name changes nothing
and schedules no work. `--delete-preset` takes one non-blank preset name with surrounding
whitespace trimmed and no control character (matching `parse_line` and the handler), so the
client's `ok` comparison sees the same name the listener echoed: a missing or whitespace-only
value, a value containing a control character, or a value followed by an extra argument exits
with status 2 before the socket is resolved. When the settings file is readable, a name no saved
custom carries is refused client-side before the socket is resolved with
`--delete-preset takes a saved preset name, not <name>` — naming the nearest saved name with
`; did you mean …?` when one is within two edits — and exits with status 2; the candidate set is
the saved customs only, in stored order, so a built-in's name is refused too and never suggested.
When no settings file is readable the command is sent exactly as before, the loader's own stderr
reports stand, and the handler's no-op for an unknown name is unchanged. The `search` and
`catalog-search` commands carry a query: `parse_line` handles both names before the whitespace
split and takes the whole trimmed remainder, so a query's own spaces and punctuation survive,
while a bare or blank name, or a query containing a control character, is refused with `search
needs a query` / `search takes a query with no control characters` or the `catalog-search`
equivalents. Their wire lines are `search <query>` and `catalog-search <query>`; they map to
`Message::SearchRemote(query)` and `Message::CatalogSearchRemote(query)`, whose handlers store the
query in `WinampPlayer::search_query` and submit through
`handlers::browse::search::{search_submitted, catalog_search_submitted}`, so a remote search
fetches the same rows, switches to the same Songs view, trims the query, sets the active-search
flag, and reports a failure exactly as the box's Enter and the `Search catalog` button do. Neither
opens a panel, changes playback, nor is saved. The `clear-search` command takes no argument: its
wire line is `clear-search`, it parses back from it, and it maps to `Message::ClearSearch`, the
Clear button's own message, so the remote route runs `handlers::browse::search::clear_search` and
cannot drift from the button. With a search showing it empties `search_query` and leaves the
search exactly as `back` does; with none showing it changes only `search_query`, scheduling no
fetch or scroll. `--clear-search` takes no argument, so one after it exits with status 2 before
the socket is resolved. `--search` and `--catalog-search` each take one
non-blank query with surrounding whitespace trimmed and no control character (matching `parse_line`
and the handlers), so the client's `ok` comparison sees the same query the listener echoed: a
missing or whitespace-only value, a value containing a control character, or a value followed by an
extra argument exits with status 2 before the socket is resolved. When a client cannot resolve a socket path at all,
its one line reports that no player is reachable and names `XDG_RUNTIME_DIR`,
`NOSTALGIA_SETTINGS_PATH`, `XDG_CONFIG_HOME`, and `HOME` as the variables that resolve one; it
does not claim no player is running, since the player may be running with an environment this
process does not share. The listener's own start-up line says remote control is off for the run,
names the same four variables, and asks for a restart so the player and a client resolve the same
path. Replacing a socket file left by a dead player is serialized through a sibling
`nostalgia.sock.lock` file: a launch takes the lock, re-probes the path, and only then removes and
rebinds, so two launches starting together cannot both remove the path and leave one player
listening on an unlinked socket. If the lock cannot be taken within five seconds, the launch
refuses to replace the file and reports it rather than stealing a possibly live socket, and a
path that vanished after a crash during replacement is bound fresh. The listener does not
busy-spin on an `accept` failure: every failure pauses before the
next attempt, and a non-interrupted failure is reported once per failure streak, so a persistent
failure (for example file-descriptor exhaustion) cannot pin a thread, while a later accepted
connection starts a fresh streak. An interrupted call is not reported and does not start a
streak. The listener serves one connection at a time and bounds the whole command line it reads
by one deadline from its first byte, arming each read with only the time left, so a client that
drips one byte just before every per-read timeout cannot hold every later command behind it. A
failure to arm the read or write timeout is returned as that connection's error rather than
ignored, so the connection cannot be served without its bound. The client's reply read is bounded
the same way: `read_reply_within` works from one `IO_TIMEOUT` deadline for the whole reply and arms
each read with only the time left, so a socket path owned by something that drips a byte before
every per-read timeout cannot hold a `--flag` invocation for up to `MAX_REPLY_BYTES` timeouts; a
peer that already closed the connection refuses a fresh arming on macOS (`EINVAL` from the read
timeout), and that failure is not a transport error — the read proceeds un-armed and returns the
buffered reply or ends at EOF at once — while any other arming failure is still returned; a
reply not whole by the deadline is a `SendFailure::Unanswered` naming the bound, not an empty
reply taken as a refusal; a read error or a reply that is not UTF-8 is `Unanswered` too, and its
report says the command was not acknowledged and may still have been applied instead of claiming
no player is running. A reply that fills `MAX_REPLY_BYTES` without a terminating newline is
`Unanswered` as well, its report naming the cap, rather than a truncated line printed as the
player's answer. README.md's usage prose, `docs/usage.md`'s control reference, and the
`--help` text document every flag `cli::parse` accepts, checked against the
parser's match arms and the help text rather than a hand-maintained list, and
README never claims the program takes no CLI flags. `docs/usage.md` names no
flag the parser rejects, so a removed flag cannot linger as stale prose.

The `--now-playing` flag and its `now-playing` wire command are the one read-only query: instead
of queueing an action answered `ok <line>`, the listener queues `Message::RemoteNowPlaying`
carrying its own reply channel and waits on it under the same `IO_TIMEOUT` deadline for the one
payload line the UI handler computes from live state — `nostalgia: nothing playing` when no track
is current, otherwise `<state>: <label> <time>` with `<state>` one of `playing`, `paused`, or
`stopped`, `<label>` the Now Playing bar's naming for the track (the row-number prefix and a saved
`title_format` included, through the same `track_name`/`format_track_text` path the bar draws),
and `<time>` the compact readout's elapsed-over-total string under its existing `--:--` rule
(elapsed only). Two runtime-only armed states settings does not persist append suffixes to the
track line in a fixed order: ` | stop after current` while `WinampPlayer::stop_after_current` is
set, and ` | next: <artist - title>` while a Play-next row is queued and still live — the row's
`Song::display_title`, escaped like the label — read through the one liveness gate
`handlers::browse::context::queued_row` the `Next` marker and the `Cancel play next` label share,
so a stale queue appends nothing, exactly like the marker, and the `nostalgia: nothing playing`
line never carries a suffix. The handler escapes every control character and Unicode format character in the
label and the queued title through `report_text::escape_terminal_text` — the one-stance helper
the client's refusal reason also goes through — before writing, so a crafted track title cannot
drive the terminal. The client (`ipc::send_query`) prints the payload line verbatim to stdout and exits
0; a timeout or a closed channel makes the listener write the existing `error: the player is not
accepting commands` line, so a query that arrives while the UI is not accepting commands reports
the refusal, never an absent player, and any other `error:` reply is a refusal carrying its
escaped reason. The handler reads state only: it publishes no change, touches no epoch, skips the
settings save point, and playback, selection, panels, and settings stay identical across repeated
queries. An argument after `--now-playing` is refused by the same extra-argument check as every
other argument-free flag.

**Enforced by.** `cli::parse`, `cli::unrecognized_text`, `cli::saved_list_names_text`,
`cli::eq_state_text`, `cli::autoscroll_state_text`, `cli::print_preset_text`, `cli::print_preset_unknown_name_text`,
`cli::output_device_names_text`, `cli::saved_fade_out_secs_text`, `cli::saved_output_device_text`,
`cli::play_list_name_is_known`, `cli::play_list_unknown_name_text`, and `cli::dispatch` (`src/cli/parse.rs`, `src/cli/errors.rs`, `src/cli/print.rs`, `src/cli/dispatch.rs`), and the `Remote` arm's pre-send guards and socket path `remote::send` (`src/cli/remote.rs`), and `ipc::send`,
`ipc::send_query`, and `handlers::now_playing::remote_now_playing` for the query (`src/ipc/unix.rs`,
`src/ui/handlers/now_playing.rs`), and `ipc::refusal`, `SendFailure::report`, `ipc::unresolved_socket_path_report`, and
`ipc::listener_unresolved_socket_path_report` for remote-control failures (`src/ipc/client.rs`,
`src/ipc/socket_path.rs`, and `src/ipc/unix.rs`), and the CLI-documentation scans in `src/repo_hygiene/cli_docs.rs`
for README.md's prose and `docs/usage.md`'s flag list.

**Pinned by.**

- `no_arguments_runs_the_player` (in `src/cli/tests.rs`)
- `version_flags_print_the_version` (in `src/cli/tests.rs`)
- `help_flags_print_the_help` (in `src/cli/tests.rs`)
- `settings_path_flag_prints_the_settings_location` (in `src/cli/tests.rs`)
- `print_lists_flag_prints_the_saved_list_names` (in `src/cli/tests.rs`)
- `print_list_match_prints_the_ids_on_stdout_and_exits_0` (in `tests/print_list_diagnostic.rs`)
- `print_list_unknown_name_prints_the_refusal_on_stderr_and_exits_2` (in `tests/print_list_diagnostic.rs`)
- `volume_out_of_range_refusal_prints_the_volume_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `balance_out_of_range_refusal_prints_the_balance_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `volume_without_a_value_refusal_prints_the_needs_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `unrecognized_argument_refusal_prints_the_plain_rule_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `extra_argument_refusal_names_the_flag_and_the_extra_on_stderr_and_exits_2` (in `tests/refusal_arms.rs`)
- `delete_preset_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_custom` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `eq_preset_refuses_an_unaccepted_name_before_the_socket_and_names_the_nearest_preset` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `open_list_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_list` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `play_list_refuses_an_unknown_name_before_the_socket_and_names_the_nearest_saved_list` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `add_to_list_family_refuses_an_unknown_name_naming_the_flag_it_was_given` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `names_the_settings_file_knows_pass_the_guard_and_reach_the_socket` (in `tests/remote_arm_refusals_diagnostic.rs`)
- `saved_list_names_text_lists_every_name_one_per_line_in_stored_order` (in `src/cli/tests.rs`)
- `print_bookmarks_flag_prints_the_saved_bookmark_urls` (in `src/cli/tests.rs`)
- `saved_bookmark_urls_text_lists_every_url_one_per_line_in_saved_order` (in `src/cli/tests.rs`)
- `print_recently_played_flag_prints_the_saved_recently_played_ids` (in `src/cli/tests.rs`)
- `saved_recently_played_ids_text_lists_every_id_one_per_line_in_saved_order` (in `src/cli/tests.rs`)
- `saved_recently_played_ids_text_escapes_control_characters_in_an_id` (in `src/cli/tests.rs`)
- `print_playlist_window_size_flag_prints_the_saved_playlist_window_size` (in `src/cli/tests.rs`)
- `print_visualization_window_size_flag_prints_the_saved_visualization_window_size` (in `src/cli/tests.rs`)
- `saved_window_size_text_renders_the_pair_or_nothing` (in `src/cli/tests.rs`)
- `print_list_remotes_flag_prints_the_saved_list_remotes` (in `src/cli/tests.rs`)
- `print_resume_positions_flag_prints_the_saved_resume_positions` (in `src/cli/tests.rs`)
- `saved_list_remotes_text_lists_every_remote_one_per_line_in_name_order` (in `src/cli/tests.rs`)
- `saved_resume_positions_text_lists_every_position_one_per_line_in_song_id_order` (in `src/cli/tests.rs`)
- `saved_resume_positions_text_escapes_control_characters_in_an_id` (in `src/cli/tests.rs`)
- `the_list_remotes_and_resume_positions_printers_print_the_saved_maps_and_exit_0` (in `tests/print_saved_maps_diagnostic.rs`)
- `the_list_remotes_and_resume_positions_printers_with_no_settings_file_print_nothing_and_exit_0` (in `tests/print_saved_maps_diagnostic.rs`)
- `print_eq_flag_prints_the_saved_eq_state` (in `src/cli/tests.rs`)
- `eq_state_text_renders_the_saved_eq_state` (in `src/cli/tests.rs`)
- `eq_state_text_renders_the_default_eq_state_without_settings` (in `src/cli/tests.rs`)
- `eq_state_text_renders_a_malformed_band_as_its_default` (in `src/cli/tests.rs`)
- `print_eq_presets_flag_prints_the_preset_names` (in `src/cli/tests.rs`)
- `print_preset_flag_takes_one_non_blank_name` (in `src/cli/tests.rs`)
- `print_preset_text_prints_the_matched_preset_curve_and_refuses_other_names` (in `src/cli/tests.rs`)
- `print_preset_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `print_preset_prints_the_saved_custom_curve_and_exits_0` (in `tests/print_preset_diagnostic.rs`)
- `print_preset_matches_the_saved_name_ignoring_ascii_case` (in `tests/print_preset_diagnostic.rs`)
- `print_preset_refuses_an_unknown_name_and_exits_2` (in `tests/print_preset_diagnostic.rs`)
- `print_preset_refuses_with_no_candidates_when_no_settings_load` (in `tests/print_preset_diagnostic.rs`)
- `load_from_environment_reads_the_resolved_file_silently_and_never_writes` (in `src/settings/file_store/tests/environment.rs`)
- `eq_preset_names_the_player_would_apply_are_accepted` (in `src/cli/tests/eq_arguments.rs`)
- `eq_preset_unknown_name_text_names_the_rule_and_the_nearest_preset` (in `src/cli/tests/flag_argument_text.rs`)
- `eq_preset_unknown_name_text_far_from_every_name_suggests_nothing` (in `src/cli/tests/flag_argument_text.rs`)
- `print_views_flag_prints_the_view_words` (in `src/cli/tests.rs`)
- `view_name_keys_are_the_eight_root_words_in_all_order` (in `src/ipc/protocol/values.rs`)
- `print_views_prints_the_eight_view_words_one_per_line_and_exits_0` (in `tests/print_views_diagnostic.rs`)
- `preset_names_lists_built_ins_then_customs_in_order` (in `src/equalizer.rs`)
- `print_eq_presets_prints_the_built_ins_then_the_saved_customs_in_stored_order` (in `tests/print_eq_presets_diagnostic.rs`)
- `print_eq_presets_without_a_settings_file_prints_the_built_ins_alone` (in `tests/print_eq_presets_diagnostic.rs`)
- `print_sort_fields_flag_prints_the_sort_field_words` (in `src/cli/tests.rs`)
- `sort_field_keys_are_the_words_the_sort_flags_accept` (in `src/cli/tests.rs`)
- `print_sort_fields_prints_the_six_field_words_one_per_line_and_exits_0` (in `tests/print_sort_fields_diagnostic.rs`)
- `print_visualizers_flag_prints_the_mode_words` (in `src/cli/tests.rs`)
- `print_visualizers_prints_the_three_mode_words_one_per_line_and_exits_0` (in `tests/print_visualizers_diagnostic.rs`)
- `print_actions_flag_prints_the_action_names` (in `src/cli/tests.rs`)
- `print_actions_prints_every_action_name_one_per_line_in_table_order_and_exits_0` (in `tests/print_actions_diagnostic.rs`)
- `print_title_format_flag_prints_the_saved_title_format` (in `src/cli/tests.rs`)
- `print_skin_flag_prints_the_saved_skin_path` (in `src/cli/tests.rs`)
- `saved_setting_value_text_renders_the_value_or_nothing` (in `src/cli/tests.rs`)
- `saved_setting_value_text_renders_the_loaded_scalar_settings` (in `src/cli/tests.rs`)
- `print_devices_flag_prints_the_host_device_names` (in `src/cli/tests.rs`)
- `output_device_names_text_lists_every_name_one_per_line_in_order` (in `src/cli/tests.rs`)
- `output_device_names_text_escapes_control_characters_in_a_name` (in `src/cli/tests.rs`)
- `print_devices_prints_the_device_names_on_stdout_and_exits_0` (in `tests/print_devices_diagnostic.rs`)
- `print_fade_out_flag_prints_the_saved_fade_length` (in `src/cli/tests.rs`)
- `print_output_device_flag_prints_the_saved_device_name` (in `src/cli/tests.rs`)
- `the_saved_scalar_printers_print_the_saved_values_on_stdout_and_exit_0` (in `tests/print_saved_scalars_diagnostic.rs`)
- `the_saved_scalar_printers_with_no_settings_file_print_the_empty_cases_and_exit_0` (in `tests/print_saved_scalars_diagnostic.rs`)
- `the_saved_state_printers_print_the_saved_content_on_stdout_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `the_saved_state_printers_with_no_settings_file_print_the_empty_cases_and_eq_defaults_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `saved_fade_out_secs_text_renders_the_seconds_as_one_decimal_line` (in `src/cli/tests.rs`)
- `saved_output_device_text_renders_the_name_and_escapes_controls` (in `src/cli/tests.rs`)
- `print_volume_flag_prints_the_saved_volume_level` (in `src/cli/tests.rs`)
- `print_balance_flag_prints_the_saved_balance_level` (in `src/cli/tests.rs`)
- `saved_mixer_level_text_renders_the_clamped_rounded_level` (in `src/cli/tests.rs`)
- `print_repeat_flag_prints_the_saved_repeat_toggle` (in `src/cli/tests.rs`)
- `print_shuffle_flag_prints_the_saved_shuffle_toggle` (in `src/cli/tests.rs`)
- `repeat_state_text_renders_the_saved_toggle_and_the_default` (in `src/cli/tests.rs`)
- `shuffle_state_text_renders_the_saved_toggle_and_the_default` (in `src/cli/tests.rs`)
- `print_signed_in_flag_prints_the_sign_in_state` (in `src/cli/tests.rs`)
- `sign_in_state_text_renders_the_saved_sign_in_and_the_default` (in `src/cli/tests.rs`)
- `sign_in_state_text_never_prints_the_saved_token` (in `src/cli/tests.rs`)
- `print_signed_in_prints_signed_in_when_the_saved_file_holds_a_token_and_exits_0` (in `tests/print_signed_in_diagnostic.rs`)
- `print_signed_in_prints_not_signed_in_when_the_saved_file_holds_no_token_and_exits_0` (in `tests/print_signed_in_diagnostic.rs`)
- `print_signed_in_prints_not_signed_in_with_no_settings_file_and_exits_0` (in `tests/print_signed_in_diagnostic.rs`)
- `print_always_on_top_flag_prints_the_saved_always_on_top_state` (in `src/cli/tests.rs`)
- `always_on_top_state_text_renders_the_saved_toggle_and_the_default` (in `src/cli/tests.rs`)
- `the_toggle_printers_with_an_unusable_line_print_the_default_and_report_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `print_autoscroll_flag_prints_the_saved_autoscroll_state` (in `src/cli/tests.rs`)
- `autoscroll_state_text_renders_the_saved_flag` (in `src/cli/tests.rs`)
- `autoscroll_state_text_renders_the_default_without_settings` (in `src/cli/tests.rs`)
- `print_time_display_flag_prints_the_saved_time_display_mode` (in `src/cli/tests.rs`)
- `time_display_state_text_renders_the_saved_mode_and_the_default` (in `src/cli/tests.rs`)
- `print_visualization_window_flag_prints_the_saved_visualization_window_state` (in `src/cli/tests.rs`)
- `visualization_window_state_text_renders_the_saved_flag` (in `src/cli/tests.rs`)
- `visualization_window_state_text_renders_the_default_off_without_settings` (in `src/cli/tests.rs`)
- `the_visualization_window_printer_prints_the_saved_flag_on_stdout_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `print_visualizer_mode_flag_prints_the_saved_visualizer_mode` (in `src/cli/tests.rs`)
- `visualizer_mode_state_text_renders_the_saved_mode` (in `src/cli/tests.rs`)
- `visualizer_mode_state_text_renders_the_default_spectrum_without_settings` (in `src/cli/tests.rs`)
- `the_visualizer_mode_printer_prints_the_saved_mode_on_stdout_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `library_view_state_text_renders_the_saved_view_and_the_default` (in `src/cli/tests.rs`)
- `print_library_view_flag_prints_the_saved_library_view` (in `src/cli/tests.rs`)
- `every_variant_stores_its_literal_word` (in `src/settings/library_view.rs`)
- `the_library_view_printer_prints_the_saved_view_on_stdout_and_exit_0` (in `tests/print_saved_state_diagnostic.rs`)
- `print_current_track_flag_prints_the_saved_current_track_id` (in `src/cli/tests.rs`)
- `print_last_play_url_flag_prints_the_saved_last_play_url` (in `src/cli/tests.rs`)
- `print_window_position_flag_prints_the_saved_window_position` (in `src/cli/tests.rs`)
- `print_playlist_window_position_flag_prints_the_saved_playlist_window_position` (in `src/cli/tests.rs`)
- `print_visualization_window_position_flag_prints_the_saved_visualization_window_position` (in `src/cli/tests.rs`)
- `saved_window_position_text_renders_the_pair_or_nothing` (in `src/cli/tests.rs`)
- `the_window_position_printers_with_an_unusable_position_line_print_nothing_and_report_and_exit_0` (in `tests/print_saved_scalars_diagnostic.rs`)
- `an_unknown_argument_is_unrecognized` (in `src/cli/tests.rs`)
- `a_second_argument_is_extra_not_unrecognized` (in `src/cli/tests.rs`)
- `a_non_utf8_argument_is_reported_lossily` (in `src/cli/tests.rs`)
- `version_text_names_the_package_version` (in `src/cli/tests.rs`)
- `help_text_names_every_flag_and_variable` (in `src/cli/tests.rs`)
- `flags_in_reads_long_flags_once_each_and_skips_short_spellings` (in `src/cli/inventory.rs`)
- `parser_flags_reads_the_parse_arms_and_skips_prose_and_errors` (in `src/cli/inventory.rs`)
- `the_parser_and_help_text_name_the_same_flags` (in `src/cli/inventory.rs`)
- `unrecognized_text_names_the_argument_and_help` (in `src/cli/tests.rs`)
- `unrecognized_text_suggests_a_near_miss_flag` (in `src/cli/tests.rs`)
- `unrecognized_text_suggests_nothing_for_a_different_word` (in `src/cli/tests.rs`)
- `suggested_flag_names_a_near_miss_and_ignores_a_positional` (in `src/cli/inventory.rs`)
- `closest_suggests_only_a_near_miss` (in `src/cli/inventory.rs`)
- `closest_keeps_the_two_edit_budget_at_its_boundary` (in `src/cli/inventory.rs`)
- `edit_distance_counts_insertions_deletions_and_substitutions` (in `src/cli/inventory.rs`)
- `a_two_edit_value_is_still_a_near_miss_and_a_three_edit_one_is_not` (in `src/cli/tests/flag_argument_text.rs`)
- `extra_argument_text_names_the_extra_argument_and_the_flag` (in `src/cli/tests.rs`)
- `unrecognized_text_escapes_control_and_format_characters` (in `src/cli/tests.rs`)
- `escaped_report_text_keeps_plain_text_and_escapes_terminal_controls` (in `src/report_text.rs`)
- `report_path_escapes_terminal_controls_in_a_path` (in `src/report_text.rs`)
- `a_client_failure_report_escapes_terminal_controls_in_the_socket_path` (in `src/ipc/tests/failure_reports.rs`)
- `a_duplicate_listener_error_escapes_terminal_controls_in_the_socket_path` (in `src/ipc/tests/failure_reports.rs`)
- `the_readme_documents_the_cli_flags` (in `src/repo_hygiene/cli_docs.rs`)
- `the_usage_reference_documents_the_cli_flags` (in `src/repo_hygiene/cli_docs.rs`)
- `seek_takes_a_non_negative_whole_number_of_seconds` (in `src/cli/tests.rs`)
- `quit_flag_parses_to_the_quit_command` (in `src/cli/tests.rs`)
- `dismiss_flag_parses_to_the_dismiss_command` (in `src/cli/tests.rs`)
- `balance_takes_a_whole_number_from_zero_to_one_hundred` (in `src/cli/tests.rs`)
- `balance_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_malformed_balance_is_refused` (in `src/ipc/tests/value_validation.rs`)
- `seek_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `every_command_parses_back_from_its_wire_line` (in `src/ipc/tests/command_mapping.rs`)
- `each_command_maps_to_its_player_message` (in `src/ipc/tests/command_mapping.rs`)
- `remote_ten_song_jumps_jump_like_the_keypad_ones` (in `src/ui/tests/jump_tests.rs`)
- `remote_window_commands_toggle_the_separate_windows` (in `src/ui/tests/playlist_window_tests.rs`)
- `remote_repeat_command_flips_the_repeat_flag` (in `src/ui/tests/transport_tests.rs`)
- `remote_shuffle_command_flips_the_shuffle_flag` (in `src/ui/tests/transport_tests.rs`)
- `remote_stop_after_current_command_flips_the_flag` (in `src/ui/tests/transport_tests.rs`)
- `remote_manual_advance_command_flips_the_shared_flag` (in `src/ui/tests/transport_tests.rs`)
- `remote_display_toggles_flip_the_readout_and_autoscroll` (in `src/ui/tests/panels_tests.rs`)
- `remote_menu_commands_toggle_options_and_sort` (in `src/ui/tests/remote_menus_tests.rs`)
- `remote_panel_commands_toggle_file_info_and_preferences` (in `src/ui/tests/panels_tests.rs`)
- `set_title_format_takes_one_non_blank_format` (in `src/cli/tests.rs`)
- `set_title_format_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_set_title_format_line_without_a_format_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `remote_title_format_sets_and_clears_without_touching_the_panel` (in `src/ui/tests/preferences_panel_tests.rs`)
- `set_output_device_takes_one_non_blank_name` (in `src/cli/tests.rs`)
- `set_output_device_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_set_output_device_line_without_a_device_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `remote_output_device_set_and_clear_work_with_the_panel_closed` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `remote_eq_commands_toggle_processing_and_auto` (in `src/ui/tests/mixer_tests.rs`)
- `eq_preamp_takes_a_whole_number_of_decibels_from_minus_twelve_to_twelve` (in `src/cli/tests/eq_arguments.rs`)
- `eq_band_takes_a_one_based_band_and_a_whole_number_of_decibels` (in `src/cli/tests/eq_arguments.rs`)
- `eq_argument_texts_name_the_flag_and_the_range_in_two_lines` (in `src/cli/tests/eq_arguments.rs`)
- `an_eq_band_line_is_one_based` (in `src/ipc/tests/value_validation.rs`)
- `an_eq_gain_or_band_out_of_range_or_malformed_is_refused` (in `src/ipc/tests/value_validation.rs`)
- `remote_eq_preamp_sets_and_forwards_the_curve_without_a_drag` (in `src/ui/tests/mixer_tests.rs`)
- `remote_eq_band_sets_only_that_band_and_forwards_the_curve_without_a_drag` (in `src/ui/tests/mixer_tests.rs`)
- `remote_jump_and_about_commands_toggle_their_panels` (in `src/ui/tests/remote_panels_tests.rs`)
- `remote_bookmarks_command_toggles_the_panel_like_the_options_row` (in `src/ui/tests/bookmarks_tests.rs`)
- `remote_save_list_toggles_like_ctrl_s` (in `src/ui/tests/save_list_remote_tests.rs`)
- `remote_save_preset_opens_and_closes_the_naming_panel` (in `src/ui/tests/save_preset_panel_tests.rs`)
- `remote_fade_stop_starts_the_fade_like_shift_v` (in `src/ui/tests/fade_tests.rs`)
- `remote_fade_stop_on_a_stopped_player_acts_as_stop` (in `src/ui/tests/fade_tests.rs`)
- `remote_seek_steps_seek_like_the_arrows` (in `src/ui/tests/seek_message_tests.rs`)
- `remote_first_and_last_track_jump_like_ctrl_z_and_ctrl_b` (in `src/ui/tests/stepping_tests.rs`)
- `remote_back_steps_up_like_the_back_button` (in `src/ui/tests/browse_navigation_tests.rs`)
- `remote_open_selected_opens_the_selected_song` (in `src/ui/tests/browse_navigation_tests.rs`)
- `remote_open_browse_context_opens_the_menu_for_the_selected_row` (in `src/ui/tests/browse_context_open_tests.rs`)
- `remote_reload_library_returns_to_artists_and_refetches` (in `src/ui/tests/flat_lists_tests.rs`)
- `remote_reverse_flips_the_showing_list` (in `src/ui/tests/reverse_tests.rs`)
- `remote_randomize_shuffles_the_showing_list` (in `src/ui/tests/randomize_tests.rs`)
- `remote_row_moves_run_the_same_handlers` (in `src/ui/tests/move_row_tests.rs`)
- `remote_selection_steps_run_the_same_handler` (in `src/ui/tests/move_selection_tests.rs`)
- `remote_volume_steps_flash_and_clamp_like_the_arrows` (in `src/ui/tests/volume_input_tests.rs`)
- `remote_balance_steps_flash_and_clamp_like_the_shift_chords` (in `src/ui/tests/balance_input_tests.rs`)
- `remote_view_command_switches_to_each_root_view` (in `src/ui/tests/flat_lists_tests.rs`)
- `view_takes_one_of_the_eight_root_names` (in `src/cli/tests.rs`)
- `view_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_near_miss_value_names_the_accepted_word` (in `src/cli/tests/flag_argument_text.rs`)
- `a_value_far_from_every_accepted_word_gets_no_suggestion` (in `src/cli/tests/flag_argument_text.rs`)
- `a_view_name_is_one_of_the_eight_roots` (in `src/ipc/tests.rs`)
- `remote_always_on_top_command_flips_the_flag_and_sets_the_window_level` (in `src/ui/tests/always_on_top_tests.rs`)
- `a_malformed_seek_is_refused` (in `src/ipc/tests/value_validation.rs`)
- `visualizer_takes_one_of_the_three_saved_mode_words` (in `src/cli/tests.rs`)
- `visualizer_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_visualizer_mode_is_one_of_the_three_saved_words` (in `src/ipc/tests/value_validation.rs`)
- `set_visualizer_mode_selects_each_drawing_and_keeps_the_spectrum` (in `src/ui/tests/panels_tests.rs`)
- `remote_seek_seeks_a_loaded_preview_once` (in `src/ui/tests/seek_preview_tests.rs`)
- `remote_seek_without_a_loaded_preview_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `remote_seek_during_a_transport_transition_does_nothing` (in `src/ui/tests/seek_preview_tests.rs`)
- `an_accepted_reply_is_not_a_refusal` (in `src/ipc/tests.rs`)
- `a_reply_other_than_acceptance_is_reported_as_refused` (in `src/ipc/tests/failure_reports.rs`)
- `a_refusal_reason_escapes_terminal_controls` (in `src/ipc/tests/failure_reports.rs`)
- `a_refusal_report_does_not_claim_no_player_answered` (in `src/ipc/tests/failure_reports.rs`)
- `an_unreachable_report_names_the_socket_and_the_io_error` (in `src/ipc/tests/failure_reports.rs`)
- `a_refusal_from_a_running_player_is_not_reported_as_no_player` (in `src/ipc/tests/connection_io.rs`)
- `sending_with_no_listener_is_an_error` (in `src/ipc/tests/connection_io.rs`)
- `the_unresolved_socket_path_report_names_the_variables_that_resolve_one` (in `src/ipc/tests/failure_reports.rs`)
- `the_listener_unresolved_socket_path_report_names_the_same_variables` (in `src/ipc/tests/failure_reports.rs`)
- `an_accept_failure_reports_once_per_streak_and_pauses_before_retrying` (in `src/ipc/tests/connection_io.rs`)
- `a_slow_client_is_bounded_by_one_deadline_for_the_whole_line` (in `src/ipc/tests/connection_io.rs`)
- `a_byte_dripping_reply_is_bounded_by_one_client_deadline` (in `src/ipc/tests/connection_io.rs`)
- `an_unanswered_report_names_the_socket_and_says_the_command_may_have_run` (in `src/ipc/tests/failure_reports.rs`)
- `an_unreadable_reply_is_reported_as_unanswered_not_as_no_player` (in `src/ipc/tests/connection_io.rs`)
- `a_reply_that_fills_the_cap_without_a_newline_is_unanswered` (in `src/ipc/tests/connection_io.rs`)
- `a_reply_buffered_before_the_peer_closed_is_still_read` (in `src/ipc/tests/connection_io.rs`)
- `a_peer_that_closes_without_a_reply_ends_the_read_empty` (in `src/ipc/tests/connection_io.rs`)
- `play_url_takes_one_non_empty_url` (in `src/cli/tests.rs`)
- `play_url_trims_surrounding_whitespace_from_the_url` (in `src/cli/tests.rs`)
- `play_url_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_play_url_line_without_a_url_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `play_url_refuses_control_characters_inside_the_url` (in `src/cli/tests.rs`)
- `a_play_url_with_an_embedded_control_character_is_refused` (in `src/ipc/tests.rs`)
- `bookmark_takes_one_non_blank_url_with_no_control_characters` (in `src/cli/tests.rs`)
- `bookmark_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_bookmark_line_without_a_url_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `a_bookmark_with_an_embedded_control_character_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `a_command_line_over_the_cap_is_refused` (in `src/ipc/tests.rs`)
- `a_command_line_over_the_cap_is_refused_before_connecting` (in `src/ipc/tests.rs`)
- `the_note_cap_sits_above_the_longest_note_the_wire_can_carry` (in `src/ipc/tests.rs`)
- `the_title_format_cap_sits_above_the_longest_format_the_wire_can_carry` (in `src/ipc/tests.rs`)
- `the_name_cap_sits_above_the_longest_name_the_wire_can_carry` (in `src/ipc/tests.rs`)
- `the_play_url_cap_sits_above_the_longest_url_the_wire_can_carry` (in `src/ipc/tests.rs`)
- `a_long_play_url_round_trips_through_the_listener` (in `src/ipc/tests.rs`)
- `a_quit_command_is_acknowledged_and_reaches_the_player` (in `src/ipc/tests.rs`)
- `remote_play_url_opens_the_panel_and_plays_it` (in `src/ui/tests/play_url_tests.rs`)
- `remote_play_url_with_an_invalid_scheme_keeps_the_panel_open_with_the_report` (in `src/ui/tests/play_url_tests.rs`)
- `a_failed_remote_album_append_fetch_is_reported_not_an_empty_album` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `a_failed_remote_artist_append_fetch_is_reported_not_an_empty_artist` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `a_remote_songs_to_add_reply_maps_an_error_and_a_timeout_to_the_report` (in `src/ui/tests/browse_context_remote_append_tests.rs`)
- `open_list_takes_one_non_blank_name` (in `src/cli/tests.rs`)
- `open_list_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `open_list_unknown_name_text_names_the_rule_and_the_nearest_saved_list` (in `src/cli/tests/flag_argument_text.rs`)
- `open_list_refusal_refuses_only_a_name_the_loaded_settings_prove_unknown` (in `src/cli/tests/flag_argument_text.rs`)
- `an_open_list_line_without_a_name_is_refused` (in `src/ipc/tests/remainder_list_commands.rs`)
- `remote_open_list_opens_the_named_saved_list` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_open_list_matches_ignoring_case_and_is_a_noop_unknown` (in `src/ui/tests/saved_list_open_tests.rs`)
- `play_list_takes_one_non_blank_name` (in `src/cli/tests.rs`)
- `play_list_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `play_list_unknown_name_text_suggests_the_nearest_saved_list` (in `src/cli/tests/flag_argument_text.rs`)
- `play_list_unknown_name_text_keeps_stored_order_when_two_names_tie` (in `src/cli/tests/flag_argument_text.rs`)
- `play_list_unknown_name_text_omits_the_suffix_for_a_non_near_miss` (in `src/cli/tests/flag_argument_text.rs`)
- `play_list_unknown_name_text_refuses_any_name_with_no_saved_lists` (in `src/cli/tests/flag_argument_text.rs`)
- `play_list_name_is_known_matches_saved_names_ignoring_ascii_case` (in `src/cli/tests/flag_argument_text.rs`)
- `a_play_list_line_without_a_name_is_refused` (in `src/ipc/tests/remainder_list_commands.rs`)
- `remote_play_list_plays_the_named_saved_list` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_play_list_is_a_noop_for_an_unknown_name` (in `src/ui/tests/saved_list_open_tests.rs`)
- `remote_play_list_of_an_empty_saved_list_starts_nothing` (in `src/ui/tests/saved_list_open_tests.rs`)
- `rename_list_takes_one_non_blank_name` (in `src/cli/tests.rs`)
- `rename_list_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_rename_list_line_without_a_name_is_refused` (in `src/ipc/tests/remainder_list_commands.rs`)
- `search_flags_take_one_non_blank_query` (in `src/cli/tests.rs`)
- `search_argument_text_names_the_flag_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `a_search_line_without_a_query_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `remote_search_submits_the_query_like_the_search_box` (in `src/ui/tests/search_tests.rs`)
- `remote_catalog_search_submits_the_query_like_the_catalog_button` (in `src/ui/tests/search_tests.rs`)
- `remote_clear_search_while_a_search_is_active_matches_the_clear_button` (in `src/ui/tests/search_tests.rs`)
- `remote_clear_search_without_an_active_search_clears_only_the_query` (in `src/ui/tests/search_tests.rs`)
- `the_parser_and_wire_protocol_name_the_same_commands` (in `src/cli/inventory.rs`)
- `set_skin_takes_one_non_blank_path` (in `src/cli/tests.rs`)
- `set_skin_argument_text_names_the_rule_and_the_typed_value` (in `src/cli/tests/flag_argument_text.rs`)
- `delete_preset_unknown_name_text_suggests_the_nearest_saved_preset` (in `src/cli/tests/flag_argument_text.rs`)
- `delete_preset_unknown_name_text_has_no_suffix_for_a_far_name` (in `src/cli/tests/flag_argument_text.rs`)
- `delete_preset_unknown_name_text_refuses_a_builtin_name_with_no_suffix` (in `src/cli/tests/flag_argument_text.rs`)
- `delete_preset_name_is_saved_matches_ignoring_ascii_case` (in `src/cli/tests/flag_argument_text.rs`)
- `set_skin_pack_text_names_the_typed_path_and_the_reason` (in `src/cli/tests.rs`)
- `a_set_skin_line_without_a_path_is_refused` (in `src/ipc/tests/remainder_commands.rs`)
- `a_playing_query_names_the_track_with_the_bar_label_and_readout` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_paused_and_stopped_query_report_their_state_words` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_query_with_no_current_track_reports_nothing_playing` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_saved_title_format_changes_the_printed_label` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `an_unknown_track_names_its_id_with_the_placeholder_time` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_control_character_in_the_title_prints_escaped` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_query_leaves_playback_and_view_state_untouched` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `an_armed_stop_after_current_appends_its_suffix` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_live_play_next_queue_appends_the_queued_row_title` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_control_character_in_the_queued_title_prints_escaped` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_stale_play_next_queue_appends_nothing` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `both_armed_states_append_their_suffixes_in_the_fixed_order` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `the_nothing_playing_line_never_carries_a_suffix` (in `src/ui/tests/remote_now_playing_tests.rs`)
- `a_query_is_answered_with_the_payload_line_the_ui_sends` (in `src/ipc/tests/query.rs`)
- `a_query_with_no_ui_answers_the_existing_refusal_line` (in `src/ipc/tests/query.rs`)
- `a_query_the_ui_never_answers_reports_the_refusal_line_after_the_deadline` (in `src/ipc/tests/query.rs`)
- `an_action_command_still_answers_ok_after_queueing` (in `src/ipc/tests/query.rs`)
- `a_query_reply_is_the_payload_or_the_escaped_refusal_reason` (in `src/ipc/tests/query.rs`)
- `now_playing_prints_the_answered_payload_line_on_stdout_and_exits_0` (in `tests/now_playing_query_diagnostic.rs`)
- `now_playing_with_no_player_answers_its_report_on_stderr_and_exits_1` (in `tests/now_playing_query_diagnostic.rs`)
- `remote_flags_parse_to_their_commands` (in `src/cli/tests/remote_flags.rs`)
- `the_now_playing_flag_takes_no_argument_and_is_suggested_on_a_near_miss` (in `src/cli/tests/remote_flags.rs`)
- `escape_terminal_text_keeps_printable_text_and_escapes_controls_and_format_characters` (in `src/report_text.rs`)
- `output_device_unknown_name_text_suggests_the_nearest_device_name` (in `src/cli/tests/flag_argument_text.rs`)
- `output_device_unknown_name_text_has_no_suffix_for_a_far_name` (in `src/cli/tests/flag_argument_text.rs`)
- `output_device_refusal_refuses_only_a_name_no_enumerated_device_carries` (in `src/cli/tests/flag_argument_text.rs`)

**History.** An extra argument after a recognized flag was reported as unrecognized until
2026-12-04: `nostalgia --help --version` told the reader `--version` was an unrecognized argument
while `--help`'s own text lists it as a flag. `CliAction::ExtraArgument` and `extra_argument_text`
name it as an unexpected argument after the flag instead. Remote-control failures were all
reported as `no running player answered` until 2026-12-11: a player that answered and refused is
now named as a refusal, and a client that could not resolve a socket path now names the variables
that resolve one instead of reporting that no player is running. Until 2026-12-12 a reply that
could not be read whole — a deadline, a read error, or a non-UTF-8 reply — was still reported as
`no running player answered` even though the player had taken the connection;
`SendFailure::Unanswered` now says the command was not acknowledged and may still have been
applied. A refusal reason from the socket's owner was printed raw until 2026-12-11; it is now
escaped like an unexpected reply. The unresolved-socket line named
only `XDG_RUNTIME_DIR` and "a settings path" until 2026-12-11; the client and listener reports now
share one list naming all four variables that resolve a path. A remote seek accepted during a
Stop transition reached the preview being discarded and restored the cleared readout until
2026-12-11; it is now ignored while any transport transition is in flight. Until 2026-12-11 the
remote-control listener retried every `accept` failure without a pause or a report, so a
persistent failure spun its thread; it now pauses and reports once per streak, and the next
accepted connection starts a fresh streak. A remote `quit` command and its reply-before-close
ordering were added 2026-12-11: before that a script had no command to stop a running player, and
the listener always queued a command before writing its acceptance. Until 2026-12-11 the listener
accepted a `play-url` whose URL carried a control character even though the client refused one;
both now refuse it, so the URL cannot split the one-command line or ride the reply echo raw. The
remote `time-display` and `autoscroll` toggles were added 2026-12-11: before them the readout mode
and the title's autoscroll had no remote publisher. The remote `fade-stop` command was added
2026-12-11: before that a script could stop abruptly but had no way to run the player's graceful
fade-out. Until 2026-12-11 replacing a socket left by a dead player was an unlocked
probe-remove-bind, so two launches starting together could unlink each other's listener and leave
one player unreachable; the replacement now holds a sibling lock and re-probes under it. Until
2026-12-11 the remote-control client read its reply with only a per-read timeout, so a socket
owner that dripped one byte before each timeout could hold a `--flag` invocation for up to
`MAX_REPLY_BYTES` timeouts; the client now bounds the whole reply by one deadline, mirroring the
listener's command-line read. Until 2026-12-12 a remote `add-album-to-list` or
`add-artist-to-list` fetch that failed or timed out was flattened to an empty song list, so a
network failure was indistinguishable from a selection with no songs and left no report; both now
reply through `Message::RemoteSongsToAddFailed` and print the failure on stderr. The remote
`now-playing` query was added 2026-12-17: before that every remote flag was a fire-and-forget
action, so a script or status bar had no way to ask a running player what it was playing. The local
`--print-lists` flag was added 2026-12-17: before that the saved lists' names surfaced only in the
running UI, so a command-line script had no way to ask which saved lists exist. The local
`--print-list` flag was added 2026-12-17: before that a saved list's song ids surfaced only by
opening the list in the running UI, so a command-line script had no way to ask what is inside a
saved list. The local
`--print-bookmarks` flag was added 2026-12-17: before that the saved stream bookmark URLs
surfaced only by opening the BOOKMARKS panel, so a command-line script had no way to ask which
stream URLs the player has saved. The local `--print-eq` flag was added 2026-12-17: before that
the saved equalizer state surfaced only in the equalizer panel, so a command-line script had no
way to read back the curve `--eq-band`, `--eq-preamp`, or `--eq-preset` produces. The `--print-views`
flag was added 2026-12-17: before that the words `--view` accepts surfaced only in `--help`'s
inline list, so a script had to parse help text to enumerate them. A mistyped `--delete-preset`
name rode the wire to the player until 2026-12-17, where it matched nothing and deleted nothing
while the client exited 0; the client now refuses an unknown name before the socket is resolved,
naming the nearest saved name when one is a near miss. Until 2026-12-17 a mistyped `--eq-preset`
name rode the wire to the player, where its handler matched it against nothing and silently
changed nothing while the client exited 0; the client now refuses a name matching neither the
built-in table nor a saved custom — naming the nearest accepted one — before the socket is
resolved, and sends it as before when no settings file is readable. Until 2026-12-17 a mistyped
`--open-list` name rode the wire to the player, where its handler matched it against nothing and
silently touched no view while the client exited 0; the client now refuses, before the socket is
resolved, a name the settings file proves unknown, naming the nearest saved list when one is within
the suggestion distance. A mistyped `--play-list` name
rode the wire to a silent no-op until 2026-12-17: the client now refuses it before the socket path
resolves — naming the nearest saved list name when one is a near miss — whenever the settings file
loads. Until 2026-12-17 a mistyped
`--add-…-to-list` name rode the wire to the player, where its handler matched it against nothing
and appended nothing while the client exited 0; the client now refuses a name no saved list
carries — naming the nearest saved name when one is a near miss — before the socket is resolved,
over the saved lists in stored order, and sends it as before when no settings file is readable.
The local `--print-preset` flag was added 2026-12-17: before that a saved custom preset's stored
curve surfaced only by applying the preset and reading back `--print-eq`'s applied state, so a
command-line script had no way to read one saved curve without applying it. Until 2026-12-17 a
mistyped `--set-output-device` name rode the wire to the player, where its device open matched it
against no enumerated device and the failure landed only in the Preferences row's note while the
client exited 0; the client now refuses a name no enumerated output device carries exactly —
naming the nearest device name when one is a near miss — before the socket is resolved, and sends
it as before when the enumeration fails or returns no names. The local `--print-fade-out` and
`--print-output-device` flags were added 2026-12-17: before that the saved fade-out length and the
picked output device surfaced only in the Preferences panel, so a command-line script had no way to
read them back without the running UI. The local `--print-volume` and `--print-balance` flags were
added 2026-12-18: before that the saved mixer volume and stereo balance surfaced only through the
player's volume and balance sliders, so a command-line script had no way to read them back without
the running UI. The local `--print-repeat` and `--print-shuffle` flags were
added 2026-12-18: before that the saved repeat and shuffle toggles surfaced only through the
transport's Repeat and Shuffle buttons and the options menu, so a command-line script had no way
to read them back without the running UI. The local `--print-manual-advance` flag was added 2026-12-18: before that the saved
Manual playlist advance state surfaced only through the OPTIONS menu's Manual playlist advance row
and the `--manual-advance` remote toggle, so a command-line script had no way to read it back
without the running UI. The local `--print-autoscroll` flag was added 2026-12-18: before that the saved
autoscroll choice surfaced only through the Now Playing title's autoscroll toggle, so a
command-line script had no way to read it back without the running UI. The local `--print-time-display` flag was added 2026-12-18: before that the
saved time-display mode surfaced only through the readout's own click and Ctrl+T toggle, the
OPTIONS menu's Time row, and the `--time-display` remote toggle, so a command-line script had no
way to read it back without the running UI. The local
`--print-always-on-top` flag was added 2026-12-18: before that the saved always-on-top toggle
surfaced only through the window's level and the `--always-on-top` remote toggle, so a
command-line script had no way to read it back without the running UI. The local `--print-shade` flag was added 2026-12-18: before that the saved
window-shade mode surfaced only through the main window's shade roll-up and the `--shade`/`--unshade`
remote toggles, so a command-line script had no way to read it back without the running UI. The local `--print-playlist-window` flag was added 2026-12-18: before that the
saved playlist editor window open state surfaced only through the player row's PL button, the E
shortcut, the options menu, and the `--playlist-window` remote toggle, so a command-line script had
no way to read it back without the running UI. The local
`--print-visualization-window` flag was added 2026-12-18: before that the saved
visualization-window open flag surfaced only through the visualization window's own presence and
the `--visualization-window` remote toggle, so a command-line script had no way to read it back
without the running UI. The local
`--print-playlist-window-shade` flag was added 2026-12-18: before that the saved playlist-window
shade state surfaced only through the playlist editor window's title bar `□` and its shade strip,
and the `--playlist-window-shade`/`--playlist-window-unshade` remote toggles, so a command-line
script had no way to read it back without the running UI. The local `--print-eq-panel` and
`--print-library-panel` flags were added 2026-12-18: before that the saved equalizer-panel and
library-panel visibility surfaced only through the `EQ` button and the `E`/Alt+G keys, the OPTIONS
menu's `Library: Shown/Hidden` row and the `L`/Shift+L keys, and the `--equalizer`/`--library`
remote toggles, so a command-line script had no way to read either back without the running UI.
The local `--print-visualizer-mode` flag was added 2026-12-18: before that the saved visualizer
mode surfaced only through the LCD visualizer row and the `--visualizer` remote setter, so a
command-line script had no way to read it back without the running UI.
The local `--print-library-view` flag was added 2026-12-18: before that the saved library view
surfaced only through the library reopening on it at the next launch — the boot's `restore_view`
call — so a command-line script had no way to read it back without the running UI.
The local `--print-current-track` flag was added 2026-12-18: before that the saved last-played
track id surfaced only through the window's now-playing readout and the resume the next launch
performs, so a command-line script had no way to read the saved id back without the running UI.
The local `--print-last-play-url` flag was added 2026-12-18: before that the saved last-played
stream URL surfaced only through the settings file itself and the boot's restore of it, so a
command-line script had no way to read the remembered URL back without the running UI.
The local `--print-recently-played` flag was added 2026-12-18: before that the saved Recently
Played song ids surfaced only through the signed-out Recently Played view, so a command-line
script had no way to read the saved ids back without the running UI.
The local `--print-window-position` and `--print-playlist-window-position` flags were added
2026-12-18: before that the two saved window positions surfaced only through the settings file
itself and the boot's restore of them, so a command-line script had no way to read the saved
geometry back without the running UI.
The local `--print-playlist-window-size` and `--print-visualization-window-size` flags were added
2026-12-18: before that the saved playlist-window and visualization-window sizes surfaced only
through the two windows' own geometry at the next launch, so a command-line script had no way to
read them back without the running UI.
The local `--print-visualization-window-position` flag was added 2026-12-18: before that the saved
visualization-window position surfaced only through the settings file itself and the boot's launch
restore of the visualization window, so a command-line script had no way to read it back without
the running UI.
The local `--print-list-remotes` and `--print-resume-positions` flags were added 2026-12-18:
before that the saved lists' remote playlist ids and the saved whole-second resume positions
surfaced only through the settings file itself — the remotes through the signed-in save flow that
writes them, the resume positions through the seek the next launch performs — so a command-line
script had no way to read either back without the running UI.
The local `--print-actions` flag was added 2026-12-18: before that the action names `--set-key`
accepts surfaced only through the keymap's `ACTIONS` table, the `--set-key` diagnostics'
near-miss suggestions, and the docs' prose, so a command-line script had no way to enumerate
them without the running UI.
The local `--print-signed-in` flag was added 2026-12-18: before that the saved MusicKit sign-in
state surfaced only through the settings file itself — which carries the bearer token in
plaintext — the player's launch reseeding the session, and the Preferences panel's `Sign out`
row, so a command-line script had no way to read it back without the running UI or exposing the
credential.

## Usage documentation

**Guarantee.** README.md's `## Usage` is a brief entry that points at `docs/usage.md`, which is the
single full control reference: what each part of the window does, every keyboard and mouse binding,
the transient panels, the options menu, and how settings, sign-in and playback behave. README.md may
not carry per-control reference prose — the LCD strip's letter meanings, the ` [Paused]` /
` [Stopped]` title suffixes, always-on-top, the equalizer `AUTO` button — because a second copy of
that reference drifts from the app and a user who reads only the README is told live controls are
decoration. The CLI flags `src/cli/parse.rs` accepts, `--always-on-top` included, are the exception
README must keep naming; a flag name is not a control reference, so an occurrence right after `--`
is not counted as one.

**Enforced by.** `control_reference_prose` in `src/repo_hygiene/cli_docs.rs`, scanning README.md; the
per-control prose itself lives only in `docs/usage.md`, and the live letters are wired in
`src/ui/views/now_playing/indicator.rs`.

**Pinned by.**
- `the_readme_stays_a_summary_of_the_usage_reference` (in `src/repo_hygiene/cli_docs.rs`)
- `the_usage_prose_scan_flags_a_control_reference_in_the_readme` (in `src/repo_hygiene/cli_docs.rs`)
- `the_usage_prose_scan_ignores_a_cli_flag_name` (in `src/repo_hygiene/cli_docs.rs`)
- `the_readme_documents_the_cli_flags` (in `src/repo_hygiene/cli_docs.rs`)

**History.** Reconstructed from "The README says the `O` and `I` letters are decorative, but
clicking them opens the Options menu and File info" in `BUGS-FIXED.md`; that README prose was
already trimmed out in `6ab8f88c6` before the entry was filed, so the guarantee recorded here is
the one that keeps the duplicate from growing back.

## Sign-in server

**Guarantee.** The loopback sign-in server never waits for one connection to finish before it reads
the next. A local client that opens a connection and never finishes its request does not hold the
browser's `POST /token` callback behind it:

- The accepted connections are read together — each one is polled without blocking — so one
  connection's cost is not serialized behind the previous one's.
- A connection is dropped when its own budget (`CONNECTION_READ_TIMEOUT`, five seconds) is spent
  from the moment it was accepted; the flow's deadline (`AUTH_TIMEOUT`) is the outer bound.
- The pending connections are capped (`MAX_PENDING_CONNECTIONS`), so a flood of connections cannot
  grow the server's share of the process's file descriptors without bound. When the cap is reached
  the accept loop takes on no more connections until a pending one is served or its budget is spent,
  leaving the rest in the kernel's accept queue; a connection the server has already accepted is
  never displaced by a newer one, so a flood cannot evict the browser's callback after it has been
  accepted.
- One pass of the accept loop takes on at most `MAX_ACCEPTS_PER_PASS` connections, and a connection
  taken on in a pass is served in the next one, so a callback that is queued behind N connections
  the pending list has room for is served within `ceil((N + 1) / MAX_ACCEPTS_PER_PASS) + 1` poll
  intervals (`ACCEPT_POLL_INTERVAL`, 25 ms) — one poll interval for every eight connections queued
  ahead of it. While the list is full the callback waits in the kernel's accept queue until a
  pending connection is served or its budget is spent; the flow's deadline remains the outer bound.
- A bootstrap directory left in the temp dir by a process that died before its guard could remove it
  is swept by the next sign-in once it is older than `BOOTSTRAP_STALE_AFTER` (twice `AUTH_TIMEOUT`).
  A fresher bootstrap directory (which may belong to another running instance), an entry with a
  different name, and a non-directory entry are left alone; a symlink is not followed. A removal
  failure is reported with the directory name escaped, so an attacker-chosen control character in
  a shared temp-directory name cannot reach the terminal raw.
- The browser opener is reaped on a detached `nostalgia-opener-reaper` thread. A launcher still
  running after `OPENER_REAP_TIMEOUT` is killed; both the wait for it to exit and the wait after a
  kill (or a failed kill) poll `try_wait` up to `OPENER_KILL_WAIT`, so a process stuck in
  uninterruptible sleep cannot hold the reaper — or the sign-in thread when the reaper thread
  cannot start — forever. A wait that reaches its bound is reported and the child is left to the
  OS rather than claimed as reaped.
- A transient `accept` failure — `Interrupted` (a signal arrived before a connection could be
  accepted), `ConnectionAborted`, or `ConnectionReset` (a queued peer reset its connection; the
  platform chooses which kind to report) — does not end the flow: the accept loop retries it within
  the pass, up to `MAX_ACCEPTS_PER_PASS`, instead of returning it. Only a failure of the listener
  itself is returned.
- A callback body that repeats `state` or `userToken` with a different value is answered 400 and
  ignored, like a wrong state: an ambiguous repeat cannot decide whether the sign-in succeeds, and
  a local client cannot end a flow by racing a second copy into it. An identical repeat is
  accepted, like an identical repeated `Content-Length` header.
- The bootstrap page is opened without a shell. On Windows the page's path is passed as one
  argument to `explorer.exe`, never through `cmd /C start`, so a temp or profile directory name
  carrying cmd syntax (`&`, `|`, `^`, or a `%NAME%` expansion) cannot inject a command; the Unix
  openers already receive the path as one argument.
- The loopback listener the flow binds is only ever bound by the browser sign-in flow
  (`authorize`), and the seeded relaunch never reaches it: `init_service`'s reseed arm validates
  the saved token pair and stores the session outright, so a launch that reuses its saved
  sign-in runs no listener, opens no browser, and answers no `POST /token`. The listener is
  still ephemeral and loopback-only when the flow does run.

**Enforced by.** `authorize_with_bounds` in `src/music_kit_auth.rs` keeps the accepted connections
in a `Vec` of `PendingConnection`, which is defined in `src/music_kit_auth/server.rs`. The loop's
helpers live in `src/music_kit_auth/server.rs`: every pass calls `serve_pending`, which polls each
pending connection through `http::RequestReader::poll` and serves the ones whose request has
arrived, and then `accept_pending`, which takes on the connections that are waiting.
`accept_pending` delegates the loop to `accept_pending_with` so a test can inject a transient
failure; its `accept_error_is_transient` check retries `Interrupted`, `ConnectionAborted`, and
`ConnectionReset` and returns every other error. `http::RequestReader` owns a non-blocking socket
and parses the request from the bytes received so far, so polling a silent peer reports "nothing
yet" instead of waiting for it; `serve_pending` drops a connection whose budget is spent.
`handle_token` in `src/music_kit_auth/server/route.rs` decodes each callback field once and
compares it with an earlier copy before the nonce check: an identical repeat is skipped, while a
differing repeat is answered 400 and returns `Connection::Continue`, the same non-terminal path a
wrong state takes.
The request parser refuses any `Transfer-Encoding`, since it does not decode transfer codings
and must not interpret the body using a competing `Content-Length` boundary. It refuses a
malformed `Content-Length` instead of treating an ambiguous body boundary as an empty body: the
value must be one or more ASCII digits (a leading `+` is refused), and a digit-only value too
large for `usize` is reported as too large. It also refuses repeated `Content-Length` headers
when they declare different body sizes while accepting identical trimmed values. Repeated `Host`
headers are preserved when their trimmed values agree
and refused when they conflict, so the DNS-rebinding guard never depends on which conflicting
value the parser happened to see last.
The request-size cap (`http::MAX_REQUEST_BYTES`) bounds the bytes the server will buffer: the
reader refuses, at the socket, cap-sized bytes that never terminate the headers, and refuses a
`Content-Length` past the cap before any body byte is read, so a hostile local client cannot make
the sign-in server allocate without bound. A request filling the cap exactly is still served.
`BootstrapPage::write` in `src/music_kit_auth/bootstrap.rs` calls `sweep_stale_bootstrap_dirs`
before creating the new owner-only directory; the sweep reads one
level of the temp dir, removes only aged directories whose names carry `BOOTSTRAP_DIR_PREFIX`, and
reports the failures it hits — a root it cannot read, an entry the listing reports as unreadable, an
entry whose type or modification time cannot be read, and a removal that failed — through its
injected reporter, without failing the new sign-in. The entry and inspect reports format their
directory or path with `Debug`, because a name in the shared temp directory can carry a terminal
control character. `open_in_browser` in `src/music_kit_auth/opener.rs` delegates the Windows
invocation to `windows_opener`, which returns `explorer.exe` with the page path as its single
argument, so no shell parses the path. `reap_child` in `src/music_kit_auth/opener.rs` polls the
opener with `try_wait` up to `OPENER_REAP_TIMEOUT`; `kill_and_reap` then kills it and delegates the
follow-up wait to `kill_and_reap_within`, whose `wait_until_reaped` polls `try_wait` up to
`OPENER_KILL_WAIT` and reports a timeout instead of blocking in `Child::wait`.

**Pinned by.**
- `authorize_serves_the_callback_after_repeated_stalled_connections` (in `src/music_kit_auth/tests/server.rs`)
- `authorize_serves_the_callback_after_a_stalled_connection_is_dropped` (in `src/music_kit_auth/tests/server.rs`)
- `a_stalled_connection_is_dropped_when_its_budget_is_spent` (in `src/music_kit_auth/tests/server.rs`)
- `the_pending_list_is_capped_without_displacing_an_accepted_connection` (in `src/music_kit_auth/tests/server.rs`)
- `one_pass_takes_on_a_bounded_number_of_connections` (in `src/music_kit_auth/tests/server.rs`)
- `an_expired_connection_is_dropped_even_when_its_request_has_arrived` (in `src/music_kit_auth/tests/server.rs`)
- `a_transient_accept_failure_is_retried_instead_of_ending_the_flow` (in `src/music_kit_auth/tests/server.rs`)
- `a_listener_failure_is_returned_instead_of_being_retried` (in `src/music_kit_auth/tests/server.rs`)
- `authorize_ignores_a_callback_that_repeats_state_with_conflicting_values` (in `src/music_kit_auth/tests/authorize.rs`)
- `authorize_ignores_a_callback_that_repeats_user_token_with_conflicting_values` (in `src/music_kit_auth/tests/authorize.rs`)
- `authorize_accepts_identical_repeats_of_a_callback_field` (in `src/music_kit_auth/tests/authorize.rs`)
- `the_reader_reports_a_partial_request_as_incomplete` (in `src/music_kit_auth/tests/http_request.rs`)
- `the_reader_preserves_a_partial_body_between_polls` (in `src/music_kit_auth/tests/http_request.rs`)
- `the_reader_finds_a_header_terminator_split_across_polls` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_rejects_a_malformed_content_length` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_rejects_a_signed_content_length` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_reports_an_unrepresentable_content_length` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_rejects_conflicting_content_lengths` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_accepts_identical_repeated_content_lengths` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_rejects_conflicting_host_headers` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_accepts_identical_repeated_hosts` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_accepts_repeated_headers_with_matching_values` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_rejects_transfer_encoding` (in `src/music_kit_auth/tests/http_request.rs`)
- `the_reader_refuses_headers_past_the_cap_on_the_socket` (in `src/music_kit_auth/tests/http_request.rs`)
- `the_reader_refuses_an_oversized_declared_body_before_reading_it` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_refuses_a_declared_body_past_the_cap` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_accepts_a_request_filling_the_cap_exactly` (in `src/music_kit_auth/tests/http_request.rs`)
- `parse_http_request_refuses_headers_past_the_cap` (in `src/music_kit_auth/tests/http_request.rs`)
- `the_bootstrap_sweep_removes_only_old_bootstrap_directories` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_bootstrap_sweep_skips_a_symlink_instead_of_following_it` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_bootstrap_sweep_escapes_a_hostile_directory_name_in_its_report` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_bootstrap_sweep_reports_an_unreadable_root_through_its_reporter` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_bootstrap_sweep_reports_an_unreadable_entry_through_its_reporter` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_bootstrap_sweep_reports_an_entry_it_cannot_inspect_and_escapes_its_name` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `a_new_bootstrap_write_sweeps_a_stale_directory_from_a_crashed_flow` (in `src/music_kit_auth/tests/bootstrap.rs`)
- `the_windows_opener_passes_the_page_path_without_a_shell` (in `src/music_kit_auth/tests/opener.rs`)
- `a_hung_opener_is_killed_and_reported` (in `src/music_kit_auth/tests/reaper.rs`)
- `a_failed_opener_kill_is_reported_before_waiting_for_the_child` (in `src/music_kit_auth/tests/reaper.rs`)
- `a_killed_opener_that_never_disappears_is_reported_at_the_reap_bound` (in `src/music_kit_auth/tests/reaper.rs`)

**History.** Reconstructed from "A stalled connection is served for its whole budget before the next
one, so repeated stalls starve the sign-in callback" in `BUGS-FIXED.md`. On 2026-10-24 the cap
stopped evicting the oldest accepted connection: eviction could drop the browser's callback between
its header and body reads, so a full list now refuses new accepts until a slot frees. On 2026-12-12
the Windows opener stopped routing the bootstrap page's path through `cmd /C start`, whose parser
read cmd syntax in the path as commands.

## Library request threads

**Guarantee.** Every signed-in library browse, search, song lookup, and playlist write runs on a
detached `nostalgia-rest` helper through `apple_music::threads::off_thread`, and at most
`MAX_IN_FLIGHT_REST_REQUESTS` (64) such helpers may be alive at once. A request past the cap is refused immediately with an error naming the cap
(`all 64 library requests are still in flight; refusing another until one finishes`) instead of
starting another helper. A slot is taken before the spawn and freed by a guard inside the
helper, so a helper that returns, panics, or is dropped after a refused spawn frees its slot. The
shared `ureq` agent's global timeout bounds a stalled server, but it cannot interrupt a blocking
resolver call that never returns (see the artwork fetch's own bound), and a request whose UI
future was replaced keeps its detached thread running; the cap is what keeps repeated requests
against a wedged resolver from accumulating abandoned threads for the life of the process.

**Enforced by.** `off_thread` and `off_thread_with` in `src/apple_music/threads.rs` delegate to
`off_thread_with_cap`, incrementing the process-wide `IN_FLIGHT_REST_REQUESTS` counter before
spawning and holding an `InFlightRestRequest` guard inside the spawned closure.

**Pinned by.**
- `off_thread_refuses_another_request_when_the_cap_is_spent` (in `src/apple_music/tests/threads_and_session.rs`)
- `off_thread_frees_its_slot_when_the_spawn_is_refused` (in `src/apple_music/tests/threads_and_session.rs`)
- `a_panicking_request_frees_its_slot` (in `src/apple_music/tests/threads_and_session.rs`)

## REST transport

**Guarantee.** The REST transport buffers at most `MAX_RESPONSE_BYTES + 1` bytes from either the
wire reader or the decoded stream, and accepts a body only when its decoded length is at most
`MAX_RESPONSE_BYTES` (8 MiB). `ureq`'s reader limit is set one byte above the cap so a body of
exactly the cap reaches EOF instead of tripping the limit on the read past it. Reading the reader
through `std::io::Read::take(MAX_RESPONSE_BYTES + 1)` bounds the decoded buffer and stops a
`Content-Encoding: gzip` response smaller than the cap from expanding the buffered body past it; a
decoded length above the cap is rejected with a message naming the cap before the body becomes a
`String`. A read that hits the wire limit keeps the `reading the response body from` prefix. `text/*`
responses keep `ureq`'s lossy UTF-8 replacement, as `Body::read_to_string()` had. Every
failure after the response headers — a body-read error, a decoded body above the cap, or a body
that is not UTF-8 — names the request URL, `escape_debug`-escaped like the send failure below, so
an unnamed failure cannot be mistaken for a different request. A request that fails to
send names the URL it was sending to — `ureq`'s own messages name no
target, and the UI's report names the fetch, not the endpoint, so the URL is what distinguishes
an album load's songs request from its albums request — with the URL `escape_debug`-escaped,
matching the paging notices, because a followed `next` path is server-controlled.

**Enforced by.** `UreqTransport::request` in `src/apple_music/rest/transport.rs` maps a send
failure's `.call()` to
`AppleMusicError::new(format!("the request to {} failed: {error}", url.escape_debug()))` before any
response is read, then calls
`crate::http::read_capped_body(response.body_mut(), MAX_RESPONSE_BYTES, true)`, which sets the wire
limit and the decoded `take` and checks the decoded length; `request` maps the helper's
`CappedBodyReadError::TooLong` to the cap message and `CappedBodyReadError::Io` to the read prefix
before `String::from_utf8`. The shared sequence itself is pinned by
`read_capped_body_accepts_up_to_cap_bytes` and `read_capped_body_refuses_a_body_one_byte_over_cap`,
and the lossy-UTF-8 path is pinned by
`read_capped_body_replaces_invalid_utf8_in_a_text_response` (in `src/http.rs`). The POST verb —
the create-playlist write (`HttpTransport::post`) — and the PATCH verb — the rename-playlist
edit (`HttpTransport::patch`) — run through this same `request` body, so the signing headers,
`Content-Type`, response cap, and status classification apply to them unchanged, and their pins
sit in the list below.

**Pinned by.**
- `a_response_of_exactly_the_cap_is_accepted` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_compressed_response_larger_than_the_cap_is_rejected` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_response_with_more_wire_bytes_than_the_cap_is_rejected` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_text_response_with_invalid_utf8_keeps_the_lossy_replacement` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_non_utf8_response_body_reports_the_url_in_its_read_error` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_truncated_response_body_reports_a_read_error` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_failed_request_names_the_url_it_was_sending_to` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_control_character_in_a_failed_url_is_escaped_not_sent_raw` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_post_carries_the_tokens_the_json_content_type_and_the_body` (in `src/apple_music/rest/tests/transport.rs`)
- `a_post_401_is_the_auth_kind_and_carries_the_api_error_cause` (in `src/apple_music/rest/tests/transport.rs`)
- `a_patch_carries_the_tokens_the_json_content_type_and_the_body` (in `src/apple_music/rest/tests/transport.rs`)

**History.** Added 2026-10-23 after `Body::read_to_string()` was found to limit only wire bytes
(its 10 MiB `MAX_BODY_SIZE` sits under `ureq`'s gzip decoder), leaving a compressed REST reply
unbounded after decoding — the same exposure the preview downloader had closed.

## REST auth failures

**Guarantee.** An Apple Music REST reply with HTTP status 401 or 403 — a stale or revoked
MusicKit user token, an expired developer token — is classified at the transport as
`AppleMusicErrorKind::Auth` with its message byte-identical to a plain failure's. The browse
fetches reach the report through `fetch_into`/`fetch_level`, whose futures return
`AppleMusicError`, so a stale-sign-in failure is recognizable without parsing the status text. The browse failure report
(both the stderr line and the text the `*LoadFailed` message shows in the browse panel) appends
the recovery hint naming the `Sign in again` button, and the browse panel draws that button
under the report on every level — above the rows when the offline cache served them after the
same failure (see "Offline browse cache") — the button re-runs the blocking `MusicKit` sign-in flow with
the stored session's developer token on the named `nostalgia-signin` thread, stores the fresh
session on success (leaving a failed flow's stored session in place), and refetches the
artists list and any flat list showing the way `SessionReady` does; the flow is a no-op while
one is pending and always clears its pending flag. Non-auth failures report byte-identically
to a plain failure's format, draw no button, and never carry the auth hint.

**Enforced by.** `UreqTransport::request`'s non-success branch in
`src/apple_music/rest/transport.rs` (the 401/403 → `AppleMusicError::new_auth` classification)
and `fetch_failure_report`/`report_names_auth_failure` in `src/ui/loading/reports.rs` (the hint, held
in `AUTH_RECOVERY_HINT`, and the suffix predicate the placeholder button keys on);
`AppleMusicService::sign_in_again`/`sign_in_again_with` in `src/apple_music/session.rs` with
`threads::sign_in_on_thread` in `src/apple_music/threads.rs` (the repeated flow and its
session store); `handlers::browse::sign_in` in `src/ui/handlers/browse/sign_in.rs` (the press
and reply arms).

**Pinned by.**
- `an_http_401_reply_is_classified_as_an_auth_error_with_todays_message` (in `src/apple_music/rest/tests/response_handling.rs`)
- `an_http_403_reply_is_classified_as_an_auth_error_with_todays_message` (in `src/apple_music/rest/tests/response_handling.rs`)
- `an_http_500_reply_classifies_as_other` (in `src/apple_music/rest/tests/response_handling.rs`)
- `new_auth_carries_the_auth_kind_and_new_the_other_kind` (in `src/music_error.rs`)
- `the_kind_survives_clone_and_equality` (in `src/music_error.rs`)
- `an_auth_error_report_appends_the_sign_in_hint` (in `src/ui/loading/reports.rs`)
- `fetch_failure_report_names_the_fetch_and_includes_the_error` (in `src/ui/loading/reports.rs`)
- `the_auth_hint_marks_its_report_and_only_its_report` (in `src/ui/loading/reports.rs`)
- `an_auth_failure_placeholder_draws_the_sign_in_again_button_under_it` (in `src/ui/views/tests/browse.rs`)
- `a_failure_without_the_auth_hint_draws_no_sign_in_again_button` (in `src/ui/views/tests/browse.rs`)
- `root_view_offers_sign_in_again_only_for_an_auth_failure` (in `src/ui/tests/screen_tests.rs`)
- `pressing_sign_in_again_marks_pending_and_a_second_press_is_a_no_op` (in `src/ui/tests/sign_in_tests.rs`)
- `pressing_sign_in_again_without_a_stored_session_clears_pending_with_a_failed_reply` (in `src/ui/tests/sign_in_tests.rs`)
- `a_failed_sign_in_reply_clears_pending_without_refetching` (in `src/ui/tests/sign_in_tests.rs`)
- `a_finished_sign_in_again_refetches_the_showing_level_and_renders_its_rows` (in `src/ui/tests/sign_in_tests.rs`)
- `a_cached_serve_keeps_an_auth_failure_report_and_offers_sign_in_again` (in `src/ui/tests/browse_cache_tests.rs`)
- `sign_in_again_with_stores_the_fresh_session_over_the_stale_one` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_in_again_with_a_failed_flow_keeps_the_session_and_reports_the_line` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_in_again_without_a_session_names_the_missing_token` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_in_again_repeats_the_stored_session_developer_token` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_in_again_runs_on_the_named_thread_and_surfaces_a_panic_as_an_error` (in `src/apple_music/tests/threads_and_session.rs`)

**History.** Added 2026-10-30 when a stale stored MusicKit token was found to seed a session
whose every signed-in fetch fails with a bare `HTTP 401/403` report, indistinguishable from any
other REST failure. Extended 2026-12-11 by the feature role, landing the plan
"Re-authenticate without a restart after an auth failure": the report named the recovery but
the only way to reach it was quitting; the report now carries the `Sign in again` button and
the blocking flow it re-runs.

## REST missing resources

**Guarantee.** An Apple Music REST reply with HTTP status 404 — the named library resource no
longer exists — is classified at the transport as `AppleMusicErrorKind::NotFound`, with its
message byte-identical to a plain failure's. A saved-list id resolution treats that kind as an
absent row and drops it, exactly as it drops an id the sample library cannot name; every other
lookup failure (a transport error, a timeout, an unreadable reply) fails the whole resolution
with the failing id in the cause, so opening a saved list cannot show a silently shortened list
when the network fails. The failure is reported through the songs list's ordinary
`SongsLoadFailed` path.

**Enforced by.** `UreqTransport::request`'s non-success branch in
`src/apple_music/rest/transport.rs` (the 404 → `AppleMusicError::new_not_found` classification),
`AppleMusicService::try_resolve_songs` in `src/apple_music/browse.rs` (the NotFound → absent-row
fold and the other-failure propagation), and `resolve_into_with` in
`src/ui/handlers/save_list/open.rs` (the failed list and its report).

**Pinned by.**
- `new_not_found_carries_the_not_found_kind_and_renders_bare` (in `src/music_error.rs`)
- `a_404_without_an_api_error_body_is_classified_as_not_found` (in `src/apple_music/rest/tests/response_handling.rs`)
- `try_resolve_songs_keeps_a_not_found_id_as_an_absent_row` (in `src/apple_music/tests/song_resolution.rs`)
- `try_resolve_songs_reports_a_transport_failure_with_its_id` (in `src/apple_music/tests/song_resolution.rs`)
- `a_404_in_a_saved_list_drops_that_row_and_loads_the_rest` (in `src/ui/tests/saved_list_resolution_tests.rs`)

**History.** Added 2026-12-12 by the robustness role: `resolve_songs` folded every lookup
failure to `None`, so a signed-in saved list opened on a failing network appeared complete but
was silently missing every row whose request failed.

## REST rate limiting

**Guarantee.** An Apple Music REST reply with HTTP status 429 — Apple Music counted too many
requests from this token and asks the client to back off — is classified at the transport as
`AppleMusicErrorKind::Throttled` with its message byte-identical to a plain failure's except
that a `Retry-After` header naming a whole number of seconds is echoed into it as
` (retry after N s)`; an absent, blank, or unparseable `Retry-After` (HTTP dates included) is
ignored and leaves the message bare. Every other non-success status keeps its classification
(401/403 → `Auth`, 404 → `NotFound`, the rest → `Other`). The browse failure report appends the recovery hint
naming the wait-and-retry recovery (the Retry button, or reopening the failed list);
non-throttled failures report
byte-identically to a plain failure's format, and the auth hint is not appended on top. The Save
list panel's note line names the same kind for a throttled create
(`Apple Music save failed — rate-limited, try again`) instead of its generic failure note,
because the panel's `Save` button is the retry; its stderr report stays the verbatim failure and
the local save stands.

**Enforced by.** `UreqTransport::request`'s non-success branch in
`src/apple_music/rest/transport.rs` (the 429 → `AppleMusicError::new_throttled` classification
and the `Retry-After` echo), `RestLibrary::fetch_parsed` in `src/apple_music/rest/paging.rs`
(which names a later page with `AppleMusicError::with_message`, keeping the transport's kind),
`fetch_failure_report` in `src/ui/loading/reports.rs` (the hint, held in
`THROTTLED_RECOVERY_HINT`), and `save_list_synced` in `src/ui/handlers/save_list/save.rs` (the
throttled create's panel note).

**Pinned by.**
- `an_http_429_reply_is_classified_as_throttled_with_the_retry_after` (in `src/apple_music/rest/tests/response_handling.rs`)
- `an_http_429_without_a_retry_after_classifies_as_throttled_without_the_parenthetical` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_malformed_retry_after_is_not_echoed_into_the_message` (in `src/apple_music/rest/tests/response_handling.rs`)
- `an_http_500_reply_classifies_as_other` (in `src/apple_music/rest/tests/response_handling.rs`)
- `a_classified_failure_keeps_its_kind_through_the_page_naming` (in `src/apple_music/rest/tests/paging.rs`)
- `new_throttled_carries_the_throttled_kind_and_renders_bare` (in `src/music_error.rs`)
- `the_throttled_kind_survives_clone_and_equality` (in `src/music_error.rs`)
- `a_throttled_error_report_appends_the_retry_hint` (in `src/ui/loading/reports.rs`)
- `a_throttled_save_reports_the_rate_limit_hint_and_keeps_the_local_save` (in `src/ui/tests/save_list_remote_tests.rs`)

**History.** Added 2026-10-30 by the feature role, landing the plan "Surface Apple Music's HTTP
429 in the browse failure reports" — a throttled fetch reported a bare `HTTP 429`
indistinguishable from a hard failure with no pointer at the Retry button the Artists view
already offered. Extended 2026-12-12 by the improve role: a throttled save showed the generic
`Apple Music save failed` note with no hint while a throttled browse fetch named waiting and
retrying; the Save list panel now names saving again.

## Preview download

**Guarantee.** The preview download buffers at most `MAX_PREVIEW_BYTES + 1` bytes from either the
wire reader or the decoded stream, and accepts a body only when its decoded length is at most
`MAX_PREVIEW_BYTES` (10 MiB). `ureq`'s reader limit is set one byte above the cap so a body of
exactly the cap reaches EOF instead of tripping the limit on its last byte, while a larger wire
body still fails the read. Reading that reader through `std::io::Read::take(MAX_PREVIEW_BYTES +
1)` stops a `Content-Encoding: gzip` response smaller than the cap from expanding the buffered
preview past it; the decoded take rejects before the decoder when its extra byte is present. The
decoded over-cap failure names the cap; every download and decode failure — transport, status,
read, over-cap, decode — also names the URL it was fetching, debug-escaped with `escaped_url`
because the URL is API-supplied text and `preview_url_problem` rejects only the Cc control
category, so a Unicode format character such as the right-to-left override would otherwise
reach the report raw; a failed play's stderr report says which asset failed and how.
At most `MAX_IN_FLIGHT_DOWNLOADS` (16) preview-download helper threads may be alive at once,
process-wide. A fetch that never returns — a blocking resolver call the request bound cannot
interrupt — cannot leave one abandoned thread per track change; a download past the cap is
refused with an error naming the cap, and the next play or preload tries again once a slot frees.

**Enforced by.** `read_capped_preview_body` in `src/audio/preview/download.rs` calls
`crate::http::read_capped_body(response.body_mut(), MAX_PREVIEW_BYTES, false)`, which sets the wire
limit and the decoded `take` and checks the decoded length; `read_capped_preview_body` maps the
helper's `CappedBodyReadError::TooLong` to the cap message and `CappedBodyReadError::Io` to the
read prefix, both naming the URL escaped by `escaped_url`, which every download and decode
failure in that module uses. The failed-download stderr line is `playback_failure_report` in
`src/audio/player/worker/download.rs`, a named pure helper like the seek and fade report helpers,
pinned by `playback_failure_report_names_the_url_and_the_cause`; it echoes the URL with `Debug` so
a hostile value reads as escaped text. `fetch_audio_cached`'s finite branch composes the request
(`open_preview`, whose status check names the URL), the capped read, and the decode. The download
does not use `Body::read_to_vec`, whose limiter sits under `ureq`'s gzip decoder and so counts
compressed bytes. The shared sequence itself is pinned by
`read_capped_body_accepts_up_to_cap_bytes` and
`read_capped_body_refuses_a_body_one_byte_over_cap`, and the binary pass-through is pinned by
`read_capped_body_ignores_lossy_for_a_non_text_response` (in `src/http.rs`).
`start_download_with_cap` in `src/audio/player/worker/download.rs` takes a slot before spawning
and passes an `InFlightDownload` guard into the helper, which frees it when the fetch returns,
panics, or the spawn fails; past the cap it returns the refusal instead of spawning.

**Pinned by.**
- `a_download_refuses_another_when_the_cap_is_spent_on_a_stalled_fetch` (in `src/audio/player/worker/download.rs`)
- `a_refused_download_spawn_frees_its_slot` (in `src/audio/player/worker/download.rs`)
- `a_panicking_fetch_frees_its_slot` (in `src/audio/player/worker/download.rs`)
- `a_compressed_preview_larger_than_the_cap_is_rejected` (in `src/audio/tests/preview_download.rs`)
- `a_preview_with_more_wire_bytes_than_the_cap_is_rejected` (in `src/audio/tests/preview_download.rs`)
- `a_preview_of_exactly_the_cap_reaches_the_decoder` (in `src/audio/tests/preview_download.rs`)
- `a_downloaded_preview_decodes_and_reports_its_encoded_length` (in `src/audio/tests/preview_download.rs`)
- `playback_failure_report_names_the_url_and_the_cause` (in `src/audio/tests/sources.rs`)
- `a_preview_failure_escapes_format_characters_in_the_url` (in `src/audio/tests/preview_download.rs`)

**History.** Added 2026-10-23 after the wire-byte cap was found to let a small gzip body expand
past 10 MiB before decoding; the decoded-byte fix keeps the original wire cap alongside it. The
wire limit was later raised one byte above the cap so an exactly-at-cap preview is read instead
of failing the limit on its last byte, the same boundary the REST transport raised. Added
2026-12-05 with the playback failure report helper: the failed-download stderr line is a named pure
helper (`playback_failure_report` in `src/audio/player/worker/download.rs`) pinned by
`playback_failure_report_names_the_url_and_the_cause`, like the seek and fade report helpers, so a
failed play's stderr line says which asset failed and how. Updated 2026-12-11 by the security
role: the download messages had echoed the URL raw on the claim that
`preview_url_problem` rejects control characters, but that guard covers only Cc, so an
API-supplied format character reached the terminal; each message now escapes the URL.

## Preview replay cache

**Guarantee.** The audio worker keeps the last successfully decoded preview body, keyed by its URL,
and decodes that body again instead of downloading when the same URL is replayed — after a Stop
whose remembered preview URL Play restarts, or when Repeat replays a one-song list. The cache holds
one body, bounded by `MAX_PREVIEW_BYTES`, and a different URL replaces it, so it does not grow with
the tracks played. A download or decode that fails is not cached, so the next play tries again.

**Enforced by.** `audio::preview::PreviewCache::get` and `store` in `src/audio/preview.rs`, used by
`fetch_audio_cached` — the `run_worker` fetch closure in `src/audio/player/worker/mod.rs` checks the
URL before it opens a request and stores a body only after it decoded. `DecodedPreview` carries
the encoded body it decodes, so a cache miss stores the body the download produced; a streamed
body (see Preview streaming) has no end to store and is never cached.

**Pinned by.**
- `preview_cache_replays_the_same_url_without_loading_it_again` (in `src/audio/tests/preview_download.rs`)
- `preview_cache_keeps_only_the_last_url_and_never_caches_a_failed_load` (in `src/audio/tests/preview_download.rs`)
- `a_cached_preview_replays_the_same_decodable_body_without_the_server` (in `src/audio/tests/preview_download.rs`)

## Preview streaming

**Guarantee.** A URL the play guard accepted whose response carries no known body length, a
streamed-audio shape (a chunked transfer encoding, or the Shoutcast media types `audio/mpeg` and
`audio/aacp`), and an MPEG audio frame header in its first 4 KiB plays while it downloads: the
worker fetches it twice (a first request through the
bounded preview agent reads the headers and is dropped unread, because that agent's global bound
would cut an open-ended body thirty seconds into the stream, then a re-open through the streaming
agent), decodes it as mp3 through the forward-buffering adapter, and the source reads the network
as the player pulls it. The streaming agent carries no global body bound, keeps the preview agent's
no-redirect, no-proxy, and internal-address-resolver guards, and bounds its connect and
response-header phases at `PREVIEW_TIMEOUT`, so a server that stalls before the body cannot block
the worker forever. Body reads stay unbounded during playback, which is the point, but the
first 4 KiB are read before the decoder opens and must arrive within `STREAM_HEAD_TIMEOUT`
(30 s): that head read runs on a named helper thread because a blocking read has no deadline,
and a read still blocked when the bound elapses is abandoned and reported as a failed play
(`reading the stream from <url> failed: no audio data arrived within …`) instead of wedging the
worker, which serves every later play, stop, and volume command. An abandoned read cannot be
cancelled: its thread and connection live until the peer sends data or closes. So repeated stalled
Plays cannot accumulate them without bound — at most `MAX_STREAM_HEAD_READERS` (16) head reads may
be outstanding, and a Play that would start another while the cap is spent fails at once
(`all 16 stream head reads are still stalled; refusing another until one ends`) instead of
spawning a thread; a slot is freed when an abandoned read ends. The adapter
retains at most `MAX_BUFFERED_STREAM_BYTES` (1 MiB) of the body: once a stream outgrows that, it
drops the oldest already-consumed bytes and keeps the newest `RETAINED_STREAM_WINDOW_BYTES`
(512 KiB) seekable, so a live body cannot grow the process without bound. It answers seeks only
within the retained window, so a seek before it or past the bytes read — or an end-relative seek,
since a stream has no end — is refused without another network read. The decoder's format probe
runs at open, before the cap is reached, so the bounded window does not disturb it. Before the
decoder opens, the first 4 KiB are checked for an MPEG audio frame header, so an
endless body that is not mp3 is refused instead of hunted through forever (no cap bounds a
stream); an `audio/aacp` body is AAC rather than MPEG audio, so it is refused there rather than
decoded. The decoder is then rewound to the stream's first byte, so it reads the start (an ID3 or
Xing tag included) instead of resuming after the checked prefix. A streamed append loads the
player but reports no duration, no format, and no bitrate
(a stream has no known end to measure), while the spectrum flows from the appended source as for
any preview; the stream ends only when the server closes, which is when the finished gate may
answer true. A streamed body is never cached, so the next play of the URL fetches it again. Every
response with a known length, or with neither a chunked transfer encoding nor a stream media
type, plays through the capped download exactly as before, from its first request.

**Enforced by.** `audio::preview::fetch_audio_cached` in `src/audio/preview.rs` (the branch);
`streams_by_shape`, `decode_streaming_audio`, `decode_streaming_audio_with_timeout`,
`read_stream_head`, `read_stream_head_with_cap`, and `MAX_STREAM_HEAD_READERS` in
`src/audio/preview/stream.rs` (the streaming decode with its frame-header gate, and the bounded
head read with its outstanding-read cap); and `stream_agent` in `src/audio/preview/agents.rs` (the
streaming agent), `audio::buffering::BufferingReader` in
`src/audio/buffering.rs` (the forward-buffering `Read + Seek` adapter), and the `FetchedAudio`
append arms in `audio::player::rodio_player::RodioPlayer` in `src/audio/player/rodio_player.rs`,
whose format and length cells are overwritten by every append in either arm.

**Pinned by.**
- `an_open_ended_stream_plays_through_the_worker` (in `src/audio/tests/preview_stream.rs`)
- `a_close_delimited_audio_mpeg_body_streams_by_its_media_type` (in `src/audio/tests/preview_stream.rs`)
- `a_lengthless_mp4_preview_stays_on_the_capped_download` (in `src/audio/tests/preview_stream.rs`)
- `a_streamed_url_is_never_cached` (in `src/audio/tests/preview_stream.rs`)
- `a_stream_decodes_from_its_first_frame_after_the_frame_check` (in `src/audio/tests/preview_stream.rs`)
- `the_stream_agent_carries_the_documented_transport_settings` (in `src/audio/tests/preview_stream.rs`)
- `the_stream_agent_builder_takes_an_injectable_bound` (in `src/audio/tests/preview_stream.rs`)
- `the_stream_agent_refuses_a_hostname_that_resolves_to_loopback` (in `src/audio/tests/preview_stream.rs`)
- `a_stream_that_sends_headers_then_stalls_misses_the_head_bound` (in `src/audio/tests/preview_stream.rs`)
- `a_stream_without_an_mp3_frame_is_refused_before_the_decoder_opens` (in `src/audio/tests/preview_stream.rs`)
- `read_stream_head_reads_exactly_the_sync_search_window` (in `src/audio/preview/stream.rs`)
- `read_stream_head_returns_a_short_stream_at_eof` (in `src/audio/preview/stream.rs`)
- `read_stream_head_retries_an_interrupted_read` (in `src/audio/preview/stream.rs`)
- `read_stream_head_propagates_a_mid_read_error` (in `src/audio/preview/stream.rs`)
- `read_stream_head_refuses_another_read_when_the_cap_is_spent_on_stalls` (in `src/audio/preview/stream.rs`)
- `starts_with_mpeg_audio_frame_requires_every_defined_field` (in `src/audio/preview/stream.rs`)
- `a_read_serves_new_bytes_and_then_the_buffer_without_rereading` (in `src/audio/buffering.rs`)
- `a_seek_into_the_read_bytes_rereads_from_the_buffer` (in `src/audio/buffering.rs`)
- `a_seek_past_the_read_bytes_is_refused_without_reading_the_source` (in `src/audio/buffering.rs`)
- `a_long_stream_drops_old_bytes_so_the_buffer_stays_bounded` (in `src/audio/buffering.rs`)

**History.** Added 2026-12-11 with "Play-a-URL, part 2/2" — an open-ended body could not play at
all before: the worker buffered the whole body under the cap and waited on a body that never ends.
Updated 2026-12-11 by the bugfix role: the adapter had retained every byte it read, so a long
stream grew the process until an OOM kill; it now keeps a bounded recent window.
Updated 2026-12-11 by the robustness role: the streaming body's head read had no bound, so a
server that sent the streaming headers and then stalled before its first audio byte blocked the
audio worker forever; the head read now runs on a helper thread under `STREAM_HEAD_TIMEOUT` and
reports a failed play instead.
Updated 2026-12-12 by the robustness role: a stalled head read is abandoned but cannot be
cancelled, so repeated stalled Plays each left a blocked thread and connection behind; outstanding
head reads are now capped at 16, and the next streaming Play is refused with a named failure until
one ends.

## Preview preload

**Guarantee.** The moment a play commits, the UI asks the audio backend to download and decode the
preview of the song the next advance would select — the same `forward_track_id` pick the preview-end
advance and Next share — so the advance appends an already-decoded preview instead of paying a
full download-and-decode gap. The pick is advisory: the worker holds at most one decoded preview,
keyed by its URL, and any other `Play`, a `Stop`, a queued `Play` or `Stop` that arrives while the
preload downloads, and a failed download drop it unheard, so the actual selection downloads
normally exactly as it did before preloading existed. A `Play` naming the held URL installs the
held preview without a download: appended to the live player once its previous preview has played
to its end (the queue is empty, so the append starts immediately, the player keeps its gain,
balance, and equalizer, and it is left playing), or through the same fresh-player swap a normal
play uses while the previous preview is still sounding, so a mid-track Next still replaces the
audio right away. A fresh-player swap whose device open fails stops and drops the previous
player and reports the committed selection as ended, like a failed download, so the UI advances
instead of stalling on a track with no player. The player's format and length cells follow the latest append, so the LCD's
status row and the seek bar's scale describe the preview now sounding, not the one that just
ended. A preload URL is validated exactly like a play's preview URL before it can reach the
backend's network fetch; a rejected URL or a closed backend is logged by the UI without touching
the committed play, and a failed preload download is logged on the worker and dropped, never
surfaced as a play error. Preloading touches no shared state. The download runs on a named helper
thread (`start_preload`), so it never holds the command loop: a `Stop`, `Pause`, `Resume`, volume,
balance, seek, equalizer, or output-device command issued while it is in flight reaches the player
at once instead of waiting out `PREVIEW_TIMEOUT` (30 s) on a stalled CDN. Player queries
(`Position`, `Duration`, `PlaybackFormat`, `Spectrum`, `Finished`) are held until the download
settles, so they describe the preview a following `Play` installs, as they always waited behind a
synchronous download. A download superseded while in flight keeps running on its abandoned thread
only until its own fetch returns; its result channel was dropped with the pending handle, so its
reply can never install a preview. A download whose helper thread ends without sending a result
is dropped the same way: the worker clears the pending handle, leaves the sounding preview and
any held preload untouched, and answers later player queries instead of waiting on a channel that
can never produce one. That ended helper is also reported with its URL and cause, like a fetch
error, so a panicking preload thread is not silently lost.

**Enforced by.** `audio::player::worker::Command::Preload` and the hold/supersede rules in
`serve_commands`, with `PendingPreload` and `observes_player` in
`src/audio/player/worker/command.rs`, plus `start_preload`, `settle_finished_preload`,
`install_preloaded`, and `preload_failure_report` in
`src/audio/player/worker/download.rs` (the player factory is device-named and fallible, so a refused
device stops the previous player and leaves none rather than an unheard swap); `audio::AudioOutput::preload` in `src/audio.rs` defaults to a
no-op, `RodioOutput::preload` sends the command, and `RodioPlayer`'s format and length cells in
`src/audio/player/rodio_player.rs` are overwritten by every `append`, so a gapless advance's
second append reports the new preview. `SilentOutput::preload` logs and succeeds.
`AppleMusicService::preload_preview` in `src/apple_music/playback/output.rs` validates the URL
with the play guard and forwards to the backend without touching shared state.
`handlers::playback::track_played` in `src/ui/handlers/playback.rs` picks the successor with
`handlers::playback::stepping::forward_track_id` after a committed play and logs a rejected
preload request; the `RecordingAudio` fake records `AudioCall::Preload` so the service and UI
tests can pin the forwarding.

**Pinned by.**
- `a_matching_preload_advances_gaplessly_without_a_stop_or_download` (in `src/audio/tests/preload.rs`)
- `a_drained_query_waits_for_a_preload_deferred_behind_the_download` (in `src/audio/tests/preload.rs`)
- `a_matching_preload_still_swaps_players_while_the_previous_plays` (in `src/audio/tests/preload.rs`)
- `a_failed_preload_install_reports_the_selection_as_ended` (in `src/audio/tests/preload.rs`)
- `a_preload_superseded_by_a_newer_queued_play_is_dropped` (in `src/audio/tests/preload.rs`)
- `a_preload_a_mismatched_play_supersedes_is_dropped` (in `src/audio/tests/preload.rs`)
- `a_stop_drops_a_held_preload` (in `src/audio/tests/preload.rs`)
- `a_stop_a_pause_and_a_volume_change_are_served_during_a_preload_download` (in `src/audio/tests/preload.rs`)
- `a_failed_preload_is_dropped_and_the_next_play_downloads_normally` (in `src/audio/tests/preload.rs`)
- `a_preload_whose_download_thread_ends_without_a_result_keeps_serving_player_queries` (in `src/audio/tests/worker.rs`)
- `a_preload_failure_and_a_helper_that_ends_without_a_result_are_reported` (in `src/audio/player/worker/download.rs`)
- `a_second_append_updates_the_reported_format_and_duration` (in `src/audio/tests/worker.rs`)
- `preload_failure_report_names_the_url_and_the_cause` (in `src/audio/tests/sources.rs`)
- `preload_preview_forwards_the_url_to_the_audio_backend` (in `src/apple_music/tests/audio_forwarding.rs`)
- `preload_preview_rejects_a_url_the_play_guard_rejects` (in `src/apple_music/tests/audio_forwarding.rs`)
- `a_committed_play_preloads_the_successors_preview_url` (in `src/ui/tests/preview_end_tests.rs`)
- `a_failed_play_preloads_nothing` (in `src/ui/tests/preview_end_tests.rs`)
- `a_superseded_play_preloads_nothing` (in `src/ui/tests/preview_end_tests.rs`)
- `the_last_song_preloads_its_own_url_because_next_replays_it` (in `src/ui/tests/preview_end_tests.rs`)
- `a_successor_without_a_preview_url_preloads_nothing` (in `src/ui/tests/preview_end_tests.rs`)
- `a_refused_preload_leaves_the_committed_play_untouched` (in `src/ui/tests/preview_end_tests.rs`)
- `the_preload_failure_report_names_the_url_and_the_cause` (in `src/ui/tests/preview_end_tests.rs`)

## Play download

**Guarantee.** A `Play` preview download and a device switch's restart download run on a named
helper thread, not the worker's command loop, so a stalled CDN cannot hold the transport: while a
committed selection is downloading, `Stop`, `Pause`, `Resume`, volume, balance, a seek, the
equalizer, and an output-device command still take effect at once instead of waiting out
`PREVIEW_TIMEOUT` (30 s). `Stop` cancels the pending download and silences the sounding player
immediately. `Pause` reaches the player still sounding and is remembered, so the preview does not
start playing behind it when the download lands. A newer `Play` or a `Stop` supersedes the pending
selection: its handle is dropped with the receiver, so a late reply can never install audio under
the newer selection's name. An abandoned download is not a failure: superseding a
still-downloading selection ends any failed run it was part of, so the superseding selection's own
failure starts the count at one. A `Play` that arrives while a player query is already waiting for the
pending selection is held behind that query whether the worker read it before the download settled
or only drained it from the channel while settling, so the download finishes and the query is
answered before the newer selection starts. A `Stop` still supersedes a query-waiting selection:
its preview is dropped, and the deferred queries answer the stopped state. Player queries are
deferred until the download settles, and that queue is capped at 64 queries: past the cap the
oldest waiting query is dropped (in the UI its caller has already timed out, since each query wait
is 100ms and the position tick is one second), so the UI's tick-by-tick polling cannot grow the
queue without bound while a download never settles; a failed
download then stops and drops the previous player, logs the URL and cause, and counts in
`failed_fetches`, so the finished query reports the committed selection as ended as it does for any
failed play. A failed settle answers the deferred player queries before any command drained while
the download ran — the same ordering the successful install applies — so drained work cannot jump
the wait and answer a query from a `failed_fetches` that does not yet include the failure. A successful install applies the remembered gain, balance, and equalizer and is paused
when the user paused the download. A device switch that arrives while a `Play` downloads installs
the new sink but does not restart the old URL, since the pending selection will install on that
sink. If the command sender closes while a committed
selection still downloads, the worker keeps polling that download and installs (or fails) it —
answering any deferred player query — before its loop stops.

**Enforced by.** `start_download`, `start_play`, and `settle_finished_play` in
`src/audio/player/worker/download.rs`, and the
`pending_play`, `paused`, `deferred`, and `queued` state in `serve_commands_with`;
`defer_player_query` caps the deferred player queries at `MAX_DEFERRED_PLAYER_QUERIES` (64) and
drops the oldest waiting query past the cap; a
completed download is read only from its own handle, and `deferred.retain(observes_player)` on
`Stop` keeps the waiting queries while dropping deferred plays; `settle_finished_play` checks the
deferred queries before treating a newly drained `Play` as superseding the finished selection, and
treats a drained `Stop` as superseding it regardless; the failure paths run the same
queries-before-drained ordering through `order_waited_queries_ahead_of_drained`.

**Pinned by.**
- `deferred_player_queries_are_capped_while_a_download_never_settles` (in `src/audio/tests/download_in_flight.rs`)
- `a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query` (in `src/audio/tests/download_in_flight.rs`)
- `a_stop_is_served_during_a_play_download` (in `src/audio/tests/download_in_flight.rs`)
- `a_device_switch_during_a_play_download_keeps_the_pending_selection` (in `src/audio/tests/download_in_flight.rs`)
- `a_play_behind_a_deferred_query_waits_for_the_pending_download` (in `src/audio/tests/download_in_flight.rs`)
- `a_play_drained_when_the_download_settles_still_waits_for_the_deferred_query` (in `src/audio/tests/download_in_flight.rs`)
- `a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped` (in `src/audio/tests/download_in_flight.rs`)
- `controls_sent_during_a_play_download_reach_the_sounding_player` (in `src/audio/tests/worker.rs`)
- `a_preview_superseded_during_its_download_is_not_installed` (in `src/audio/tests/worker.rs`)
- `a_preview_superseded_by_stop_during_its_download_is_not_installed` (in `src/audio/tests/worker.rs`)
- `a_superseded_queued_play_is_never_downloaded` (in `src/audio/tests/worker.rs`)
- `a_play_superseded_by_a_queued_stop_is_never_downloaded` (in `src/audio/tests/worker.rs`)
- `a_failed_preview_stops_the_previous_player` (in `src/audio/tests/worker.rs`)
- `a_play_whose_download_thread_ends_without_a_result_reports_the_selection_as_ended` (in `src/audio/tests/worker.rs`)
- `a_failed_preview_leaves_no_position_to_report` (in `src/audio/tests/worker.rs`)
- `finished_query_reports_true_after_a_failed_download_until_stop` (in `src/audio/tests/failed_fetch.rs`)
- `a_successful_play_resets_the_failed_fetch_count` (in `src/audio/tests/failed_fetch.rs`)
- `an_abandoned_download_ends_the_failed_fetch_run` (in `src/audio/tests/failed_fetch.rs`)
- `a_failed_settle_answers_deferred_queries_before_drained_plays` (in `src/audio/tests/failed_fetch.rs`)
- `a_failed_settle_serves_a_drained_stop_before_deferred_queries` (in `src/audio/tests/failed_fetch.rs`)
- `set_device_reopens_the_named_device_and_restarts_the_current_preview` (in `src/audio/tests/device_switch.rs`)
- `a_device_switch_whose_preview_redownload_fails_reports_the_selection_as_ended` (in `src/audio/tests/device_switch.rs`)

**History.** Added 2026-12-12 with the fix that moved the `Play` and device-switch restart
downloads off the worker's command loop, after the preload download had already moved to a helper
thread.

## Preview host guard

**Guarantee.** A preview URL handed to the audio backend may reach only an address
`ip_is_internal` does not classify as internal. The URL must be absolute `https` and carry no
control character, its host must not be the local host name or a legacy numeric address form
(`2130706433`, `0x7f000001`, `0177.0.0.1`, `127.1`), and every address a hostname resolves to —
or an address literal the URL spells — must pass `ip_is_internal`. An IPv6 literal carrying a zone
identifier (`%lo`, or RFC 6874's `%25lo`) is refused as well, because `IpAddr::parse` cannot read
the suffix and the literal would otherwise pass as an ordinary name. For IPv4 it refuses private,
loopback, link-local, unspecified, broadcast, documentation, multicast, `0.0.0.0/8`, shared
(CGNAT), benchmarking (`198.18.0.0/15`), reserved (`240.0.0.0/4`), IETF protocol-assignment
(`192.0.0.0/24`, the whole block, including the globally reachable `.9` and `.10` anycast
addresses), and 6to4 relay (`192.88.99.0/24`) ranges. For IPv6 it refuses loopback, unspecified,
multicast, unique-local, link-local, and the IPv4 address embedded in an IPv6 transition form
(6to4, NAT64 `/96` and `/48`, Teredo, IPv4-translated `::ffff:0:0:0/96`, and the ISATAP interface
identifier `0:5efe` or `200:5efe` on an address outside those fixed prefixes); for Teredo it checks both the plain server
IPv4 in bytes 4..8 and the complemented client IPv4 in bytes 12..16. It refuses deprecated site-local
(`fec0::/10`) addresses too, because they are still routed inside a site. It does not refuse IPv6 documentation
(`2001:db8::/32`) or benchmarking (`2001:2::/48`) addresses. Redirects are not followed, and a
proxy cannot take over resolution.

**Enforced by.** `preview_url_problem` in `src/apple_music/validation.rs`, with `is_numeric_host_form` and
`ip_is_internal` in `src/apple_music/address.rs`, applied at the
seam by `ensure_preview_url_is_valid`; `PublicAddressResolver` in `src/apple_music/address.rs`
(re-exported by `src/apple_music.rs`) applies
`ip_is_internal` to every resolved address before connecting, and `preview_agent` follows no
redirects and disables the proxy.

**Pinned by.**
- `ip_is_internal_refuses_every_internal_range_and_allows_public_addresses` (in `src/apple_music/tests/validation.rs`)
- `preview_url_problem_unwraps_a_disguised_internal_host` (in `src/apple_music/tests/validation.rs`)
- `preview_url_problem_rejects_a_url_without_a_usable_https_host` (in `src/apple_music/tests/validation.rs`)
- `preview_url_problem_rejects_a_scoped_ipv6_literal` (in `src/apple_music/tests/validation.rs`)
- `is_numeric_host_form_recognizes_legacy_spellings_and_leaves_names_alone` (in `src/apple_music/tests/validation.rs`)
- `the_preview_agent_refuses_a_hostname_that_resolves_to_loopback` (in `src/audio/tests/preview_download.rs`)
- `the_preview_resolver_allows_a_public_address_literal` (in `src/audio/tests/preview_download.rs`)
- `the_preview_resolver_checks_ipv6_transition_literals` (in `src/audio/tests/preview_download.rs`)

**History.** Reconstructed from "Preview URL guard accepts IPv4 multicast and reserved ranges" in
`BUGS-FIXED.md` (2026-10-23); the v6 branch already refused multicast while the v4 branch did not.

## Preview spectrum

**Guarantee.** The backend reports ten normalized amplitude bands in
`crate::equalizer::BAND_HZ` order plus `ANALYZER_BINS` fine analyzer bin amplitudes and an
oscilloscope waveform (`Spectrum::wave`: one decimated sample per analyzer bin, each in
`-1.0..=1.0` around silence's zero)
only while a preview is loaded, computed from the samples the
worker actually pulls through `audio::meter::MeterSource`; those samples reach the equalizer,
balance, and output unchanged. `MeterSource` gathers the samples into fixed batches and hands each
batch to the ring under one lock, flushing a partial batch when the source ends or before a seek,
so the window holds the audio of every pull except the pre-seek samples a successful seek discards
with the rest of the window. A band at or above Nyquist reads zero, as do silence, an empty
window, and an unreported (zero) sample rate, and so does an analyzer bin centered at or above
Nyquist; a push with a zero channel count is dropped before it can form a frame, leaving the
window untouched. A seek clears the recorded window without resetting the partial downmix frame,
so the sample rodio leaves on the same channel stays in phase; a seek the backend rejects leaves the
recorded window untouched, so a failed seek does not blank the audio still playing. A player that
has not appended a preview
reports nothing, so Stop and a new selection cannot report the previous preview's spectrum. The
silent fallback and a closed worker report `None`. The UI half stores that reply in
`WinampPlayer::spectrum` and draws one one-pixel-wide slot per analyzer bin
(`ANALYZER_BINS`, at one-pixel pitch) from it: in the spectrum mode each bar's color follows its
height above the rail in absolute 2 px ramp steps from dark green through yellow to orange, in the
scope mode a one-pixel green marker per column follows the sample's row around the midline, and off
draws nothing while keeping the row's height. The indicator strip's `V` hides and shows the
drawing without clearing the stored spectrum or stopping the poll, and the row's click cycles
spectrum → scope → off. The bar heights clamp to the fixed visualizer row, Pause freezes them, Stop
and a new selection clear them, stale or pre-transition replies are dropped, and the poll runs only
while playing.

**Enforced by.** `audio::meter::spectrum_bands` (the pure ten-band Goertzel analysis),
`audio::meter::spectrum_analyzer_bars` (the pure log-spaced fine analysis behind each drawn column),
`audio::meter::spectrum_waveform` (the pure per-column waveform decimation), and
`audio::meter::SpectrumMeter` (`push_batch` downmixes and fills the fixed ring under one lock,
`take` copies it and analyzes outside the lock, `clear` empties the ring while keeping the partial
downmix frame) in `src/audio/meter.rs`; `MeterSource` batches the samples while returning each
unchanged, flushes the pending batch when the source ends and before `try_seek`, and clears the
ring on a successful seek without resetting that frame. `AudioOutput::spectrum`
in `src/audio.rs` defaults to `None`, and `RodioPlayer::spectrum` in
`src/audio/player/rodio_player.rs` answers `Some` only once the player holds a preview (a
streaming append loads the player without a format, see Preview streaming), through the worker's
`Command::Spectrum`
handled beside `Command::PlaybackFormat`; `RodioOutput::spectrum` bounds the query like the other
backend queries. On the UI side, `views::now_playing::visualizer::visualizer_bar_heights` and
`views::now_playing::visualizer::visualizer_bar_segments` scale the bands and split each bar into
ramp steps, `views::now_playing::visualizer::scope_marker_top` maps a waveform sample to its
one-pixel row, and `views::now_playing::visualizer::now_playing_visualizer_row` draws the bars or
markers at fixed width for the `VisualizerMode` it is given, while `views::visible_spectrum` applies
`WinampPlayer::visualizer_visible`, `Message::ToggleVisualizer` and
`handlers::playback::toggle_visualizer` flip that flag, `Message::CycleVisualizerMode` and
`handlers::playback::cycle_visualizer` walk the mode,
`WinampPlayer::needs_spectrum_poll` gates the poll, `ui::subscriptions::spectrum_ticks` feeds it, and
`handlers::playback::preview::spectrum_tick`/`spectrum` issue and guard the query while
`reset_position_readout` clears the stored value.

**Pinned by.**
- `spectrum_bands_peak_at_the_matching_band_for_a_sine` (in `src/audio/tests/spectrum.rs`)
- `spectrum_bands_zero_a_band_at_or_above_nyquist` (in `src/audio/tests/spectrum.rs`)
- `spectrum_bands_read_zero_without_samples_or_a_sample_rate` (in `src/audio/tests/spectrum.rs`)
- `meter_push_ignores_a_zero_channel_count` (in `src/audio/tests/spectrum.rs`)
- `spectrum_analyzer_bars_light_the_bin_matching_the_sine` (in `src/audio/tests/spectrum.rs`)
- `spectrum_analyzer_bars_read_zero_without_a_representable_tone` (in `src/audio/tests/spectrum.rs`)
- `spectrum_waveform_decimates_one_sample_per_column` (in `src/audio/tests/spectrum.rs`)
- `spectrum_bands_read_every_tone_in_a_mixed_window` (in `src/audio/tests/spectrum.rs`)
- `meter_source_passes_samples_through_and_records_their_spectrum` (in `src/audio/tests/spectrum.rs`)
- `meter_source_failed_seek_keeps_the_recorded_window` (in `src/audio/tests/spectrum.rs`)
- `meter_source_flushes_each_full_batch` (in `src/audio/tests/spectrum.rs`)
- `meter_source_batches_carry_a_split_frame_across_the_boundary` (in `src/audio/tests/spectrum.rs`)
- `meter_source_seek_keeps_the_downmix_phase` (in `src/audio/tests/spectrum.rs`)
- `meter_window_keeps_the_newest_samples_in_play_order` (in `src/audio/tests/spectrum.rs`)
- `meter_clear_resets_the_ring_write_cursor` (in `src/audio/tests/spectrum.rs`)
- `spectrum_query_returns_the_loaded_players_spectrum` (in `src/audio/tests/preview_queries.rs`)
- `spectrum_query_reports_none_when_nothing_is_loaded` (in `src/audio/tests/preview_queries.rs`)
- `loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing` (in `src/audio/tests/worker.rs`)
- `append_records_the_appended_source_through_the_players_meter` (in `src/audio/tests/worker.rs`)
- `stop_removes_the_player_so_a_spectrum_query_reports_none` (in `src/audio/tests/preview_queries.rs`)
- `silent_output_reports_no_spectrum` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_asks_the_worker_for_its_spectrum` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_reports_a_closed_worker_for_every_command` (in `src/audio/tests/rodio_output.rs`)
- `playback_spectrum_forwards_the_audio_output_spectrum` (in `src/apple_music/tests/audio_forwarding.rs`)
- `visualizer_bar_heights_scale_and_clamp_the_reported_bands` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_bar_heights_maps_a_nan_band_to_empty` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_bar_segments_ramp_from_dark_green_to_orange` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_content_keeps_the_visualizer_height_with_and_without_a_spectrum` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_keeps_its_height_without_a_spectrum` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_draws_one_pixel_wide_column_per_bin` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_paints_its_ramp_from_green_to_orange` (in `src/ui/views/tests/visualizer.rs`)
- `scope_marker_top_maps_samples_around_the_midline` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_scope_draws_the_waveform_columns` (in `src/ui/views/tests/visualizer.rs`)
- `now_playing_visualizer_row_off_draws_nothing` (in `src/ui/views/tests/visualizer.rs`)
- `visualizer_row_press_publishes_the_mode_cycle` (in `src/ui/views/tests/visualizer.rs`)
- `visible_spectrum_hides_the_stored_bars_while_the_visualizer_is_off` (in `src/ui/views/tests/now_playing.rs`)
- `lcd_indicator_strip_publishes_options_on_o_always_on_top_on_a_visualizer_on_v_and_file_info_on_i` (in `src/ui/views/tests/lcd_display.rs`)
- `toggle_visualizer_hides_and_shows_the_bars_without_clearing_the_spectrum` (in `src/ui/tests/panels_tests.rs`)
- `cycle_visualizer_mode_walks_spectrum_scope_hidden` (in `src/ui/tests/panels_tests.rs`)
- `hidden_visualizer_draws_no_bars_in_the_root_view` (in `src/ui/tests/panels_tests.rs`)
- `spectrum_tick_stream_emits_spectrum_ticks` (in `src/ui/tests/subscriptions_tests.rs`)
- `a_refused_spectrum_thread_ends_the_tick_stream_instead_of_panicking` (in `src/ui/tests/timer_thread_tests.rs`)
- `a_refused_spectrum_thread_reports_the_cause_and_the_loss` (in `src/ui/tests/timer_thread_tests.rs`)
- `the_spectrum_thread_is_named_nostalgia_spectrum_poll` (in `src/ui/tests/timer_thread_tests.rs`)
- `spectrum_reply_stores_the_bars_and_lets_a_quieter_band_fall` (in `src/ui/tests/spectrum_tests.rs`)
- `spectrum_reply_with_a_stale_epoch_or_a_pending_transition_is_dropped` (in `src/ui/tests/spectrum_tests.rs`)
- `stop_clears_the_spectrum_while_pause_keeps_it` (in `src/ui/tests/spectrum_tests.rs`)
- `spectrum_tick_queries_spectrum_and_carries_the_epoch` (in `src/ui/tests/subscriptions_tests.rs`)
- `the_spectrum_timer_runs_only_while_playback_runs` (in `src/ui/tests/subscriptions_tests.rs`)

## Preview end

**Guarantee.** The backend reports whether the loaded preview has played to its end. A paused but
unended preview, a stopped player, the silent fallback, a closed worker, and an unanswered query
all report not finished, so the UI does not advance off a state that is not a completed preview.
The one exception is a `Play` whose download fails (including a device switch's re-download of the
loaded preview): the worker has no player for a selection the UI already committed as playing, so
it reports that missing player as finished for up to five failed downloads in a row. That lets the
end-of-preview poll step past an unreachable preview instead of showing it as playing forever; the
sixth consecutive failure reports not finished, so Repeat cannot re-download a failing list on
every poll. A successful download (including a successful device-switch restart) or a `Stop`
resets the count, and
past the bound the UI stays on the last failing song until the user presses Stop or a later download
succeeds. Reading the state changes no output and issues no audio command. A `Play` the worker takes
from its queue while a newer selection — a `Play` or a `Stop` — sits queued behind it, with no query
waiting for an answer about the current selection in between, is dropped before its download
starts: such a preview could only be discarded unheard, so fetching it would spend up to
`PREVIEW_TIMEOUT` on audio nobody hears and delay the newer selection behind it. The UI polls the finished
state on the existing one-second position poll: a finished
preview while playing advances to the song Next would select from the showing list — sequential
when Shuffle and Repeat are off, the first song when Repeat is on and the last is current, and a
non-current song when Shuffle is on. With Shuffle off, Repeat wraps a one-song list back to
itself, so it repeats that song rather than stopping; Shuffle with no other song still takes the
Stop path. A finished preview on the last song with Repeat off takes
the Stop path, so playback becomes stopped, the song stays queued for Play, and the elapsed
readout, status row's reported format, visualizer, and seek bar clear together. A direct URL play
commits the synthetic id `url:<url>` but is not a row in the showing list, so its natural end takes
the Stop path rather than stepping to that list's first song; the URL stays named for Play. Pause,
Stop, a stale epoch, a pending transition, and a not-finished reply never advance. Ctrl+V arms a one-shot
"Stop after current" flag (`WinampPlayer::stop_after_current`, not persisted): a finished reply that
passes those checks then takes the Stop path instead of advancing and disarms the flag, while a
dropped reply leaves it armed. With Manual playlist advance on (the shared
`AppState::manual_advance` flag, persisted like Repeat and Shuffle), a finished reply that passes
those checks takes the Stop path before any advance or Shuffle-round rule — whatever Repeat or
Shuffle say — leaving the ended song queued for Play; the flag itself is never changed by a natural
end.

**Enforced by.** `audio::AudioOutput::is_finished` in `src/audio.rs` defaults to false, and
`audio::player::rodio_player::RodioPlayer::is_finished` in `src/audio/player/rodio_player.rs`
answers true only once the player holds a preview (a streaming append loads the player without a
format, see Preview streaming) and `rodio::Player::empty` reports the
queued source has drained; `RodioOutput::is_finished` bounds the worker's `Command::Finished` reply
like the other backend queries, mapping a missing reply to false.
`audio::player::worker::serve_commands` counts consecutive preview downloads that failed — a failed
`Play`, a failed preload install, or a failed device-switch restart — in `failed_fetches` and
answers `Command::Finished` with `Some(true)` while no player is loaded for up
to `MAX_CONSECUTIVE_FETCH_FAILURES` of them, answering `None` past that bound and after a successful
download or a `Stop`.
`AppleMusicService::preview_finished` in `src/apple_music/playback/output.rs` forwards the backend's
answer without touching shared state. `handlers::playback::preview::position_tick` schedules the
finished query, `Message::PlaybackFinished` carries its reply, and
`handlers::playback::preview::playback_finished` advances the transport;
`handlers::playback::stepping::forward_track_id` (shared with
`handlers::playback::stepping::step_track`) applies the
same list/Shuffle/Repeat rules as Next, and the no-next-song case reuses `handlers::playback::stop`.

**Pinned by.**
- `finished_query_returns_the_loaded_players_finished_state` (in `src/audio/tests/preview_queries.rs`)
- `finished_query_reports_none_when_nothing_is_loaded` (in `src/audio/tests/preview_queries.rs`)
- `finished_query_reports_true_after_a_failed_download_until_stop` (in `src/audio/tests/failed_fetch.rs`)
- `finished_query_stops_reporting_failures_after_a_bounded_run` (in `src/audio/tests/failed_fetch.rs`)
- `a_successful_play_resets_the_failed_fetch_count` (in `src/audio/tests/failed_fetch.rs`)
- `a_device_switch_whose_preview_redownload_fails_reports_the_selection_as_ended` (in `src/audio/tests/device_switch.rs`)
- `a_superseded_queued_play_is_never_downloaded` (in `src/audio/tests/worker.rs`)
- `a_play_superseded_by_a_queued_stop_is_never_downloaded` (in `src/audio/tests/worker.rs`)
- `a_preview_superseded_during_its_download_is_not_installed` (in `src/audio/tests/worker.rs`)
- `a_preview_superseded_by_stop_during_its_download_is_not_installed` (in `src/audio/tests/worker.rs`)
- `rodio_player_reports_finished_only_after_its_appended_preview_drains` (in `src/audio/tests/worker.rs`)
- `a_paused_preview_reports_unfinished` (in `src/audio/tests/worker.rs`)
- `silent_output_reports_an_unfinished_preview` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_asks_the_worker_for_its_finished_state` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_reports_none_when_the_finished_reply_times_out` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_reports_a_closed_worker_for_every_command` (in `src/audio/tests/rodio_output.rs`)
- `stop_removes_the_player_so_a_finished_query_reports_none` (in `src/audio/tests/preview_queries.rs`)
- `preview_finished_forwards_the_audio_output_state` (in `src/apple_music/tests/audio_forwarding.rs`)
- `position_tick_queries_preview_finished` (in `src/ui/tests/position_tick_tests.rs`)
- `preview_end_advances_to_the_next_song` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_in_all_songs_steps_the_flat_list` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_wraps_to_the_first_song_with_repeat_on` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_repeats_a_single_song_with_repeat_on` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_at_the_last_song_stops_when_repeat_is_off` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_with_shuffle_on_picks_the_other_song` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_with_shuffle_on_a_single_song_stops` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_while_paused_or_stopped_does_not_advance` (in `src/ui/tests/preview_end_tests.rs`)
- `a_finished_url_stops_instead_of_playing_the_showing_lists_first_song` (in `src/ui/tests/play_url_tests.rs`)
- `preview_end_with_a_stale_epoch_or_pending_transition_is_dropped` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_with_stop_after_current_stops_and_clears_it` (in `src/ui/tests/stepping_tests.rs`)
- `preview_end_after_stop_after_current_fired_advances_again` (in `src/ui/tests/stepping_tests.rs`)
- `stop_after_current_survives_a_dropped_finished_reply` (in `src/ui/tests/stepping_tests.rs`)
- `toggle_stop_after_current_flips_only_the_flag` (in `src/ui/tests/stepping_tests.rs`)
- `message_for_maps_ctrl_v_to_stop_after_current` (in `src/ui/shortcuts/tests.rs`)
- `preview_end_with_manual_advance_stops_and_keeps_the_song` (in `src/ui/tests/stepping_tests.rs`)
- `preview_end_with_manual_advance_overrides_repeat` (in `src/ui/tests/stepping_tests.rs`)
- `preview_end_with_manual_advance_overrides_shuffle` (in `src/ui/tests/stepping_tests.rs`)
- `preview_end_after_disabling_manual_advance_advances_again` (in `src/ui/tests/stepping_tests.rs`)
- `stepping_toggle_manual_advance_flips_only_the_flag` (in `src/ui/tests/stepping_tests.rs`)

## Play history

**Guarantee.** Shuffle's Previous retraces the tracks whose playback actually committed, and only
those. The play completion carries the play's own outcome: `Message::TrackPlayed`'s `committed`
flag is true only when the play future returned `Ok`, so a Pause or Stop processed after the play
committed but before the completion reaches `update` cannot make a committed play look failed. The
shared `is_playing` and `paused` flags are mutable transport state and are not consulted for this
decision. A committed completion of the latest generation records the current track; a failed or
timed-out one records nothing and keeps a pending history jump available for retry; a completion a
newer selection superseded records and prunes nothing. Any current-generation completion prunes
the known-track index to the current track, or clears it when no track is current.

**Enforced by.** `ui::loading::play_into` maps the play result to `committed` in
`src/ui/loading.rs`; `Message::TrackPlayed` carries it in `src/ui/message.rs`;
`handlers::playback::track_played` in `src/ui/handlers/playback.rs` records only a committed play
of the current generation and otherwise calls `PlayHistory::retry_pending`; `transport::PlayHistory`
in `src/ui/transport/history.rs` implements the recorded-play walk.

**Pinned by.**
- `track_played_records_a_play_paused_before_its_completion` (in `src/ui/tests/shuffle_tests.rs`)
- `track_played_ignores_a_failed_completion` (in `src/ui/tests/shuffle_tests.rs`)
- `track_played_ignores_a_superseded_completion` (in `src/ui/tests/shuffle_tests.rs`)
- `a_failed_history_jump_retries_the_target` (in `src/ui/tests/shuffle_tests.rs`)
- `previous_with_shuffle_resumes_from_the_last_recorded_play_after_a_new_track` (in `src/ui/tests/shuffle_tests.rs`)
- `track_selected_starts_playback_of_the_selected_track` (in `src/ui/tests/transport_tests.rs`)
- `play_into_maps_a_hanging_play_to_a_completed_message` (in `src/ui/tests/loading_tests.rs`)
- `play_into_reports_a_failed_play_and_still_completes` (in `src/ui/tests/loading_tests.rs`)

## Shuffle rounds

**Guarantee.** A shuffled forward step (Next and the preview-end advance) picks only among the
showing list's songs not yet played this round, so every song plays once before any repeats. Once
every song has played, a new round starts from the song now playing. With no unplayed song left
(for example a one-song list) the pick falls back to `transport::shuffled_track_id`. Only
committed plays are recorded, whether or not Shuffle is on. With Shuffle on and Repeat off, a
natural preview end on the song that completed the round stops (keeping it queued for Play),
and that stop is one-shot: a later Play starts the new round. Next and Repeat on start a new
round.

**Enforced by.** `transport::ShuffleRound` in `src/ui/transport/round.rs`;
`handlers::playback::track_played` records committed plays; `stepping::forward_track_id` picks
through `ShuffleRound::pick`; `ShuffleRound::ends_round`, `ShuffleRound::clear_round_end`, and
`handlers::playback::playback_finished` stop at a round's end and consume it.

**Pinned by.**
- `pick_skips_songs_played_this_round` (in `src/ui/transport/round.rs`)
- `a_completed_round_starts_over_from_the_current_song` (in `src/ui/transport/round.rs`)
- `pick_falls_back_when_no_unplayed_song_remains` (in `src/ui/transport/round.rs`)
- `record_forgets_songs_the_list_no_longer_shows` (in `src/ui/transport/round.rs`)
- `next_with_shuffle_plays_the_unplayed_song` (in `src/ui/tests/shuffle_tests.rs`)
- `preview_end_with_shuffle_on_plays_the_unplayed_song` (in `src/ui/tests/preview_end_tests.rs`)
- `the_play_completing_a_round_ends_it` (in `src/ui/transport/round.rs`)
- `a_later_play_clears_the_round_end` (in `src/ui/transport/round.rs`)
- `pick_indexes_the_unplayed_songs_in_list_order` (in `src/ui/transport/round.rs`)
- `recording_the_same_song_twice_does_not_complete_the_round` (in `src/ui/transport/round.rs`)
- `recording_against_an_empty_list_keeps_nothing_and_picks_nothing` (in `src/ui/transport/round.rs`)
- `recording_a_song_outside_the_list_leaves_the_round_untouched` (in `src/ui/transport/round.rs`)
- `preview_end_with_shuffle_on_and_repeat_off_stops_after_the_round` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_after_a_round_end_stop_advances_again` (in `src/ui/tests/preview_end_tests.rs`)
- `preview_end_with_shuffle_and_repeat_on_starts_a_new_round` (in `src/ui/tests/preview_end_tests.rs`)
- `next_with_shuffle_after_a_completed_round_keeps_playing` (in `src/ui/tests/shuffle_tests.rs`)

## Previous restart

**Guarantee.** A Previous press on a loaded preview whose last reported position is at least three
seconds restarts that preview from zero: exactly one absolute seek to zero, any seek drag cleared,
the readout position reset to zero, and the position epoch bumped so in-flight replies are dropped.
The current track and transport mode stay unchanged. Earlier positions, a backend with no loaded
preview, or no reported position step through the showing list as before, including Repeat's edge
behavior and Shuffle's recorded-play retrace. A rejected restart seek is logged, naming the track
and the position that triggered the restart, and leaves the track queued with its position and
epoch unchanged; no step is scheduled. The decision uses the last reported
position — the one the readout shows — not a fresh backend query.

**Enforced by.** `handlers::playback::stepping::step_track` in
`src/ui/handlers/playback/stepping.rs` applies the restart branch before the stepping arithmetic,
consulting `AppleMusicService::has_loaded_preview` and `AppleMusicService::seek_output_to`;
`transport::previous_track_id` in `src/ui/transport.rs` and `transport::PlayHistory` in
`src/ui/transport/history.rs` implement the
unchanged step paths.

**Pinned by.**
- `previous_restarts_the_preview_after_three_seconds` (in `src/ui/tests/stepping_tests.rs`)
- `previous_steps_before_the_restart_threshold` (in `src/ui/tests/stepping_tests.rs`)
- `previous_with_shuffle_restarts_after_the_threshold_instead_of_retracing` (in `src/ui/tests/stepping_tests.rs`)
- `a_failed_previous_restart_leaves_the_track_queued` (in `src/ui/tests/stepping_tests.rs`)
- `a_failed_restart_report_names_the_track_and_position` (in `src/ui/tests/stepping_tests.rs`)
- `a_failed_restart_report_without_a_track_names_the_loaded_preview` (in `src/ui/tests/stepping_tests.rs`)

**History.** Added 2026-10-24 with the Previous restart plan, matching classic Winamp's rule that a
late Previous restarts the track already playing instead of stepping back.

## Play restart

**Guarantee.** Play on a loaded, playing preview sends exactly one absolute seek to zero and leaves
the current track and `Playing` mode unchanged. Paused and stopped Play keep their resume and
replay paths, and a rejected seek is reported without changing state.

**Enforced by.** `AppleMusicService::resume` in `src/apple_music/playback.rs`.

**Pinned by.**
- `resume_while_playing_restarts_the_preview_from_zero` (in `src/apple_music/tests/transport.rs`)
- `resume_while_playing_reports_a_seek_failure` (in `src/apple_music/tests/transport.rs`)
- `transport_messages_drive_the_audio_backend` (in `src/ui/tests/transport_tests.rs`)

## Play from an idle player

**Guarantee.** When the transport holds neither a loaded preview nor a remembered URL and the
shared state has no current track, Play (the transport button, X, and the remote `play` command)
and the media-key Play/Pause from stopped start the showing song list's selected row, or its first
row when nothing is selected. Only `Songs` (a saved list's songs or a search result included),
`All Songs`, and `Recently Played` qualify; the other views start no row even when the shared
`songs` buffer still holds rows, and an empty, loading, or failed song list starts nothing.
`handlers::playback::idle_play_row` makes the decision, and
`handlers::playback::replay_from_stopped` turns its `(epoch, index)` into
`handlers::playback::select_landed_track`'s `TrackSelected` plus browse reveal, so the row starts,
records, and scrolls exactly like a row press. With a current track the restored-id replay still
runs, and with a loaded or remembered preview Play still resumes or restarts it.

**Enforced by.** `handlers::playback::idle_play_row` and
`handlers::playback::replay_from_stopped` in `src/ui/handlers/playback.rs`.

**Pinned by.**
- `play_starts_the_selected_song_with_nothing_current` (in `src/ui/tests/transport_tests.rs`)
- `play_starts_the_first_song_when_no_row_is_selected` (in `src/ui/tests/transport_tests.rs`)
- `play_pause_from_stopped_starts_the_first_song` (in `src/ui/tests/transport_tests.rs`)
- `play_in_a_nonsong_view_keeps_the_transport_path` (in `src/ui/tests/transport_tests.rs`)
- `play_with_an_empty_loading_or_failed_song_list_starts_nothing` (in `src/ui/tests/transport_tests.rs`)

## Mixer drag readout

**Guarantee.** While a volume or balance `chrome_slider`, or an equalizer band or preamp slider, is
held, the Now Playing LCD draws that slider's live level (`Volume: 72%`, `Balance: Center`,
`Balance: 31% Left`, `EQ: 60HZ +3 DB`, `Preamp: -12 DB`) in place of the
scrolling title; dragging the seek slider likewise reads `Seek to: 00:12/00:30
(41%)` (target over the preview's `playback_duration`, floored percent) while `seek_preview` is
held, and a mixer drag wins if both were set; without a `playback_duration` the title stays; the
glyph and the right-end time readout stay. The release shows the
title again once any timed flash has expired. The EQ on/off button and preset picks never set the
readout. The global arrow-key handlers and wheel do not set `mixer_drag`; a volume nudge from
either shows the timed
`Volume: N%` flash instead (see `## Volume wheel`), while a slider's own arrow-key or Ctrl+wheel
change message sets the drag readout. `subscriptions::mixer_key_message` turns a navigation key press
(arrows, Home/End, Page) into `MixerReleased` and is always subscribed, because the slider sets the
readout during the event it must then see; other keys send nothing. `subscriptions::mixer_wheel_message`
does the same for a wheel roll but is subscribed only while a mixer-slider drag readout shows
(the `mixer_readout_showing` argument of `subscriptions`, fed from `mixer_drag.is_some()`), so
plain list scrolling rebuilds no screen.
Known limit: the Ctrl+wheel change that sets a readout leaves it until the next wheel roll or
navigation key. During a drag, `marquee_offset` does not advance (seek drags included) unless a
fade-out is ticking; an active volume flash still counts down and holds it, and a fade-out
advances it except while a flash holds it. Nothing is persisted.
Known limit: iced sends no release if a slider is removed mid-drag, so
the readout would then stay until the next mixer-slider release.

**Enforced by.** `handlers::mixer::{volume_change, balance_change, eq_preamp_change, eq_band_change,
mixer_released}`, `eq_slider_column`'s `on_release`, `WinampPlayer::mixer_drag` and `needs_marquee`,
`chrome_slider`'s `on_release`, and `views::mixer_readout_text` / `views::seek_readout_text` /
`now_playing_row`'s `mixer_readout` parameter.

**Pinned by.**
- `volume_readout_rounds_to_whole_percent` (in `src/ui/views/now_playing/mixer_readout.rs`)
- `balance_readout_names_the_side` (in `src/ui/views/now_playing/mixer_readout.rs`)
- `eq_readouts_show_the_band_label_and_signed_gain` (in `src/ui/views/now_playing/mixer_readout.rs`)
- `seek_readout_shows_target_length_and_floored_percent` (in `src/ui/views/now_playing/mixer_readout.rs`)
- `now_playing_row_with_a_readout_replaces_the_title` (in `src/ui/views/tests/now_playing.rs`)
- `a_key_or_wheel_event_ends_a_mixer_readout` (in `src/ui/tests/mixer_readout_input_tests.rs`)
- `only_the_slider_navigation_keys_end_a_mixer_readout` (in `src/ui/tests/mixer_readout_input_tests.rs`)
- `dragging_volume_shows_the_level_until_release` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `dragging_balance_shows_the_side` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `volume_keys_and_wheel_do_not_set_the_drag_readout` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `the_marquee_pauses_during_a_mixer_drag` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `dragging_an_eq_band_shows_its_gain_until_release` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `dragging_the_preamp_shows_its_gain` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `eq_toggle_and_preset_do_not_show_the_readout` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `an_out_of_range_eq_band_shows_no_readout` (in `src/ui/tests/mixer_drag_readout_tests.rs`)
- `dragging_the_seek_slider_shows_the_target_until_release` (in `src/ui/tests/seek_drag_tests.rs`)
- `a_seek_drag_without_a_duration_shows_no_seek_text` (in `src/ui/tests/seek_drag_tests.rs`)
- `the_marquee_pauses_during_a_seek_drag` (in `src/ui/tests/seek_drag_tests.rs`)

**History.** Added 2026-10-24 with the mixer readout plan.

## Balance center detent

**Guarantee.** A `BalanceChange` that moves toward center and lands with magnitude below
`BALANCE_CENTER_SNAP` (0.1) stores exactly `0.0`; the boundary value and any move away from
center are stored as clamped ("toward" is judged against the drag's previous requested value,
cleared on release, so a continuous inward drag stays snapped), so the slider's arrow keys can still
leave center. The boot settings restore (`Settings::apply_to`, called from `main`) goes through
`AppState::set_balance` and is never snapped.

**Enforced by.** `state::snap_balance_to_center` and `handlers::mixer::balance_change`; the restore
clause by `Settings::apply_to`.

**Pinned by.**
- `apply_to_restores_a_near_center_balance_without_snapping_it` (in `src/settings/tests.rs`)
- `snap_balance_to_center_snaps_an_inward_move_near_center` (in `src/state/tests.rs`)
- `snap_balance_to_center_never_snaps_an_outward_move` (in `src/state/tests.rs`)
- `dragging_balance_into_the_middle_snaps_to_center` (in `src/ui/tests/balance_detent_tests.rs`)
- `a_continuous_inward_balance_drag_stays_snapped` (in `src/ui/tests/balance_detent_tests.rs`)
- `a_balance_step_after_release_leaves_center` (in `src/ui/tests/balance_detent_tests.rs`)

**History.** Added 2026-10-24 with the balance center detent plan.

## Fade-out stop

**Guarantee.** Shift+V (`Message::FadeOutAndStop`) while a preview plays starts a fade of the saved
length's LCD ticks — `fade_out_secs * 4` quarter-second `MarqueeTick`s, eight ticks (about two
seconds) at the default `fade_out_secs=2` — and makes no backend call on the press. The player keeps
the total the fade started with, so a Preferences change mid-fade cannot retune the running steps.
Each of the next seven ticks (at eight) forwards a lower fraction (7/8 … 1/8) of the saved volume to
the backend; the last stops like Stop and then restores the saved volume. The shared state's volume
is never written, so the slider and the settings file keep the pre-fade level. While paused or
stopped it acts as Stop, and a second press mid-fade does not restart the countdown. The remote
`--fade-out <seconds>` stores `fade_out_secs` and then runs the same handler, so its tick total is
`seconds * 4`; a running fade keeps the total it started with, and the saved volume is restored
on the closing stop. Play, Pause,
the Play/Pause toggle, a track selection, and a direct URL play (`Message::PlayUrlSubmitted`)
mid-fade end the fade and re-send the saved volume; Stop mid-fade stops and then re-sends it. A
Shift-held click on the Stop button (`Message::StopButton`) does the same as Shift+V; without Shift
it stops at once. The options menu's `Stop with fadeout` row
(`OptionsChoice::FadeOutAndStop`, dispatched through `handlers::window::options_choice`) reuses
the same `fade_out_and_stop` handler, so it closes the menu and then fades while a preview plays
or stops while paused or stopped.

**Enforced by.** `handlers::playback::fade` (including `fade::stop_button`),
`listeners::modifiers_message`, the hooks in `handlers::playback`, and
`handlers::play_url::play_url_submitted`.

**Pinned by.**
- `fade_step_report_names_the_volume_and_the_cause` (in `src/ui/handlers/playback/fade.rs`)
- `fade_restore_report_names_the_volume_and_the_cause` (in `src/ui/handlers/playback/fade.rs`)
- `message_for_maps_shift_v_to_fade_out_and_stop` (in `src/ui/shortcuts/tests.rs`)
- `a_full_fade_steps_the_volume_down_then_stops_and_restores_it` (in `src/ui/tests/fade_tests.rs`)
- `fade_out_while_not_playing_acts_as_stop` (in `src/ui/tests/fade_tests.rs`)
- `options_stop_with_fadeout_row_fades_or_stops_and_closes` (in `src/ui/tests/fade_tests.rs`)
- `a_second_fade_press_does_not_restart_the_countdown` (in `src/ui/tests/fade_tests.rs`)
- `play_mid_fade_restores_the_volume_and_cancels_the_rest` (in `src/ui/tests/fade_tests.rs`)
- `play_url_mid_fade_restores_the_volume_and_cancels_the_rest` (in `src/ui/tests/fade_tests.rs`)
- `a_track_selection_mid_fade_restores_the_volume` (in `src/ui/tests/fade_tests.rs`)
- `stop_mid_fade_stops_and_then_restores_the_volume` (in `src/ui/tests/fade_tests.rs`)
- `a_full_fade_leaves_the_saved_settings_volume_alone` (in `src/ui/tests/fade_tests.rs`)
- `remote_fade_out_sets_the_saved_length_and_fades_over_it` (in `src/ui/tests/fade_tests.rs`)
- `remote_fade_out_while_not_playing_acts_as_stop` (in `src/ui/tests/fade_tests.rs`)
- `remote_fade_out_during_a_fade_keeps_the_running_total` (in `src/ui/tests/fade_tests.rs`)
- `shift_click_stop_starts_the_fade` (in `src/ui/tests/fade_tests.rs`)
- `plain_stop_click_stops_at_once` (in `src/ui/tests/fade_tests.rs`)
- `shift_release_restores_a_plain_stop_click` (in `src/ui/tests/fade_tests.rs`)
- `a_saved_three_second_fade_takes_twelve_ticks` (in `src/ui/tests/preferences_panel_tests.rs`)
- `a_preference_change_mid_fade_does_not_retune_the_running_steps` (in `src/ui/tests/preferences_panel_tests.rs`)

**History.** Added 2026-10-28 with the Shift+V fade-out plan.
Added 2026-12-11 with the Preferences panel: the fade length comes from the saved `fade_out_secs=` setting, and the running fade keeps the total it started with.
Added 2026-12-11 with the remote `--fade-out <seconds>` command: it stores the chosen length and runs the same fade handler, so the tick total is the saved seconds times four.
Added 2026-12-05 with the fade report helpers: the two fade stderr lines are named pure report helpers (`fade_step_report`, `fade_restore_report`) pinned by tests, like the seek and transport report helpers.

## Output device

**Guarantee.** The audio worker can route playback to a host output device named with
`audio_device=<name>` in the settings file or picked in the Preferences panel. The enumeration
comes from the host's output-device descriptions, matching `rodio::cpal`'s `DeviceTrait::description().name()`;
a named open matches one of those names exactly, and a name no device answers is an error naming
it and, when the host reported any descriptions, listing the available names so a typo or a
renamed device points at what could be picked instead. The error also counts any enumerated
devices whose descriptions the host could not read, so a saved name that matched no readable
description does not look like the device simply vanished. The worker keeps the current device name and the URL of the preview it last installed. A
`SetDevice` opens the new sink, stops and drops the old player, installs a fresh player, and — when
a preview is loaded — restarts it through the play path's helper-thread download, so gain, balance,
and equalizer carry over and the loaded preview restarts from its beginning on the new device. A
`SetDevice` issued while a `Play` is still downloading installs the new sink without restarting the
old URL, because that pending selection installs on the new device when its download lands. It
answers over a bounded reply channel: `Ok` once the new sink is installed (before the preview
restart), or the open error when the device is refused, so `RodioOutput::set_output_device`
returns the refusal rather than the queued send. The wait is bounded by
`DEVICE_OPEN_TIMEOUT`, so an unanswered command reports a timeout rather than blocking. The
timeout's kind is `AppleMusicErrorKind::Timeout`, distinct from the plain refusal kind, because a
timeout does not prove the device was refused: the command may still be waiting in the worker's
queue. The default-device open that misses its startup bound carries the same kind. The open
itself — the default device or the picked name — runs on its own named helper thread under
`DEVICE_OPEN_TIMEOUT`, so a wedged audio daemon cannot leave the single worker thread inside it
with every later Play, Stop, Pause, gain change, and query queued behind it; on the bound the
helper is abandoned (it exits when the platform call finally returns, and a sink that call opened
is dropped on the helper rather than installed late) and the open reports
`device_open_timeout_error`, which names the picked device or the host default, leaving the
current device playing as a refused open does. At most 16 abandoned device-open helpers may still
be stuck in the platform call; a later open is refused at once with the cap named instead of
starting another thread that may never end, and a slot is reusable once a stalled call returns,
and a refused spawn frees the slot it took, so repeated spawn failures cannot exhaust the cap. A
refused helper spawn or one that ends without a result is reported as an open failure rather than
falling back to the calling thread. A refused
device logs
`set_device_failure_report(name, error)` — `name` is `None` for the host default, so an empty
`SetDevice` reports a failed default open rather than quoting an empty name — and leaves the
current player sounding; picking the
current device answers `Ok` and changes nothing. A switch keeps a paused preview paused: the
restart installs through the play path and the fresh player is paused again, so audio never sounds
under the UI's paused transport. A startup device open that fails for any cause
logs `fallback_report(error)` — the opener's cause, that playback will be silent, and the
check-the-device-and-restart recovery — and substitutes `SilentOutput`. The silent startup
fallback has no worker to relay a switch, so `SilentOutput::set_output_device` refuses one with a
plain `Other` error naming
the silence and the restart (never `Timeout`, which the row would save as pending); a Preferences
pick therefore draws that refusal and leaves the saved pick unchanged instead of claiming a
switch that never happened. A `Stop` clears the remembered URL, and a failed
play clears it too; a device switch whose restart download fails leaves no player, clears the URL,
and advances the same failed-download count a failed `Play` does, so the finished query reports the
committed selection as ended instead of `None`. Opening the Preferences panel asks the backend for the device list on a task,
not inside `update`: the query is bounded by `DEVICE_QUERY_TIMEOUT` and can sit behind earlier
commands for that whole bound, so the row shows `PREFERENCES_DEVICE_LIST_PENDING_NOTE` until the
answer arrives instead of freezing the window. The worker runs the platform enumeration on its own
named helper thread and waits for it at most `DEVICE_QUERY_TIMEOUT`, so a wedged audio daemon
cannot leave the single worker thread stuck and every later Play, Stop, and query queued behind
it; on the bound the enumeration reports its timeout and the worker handles the next command while
the helper is abandoned (it exits when the platform call finally returns). At most 16 abandoned
enumeration helpers may still be stuck in the platform call; a later enumeration is refused at
once with the cap named instead of starting another thread that may never end, and a slot is
reusable once a stalled call returns, and a refused spawn frees the slot it took, so repeated spawn
failures cannot exhaust the cap. A refused helper spawn or one that ends without a result is
reported as an enumeration failure rather than falling back to the calling thread. The
`--print-devices` flag is a second caller of `output_device_names`, outside the worker: a CLI
process runs the same bounded enumeration on its own helper thread — no settings read, window,
or socket contact — printing the names one per line in enumeration order, or reporting the
enumeration's error on stderr with status 1. A failed enumeration clears the row and shows
`PREFERENCES_DEVICE_FAILURE_NOTE` with the backend's error, and a query that misses
`DEVICE_QUERY_TIMEOUT` names the bound in its error and carries `AppleMusicErrorKind::Timeout`, so
a deadline is not reported as an enumeration refusal. Each open, close, and refresh bumps
`WinampPlayer::preferences_devices_epoch`, and a reply applies only while its epoch is current and
the panel is open, so a slow list cannot replace a newer list. A list reply replaces or clears only
the list-pending or enumeration-failure note, so a device pick that started while an open's list
was in flight keeps its newer note; a refused pick keeps the old device, leaves the saved pick unchanged, and shows the backend's
error as the row's note. A `Refresh` press also asks again on a task, not inside `update`, for the
same reason opening does (a no-op while the panel is closed), superseding a list an earlier open is
still waiting for: a success replaces the row's names and clears only a list-pending or
enumeration-failure note, so a pending-switch or refused-pick note stays, and a refresh's failure
clears the row and shows the enumeration-failure note with the backend's error even when such a
note is showing; the saved pick and any in-flight switch are untouched. A timed-out pick
instead saves the pick and shows
`PREFERENCES_DEVICE_PENDING_NOTE`, so the row does not deny a device the worker switches to when
the queued command runs. The pick's forward runs as a task on iced's executor, not inside
`update`, because the backend's answer is bounded by `DEVICE_OPEN_TIMEOUT` and the command can sit
behind a preview download for that whole bound; the row shows the pending note while the answer is
in flight. Each pick bumps `WinampPlayer::preferences_device_epoch` and its reply carries that
count, so a reply from an older pick — or one a newer pick superseded — changes no saved device or
note, while the newest reply names the device the worker applied last. A saved `audio_device=` line is sent once at boot by `adopt_saved_settings`; a
refused saved name is logged while the default keeps playing and the line stays in the file. The
settings codec writes `audio_device=<name>` only when the value is set and reads it back verbatim
with `non_empty`.

**Enforced by.** `audio::player::device::{output_device_names, output_device_names_within,
output_device_names_within_with_cap, open_default_device, open_named_device,
open_device_within, open_device_within_with_cap, device_open_timeout_error,
no_matching_device_error, set_device_failure_report}`, `audio::player::worker::{
Command::OutputDevices, Command::SetDevice}` and the device/current-URL state in
`serve_commands`/`serve_commands_with`; `AudioOutput::
{output_devices, set_output_device}` and its `RodioOutput` forwarding in `src/audio/player.rs`,
plus `SilentOutput::set_output_device` in `src/audio/silent.rs`;
`AppleMusicService::{output_devices, set_output_device}` in
`src/apple_music/playback/output.rs`; `Settings::{audio_device, set_audio_device}` and the
`audio_device=` codec; `WinampPlayer::{audio_device, preferences_devices,
preferences_devices_epoch, preferences_device_note, preferences_device_epoch}`,
`handlers::preferences::{toggle_preferences, refresh_preferences_devices,
preferences_devices_settled, preferences_device_picked, preferences_device_settled}`, and
`views::view_preferences_overlay`; and
`adopt_saved_settings`.

**Pinned by.**
- `output_devices_and_set_output_device_forward_to_the_audio_backend` (in `src/apple_music/tests/audio_forwarding.rs`)
- `audio_device_round_trips_and_absent_means_the_default` (in `src/settings/tests.rs`)
- `set_device_reopens_the_named_device_and_restarts_the_current_preview` (in `src/audio/tests/device_switch.rs`)
- `a_device_switch_during_a_play_download_keeps_the_pending_selection` (in `src/audio/tests/download_in_flight.rs`)
- `a_refused_device_keeps_the_current_player_playing` (in `src/audio/tests/device_switch.rs`)
- `a_device_switch_whose_preview_redownload_fails_reports_the_selection_as_ended` (in `src/audio/tests/device_switch.rs`)
- `set_device_failure_report_names_the_device_and_the_cause` (in `src/audio/tests/worker.rs`)
- `a_preloaded_install_that_cannot_open_a_device_counts_as_a_failed_play` (in `src/audio/tests/worker.rs`)
- `a_failed_restart_after_a_device_switch_counts_as_a_failed_play` (in `src/audio/tests/worker.rs`)
- `a_device_switch_keeps_a_paused_preview_paused` (in `src/audio/tests/worker.rs`)
- `rodio_output_relays_the_workers_device_switch_answer` (in `src/audio/tests/rodio_output.rs`)
- `the_startup_fallback_report_names_the_cause_silence_and_restart` (in `src/audio/tests/rodio_output.rs`)
- `silent_output_refuses_a_device_switch_it_cannot_make` (in `src/audio/tests/rodio_output.rs`)
- `rodio_output_bounds_a_device_switch_that_is_never_answered` (in `src/audio/tests/rodio_output.rs`)
- `a_hung_device_open_does_not_wedge_the_worker` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_answered_in_time_reports_what_it_opened` (in `src/audio/tests/device_switch.rs`)
- `an_open_that_misses_its_bound_reports_a_timeout` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_refuses_another_when_the_cap_is_spent_on_stalls` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_whose_helper_cannot_start_reports_the_spawn_error` (in `src/audio/tests/device_switch.rs`)
- `a_refused_open_spawn_frees_its_slot` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_that_ends_without_a_result_reports_a_failure` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_timeout_error_names_the_device_or_the_default` (in `src/audio/tests/device_switch.rs`)
- `a_missing_device_error_names_the_requested_and_available_devices` (in `src/audio/tests/device_switch.rs`)
- `a_missing_device_error_escapes_a_control_in_an_available_name` (in `src/audio/tests/device_switch.rs`)
- `a_device_open_that_never_reports_is_bounded_by_the_timeout` (in `src/audio/tests/rodio_output.rs`)
- `an_output_device_query_timeout_names_its_bound_and_kind` (in `src/audio/tests/rodio_output.rs`)
- `the_worker_reports_the_device_list_its_enumeration_returns` (in `src/audio/tests/device_switch.rs`)
- `a_hung_device_enumeration_does_not_wedge_the_worker` (in `src/audio/tests/device_switch.rs`)
- `a_device_enumeration_refuses_another_when_the_cap_is_spent_on_stalls` (in `src/audio/tests/device_switch.rs`)
- `a_refused_enumeration_spawn_frees_its_slot` (in `src/audio/tests/device_switch.rs`)
- `a_device_enumeration_whose_helper_cannot_start_reports_the_spawn_error` (in `src/audio/tests/device_switch.rs`)
- `a_device_enumeration_that_ends_without_a_result_reports_a_failure` (in `src/audio/tests/device_switch.rs`)
- `preferences_lists_devices_and_a_pick_is_forwarded_and_saved` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `toggle_preferences_reports_a_failed_device_enumeration` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refresh_preferences_devices_replaces_the_row_without_touching_the_saved_pick` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refresh_preferences_devices_recovers_from_a_failed_enumeration` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refresh_preferences_devices_reports_a_failed_enumeration` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refresh_preferences_devices_keeps_pending_and_refused_notes` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refresh_preferences_devices_is_a_noop_while_closed` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `opening_preferences_does_not_block_the_update_thread` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `refreshing_preferences_devices_does_not_block_the_update_thread` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `a_superseded_device_enumeration_cannot_replace_a_newer_list` (in `src/ui/tests/preferences_device_list_tests.rs`)
- `a_timed_out_pick_is_saved_as_pending_instead_of_refused` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `a_device_pick_does_not_block_the_update_thread` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `a_pick_during_the_device_list_query_keeps_its_note` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `a_superseded_device_pick_reply_cannot_overwrite_a_newer_pick` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `a_refused_pick_or_saved_device_keeps_the_current_device` (in `src/ui/tests/preferences_device_pick_tests.rs`)
- `preferences_overlay_draws_device_names_and_publishes_a_pick` (in `src/ui/views/tests/preferences.rs`)

**History.** Added 2026-12-11 with the Preferences output-device pick (part 3/3).
Updated 2026-12-11: `SetDevice` answers over a bounded reply channel, so a worker-side refusal
reaches the Preferences row instead of being saved as an accepted pick.
Updated 2026-12-11: a missed `DEVICE_OPEN_TIMEOUT` carries `AppleMusicErrorKind::Timeout`, and a
timed-out pick is saved with the pending note instead of being reported as a refusal.
Updated 2026-12-11: the default-device open and the output-device enumeration also report a
missed bound with `AppleMusicErrorKind::Timeout`, and the enumeration error names
`DEVICE_QUERY_TIMEOUT`.
Updated 2026-12-12: stalled device-open helpers are capped process-wide, so a daemon that wedges
every open cannot accumulate one abandoned thread per play or pick; a refused open names the cap.
Updated 2026-12-12: stalled device-enumeration helpers are capped the same way, so a daemon that
wedges every enumeration cannot accumulate one abandoned thread per Preferences open or refresh;
a refused enumeration names the cap.
Updated 2026-12-11: the device pick forwards as a task instead of inside `update`, so a worker
busy with a preview download cannot freeze the window for the switch's bound; the row shows the
pending note while the answer is in flight, and `preferences_device_epoch` binds each reply to its
pick.
Updated 2026-12-12: a named-open error also counts enumerated devices whose descriptions the host
could not read, so a saved name absent from the available list does not look like a vanished
device.
Updated 2026-12-11: opening the panel's device enumeration also runs as a task, with
`preferences_devices_epoch` binding its reply to the open (and to no later close), so a slow
backend cannot freeze the window while Preferences opens; a pick during the query keeps its own
note, and the arriving list still fills the row.
Updated 2026-12-11: `SilentOutput::set_output_device` refuses a switch it cannot make instead of
reporting success, so the Preferences row shows the silent fallback rather than saving an
ineffective pick.
Updated 2026-12-11: a `Refresh` button re-enumerates the device row in place, clearing only an
enumeration-failure note and leaving the saved pick, a pending switch, and a refused pick's note
alone.
Updated 2026-12-11: the startup fallback's stderr line now names the cause, that playback will be
silent, and the check-the-device-and-restart recovery.
Updated 2026-12-12: a device switch whose preview restart download fails counts like a failed
`Play`, so the finished query reports the committed selection as ended instead of leaving the UI on
a track that never plays.
Updated 2026-12-12: the preview restart downloads on a helper thread, so the device switch and the
commands behind it no longer wait out a stalled download; a switch that arrives while a `Play` is
still downloading keeps that pending selection for the new sink instead of restarting the old URL.
Updated 2026-12-12: a named open that matches no device lists the host's reported device names with
the requested one, escaping each, so a misspelt or renamed pick says what is available.

## Sign out

**Guarantee.** The Preferences panel draws at most one account row. It offers a `Sign out` row
while a MusicKit session is stored
(`apple_music_service.session().is_some() && !sign_in_pending`). Pressing it with the panel open
and no sign-in pending clears the session through `AppleMusicService::sign_out` (the single clear
site, the inverse of `store_session`), latches `WinampPlayer::signed_out`, shows
`PREFERENCES_SIGNED_OUT_NOTE`, and reloads the Artists list from the sample library; it touches
no transport, volume, equalizer, or current-track state and leaves the panel open. It also
clears `saved_playlist_remotes`, so the account just signed out of leaves no remote playlist
ids behind for a later account's append, rename, or delete. The save path
writes no `music_kit_user_token=` line while that latch holds, even over a token the launch
adopted; a finished `Sign in again` `Ok` clears the latch so a fresh session is saved. The
`Sign in again`/`Sign in` press snapshots and clears the same remote ids before the browser
flow, because the flow can reach a different account. A failed reply restores the snapshot —
no fresh session was stored, so the previous session still names the account those ids came
from, and losing them would make the next save create duplicate remote playlists — while a
successful reply drops it and clears the map again, so an id a during-flow save reply recorded
under the previous session cannot reach the new account's writes. With no
session stored the row is not drawn, and a press while the panel is closed or a sign-in is
pending changes no session and no latch. The remote `sign-out` command
(`Command::SignOut` → `Message::SignOutRemote`,
`handlers::preferences::sign_out_remote`) performs the same clear with the panel closed — the
only path that signs out without opening a panel — and is guarded the same way: it applies the
shared effect only when a session is stored and no sign-in is pending, and with no stored
session or a sign-in pending changes neither the session nor the latch and schedules nothing,
while still answering the standard ok reply (actions have no server-side refusal). It never
reads or writes the panel flag, so a panel left open stays open. After the press, while the latch holds and no sign-in is
pending, the panel draws a `Sign in again` row instead of `Sign out` (the two never draw
together): pressing it marks a sign-in pending and schedules one browser flow that runs with the
developer token `sign_out` retained in memory from the cleared session (a stored session's token
wins when one exists, and no retained token leaves the existing missing-token error and runs no
flow). A successful reply stores the fresh session, clears the latch and the signed-out note,
keeps the panel open, and lets the next save write the fresh token; a failed reply keeps the
latch, the note, and the row. When neither a session nor the latch holds a row, a failed launch
sign-in can still leave a way in: `AppleMusicService::sign_in` retains the developer token it
tried through `retain_developer_token` before reporting a failed startup flow, and
`start_sign_in_with` retains it on the spawn-refusal path. `has_retained_developer_token` (gated
by `!sign_in_pending`) then draws a `Sign in` row that publishes the same `SignInAgain` message:
an `Ok` reply stores the fresh session, refetches the library, and swaps the row for `Sign out`,
while an `Err` reply keeps the `Sign in` row, and a stored session's token wins over the retained
copy on a retry. The retained token is an in-memory copy only — never written to the settings
file, never logged — so a relaunch after a sign-out or a failed launch sign-in still starts on
the sample library with no saved token. A run that never presses the row keeps saving the
adopted token. The press's own save does not wait out the settings writer's coalescing window: the
persist path flushes it before the update returns, so a crash or kill immediately after the press
cannot leave the token in the file for the next launch to adopt. A failed flush is reported and
leaves [`WinampPlayer::sign_out_saved`] false, so the next changed save tries again.

**Enforced by.** `AppleMusicService::sign_out`, `sign_in_again_with`,
`retain_developer_token`, `has_retained_developer_token`, `sign_in`'s failure arm, and the
`retained_developer_token` field in `src/apple_music.rs` and `src/apple_music/session.rs`;
`start_sign_in_with`'s refusal arm in `src/apple_music/threads.rs`;
`WinampPlayer::signed_out` and `persist_settings_if_changed` in `src/ui/player.rs` and
`src/ui/player/persist.rs`; `handlers::preferences::sign_out` and its remote twin
`sign_out_remote`, which share one effect that also clears
`saved_playlist_remotes`; the press and `Ok` arms of
`handlers::browse::sign_in::{sign_in_again, sign_in_again_finished}` and
`WinampPlayer::saved_playlist_remotes_before_sign_in`; `views::PREFERENCES_SIGN_OUT_LABEL`,
`PREFERENCES_SIGN_IN_LABEL`, `PREFERENCES_SIGN_IN_FRESH_LABEL`, `PREFERENCES_SIGNED_OUT_NOTE`,
`PreferencesState::signed_in`, `PreferencesState::signed_out`,
`PreferencesState::sign_in_available`, and `view_preferences_overlay`; and the `signed_in`,
`signed_out`, and `sign_in_available` values `screen::overlay::apply_overlays` passes.

**Pinned by.**
- `sign_out_clears_the_session_and_its_saved_token` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_out_before_a_session_and_a_later_seed_still_works` (in `src/apple_music/tests/threads_and_session.rs`)
- `preferences_sign_out_clears_the_session_and_the_saved_token` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `sign_out_flushes_its_save_so_a_kill_cannot_keep_the_token` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `an_adopted_token_survives_saves_without_a_sign_out` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `sign_out_with_the_panel_closed_or_a_sign_in_pending_is_a_noop` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `sign_in_again_after_sign_out_repeats_the_retained_developer_token` (in `src/apple_music/tests/threads_and_session.rs`)
- `sign_out_without_a_session_retains_no_developer_token` (in `src/apple_music/tests/threads_and_session.rs`)
- `signing_in_again_after_signing_out_restores_the_session_and_the_panel` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `a_failed_re_sign_in_restores_the_remote_playlist_ids_it_cleared` (in `src/ui/tests/sign_in_tests.rs`)
- `deleting_a_saved_list_during_a_failed_re_sign_in_forgets_its_remote_id` (in `src/ui/tests/sign_in_tests.rs`)
- `renaming_a_saved_list_during_a_failed_re_sign_in_moves_its_remote_id` (in `src/ui/tests/sign_in_tests.rs`)
- `a_remote_id_saved_during_a_failed_re_sign_in_survives_the_restore` (in `src/ui/tests/sign_in_tests.rs`)
- `a_successful_re_sign_in_drops_the_snapshot_and_the_flows_recorded_id` (in `src/ui/tests/sign_in_tests.rs`)
- `a_sign_in_flow_killed_before_its_reply_keeps_the_saved_remote_ids` (in `src/ui/tests/sign_in_tests.rs`)
- `a_save_reply_landing_during_the_sign_in_flow_cannot_leave_the_old_remote_id` (in `src/ui/tests/saved_list_remote_copy_tests.rs`)
- `a_failed_sign_in_again_after_signing_out_keeps_the_recovery_row` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `preferences_overlay_draws_sign_out_only_when_signed_in` (in `src/ui/views/tests/preferences.rs`)
- `preferences_overlay_draws_sign_in_again_only_after_signing_out` (in `src/ui/views/tests/preferences.rs`)
- `a_failed_startup_sign_in_retains_its_developer_token_for_a_retry` (in `src/apple_music/tests/threads_and_session.rs`)
- `a_sign_in_thread_that_cannot_start_is_reported_through_the_reporter_seam` (in `src/apple_music/tests/threads_and_session.rs`)
- `preferences_overlay_draws_sign_in_for_a_retained_launch_token` (in `src/ui/views/tests/preferences.rs`)
- `remote_sign_out_clears_the_session_and_the_saved_token` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `remote_sign_out_without_a_stored_session_changes_nothing` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `remote_sign_out_during_a_pending_sign_in_changes_nothing` (in `src/ui/tests/preferences_sign_out_tests.rs`)
- `remote_sign_out_leaves_an_open_preferences_panel_open` (in `src/ui/tests/preferences_sign_out_tests.rs`)

**History.** Added 2026-12-11 with the Preferences sign-out row. Extended 2026-12-11 with the
in-memory retained developer token and the `Sign in again` recovery row, then with the failed
launch sign-in's retention and the `Sign in` row. Extended 2026-12-17 with the remote `--sign-out`
command and the effect it shares with the row.

## Service failure reporting

**Guarantee.** A service failure, skip, or dead end — a line the Apple Music service raises when
it cannot do what was asked: a sign-in that fails at the flow or whose thread the OS refuses to
start, a startup sign-in that is skipped (unset, blank, or non-UTF-8 token, or a reused saved
sign-in), a saved sign-in the boot reseed refuses (a malformed `music_kit_user_token=` line,
reported with the reason before the browser flow starts; a blank line parses as no saved token and
takes the unset path), a Play with no preview and no remembered URL, and a Pause (or Play/Pause
toggle) with no loaded preview — is handed to the shared `Reporter` seam at the point it is
raised, instead of going through a `println!`/`eprintln!` only the operator could read.
`ReportChannel` records the destination the direct calls had (`Stdout` for the progress skips,
`Stderr` for the failures), and the production `StdReporter`
keeps both, so operator output is unchanged; a test stub records the lines, so the next
`no-observability` bug in this area is confirmable by a test instead of reconstructing nothing.
The success-path progress lines ("session stored", the playback transitions) and the CLI and
UI output are not service failures and stay direct calls.

**Enforced by.** `ReportChannel`, the `Reporter` trait, `StdReporter`, and the `reporter` field
on `AppleMusicService` in `src/apple_music.rs`; the report routes in `init_service_with`
(`src/apple_music.rs`), `sign_in` (`src/apple_music/session.rs`), `saved_seed_refusal_line`
(`src/apple_music.rs`), `start_sign_in_with` (`src/apple_music/threads.rs`), `resume_locked`,
`pause`, and `toggle_play_pause` (`src/apple_music/playback.rs`). The recording stub lives in
`src/test_support/reporter.rs`.

**Pinned by.**
- `a_sign_in_failure_is_reported_through_the_reporter_seam` (in `src/apple_music/tests/threads_and_session.rs`)
- `a_sign_in_thread_that_cannot_start_is_reported_through_the_reporter_seam` (in `src/apple_music/tests/threads_and_session.rs`)
- `a_skipped_startup_sign_in_names_its_reason_through_the_reporter_seam` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `a_reused_saved_sign_in_is_reported_through_the_reporter_seam` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs` (in `src/apple_music/tests/startup_browser_flow.rs`)
- `resume_with_nothing_to_resume_reports_through_the_reporter_seam` (in `src/apple_music/tests/transport.rs`)
- `pause_without_a_loaded_preview_reports_through_the_reporter_seam` (in `src/apple_music/tests/transport.rs`)
- `toggle_without_a_loaded_preview_reports_through_the_reporter_seam` (in `src/apple_music/tests/transport.rs`)

**History.** Added 2026-10-29 with the reporter-seam plan, after three `no-observability`
validation gaps carried failures whose only trace was an operator line. The saved-sign-in-refusal
line added 2026-12-04: that fall-through was the one startup path that changed what the launch does
(reopening the browser) while raising no line at all. The Pause dead end added 2026-12-11: it
printed `Paused playback` while stopping the transport, so the progress line claimed a state the
transport was not in.
