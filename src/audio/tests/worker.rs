use super::*;

// Sends one query to a worker with no player installed and asserts it
// answers `None` without creating a player. `query` names the query in the
// panic message; `command` wraps the reply sender in the query's variant.
fn assert_unloaded_query_reports_none<T: std::fmt::Debug + PartialEq>(
    query: &str,
    command: fn(mpsc::Sender<Option<T>>) -> Command,
) {
    let (sender, receiver) = mpsc::channel();
    let create_player = || -> RecordingPlayer {
        panic!("a {query} must not create a player");
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let (reply, replies) = mpsc::channel();

    sender.send(command(reply)).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    assert_eq!(replies.recv().unwrap(), None);
}

// Plays one track on a worker whose recording player answers every query,
// then sends one query and returns the players the worker created with the
// query's reply. `command` wraps the reply sender in the query's variant.
fn query_after_play<T>(
    command: fn(mpsc::Sender<Option<T>>) -> Command,
) -> (Arc<Mutex<Vec<RecordingPlayer>>>, Option<T>) {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let (reply, replies) = mpsc::channel();

    sender.send(Command::Play("first".to_string())).unwrap();
    sender.send(command(reply)).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    (players, replies.recv().unwrap())
}

// `play_track` commits the new track and returns `Ok` as soon as the
// command is queued, so the worker's later download failure is invisible
// to the caller. If that failure left the previous player running, the old
// preview would stay audible under the new track's name. The first Play
// installs a player and the second's download fails; the loop must stop
// the first player and install none. The second selection is queued from
// inside `create_player`, once the first player is installed, so the two
// do not coalesce into one.
#[test]
fn a_failed_preview_stops_the_previous_player() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players(&sender, Command::Play("second".to_string()));
    let fetches = Arc::new(AtomicUsize::new(0));

    let fetch = move |_url: &str| {
        if fetches.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "a failed download must not install a player"
    );
    assert_eq!(players[0].appended.load(Ordering::SeqCst), 1);
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the failed preview must stop the previous player"
    );
}

// A successful Play installs a fresh player for the new track (rather than
// queueing it behind the old one) and starts it at the remembered gain, so
// a volume set while a previous track played carries to the next.
// The second selection is queued from inside `create_player`, once the
// first player has been installed, so the two downloads do not coalesce
// into one: this pins the replacement itself, not the supersession path.
#[test]
fn a_new_preview_replaces_the_previous_player_at_the_remembered_volume() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players(&sender, Command::Play("second".to_string()));
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::SetVolume(0.4)).unwrap();
    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "each successful Play installs a player");
    assert_eq!(*players[0].volume.lock().unwrap(), 0.4);
    assert_eq!(*players[1].volume.lock().unwrap(), 0.4);
}

// Pause, Resume, SetVolume, SetBalance and Stop drive the player a
// previous Play installed; their `if let Some(player)` arms are the only
// way those commands reach the output. The commands are sent from inside
// the first `create_player` call, once that player is recorded, so they
// arrive in order after the Play installs it. The final Pause proves Stop
// dropped the player instead of leaving it for later commands: it must not
// reach the stopped player.
#[test]
fn transport_volume_and_balance_commands_drive_the_installed_player() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let command_sender = Arc::new(Mutex::new(Some(sender.clone())));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some(sender) = command_sender.lock().unwrap().take() {
            sender.send(Command::Pause).unwrap();
            sender.send(Command::Resume).unwrap();
            sender.send(Command::SetVolume(0.6)).unwrap();
            sender.send(Command::SetBalance(0.3)).unwrap();
            sender.send(Command::SeekBy(-5)).unwrap();
            sender.send(Command::Stop).unwrap();
            sender.send(Command::Pause).unwrap();
        }
        player
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "the Play must install one player");
    assert_eq!(players[0].paused.load(Ordering::SeqCst), 1);
    assert_eq!(players[0].resumed.load(Ordering::SeqCst), 1);
    assert_eq!(*players[0].volume.lock().unwrap(), 0.6);
    assert_eq!(*players[0].balance.lock().unwrap(), 0.3);
    assert_eq!(*players[0].seeks.lock().unwrap(), vec![-5]);
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "Stop must stop the installed player"
    );
}

