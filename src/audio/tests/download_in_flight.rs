//! What the worker serves while a Play's preview download is still in
//! flight: the commands that arrive mid-download, and the player queries
//! held until it settles, including the quit case.

use super::*;

// The UI may quit while a committed Play is still downloading, closing the
// command sender. That download was already promised to the user, so it must
// still install and answer the player query waiting behind it before the
// worker stops, rather than being abandoned at the disconnect.
#[test]
fn a_play_download_that_lands_after_the_sender_closes_still_installs_and_answers_the_query() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("A must install before B's download starts");

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");
    let (position, position_replies) = mpsc::channel();
    sender.send(Command::Position(position)).unwrap();
    drop(sender);
    // Give the worker a moment to see the disconnect while B still downloads:
    // a worker that stopped there would leave this query unanswered.
    std::thread::sleep(Duration::from_millis(20));

    release_download.send(()).unwrap();
    assert_eq!(
        position_replies.recv_timeout(Duration::from_secs(5)),
        Ok(Some(Duration::from_secs(42))),
        "a download committed before the sender closed must still install and answer the deferred query"
    );
    worker.join().unwrap();

    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        2,
        "B's preview must install after the sender has closed"
    );
}

// The UI polls the player every tick while a selection downloads, so a
// download that never settles must not leave one deferred query per poll. The
// deferred-query queue is capped: past it, the oldest query is dropped because
// its caller has already timed out, while the newest stay waiting for the
// download. The device enumeration parks the worker once every query is
// deferred, so the dropped replies' disconnected senders are observable
// before the download is released.
#[test]
fn deferred_player_queries_are_capped_while_a_download_never_settles() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let create_player = move |_device: Option<&str>| Ok::<_, String>(create_player());
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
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
    let (a_reply, a_replies) = mpsc::channel();
    sender.send(Command::Position(a_reply)).unwrap();
    assert_eq!(
        a_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(42)),
        "A must install before B's download starts"
    );

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");

    let mut replies = Vec::new();
    for _ in 0..72 {
        let (reply, receiver) = mpsc::channel();
        sender.send(Command::Position(reply)).unwrap();
        replies.push(receiver);
    }
    let (devices_reply, devices_replies) = mpsc::channel();
    sender.send(Command::OutputDevices(devices_reply)).unwrap();
    enumerations
        .recv_timeout(Duration::from_secs(5))
        .expect("the worker must reach the device enumeration after the queries");

    let waiting = replies
        .iter()
        .filter(|reply| matches!(reply.try_recv(), Err(mpsc::TryRecvError::Empty)))
        .count();
    let dropped = replies
        .iter()
        .filter(|reply| matches!(reply.try_recv(), Err(mpsc::TryRecvError::Disconnected)))
        .count();
    assert_eq!(
        waiting, 64,
        "the deferred-query queue must keep its newest 64 queries, not every poll"
    );
    assert_eq!(
        dropped, 8,
        "the queries past the cap must be dropped rather than queued"
    );

    release_download.send(()).unwrap();
    release_enumeration.send(()).unwrap();
    let newest = replies.last().expect("at least one query");
    assert_eq!(
        newest.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(42)),
        "the newest query must still be answered once the download settles"
    );
    assert_eq!(
        devices_replies
            .recv_timeout(Duration::from_secs(5))
            .unwrap(),
        Ok(Vec::new()),
        "the enumeration answer reaches its caller"
    );

    drop(sender);
    worker.join().unwrap();
    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "B must install after the retained query");
}

// A Stop sent while a Play download is in flight must take effect at once:
// stop the sounding player and cancel the download instead of waiting out up
// to PREVIEW_TIMEOUT (30s) on a stalled CDN.
#[test]
fn a_stop_is_served_during_a_play_download() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        player
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("A must install before B's download starts");

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");
    sender.send(Command::Stop).unwrap();

    let stopped = || players.lock().unwrap()[0].stopped.load(Ordering::SeqCst);
    let deadline = Instant::now() + Duration::from_secs(2);
    while !stopped() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        stopped(),
        "Stop must stop the sounding player while B's download is still in flight"
    );

    release_download.send(()).unwrap();
    drop(sender);
    worker.join().unwrap();
    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "B's download started but its preview must be dropped"
    );
    assert_eq!(
        players.lock().unwrap().len(),
        1,
        "the stopped download must not install a player"
    );
}

