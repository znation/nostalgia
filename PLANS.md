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

### Preferences: preview the title format against a track as it is typed (planned 2026-12-11 by the plan role)

**Goal.** The Preferences panel's `Title format:` box lists the tokens beneath it but shows no
result until the panel closes and the window title changes. Add a live `Preview:` line under the
token hint that renders the text currently in the box, so a user can see a format before saving
it. With a track current the preview uses that track; with none it uses the sample library's
first song, so a preview still appears at launch. An empty or blank box previews the built-in
`<number><artist> - <title>` naming. This is layout-only: opening, typing, and closing write
nothing; Enter saves exactly as today.

**Approach.**

- `src/sample_library.rs`: add `pub fn first_song(&self) -> Option<&Song>`, the first song of the
  first artist's first album (`artists.first()` -> `albums_by_artist.get` -> `songs_by_album.get`
  -> `first()`), documented as the metadata source for surfaces with no track of their own.
  `src/sample_library/tests.rs` adds `first_song_is_the_first_artists_first_albums_first_song`,
  asserting the fixture's first song is `song-1` / `Opening`.
- `src/ui/player/presentation.rs`: move `window_title`'s naming choice into a private
  `fn track_name(format: Option<&str>, track: &views::KnownTrack) -> String` — `Some(format)`
  renders `format_track_text(format, track)`; `None` renders the built-in number, artist, ` - `,
  and title exactly as the current `else` arm does — and have `window_title` call it with
  `self.title_format.as_deref()`. Add
  `pub(in crate::ui) fn title_format_preview(&self) -> String`: trim
  `self.preferences_title_text`, treat the empty result as the built-in naming, and render it with
  `track_name` against `self.current_known_track()`, else
  `views::KnownTrack::from_song(song, "1. ".to_string())` for
  `crate::sample_library::sample_library().first_song()`, else `String::new()`. Its doc states it
  reads the box text rather than `self.title_format` and writes no setting.
- `src/ui/screen/overlay.rs`: pass `title_preview: player.title_format_preview(),` into the
  `PreferencesState` built for the open panel.
- `src/ui/views/preferences.rs`: add `pub title_preview: String` to `PreferencesState` and
  `pub const PREFERENCES_TITLE_PREVIEW_LABEL: &str = "Preview:";`; draw one text line
  `format!("{PREFERENCES_TITLE_PREVIEW_LABEL} {preview}")` under the token hint when
  `title_preview` is non-empty, and update the panel's doc comment.
- `src/ui/views/mod.rs`: export `PREFERENCES_TITLE_PREVIEW_LABEL` beside the other Preferences
  constants.
- `src/ui/views/tests/chrome.rs`: add a `title_preview` value to every `PreferencesState`
  literal; the shared fixture uses `"The Sample Band - Opening".to_string()`, and
  `preferences_overlay_draws_its_heading_label_and_close` also expects
  `"Preview: The Sample Band - Opening"`.
- `src/ui/tests/preferences_tests.rs`: with the panel open and a saved
  `title_format = Some("%a - %t")`, a typed `%t` previews `Opening` (not the saved format's
  `The Sample Band - Opening`), changing the box through `Message::PreferencesTitleChanged`
  changes the preview on the next read, and `player.title_format` stays as saved. With
  `make_current_track_known`'s track current, a typed `%b (%y) %g / %l` previews
  `First Record (2001) Rock / 3:30`. With no current track, the same typed format previews the
  sample library's first song. An all-spaces box previews the built-in naming, and `%x %t`
  previews `%x Opening`.
- `docs/usage.md`: in the `Title format:` paragraph, say the token hint is followed by a
  `Preview:` line showing the box text rendered against the playing track, or the sample library's
  first song when nothing is playing, that it updates as you type, and that an empty box previews
  the built-in naming; it saves nothing until Enter.

**Files touched.** `src/sample_library.rs`, `src/sample_library/tests.rs`,
`src/ui/player/presentation.rs`, `src/ui/screen/overlay.rs`, `src/ui/views/preferences.rs`,
`src/ui/views/mod.rs`, `src/ui/views/tests/chrome.rs`, `src/ui/tests/preferences_tests.rs`,
`docs/usage.md`.

**Acceptance criteria.**

