//! Constructing a player over the stub services and driving it into a starting
//! state: empty, over injected audio, previewing or stepping, browsing, and the
//! signed-in, shaded, and window-id shapes.

use super::*;

/// A fresh player over its own shared state, so a test can inspect the
/// same `AppState` the player mutates.
pub(in crate::ui::tests) fn test_player() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let state = Arc::new(Mutex::new(AppState::default()));
    // Over a stub transport and the silent audio backend, so a UI test never
    // touches the network or an audio device; no session is stored, so the
    // sample library answers the browse queries.
    let service =
        AppleMusicService::with_transport(state.clone(), Box::new(StubTransport::returning("")));
    (WinampPlayer::new(state.clone(), service), state)
}

/// A fresh player over `audio`, which the caller keeps to read the attempts it
/// counted. Shares `player_with_audio`'s construction.
pub(in crate::ui::tests) fn player_with_failing_audio(
    audio: FailingAudio,
) -> (Arc<FailingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let audio = Arc::new(audio);
    let (player, state) =
        player_with_audio(Arc::clone(&audio) as Arc<dyn crate::audio::AudioOutput>);
    (audio, player, state)
}

/// A fresh player over an injected playback backend and its own shared state,
/// so a test can observe what the UI hands the service's audio seam.
pub(in crate::ui::tests) fn player_with_audio(
    audio: Arc<dyn crate::audio::AudioOutput>,
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service =
        AppleMusicService::with_audio(state.clone(), Box::new(StubTransport::returning("")), audio);
    (WinampPlayer::new(state.clone(), service), state)
}

/// A fresh player over a new [`RecordingAudio`], which the caller keeps to read
/// the calls the UI forwarded. Shares `player_with_audio`'s construction.
pub(in crate::ui::tests) fn player_with_recording()
-> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let recording = Arc::new(RecordingAudio::default());
    let (player, state) =
        player_with_audio(Arc::clone(&recording) as Arc<dyn crate::audio::AudioOutput>);
    (recording, player, state)
}

/// A player playing `song-1` over a recording backend, the fade and preferences
/// fade tests' start shape.
pub(in crate::ui::tests) fn playing_with_recording()
-> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let (recording, player, state) = player_with_recording();
    {
        let mut state = state.blocking_lock();
        state.current_track = Some("song-1".to_string());
        state.play();
    }
    (recording, player, state)
}

/// A player with the Preferences panel open over a recording backend, plus
/// the shared state the test keeps.
pub(in crate::ui::tests) fn player_with_preferences_open()
-> (Arc<RecordingAudio>, WinampPlayer, Arc<Mutex<AppState>>) {
    let (recording, mut player, state) = player_with_recording();
    open_preferences(&mut player);
    (recording, player, state)
}

/// Opens the Preferences panel and drives its device enumeration the way
/// iced's runtime would: the open returns a task, its one reply is fed back
/// through `update`, and the row then carries the backend's list or failure.
pub(in crate::ui::tests) fn open_preferences(player: &mut WinampPlayer) {
    let task = update(player, Message::TogglePreferences);
    for reply in task_outputs(task, "device enumeration") {
        let _ = update(player, reply);
    }
}

/// A fresh player over `recording`, already playing `song-1`'s
/// [`PREVIEW_URL`] — the precondition the transport-test setups build before
/// driving a Play/Pause/Stop message. The player construction, the preview
/// load, and the URL live here once; a test that asserts on the recording
/// keeps its own `Arc` clone.
pub(in crate::ui::tests) async fn player_playing_preview(
    recording: Arc<RecordingAudio>,
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (player, state) =
        player_with_audio(Arc::clone(&recording) as Arc<dyn crate::audio::AudioOutput>);
    player
        .apple_music_service
        .play_track("song-1", Some(PREVIEW_URL), || true)
        .await
        .unwrap();
    (player, state)
}

/// [`player_playing_preview`] over a [`RecordingAudio`] the test never reads —
/// for the tests that assert only on the UI or shared state, not on the
/// calls forwarded to the audio.
pub(in crate::ui::tests) async fn player_playing_unrecorded_preview()
-> (WinampPlayer, Arc<Mutex<AppState>>) {
    player_playing_preview(Arc::new(RecordingAudio::default())).await
}

/// A fresh player over the shared three-song stepping album
/// ([`stepping_songs`]) with `current` recorded as the shared state's current
/// track — the starting shape a Next/Previous step begins from. Callers differ
/// in the starting track (or its absence) and, where they exercise shuffle,
/// the shared Shuffle flag, so the setup lives here once.
pub(in crate::ui::tests) fn player_stepping_from(
    current: Option<&str>,
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.songs.items = stepping_songs();
    state.blocking_lock().current_track = current.map(str::to_string);
    (player, state)
}

