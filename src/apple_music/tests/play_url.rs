use super::*;

// The backend refused the URL, so the play reports it through the seam
// instead of claiming success: `current_track` records the synthetic
// `url:<url>` selection, `is_playing` is rolled back, and the refused URL is
// not left as the remembered preview a later Play would restart.
#[tokio::test]
async fn play_url_propagates_an_audio_backend_failure() {
    let (service, state) =
        service_with_audio(Arc::new(FailingAudio::failing_play()) as Arc<dyn AudioOutput>);

    let error = service.play_url(PREVIEW_URL, || true).await.unwrap_err();

    assert_eq!(error.to_string(), "the audio device is gone");
    assert_playback_state(&state, Some(&format!("url:{PREVIEW_URL}")), false).await;
    assert!(
        !service.has_remembered_preview(),
        "a URL the backend refused leaves no URL to restart"
    );
}

// A URL play can fail after a newer one has already committed: the failure
// rollback must not clear the newer play's flag. The guard reports "current"
// at commit and "superseded" at rollback — the window in which a newer play
// can land — and the rollback then leaves the flag set.
#[tokio::test]
async fn play_url_rollback_leaves_a_newer_plays_flag_alone() {
    let (service, state) =
        service_with_audio(Arc::new(FailingAudio::failing_play()) as Arc<dyn AudioOutput>);

    let calls = std::cell::Cell::new(0u32);
    let is_current = || {
        let call = calls.get();
        calls.set(call + 1);
        call == 0
    };

    let error = service.play_url(PREVIEW_URL, is_current).await.unwrap_err();

    assert_eq!(error.to_string(), "the audio device is gone");
    assert_playback_state(&state, Some(&format!("url:{PREVIEW_URL}")), true).await;
    // Two calls: the commit guard and the rollback guard. A missing rollback
    // would consult the guard once and leave the assertion above green.
    assert_eq!(calls.get(), 2);
}

// Like a track play, a URL play reply can complete after a newer one has
// already committed. The guard runs under the transport and state locks
// before anything is written, so a superseded reply must leave the newer
// URL as the current track and must not start the older one alongside it.
#[tokio::test]
async fn a_superseded_url_play_leaves_the_newer_url_in_place() {
    let (service, state, recording) = recording_service();
    let newer = "https://example.test/newer.mp3";
    let older = "https://example.test/older.mp3";

    service.play_url(newer, || true).await.unwrap();
    service
        .play_url(older, || false)
        .await
        .expect("a superseded reply reports success without playing");

    assert_playback_state(&state, Some(&format!("url:{newer}")), true).await;
    assert_eq!(
        recording.calls(),
        vec![
            AudioCall::SetVolume(0.5),
            AudioCall::SetBalance(0.0),
            AudioCall::SetEqualizer(EqSnapshot::default()),
            AudioCall::Play(newer.to_string()),
        ],
        "the older URL must not reach the backend"
    );
    assert!(service.has_remembered_preview());
}

// `play_url` starts the backend as `set_volume -> set_balance ->
// set_equalizer -> play`, at the sliders' values. A backend that cannot set
// the gain must stop the chain before it starts the URL, or the stream would
// sound at rodio's full-volume default while the play reports failure. The
// recorded calls pin both the surfaced error and that `play` was never
// reached; the one issued command carries the state's default volume.
#[tokio::test]
async fn play_url_does_not_start_the_url_when_the_volume_cannot_be_set() {
    let audio = Arc::new(RejectingAudio::new(RejectedCommand::SetVolume));
    let (service, state) = service_with_audio(Arc::clone(&audio) as Arc<dyn AudioOutput>);

    let error = service.play_url(PREVIEW_URL, || true).await.unwrap_err();

    assert_eq!(error.to_string(), "the audio device is gone");
    assert_playback_state(&state, Some(&format!("url:{PREVIEW_URL}")), false).await;
    assert!(
        !service.has_remembered_preview(),
        "a URL whose start was refused leaves no URL to restart"
    );
    assert_eq!(audio.calls(), vec![AudioCall::SetVolume(0.5)]);
}