- With a track current and the Preferences panel open, typing `%a - %t` draws
  `Preview: The Sample Band - Opening` in the panel before Enter is pressed; `%b (%y) %g / %l`
  draws `Preview: First Record (2001) Rock / 3:30`; `%x %t` keeps the unknown token verbatim as
  `Preview: %x Opening`. Typing any of these leaves the saved `title_format=` unchanged.
- With a saved format and a different typed box text, the panel previews the typed text, not the
  saved format, so the line always matches what Enter would save from the current box.
- With no track current, the previews use the sample library's first song (Opening by The Sample
  Band, First Record, 2001, 3:30), so the panel shows a preview at launch.
- An empty or all-spaces box draws `Preview: 1. The Sample Band - Opening` (the built-in naming
  with the sample track's playlist number), not a blank line.
- Submitting a typed format with Enter saves the trimmed text as today, closes the panel, and the
  window title then begins with the exact text the last preview showed (before ` - nostalgia`).
- The preview writes no setting, sends no message, and changes no playback or browse state; the
  panel draws it only while open and draws no line when no preview text is available.
- `docs/usage.md` describes the preview and the token hint, and `make check` passes.

### Remote control: search the library or catalog with `--search` and `--catalog-search` (planned 2026-12-11 by the plan role) — done 2026-12-11 by the feature role

**Goal.** The browse surface has two search routes — Enter in the `Search library` box and the
`Search catalog` button — but neither has a remote command, so a script cannot search, only drive
transport and panels. Add `--search <query>` and `--catalog-search <query>`, two payload commands
that submit the same query through the same handlers as those two controls: the player switches to
the Songs view, replaces the shared songs list with the matches, stores the trimmed query in the
search box, and marks the result list as a search (so Back returns to Artists). A blank or
control-character-bearing query is refused at both the client and the listener. Neither command
opens a panel, restores a shaded window, changes playback, or is saved.

**Approach.**

- `src/ipc/protocol.rs`: add `Command::Search(String)` and `Command::CatalogSearch(String)` after
  `Command::PlayUrl` at the enum's end. `line()` returns `"search <query>"` and
  `"catalog-search <query>"`; `message()` returns `Message::SearchRemote` and
  `Message::CatalogSearchRemote` carrying the query. `parse_line` gets the same whole-remainder
  treatment `play-url` already has (two `strip_prefix` branches before the one-word grammar):
  trim the remainder, refuse an empty one with `search needs a query` or
  `catalog-search needs a query`, refuse an embedded control character with
  `search takes a query with no control characters` or the `catalog-search` equivalent, and keep a
  query's internal spaces and punctuation intact. Extend the enum, `line`, `message`, and
  `parse_line` doc comments to name both payload commands beside `play-url`.
- `src/ui/message.rs`: add `SearchRemote(String)` and `CatalogSearchRemote(String)` beside
  `PlayUrlRemote`, documented as remote submits of the search box and the `Search catalog` button.
  `src/ui/mod.rs` routes them to
  `handlers::browse::search::search_remote` and `catalog_search_remote`.
- `src/ui/handlers/browse/search.rs`: add
  `pub(in crate::ui) fn search_remote(player: &mut WinampPlayer, query: String) -> Task<Message>`
  and its `catalog_search_remote` sibling. Each stores the query in `player.search_query` and
  calls the existing `search_submitted` or `catalog_search_submitted`, so the fetch, view switch,
  trimmed query, active-search flag, and failure reports come from the same code the local
  controls use. Extend the module doc comment to name the remote submits beside the box and
  button handlers.
- `src/cli.rs`: map `--search` and `--catalog-search` through one `search_action(flag, args)`
  helper shaped like `play_url_action`: take the next argument, trim it, reject an empty or
  control-character-bearing value, reject a second argument with the usual
  `CliAction::ExtraArgument`, and otherwise return `CliAction::Remote(Command::Search(value))` or
  `Command::CatalogSearch(value)` by flag. Add one `CliAction::SearchArgument { flag, value }`
  variant for both flags, a `search_argument_text(flag, value)` two-line error naming the flag
  (`--search needs a query`, or
  `--search takes one non-blank query with no control characters, not {value:?}`), and print it
  from the new arm in `src/main.rs`. Add both flags to `HELP_TEXT` after the `--play-url` line.
- Tests: `src/ipc/tests.rs` adds `Command::Search("echo")` and
  `Command::CatalogSearch("catalog hit")` to `every_command_parses_back_from_its_wire_line`, adds
  their message mappings to `each_command_maps_to_its_player_message`, adds
  `a_search_line_without_a_query_is_refused` (bare names, blank remainders, and an embedded tab,
  newline, DEL, and NUL, plus a spaced query round-tripping intact), adds `"ok search echo\n"`
  and `"ok catalog-search hit\n"` to `an_accepted_reply_is_not_a_refusal`, and adds
  `searchx`/`catalog-searchx` to `an_unknown_or_malformed_line_is_refused`. `src/cli.rs` adds both
  flags to `remote_flags_parse_to_their_commands`, adds
  `search_flags_take_one_non_blank_query` (trimmed round-trip, missing/blank/control values land in
  `SearchArgument`), adds `["--search", "moon", "extra"]` and the catalog twin to
  `an_extra_argument_after_a_remote_flag_is_extra_not_unrecognized`, adds both spellings to
  `help_text_names_every_flag_and_variable`, and pins `search_argument_text`'s flag name and
  two-line shape. `src/ui/tests/search_tests.rs` adds
  `remote_search_submits_the_query_like_the_search_box` (seed browsed songs, dispatch
  `Command::Search(...).message()`, drive the fetch, and assert the Songs view, active search,
  trimmed query, and replaced rows) and
  `remote_catalog_search_submits_the_query_like_the_catalog_button` (the same over a signed-in
  stub transport returning a catalog-only song); a signed-out remote catalog search is covered by
  the existing `catalog_search_submitted_without_a_session_reports_the_sign_in_failure` path and
  needs no duplicate test. `src/repo_hygiene.rs` adds both flags to
  `the_readme_documents_the_cli_flags`'s list.
- `docs/usage.md` `## Remote control`: add both flags to the command list and to the paragraph
  describing payload rules; say `search` submits a query exactly like typing it in the `Search
  library` box and pressing Enter, while `catalog-search` does the same through the `Search catalog`
  button, including a signed-out catalog search's sign-in report; both replace the showing list
  with the matches, leave the typed query in the box, do not open a panel or restore a shaded
  window, and are not saved. A blank or control-character query is refused in the usual usage-error
  style, and a query with spaces must be one quoted argument. `README.md`'s Usage remote-flag list
  gets both flags beside `--play-url`.
- `docs/invariants.md` `## Command line`: after the `play-url` paragraph, record that `search` and
  `catalog-search` carry the whole trimmed remainder, refuse a blank or control-character query,
  parse back from their wire lines, and map to `Message::SearchRemote` and
  `Message::CatalogSearchRemote`, whose handlers submit through the local search and catalog
  handlers; add the two new UI test names to `Pinned by`.

**Files touched.** `src/ipc/protocol.rs`, `src/ipc/tests.rs`, `src/cli.rs`, `src/main.rs`,
`src/ui/message.rs`, `src/ui/mod.rs`, `src/ui/handlers/browse/search.rs`,
`src/ui/tests/search_tests.rs`, `src/repo_hygiene.rs`, `docs/usage.md`, `docs/invariants.md`,
`README.md`.

**Acceptance criteria.**

- With a running player, `nostalgia --search "echo"` exits 0 and leaves the player on the Songs
  view showing the library matches for `echo`, with the search box holding `echo` and Back
  returning to Artists; the result is the same as typing `echo` in the box and pressing Enter.
  `--search "  echo  "` trims the padding and searches `echo`; a query with internal spaces or
  punctuation (`"far away?"`) is searched whole when quoted.
- `nostalgia --catalog-search "catalog hit"` exits 0 and replaces the songs list with the catalog
  matches exactly as the `Search catalog` button does; with no session it exits 0 while the songs
  placeholder shows the same sign-in failure report the button produces.
- `nostalgia --search` or `--catalog-search` with no value, a whitespace-only value, or a value
  containing a control character prints the two-line usage error naming the flag and exits 2
  without contacting the player; a second argument after a usable query is the usual
  extra-argument error and exits 2. The listener refuses `search`, `catalog-search`, and a query
  with an embedded control character with its own one-line reason, while `search echo` and
  `catalog-search catalog hit` round-trip and are echoed as `ok search echo` and
  `ok catalog-search catalog hit`.
- The commands change no playback, volume, balance, equalizer, panel visibility, shade state, or
  saved setting, and `docs/usage.md`, `--help`, and `README.md` name both flags; `make check`
  passes.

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
