//! The worker's device switch and restart, its bounded device enumeration
//! and open seam, and the errors each reports.

use super::*;

#[test]
fn set_device_reopens_the_named_device_and_restarts_the_current_preview() {
    let (sender, receiver) = mpsc::channel();
    let opened: Arc<Mutex<Vec<Option<String>>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&opened);
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let installed = Arc::clone(&players);
    let create_player = move |name: Option<&str>| -> Result<RecordingPlayer, String> {
        recorded.lock().unwrap().push(name.map(str::to_string));
        let player = RecordingPlayer::default();
        installed.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };

    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("A must install before the device switch restarts it");
    let (first_reply, first_replies) = mpsc::channel();
    sender
        .send(Command::SetDevice("Speakers".to_string(), first_reply))
        .unwrap();
    // Picking the device already selected changes nothing.
    let (second_reply, second_replies) = mpsc::channel();
    sender
        .send(Command::SetDevice("Speakers".to_string(), second_reply))
        .unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(first_replies.recv().unwrap(), Ok(()));
    assert_eq!(
        second_replies.recv().unwrap(),
        Ok(()),
        "picking the current device must still answer its reply"
    );

    assert_eq!(
        opened.lock().unwrap().as_slice(),
        [
            None,
            Some("Speakers".to_string()),
            Some("Speakers".to_string())
        ],
        "the initial play opens the default, and the switch opens the named device and restarts through it"
    );
    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "A"],
        "the current preview must be re-fetched once on the new device"
    );
    let players = players.lock().unwrap();
    assert_eq!(players.len(), 3, "the restart installs a fresh player");
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the previous device's player must be stopped"
    );
    assert_eq!(players[2].appended.load(Ordering::SeqCst), 1);
}

#[test]
fn a_refused_device_keeps_the_current_player_playing() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move |name: Option<&str>| -> Result<RecordingPlayer, String> {
        if name == Some("Broken") {
            return Err("no output device named \"Broken\"".to_string());
        }
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };

    sender.send(Command::Play("A".to_string())).unwrap();
    let (reply, replies) = mpsc::channel();
    sender
        .send(Command::SetDevice("Broken".to_string(), reply))
        .unwrap();
    drop(sender);
    run_commands(receiver, create_player, fetch);

    assert_eq!(
        replies.recv().unwrap(),
        Err("no output device named \"Broken\"".to_string()),
        "a refused device must report the open error to the caller"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "a refused device must not install a player"
    );
    assert!(
        !players[0].stopped.load(Ordering::SeqCst),
        "the current device must keep playing"
    );
    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A"],
        "a refused device must not restart the preview"
    );
}

// A device switch re-fetches the loaded preview through the normal play path.
// If that re-download fails, the committed selection has no player; the worker
// must count it like a failed Play, so the finished query reports the selection
// as ended and the UI advances instead of waiting on a track that never plays.
#[test]
fn a_device_switch_whose_preview_redownload_fails_reports_the_selection_as_ended() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetches = Arc::new(AtomicUsize::new(0));
    let fetch = move |_url: &str| -> Result<(), AppleMusicError> {
        if fetches.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    };
    let (device_reply, device_replies) = mpsc::channel();
    let (finished_reply, finished_replies) = mpsc::channel();

    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));

    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("A must install before the device switch restarts it");
    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    sender.send(Command::Finished(finished_reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(device_replies.recv().unwrap(), Ok(()));
    assert_eq!(
        finished_replies.recv().unwrap(),
        Some(true),
        "the failed restart must report the committed selection as ended"
    );
    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "the switch opens a fresh player");
    assert!(
        players[1].stopped.load(Ordering::SeqCst),
        "the failed restart must drop the fresh player"
    );
}

// The Preferences list asks the worker for the host's output-device names;
// the answer is whatever the enumeration seam returns, so a successful list
// reaches the waiting caller intact.
#[test]
fn the_worker_reports_the_device_list_its_enumeration_returns() {
    let (sender, receiver) = mpsc::channel();
    let create_player = |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        panic!("listing devices must not create a player");
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let enumerate = || Ok(vec!["Speakers".to_string(), "Headphones".to_string()]);
    let (reply, replies) = mpsc::channel();

    sender.send(Command::OutputDevices(reply)).unwrap();
    drop(sender);
    run_commands_with(receiver, create_player, fetch, enumerate);

    assert_eq!(
        replies.recv().unwrap(),
        Ok(vec!["Speakers".to_string(), "Headphones".to_string()])
    );
}

