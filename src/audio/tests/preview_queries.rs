//! The worker's answers about a loaded preview: its position, duration,
//! playback format, spectrum, and finished state, the `None` answer with
//! nothing loaded, and Stop dropping the player.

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