// A seek reaches only the player a previous Play installed: with none
// installed yet it must not create one, and after Stop drops the player
// it must not reach the stopped one. The first SeekBy arrives before the
// Play; Stop and the second SeekBy are sent once the player is installed,
// so the recording player's empty seek list proves neither went through.
#[test]
fn a_seek_while_stopped_reaches_no_player() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let command_sender = Arc::new(Mutex::new(Some(sender.clone())));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some(sender) = command_sender.lock().unwrap().take() {
            sender.send(Command::Stop).unwrap();
            sender.send(Command::SeekBy(5)).unwrap();
        }
        player
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::SeekBy(-5)).unwrap();
    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "only the Play may create a player");
    assert!(
        players[0].seeks.lock().unwrap().is_empty(),
        "a seek with no installed player must not reach one"
    );
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "Stop must drop the installed player"
    );
}

// A position query with a player installed must answer from that player.
// The Position command follows the Play in the channel, so the worker
// handles it after the Play's download installs the player.
#[test]
fn position_query_returns_the_loaded_players_position() {
    let (players, reply) = query_after_play(Command::Position);

    assert_eq!(
        players.lock().unwrap().len(),
        1,
        "the Play installs a player"
    );
    assert_eq!(
        reply,
        Some(Duration::from_secs(42)),
        "the query must answer with the installed player's position"
    );
}

// A seek must move the player, so the next position query reports the new
// position rather than the one before it. The Play is installed before the
// seek is sent, so the seek acts on the player it names.
#[test]
fn a_seek_is_reflected_by_the_next_position_query() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("first".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("the Play must install before the seek is sent");
    sender.send(Command::SeekBy(5)).unwrap();
    let (reply, replies) = mpsc::channel();
    sender.send(Command::Position(reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(*players.lock().unwrap()[0].seeks.lock().unwrap(), vec![5]);
    assert_eq!(
        replies.recv().unwrap(),
        Some(Duration::from_secs(47)),
        "the query must report the position the seek moved the player to"
    );
}

// An absolute seek must move the loaded player to that exact position, so the
// next position query reports it. The Play is installed before the seek is
// sent, so the seek acts on the player it names.
#[test]
fn seek_to_command_reaches_the_loaded_player() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("first".to_string())).unwrap();
    let (installed_reply, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed_reply)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("the Play must install before the seek is sent");
    sender
        .send(Command::SeekTo(Duration::from_secs(10)))
        .unwrap();
    let (reply, replies) = mpsc::channel();
    sender.send(Command::Position(reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        *players.lock().unwrap()[0].absolute_seeks.lock().unwrap(),
        vec![Duration::from_secs(10)]
    );
    assert_eq!(
        replies.recv().unwrap(),
        Some(Duration::from_secs(10)),
        "the query must report the position the absolute seek moved to"
    );
}

// A duration query with a player installed answers from that player's own
// preview length.
#[test]
fn duration_query_returns_the_loaded_players_duration() {
    assert_eq!(
        query_after_play(Command::Duration).1,
        Some(Duration::from_secs(30)),
        "the query must answer with the installed player's duration"
    );
}

// With no player installed, a duration query reports `None` instead of
// creating a player or inventing a length.
#[test]
fn duration_query_reports_none_when_nothing_is_loaded() {
    assert_unloaded_query_reports_none("duration query", Command::Duration);
}

// Pause must not unload the player: the worker keeps it installed and
// paused, so the next poll reads its own frozen clock instead of reporting
// that no preview is loaded.
#[test]
fn a_pause_keeps_the_loaded_player_reporting_its_position() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players_without_queue();
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let (reply, replies) = mpsc::channel();

    sender.send(Command::Play("first".to_string())).unwrap();
    sender.send(Command::Pause).unwrap();
    sender.send(Command::Position(reply)).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players[0].paused.load(Ordering::SeqCst), 1);
    assert!(
        !players[0].stopped.load(Ordering::SeqCst),
        "Pause must not stop the player"
    );
    assert_eq!(
        replies.recv().unwrap(),
        Some(Duration::from_secs(42)),
        "a paused player must still report its position"
    );
}

// With no player installed, a position query reports `None` instead of
// creating a player or inventing a zero position.
#[test]
fn position_query_reports_none_when_nothing_is_loaded() {
    assert_unloaded_query_reports_none("position query", Command::Position);
}

