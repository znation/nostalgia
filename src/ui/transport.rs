//! Pure transport sequencing: which song the Previous/Next buttons land on.
//!
//! The transport buttons are a player concern — they step through the loaded
//! song list (a browsed album, a playlist, a search's results, or the flat
//! All Songs list) — so the index logic lives here as pure functions,
//! mirroring `views`, and knows nothing about `WinampPlayer` or
//! the update loop. `AppleMusicService` stays the library API seam and keeps
//! its `next_track`/`previous_track` stubs untouched.

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

use crate::library::Song;

/// Which way a transport step moves through the showing list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    /// Toward the list's next song: Next, the next album, and the forward
    /// ten-song jump.
    Forward,
    /// Toward the list's previous song: Previous, the previous album, and the
    /// backward ten-song jump.
    Backward,
}

/// Which end of the showing list an edge jump (Ctrl+Z, Ctrl+B) lands on.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    /// The list's first song.
    First,
    /// The list's last song.
    Last,
}

mod history;
mod recently_played;
mod round;

pub use history::PlayHistory;
pub(in crate::ui) use recently_played::PlayedSongs;
pub use round::ShuffleRound;

/// The id of the song one step from `current` in `songs`, in the given
/// direction. With `repeat` (Repeat on) the step wraps around the ends:
/// forward for Next (starting at the first song when there is no current
/// one), backward for Previous (starting at the last). With `repeat` off
/// (the Winamp default), a step that would cross the boundary stays on the
/// edge song instead of wrapping, so the button re-lands on the current
/// track. `None` when `songs` is empty. Both direction lookups share the
/// empty guard, the current-song position scan, and the boundary handling,
/// so the stepping logic lives here once and the Next and Previous wrappers
/// below only name the direction.
fn stepped_track_id(
    songs: &[Song],
    current: Option<&str>,
    direction: Direction,
    repeat: bool,
) -> Option<String> {
    if songs.is_empty() {
        return None;
    }
    let index = current.and_then(|current_id| songs.iter().position(|song| song.id == current_id));
    let stepped = match (index, direction) {
        // No current song (or one not in the list): land on the edge the step
        // moves toward — the first song going forward, the last going backward.
        // With no current there is no boundary to respect, so this holds with
        // Repeat either on or off.
        (None, Direction::Forward) => 0,
        (None, Direction::Backward) => songs.len() - 1,
        // One step in the direction. With Repeat on, wrap at the boundary
        // (backward is `len - 1` forward steps mod `len`); with Repeat off,
        // stay on the edge song rather than crossing it.
        (Some(i), Direction::Forward) => {
            if repeat {
                (i + 1) % songs.len()
            } else {
                (i + 1).min(songs.len() - 1)
            }
        }
        (Some(i), Direction::Backward) => {
            if repeat {
                (i + songs.len() - 1) % songs.len()
            } else {
                i.saturating_sub(1)
            }
        }
    };
    Some(songs[stepped].id.clone())
}

/// The id of the song to play when Next is pressed: one past `current` in
/// `songs`. With `repeat`, wraps from the end back to the start; without it
/// (the default), stays on the last song. `None` when there is nothing to
/// step through (empty `songs`); with no `current` (or an unknown one), the
/// first song regardless of `repeat`.
///
/// `#[must_use]`: the returned id is the call's entire purpose, so a caller
/// that drops it has silently done nothing — the Next button would not step.
/// The attribute turns that mistake into a compile-time warning.
#[must_use]
pub fn next_track_id(songs: &[Song], current: Option<&str>, repeat: bool) -> Option<String> {
    stepped_track_id(songs, current, Direction::Forward, repeat)
}

