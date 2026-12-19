//! The recording `WorkerPlayer` fake and the factories that build it for
//! the worker's command-loop tests.

use super::*;

/// A distinctive spectrum for the recording player's query tests: one
/// nonzero band, so a reply can be compared without float rounding.
pub(in crate::audio::tests) fn test_spectrum() -> Spectrum {
    let mut bands = [0.0; BAND_COUNT];
    bands[4] = 0.75;
    Spectrum {
        bands,
        ..Spectrum::default()
    }
}

/// A recording [`WorkerPlayer`] for the command-loop tests: it records the
/// previews appended, the calls made and their order, the pause/resume
/// calls, and whether it was stopped, and remembers its gain. Its position
/// starts at 42 seconds and moves by every recorded seek, so a test can pin
/// that a seek reaches the next position query.
#[derive(Clone)]
pub(in crate::audio::tests) struct RecordingPlayer {
    pub(in crate::audio::tests) appended: Arc<AtomicUsize>,
    pub(in crate::audio::tests) calls: Arc<Mutex<Vec<&'static str>>>,
    pub(in crate::audio::tests) paused: Arc<AtomicUsize>,
    pub(in crate::audio::tests) resumed: Arc<AtomicUsize>,
    pub(in crate::audio::tests) stopped: Arc<AtomicBool>,
    pub(in crate::audio::tests) volume: Arc<Mutex<f32>>,
    pub(in crate::audio::tests) balance: Arc<Mutex<f32>>,
    pub(in crate::audio::tests) seeks: Arc<Mutex<Vec<i64>>>,
    pub(in crate::audio::tests) absolute_seeks: Arc<Mutex<Vec<Duration>>>,
    pub(in crate::audio::tests) position: Arc<Mutex<Duration>>,
    duration: Arc<Mutex<Option<Duration>>>,
    spectrum: Arc<Mutex<Option<Spectrum>>>,
    pub(in crate::audio::tests) finished: Arc<AtomicBool>,
    pub(in crate::audio::tests) equalizer: Arc<Mutex<EqSnapshot>>,
}

impl Default for RecordingPlayer {
    fn default() -> Self {
        Self {
            appended: Arc::default(),
            calls: Arc::default(),
            paused: Arc::default(),
            resumed: Arc::default(),
            stopped: Arc::default(),
            volume: Arc::default(),
            balance: Arc::default(),
            seeks: Arc::default(),
            absolute_seeks: Arc::default(),
            position: Arc::new(Mutex::new(Duration::from_secs(42))),
            duration: Arc::new(Mutex::new(Some(Duration::from_secs(30)))),
            spectrum: Arc::new(Mutex::new(Some(test_spectrum()))),
            finished: Arc::default(),
            equalizer: Arc::default(),
        }
    }
}

impl WorkerPlayer for RecordingPlayer {
    type Preview = ();

    fn set_volume(&self, volume: f32) {
        self.calls.lock().unwrap().push("volume");
        *self.volume.lock().unwrap() = volume;
    }

    fn set_balance(&self, balance: f32) {
        *self.balance.lock().unwrap() = balance;
    }

    fn seek_by(&self, offset_secs: i64) {
        self.seeks.lock().unwrap().push(offset_secs);
        let mut position = self.position.lock().unwrap();
        *position = seek_target(*position, offset_secs);
    }

    fn seek_to(&self, position: Duration) {
        self.absolute_seeks.lock().unwrap().push(position);
        *self.position.lock().unwrap() = position;
    }

    fn position(&self) -> Duration {
        *self.position.lock().unwrap()
    }

    fn duration(&self) -> Option<Duration> {
        *self.duration.lock().unwrap()
    }

    fn playback_format(&self) -> Option<PlaybackFormat> {
        Some(PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 2,
            bitrate_kbps: Some(256),
        })
    }

    fn spectrum(&self) -> Option<Spectrum> {
        *self.spectrum.lock().unwrap()
    }

    fn is_finished(&self) -> bool {
        self.finished.load(Ordering::SeqCst)
    }

    fn set_equalizer(&self, equalizer: EqSnapshot) {
        *self.equalizer.lock().unwrap() = equalizer;
    }

    fn append(&self, _preview: ()) {
        self.calls.lock().unwrap().push("append");
        self.appended.fetch_add(1, Ordering::SeqCst);
    }

    fn pause(&self) {
        self.calls.lock().unwrap().push("pause");
        self.paused.fetch_add(1, Ordering::SeqCst);
    }

    fn play(&self) {
        self.calls.lock().unwrap().push("resume");
        self.resumed.fetch_add(1, Ordering::SeqCst);
    }

    fn stop(&self) {
        self.calls.lock().unwrap().push("stop");
        self.stopped.store(true, Ordering::SeqCst);
    }
}