// A format query with a player installed must answer from that player, the
// same way a position query does.
#[test]
fn playback_format_query_returns_the_loaded_players_format() {
    assert_eq!(
        query_after_play(Command::PlaybackFormat).1,
        Some(PlaybackFormat {
            sample_rate_hz: 44_100,
            channels: 2,
            bitrate_kbps: Some(256),
        }),
        "the query must answer with the installed player's format"
    );
}

// With no player installed, a format query reports `None` instead of
// inventing a sample rate for a preview that is not loaded.
#[test]
fn playback_format_query_reports_none_when_nothing_is_loaded() {
    assert_unloaded_query_reports_none("format query", Command::PlaybackFormat);
}

// The Rodio player's query guard reports its meter only once a preview is
// loaded, so a player that has not appended one cannot answer with an old
// window left behind by a previous preview. This drives the real
// `RodioPlayer::spectrum` against its format cell, not a stand-in for the
// guard.
#[test]
fn loaded_player_reports_its_meter_but_an_unloaded_one_reports_nothing() {
    let meter = Arc::new(SpectrumMeter::default());
    meter.set_sample_rate(44_100);
    for sample in sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW) {
        meter.push(sample, 1);
    }

    let player = RodioPlayer::without_device(Arc::clone(&meter)).0;
    assert_eq!(
        player.spectrum(),
        None,
        "a player that has not appended a preview must not report the window"
    );

    player.mark_loaded_for_test();
    let loaded = player
        .spectrum()
        .expect("a loaded player must report its meter's spectrum");
    assert!(
        loaded.bands[4] > 0.9,
        "the loaded player must report the recorded sine"
    );
}

// The player's append path must feed its meter from the source it actually
// appends: a hand-filled meter would pass the guard test above even if
// production stopped wrapping the preview in `MeterSource`.
#[test]
fn append_records_the_appended_source_through_the_players_meter() {
    let meter = Arc::new(SpectrumMeter::default());
    let (player, mut queue) = RodioPlayer::without_device(Arc::clone(&meter));
    let sine = sine_samples(1_000.0, 44_100, SPECTRUM_WINDOW);
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        sine.clone(),
    );

    player.append_source(buffer, 0);
    assert_eq!(
        player.spectrum(),
        Some(Spectrum {
            bands: [0.0; BAND_COUNT],
            bars: [0.0; ANALYZER_BINS],
            ..Spectrum::default()
        }),
        "the meter stays empty until the appended source is pulled"
    );

    // Pull the appended sound through the player's queue, as the output
    // device would, so the meter records exactly the samples production plays.
    queue.by_ref().take(sine.len()).for_each(drop);

    let spectrum = player
        .spectrum()
        .expect("an appended preview must report a spectrum");
    assert!(
        spectrum.bands[4] > 0.9,
        "the appended sine must reach the player's own meter, got {spectrum:?}"
    );
}

// The production player's finished state must come from rodio's own queue:
// the format cell alone is set by an append, and `empty` alone also holds
// before a preview is ever queued. This drives the real
// `RodioPlayer::is_finished` over a real `rodio::Player`.
#[test]
fn rodio_player_reports_finished_only_after_its_appended_preview_drains() {
    let (player, mut queue) = RodioPlayer::without_device(Arc::new(SpectrumMeter::default()));
    assert!(
        !player.is_finished(),
        "a player that has appended nothing must not report a finished preview"
    );

    let samples = sine_samples(1_000.0, 44_100, 16);
    let total = samples.len();
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        samples,
    );
    player.append_source(buffer, 0);
    assert!(
        !player.is_finished(),
        "a preview that is still queued must not report finished"
    );

    // Pull every sample but leave the source unpolled for its end, so the
    // queue still holds the preview even though its audio is exhausted.
    queue.by_ref().take(total).for_each(drop);
    assert!(
        !player.is_finished(),
        "a preview whose end has not been observed must not report finished"
    );

    // The output device polls once more, which is when rodio observes the
    // source ending and decrements its queued-sound count.
    let _ = queue.next();
    assert!(
        player.is_finished(),
        "a drained appended preview must report finished"
    );
}

// A paused preview has not reached its end, so the production player must not
// report it as finished even though no more samples are being pulled.
#[test]
fn a_paused_preview_reports_unfinished() {
    let (player, _queue) = RodioPlayer::without_device(Arc::new(SpectrumMeter::default()));
    let buffer = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        sine_samples(1_000.0, 44_100, 16),
    );

    player.append_source(buffer, 0);
    player.pause();

    assert!(!player.is_finished());
}

