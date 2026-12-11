//! Shuffle's round: the songs already played, so a shuffled forward step
//! plays every song of the showing list once before any repeats.

use std::collections::HashSet;

use crate::library::Song;

use super::shuffled_track_id;

/// The ids of the songs played in the current Shuffle round.
///
/// [`Self::record`] adds each committed play and [`Self::pick`] chooses among
/// the showing list's songs not yet played. Once every song has played, the
/// round restarts from the song now playing.
#[derive(Debug, Default)]
pub struct ShuffleRound {
    played: HashSet<String>,
    completed_by: Option<String>,
}

impl ShuffleRound {
    /// Records `track_id` as played this round.
    ///
    /// Ids that `songs` no longer contains are dropped, so the set stays
    /// bounded by the showing list. When every song of a non-empty `songs`
    /// has now played, the round is complete: it restarts holding only
    /// `track_id`.
    ///
    /// The drop scans the showing ids once into a set and tests each played id
    /// against it, so recording stays linear in the list rather than quadratic
    /// in (songs played so far) x (songs shown) — a full round of a large
    /// library is one record call per committed play.
    pub fn record(&mut self, track_id: &str, songs: &[Song]) {
        self.played.insert(track_id.to_owned());
        let showing: HashSet<&str> = songs.iter().map(|song| song.id.as_str()).collect();
        self.played.retain(|id| showing.contains(id.as_str()));
        if !songs.is_empty() && songs.iter().all(|song| self.played.contains(&song.id)) {
            self.played.clear();
            self.played.insert(track_id.to_owned());
            self.completed_by = Some(track_id.to_owned());
        } else {
            self.completed_by = None;
        }
    }

    /// Whether `current` is the song whose play completed the round, so a
    /// natural end there ends the round. The round is the list that was
    /// showing when that song's play was recorded; any later committed play
    /// clears this.
    #[must_use]
    pub fn ends_round(&self, current: Option<&str>) -> bool {
        current.is_some() && current == self.completed_by.as_deref()
    }

    /// Clears the round-end mark once its stop has been taken, so a later
    /// replay of that song starts the new round instead of stopping again.
    pub fn clear_round_end(&mut self) {
        self.completed_by = None;
    }

    /// The song a shuffled forward step selects: `roll` picks among the songs
    /// of `songs` that are neither `current` nor played this round. With none
    /// left it falls back to [`shuffled_track_id`].
    #[must_use]
    pub fn pick(&self, songs: &[Song], current: Option<&str>, roll: u64) -> Option<String> {
        let candidates: Vec<&Song> = songs
            .iter()
            .filter(|song| Some(song.id.as_str()) != current && !self.played.contains(&song.id))
            .collect();
        if candidates.is_empty() {
            return shuffled_track_id(songs, current, roll);
        }
        let len = u64::try_from(candidates.len()).ok()?;
        let index = usize::try_from(roll % len).ok()?;
        candidates.get(index).map(|song| song.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::stepping_songs;

    #[test]
    fn pick_skips_songs_played_this_round() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        round.record("song-2", &songs);
        for roll in 0..10 {
            assert_eq!(
                round.pick(&songs, Some("song-2"), roll).as_deref(),
                Some("song-3")
            );
        }
    }

    #[test]
    fn a_completed_round_starts_over_from_the_current_song() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        for id in ["song-1", "song-2", "song-3"] {
            round.record(id, &songs);
        }
        let picks: HashSet<String> = (0..10)
            .filter_map(|roll| round.pick(&songs, Some("song-3"), roll))
            .collect();
        assert!(picks.contains("song-1"));
        assert!(picks.contains("song-2"));
        assert!(!picks.contains("song-3"));

        // That first assertion alone cannot see the restart: `pick` already
        // excludes the current song, and the no-candidate fallback lands on
        // the same two songs. Only the new round's contents can tell the
        // difference, so play song-1 in the restarted round: the restart
        // holding only the song that completed it leaves song-2 as the one
        // unplayed song. A round that never restarted still holds all three
        // and falls back to `shuffled_track_id`, which can hand back song-3
        // even though song-2 has not played; one that restarted empty would
        // still offer song-3 too.
        round.record("song-1", &songs);
        for roll in 0..10 {
            assert_eq!(
                round.pick(&songs, Some("song-1"), roll).as_deref(),
                Some("song-2")
            );
        }
    }

