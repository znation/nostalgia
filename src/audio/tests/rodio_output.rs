use super::*;
use crate::audio::set_device_failure_report;
use crate::audio::silent::fallback_report;
use crate::music_error::AppleMusicErrorKind;

#[test]
fn silent_output_reports_success_for_every_command_but_a_device_switch() {
    for (command, result) in every_command(&SilentOutput) {
        if command == "set_output_device" {
            assert!(result.is_err(), "SilentOutput::{command} must be refused");
        } else {
            assert!(result.is_ok(), "SilentOutput::{command} must succeed");
        }
    }
}

// The silent fallback has no open device and no worker, so accepting a device
// switch would let the Preferences row save the pick and claim success while
// the player stayed silent. It must refuse with a plain (non-timeout) error
// naming the silence and the restart, so the row draws a refusal instead of
// saving a device that never took effect.
#[test]
fn silent_output_refuses_a_device_switch_it_cannot_make() {
    let fallback = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    for output in [
        &SilentOutput as &dyn AudioOutput,
        fallback.as_ref() as &dyn AudioOutput,
    ] {
        let error = output
            .set_output_device("Speakers")
            .expect_err("the silent fallback must refuse a device switch");
        assert_eq!(error.kind(), AppleMusicErrorKind::Other);
        let message = error.to_string();
        assert!(message.contains("fell back to silence"), "got: {message}");
        assert!(
            message.contains("cannot switch output devices"),
            "got: {message}"
        );
        assert!(message.contains("restart"), "got: {message}");
    }
}

// The silent fallback cannot report a position: the trait's default answers
// `None`, which the Now Playing readout treats as "no elapsed value" and
// falls back to the plain track length. `Some(Duration::ZERO)` would instead
// show a frozen `0:00` beside the total on a machine with no audio device.
// Pin both the direct `SilentOutput` and the fallback object
// `audio_with_fallback` returns, since that is what the service holds when
// the device open fails.
#[test]
fn silent_output_reports_no_playback_position() {
    assert_eq!(SilentOutput.position(), None);

    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    assert_eq!(output.position(), None);
}

// The silent fallback also has no preview format to report, so the LCD's
// status row omits the prefix and leaves both channel labels dim rather than
// inventing a sample rate.
#[test]
fn silent_output_reports_no_playback_format() {
    assert_eq!(SilentOutput.playback_format(), None);

    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    assert_eq!(output.playback_format(), None);
}

// The silent fallback has no samples to analyze, so the visualizer keeps every
// bar at zero rather than inventing a spectrum.
#[test]
fn silent_output_reports_no_spectrum() {
    assert_eq!(SilentOutput.spectrum(), None);

    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    assert_eq!(output.spectrum(), None);
}

// The silent fallback plays nothing to the end, so the UI must never advance
// the transport off it.
#[test]
fn silent_output_reports_an_unfinished_preview() {
    assert!(!SilentOutput.is_finished());

    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    assert!(!output.is_finished());
}

// The silent fallback has no preview length to report, so the seek bar stays
// blank rather than inventing a scale.
#[test]
fn silent_output_reports_no_playback_duration() {
    assert_eq!(SilentOutput.duration(), None);

    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));
    assert_eq!(output.duration(), None);
}

#[test]
fn audio_with_fallback_returns_the_opened_output() {
    let recording = Arc::new(RecordingAudio::default());
    let opened = Arc::clone(&recording) as Arc<dyn AudioOutput>;

    let output = audio_with_fallback(|| Ok(opened));
    output.play(PREVIEW_URL).unwrap();

    assert_eq!(
        recording.calls(),
        vec![AudioCall::Play(PREVIEW_URL.to_string())]
    );
}

#[test]
fn audio_with_fallback_falls_back_to_silence_when_open_fails() {
    let output = audio_with_fallback(|| Err(AppleMusicError::new("no device")));

    for (command, result) in every_command(output.as_ref()) {
        if command == "set_output_device" {
            assert!(
                result.is_err(),
                "the silent fallback's {command} must be refused"
            );
        } else {
            assert!(
                result.is_ok(),
                "the silent fallback's {command} must succeed"
            );
        }
    }
}

