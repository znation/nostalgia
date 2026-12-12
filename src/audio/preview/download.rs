//! The finite preview download: the request, the capped body read, and the
//! MP4/AAC decode, with every failure naming the asset it came from.

use std::io::Cursor;
use std::sync::Arc;

use super::DecodedPreview;
use crate::music_error::AppleMusicError;

/// The largest preview body, in both wire and decoded bytes,
/// [`super::fetch_audio_cached`]'s finite branch accepts.
///
/// `ureq`'s `Body::read_to_vec` cap counts the bytes on the wire, not the
/// bytes its gzip decoder produces: the limiter sits under the decoder, so a
/// small `Content-Encoding: gzip` body can expand without bound and exhaust
/// memory. The download reads through [`crate::http::read_capped_body`], which
/// keeps the wire limit through `Body::with_config` and additionally reads the
/// decoded stream through this cap (see [`super::fetch_audio_cached`]). Ten
/// mebibytes matches `ureq`'s wire cap and is well above an Apple Music preview
/// (about a mebibyte for 30 seconds of AAC). The shared read sets the wire limit
/// one byte above this cap so a body of exactly the cap reaches EOF instead of
/// tripping the limit on its last byte; its decoded length check still rejects
/// anything above the cap.
pub(in crate::audio) const MAX_PREVIEW_BYTES: u64 = 10 * 1024 * 1024;

/// Sends the preview request through `agent` and checks its status, so every
/// fetch starts from a success response or a named failure.
///
/// Every failure names `url`, so a failed play's stderr report says which
/// asset did not download rather than only that a download failed. `url` is
/// escaped (see [`escaped_url`]): it is API-supplied text, and the seam's
/// `preview_url_problem` rejects only the Cc control category, so a Unicode
/// format character would otherwise reach the report raw. This is the only
/// place a request is sent, so [`super::fetch_audio_cached`]'s two agents — and the
/// two requests an open-ended body costs — report the same failures.
pub(super) fn open_preview(
    agent: &ureq::Agent,
    url: &str,
) -> Result<ureq::http::Response<ureq::Body>, AppleMusicError> {
    let response = agent.get(url).call().map_err(|error| {
        AppleMusicError::new(format!(
            "downloading the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(AppleMusicError::new(format!(
            "the preview download from {} returned HTTP {status}",
            escaped_url(url)
        )));
    }
    Ok(response)
}

/// The preview URL as a failure message carries it: debug-escaped, so a
/// Unicode format character such as the right-to-left override cannot reach
/// the terminal raw. The seam's `preview_url_problem` rejects `char::is_control`
/// characters, which is only the Cc category, so a Cf character passes it;
/// escaping here closes every failure message at the sink instead. Ordinary
/// URL text (letters, digits, punctuation) is unchanged, so a plain failure
/// still reads naturally.
pub(super) fn escaped_url(url: &str) -> impl std::fmt::Display + '_ {
    url.escape_debug()
}

/// Reads a finite response body through the capped download (see
/// [`MAX_PREVIEW_BYTES`] for the wire and decoded caps), naming `url` on every
/// failure the read can raise.
pub(super) fn read_capped_preview_body(
    body: &mut ureq::Body,
    url: &str,
) -> Result<Vec<u8>, AppleMusicError> {
    crate::http::read_capped_body(body, MAX_PREVIEW_BYTES, false).map_err(|error| {
        if matches!(error, crate::http::CappedBodyReadError::TooLong) {
            return AppleMusicError::new(format!(
                "the downloaded preview from {} is larger than the {} MiB cap",
                escaped_url(url),
                MAX_PREVIEW_BYTES / (1024 * 1024)
            ));
        }
        AppleMusicError::new(format!(
            "reading the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })
}

/// Decodes an encoded preview body, recording its length for the bitrate
/// readout.
///
/// `url` names the asset the body came from, so a decode failure names it too —
/// including a replay's cached body, whose URL is the only hint at which track's
/// preview would not decode (see [`super::PreviewCache`]). Like [`open_preview`]'s
/// failures, the message escapes `url` with [`escaped_url`] so a Unicode
/// format character in it cannot reach the terminal raw.
pub(super) fn decode_preview(
    url: &str,
    body: Arc<[u8]>,
) -> Result<DecodedPreview, AppleMusicError> {
    let encoded_bytes = u64::try_from(body.len()).unwrap_or(u64::MAX);
    let source = rodio::Decoder::new_mp4(Cursor::new(Arc::clone(&body))).map_err(|error| {
        AppleMusicError::new(format!(
            "decoding the preview from {} failed: {error}",
            escaped_url(url)
        ))
    })?;
    Ok(DecodedPreview {
        source,
        encoded_bytes,
        body,
    })
}