    #[test]
    fn pick_falls_back_when_no_unplayed_song_remains() {
        let songs: Vec<Song> = stepping_songs().into_iter().take(1).collect();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        assert_eq!(
            round.pick(&songs, Some("song-1"), 3),
            shuffled_track_id(&songs, Some("song-1"), 3)
        );
    }

    #[test]
    fn record_forgets_songs_the_list_no_longer_shows() {
        let songs = stepping_songs();
        let other: Vec<Song> = songs.iter().skip(1).cloned().collect();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        // song-1 is not in `other`, so it is forgotten and cannot complete
        // the round there.
        round.record("song-2", &other);
        assert!(!round.played.contains("song-1"));
        assert_eq!(round.played.len(), 1);
        assert_eq!(
            round.pick(&songs, Some("song-2"), 0).as_deref(),
            Some("song-1")
        );
    }

    #[test]
    fn the_play_completing_a_round_ends_it() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        for id in ["song-1", "song-2", "song-3"] {
            round.record(id, &songs);
        }
        assert!(round.ends_round(Some("song-3")));
        assert!(!round.ends_round(Some("song-1")));
        assert!(!round.ends_round(None));
    }

    #[test]
    fn a_later_play_clears_the_round_end() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        round.record("song-2", &songs);
        assert!(!round.ends_round(Some("song-2")));
        round.record("song-3", &songs);
        assert!(round.ends_round(Some("song-3")));
        round.record("song-3", &songs);
        assert!(!round.ends_round(Some("song-3")));
    }

    // `roll` indexes the unplayed songs in list order, modulo their count, so
    // each unplayed song is reachable and a large roll still stays in range.
    #[test]
    fn pick_indexes_the_unplayed_songs_in_list_order() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        round.record("song-2", &songs);
        let picks: Vec<Option<String>> =
            (0..4).map(|roll| round.pick(&songs, None, roll)).collect();
        let expected = ["song-1", "song-3", "song-1", "song-3"].map(|id| Some(id.to_string()));
        assert_eq!(picks, expected);
        assert_eq!(
            round.pick(&songs, None, u64::MAX).as_deref(),
            Some("song-3")
        );
    }

    #[test]
    fn recording_the_same_song_twice_does_not_complete_the_round() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        round.record("song-1", &songs);
        assert_eq!(round.played.len(), 1);
        // A completed round leaves `played` holding just the recorded id too,
        // so `ends_round` is what separates this from completion.
        assert!(!round.ends_round(Some("song-1")));
        assert_eq!(
            round.pick(&songs, Some("song-1"), 0).as_deref(),
            Some("song-2")
        );
        // A repeat never stands in for an unplayed song: two plays of song-1
        // and two of song-2 still leave song-3 outstanding.
        round.record("song-2", &songs);
        round.record("song-2", &songs);
        assert_eq!(round.played.len(), 2);
        assert!(!round.ends_round(Some("song-2")));
        assert_eq!(
            round.pick(&songs, Some("song-2"), 0).as_deref(),
            Some("song-3")
        );
    }

    // The showing ids are held as a set, so a list that repeats an id still
    // counts that id once: the round completes when every distinct shown id
    // has played, and only the current song survives the restart.
    #[test]
    fn a_list_that_repeats_an_id_completes_once_each_distinct_id_has_played() {
        let songs = stepping_songs();
        let mut doubled: Vec<Song> = songs.clone();
        doubled.push(songs[0].clone());
        let mut round = ShuffleRound::default();
        round.record("song-1", &doubled);
        assert_eq!(round.played.len(), 1);
        round.record("song-2", &doubled);
        assert!(!round.ends_round(Some("song-2")));
        round.record("song-3", &doubled);
        assert!(round.ends_round(Some("song-3")));
        assert_eq!(round.played.len(), 1);
        assert!(round.played.contains("song-3"));
    }

    // An empty list never counts as a completed round, and nothing played
    // survives it because no song is shown.
    #[test]
    fn recording_against_an_empty_list_keeps_nothing_and_picks_nothing() {
        let mut round = ShuffleRound::default();
        round.record("song-1", &[]);
        assert!(round.played.is_empty());
        assert_eq!(round.pick(&[], Some("song-1"), 0), None);
    }

    // A play outside the showing list is dropped at once, so it cannot count
    // toward finishing the round.
    #[test]
    fn recording_a_song_outside_the_list_leaves_the_round_untouched() {
        let songs = stepping_songs();
        let mut round = ShuffleRound::default();
        round.record("song-1", &songs);
        round.record("elsewhere", &songs);
        assert_eq!(round.played.len(), 1);
        assert!(round.played.contains("song-1"));
    }
}
