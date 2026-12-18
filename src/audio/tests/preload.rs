//! The worker's held preload: its gapless and swap installs, the plays and
//! Stops that drop it, the commands served while it downloads, and its
//! failure paths.

use super::*;

// A gapless advance installs the held preload by appending it to the live
// player whose preview has drained, so the successor must reach the same
// player without a second download, without a Stop, and without a fresh
// player. The worker runs on its own thread so the test can hold its sends
// until the preload is held (see the `Position` sync point below).
#[test]
fn a_matching_preload_advances_gaplessly_without_a_stop_or_download() {
    let (sender, receiver) = mpsc::channel();
    let (players, fetched, worker) = spawn_recording_worker(receiver, true);

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "B is downloaded once, by the preload; the advance must not download it again"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "a gapless advance must not build a player"
    );
    assert_eq!(
        players[0].appended.load(Ordering::SeqCst),
        2,
        "the successor must be appended to the ended player"
    );
    assert_eq!(
        *players[0].calls.lock().unwrap(),
        vec!["volume", "append", "append", "resume"],
        "the append must not stop the live player, and must leave it playing"
    );
}

// The `Position` sync point the gapless tests rely on: a `Preload` deferred
// behind a play download, and a query drained at that download's settle.
// The loop serves `queued` ahead of `deferred`, so the settle must move the
// deferred commands ahead of the drained batch even when the deferred command
// is a `Preload` rather than a waiting query — otherwise the drained query is
// answered before the deferred `Preload` has started its own download, the
// sync point fires too early, and the advance re-downloads the URL the
// preload already fetched. The worker is parked in a device enumeration (a
// command served during a download that is not a player query), so the
// `Preload`'s deferral and the query's unread channel state are pinned by
// the FIFO channel and the enumeration signal, not by load timing: A's
// download is parked until the test releases it beside the enumeration
// release, so the settle's drain always finds the query.
#[test]
fn a_drained_query_waits_for_a_preload_deferred_behind_the_download() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move |_device: Option<&str>| -> Result<RecordingPlayer, String> {
        let player = RecordingPlayer::default();
        if recorded.lock().unwrap().is_empty() {
            player.finished.store(true, Ordering::SeqCst);
        }
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    // A's download stays parked until the test releases it, so the `Preload`
    // arriving beside it is served deferred while the download is in flight;
    // every fetch records its URL, so the log shows any second download of B.
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (a_started, a_starts) = mpsc::channel();
    let (release_a, releases_a) = mpsc::channel::<()>();
    let a_started = Arc::new(Mutex::new(a_started));
    let releases_a = Arc::new(Mutex::new(releases_a));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "A" {
            let _ = a_started.lock().unwrap().send(());
            let _ = releases_a.lock().unwrap().recv();
        }
        Ok(())
    };
    // Park the worker in the enumeration, so the `Preload` is guaranteed
    // deferred (it arrived in the FIFO channel before the enumeration was
    // served) and the query sent beside the release stays unread until the
    // settle drains it.
    let (enumeration_started, enumerations) = mpsc::channel();
    let (release_enumeration, enumeration_releases) = mpsc::channel::<()>();
    let enumeration_started = Arc::new(Mutex::new(enumeration_started));
    let enumeration_releases = Arc::new(Mutex::new(enumeration_releases));
    let enumerate = move || -> Result<Vec<String>, AppleMusicError> {
        let _ = enumeration_started.lock().unwrap().send(());
        let _ = enumeration_releases.lock().unwrap().recv();
        Ok(Vec::new())
    };
    let worker =
        std::thread::spawn(move || run_commands_with(receiver, create_player, fetch, enumerate));

    sender.send(Command::Play("A".to_string())).unwrap();
    a_starts
        .recv_timeout(Duration::from_secs(5))
        .expect("A's download must start");
    // The `Preload` arrives while A's download is in flight, so the worker
    // defers it; the enumeration is served next and parks the worker, which
    // proves the deferral happened (the FIFO channel delivered the `Preload`
    // before the enumeration).
    sender.send(Command::Preload("B".to_string())).unwrap();
    let (devices_reply, devices_replies) = mpsc::channel();
    sender.send(Command::OutputDevices(devices_reply)).unwrap();
    enumerations
        .recv_timeout(Duration::from_secs(5))
        .expect("the worker must reach the device enumeration");
    // The worker is parked in the enumeration: this query stays unread in the
    // channel until the settle after A's download drains it.
    let (position_reply, position_replies) = mpsc::channel();
    sender.send(Command::Position(position_reply)).unwrap();
    // Release the download and the enumeration together: the settle drains
    // the query into `queued` while the deferred `Preload` waits in
    // `deferred`, and the loop must serve the `Preload` first.
    release_a.send(()).unwrap();
    release_enumeration.send(()).unwrap();

    // The reply proves the worker served the query, and the settle's merge
    // served the deferred `Preload` before it, so B's download has started;
    // the fast recording fetch settles while the reply round-trip carries the
    // advance, so the advance below installs the held preview instead of
    // re-downloading B.
    position_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("the drained query must be answered");
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "B is downloaded once, by the deferred preload; an early query answer must not let the advance re-download it"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "the advance must install the held preview, not build a player"
    );
    assert_eq!(
        players[0].appended.load(Ordering::SeqCst),
        2,
        "the held preview must be appended to the ended player"
    );
    assert_eq!(
        *players[0].calls.lock().unwrap(),
        vec!["volume", "append", "append", "resume"],
        "the held preview must install gaplessly, without a stop"
    );
    assert_eq!(
        devices_replies
            .recv_timeout(Duration::from_secs(5))
            .unwrap(),
        Ok(Vec::new()),
        "the enumeration answer reaches its caller"
    );
}

