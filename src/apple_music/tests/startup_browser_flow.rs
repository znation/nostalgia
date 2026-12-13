//! What the startup browser flow does with the cached rows and the saved
//! sign-in, and which line it reports when it skips or reuses one: the
//! previous account's cache is dropped before the flow starts, a reused saved
//! sign-in keeps it, and a skipped or unusable one names its reason.

use super::*;

// A unique private directory for a startup cache test, removed by the caller.
use crate::test_support::scratch_dir as startup_cache_scratch;

// The startup browser flow is a sign-in flow like the panel's `Sign in again`:
// it can end in another account than the cached rows came from, so the cache
// must be cleared before the flow starts. The clear publishes an empty file
// (so another player's in-memory snapshot is invalidated), not a removal. The
// starter asserts that from inside the flow, which is the first moment a
// session could be stored and a fetch issued under the new account.
#[test]
fn the_startup_browser_flow_drops_the_cached_rows_before_it_starts() {
    let root = startup_cache_scratch("browser-flow");
    let settings = root.join("settings.ini");
    let cache = crate::settings::cache::BrowseCache::beside_settings(Some(&settings));
    let cache_file = root.join(crate::settings::cache::CACHE_FILE_NAME);
    std::fs::write(&cache_file, "{\"artists\":[]}").unwrap();
    let cache_file_at_start = cache_file.clone();

    let service = init_service_with(
        Arc::new(Mutex::new(AppState::default())),
        Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
        Arc::new(RecordingReporter::new()) as Arc<dyn super::Reporter>,
        Ok("ey1.dev.ey".to_string()),
        Some("not-a-jwt"),
        move |service, _developer_token| {
            assert_eq!(
                std::fs::read_to_string(&cache_file_at_start).unwrap(),
                "{}",
                "the previous account's cache must be empty before the flow starts"
            );
            drop(service);
        },
        &cache,
    );

    assert!(service.session().is_none());
    assert_eq!(
        std::fs::read_to_string(&cache_file).unwrap(),
        "{}",
        "the cache file is empty too"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// A reused saved sign-in names the same account the cache belongs to, so the
// offline rows stay available; the browser starter must not run.
#[test]
fn a_reused_saved_sign_in_keeps_the_cached_rows() {
    let root = startup_cache_scratch("reused");
    let settings = root.join("settings.ini");
    let cache = crate::settings::cache::BrowseCache::beside_settings(Some(&settings));
    let cache_file = root.join(crate::settings::cache::CACHE_FILE_NAME);
    std::fs::write(&cache_file, "{}").unwrap();

    let service = init_service_with(
        Arc::new(Mutex::new(AppState::default())),
        Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
        Arc::new(RecordingReporter::new()) as Arc<dyn super::Reporter>,
        Ok("ey1.dev.ey".to_string()),
        Some("ey1.user.ey"),
        |_service, _developer_token| {
            panic!("a reusable saved sign-in must not start the browser flow")
        },
        &cache,
    );

    assert!(service.session().is_some());
    assert!(
        cache_file.exists(),
        "the saved sign-in's cache belongs to the same account and is kept"
    );
    std::fs::remove_dir_all(&root).unwrap();
}

// The startup-skip route: the line naming why startup sign-in did not run is
// recorded through the reporter instead of printed to stdout alone, and the
// shared state is left exactly as the skip path expects. The environment read
// and the reporter are injected, so the process environment is untouched.
#[test]
fn a_skipped_startup_sign_in_names_its_reason_through_the_reporter_seam() {
    let recorder = Arc::new(RecordingReporter::new());
    let state = Arc::new(Mutex::new(AppState::default()));

    let service = init_service_with(
        state,
        Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
        Arc::clone(&recorder) as Arc<dyn super::Reporter>,
        Err(std::env::VarError::NotPresent),
        None,
        start_sign_in,
        &crate::settings::cache::BrowseCache::disabled(),
    );

    assert!(service.session().is_none());
    assert_eq!(
        recorder.recorded(),
        vec![(
            ReportChannel::Stdout,
            "Apple Music sign-in skipped: APPLE_MUSIC_DEVELOPER_TOKEN is not set".to_string(),
        )]
    );
}

// The saved-sign-in-reuse route: the reuse line is recorded through the
// reporter, and the session the reusable seed stored is present on the
// returned service.
#[test]
fn a_reused_saved_sign_in_is_reported_through_the_reporter_seam() {
    let recorder = Arc::new(RecordingReporter::new());
    let state = Arc::new(Mutex::new(AppState::default()));

    let service = init_service_with(
        state,
        Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
        Arc::clone(&recorder) as Arc<dyn super::Reporter>,
        Ok("ey1.dev.ey".to_string()),
        Some("ey1.user.ey"),
        start_sign_in,
        &crate::settings::cache::BrowseCache::disabled(),
    );

    assert!(service.session().is_some());
    assert_eq!(
        recorder.recorded(),
        vec![(
            ReportChannel::Stdout,
            "Apple Music sign-in skipped: the saved sign-in was reused".to_string(),
        )]
    );
}

// The saved-sign-in-refusal route: a settings file whose saved token is
// malformed must say so before the browser flow starts, otherwise the launch is
// indistinguishable from a first run and the offending `music_kit_user_token=`
// line is never pointed at. A blank line is trimmed by the settings codec to no
// token, so it takes the unset path the test above covers. The starter is
// injected so the test records that the browser flow still runs without opening
// a browser.
#[test]
fn an_unreusable_saved_sign_in_is_reported_and_the_browser_flow_still_runs() {
    for saved in ["not-a-jwt", "only.two"] {
        let recorder = Arc::new(RecordingReporter::new());
        let started = Arc::new(std::sync::Mutex::new(Vec::new()));
        let started_for_starter = Arc::clone(&started);
        let recorder_for_starter = Arc::clone(&recorder);

        let service = init_service_with(
            Arc::new(Mutex::new(AppState::default())),
            Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
            Arc::clone(&recorder) as Arc<dyn super::Reporter>,
            Ok("ey1.dev.ey".to_string()),
            Some(saved),
            move |service, developer_token| {
                assert_eq!(
                    recorder_for_starter.recorded().len(),
                    1,
                    "{saved:?} must be reported before the browser flow starts"
                );
                started_for_starter
                    .lock()
                    .unwrap_or_else(std::sync::PoisonError::into_inner)
                    .push(developer_token);
                drop(service);
            },
            &crate::settings::cache::BrowseCache::disabled(),
        );

        assert!(service.session().is_none(), "{saved:?} must not store one");
        assert_eq!(
            *started
                .lock()
                .unwrap_or_else(std::sync::PoisonError::into_inner),
            vec!["ey1.dev.ey".to_string()],
            "{saved:?} must still start the browser flow"
        );
        let recorded = recorder.recorded();
        assert_eq!(recorded.len(), 1, "{saved:?} must raise one line");
        let (channel, line) = recorded.first().unwrap();
        assert_eq!(*channel, ReportChannel::Stdout);
        assert!(
            line.starts_with("Apple Music could not reuse the saved sign-in: "),
            "{line:?} for {saved:?}"
        );
        assert!(
            line.contains("the sign-in page will open again"),
            "{line:?}"
        );
        assert!(
            line.contains("the user token"),
            "{line:?} must name the field at fault"
        );
    }
}

// The launch must not store a new account's session while the previous
// account's cached rows may still be on disk. When the cache clear does not
// finish, the browser flow is skipped and the reason is reported instead of
// opening the browser.
#[test]
fn a_startup_cache_clear_that_does_not_finish_skips_the_browser_flow() {
    use std::sync::atomic::{AtomicBool, Ordering};

    let recorder = Arc::new(RecordingReporter::new());
    let started = Arc::new(AtomicBool::new(false));
    let started_flag = Arc::clone(&started);

    let service = init_service_with_clear(
        Arc::new(Mutex::new(AppState::default())),
        Arc::new(crate::audio::SilentOutput) as Arc<dyn AudioOutput>,
        Arc::clone(&recorder) as Arc<dyn super::Reporter>,
        Ok("ey1.dev.ey".to_string()),
        None,
        move |_service, _developer_token| {
            started_flag.store(true, Ordering::SeqCst);
        },
        &crate::settings::cache::BrowseCache::disabled(),
        |_cache| false,
    );

    assert!(service.session().is_none());
    assert!(
        !started.load(Ordering::SeqCst),
        "the browser flow must not start when the cache clear did not finish"
    );
    assert!(
        recorder.recorded().iter().any(|(channel, line)| {
            *channel == ReportChannel::Stderr
                && line.contains("the offline browse cache could not be cleared")
        }),
        "the skip must be reported with the cache reason: {:?}",
        recorder.recorded()
    );
}