// A backend that cannot set the balance must stop after the volume and before
// the curve and the play: starting the URL anyway would sound it at the wrong
// stereo image while reporting failure. The recorded calls pin the order up to
// the rejection and that nothing past it ran.
#[tokio::test]
async fn play_url_does_not_start_the_url_when_the_balance_cannot_be_set() {
    let audio = Arc::new(RejectingAudio::new(RejectedCommand::SetBalance));
    let (service, state) = service_with_audio(Arc::clone(&audio) as Arc<dyn AudioOutput>);

    let error = service.play_url(PREVIEW_URL, || true).await.unwrap_err();

    assert_eq!(error.to_string(), "the audio device is gone");
    assert_playback_state(&state, Some(&format!("url:{PREVIEW_URL}")), false).await;
    assert!(
        !service.has_remembered_preview(),
        "a URL whose start was refused leaves no URL to restart"
    );
    assert_eq!(
        audio.calls(),
        vec![AudioCall::SetVolume(0.5), AudioCall::SetBalance(0.0)],
        "the start chain must stop at the rejected balance"
    );
}

// The equalizer is the last value forwarded before `play`, so a refused curve
// must leave the URL unstarted rather than sound it at a stale or default
// curve. The recorded calls pin the exact prefix and that `play` was never
// reached.
#[tokio::test]
async fn play_url_does_not_start_the_url_when_the_equalizer_cannot_be_set() {
    let audio = Arc::new(RejectingAudio::new(RejectedCommand::SetEqualizer));
    let (service, state) = service_with_audio(Arc::clone(&audio) as Arc<dyn AudioOutput>);

    let error = service.play_url(PREVIEW_URL, || true).await.unwrap_err();

    assert_eq!(error.to_string(), "the audio device is gone");
    assert_playback_state(&state, Some(&format!("url:{PREVIEW_URL}")), false).await;
    assert!(
        !service.has_remembered_preview(),
        "a URL whose start was refused leaves no URL to restart"
    );
    assert_eq!(
        audio.calls(),
        vec![
            AudioCall::SetVolume(0.5),
            AudioCall::SetBalance(0.0),
            AudioCall::SetEqualizer(EqSnapshot::default()),
        ],
        "the start chain must stop at the rejected equalizer"
    );
}

// A URL play commits the synthetic `url:<url>` track and hands exactly that
// URL to the injected backend at the sliders' values, so a regression that
// dropped the URL (or replayed a stale preview instead) fails here.
#[tokio::test]
async fn play_url_starts_the_url_through_the_audio_backend() {
    let (service, state, recording) = recording_service();

    service.play_url(PREVIEW_URL, || true).await.unwrap();

    assert_preview_calls(&recording.calls(), &[]);
    let expected = format!("url:{PREVIEW_URL}");
    assert_playback_state(&state, Some(&expected), true).await;
}

// A cleartext URL must fail through the same preview seam `play_track` uses,
// before shared state is touched: the playing preview keeps playing and the
// backend records no second play.
#[tokio::test]
async fn play_url_rejects_a_cleartext_url_without_touching_state() {
    let (service, state, recording) = recording_service_with_preview().await;

    let error = service
        .play_url("http://example.test/stream.mp3", || true)
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "preview URL must use the https scheme (got \"http://example.test/stream.mp3\")"
    );
    assert_preview_calls(&recording.calls(), &[]);
    assert_playback_state(&state, Some("song-1"), true).await;
}

// An internal address literal is an SSRF target, so the URL must be refused
// before the backend ever fetches it, leaving the playing preview alone.
#[tokio::test]
async fn play_url_rejects_an_internal_host_without_touching_state() {
    let (service, state, recording) = recording_service_with_preview().await;

    let error = service
        .play_url("https://127.0.0.1/stream.mp3", || true)
        .await
        .unwrap_err();

    assert_eq!(
        error.to_string(),
        "preview URL must not target an internal address (got \"https://127.0.0.1/stream.mp3\")"
    );
    assert_preview_calls(&recording.calls(), &[]);
    assert_playback_state(&state, Some("song-1"), true).await;
}

// A URL play superseded before it commits — the user selected a track while
// this one waited for the transport lock — must neither replace that track nor
// start audio. The guard reports "superseded" once, at the commit.
#[tokio::test]
async fn play_url_superseded_before_commit_leaves_state_and_backend_alone() {
    let (service, state, recording) = recording_service();

    service.play_url(PREVIEW_URL, || false).await.unwrap();

    assert!(recording.calls().is_empty());
    assert_playback_state(&state, None, false).await;
}