// The startup fallback is reported once, and a user who sees only the opener's
// cause cannot tell that playback will be silent or how to recover. Pin the
// whole line: the cause, the silence, and the check-device/restart advice.
#[test]
fn the_startup_fallback_report_names_the_cause_silence_and_restart() {
    let report = fallback_report(&AppleMusicError::new("no device"));
    assert_eq!(
        report,
        "audio output unavailable, falling back to silence: no device; playback will be silent \
         until you check the audio device and restart"
    );
}

// A refused named device must be reported by the name the pick or saved
// `audio_device=` line used, so the stderr line points at which device the
// user should check rather than blaming the host's default.
#[test]
fn a_device_failure_report_names_the_chosen_device() {
    assert_eq!(
        set_device_failure_report(Some("Speakers"), &"no output device named \"Speakers\""),
        "selecting output device \"Speakers\" failed: no output device named \"Speakers\""
    );
}

// `None` means the worker was trying its default device, so the report must
// say "default" rather than quote an empty device name.
#[test]
fn a_device_failure_report_names_the_default_when_no_device_is_chosen() {
    assert_eq!(
        set_device_failure_report(None, &"no device"),
        "selecting the default output device failed: no device"
    );
}

#[test]
fn rodio_output_new_reports_the_device_result_without_panicking() {
    // A machine with an output device gets `Ok`; one without gets `Err`.
    // Either outcome is acceptable here — this pins only that opening the
    // device is reported through the `Result` rather than a panic.
    let _ = RodioOutput::new();
}

// `open_default_sink` talks to the platform audio daemon and can block
// indefinitely when that daemon is wedged. `RodioOutput::new` runs on the
// caller's thread (the binary builds the service before it starts the UI),
// so the wait for the worker's report must be bounded or the whole app
// stalls at startup. A sender that stays alive but never sends stands in
// for the hung open: the wait must return within the bound, not hang the
// test.
#[test]
fn a_device_open_that_never_reports_is_bounded_by_the_timeout() {
    let (_sender, receiver) = mpsc::channel();
    let started = Instant::now();
    let error = await_device_ready(receiver, Duration::from_millis(50))
        .expect_err("a device open that never reports must not wait forever");
    assert!(
        started.elapsed() >= Duration::from_millis(50),
        "returned before the 50ms bound: {:?}",
        started.elapsed()
    );
    assert_eq!(
        error.to_string(),
        "opening the default audio device timed out after 50ms"
    );
    assert_eq!(
        error.kind(),
        AppleMusicErrorKind::Timeout,
        "a missed bound must stay distinct from a worker-side refusal"
    );
}

// The device-list query shares that contract: a missed `DEVICE_QUERY_TIMEOUT`
// names the bound in the Preferences row's failure note and carries the
// timeout kind, so a deadline is not reported as an enumeration refusal.
#[test]
fn an_output_device_query_timeout_names_its_bound_and_kind() {
    let error = output_devices_timeout_error(DEVICE_QUERY_TIMEOUT);
    assert_eq!(error.kind(), AppleMusicErrorKind::Timeout);
    assert_eq!(
        error.to_string(),
        format!("listing the output devices timed out after {DEVICE_QUERY_TIMEOUT:?}")
    );
}

// The reporting half: a worker that reports the device opened must yield
// `Ok`, and one that reports an open failure must carry that failure
// through unchanged rather than turning it into a timeout.
#[test]
fn await_device_ready_carries_the_workers_report() {
    let (sender, receiver) = mpsc::channel();
    sender.send(Ok(())).unwrap();
    assert!(await_device_ready(receiver, Duration::from_secs(1)).is_ok());

    let (sender, receiver) = mpsc::channel();
    sender.send(Err(AppleMusicError::new("no device"))).unwrap();
    assert_eq!(
        await_device_ready(receiver, Duration::from_secs(1))
            .unwrap_err()
            .to_string(),
        "no device"
    );
}

