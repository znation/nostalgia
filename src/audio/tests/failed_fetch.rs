//! The worker's bounded run of consecutive failed preview downloads:
//! how a failure reports as ended, when the run stops reporting it, how a
//! successful load resets it, and how an abandoned download ends it.

use super::*;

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

// A download the user has moved past is abandoned unheard, so it must end
// any failed run it was part of instead of spending the next selection's
// failure budget: after five failures in a row every later failure would
// answer `None`, including a new selection whose only download failed. The
// sixth Play's download is held open; the newer Play abandons it, then that
// selection's own download fails and the finished query must report it as
// the first failure of a fresh run.
#[test]
fn an_abandoned_download_ends_the_failed_fetch_run() {
    let (sender, receiver) = mpsc::channel();
    let create_player = || -> RecordingPlayer {
        panic!("a failed download must not create a player");
    };
    let (held_started, held_starts) = mpsc::channel();
    let (new_started, new_starts) = mpsc::channel();
    let (release_held, held_releases) = mpsc::channel::<()>();
    let held_started = Arc::new(Mutex::new(held_started));
    let new_started = Arc::new(Mutex::new(new_started));
    let held_releases = Arc::new(Mutex::new(held_releases));
    let fetch = move |url: &str| -> Result<(), AppleMusicError> {
        match url {
            "held" => {
                let _ = held_started.lock().unwrap().send(());
                let _ = held_releases.lock().unwrap().recv();
                Ok(())
            }
            "new" => {
                let _ = new_started.lock().unwrap().send(());
                Err(AppleMusicError::new("the preview download failed"))
            }
            _ => Err(AppleMusicError::new("the preview download failed")),
        }
    };
    let (reply, replies) = mpsc::channel();
    // Five failures reach the bound. Each finished query is sent after its
    // Play so the worker answers it before starting the next download.
    for _ in 0..5 {
        sender.send(Command::Play("failing".to_string())).unwrap();
        sender.send(Command::Finished(reply.clone())).unwrap();
    }
    sender.send(Command::Play("held".to_string())).unwrap();
    let worker = std::thread::spawn(move || serve_commands(receiver, create_player, fetch));
    held_starts
        .recv_timeout(Duration::from_secs(5))
        .expect("the held download must start once the five failures settle");

    // The newer Play is handled first: it abandons the held download. The
    // new selection's download then starts and fails, so wait for that start
    // before releasing the held fetch; its reply lands on a dropped handle.
    sender.send(Command::Play("new".to_string())).unwrap();
    sender.send(Command::Finished(reply.clone())).unwrap();
    new_starts
        .recv_timeout(Duration::from_secs(5))
        .expect("the newer selection's download must start after the abandon");
    release_held.send(()).unwrap();
    drop(sender);
    drop(reply);
    worker.join().unwrap();

    let answers: Vec<Option<bool>> = replies.iter().collect();
    assert_eq!(
        answers,
        [Some(true); 6],
        "the abandoned download is not a failure, so the new selection's failure answers as the first of a fresh run"
    );
}