/// The id of the song to play when Previous is pressed: one before `current`
/// in `songs`. With `repeat`, wraps from the start back to the end; without
/// it (the default), stays on the first song. `None` when there is nothing to
/// step through (empty `songs`); with no `current` (or an unknown one), the
/// last song regardless of `repeat`.
///
/// `#[must_use]`: the Previous twin of [`next_track_id`], guarded for the same
/// reason — a discarded id means the button silently did nothing.
#[must_use]
pub fn previous_track_id(songs: &[Song], current: Option<&str>, repeat: bool) -> Option<String> {
    stepped_track_id(songs, current, Direction::Backward, repeat)
}

/// Whether `left` and `right` belong to the same album: the same non-empty
/// artist and album name. A song whose source supplied no album name is its
/// own one-song album, so an album step over a list without album names
/// behaves like a one-song track step instead of treating every song as one
/// album.
fn same_album(left: &Song, right: &Song) -> bool {
    !left.album.is_empty() && left.artist == right.artist && left.album == right.album
}

/// The start of the contiguous album run that contains `index`.
fn album_run_start(songs: &[Song], index: usize) -> usize {
    let mut start = index;
    while start > 0 && same_album(&songs[start - 1], &songs[index]) {
        start -= 1;
    }
    start
}

/// The id of the song to play for the remote-control `next-album` command:
/// the first song of the next contiguous artist-album run after the current
/// song's, or `None` at the last album. `repeat` wraps from the last album to
/// the first. With no current song (or one not in the list) it lands on the
/// first song, the same entry point [`next_track_id`] uses. `None` when the
/// list is empty or every song is in one album.
///
/// `#[must_use]` guards a discarded id for the same reason as [`next_track_id`].
#[must_use]
pub fn next_album_track_id(songs: &[Song], current: Option<&str>, repeat: bool) -> Option<String> {
    let Some(index) = current.and_then(|id| songs.iter().position(|song| song.id == id)) else {
        return songs.first().map(|song| song.id.clone());
    };
    if let Some(next) = ((index + 1)..songs.len()).find(|&i| !same_album(&songs[i], &songs[index]))
    {
        return Some(songs[next].id.clone());
    }
    if repeat {
        return (0..index)
            .find(|&i| !same_album(&songs[i], &songs[index]))
            .map(|i| songs[i].id.clone());
    }
    None
}

/// The id of the song to play for the remote-control `prev-album` command:
/// the first song of the previous contiguous artist-album run, or `None` at
/// the first album. `repeat` wraps from the first album to the last. The step
/// is relative to the current song's whole album run, so a current song in the
/// middle of an album still lands on the previous album's first song (the same
/// place clicking through the album's start would). With no current song (or
/// one not in the list) it lands on the last song, the same entry point
/// [`previous_track_id`] uses.
///
/// `#[must_use]` guards a discarded id for the same reason as [`previous_track_id`].
#[must_use]
pub fn previous_album_track_id(
    songs: &[Song],
    current: Option<&str>,
    repeat: bool,
) -> Option<String> {
    if songs.is_empty() {
        return None;
    }
    let Some(index) = current.and_then(|id| songs.iter().position(|song| song.id == id)) else {
        return songs.last().map(|song| song.id.clone());
    };
    let start = album_run_start(songs, index);
    if start == 0 {
        if !repeat {
            return None;
        }
        let last_index = songs.len() - 1;
        let last_start = album_run_start(songs, last_index);
        // One album in the whole list: there is nothing before or after it to
        // wrap to, so the step is a no-op rather than a jump into the same run.
        if last_start == 0 {
            return None;
        }
        return Some(songs[last_start].id.clone());
    }
    let previous_end = start - 1;
    Some(songs[album_run_start(songs, previous_end)].id.clone())
}

/// How many songs the keypad 1 and 3 jumps move through the list.
pub const JUMP_TRACK_COUNT: usize = 10;