/// A player over `recording`, showing the stepping album with `current`
/// playing — the precondition the preview-end tests drive a finished reply
/// from. The songs carry no preview URL, so a committed play stops the
/// previous backend rather than starting a preview, keeping these tests off
/// the network.
pub(in crate::ui::tests) fn player_playing_stepping_song(
    recording: &Arc<RecordingAudio>,
    current: &str,
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) =
        player_with_audio(Arc::clone(recording) as Arc<dyn crate::audio::AudioOutput>);
    player.songs.items = stepping_songs();
    {
        let mut state = state.blocking_lock();
        state.current_track = Some(current.to_string());
        state.play();
    }
    (player, state)
}

/// Drives a finished reply at the player's current epoch and returns the
/// message the handler schedules, as iced would deliver it.
pub(in crate::ui::tests) fn drive_playback_finished(player: &mut WinampPlayer) -> Message {
    let epoch = player.position_epoch;
    let task = update(
        player,
        Message::PlaybackFinished {
            epoch,
            finished: true,
        },
    );
    futures::executor::block_on(task_output(task, "preview end"))
}

/// Feeds a committed play of `track_id` through `Message::TrackPlayed`, as the
/// playback task would after a successful `TrackSelected`: the shared state
/// names the track and is playing, and the completion carries the current play
/// generation, so the arm records the track in the player's play history.
pub(in crate::ui::tests) fn record_a_play(
    player: &mut WinampPlayer,
    state: &Arc<Mutex<AppState>>,
    track_id: &str,
) {
    {
        let mut state = state.blocking_lock();
        state.current_track = Some(track_id.to_string());
        state.is_playing = true;
    }
    // A real play captures its session generation in `begin_play`; this
    // direct completion stands in for one issued right now.
    player.play_session_generation = player.apple_music_service.session_generation();
    deliver_committed_track_play(player);
}

/// Delivers a committed `Message::TrackPlayed` completion carrying the
/// player's current play generation — the shape every committed, current
/// completion shares, as the playback task reports a settled successful play.
/// The shared state the handler reads is the caller's to set; [`record_a_play`]
/// wraps this with that setup.
pub(in crate::ui::tests) fn deliver_committed_track_play(player: &mut WinampPlayer) {
    let generation = player
        .plays_generation
        .load(std::sync::atomic::Ordering::SeqCst);
    let _ = update(
        player,
        Message::TrackPlayed {
            generation,
            committed: true,
        },
    );
}

/// A fresh player showing the Albums view: it seeds the one
/// [`sample_artist`] and drives the `ArtistSelected` press that artist's
/// first row emits (index 0 of epoch 0), the step
/// `artist_selected_flips_to_albums_view` and the back-navigation tests that
/// start from Albums share. The fetch task the arm schedules is
/// dropped — those tests pin the view transition, not the fetch, which
/// `artist_selected_fetches_the_artists_albums_into_the_player` covers with
/// its own `update` call.
pub(in crate::ui::tests) fn player_in_albums() -> WinampPlayer {
    let (mut player, _state) = test_player();
    player.artists.items = vec![sample_artist()];
    let _ = update(&mut player, Message::ArtistSelected { epoch: 0, index: 0 });
    player
}

/// Drives `player` through the sample library's `PlaylistsLoaded` reply — the
/// load a fresh launch delivers — ignoring the task the reply returns, as the
/// test bodies that assert over a loaded playlist seed their player.
pub(in crate::ui::tests) fn load_sample_playlists(player: &mut WinampPlayer) {
    let _ = update(player, Message::PlaylistsLoaded(vec![sample_playlist()]));
}

/// A player showing the Playlists view: one fetched library playlist, then one
/// sentinel row per saved list name in `names`.
pub(in crate::ui::tests) fn player_showing_playlists(
    names: &[&str],
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.saved_playlists = names
        .iter()
        .map(|name| saved_playlist(name, &["song-1"]))
        .collect();
    player.current_view = CurrentView::Playlists;
    load_sample_playlists(&mut player);
    (player, state)
}

/// The `saved_playlist_remotes` map a test seeds from `(name, remote id)`
/// pairs. The saved-list suites give each seeded list a remote id; this is
/// the shape they seed it with, in place of the per-site `BTreeMap::from`
/// and two `.to_string()`s per pair those seeds used to spell out.
pub(in crate::ui::tests) fn remotes(
    pairs: &[(&str, &str)],
) -> std::collections::BTreeMap<String, String> {
    pairs
        .iter()
        .map(|(name, id)| ((*name).to_string(), (*id).to_string()))
        .collect()
}

/// A player whose shared songs list shows two loaded rows under the Songs
/// view — the shape the `Save list` button acts on.
pub(in crate::ui::tests) fn player_showing_songs() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    (player, state)
}

