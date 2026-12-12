//! The process-wide `ureq` agents preview playback downloads through: the
//! bounded, guarded preview agent and the streaming agent whose body reads stay
//! unbounded so a live stream can play for hours.

use std::sync::OnceLock;
use std::time::Duration;

#[cfg(test)]
use ureq::unversioned::resolver::DefaultResolver;
use ureq::unversioned::resolver::Resolver;
use ureq::unversioned::transport::DefaultConnector;

use super::PREVIEW_TIMEOUT;
use super::PublicAddressResolver;
use crate::http::config_builder_with_timeout;

/// The process-wide [`ureq::Agent`] the audio worker downloads previews
/// through, so consecutive plays reuse its pooled connection. It carries
/// [`PREVIEW_TIMEOUT`] as its global timeout, so a stalled server cannot block
/// the worker forever, refuses to follow a redirect, so a preview URL that
/// passed `preview_url_problem`'s one-time host check cannot be bounced to an
/// address that check refused, and resolves through [`PublicAddressResolver`],
/// so a hostname the URL names is refused when it resolves to an internal
/// address rather than only when the URL spells one as a literal. It is built
/// with no proxy, so that resolver always sees the preview host.
pub(in crate::audio) fn preview_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| preview_agent_with_timeout(PREVIEW_TIMEOUT))
}

/// [`preview_agent`]'s builder, with an injectable bound so a test can build
/// the same guarded agent without waiting out [`PREVIEW_TIMEOUT`].
///
/// The proxy is disabled so `ureq` resolves the preview host itself. With an
/// environment proxy configured (`HTTPS_PROXY`/`ALL_PROXY`), `ureq` sends the
/// target hostname to the proxy and never consults [`PublicAddressResolver`],
/// which would bypass the guard; a proxy that resolves the target differently
/// (DNS rebinding) would also defeat a local pre-check.
pub(in crate::audio) fn preview_agent_with_timeout(timeout: Duration) -> ureq::Agent {
    ureq::Agent::with_parts(
        config_builder_with_timeout(timeout).proxy(None).build(),
        DefaultConnector::default(),
        PublicAddressResolver::default(),
    )
}

/// The agent the audio worker streams open-ended bodies through.
///
/// [`preview_agent`]'s [`PREVIEW_TIMEOUT`] global bound is end-to-end — it
/// would cut an open-ended radio body thirty seconds into the stream, mid
/// playback. This agent therefore carries no global timeout, so the stream
/// reads are unbounded, while everything before the body keeps its guard:
/// the connect and response-header phases are bounded at [`PREVIEW_TIMEOUT`]
/// each, so a server that accepts the connection or accepts the request and
/// then stalls cannot block the worker forever (the body itself is only ever
/// reached after [`super::download::open_preview`]'s status check, on a response whose headers
/// already arrived). Like [`preview_agent`] it follows no redirect, refuses
/// to resolve an internal address through [`PublicAddressResolver`], and
/// disables the proxy so that resolver always sees the target host.
pub(in crate::audio) fn stream_agent() -> &'static ureq::Agent {
    static AGENT: OnceLock<ureq::Agent> = OnceLock::new();
    AGENT.get_or_init(|| stream_agent_with_timeout(PREVIEW_TIMEOUT))
}

/// [`stream_agent`]'s builder, with an injectable bound so a test can build
/// the same guarded agent without waiting out [`PREVIEW_TIMEOUT`].
pub(in crate::audio) fn stream_agent_with_timeout(bound: Duration) -> ureq::Agent {
    stream_agent_with(bound, PublicAddressResolver::default())
}

/// [`stream_agent_with_timeout`]'s parts, with the resolver a parameter so a
/// test can swap in the default resolver: loopback fixtures serve the bodies
/// the guard exists to refuse in production, and the guard itself is pinned
/// directly on [`stream_agent`] by the resolver tests.
#[cfg(test)]
pub(in crate::audio) fn stream_agent_for_tests(bound: Duration) -> ureq::Agent {
    stream_agent_with(bound, DefaultResolver::default())
}

fn stream_agent_with(bound: Duration, resolver: impl Resolver + 'static) -> ureq::Agent {
    ureq::Agent::with_parts(
        config_builder_with_timeout(bound)
            .timeout_global(None)
            .timeout_connect(Some(bound))
            .timeout_recv_response(Some(bound))
            .proxy(None)
            .build(),
        DefaultConnector::default(),
        resolver,
    )
}