// A spectrum query with a player installed must answer from that player, the
// same way a format query does.
#[test]
fn spectrum_query_returns_the_loaded_players_spectrum() {
    assert_eq!(
        query_after_play(Command::Spectrum).1,
        Some(test_spectrum()),
        "the query must answer with the installed player's spectrum"
    );
}

// A finished query answers from the installed player, so the UI observes a
// preview's natural end without reading the worker's state itself.
#[test]
fn finished_query_returns_the_loaded_players_finished_state() {
    for finished in [true, false] {
        let (sender, receiver) = mpsc::channel();
        let player = RecordingPlayer::default();
        player.finished.store(finished, Ordering::SeqCst);
        let installed = player.clone();
        let create_player = move || installed.clone();
        let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
        let (reply, replies) = mpsc::channel();

        sender.send(Command::Play("first".to_string())).unwrap();
        sender.send(Command::Finished(reply)).unwrap();
        drop(sender);
        serve_commands(receiver, create_player, fetch);

        assert_eq!(
            replies.recv().unwrap(),
            Some(finished),
            "the query must answer with the installed player's finished state"
        );
    }
}

// With no player installed, a finished query reports `None` instead of
// claiming a preview that is not loaded has ended.
#[test]
fn finished_query_reports_none_when_nothing_is_loaded() {
    assert_unloaded_query_reports_none("finished query", Command::Finished);
}

// A failed download leaves no player for a selection the UI already shows as
// playing, so the finished query reports it ended instead of `None` (which
// the UI reads as "not finished" forever). A Stop afterwards clears that.
#[test]
fn finished_query_reports_true_after_a_failed_download_until_stop() {
    let (sender, receiver) = mpsc::channel();
    let create_player = || -> RecordingPlayer {
        panic!("a failed download must not create a player");
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> {
        Err(AppleMusicError::new("the preview download failed"))
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));
    let (failed_reply, failed_replies) = mpsc::channel();
    let (sync_reply, sync_replies) = mpsc::channel();
    let (stopped_reply, stopped_replies) = mpsc::channel();

    sender.send(Command::Play("first".to_string())).unwrap();
    sender.send(Command::Finished(failed_reply)).unwrap();
    // A query after the finished poll is answered only once the download has
    // settled, so its reply proves the failure was counted before Stop.
    sender.send(Command::Position(sync_reply)).unwrap();
    assert_eq!(failed_replies.recv().unwrap(), Some(true));
    assert_eq!(sync_replies.recv().unwrap(), None);

    sender.send(Command::Stop).unwrap();
    sender.send(Command::Finished(stopped_reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(stopped_replies.recv().unwrap(), None);
}

// Repeat would otherwise re-Play a failing song on every poll forever, so the
// finished query stops reporting the failure after a bounded run of them.
#[test]
fn finished_query_stops_reporting_failures_after_a_bounded_run() {
    let (sender, receiver) = mpsc::channel();
    let create_player = || -> RecordingPlayer {
        panic!("a failed download must not create a player");
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> {
        Err(AppleMusicError::new("the preview download failed"))
    };
    let (reply, replies) = mpsc::channel();
    for _ in 0..8 {
        sender.send(Command::Play("loop".to_string())).unwrap();
        sender.send(Command::Finished(reply.clone())).unwrap();
    }
    drop(sender);
    drop(reply);
    serve_commands(receiver, create_player, fetch);

    let answers: Vec<Option<bool>> = replies.iter().collect();
    assert_eq!(answers.iter().filter(|a| **a == Some(true)).count(), 5);
    assert_eq!(answers[5..], [None, None, None]);
}

// A download that succeeds starts the count over, so a failure later in the
// session still reports the missing player as ended instead of inheriting an
// exhausted budget from an earlier failing stretch.
#[test]
fn a_successful_play_resets_the_failed_fetch_count() {
    let (sender, receiver) = mpsc::channel();
    let fetches = Arc::new(AtomicUsize::new(0));
    // Six failures exhaust the bound and the seventh download succeeds.
    let fetch = move |_url: &str| -> Result<(), AppleMusicError> {
        if fetches.fetch_add(1, Ordering::SeqCst) == 6 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    };
    let (reply, replies) = mpsc::channel();
    // The successful download's player factory queues the later failing Play
    // and its finished query, so they land after that download drained the
    // channel instead of superseding the preview it installs.
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let queued = Arc::new(Mutex::new(Some((sender.clone(), reply.clone()))));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some((sender, reply)) = queued.lock().unwrap().take() {
            sender.send(Command::Play("failing".to_string())).unwrap();
            sender.send(Command::Finished(reply)).unwrap();
        }
        player
    };
    for _ in 0..6 {
        sender.send(Command::Play("failing".to_string())).unwrap();
        sender.send(Command::Finished(reply.clone())).unwrap();
    }
    sender.send(Command::Play("working".to_string())).unwrap();
    sender.send(Command::Finished(reply.clone())).unwrap();
    drop(sender);
    drop(reply);
    serve_commands(receiver, create_player, fetch);

    let answers: Vec<Option<bool>> = replies.iter().collect();
    assert_eq!(answers[..5], [Some(true); 5]);
    assert_eq!(
        answers[5], None,
        "the sixth failure in a row is past the bound"
    );
    assert_eq!(players.lock().unwrap().len(), 1);
    assert_eq!(
        answers[6],
        Some(false),
        "a successful download answers from its installed player"
    );
    assert_eq!(
        answers[7],
        Some(true),
        "a failure after a successful play reports ended again"
    );
}

// With no player installed, a spectrum query reports `None` instead of
// inventing bars for a preview that is not loaded.
#[test]
fn spectrum_query_reports_none_when_nothing_is_loaded() {
    assert_unloaded_query_reports_none("spectrum query", Command::Spectrum);
}

// Stop drops the loaded player, so a later spectrum query cannot answer with
// the stopped preview's bars. Stop and the query are sent from inside the
// first `create_player` call, once that player is recorded, so they arrive
// after the Play installs it: queued ahead of the download, a Stop would
// instead skip the Play before it ever installed a player (pinned by
// `a_play_superseded_by_a_queued_stop_is_never_downloaded`), leaving this
// test unable to see Stop drop anything.
#[test]
fn stop_removes_the_player_so_a_spectrum_query_reports_none() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let (reply, replies) = mpsc::channel();
    let queued = Arc::new(Mutex::new(Some((
        sender.clone(),
        vec![Command::Stop, Command::Spectrum(reply)],
    ))));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some((sender, commands)) = queued.lock().unwrap().take() {
            for command in commands {
                sender.send(command).unwrap();
            }
        }
        player
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "the Play must install one player");
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "Stop must stop the installed player"
    );
    assert_eq!(replies.recv().unwrap(), None);
}

