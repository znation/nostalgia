# Plans

## Planned

_None yet._

### Title format: name the album, year, and genre with `%b`, `%y`, and `%g` (planned 2026-12-11 by the plan role)

**Why:** The `title_format=` formatter renders only `%a`, `%t`, `%n`, and `%l`, although every known
track already carries its album, year, and genre (the File info panel shows them) and Winamp's title
formatting exposes them. A user who sets a format cannot include the album or release year in the
window title or the Now Playing line, and the Preferences hint advertises only the four old tokens.
Extend the one formatter both surfaces already share instead of adding a second naming path.

**Approach:**

- `src/ui/player/presentation.rs`: in `format_track_text`'s token match add
  `Some('b') => text.push_str(&track.album)`, `Some('y')` pushing the decimal `track.year` only when
  it is `Some`, and `Some('g') => text.push_str(&track.genre)`. Extend the function's doc comment's
  token list, keep an unknown token and a trailing `%` rendering verbatim, and change no signature:
  `WinampPlayer::window_title` and `now_playing_label` already call this one function.
- `src/ui/views/preferences.rs`: extend `PREFERENCES_TITLE_HINT` with `%b album  %y year  %g genre`,
  keeping the existing two-space separation so the hint stays one line; update the constant's doc
  comment if it repeats the token list.
- Tests: in `src/ui/tests/window_tests.rs`, extend `window_title_follows_the_title_format_tokens`
  (giving the known track a year and genre beside its album) to assert `%b (%y) [%g] - %t` renders
  `First Record (2024) [Rock] - Opening - nostalgia`, and add a test built from the blank
  `known_track` fixture that `[%b][%y][%g]` renders `[][][]` (a missing field is empty, not `None`)
  while `%a`/`%t`/`%n`/`%l`/`%%` render as today. In `src/ui/tests/readouts_tests.rs`, extend
  `the_title_format_feeds_the_now_playing_bar` with one new token (for example `%b - %t`) so the bar
  and the window title are proven to share the formatter.
- Docs: `docs/usage.md`'s Preferences `Title format:` paragraph and the settings-file paragraph add
  `%b` (album), `%y` (year), and `%g` (genre) to their token lists, and the settings-file paragraph
  drops its stale `(a hand-edit: there is no menu row for it)` parenthetical, since Preferences owns
  that box. `docs/invariants.md` `## Settings persistence` adds the three tokens to the format
  guarantee and its History line, naming the new tests in the section's `Pinned by.` list.

**Files touched:** `src/ui/player/presentation.rs`, `src/ui/views/preferences.rs`,
`src/ui/tests/window_tests.rs`, `src/ui/tests/readouts_tests.rs`, `docs/usage.md`,
`docs/invariants.md`.

**Acceptance:**

- With a known current track whose album, year, and genre are `First Record`, `2024`, and `Rock`,
  setting the format to `%b (%y) [%g] - %t` makes the window title read
  `First Record (2024) [Rock] - Opening - nostalgia` and the Now Playing line read
  `First Record (2024) [Rock] - Opening`.
- A track whose source supplied no album, year, or genre renders each of `%b`, `%y`, and `%g` as an
  empty string, so `[%b][%y][%g]` reads `[][][]` with the surrounding literals intact.
- `%a`, `%t`, `%n`, `%l`, and `%%` render exactly as before, and an unknown token or a trailing `%`
  still renders verbatim.
- The Preferences hint names `%b`, `%y`, and `%g`; `docs/usage.md` lists them in both token lists;
  `docs/invariants.md` records the extended token set with the new tests pinned; `make check` passes.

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
