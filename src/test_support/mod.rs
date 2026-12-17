//! Test-only fixtures and assertions shared across the crate's unit tests.
//!
//! One submodule per kind of helper, re-exported here so callers keep naming
//! `crate::test_support::<item>`:
//!
//! - `fixtures`: the sample `Artist`/`Album`/`Song`/`Playlist`/`SavedPlaylist`
//!   values, stepping fixtures, the shared preview URL, the sign-in session
//!   fixtures, and the `"Rock"` preset.
//! - `assertions`: the serde-contract assertions and the id-list assertion.
//! - `transport`: the recording `HttpTransport` stub.
//! - `audio`: the recording `AudioOutput` fake, its call log, and its
//!   assertion helpers.
//! - `failing_audio`: the `AudioOutput` fake that refuses named commands.
//! - `loopback`: the loopback HTTP server fixtures and gzip builders.
//! - `reporter`: the recording `Reporter` stub for the service's failure paths.
//! - `fs`: unique scratch directories and file-age fixtures.
//! - `gate`: the shared entered/release gate that holds one fake operation
//!   in flight while a test watches the work queue up behind it.
//!
//! They live in one named module rather than inside `library` so the data
//! model module stays only the model; every item here is compiled only for
//! tests.

mod assertions;
mod audio;
mod failing_audio;
mod fixtures;
mod fs;
mod gate;
mod ipc;
mod loopback;
mod reporter;
mod transport;

pub(crate) use assertions::*;
pub(crate) use audio::*;
pub(crate) use failing_audio::*;
pub(crate) use fixtures::*;
pub(crate) use fs::*;
pub(crate) use gate::*;
pub(crate) use ipc::*;
pub(crate) use loopback::*;
pub(crate) use reporter::*;
pub(crate) use transport::*;