/// The index of the song a ten-song jump lands on: `JUMP_TRACK_COUNT` after
/// (`Direction::Forward`) or before (`Direction::Backward`) `current` in
/// `songs`, clamped to the list's first and last songs and never wrapping.
/// `None` for an empty list; with no `current` (or an unknown one), index 0
/// forward and the last index backward, the same entry points as
/// [`next_track_id`] and [`previous_track_id`].
///
/// `#[must_use]`: the returned index is the call's entire purpose.
#[must_use]
pub fn jumped_track_index(
    songs: &[Song],
    current: Option<&str>,
    direction: Direction,
) -> Option<usize> {
    let last = songs.len().checked_sub(1)?;
    let position = current.and_then(|id| songs.iter().position(|song| song.id == id));
    Some(match (position, direction) {
        (Some(index), Direction::Forward) => index.saturating_add(JUMP_TRACK_COUNT).min(last),
        (Some(index), Direction::Backward) => index.saturating_sub(JUMP_TRACK_COUNT),
        (None, Direction::Forward) => 0,
        (None, Direction::Backward) => last,
    })
}

/// The id of the song to play when Next is pressed with Shuffle on: a pick
/// from `songs` that is not `current`, so Next never re-lands on the song
/// already playing. `roll` selects among the candidates (taken modulo their
/// count), which keeps the function pure and testable — production passes a
/// fresh [`shuffle_roll`]. `None` when `songs` is empty; when every song is
/// the current one (a one-song list already current) there is no other song
/// to pick, so the current song's id is returned.
///
/// `#[must_use]`: the returned id is the call's entire purpose, so a caller
/// that drops it has silently done nothing — the Next button would not step.
#[must_use]
pub fn shuffled_track_id(songs: &[Song], current: Option<&str>, roll: u64) -> Option<String> {
    let candidates: Vec<&Song> = songs
        .iter()
        .filter(|song| Some(song.id.as_str()) != current)
        .collect();
    match candidates.len() {
        0 => songs.first().map(|song| song.id.clone()),
        count => Some(candidates[(roll % count as u64) as usize].id.clone()),
    }
}