// Stop drops the loaded player, so a later finished query cannot report the
// stopped preview as having reached its end. Stop and the query are sent from
// inside the first `create_player` call, once that player is recorded, so they
// arrive after the Play installs it; were the player still installed, the
// finished query would answer with its state instead of `None`.
#[test]
fn stop_removes_the_player_so_a_finished_query_reports_none() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let (reply, replies) = mpsc::channel();
    let queued = Arc::new(Mutex::new(Some((
        sender.clone(),
        vec![Command::Stop, Command::Finished(reply)],
    ))));
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        if let Some((sender, commands)) = queued.lock().unwrap().take() {
            for command in commands {
                sender.send(command).unwrap();
            }
        }
        player
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "the Play must install one player");
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "Stop must stop the installed player"
    );
    assert_eq!(replies.recv().unwrap(), None);
}

// A selection whose preview fails to install leaves no player behind, so
// the following position query reports `None` rather than a stale position
// for audio that is not playing. The second selection and the query are
// queued from inside the first player's creation, and both senders are
// dropped before the loop drains them, so it ends after answering.
#[test]
fn a_failed_preview_leaves_no_position_to_report() {
    let (sender, receiver) = mpsc::channel();
    let (reply, replies) = mpsc::channel();
    let queued = Arc::new(Mutex::new(Some((sender.clone(), reply))));
    let create_player = move || {
        let player = RecordingPlayer::default();
        if let Some((sender, reply)) = queued.lock().unwrap().take() {
            sender.send(Command::Play("second".to_string())).unwrap();
            sender.send(Command::Position(reply)).unwrap();
        }
        player
    };
    let fetches = Arc::new(AtomicUsize::new(0));
    let fetch = move |_url: &str| {
        if fetches.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    assert_eq!(
        replies.recv().unwrap(),
        None,
        "a failed preview must leave no position to report"
    );
}

// A fetch that panics takes its helper thread down before it can send a
// result, so the download's result channel disconnects. The worker must
// treat that as a failed selection — stop the previous player, count the
// failure, and answer the finished query as ended — rather than re-arming
// the closed handle, which would spin and never answer a query again.
#[test]
fn a_play_whose_download_thread_ends_without_a_result_reports_the_selection_as_ended() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        player
    };
    let fetch = |url: &str| -> Result<(), AppleMusicError> {
        if url == "second" {
            panic!("the preview download panicked");
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("first".to_string())).unwrap();
    let (installed, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("the first play must install before the second starts");
    sender.send(Command::Play("second".to_string())).unwrap();
    let (finished, finished_replies) = mpsc::channel();
    sender.send(Command::Finished(finished)).unwrap();
    let ended = finished_replies.recv_timeout(Duration::from_secs(5));
    drop(sender);

    assert_eq!(
        ended,
        Ok(Some(true)),
        "a download thread that ended without a result must report the selection as ended"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        1,
        "the failed download must not install a player"
    );
    assert!(
        players[0].stopped.load(Ordering::SeqCst),
        "the failed download must stop the previous player"
    );
    worker.join().unwrap();
}

// A preload fetch that panics takes its helper thread down before it can send
// a result, so the download's channel disconnects. The preload is advisory:
// the worker must drop the pending handle, leave the sounding preview alone,
// and still answer a player query after it. Re-arming the closed handle
// instead leaves every later player query waiting behind a download that can
// never settle.
#[test]
fn a_preload_whose_download_thread_ends_without_a_result_keeps_serving_player_queries() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move || {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        player
    };
    let (entered, entered_downloads) = mpsc::channel();
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        if url == "successor" {
            entered.send(()).unwrap();
            panic!("the preload download panicked");
        }
        Ok(())
    };
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));

    sender.send(Command::Play("first".to_string())).unwrap();
    let (installed, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed)).unwrap();
    installed_replies
        .recv_timeout(Duration::from_secs(5))
        .expect("the first play must install");
    sender
        .send(Command::Preload("successor".to_string()))
        .unwrap();
    entered_downloads
        .recv_timeout(Duration::from_secs(5))
        .expect("the preload must reach its download");
    let (position, position_replies) = mpsc::channel();
    sender.send(Command::Position(position)).unwrap();
    let reported = position_replies.recv_timeout(Duration::from_secs(5));
    drop(sender);

    assert_eq!(
        reported,
        Ok(Some(Duration::from_secs(42))),
        "a preload download that ended without a result must not hide the sounding preview"
    );
    assert_eq!(
        players.lock().unwrap().len(),
        1,
        "a failed preload must not build a player"
    );
    worker.join().unwrap();
}

