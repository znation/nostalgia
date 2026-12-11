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