// A worker whose thread ended before reporting (it panicked) must keep its
// distinct error, not be misreported as a hung device open.
#[test]
fn await_device_ready_reports_a_worker_that_ended_early() {
    let (sender, receiver) = mpsc::channel::<Result<(), AppleMusicError>>();
    drop(sender);
    assert_eq!(
        await_device_ready(receiver, Duration::from_secs(1))
            .unwrap_err()
            .to_string(),
        "the audio thread ended before opening a device"
    );
}

#[test]
fn rodio_output_maps_each_seam_method_to_its_worker_command() {
    // The device command waits for its reply, so a stand-in worker answers it
    // while recording every command; the other sends are fire-and-forget.
    let (commands, receiver) = std::sync::mpsc::channel();
    let output = RodioOutput {
        commands: Mutex::new(commands),
    };
    let worker = std::thread::spawn(move || {
        let mut seen = Vec::new();
        while let Ok(command) = receiver.recv() {
            if let Command::SetDevice(_, reply) = &command {
                reply.send(Ok(())).unwrap();
            }
            seen.push(command);
        }
        seen
    });

    for (command, result) in every_command(&output) {
        assert!(
            result.is_ok(),
            "RodioOutput::{command} must reach the worker"
        );
    }
    drop(output);
    let seen = worker.join().unwrap();

    match &seen[0] {
        Command::Play(url) => assert_eq!(url, PREVIEW_URL),
        _ => panic!("play did not send Command::Play"),
    }
    match &seen[1] {
        Command::Preload(url) => assert_eq!(url, PREVIEW_URL),
        _ => panic!("preload did not send Command::Preload"),
    }
    assert!(matches!(&seen[2], Command::Pause));
    assert!(matches!(&seen[3], Command::Resume));
    assert!(matches!(&seen[4], Command::Stop));
    assert!(matches!(&seen[5], Command::SetVolume(v) if *v == 0.4));
    assert!(matches!(&seen[6], Command::SetBalance(v) if *v == -0.4));
    assert!(matches!(&seen[7], Command::SeekBy(v) if *v == -5));
    assert!(matches!(&seen[8], Command::SeekTo(v) if *v == Duration::from_secs(10)));
    assert!(matches!(&seen[9], Command::SetEqualizer(v) if *v == EqSnapshot::default()));
    assert!(matches!(&seen[10], Command::SetDevice(name, _) if name == "Speakers"));
}

// A device reply is the caller's result, not a fire-and-forget send: a
// refusal crosses back as the error and an accepted switch as success.
#[test]
fn rodio_output_relays_the_workers_device_switch_answer() {
    let (output, worker) = output_with_worker(|command| match command {
        Command::SetDevice(_, reply) => {
            let _ = reply.send(Ok(()));
        }
        _ => panic!("set_output_device did not send Command::SetDevice"),
    });
    output.set_output_device("Speakers").unwrap();
    worker.join().unwrap();

    let (output, worker) = output_with_worker(|command| match command {
        Command::SetDevice(_, reply) => {
            let _ = reply.send(Err("no output device named \"Broken\"".to_string()));
        }
        _ => panic!("set_output_device did not send Command::SetDevice"),
    });
    let refusal = output.set_output_device("Broken").unwrap_err();
    assert_eq!(
        refusal.to_string(),
        "no output device named \"Broken\"",
        "a worker-side refusal must reach the caller instead of reading as success"
    );
    assert_eq!(
        refusal.kind(),
        AppleMusicErrorKind::Other,
        "a refusal must not be classified as a timeout"
    );
    worker.join().unwrap();
}

// A worker that accepts the device command but never answers must not block
// the caller past the backend's device-open bound.
#[test]
fn rodio_output_bounds_a_device_switch_that_is_never_answered() {
    let (output, worker) = output_with_worker(|command| match command {
        Command::SetDevice(_, reply) => {
            // Hold the reply past the caller's bound instead of dropping it,
            // so this exercises the timeout rather than a closed channel.
            std::thread::sleep(DEVICE_OPEN_TIMEOUT + Duration::from_millis(100));
            drop(reply);
        }
        _ => panic!("set_output_device did not send Command::SetDevice"),
    });
    let started = Instant::now();
    let error = output.set_output_device("Speakers").unwrap_err();
    assert_eq!(error.to_string(), "switching the output device timed out");
    assert_eq!(
        error.kind(),
        AppleMusicErrorKind::Timeout,
        "a missed bound must stay distinct from a worker-side refusal"
    );
    assert!(
        started.elapsed() < DEVICE_OPEN_TIMEOUT * 2,
        "an unanswered device switch must time out instead of blocking"
    );
    worker.join().unwrap();
}

