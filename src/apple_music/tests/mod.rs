use super::address::{ip_is_internal, is_numeric_host_form};
use super::playback::play::{play_log_line, resume_seek_failure_report};
use super::threads::{
    REST_THREAD, SIGN_IN_THREAD, off_thread, off_thread_with, off_thread_with_cap,
    spawn_sign_in_thread, start_sign_in_with, startup_token,
};
use super::validation::{IdKind, ensure_id_is_valid, preview_url_problem};
use super::*;
use crate::audio::{AudioOutput, EqSnapshot};
use crate::library::{Album, Artist, Playlist, Song};
use crate::sample_library::sample_library;
use crate::state::TransportMode;
use crate::test_support::{
    AudioCall, EMPTY_DATA_BODY, FailingAudio, FailingCommand, PREVIEW_URL, RecordingAudio,
    RecordingReporter, StubTransport, assert_call_urls, assert_ids, assert_preview_calls,
    assert_single_call, assert_single_call_with_session, catalog_session, record_call,
    rest_session, sample_album, sample_artist, sample_song, sign_in_session,
    user_token_without_storefront,
};
use std::time::Duration;

mod fixtures;
pub(in crate::apple_music::tests) use fixtures::*;

mod validation;

mod browse_sample;

mod browse_sample_search;

mod browse_rest;

mod browse_rest_albums;

mod browse_rest_empty_library;

mod browse_rest_favorite_artists;

mod browse_rest_playlist_writes;

mod browse_rest_search;

mod song_resolution;

mod recently_added_and_played;

mod play_track;

mod play_url;

mod audio_forwarding;

mod transport;

mod threads_and_session;

mod startup_browser_flow;