/// Puts `player` into the Songs view with the shared stepping fixture loaded,
/// and returns the epoch of that load. Row actions carry the epoch of the list
/// that rendered them, so a test that drives a row action — or a stale press
/// a row action must reject — has the epoch at hand.
pub(in crate::ui::tests) fn songs_view_with_stepping_songs(player: &mut WinampPlayer) -> u64 {
    player.current_view = CurrentView::Songs;
    let _ = update(player, Message::SongsLoaded(stepping_songs()));
    player.songs.epoch
}

// The signed-in save's Apple Music half. The stub is the shared recording
// stub, so the test keeps a handle and reads the POSTs it saw.

/// A signed-in player showing two loaded song rows, over `stub`.
pub(in crate::ui::tests) fn signed_in_player_showing_songs(
    stub: StubTransport,
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(2)));
    player.current_view = CurrentView::Songs;
    (player, stub)
}

/// Rolls `player` up into window-shade mode with its pre-shade size known, so
/// a toggle message sent from the shaded window has a size to restore to.
pub(in crate::ui::tests) fn shade_with_known_size(player: &mut WinampPlayer) {
    player.shaded = true;
    player.unshaded_size = Some(iced::Size::new(800.0, 600.0));
}

/// A fresh player with a resolved window id — the precondition the title-bar
/// action and window-shade tests need before driving a message, since
/// [`test_player`] leaves `window_id` as `None`. The id is unique per call,
/// matching the one the main window's `iced::window::open` task resolves at
/// boot.
pub(in crate::ui::tests) fn player_with_window_id() -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.window_id = Some(iced::window::Id::unique());
    (player, state)
}

/// A signed-in player showing the saved list `name`'s songs over `stub`: the
/// list stores `ids` and records remote playlist `remote_id`, the showing rows
/// are `Song` `song-0`, `song-1`, … in stored order, and `saved` is the row to
/// select before the Delete.
pub(in crate::ui::tests) fn signed_in_player_showing_a_saved_lists_songs(
    stub: StubTransport,
    name: &str,
    ids: &[&str],
    remote_id: &str,
    saved: usize,
) -> (WinampPlayer, StubTransport) {
    let (mut player, _state, stub) = signed_in_player_with(stub);
    player.saved_playlists = vec![saved_playlist(name, ids)];
    player.saved_playlist_remotes = remotes(&[(name, remote_id)]);
    player.songs_origin = SongsOrigin::UserPlaylist(name.to_string());
    player.current_view = CurrentView::Songs;
    let _ = update(&mut player, Message::SongsLoaded(numbered_songs(ids.len())));
    let epoch = player.songs.epoch;
    let _ = update(
        &mut player,
        Message::SelectRow {
            epoch,
            index: saved,
        },
    );
    (player, stub)
}

/// Attaches a fresh in-memory [`MemorySettingsStore`] to `player` and returns
/// it, so the test can read back what the player saved via `snapshots()`.
pub(in crate::ui::tests) fn attach_settings_store(
    player: &mut WinampPlayer,
) -> MemorySettingsStore {
    let store = MemorySettingsStore::default();
    player.settings_store = Some(Box::new(store.clone()));
    store
}

/// Signs `service` in with the shared stub session: the authorize stub hands
/// back [`sign_in_session`] and ignores the token, so the service stores the
/// session exactly as a completed browser sign-in would.
pub(in crate::ui::tests) fn sign_in_service(service: &AppleMusicService) {
    service
        .authenticate_with("dev-token", &|_| Ok(sign_in_session()))
        .expect("the stub sign-in must store its session");
}

/// A player whose flat All Songs or Recently Played list shows two loaded
/// rows under that view — the shape the `Save list` button and the OPTIONS
/// menu's `Export list...` row act on there.
pub(in crate::ui::tests) fn player_showing_flat_songs(
    view: &CurrentView,
) -> (WinampPlayer, Arc<Mutex<AppState>>) {
    let (mut player, state) = test_player();
    player.current_view = match view {
        CurrentView::AllSongs => CurrentView::AllSongs,
        CurrentView::RecentlyPlayed => CurrentView::RecentlyPlayed,
        other => panic!("{other:?} is not a flat song list"),
    };
    let _ = update(
        &mut player,
        match view {
            CurrentView::AllSongs => Message::AllSongsLoaded(numbered_songs(2)),
            CurrentView::RecentlyPlayed => Message::RecentlyPlayedLoaded(numbered_songs(2)),
            other => panic!("{other:?} is not a flat song list"),
        },
    );
    (player, state)
}

/// A signed-in player with `stub` as its REST transport, plus the handle.
pub(in crate::ui::tests) fn signed_in_player_with(
    stub: StubTransport,
) -> (WinampPlayer, Arc<Mutex<AppState>>, StubTransport) {
    let state = Arc::new(Mutex::new(AppState::default()));
    let service = AppleMusicService::with_transport(state.clone(), Box::new(stub.clone()));
    sign_in_service(&service);
    (WinampPlayer::new(state.clone(), service), state, stub)
}