// The platform enumeration can wedge in the audio daemon. It must be bounded
// on its own helper thread, not waited on by the worker, or every later Play,
// Stop, and query would queue behind the hang. The query behind the hung
// enumeration is still answered, and the enumeration itself reports a timeout.
#[test]
fn a_hung_device_enumeration_does_not_wedge_the_worker() {
    let (sender, receiver) = mpsc::channel();
    let create_player = |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        panic!("neither command should create a player");
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let enumerate = || {
        super::super::player::device::output_device_names_within(
            Duration::from_millis(20),
            || {
                std::thread::sleep(Duration::from_millis(200));
                Ok(vec!["Speakers".to_string()])
            },
            |work| {
                std::thread::Builder::new()
                    .name("nostalgia-device-list-test".to_string())
                    .spawn(work)
                    .map(|_| ())
            },
        )
    };
    let (devices_reply, devices_replies) = mpsc::channel();
    let (position_reply, position_replies) = mpsc::channel();

    sender.send(Command::OutputDevices(devices_reply)).unwrap();
    sender.send(Command::Position(position_reply)).unwrap();
    drop(sender);
    run_commands_with(receiver, create_player, fetch, enumerate);

    assert_eq!(
        devices_replies.recv().unwrap(),
        Err("listing the output devices timed out after 20ms".to_string())
    );
    assert_eq!(
        position_replies.recv().unwrap(),
        None,
        "a command behind a hung enumeration must still be answered"
    );
}

// The named-device open talks to the same platform daemon as the enumeration,
// and an open that wedges would strand the single worker thread: every later
// Play, Stop, Pause, gain change, and query would queue behind it for the rest
// of the session. Production runs the open through `open_device_within` on a
// helper thread under the caller's bound; here a factory stands in for that
// production path with the platform call replaced by a hang. The SetDevice
// reply must name the timeout, and the commands queued behind it must still
// run: the Play installs a player, so the Position after it answers from that
// player instead of `None`.
#[test]
fn a_hung_device_open_does_not_wedge_the_worker() {
    let (sender, receiver) = mpsc::channel();
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let create_player = |name: Option<&str>| -> Result<RecordingPlayer, String> {
        let Some(name) = name else {
            return Ok(RecordingPlayer::default());
        };
        super::super::player::device::open_device_within(
            Duration::from_millis(20),
            Some(name),
            || {
                std::thread::sleep(Duration::from_millis(200));
                Ok("sink".to_string())
            },
            |work| {
                std::thread::Builder::new()
                    .name("nostalgia-device-open-test".to_string())
                    .spawn(work)
                    .map(|_| ())
            },
        )?;
        Err("the hung open should have reported its timeout".to_string())
    };
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };
    let (device_reply, device_replies) = mpsc::channel();
    let (position_reply, position_replies) = mpsc::channel();

    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    sender.send(Command::Play("first".to_string())).unwrap();
    sender.send(Command::Position(position_reply)).unwrap();
    drop(sender);
    run_commands_with(receiver, create_player, fetch, || Ok(Vec::new()));

    assert_eq!(
        device_replies.recv().unwrap(),
        Err("opening output device \"Speakers\" timed out after 20ms".to_string())
    );
    assert_eq!(
        fetched.lock().unwrap().clone(),
        vec!["first".to_string()],
        "the Play behind the hung open must still run"
    );
    assert_eq!(
        position_replies.recv().unwrap(),
        Some(Duration::from_secs(42)),
        "the query behind the hung open must be answered from the installed player"
    );
}

// An open its helper answers within the bound returns the opened value
// unchanged, so the worker installs the real sink the platform opened.
#[test]
fn a_device_open_answered_in_time_reports_what_it_opened() {
    let opened = super::super::player::device::open_device_within(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        |work| {
            std::thread::Builder::new()
                .name("nostalgia-device-open-test".to_string())
                .spawn(work)
                .map(|_| ())
        },
    );

    assert_eq!(opened, Ok("sink".to_string()));
}

// An open that misses its bound must report a timeout naming the device, not
// return a sink that arrived late or leave the caller waiting on the helper.
// The enumeration test above drives its twin through the real helper; this
// drives `open_device_within` itself, which the worker's hung-factory test
// only stands in for.
#[test]
fn an_open_that_misses_its_bound_reports_a_timeout() {
    let bound = Duration::from_millis(20);
    let opened = super::super::player::device::open_device_within(
        bound,
        Some("Speakers"),
        || {
            std::thread::sleep(Duration::from_millis(200));
            Ok("late sink".to_string())
        },
        |work| {
            std::thread::Builder::new()
                .name("nostalgia-device-open-test".to_string())
                .spawn(work)
                .map(|_| ())
        },
    );

    assert_eq!(
        opened,
        Err("opening output device \"Speakers\" timed out after 20ms".to_string())
    );
}