/// A `RodioOutput` wired to a stand-in worker thread that receives the first
/// command and hands it to `handle`. Join the returned handle after the query.
fn output_with_worker(
    handle: impl FnOnce(Command) + Send + 'static,
) -> (RodioOutput, std::thread::JoinHandle<()>) {
    let (commands, receiver) = std::sync::mpsc::channel();
    let output = RodioOutput {
        commands: Mutex::new(commands),
    };
    let worker = std::thread::spawn(move || {
        handle(receiver.recv().expect("the query sent no command"));
    });
    (output, worker)
}

/// Run a query against a worker that accepts it (via `handle`) but never
/// answers, and assert it returns within the seam's bound. `what` names the
/// query in the failure message.
fn assert_unanswered_query_times_out<T: std::fmt::Debug + PartialEq>(
    what: &str,
    handle: impl FnOnce(Command) + Send + 'static,
    query: impl FnOnce(&RodioOutput) -> T,
    expected: T,
) {
    let (output, worker) = output_with_worker(handle);
    let started = Instant::now();
    assert_eq!(query(&output), expected);
    assert!(
        started.elapsed() < WORKER_QUERY_TIMEOUT * 5,
        "a missing {what} reply must time out instead of blocking"
    );
    worker.join().unwrap();
}

// A position query crosses to the worker and returns the reply it sends,
// rather than reading anything on the caller's thread.
#[test]
fn rodio_output_asks_the_worker_for_its_position() {
    let (output, worker) = output_with_worker(|command| match command {
        Command::Position(reply) => reply.send(Some(Duration::from_secs(3))).unwrap(),
        _ => panic!("position did not send Command::Position"),
    });

    assert_eq!(output.position(), Some(Duration::from_secs(3)));
    worker.join().unwrap();
}

// A format query crosses to the worker and returns the reply it sends, just
// like the position query.
#[test]
fn rodio_output_asks_the_worker_for_its_format() {
    let format = PlaybackFormat {
        sample_rate_hz: 44_100,
        channels: 2,
        bitrate_kbps: Some(256),
    };
    let (output, worker) = output_with_worker(move |command| match command {
        Command::PlaybackFormat(reply) => reply.send(Some(format)).unwrap(),
        _ => panic!("format did not send Command::PlaybackFormat"),
    });

    assert_eq!(output.playback_format(), Some(format));
    worker.join().unwrap();
}

// A spectrum query crosses to the worker and returns the reply it sends, just
// like the position, format, and duration queries.
#[test]
fn rodio_output_asks_the_worker_for_its_spectrum() {
    let spectrum = test_spectrum();
    let (output, worker) = output_with_worker(move |command| match command {
        Command::Spectrum(reply) => reply.send(Some(spectrum)).unwrap(),
        _ => panic!("spectrum did not send Command::Spectrum"),
    });

    assert_eq!(output.spectrum(), Some(spectrum));
    worker.join().unwrap();
}

// A finished query crosses to the worker and returns the reply it sends, just
// like the position, format, spectrum, and duration queries.
#[test]
fn rodio_output_asks_the_worker_for_its_finished_state() {
    let (output, worker) = output_with_worker(|command| match command {
        Command::Finished(reply) => reply.send(Some(true)).unwrap(),
        _ => panic!("finished did not send Command::Finished"),
    });

    assert!(output.is_finished());
    worker.join().unwrap();
}