// A balance set while stopped must carry to the player a later Play
// creates, just as the remembered volume does.
#[test]
fn a_new_preview_starts_at_the_remembered_balance() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players(&sender, Command::Play("second".to_string()));
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::SetBalance(-0.4)).unwrap();
    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "each successful Play installs a player");
    assert_eq!(*players[0].balance.lock().unwrap(), -0.4);
    assert_eq!(*players[1].balance.lock().unwrap(), -0.4);
}

// An equalizer curve set while stopped must carry to the player a later
// Play creates, just as the remembered volume and balance do.
#[test]
fn a_new_preview_starts_at_the_remembered_equalizer() {
    let (sender, receiver) = mpsc::channel();
    let (players, create_player) = recording_players(&sender, Command::Play("second".to_string()));
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let equalizer = EqSnapshot {
        enabled: true,
        preamp_db: 3.0,
        bands_db: [1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0],
    };

    sender.send(Command::SetEqualizer(equalizer)).unwrap();
    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "each successful Play installs a player");
    assert_eq!(*players[0].equalizer.lock().unwrap(), equalizer);
    assert_eq!(*players[1].equalizer.lock().unwrap(), equalizer);
}

// An equalizer curve set during playback must reach the player the current
// Play installed, not just the players later Plays create. The command is
// queued from the player factory, so it is handled after the Play installs
// its player.
#[test]
fn an_equalizer_set_while_playing_updates_the_installed_player() {
    let (sender, receiver) = mpsc::channel();
    let equalizer = EqSnapshot {
        enabled: true,
        preamp_db: -2.0,
        bands_db: [0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, -3.0],
    };
    let (players, create_player) = recording_players(&sender, Command::SetEqualizer(equalizer));
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };

    sender.send(Command::Play("first".to_string())).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "the Play must install one player");
    assert_eq!(
        *players[0].equalizer.lock().unwrap(),
        equalizer,
        "SetEqualizer must update the player already installed"
    );
}