// A selection issued while the previous preview is still playing — a
// mid-track Next — must not be appended behind the unfinished audio: the
// matched preload installs through the fresh-player swap instead, still
// without a download, so the switch stays immediate.
#[test]
fn a_matching_preload_still_swaps_players_while_the_previous_plays() {
    let (sender, receiver) = mpsc::channel();
    let (players, fetched, worker) = spawn_recording_worker(receiver, false);

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "B is downloaded once, by the preload"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        2,
        "a mid-track advance builds a fresh player"
    );
    assert_eq!(players[1].appended.load(Ordering::SeqCst), 1);
    assert_eq!(
        *players[1].volume.lock().unwrap(),
        1.0,
        "the swapped player must start at the remembered gain"
    );
}

// Two advances issued before the worker reaches the held preload — a user
// pressing Next twice — drop the preload unheard, and the newest selection
// downloads normally.
#[test]
fn a_preload_superseded_by_a_newer_queued_play_is_dropped() {
    let (sender, receiver) = mpsc::channel();
    // The factory queues the preload and both advances from inside the first
    // player's install — on the worker thread, inside the settle that
    // installs A, after its drain — so all three commands are waiting in
    // the channel before the loop resumes, and the drain for the first
    // advance always finds the newer one. Sending them from the test thread
    // cannot guarantee that: the worker picks the first advance up between
    // the test's two sends and fetches it, the race that made this test
    // fail intermittently under load (fetched == ["A", "B", "C", "B"]).
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let queued = Arc::new(Mutex::new(Some(sender.clone())));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some(sender) = queued.lock().unwrap().take() {
            sender.send(Command::Preload("B".to_string())).unwrap();
            sender.send(Command::Play("B".to_string())).unwrap();
            sender.send(Command::Play("C".to_string())).unwrap();
        }
        player
    };
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    // Park the preload's download until the test releases it, so the
    // advances are dropped while it is still in flight, as a real Next-Next
    // lands.
    let (started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let started = Arc::new(Mutex::new(started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };

    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));
    sender.send(Command::Play("A".to_string())).unwrap();
    drop(sender);
    // The preload's fetch has started — and logged its URL, which precedes
    // the signal — by the time this fires. The worker serves the preload
    // before the advances the factory queued beside it, so the supersession
    // decision for the first advance cannot run before then.
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("the preload download must start");
    worker.join().unwrap();
    // Release after the join: the worker has already dropped the parked
    // download's handle, so the parked thread's late result has nowhere to
    // land. The send hands off to the parked receiver, so it cannot block.
    release_download.send(()).unwrap();

    // The preload's and the newest advance's fetches run on independent
    // helper threads, so their log order is scheduling; what the test pins
    // is that each selection downloaded exactly once — no second B from the
    // superseded preload or the dropped advance.
    let mut fetched = fetched.lock().unwrap().clone();
    fetched.sort_unstable();
    assert_eq!(
        fetched,
        ["A", "B", "C"],
        "the superseded preload must be dropped and the newest advance must download normally"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        2,
        "B must not install from the dropped preload"
    );
}

// A held preload does not survive a `Play` of another URL: the successor the
// UI predicted is no longer next, so the actual selection downloads and the
// held preview is dropped (a later play of its URL downloads it again).
#[test]
fn a_preload_a_mismatched_play_supersedes_is_dropped() {
    let (sender, receiver) = mpsc::channel();
    let (players, fetched, worker) = spawn_recording_worker(receiver, false);

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    sender.send(Command::Play("Z".to_string())).unwrap();
    // The reply the worker sends for this query proves Z was processed, so
    // Play(B) cannot be queued behind it and supersede Z.
    wait_for_preload(&sender);
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B", "Z", "B"],
        "the mismatched play must download normally and the second B must download again"
    );
    assert_eq!(players.lock().unwrap().len(), 3);
}

// A held preload does not survive a Stop either: the next play downloads its
// own preview normally instead of installing the stale one.
#[test]
fn a_stop_drops_a_held_preload() {
    let (sender, receiver) = mpsc::channel();
    let (players, fetched, worker) = spawn_recording_worker(receiver, false);

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    sender.send(Command::Stop).unwrap();
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B", "B"],
        "the play after the stop must download normally"
    );
    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2);
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the stop must still stop the previous player"
    );
}

