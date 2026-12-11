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

### Title format: name the composer, disc, and rating with `%c`, `%d`, and `%r` (planned 2026-12-11 by the plan role)

**Goal.** The `title_format=` editor names the artist, title, playlist number, length, album,
release year, and genre, and `KnownTrack` already carries the track's composer, disc number, and
content rating for the File info panel, but the formatter has no tokens for those three. Add
`%c` (composer), `%d` (disc number), and `%r` (rating, `Explicit` or `Clean`) to
`presentation::format_track_text`, so the window title, the scrolling Now Playing title, and the
Preferences preview can all name them. A track with no composer, disc number, or rating renders
those tokens as the empty string — never `None` and never `0` — matching how the album, year, and
genre tokens handle missing values. No new player state, settings-file shape, or panel layout is
introduced.

**Approach.**

- `src/ui/player/presentation.rs`: in `format_track_text`, add three match arms beside `%g`:
  `Some('c') => text.push_str(&track.composer)`, `Some('d') =>` pushing `track.disc_number`'s
  decimal text only when it is `Some`, and `Some('r') =>` pushing
  `track.content_rating.map(|rating| rating.label())` only when it is `Some` (the same
  `Explicit`/`Clean` words the File info panel uses). Extend the function's doc comment to list
  `%c`, `%d`, and `%r` and to say a missing composer, disc, or rating renders empty while a
  missing year, unknown token, and trailing `%` keep their present behavior. Add the composer's
  length to the output capacity estimate; the disc and rating strings are short.
- `src/ui/views/preferences.rs`: extend `PREFERENCES_TITLE_HINT` with
  `%c composer  %d disc  %r rating` after `%g genre`, and extend its doc comment's token list.
  The hint stays one `Text` row; no width, spacing, or color constant changes.
- `src/settings.rs`: extend the `title_format` field's doc comment token list with `%c`, `%d`,
  and `%r`; the codec still stores the value verbatim.
- `docs/usage.md`: in the Preferences `Title format:` paragraph, add `%c` (composer), `%d`
  (disc number), and `%r` (rating, `Explicit` or `Clean`) to the token list and say they render
  empty when the source supplies none. No other usage paragraph changes.
- `docs/invariants.md`: in the settings-persistence section's track-name-format guarantee, add
  the three tokens and their missing-value behavior to the token list and sentence; add the new
  test names to that section's `**Pinned by.**`; and append a sentence to the title-format
  history noting the composer, disc, and rating tokens.
- Tests:
  - `src/ui/tests/window_tests.rs`: extend `window_title_follows_the_title_format_tokens` — after
    setting `year` and `genre`, also set the known track's `composer` to `Jane Doe`,
    `disc_number` to `Some(2)`, and `content_rating` to `Some(ContentRating::Explicit)`, then
    assert the format `%c|%d|%r` renders `Jane Doe|2|Explicit` in the window title. Add
    `window_title_renders_missing_composer_disc_and_rating_empty`, using a `known_track` whose
    three fields are empty, asserting `[%c][%d][%r]` renders `[][][] - nostalgia` and that the
    existing `%a|%t|%n|%l|%%` tokens still render as before.
  - `src/ui/tests/preferences_tests.rs`: add
    `the_title_preview_renders_composer_disc_and_rating`: seed a known current track with
    composer `Sam Ample`, disc number `Some(2)`, and content rating `Some(ContentRating::Clean)`,
    open Preferences, type `%c|%d|%r`, and assert `title_format_preview()` is
    `Sam Ample|2|Clean` and the saved `title_format` is unchanged.
  - `src/ui/views/tests/chrome.rs`: add
    `the_title_token_hint_names_the_composer_disc_and_rating_tokens`, asserting
    `PREFERENCES_TITLE_HINT` contains the exact substrings `%c composer`, `%d disc`, and
    `%r rating`; the existing overlay test keeps drawing the whole hint.
- The only visible change is the existing Preferences hint row gaining three labels: compare the
  panel's text row against `winamp-screenshots/winamp-2.95-stack.png` for the base-skin font,
  palette, and bevel; no new styling is introduced.

**Files touched.** `src/ui/player/presentation.rs`, `src/ui/views/preferences.rs`,
`src/settings.rs`, `src/ui/tests/window_tests.rs`, `src/ui/tests/preferences_tests.rs`,
`src/ui/views/tests/chrome.rs`, `docs/usage.md`, `docs/invariants.md`.

**Acceptance criteria.**

- A saved or typed format containing `%c`, `%d`, and `%r` renders the current track's composer,
  its 1-based disc number as decimal text, and its rating as `Explicit` or `Clean` in both the
  window title and the Now Playing title; for example a track with composer `Jane Doe`, disc 2,
  and an explicit rating renders `%c|%d|%r` as `Jane Doe|2|Explicit`.
- A track whose composer is empty and whose disc number and rating are `None` renders
  `[%c][%d][%r]` as `[][][]`, not `[None][None][None]` or `[][0][]`; `%a`, `%t`, `%n`, `%l`,
  `%b`, `%y`, `%g`, `%%`, an unknown token, and a trailing `%` render exactly as they do today.
- The Preferences `Preview:` line renders the same three tokens against the current track (or
  the sample song when none is playing), and the panel's hint text names `%c composer`,
  `%d disc`, and `%r rating`.
- `docs/usage.md`, `docs/invariants.md`, and the `settings.rs`/`preferences.rs` doc comments list
  the three tokens and their empty-when-missing behavior; the settings file's shape, the
  persisted `title_format=` value, and the built-in naming with an empty box are unchanged; and
  `make check` passes.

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