// A device switch sent while a Play download is in flight must install the
// new sink without restarting the old URL: the pending selection installs on
// that sink when its download lands, so a restart of the old URL would drop
// the pending download and play the wrong track. This pins the
// `pending_play.is_some()` guard in `Command::SetDevice`, named in
// docs/invariants.md's Play download and Output device sections.
#[test]
fn a_device_switch_during_a_play_download_keeps_the_pending_selection() {
    let (sender, receiver) = mpsc::channel();
    let (players, record_player) = recording_players_without_queue();
    let opened: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&opened);
    let create_player = move |name: Option<&str>| -> Result<RecordingPlayer, String> {
        recorded.lock().unwrap().push(name.map(str::to_string));
        Ok(record_player())
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("A must install before B's download starts");

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");
    let (device_reply, device_replies) = mpsc::channel();
    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    assert_eq!(
        device_replies
            .recv_timeout(Duration::from_secs(5))
            .expect("the switch must answer while B's download is still held"),
        Ok(()),
        "the new sink is installed before the pending selection lands"
    );

    release_download.send(()).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "the switch must not restart the old URL while the pending selection downloads"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        3,
        "the switch opens the new sink and B installs one fresh player on it"
    );
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the old sink's player must be stopped by the switch"
    );
    assert_eq!(
        players[2].appended.load(Ordering::SeqCst),
        1,
        "the pending selection must install its preview on the new sink"
    );
    assert_eq!(
        opened.lock().unwrap().as_slice(),
        [
            None,
            Some("Speakers".to_string()),
            Some("Speakers".to_string())
        ],
        "A opens the default; the switch and B's install open the named device"
    );
}

// A Play that arrives while a player query is already waiting for the
// pending selection must be held behind that query: the query describes the
// selection downloading now, so the download finishes and the query is
// answered against it before the newer selection starts. This pins the
// `pending_play.is_some() && deferred.iter().any(observes_player)` hold in
// `Command::Play`, named in docs/invariants.md's Play download section;
// without it the newer selection drops the pending download, so its player
// never installs and the query answers against the newer player instead.
#[test]
fn a_play_behind_a_deferred_query_waits_for_the_pending_download() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    // Give each installed player a position of its own, so the deferred
    // query's reply says which player answered it.
    let next_position = Arc::new(Mutex::new(10_u64));
    let create_player = move || {
        let player = RecordingPlayer::default();
        *player.position.lock().unwrap() = Duration::from_secs(*next_position.lock().unwrap());
        *next_position.lock().unwrap() += 1;
        recorded.lock().unwrap().push(player.clone());
        player
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (a_reply, a_replies) = mpsc::channel();
    sender.send(Command::Position(a_reply)).unwrap();
    assert_eq!(
        a_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(10)),
        "A must install before B's download starts"
    );

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");

    // The query waits for B's player, and C arrives behind it: C must not
    // cancel B's download, or the query would answer against C.
    let (b_reply, b_replies) = mpsc::channel();
    sender.send(Command::Position(b_reply)).unwrap();
    sender.send(Command::Play("C".to_string())).unwrap();

    release_download.send(()).unwrap();
    assert_eq!(
        b_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(11)),
        "the deferred query must be answered against the pending B player"
    );

    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B", "C"],
        "both committed selections download once"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        3,
        "B installs despite C waiting, then C installs a fresh player"
    );
    assert_eq!(
        players[1].appended.load(Ordering::SeqCst),
        1,
        "B's downloaded preview must be appended to its player"
    );
    assert_eq!(
        players[2].appended.load(Ordering::SeqCst),
        1,
        "C must start only after B's query is answered"
    );
}

