use super::*;

// A refused timer thread must not take the player down: `std::thread::spawn`
// panics when the OS refuses a thread, and iced builds the subscription's
// stream on its main thread while it updates the subscriptions, so that panic
// would unwind the event loop and kill the app over a cosmetic timer. The
// fallible spawn reports the refusal and ends the tick stream instead, so the
// app keeps running with a Now Playing title that no longer scrolls.
#[test]
fn a_refused_marquee_thread_ends_the_tick_stream_instead_of_panicking() {
    assert_refused_thread_ends_the_tick_stream(
        "marquee",
        marquee_tick_stream_with(|_work| {
            Err(std::io::Error::other("the OS refused another thread"))
        }),
    );
}

// The refusal is reported, not swallowed: the report names the cause and
// says what the user loses, so a Now Playing title that never scrolls is
// diagnosable instead of mysterious.
#[test]
fn a_refused_marquee_thread_reports_the_cause_and_the_loss() {
    let report = marquee_thread_failure_report(&std::io::Error::other("no threads left"));

    assert_report_names_the_cause_and_the_loss(&report, "no threads left", "will not scroll");
}

// The timer thread carries a name, like the audio and REST workers, so a
// panic in it is attributable. The name is spelled out here rather than read
// from the production constant, so renaming the constant fails this test.
#[test]
fn the_marquee_thread_is_named_nostalgia_marquee() {
    assert_eq!(
        reported_thread_name(spawn_marquee_thread).as_deref(),
        Some("nostalgia-marquee")
    );
}

// A refused poll thread must not take the player down: `std::thread::spawn`
// panics when the OS refuses a thread, and iced builds the subscription's
// stream on its main thread while it updates the subscriptions, so that panic
// would unwind the event loop and kill the app on startup. The fallible spawn
// reports the refusal and ends the tick stream instead, so the app keeps
// running with an elapsed readout that no longer advances.
#[test]
fn a_refused_position_thread_ends_the_tick_stream_instead_of_panicking() {
    assert_refused_thread_ends_the_tick_stream(
        "position",
        position_tick_stream_with(|_work| {
            Err(std::io::Error::other("the OS refused another thread"))
        }),
    );
}

// The refusal is reported, not swallowed: the report names the cause and
// says what the user loses, so a readout that never advances is diagnosable
// instead of mysterious.
#[test]
fn a_refused_position_thread_reports_the_cause_and_the_loss() {
    let report = position_thread_failure_report(&std::io::Error::other("no threads left"));

    assert_report_names_the_cause_and_the_loss(&report, "no threads left", "will not update");
}

// The poll thread carries a name, like the audio and REST workers, so a panic
// in it is attributable. The name is spelled out here rather than read from
// the production constant, so renaming the constant fails this test.
#[test]
fn the_position_thread_is_named_nostalgia_position_poll() {
    assert_eq!(
        reported_thread_name(spawn_position_thread).as_deref(),
        Some("nostalgia-position-poll")
    );
}

// A refused spectrum poll thread must not take the player down, for the same
// reason as the other timers: `std::thread::spawn` panics when the OS refuses
// a thread, and iced builds the stream on its main thread. The fallible spawn
// reports the refusal and ends the tick stream, so the app keeps running with
// a visualizer that stops updating.
#[test]
fn a_refused_spectrum_thread_ends_the_tick_stream_instead_of_panicking() {
    assert_refused_thread_ends_the_tick_stream(
        "spectrum",
        spectrum_tick_stream_with(|_work| {
            Err(std::io::Error::other("the OS refused another thread"))
        }),
    );
}

// The spectrum refusal is reported, not swallowed: the report names the cause
// and says what the user loses, so a visualizer that never moves is
// diagnosable instead of mysterious.
#[test]
fn a_refused_spectrum_thread_reports_the_cause_and_the_loss() {
    let report = spectrum_thread_failure_report(&std::io::Error::other("no threads left"));

    assert_report_names_the_cause_and_the_loss(&report, "no threads left", "will not update");
}

// The spectrum poll thread carries a name, like the audio, REST, and other
// timer workers, so a panic in it is attributable. The name is spelled out
// here rather than read from the production constant, so renaming it fails.
#[test]
fn the_spectrum_thread_is_named_nostalgia_spectrum_poll() {
    assert_eq!(
        reported_thread_name(spawn_spectrum_thread).as_deref(),
        Some("nostalgia-spectrum-poll")
    );
}

/// Asserts that a tick stream whose thread spawn was refused ends quietly
/// instead of panicking the UI thread. The three timer streams (`marquee`,
/// `position`, and `spectrum`) all share this contract; `what` names the
/// stream in the failure messages.
fn assert_refused_thread_ends_the_tick_stream(
    what: &str,
    ticks: impl futures::Stream<Item = Message> + Unpin,
) {
    use futures::StreamExt;

    let mut ticks = ticks;
    let stream = format!("the {what} stream after a refused thread");
    let next = futures::executor::block_on(await_or_timeout(&stream, TASK_TIMEOUT, ticks.next()));
    assert!(
        next.is_none(),
        "a refused {what} thread must end the tick stream, not tick or panic"
    );
}

/// Asserts that a timer thread's failure report names the cause it was given
/// and says what the user loses; the three timer reports pair a cause with
/// what stops updating (the title scroll, the position readout, or the
/// spectrum).
fn assert_report_names_the_cause_and_the_loss(report: &str, cause: &str, loss: &str) {
    assert!(
        report.contains(cause),
        "the report must name the cause, got: {report}"
    );
    assert!(
        report.contains(loss),
        "the report must say what the user loses, got: {report}"
    );
}

/// Runs `spawn`'s thread just long enough to capture the name it registers,
/// so a test can pin the name spelled out rather than read from the production
/// constant. `spawn` is one of the timer spawners (`spawn_marquee_thread`,
/// `spawn_position_thread`, or `spawn_spectrum_thread`).
fn reported_thread_name(
    spawn: fn(Box<dyn FnOnce() + Send>) -> std::io::Result<()>,
) -> Option<String> {
    let (sender, receiver) = std::sync::mpsc::channel();

    spawn(Box::new(move || {
        let _ = sender.send(std::thread::current().name().map(str::to_string));
    }))
    .expect("the timer thread starts");

    receiver
        .recv_timeout(TASK_TIMEOUT)
        .expect("the timer thread reports its name")
}
