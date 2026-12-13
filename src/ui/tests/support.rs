use super::*;

mod browse_lists;
pub(super) use browse_lists::*;
mod capture;
pub(super) use capture::*;
mod player;
pub(super) use player::*;
mod scroll;
pub(super) use scroll::*;
mod task;
pub(super) use task::*;
mod fetch;
pub(super) use fetch::*;
mod assertions;
pub(super) use assertions::*;

/// A fresh request generation over its own counter, so no two tests that drive
/// a fetch or play task share a counter.
pub(super) fn test_generation() -> RequestGeneration {
    RequestGeneration::issue(&Arc::new(AtomicU64::new(0)))
}

/// The playback, mixer, and equalizer state a presentation-only control must
/// leave untouched, captured as one comparable value.
type PlaybackSnapshot = (
    TransportMode,
    Option<String>,
    f32,
    f32,
    bool,
    f32,
    [f32; BAND_COUNT],
    Option<crate::equalizer::Preset>,
    bool,
    bool,
);

/// Captures the shared playback, mixer, and equalizer state so the panel
/// toggle tests compare one field list instead of rebuilding the same tuple
/// at every before-and-after site.
pub(super) fn playback_snapshot(state: &Arc<Mutex<AppState>>) -> PlaybackSnapshot {
    let state = state.blocking_lock();
    (
        state.transport_mode(),
        state.current_track.clone(),
        state.volume(),
        state.balance(),
        state.eq_enabled,
        state.eq_preamp(),
        state.eq_bands(),
        state.eq_preset(),
        state.repeat,
        state.shuffle,
    )
}

/// An in-memory [`SettingsWriter`] that records every saved snapshot, so the
/// update loop's save-on-change behavior is asserted without disk I/O. Cloning
/// the store shares the recording, letting a test keep a handle after attaching
/// a boxed clone to the player.
#[derive(Clone, Default)]
pub(super) struct MemorySettingsStore {
    saved: Arc<std::sync::Mutex<Vec<Settings>>>,
    flushes: Arc<std::sync::Mutex<usize>>,
}

impl MemorySettingsStore {
    /// The snapshots saved so far, in save order.
    pub(super) fn snapshots(&self) -> Vec<Settings> {
        self.saved.lock().unwrap().clone()
    }

    /// How many times the save path asked for a durable flush.
    pub(super) fn flush_count(&self) -> usize {
        *self.flushes.lock().unwrap()
    }
}

impl SettingsWriter for MemorySettingsStore {
    fn save(&self, settings: &Settings) {
        self.saved.lock().unwrap().push(settings.clone());
    }

    fn flush(&self) -> bool {
        *self.flushes.lock().unwrap() += 1;
        true
    }
}

/// Lays out the real root `view` and records every scrollable's id, so a test
/// can tell whether the stable `BROWSE_LIST_ID` scroll target is present.
pub(super) fn root_scrollable_ids(
    player: &WinampPlayer,
) -> Vec<Option<iced::advanced::widget::Id>> {
    use iced::Rectangle;
    use iced::advanced::widget::{
        Id,
        operation::{Operation, Scrollable},
    };

    #[derive(Default)]
    struct ScrollCapture(Vec<Option<Id>>);
    impl Operation for ScrollCapture {
        fn traverse(&mut self, operate: &mut dyn FnMut(&mut dyn Operation)) {
            operate(self);
        }
        fn scrollable(
            &mut self,
            id: Option<&Id>,
            _bounds: Rectangle,
            _content_bounds: Rectangle,
            _translation: iced::Vector,
            _state: &mut dyn Scrollable,
        ) {
            self.0.push(id.cloned());
        }
    }

    let renderer = layout_capture::headless_renderer();
    let mut element = view(player);
    let mut capture = ScrollCapture::default();
    layout_capture::operate(&mut element, &renderer, &mut capture);
    capture.0
}

/// The two custom-title-bar window actions that are complete no-ops without a
/// window id, in the order the title bar renders them: the draggable band and
/// minimize. Close is not here: it exits the daemon instead of acting on a
/// window id, so it has its own test. The always-on-top, shade, and About
/// toggles also touch the window, but each flips a player flag before its
/// window call, so they keep their own tests. Tests drive this set against
/// both window-id states — no work before `boot`'s task resolves, work after —
/// so a new no-op window action is added here once rather than to both loops.
pub(super) const TITLE_BAR_WINDOW_ACTIONS: [Message; 2] =
    [Message::WindowDragged, Message::MinimizeWindow];

/// The browse list's row height and inner padding, the two constants the
/// scroll-into-view tests compute their expected reveal offsets from.
pub(super) const ROW: f32 = views::BROWSE_ROW_HEIGHT;
/// The browse list's inner padding, the offset those tests add to a row's
/// position when working out the reveal they expect.
pub(super) const PAD: f32 = views::BROWSE_LIST_PADDING;

/// Plays song-1 (title "One", artist "The Sample Band") from the shared
/// [`stepping_songs`] album — recording it in `known_tracks` — then browses to
/// album-2's songs ([`second_album_songs`]), which replaces `songs`. Returns
/// the player and the shared state's current track, so a Now Playing bar test
/// can assert the bar still names the played track after the browse-away that
/// used to leave it showing the raw id. Suites that need this exact
/// play-then-browse flow share it here.
pub(super) fn play_song_1_then_browse_to_album_2() -> (WinampPlayer, Option<String>) {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });
    state.blocking_lock().current_track = Some("song-1".to_string());
    // Complete the play the selection started, as the playback task does once
    // its backend call returns; this also lets the position poll resume after
    // the selection's reset.
    let generation = player
        .plays_generation
        .load(std::sync::atomic::Ordering::SeqCst);
    let _ = update(
        &mut player,
        Message::TrackPlayed {
            generation,
            committed: true,
        },
    );
    let _ = update(&mut player, Message::SongsLoaded(second_album_songs()));
    let current_track = state.blocking_lock().current_track.clone();
    (player, current_track)
}

/// Builds `view` once per browse level — the pre-load, loaded, and failed
/// shapes all need the per-frame assembly driven at every level, and iced
/// `Element`s expose no tree introspection, so the observable contract is
/// that `view` builds its tree without panicking over the app's input
/// space. Suites share it so a new browse level is exercised everywhere at
/// once.
pub(super) fn construct_view_in_every_browse_view(player: &mut WinampPlayer) {
    for current_view in BROWSE_VIEWS {
        player.current_view = current_view;
        let _ = view(player);
    }
}

/// A `KnownTrack` with the given title, artist and row-number prefix, the
/// `3:30` label and 210-second duration the sample library's songs carry,
/// and every other field empty.
pub(super) fn known_track(title: &str, artist: &str, number: &str) -> views::KnownTrack {
    views::KnownTrack {
        title: title.to_string(),
        artist: artist.to_string(),
        album: String::new(),
        year: None,
        genre: String::new(),
        track_number: None,
        disc_number: None,
        composer: String::new(),
        content_rating: None,
        number: number.to_string(),
        time: "3:30".to_string(),
        duration_ms: 210_000,
        artwork_url: None,
    }
}

/// Seeds a known current track titled `title` into `player` and `state`.
pub(super) fn seed_current_title(
    player: &mut WinampPlayer,
    state: &Arc<Mutex<AppState>>,
    title: &str,
) {
    player
        .known_tracks
        .insert("song-1".to_string(), known_track(title, "", ""));
    state.blocking_lock().current_track = Some("song-1".to_string());
}