// The test above can read C before B's download settles and hold it behind
// the query. This one keeps C in the channel until the settle drains it: the
// worker is parked inside a device enumeration (which is not a player query)
// while B's download is released and C is sent. The deferred query must still
// be answered against B, and C must start only after it.
#[test]
fn a_play_drained_when_the_download_settles_still_waits_for_the_deferred_query() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let next_position = Arc::new(Mutex::new(10_u64));
    let create_player = move |_device: Option<&str>| {
        let player = RecordingPlayer::default();
        *player.position.lock().unwrap() = Duration::from_secs(*next_position.lock().unwrap());
        *next_position.lock().unwrap() += 1;
        recorded.lock().unwrap().push(player.clone());
        Ok::<RecordingPlayer, String>(player)
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
    // Park the worker in a command that is served during a download but is
    // not a player query, so C can be sent while it is guaranteed unread.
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
    let (a_reply, a_replies) = mpsc::channel();
    sender.send(Command::Position(a_reply)).unwrap();
    assert_eq!(
        a_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(10)),
        "A must install before B's download starts"
    );

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");

    let (b_reply, b_replies) = mpsc::channel();
    sender.send(Command::Position(b_reply)).unwrap();
    let (devices_reply, devices_replies) = mpsc::channel();
    sender.send(Command::OutputDevices(devices_reply)).unwrap();
    enumerations
        .recv_timeout(Duration::from_secs(5))
        .expect("the worker must reach the device enumeration");

    // The worker is blocked in the enumeration, so C stays in the channel
    // until the settle after B's download finishes drains it.
    release_download.send(()).unwrap();
    sender.send(Command::Play("C".to_string())).unwrap();
    release_enumeration.send(()).unwrap();

    assert_eq!(
        b_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(11)),
        "the deferred query must be answered against the pending B player"
    );
    assert_eq!(
        devices_replies
            .recv_timeout(Duration::from_secs(5))
            .unwrap(),
        Ok(Vec::new()),
        "the enumeration answer reaches its caller"
    );

    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B", "C"],
        "both committed selections download once"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        3,
        "B installs despite the drained C, then C installs a fresh player"
    );
    assert_eq!(
        players[1].appended.load(Ordering::SeqCst),
        1,
        "B's downloaded preview must be appended to its player"
    );
    assert_eq!(
        players[2].appended.load(Ordering::SeqCst),
        1,
        "C must start only after B's query is answered"
    );
}

// The supersession check also names `Command::Stop` unconditionally: a Stop
// drained while a player query waits for the pending selection must still
// supersede it. The waiting query then answers the stopped state and the
// downloaded preview never installs. Without the Stop arm, the drained Stop
// would install B and answer the query with B's position (Some(11)) before
// stopping it, so these assertions pin the stopped answer, not just the
// eventual stop.
#[test]
fn a_stop_drained_when_the_download_settles_drops_the_preview_and_answers_the_query_stopped() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let next_position = Arc::new(Mutex::new(10_u64));
    let create_player = move |_device: Option<&str>| {
        let player = RecordingPlayer::default();
        *player.position.lock().unwrap() = Duration::from_secs(*next_position.lock().unwrap());
        *next_position.lock().unwrap() += 1;
        recorded.lock().unwrap().push(player.clone());
        Ok::<RecordingPlayer, String>(player)
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let (download_started, starts) = mpsc::channel();
    let (release_download, releases) = mpsc::channel::<()>();
    let download_started = Arc::new(Mutex::new(download_started));
    let releases = Arc::new(Mutex::new(releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        if url == "B" {
            let _ = download_started.lock().unwrap().send(());
            let _ = releases.lock().unwrap().recv();
        }
        Ok(())
    };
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
    let (a_reply, a_replies) = mpsc::channel();
    sender.send(Command::Position(a_reply)).unwrap();
    assert_eq!(
        a_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        Some(Duration::from_secs(10)),
        "A must install before B's download starts"
    );

    sender.send(Command::Play("B".to_string())).unwrap();
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("B's download must start");

    let (b_reply, b_replies) = mpsc::channel();
    sender.send(Command::Position(b_reply)).unwrap();
    let (devices_reply, devices_replies) = mpsc::channel();
    sender.send(Command::OutputDevices(devices_reply)).unwrap();
    enumerations
        .recv_timeout(Duration::from_secs(5))
        .expect("the worker must reach the device enumeration");

    // The worker is blocked in the enumeration while B's download finishes
    // and the Stop lands, so both wait for the settle that follows. The pause
    // lets B's helper thread put its result on the pending channel first.
    release_download.send(()).unwrap();
    std::thread::sleep(Duration::from_millis(100));
    sender.send(Command::Stop).unwrap();
    release_enumeration.send(()).unwrap();

    assert_eq!(
        b_replies.recv_timeout(Duration::from_secs(5)).unwrap(),
        None,
        "the waiting query must answer the stopped state"
    );
    assert_eq!(
        devices_replies
            .recv_timeout(Duration::from_secs(5))
            .unwrap(),
        Ok(Vec::new()),
        "the enumeration answer reaches its caller"
    );

    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "only the committed selections download"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "B's downloaded preview must not install a player"
    );
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the Stop must silence A"
    );
}