// A helper that cannot start is reported as the open's failure rather than
// falling back to running the unbounded platform call on the worker.
#[test]
fn a_device_open_whose_helper_cannot_start_reports_the_spawn_error() {
    let opened = super::super::player::device::open_device_within(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        |_work| Err(std::io::Error::other("no threads")),
    );

    assert_eq!(
        opened,
        Err("starting the output-device open thread failed: no threads".to_string())
    );
}

// A refused spawn must free the open slot it took. Otherwise every spawn
// failure would leak one of the cap's slots, and after enough refused spawns
// every later Play or device pick would report the stalled-cap failure even
// though no open is running. The cap and counter are injected so the test can
// watch the slot this one call took.
#[test]
fn a_refused_open_spawn_frees_its_slot() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let refused = super::super::player::device::open_device_within_with_cap(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        |_work| Err(std::io::Error::other("no threads")),
        1,
        &ACTIVE,
    );
    assert_eq!(
        refused,
        Err("starting the output-device open thread failed: no threads".to_string())
    );
    assert_eq!(
        ACTIVE.load(Ordering::SeqCst),
        0,
        "a refused spawn must not spend one of the cap's slots"
    );

    let served = super::super::player::device::open_device_within_with_cap(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        |work| {
            work();
            Ok(())
        },
        1,
        &ACTIVE,
    );
    assert_eq!(
        served,
        Ok("sink".to_string()),
        "the open after a refused spawn is served, not refused for a slot the spawn never used"
    );
}

// The timeout error names the picked device, or the host default when the
// command picked none, so the Preferences row and the log say which open
// missed its bound.
#[test]
fn a_device_open_timeout_error_names_the_device_or_the_default() {
    let bound = Duration::from_millis(20);

    assert_eq!(
        super::super::player::device::device_open_timeout_error(Some("Speakers"), bound),
        "opening output device \"Speakers\" timed out after 20ms"
    );
    assert_eq!(
        super::super::player::device::device_open_timeout_error(None, bound),
        "opening the default output device timed out after 20ms"
    );
}

// A name no enumerated device matches reports that name and the descriptions
// the host did report, so a typo or a renamed device points at the names that
// could be picked instead; with no reported descriptions it stays at the
// requested name alone. A device whose description the host could not read is
// counted, so the requested name does not look as though the device vanished.
#[test]
fn a_missing_device_error_names_the_requested_and_available_devices() {
    use super::super::player::device::no_matching_device_error;

    assert_eq!(
        no_matching_device_error(
            "Speakers 2",
            &["Speakers".to_string(), "Headphones".to_string()],
            0,
        ),
        "no output device named \"Speakers 2\"; available output devices: \"Speakers\", \"Headphones\""
    );
    assert_eq!(
        no_matching_device_error("Speakers", &[], 0),
        "no output device named \"Speakers\""
    );
    assert_eq!(
        no_matching_device_error("Speakers", &[], 1),
        "no output device named \"Speakers\"; 1 output device could not be named"
    );
    assert_eq!(
        no_matching_device_error("Speakers", &["Headphones".to_string()], 2),
        "no output device named \"Speakers\"; available output devices: \"Headphones\"; 2 output devices could not be named"
    );
}

// A device description is host text: a control character must reach the
// Preferences row and stderr escaped, not raw as though it were the report's
// own formatting.
#[test]
fn a_missing_device_error_escapes_a_control_in_an_available_name() {
    use super::super::player::device::no_matching_device_error;

    let report = no_matching_device_error("Speakers", &["Bad\u{1b}[31m".to_string()], 0);

    assert!(!report.contains('\u{1b}'), "{report}");
    assert!(report.contains("\\u{1b}"), "{report}");
}

// A refused spawn must not fall back to running the platform enumeration on
// the worker: the caller gets the spawn failure instead.
#[test]
fn a_device_enumeration_whose_helper_cannot_start_reports_the_spawn_error() {
    let names = super::super::player::device::output_device_names_within(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        |_work| Err(std::io::Error::other("no threads")),
    );

    assert_eq!(
        names,
        Err(AppleMusicError::new(
            "starting the output-device enumeration thread failed: no threads"
        ))
    );
}