// A worker that accepts the finished query but does not answer must not hold
// the caller past the seam's bound: the query reports not finished instead of
// waiting for the reply.
#[test]
fn rodio_output_reports_none_when_the_finished_reply_times_out() {
    assert_unanswered_query_times_out(
        "finished",
        |command| match command {
            Command::Finished(reply) => {
                // Keep the reply channel alive well past the seam's bound, as
                // a worker busy installing a preview would.
                std::thread::sleep(WORKER_QUERY_TIMEOUT * 10);
                drop(reply);
            }
            _ => panic!("finished did not send Command::Finished"),
        },
        RodioOutput::is_finished,
        false,
    );
}

// A worker that accepts the query but does not answer must not hold the
// caller past the seam's bound: the query reports `None` instead of waiting
// for the reply.
#[test]
fn rodio_output_reports_none_when_the_position_reply_times_out() {
    assert_unanswered_query_times_out(
        "position",
        |command| match command {
            Command::Position(reply) => {
                // Keep the reply channel alive well past the seam's bound, as
                // a worker busy installing a preview would.
                std::thread::sleep(WORKER_QUERY_TIMEOUT * 10);
                drop(reply);
            }
            _ => panic!("position did not send Command::Position"),
        },
        RodioOutput::position,
        None,
    );
}

// A duration query crosses to the worker and returns the reply it sends,
// just like the position and format queries.
#[test]
fn rodio_output_asks_the_worker_for_its_duration() {
    let (output, worker) = output_with_worker(|command| match command {
        Command::Duration(reply) => reply.send(Some(Duration::from_secs(30))).unwrap(),
        _ => panic!("duration did not send Command::Duration"),
    });

    assert_eq!(output.duration(), Some(Duration::from_secs(30)));
    worker.join().unwrap();
}

// A worker that accepts the duration query but does not answer must not hold
// the caller past the seam's bound: the query reports `None` instead.
#[test]
fn rodio_output_reports_none_when_the_duration_reply_times_out() {
    assert_unanswered_query_times_out(
        "duration",
        |command| match command {
            Command::Duration(reply) => {
                // Keep the reply channel alive well past the seam's bound, as
                // a worker busy installing a preview would.
                std::thread::sleep(WORKER_QUERY_TIMEOUT * 10);
                drop(reply);
            }
            _ => panic!("duration did not send Command::Duration"),
        },
        RodioOutput::duration,
        None,
    );
}

// Both bounds above are production behavior, but every test that exercises
// them passes its own timeout or compares against the constant itself, so a
// change to either would clear the suite while production applied the new
// value. `DEVICE_OPEN_TIMEOUT` is the longest startup waits for the platform
// audio daemon before falling back to silence: an unbounded or very long value
// stalls the app at launch, and a near-zero one abandons a healthy open.
// `WORKER_QUERY_TIMEOUT` is how long a worker query — the position, the
// format, or the preview's length — blocks its caller: a long value freezes
// the UI thread each poll, and zero would abandon every query. Pin the
// documented durations.
#[test]
fn audio_seam_bounds_are_the_documented_durations() {
    assert_eq!(DEVICE_OPEN_TIMEOUT, Duration::from_secs(5));
    assert_eq!(WORKER_QUERY_TIMEOUT, Duration::from_millis(100));
}

#[test]
fn rodio_output_reports_a_closed_worker_for_every_command() {
    // Dropping the receiver stands in for a worker thread that has ended,
    // so every seam method must surface the closed channel as an error
    // rather than panicking.
    let (commands, receiver) = std::sync::mpsc::channel();
    drop(receiver);
    let output = RodioOutput {
        commands: Mutex::new(commands),
    };

    for (command, result) in every_command(&output) {
        assert_eq!(
            result.map_err(|error| error.to_string()),
            Err("the audio thread is gone".to_string()),
            "RodioOutput::{command} must report the closed worker"
        );
    }
    assert!(
        output.position().is_none(),
        "a closed worker cannot answer a position query"
    );
    assert!(
        output.playback_format().is_none(),
        "a closed worker cannot answer a format query"
    );
    assert!(
        output.spectrum().is_none(),
        "a closed worker cannot answer a spectrum query"
    );
    assert!(
        !output.is_finished(),
        "a closed worker cannot report a finished preview"
    );
}
