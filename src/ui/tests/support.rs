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

/// Asserts the shared state holds `preset`'s preamp and band gains.
pub(super) fn assert_curve_applied(state: &AppState, preset: crate::equalizer::Preset) {
    assert_eq!(state.eq_preamp(), preset.preamp);
    assert_eq!(state.eq_bands(), preset.bands);
}

/// Drives one poll-reply field through the guard every poll reply shares: a
/// reply from before a settled Stop is dropped, a reply at the current epoch
/// is dropped while a Pause is pending, and stored once the transition settles.
/// `reply` wraps a value in the field's message, `get`/`set` read and write the
/// field, `stale` is the replied value, and `kept` is the value already held.
pub(super) fn assert_reply_dropped_while_stale_or_pending<T: Copy + PartialEq + std::fmt::Debug>(
    reply: impl Fn(u64, T) -> Message,
    get: impl Fn(&WinampPlayer) -> Option<T>,
    set: impl Fn(&mut WinampPlayer, T),
    stale: T,
    kept: T,
) {
    let (mut player, _current_track) = play_song_1_then_browse_to_album_2();
    let old_epoch = player.position_epoch;

    let _ = update(&mut player, Message::Stop);
    let _ = update(&mut player, Message::TransportSettled);
    let _ = update(&mut player, reply(old_epoch, stale));
    assert_eq!(get(&player), None);

    // A pending transition drops even a reply at the current epoch.
    let current_epoch = player.position_epoch;
    set(&mut player, kept);
    let _ = update(&mut player, Message::Pause);
    let _ = update(&mut player, reply(current_epoch, stale));
    assert_eq!(get(&player), Some(kept));

    // Once the transition settles, the same reply is stored.
    let _ = update(&mut player, Message::TransportSettled);
    let _ = update(&mut player, reply(current_epoch, stale));
    assert_eq!(get(&player), Some(stale));
}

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

/// Asserts the player is showing `expected`. The tests pin the current
/// view at each navigation step — `ArtistSelected`, `AlbumSelected`,
/// `PlaylistSelected`, the flat-list `Show*` arms, and `Back` — and at
/// startup, so the same view-equality check lives here once instead of
/// spelling out a `matches!` at every site.
pub(super) fn assert_view(player: &WinampPlayer, expected: CurrentView) {
    assert_eq!(player.current_view, expected);
}

/// Asserts `message` flips the shared-state flag `read_flag` from false to
/// true and back: the `ToggleRepeat`, `ToggleShuffle`, and
/// `ToggleEqualizer` update
/// arms all do the same one-flag flip, differing only in which flag they
/// read, so the lock-read-update sequence lives here once. The arms use
/// `blocking_lock`, which panics inside an async runtime, so this stays a
/// plain (non-async) helper.
pub(super) fn assert_toggles_shared_state(message: Message, read_flag: impl Fn(&AppState) -> bool) {
    let (mut player, state) = test_player();
    assert!(!read_flag(&state.blocking_lock()));

    let _ = update(&mut player, message.clone());
    assert!(read_flag(&state.blocking_lock()));

    let _ = update(&mut player, message);
    assert!(!read_flag(&state.blocking_lock()));
}

/// Drives a slider-change message through `update` and asserts the clamped
/// value lands in shared state. The `VolumeChange`, `BalanceChange`,
/// `EqPreampChange`, and `EqBandChange` arms all do the same one-value write —
/// the setter clamps the slider's value before storing it — so the
/// lock-read-assert sequence lives here once and each call only names its
/// message, the field read back, and the clamped value. The arms use
/// `blocking_lock`, which panics inside an async runtime, so this stays a
/// plain (non-async) helper, like [`assert_toggles_shared_state`].
pub(super) fn assert_message_clamps(
    message: Message,
    read: impl Fn(&AppState) -> f32,
    expected: f32,
) {
    let (mut player, state) = test_player();
    let _ = update(&mut player, message);
    assert_eq!(read(&state.blocking_lock()), expected);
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

/// Asserts the "entering a level clears it" contract shared by
/// `artist_selected_clears_the_previous_artists_albums` and
/// `album_selected_clears_the_previous_albums_songs`: the row press empties
/// the child buffer and marks it loading, dropping any error; the reply that
/// replaces the list gets a fresh epoch; and a press still carrying the old
/// list's epoch schedules no work rather than resolving its index against the
/// new list. `child` names the buffer under test, `select` is the row press,
/// `next_reply` the `*Loaded` message that replaces the list, and
/// `stale_press` builds the old-epoch press from the captured epoch. The
/// caller seeds the parent list and the child's first reply before calling.
pub(super) fn assert_entering_a_level_clears_the_child_list<T>(
    player: &mut WinampPlayer,
    child: impl Fn(&mut WinampPlayer) -> &mut BrowseList<T>,
    select: Message,
    next_reply: Message,
    stale_press: impl Fn(u64) -> Message,
) {
    let previous_epoch = child(player).epoch;

    let _ = update(player, select);

    assert!(child(player).items.is_empty());
    assert!(child(player).loading);
    assert!(child(player).error.is_none());

    // The reply the fetch schedules lands with an epoch this list has never
    // used, and a press from the previous list is rejected rather than
    // resolving its index against the new one.
    let _ = update(player, next_reply);
    assert!(!child(player).loading);
    assert_ne!(child(player).epoch, previous_epoch);
    assert_no_task(update(player, stale_press(previous_epoch)));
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

/// Drives a step `message` twice from `start` — once with Repeat off (the
/// default) and once with Repeat on — and asserts the index it lands on each
/// time. Each caller pins the same shape: step from the album's edge, re-land
/// on that edge with Repeat off, then wrap to the opposite end with Repeat on.
/// Only the message, the starting song, and the two expected indices differ, so
/// the set-Repeat-then-step sequence lives here once and each test names its
/// direction and edges.
/// The arms use `blocking_lock`, which panics inside an async runtime, so
/// this stays a plain (non-async) helper, like
/// [`assert_toggles_shared_state`].
pub(super) fn assert_repeat_wraps_at_the_edge(
    message: Message,
    start: &str,
    repeat_off: usize,
    repeat_on: usize,
) {
    let (mut player, state) = player_stepping_from(Some(start));

    // Repeat off (the default): the step re-lands on the edge song.
    let task = update(&mut player, message.clone());
    assert_track_selected(task, 0, repeat_off);

    // Repeat on: the step wraps to the opposite end.
    state.blocking_lock().repeat = true;
    let task = update(&mut player, message);
    assert_track_selected(task, 0, repeat_on);
}

/// Pressing Sort on `view`'s list before any rows load must leave every list's
/// epoch and the current view alone.
pub(super) fn assert_sort_is_a_noop_on_an_unloaded_view(view: CurrentView) {
    let (mut player, _state) = test_player();
    let expected_view = std::mem::discriminant(&view);
    player.current_view = view;
    let epochs = [
        player.artists.epoch,
        player.albums.epoch,
        player.songs.epoch,
        player.all_songs.epoch,
        player.all_albums.epoch,
        player.playlists.epoch,
    ];

    let _ = update(&mut player, Message::SortBrowse);

    assert_eq!(
        [
            player.artists.epoch,
            player.albums.epoch,
            player.songs.epoch,
            player.all_songs.epoch,
            player.all_albums.epoch,
            player.playlists.epoch,
        ],
        epochs
    );
    assert_eq!(std::mem::discriminant(&player.current_view), expected_view);
}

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