// A refused spawn must free the enumeration slot it took. Otherwise every
// spawn failure would leak one of the cap's slots, and after enough refused
// spawns every later Preferences open or Refresh would report the stalled-cap
// failure even though no enumeration is running. The cap and counter are
// injected so the test can watch the slot this one call took.
#[test]
fn a_refused_enumeration_spawn_frees_its_slot() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let refused = super::super::player::device::output_device_names_within_with_cap(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        |_work| Err(std::io::Error::other("no threads")),
        1,
        &ACTIVE,
    );
    assert_eq!(
        refused,
        Err(AppleMusicError::new(
            "starting the output-device enumeration thread failed: no threads"
        ))
    );
    assert_eq!(
        ACTIVE.load(Ordering::SeqCst),
        0,
        "a refused spawn must not spend one of the cap's slots"
    );

    let served = super::super::player::device::output_device_names_within_with_cap(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        |work| {
            work();
            Ok(())
        },
        1,
        &ACTIVE,
    );
    assert_eq!(
        served,
        Ok(vec!["Speakers".to_string()]),
        "the enumeration after a refused spawn is served, not refused for a slot the spawn never used"
    );
}

// A helper that exits without sending a result (as a panic would) reports an
// enumeration failure rather than leaving the caller waiting for the bound.
#[test]
fn a_device_enumeration_that_ends_without_a_result_reports_a_failure() {
    let names = super::super::player::device::output_device_names_within(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        |_work| Ok(()),
    );

    assert_eq!(
        names,
        Err(AppleMusicError::new(
            "the output-device enumeration thread ended without a result"
        ))
    );
}

// A platform daemon that wedges every enumeration must not accumulate one
// abandoned helper thread per Preferences open or Refresh. The first
// enumeration here times out and keeps its slot; a second must be refused at
// once instead of starting another helper; once the stalled call finally
// returns its slot is reusable.
#[test]
fn a_device_enumeration_refuses_another_when_the_cap_is_spent_on_stalls() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let spawn = |work| {
        std::thread::Builder::new()
            .name("nostalgia-device-list-test".to_string())
            .spawn(work)
            .map(|_| ())
    };
    let (release, blocked) = mpsc::channel();
    let first = super::super::player::device::output_device_names_within_with_cap(
        Duration::from_millis(20),
        move || {
            let _ = blocked.recv();
            Ok(vec!["late list".to_string()])
        },
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(
        first,
        Err(AppleMusicError::new_timeout(
            "listing the output devices timed out after 20ms"
        ))
    );

    let second = super::super::player::device::output_device_names_within_with_cap(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(
        second,
        Err(AppleMusicError::new(
            "all 1 output-device enumerations are still stalled; refusing another until one ends"
        ))
    );

    release
        .send(())
        .expect("the stalled enumeration must still wait");
    let deadline = Instant::now() + Duration::from_secs(5);
    while ACTIVE.load(Ordering::SeqCst) != 0 {
        assert!(
            Instant::now() < deadline,
            "a released enumeration must free its slot"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    let third = super::super::player::device::output_device_names_within_with_cap(
        Duration::from_secs(5),
        || Ok(vec!["Speakers".to_string()]),
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(third, Ok(vec!["Speakers".to_string()]));
}

// The open seam has the same contract: a helper that exits without sending a
// result is an open failure, not an invitation to call the platform directly.
#[test]
fn a_device_open_that_ends_without_a_result_reports_a_failure() {
    let opened = super::super::player::device::open_device_within(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        |_work| Ok(()),
    );

    assert_eq!(
        opened,
        Err("the output-device open thread ended without a result".to_string())
    );
}

// A platform daemon that wedges every open must not accumulate one abandoned
// helper thread per play or pick. The first open here times out and keeps its
// slot; a second open must be refused at once instead of starting another
// helper; once the stalled call finally returns its slot is reusable.
#[test]
fn a_device_open_refuses_another_when_the_cap_is_spent_on_stalls() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let spawn = |work| {
        std::thread::Builder::new()
            .name("nostalgia-device-open-test".to_string())
            .spawn(work)
            .map(|_| ())
    };
    let (release, blocked) = mpsc::channel();
    let first = super::super::player::device::open_device_within_with_cap(
        Duration::from_millis(20),
        Some("Speakers"),
        move || {
            let _ = blocked.recv();
            Ok("late sink".to_string())
        },
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(
        first,
        Err("opening output device \"Speakers\" timed out after 20ms".to_string())
    );

    let second = super::super::player::device::open_device_within_with_cap(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(
        second,
        Err(
            "all 1 output-device opens are still stalled; refusing another until one ends"
                .to_string()
        )
    );

    release.send(()).expect("the stalled open must still wait");
    let deadline = Instant::now() + Duration::from_secs(5);
    while ACTIVE.load(Ordering::SeqCst) != 0 {
        assert!(
            Instant::now() < deadline,
            "a released open must free its slot"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    let third = super::super::player::device::open_device_within_with_cap(
        Duration::from_secs(5),
        Some("Speakers"),
        || Ok("sink".to_string()),
        spawn,
        1,
        &ACTIVE,
    );
    assert_eq!(third, Ok("sink".to_string()));
}