/// Builds the recording player factory the [`serve_commands`] tests drive:
/// every call records the fresh [`RecordingPlayer`] it returns in creation
/// order, so a test can assert which players the loop installed and what
/// happened to them. Returns the shared recording list alongside the
/// factory to pass to [`serve_commands`].
///
/// `queue_on_first` is sent through `sender` from the factory's first call,
/// once the first player is recorded. A test queues a later selection this
/// way so it is not already waiting when the loop drains the channel after
/// a download: an already-queued selection would supersede the preview the
/// test means to replace, coalescing the two commands into one.
pub(in crate::audio::tests) fn recording_players(
    sender: &Sender<Command>,
    queue_on_first: Command,
) -> (
    Arc<Mutex<Vec<RecordingPlayer>>>,
    impl Fn() -> RecordingPlayer + use<>,
) {
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let queued = Arc::new(Mutex::new(Some((sender.clone(), queue_on_first))));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some((sender, command)) = queued.lock().unwrap().take() {
            sender.send(command).unwrap();
        }
        player
    };
    (players, create_player)
}

/// Builds the recording player factory for tests that queue no command from
/// inside the factory: every call records the fresh [`RecordingPlayer`] it
/// returns in creation order, so a test can assert what happened to it.
/// Returns the shared recording list alongside the factory to pass to
/// [`serve_commands`].
///
/// Unlike [`recording_players`], the factory holds no sender clone, so the
/// test can drop its own sender and let the worker loop end.
pub(in crate::audio::tests) fn recording_players_without_queue() -> (
    Arc<Mutex<Vec<RecordingPlayer>>>,
    impl Fn() -> RecordingPlayer + use<>,
) {
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        player
    };
    (players, create_player)
}

/// The device-named recording factory's closure type: takes the device name
/// the command loop passes and returns a fresh [`RecordingPlayer`], never
/// failing the open.
type DevicePlayerFactory = Box<dyn Fn(Option<&str>) -> Result<RecordingPlayer, String> + Send>;

/// Builds the device-named recording player factory for the tests that call
/// [`run_commands`] or [`run_commands_with`] directly and never fail an
/// open: every call records the fresh [`RecordingPlayer`] it returns in
/// creation order, so a test can assert what happened to it. Returns the
/// shared recording list alongside the factory.
///
/// Unlike [`recording_players_without_queue`], the factory takes the device
/// name the command loop passes and returns
/// `Result<RecordingPlayer, String>`, so it drives the device-opening path;
/// it never fails.
pub(in crate::audio::tests) fn recording_result_players()
-> (Arc<Mutex<Vec<RecordingPlayer>>>, DevicePlayerFactory) {
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = Box::new(
        move |_device: Option<&str>| -> Result<RecordingPlayer, String> {
            let player = RecordingPlayer::default();
            recorded.lock().unwrap().push(player.clone());
            Ok(player)
        },
    );
    (players, create_player)
}

/// Runs one [`serve_commands`] loop whose first preview download (for
/// `"first"`) queues `supersede` from inside the fetch, so the command
/// lands while that download is still in flight. Returns the players the
/// loop installed, in creation order, and the URLs whose downloads ran.
///
/// The queued command is sent from inside the fetch, and its sender clone
/// is dropped with the send, so the channel closes and the worker loop
/// ends. The two supersession tests share this setup; only the command
/// (a newer Play or a Stop) and their assertions differ.
pub(in crate::audio::tests) fn run_with_superseding_command(
    supersede: Command,
) -> (Vec<RecordingPlayer>, Vec<String>) {
    let (sender, receiver) = mpsc::channel();
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (players, create_player) = recording_players_without_queue();
    let queued = Arc::new(Mutex::new(Some((sender.clone(), supersede))));
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "first"
            && let Some((sender, command)) = queued.lock().unwrap().take()
        {
            sender.send(command).unwrap();
        }
        Ok(())
    };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap().clone();
    let fetched = fetched.lock().unwrap().clone();
    (players, fetched)
}