// A Play's download runs on a helper thread. If a newer Play arrives during
// the download, the UI has already committed the newer selection, and
// installing the older preview would play the wrong audio under the committed
// track's name. The worker must drop the superseded preview and handle the
// newer selection.
#[test]
fn a_preview_superseded_during_its_download_is_not_installed() {
    // "first" is still downloading when the user selects "second", so the
    // second Play is sent from inside the first fetch.
    let (players, fetched) = run_with_superseding_command(Command::Play("second".to_string()));

    assert_eq!(
        fetched,
        vec!["first".to_string(), "second".to_string()],
        "the superseded download still ran; only its preview is dropped"
    );
    assert_eq!(
        players.len(),
        1,
        "only the newer selection may install a player"
    );
    assert_eq!(
        players[0].appended.load(Ordering::SeqCst),
        1,
        "only the newer preview may be appended"
    );
}

// A Play's download runs on a helper thread, so the transport and gain stay
// live while the committed selection fetches. A volume change, a pause, and a
// seek sent mid-download must reach the player still sounding at once, and the
// pause must also hold the new preview when it installs.
#[test]
fn controls_sent_during_a_play_download_reach_the_sounding_player() {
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
    sender.send(Command::SetVolume(0.3)).unwrap();
    sender.send(Command::Pause).unwrap();
    sender.send(Command::SeekBy(5)).unwrap();

    let applied = || {
        let players = players.lock().unwrap();
        *players[0].volume.lock().unwrap() == 0.3
            && players[0].paused.load(Ordering::SeqCst) == 1
            && *players[0].seeks.lock().unwrap() == vec![5]
    };
    let deadline = Instant::now() + Duration::from_secs(2);
    while !applied() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(5));
    }
    assert!(
        applied(),
        "the volume change, pause, and seek must reach the sounding player while B downloads"
    );

    release_download.send(()).unwrap();
    drop(sender);
    worker.join().unwrap();

    let players = players.lock().unwrap();
    assert_eq!(players.len(), 2, "B must install once its download lands");
    assert_eq!(
        *players[1].volume.lock().unwrap(),
        0.3,
        "the volume changed during the download must carry to B"
    );
    assert_eq!(
        players[1].paused.load(Ordering::SeqCst),
        1,
        "B must not start playing after the user paused its download"
    );
    assert!(
        players[1].seeks.lock().unwrap().is_empty(),
        "the seek reached A, not the preview that had not installed yet"
    );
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

// The supersession check above names `Command::Stop` as well as
// `Command::Play`: a Stop that arrives while a Play is downloading means
// the user has already silenced playback, so installing the
// just-downloaded preview would start audio they asked to stop. The queued
// Stop must drop the in-flight preview instead of installing it (it is then
// a no-op, since no player exists). A regression that checked only
// `Command::Play` would install a player and append its preview here, so
// this is the case that pins the Stop half of the check.
#[test]
fn a_preview_superseded_by_stop_during_its_download_is_not_installed() {
    // "first" is still downloading when the user presses Stop, so the Stop
    // is sent from inside the fetch.
    let (players, fetched) = run_with_superseding_command(Command::Stop);

    assert_eq!(
        fetched,
        vec!["first".to_string()],
        "the superseded download still ran; only its preview is dropped"
    );
    assert!(
        players.is_empty(),
        "a preview superseded by Stop must not install a player"
    );
}