// A preload download runs on a helper thread, so it cannot hold back the
// transport: a Stop, a Pause, and a volume change issued while a stalled
// preload is still downloading must reach the audible player at once. They
// would otherwise wait out the download's whole bound (30s on a stalled CDN),
// leaving the old preview sounding after the UI already shows it stopped.
#[test]
fn a_stop_a_pause_and_a_volume_change_are_served_during_a_preload_download() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        player
    };
    // The preload's download stays parked inside `fetch` until the test
    // releases it, so every command after it is issued mid-download.
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        if url == "preloaded" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    // The reply proves the Play installed before the preload is sent; this
    // query arrives with no preload pending, so it is answered at once.
    let (position_reply, position_replies) = mpsc::channel();
    sender.send(Command::Position(position_reply)).unwrap();
    position_replies.recv().unwrap();

    sender
        .send(Command::Preload("preloaded".to_string()))
        .unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("the preload download must start");

    sender.send(Command::SetVolume(0.25)).unwrap();
    sender.send(Command::Pause).unwrap();
    sender.send(Command::Stop).unwrap();

    // A query would be held behind the pending download, so the recording
    // player is the observation point: wait for the controls to reach it.
    let applied = || {
        let players = players.lock().unwrap();
        *players[0].volume.lock().unwrap() == 0.25
            && players[0].paused.load(Ordering::SeqCst) == 1
            && players[0].stopped.load(Ordering::SeqCst)
    };
    let deadline = Instant::now() + Duration::from_secs(2);
    while !applied() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        applied(),
        "the volume change, pause, and stop must reach the player while the preload downloads"
    );

    release_download.send(()).unwrap();
    drop(sender);
    worker.join().unwrap();
}

// A failed preload download is logged and dropped, and a later play of the
// same URL downloads normally instead of expecting a held preview.
#[test]
fn a_failed_preload_is_dropped_and_the_next_play_downloads_normally() {
    let (sender, receiver) = mpsc::channel();
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (players, create_player) = recording_players_without_queue();
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if seen.lock().unwrap().len() == 1 {
            Err(AppleMusicError::new("the preview download failed"))
        } else {
            Ok(())
        }
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    sender.send(Command::Play("B".to_string())).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["B", "B"],
        "the play after a failed preload must download normally"
    );
    assert_eq!(players.lock().unwrap().len(), 1);
}

// A preloaded advance installed through the fresh-player swap can fail to
// open the output device. The committed selection then has no player, so the
// worker must treat it like a failed download — stop the old player, forget
// the URL, and report the selection as ended — instead of answering the
// finished query `None` forever and leaving the UI stalled on a track that
// never plays.
#[test]
fn a_failed_preload_install_reports_the_selection_as_ended() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let creations = Arc::new(AtomicUsize::new(0));
    let opened = Arc::clone(&creations);
    let create_player = move |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        if opened.fetch_add(1, Ordering::SeqCst) > 0 {
            return Err("opening the output device failed".to_string());
        }
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));
    let (finished_reply, finished_replies) = mpsc::channel();

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    wait_for_preload(&sender);
    // The swap to B builds a fresh player, whose device open fails.
    sender.send(Command::Play("B".to_string())).unwrap();
    sender.send(Command::Finished(finished_reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "only A's player could be opened");
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "a failed install must stop the previous player"
    );
    assert_eq!(
        finished_replies.recv().unwrap(),
        Some(true),
        "the committed selection must report as ended so the UI advances"
    );
}

// Blocks until the worker has finished the preload's download and is holding
// it: a player query sent beside the preload is deferred while the preload is
// pending and answered once the download settles, so the reply's arrival is a
// deterministic sync point for the tests that continue sending after the hold.
fn wait_for_preload(sender: &Sender<Command>) {
    let (reply, replies) = mpsc::channel();
    sender.send(Command::Position(reply)).unwrap();
    replies.recv().unwrap();
}

// What [`spawn_recording_worker`] hands back: the factory's recorded players
// in creation order, the URLs its fetch downloaded, and the worker's join
// handle.
type RecordedWorker = (
    Arc<Mutex<Vec<RecordingPlayer>>>,
    Arc<Mutex<Vec<String>>>,
    std::thread::JoinHandle<()>,
);

// Starts `serve_commands` on its own thread over a recording factory whose
// players are recorded in creation order (the first one reporting finished
// when `first_finished` holds, so the gapless tests have an ended player) and
// a fetch that logs every URL it downloaded. Returns the recorded players,
// the fetched URLs, and the worker's join handle.
fn spawn_recording_worker(
    receiver: mpsc::Receiver<Command>,
    first_finished: bool,
) -> RecordedWorker {
    let (fetched, fetch) = recording_fetch();
    let players = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        if first_finished && recorded.lock().unwrap().is_empty() {
            player.finished.store(true, Ordering::SeqCst);
        }
        recorded.lock().unwrap().push(player.clone());
        player
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));
    (players, fetched, worker)
}
