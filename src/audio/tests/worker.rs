use super::*;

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

// The stderr report for a refused device selection is a pure helper like the
// play, preload, and seek reports, so its wording is pinned without
// capturing stderr: it names the device (or the default) and the cause.
#[test]
fn set_device_failure_report_names_the_device_and_the_cause() {
    use crate::audio::set_device_failure_report;

    assert_eq!(
        set_device_failure_report(Some("Headphones"), &"device unplugged"),
        "selecting output device \"Headphones\" failed: device unplugged"
    );
    assert_eq!(
        set_device_failure_report(None, &"no default device"),
        "selecting the default output device failed: no default device"
    );
}

// A preloaded advance that cannot open its device leaves no player for a
// selection the UI already shows as playing. That is a failed play, exactly
// like a failed download: the finished query must report ended so the UI
// moves on, and no current preview may be left for a later device switch to
// re-fetch.
#[test]
fn a_preloaded_install_that_cannot_open_a_device_counts_as_a_failed_play() {
    let (sender, receiver) = mpsc::channel();
    let calls = Arc::new(AtomicUsize::new(0));
    let attempt = Arc::clone(&calls);
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    // The first play opens a device, the preloaded advance's open fails, and
    // the later switch opens one again.
    let create_player = move |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        if attempt.fetch_add(1, Ordering::SeqCst) == 1 {
            return Err("opening the default output device failed: gone".to_string());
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
    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));
    let (failed_reply, failed_replies) = mpsc::channel();
    let (switched_reply, switched_replies) = mpsc::channel();
    let (device_reply, _device_replies) = mpsc::channel();

    sender.send(Command::Play("A".to_string())).unwrap();
    sender.send(Command::Preload("B".to_string())).unwrap();
    let (preloaded, preloaded_replies) = mpsc::channel();
    sender.send(Command::Position(preloaded)).unwrap();
    preloaded_replies.recv().unwrap();
    sender.send(Command::Play("B".to_string())).unwrap();
    sender.send(Command::Finished(failed_reply)).unwrap();
    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    sender.send(Command::Finished(switched_reply)).unwrap();
    drop(sender);
    worker.join().unwrap();

    assert_eq!(
        failed_replies.recv().unwrap(),
        Some(true),
        "a preloaded advance whose device cannot open must report ended, like a failed download"
    );
    assert_eq!(
        fetched.lock().unwrap().as_slice(),
        ["A", "B"],
        "the failed advance leaves no current preview for a later switch to re-fetch"
    );
    assert_eq!(
        switched_replies.recv().unwrap(),
        Some(false),
        "the switch installs an empty player on the device it opened"
    );
    assert_eq!(players.lock().unwrap().len(), 2);
}

// A device switch restarts the current preview through the play path. When
// that restart's download fails, no player is left for a selection the UI
// shows as playing, so the finished query must report ended rather than
// leaving the UI waiting on audio that will never sound.
#[test]
fn a_failed_restart_after_a_device_switch_counts_as_a_failed_play() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetches = Arc::new(AtomicUsize::new(0));
    let attempt = Arc::clone(&fetches);
    let fetch = move |_url: &str| -> Result<(), AppleMusicError> {
        if attempt.fetch_add(1, Ordering::SeqCst) == 0 {
            Ok(())
        } else {
            Err(AppleMusicError::new("the preview download failed"))
        }
    };
    let (device_reply, device_replies) = mpsc::channel();
    let (reply, replies) = mpsc::channel();

    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));
    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed)).unwrap();
    installed_replies.recv().unwrap();
    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    sender.send(Command::Finished(reply)).unwrap();
    drop(sender);
    worker.join().unwrap();
    assert_eq!(device_replies.recv().unwrap(), Ok(()));

    assert_eq!(
        replies.recv().unwrap(),
        Some(true),
        "a switch whose restart download fails must report the track ended, not leave the UI waiting"
    );
    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        2,
        "the switch opens its device and the restart's player never installs"
    );
    assert!(
        players[1].stopped.load(Ordering::SeqCst),
        "the failed restart's device player must not be left sounding"
    );
}

// A switch restarts the current preview through the play path, which starts
// sounding. A paused preview must come back paused, or audio would play under
// the UI's paused transport.
#[test]
fn a_device_switch_keeps_a_paused_preview_paused() {
    let (sender, receiver) = mpsc::channel();
    let players: Arc<Mutex<Vec<RecordingPlayer>>> = Arc::new(Mutex::new(Vec::new()));
    let recorded = Arc::clone(&players);
    let create_player = move |_name: Option<&str>| -> Result<RecordingPlayer, String> {
        let player = RecordingPlayer::default();
        recorded.lock().unwrap().push(player.clone());
        Ok(player)
    };
    let fetch = |_url: &str| -> Result<(), AppleMusicError> { Ok(()) };
    let (device_reply, _device_replies) = mpsc::channel();

    let worker = std::thread::spawn(move || run_commands(receiver, create_player, fetch));
    sender.send(Command::Play("A".to_string())).unwrap();
    let (installed, installed_replies) = mpsc::channel();
    sender.send(Command::Position(installed)).unwrap();
    installed_replies.recv().unwrap();
    sender.send(Command::Pause).unwrap();
    sender
        .send(Command::SetDevice("Speakers".to_string(), device_reply))
        .unwrap();
    drop(sender);
    worker.join().unwrap();

    let players = players.lock().unwrap();
    assert_eq!(
        players.len(),
        3,
        "the switch opens its device and restarts on a fresh one"
    );
    assert_eq!(
        players[0].paused.load(Ordering::SeqCst),
        1,
        "the pause must reach the preview that was loaded"
    );
    assert_eq!(
        players[2].paused.load(Ordering::SeqCst),
        1,
        "the restarted preview must stay paused"
    );
    assert_eq!(
        players[2].resumed.load(Ordering::SeqCst),
        0,
        "the restart must not leave the paused preview sounding"
    );
    assert_eq!(
        players[2].appended.load(Ordering::SeqCst),
        1,
        "the restart still installs the current preview"
    );
}