// A queued Play whose selection a newer queued Play already superseded can
// never be heard: `settle_finished_play` drops the preview it downloads once
// a newer Play is waiting. Fetching it anyway spends a whole download — up to
// PREVIEW_TIMEOUT when the CDN stalls — on audio nobody hears, and makes the
// newest selection wait behind every older one. The worker must skip straight
// to the newest queued selection. A worker that only checks for supersession
// after the fetch (as `settle_finished_play` does) runs all three downloads
// here, so this pins the check before the fetch.
#[test]
fn a_superseded_queued_play_is_never_downloaded() {
    let (sender, receiver) = mpsc::channel();
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (players, create_player) = recording_players_without_queue();
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };
    // Three selections in a row before the worker gets to any of them, as a
    // user clicking through a list does.
    for url in ["first", "second", "third"] {
        sender.send(Command::Play(url.to_string())).unwrap();
    }
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    assert_eq!(
        fetched.lock().unwrap().clone(),
        vec!["third".to_string()],
        "only the newest queued selection may be downloaded"
    );
    let players = players.lock().unwrap();
    assert_eq!(players.len(), 1, "one player for the newest selection");
    assert_eq!(
        players[0].appended.load(Ordering::SeqCst),
        1,
        "only the newest preview may be appended"
    );
}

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
    // The factory queues the preload from inside the first player's install,
    // so A is committed before it arrives.
    let (players, create_player) = recording_players(&sender, Command::Preload("B".to_string()));
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    // Park the preload's download until both advances are queued behind it,
    // so the worker's drain finds them waiting however the scheduling lands:
    // the download runs on its own thread now, and a fake that sent them from
    // inside `fetch` could race the worker taking the first one.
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
    starts
        .recv_timeout(Duration::from_secs(5))
        .expect("the preload download must start");
    sender.send(Command::Play("B".to_string())).unwrap();
    sender.send(Command::Play("C".to_string())).unwrap();
    release_download.send(()).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        fetched.lock().unwrap().as_slice(),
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
    let fetched = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&fetched);
    let players = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };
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

// A gapless advance appends the successor's preview to the live player, so
// the format and length cells must follow the latest append rather than stay
// frozen at the first one: the LCD's status row and the seek bar's scale
// describe the preview now sounding, not the one that just ended.
#[test]
fn a_second_append_updates_the_reported_format_and_duration() {
    let (player, _queue) = RodioPlayer::without_device(Arc::new(SpectrumMeter::default()));
    let first = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(1).unwrap(),
        SampleRate::new(44_100).unwrap(),
        sine_samples(1_000.0, 44_100, 44_100),
    );
    player.append_source(first, 0);
    assert_eq!(
        player.duration(),
        Some(Duration::from_secs(1)),
        "the first append sets the length cell"
    );
    assert_eq!(
        player.playback_format().map(|format| format.channels),
        Some(1)
    );

    let second = rodio::buffer::SamplesBuffer::new(
        ChannelCount::new(2).unwrap(),
        SampleRate::new(22_050).unwrap(),
        sine_samples(500.0, 22_050, 22_050),
    );
    player.append_source(second, 0);
    assert_eq!(
        player.duration(),
        Some(Duration::from_secs_f64(0.5)),
        "the second append must replace the length cell, not keep the first preview's"
    );
    let format = player
        .playback_format()
        .expect("the second append must set the format cell");
    assert_eq!(format.sample_rate_hz, 22_050);
    assert_eq!(format.channels, 2);
}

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

// A queued Stop supersedes the Play before it just as a newer queued Play
// does: the preview could only be dropped unheard, so fetching it would spend
// a whole download on audio nobody hears and delay the Stop. The mid-download
// test above pins the post-fetch Stop check; this pins the pre-fetch one, so
// dropping `Stop` from `superseded_before_any_reply`'s scan fails here.
#[test]
fn a_play_superseded_by_a_queued_stop_is_never_downloaded() {
    let (sender, receiver) = mpsc::channel();
    let fetched: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let (players, create_player) = recording_players_without_queue();
    let seen = Arc::clone(&fetched);
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        seen.lock().unwrap().push(url.to_string());
        Ok(())
    };
    sender.send(Command::Play("first".to_string())).unwrap();
    sender.send(Command::Stop).unwrap();
    drop(sender);
    serve_commands(receiver, create_player, fetch);

    assert!(
        fetched.lock().unwrap().is_empty(),
        "a Play superseded by a queued Stop must not be downloaded"
    );
    assert!(
        players.lock().unwrap().is_empty(),
        "a Play superseded by a queued Stop must not install a player"
    );
}