/// A fresh random value for [`shuffled_track_id`]'s `roll`, drawn from
/// `std::collections::hash_map::RandomState` — std's per-thread random hash
/// seed, so no new dependency is needed. Called once per Shuffled Next press;
/// the candidate modulo in `shuffled_track_id` spreads the value over the
/// candidate songs.
///
/// `#[must_use]`: a dropped roll is a call that produced no randomness for
/// its caller, which is always a mistake.
#[must_use]
pub fn shuffle_roll() -> u64 {
    RandomState::new().build_hasher().finish()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{numbered_songs, sample_song, single_song_album, stepping_songs};

    /// Asserts Next from `current` — with Repeat `repeat` — lands on
    /// `expected` in the shared three-song fixture. The three-song tests all
    /// drive the same `next_track_id(&stepping_songs(), ..)` comparison, so
    /// the fixture and the `Some(..to_string())` wrapping live here once and
    /// each test names only its input and expected id. The empty-list and
    /// single-song tests use different fixtures and call the function
    /// directly.
    fn assert_next(current: Option<&str>, repeat: bool, expected: &str) {
        assert_eq!(
            next_track_id(&stepping_songs(), current, repeat),
            Some(expected.to_string())
        );
    }

    /// The Previous twin of [`assert_next`], over the same three-song fixture.
    fn assert_previous(current: Option<&str>, repeat: bool, expected: &str) {
        assert_eq!(
            previous_track_id(&stepping_songs(), current, repeat),
            Some(expected.to_string())
        );
    }

    /// Asserts both directions on the one-song fixture step to its only song
    /// from `current`. The two single-song tests differ only in the starting
    /// current — the song itself, or none at all — so the fixture and the
    /// two-direction assertion live here once and each test names only the
    /// branch it pins.
    fn assert_single_song_steps_to_itself(current: Option<&str>) {
        let songs = single_song_album();
        assert_eq!(
            next_track_id(&songs, current, false),
            Some("song-1".to_string())
        );
        assert_eq!(
            previous_track_id(&songs, current, false),
            Some("song-1".to_string())
        );
    }

    #[test]
    fn empty_list_is_a_noop_for_both_directions() {
        assert_eq!(next_track_id(&[], Some("song-1"), false), None);
        assert_eq!(previous_track_id(&[], Some("song-1"), false), None);
    }

    #[test]
    fn next_without_current_starts_at_first() {
        assert_next(None, false, "song-1");
    }

    #[test]
    fn previous_without_current_starts_at_last() {
        assert_previous(None, false, "song-3");
    }

    #[test]
    fn next_with_unknown_current_starts_at_first() {
        assert_next(Some("nope"), false, "song-1");
    }

    #[test]
    fn previous_with_unknown_current_starts_at_last() {
        assert_previous(Some("nope"), false, "song-3");
    }

    #[test]
    fn next_advances_through_the_list() {
        assert_next(Some("song-1"), false, "song-2");
        assert_next(Some("song-2"), false, "song-3");
    }

    #[test]
    fn previous_reverses_through_the_list() {
        assert_previous(Some("song-2"), false, "song-1");
    }

    #[test]
    fn next_wraps_from_last_to_first() {
        assert_next(Some("song-3"), true, "song-1");
    }

    #[test]
    fn previous_wraps_from_first_to_last() {
        assert_previous(Some("song-1"), true, "song-3");
    }

    // With Repeat off (the Winamp default) a step that would cross the
    // album's edge stays on the edge song instead of wrapping: Next from the
    // last song re-lands on the last, Previous from the first on the first.
    // The wrap tests above pass `true`; these pin the off half of the
    // boundary at the unit level, while the arm-level repeat tests in
    // `src/ui/tests/stepping_tests.rs` reach it only through `update`.
    #[test]
    fn next_stays_on_last_without_repeat() {
        assert_next(Some("song-3"), false, "song-3");
    }

    #[test]
    fn previous_stays_on_first_without_repeat() {
        assert_previous(Some("song-1"), false, "song-1");
    }

    #[test]
    fn single_song_steps_to_itself_in_both_directions() {
        assert_single_song_steps_to_itself(Some("song-1"));
    }

    // The no-current branch on a one-song list is the one intersection the
    // other stepping tests don't pin: `next_without_current_starts_at_first`
    // and `previous_without_current_starts_at_last` step the three-song
    // album, and `single_song_steps_to_itself_in_both_directions` sets a
    // current track. With no current on a one-song album, Next must land on
    // the forward edge (the first song) and Previous on the backward edge
    // (the last) — the same song here — not `None`. A regression that
    // misread "no current" on a one-element list as "nothing to step to"
    // (e.g. special-casing a short list to return `None`) would clear every
    // other test and only fail here.
    #[test]
    fn single_song_with_no_current_steps_to_itself_in_both_directions() {
        assert_single_song_steps_to_itself(None);
    }

    // The documented no-current contract is direction-only — the first song
    // going forward, the last going backward — with the shared Repeat flag
    // irrelevant because there is no boundary to wrap. Every no-current test
    // above passes Repeat off, so a regression that made the no-current
    // branch consult Repeat (e.g. returning the last song going forward when
    // Repeat is on) would clear them all. Pin the on half too, for both a
    // missing and an unknown current.
    #[test]
    fn no_current_step_ignores_repeat() {
        for current in [None, Some("nope")] {
            assert_next(current, true, "song-1");
            assert_previous(current, true, "song-3");
        }
    }

    // Shuffle's core promise: Next never re-lands on the song already playing.
    // The sweep covers every residue the modulo can produce on the two
    // candidates (`song-1` and `song-3`), so a regression that picked from the
    // whole list rather than the non-current candidates — or off-by-one in the
    // modulo — would surface here.
    #[test]
    fn shuffled_pick_never_returns_the_current_song() {
        let songs = stepping_songs();
        for roll in 0..4 {
            let picked = shuffled_track_id(&songs, Some("song-2"), roll);
            assert!(
                matches!(picked.as_deref(), Some("song-1") | Some("song-3")),
                "roll {roll} re-landed on the current song: {picked:?}"
            );
        }
    }

    // Both candidates are reachable, one per roll: roll 0 lands on the first
    // non-current song and roll 1 on the second. This pins that the modulo
    // spans the candidate set rather than collapsing onto one song.
    #[test]
    fn shuffled_pick_visits_every_candidate() {
        let songs = stepping_songs();
        let picks: Vec<Option<String>> = (0..2)
            .map(|roll| shuffled_track_id(&songs, Some("song-2"), roll))
            .collect();
        assert_eq!(
            picks,
            vec![Some("song-1".to_string()), Some("song-3".to_string())]
        );
    }

    #[test]
    fn shuffled_pick_on_empty_list_is_none() {
        assert_eq!(shuffled_track_id(&[], Some("song-1"), 0), None);
    }

    // A one-song album already playing has no other song to pick, so Shuffle
    // returns that song rather than `None` — the same edge the sequential
    // stepping functions document for a one-element list.
    #[test]
    fn shuffled_pick_on_a_one_song_album_returns_that_song() {
        let songs = single_song_album();
        assert_eq!(
            shuffled_track_id(&songs, Some("song-1"), 7),
            Some("song-1".to_string())
        );
    }

    // With no current song every song is a candidate, so the sweep reaches all
    // three. This pins that the `current` filter does not accidentally drop a
    // song when there is nothing to exclude.
    #[test]
    fn shuffled_pick_without_current_can_reach_every_song() {
        let songs = stepping_songs();
        let mut reached: Vec<String> = (0..3)
            .filter_map(|roll| shuffled_track_id(&songs, None, roll))
            .collect();
        reached.sort();
        reached.dedup();
        assert_eq!(reached, vec!["song-1", "song-2", "song-3"]);
    }

    // Shuffle's pick is only as varied as the roll production hands it: every
    // test above injects its own `roll`, so `shuffle_roll` itself is never
    // called and a regression that returned a constant (or the same value on
    // every call) would leave them all green while Next re-picked the same
    // non-current song forever. Draw a handful of rolls and require more than
    // one distinct value; a constant fails here.
    #[test]
    fn shuffle_roll_varies_across_calls() {
        let first = shuffle_roll();
        let varied = (0..15).any(|_| shuffle_roll() != first);
        assert!(
            varied,
            "shuffle_roll returned {first} for sixteen calls, so Shuffle could not vary its pick"
        );
    }

    fn jumped(current: Option<&str>, direction: Direction) -> Option<usize> {
        jumped_track_index(&numbered_songs(25), current, direction)
    }

    #[test]
    fn jump_moves_ten_songs_either_way() {
        assert_eq!(jumped(Some("song-2"), Direction::Forward), Some(12));
        assert_eq!(jumped(Some("song-12"), Direction::Backward), Some(2));
    }

    #[test]
    fn jump_clamps_at_the_list_ends() {
        assert_eq!(jumped(Some("song-20"), Direction::Forward), Some(24));
        assert_eq!(jumped(Some("song-4"), Direction::Backward), Some(0));
    }

    #[test]
    fn jump_without_a_known_current_uses_the_step_entry_points() {
        assert_eq!(jumped(None, Direction::Forward), Some(0));
        assert_eq!(jumped(None, Direction::Backward), Some(24));
        assert_eq!(jumped(Some("missing"), Direction::Forward), Some(0));
        assert_eq!(jumped(Some("missing"), Direction::Backward), Some(24));
    }

    #[test]
    fn jump_over_an_empty_list_is_none() {
        assert_eq!(
            jumped_track_index(&[], Some("song-1"), Direction::Forward),
            None
        );
    }

    /// Four songs in two contiguous albums: `a1`, `a2` on "First Record" and
    /// `b1`, `b2` on "Second Record", all by one artist.
    fn album_songs() -> Vec<Song> {
        vec![
            Song {
                id: "a1".to_string(),
                album: "First Record".to_string(),
                ..sample_song()
            },
            Song {
                id: "a2".to_string(),
                album: "First Record".to_string(),
                ..sample_song()
            },
            Song {
                id: "b1".to_string(),
                album: "Second Record".to_string(),
                ..sample_song()
            },
            Song {
                id: "b2".to_string(),
                album: "Second Record".to_string(),
                ..sample_song()
            },
        ]
    }

    fn next_album(current: Option<&str>, repeat: bool) -> Option<String> {
        next_album_track_id(&album_songs(), current, repeat)
    }

    fn previous_album(current: Option<&str>, repeat: bool) -> Option<String> {
        previous_album_track_id(&album_songs(), current, repeat)
    }

    #[test]
    fn next_album_lands_on_the_first_song_of_the_next_album() {
        assert_eq!(next_album(Some("a1"), false), Some("b1".to_string()));
        // From the album's last track too: the step crosses the whole album
        // rather than advancing one song.
        assert_eq!(next_album(Some("a2"), false), Some("b1".to_string()));
        assert_eq!(next_album(None, false), Some("a1".to_string()));
        assert_eq!(next_album(Some("missing"), false), Some("a1".to_string()));
    }

    #[test]
    fn next_album_at_the_last_album_wraps_only_with_repeat() {
        assert_eq!(next_album(Some("b1"), false), None);
        assert_eq!(next_album(Some("b2"), false), None);
        assert_eq!(next_album(Some("b2"), true), Some("a1".to_string()));
    }

    #[test]
    fn next_album_in_a_single_album_list_is_none() {
        assert_eq!(
            next_album_track_id(&stepping_songs(), Some("song-1"), true),
            None
        );
    }

    #[test]
    fn previous_album_lands_on_the_first_song_of_the_previous_album() {
        assert_eq!(previous_album(Some("b1"), false), Some("a1".to_string()));
        // Mid-album still crosses to the previous album's first song.
        assert_eq!(previous_album(Some("b2"), false), Some("a1".to_string()));
        assert_eq!(previous_album(None, false), Some("b2".to_string()));
        assert_eq!(
            previous_album(Some("missing"), false),
            Some("b2".to_string())
        );
    }

    #[test]
    fn previous_album_at_the_first_album_wraps_only_with_repeat() {
        assert_eq!(previous_album(Some("a1"), false), None);
        assert_eq!(previous_album(Some("a2"), false), None);
        assert_eq!(previous_album(Some("a2"), true), Some("b1".to_string()));
        assert_eq!(previous_album(Some("a1"), true), Some("b1".to_string()));
    }

    #[test]
    fn previous_album_in_a_single_album_list_is_none() {
        assert_eq!(
            previous_album_track_id(&stepping_songs(), Some("song-2"), true),
            None
        );
    }

    #[test]
    fn album_steps_over_empty_lists_are_none() {
        assert_eq!(next_album_track_id(&[], Some("a1"), true), None);
        assert_eq!(previous_album_track_id(&[], Some("a1"), true), None);
    }

    // A song with no album name is its own album, so an album step over a
    // list without album names behaves like a one-song track step rather than
    // grouping every unnamed song into one huge album.
    #[test]
    fn a_song_without_an_album_is_its_own_album() {
        let songs = [
            Song {
                id: "x".to_string(),
                album: String::new(),
                ..sample_song()
            },
            Song {
                id: "y".to_string(),
                album: String::new(),
                ..sample_song()
            },
        ];
        assert_eq!(
            next_album_track_id(&songs, Some("x"), false),
            Some("y".to_string())
        );
        assert_eq!(
            previous_album_track_id(&songs, Some("y"), false),
            Some("x".to_string())
        );
    }
}
