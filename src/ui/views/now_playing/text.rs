//! Pure text resolution and formatting for the Now Playing bar: the label,
//! artist, playlist number prefix, elapsed and total readouts, the marquee
//! window, and the status row's bitrate/sample-rate prefix and channel label
//! pair. Everything here is data in, string out, so it is testable without an
//! iced renderer; the widgets that draw these strings live in [`super`].

use std::borrow::Cow;
use std::collections::HashMap;
use std::time::Duration;

use crate::audio::PlaybackFormat;

/// The LCD's character budget for the number-prefixed artist/title line: sized
/// to keep an overlong line inside the window beside the glyph slot and the
/// time readout at the title line's right end. A line that fits renders still
/// and borrowed; a longer one scrolls through [`marquee_text`].
pub(in crate::ui::views) const MARQUEE_WIDTH: usize = 22;

/// What separates the end of a scrolling line from its next repeat, like Winamp's.
const MARQUEE_SEPARATOR: &str = "  ***  ";

/// The number of characters the Now Playing line occupies: the playlist
/// number prefix's characters, the label's characters, plus the artist's and
/// the three characters of the `" - "` separator that joins them.
///
/// The bar shows the line whole while it fits [`MARQUEE_WIDTH`] and windows it
/// when it does not, so this is the one measure both the view and the marquee
/// timer read — the timer's scrolling ticks run only while the line is too
/// long, and the view windows exactly the lines the timer scrolls.
pub(in crate::ui::views) fn display_len(label: &str, artist: &str, number: &str) -> usize {
    number.chars().count()
        + label.chars().count()
        + if artist.is_empty() {
            0
        } else {
            artist.chars().count() + 3
        }
}

/// Whether the Now Playing line is too long for the LCD's character budget
/// and so has to scroll: the number prefix plus the combined artist and title
/// exceed [`MARQUEE_WIDTH`] characters.
///
/// The marquee timer scrolls only while this holds. A line that fits is shown
/// whole, so ticking for it would advance an offset the view ignores — and
/// every tick makes iced rebuild the whole visible screen, the library panel
/// included while it shows. A volume flash can also run the timer, but it
/// holds the offset rather than advancing it; a fade-out runs it too, advancing
/// the offset except while a flash holds it (the view ignores the offset for a
/// line that fits).
pub fn needs_marquee(label: &str, artist: &str, number: &str) -> bool {
    display_len(label, artist, number) > MARQUEE_WIDTH
}

/// Window-space pixels of horizontal drag that scroll the marquee by one character: roughly one
/// glyph of the size-20 LCD text.
pub const TITLE_DRAG_PX_PER_CHAR: f32 = 10.0;

/// The period [`marquee_text`] wraps on: the Now Playing line's [`display_len`] plus the
/// [`MARQUEE_SEPARATOR`] before it repeats.
pub fn marquee_cycle_len(label: &str, artist: &str, number: &str) -> usize {
    display_len(label, artist, number) + MARQUEE_SEPARATOR.chars().count()
}

/// The marquee offset after dragging the title `dx` pixels from `start`: one character per
/// [`TITLE_DRAG_PX_PER_CHAR`], truncated toward zero, wrapping on `cycle`. Dragging left (negative
/// `dx`) reveals later characters, so the text follows the pointer. `cycle` must be nonzero.
pub fn dragged_marquee_offset(start: usize, dx: f32, cycle: usize) -> usize {
    let steps = (-dx / TITLE_DRAG_PX_PER_CHAR).trunc() as i64;
    ((start % cycle) as i64 + steps).rem_euclid(cycle as i64) as usize
}

/// Returns the `width`-character window of `text` starting at `offset % cycle`, where `cycle` is
/// the line plus the trailing [`MARQUEE_SEPARATOR`]. A line that fits `width` is returned
/// unchanged, so the caller's common case stays still and never shows the separator; an overlong
/// line wraps through the separator back to its start. Counts characters, not bytes, so a
/// non-ASCII title windows on character boundaries.
pub(in crate::ui::views) fn marquee_text(text: &str, offset: usize, width: usize) -> String {
    if text.chars().count() <= width {
        return text.to_string();
    }
    let cycle: Vec<char> = text.chars().chain(MARQUEE_SEPARATOR.chars()).collect();
    let start = offset % cycle.len();
    (0..width)
        .map(|position| cycle[(start + position) % cycle.len()])
        .collect()
}

/// Which time the Now Playing LCD's time readout shows. The mode
/// is presentation-only: it changes nothing about playback or the compact
/// strips' totals, and the player keeps it across Pause, Stop, Next/Previous, and a new
/// selection until the readout is clicked again.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TimeDisplay {
    /// The elapsed playback position, the default (`00:53`).
    #[default]
    Elapsed,
    /// The time left in the track (`-02:37`).
    Remaining,
}

impl TimeDisplay {
    /// The other mode: [`Self::Elapsed`] becomes [`Self::Remaining`] and back.
    pub fn toggled(self) -> Self {
        match self {
            Self::Elapsed => Self::Remaining,
            Self::Remaining => Self::Elapsed,
        }
    }
}

/// A track the Now Playing bar knows about: the playlist number prefix, title,
/// and artist it renders and the formatted length it shows beside them.
/// Recorded when a track is played, so the bar keeps naming and timing the
/// playing track after the user browses to a different album, and recorded
/// again at launch for the restored last-played track (which was never played
/// this run). The File info panel also builds an ephemeral entry for a
/// song-list selection through [`KnownTrack::from_song`], never storing it in
/// the played-tracks index.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KnownTrack {
    /// The track's title, without the artist (the bar renders [`Self::artist`] separately).
    pub title: String,
    /// The performing artist's display name; `""` means the source supplied
    /// no artist, and the Now Playing bar falls back to the title alone.
    pub artist: String,
    /// The album's title; `""` means the source supplied none, and the File
    /// info panel leaves the album line out.
    pub album: String,
    /// The track's release year, copied from [`crate::library::Song::year`];
    /// `None` means the source supplied none, and the File info panel leaves
    /// the year line out.
    pub year: Option<u16>,
    /// The track's primary genre, copied from [`crate::library::Song::genre`];
    /// `""` means the source supplied none, and the File info panel leaves the
    /// genre line out.
    pub genre: String,
    /// The track's album position, copied from [`crate::library::Song::track_number`]; `None` means
    /// the source supplied none, and the File info panel leaves the track-number line out.
    pub track_number: Option<u32>,
    /// The track's disc, copied from [`crate::library::Song::disc_number`]; `None` means the
    /// source supplied none, and the File info panel leaves the disc-number line out.
    pub disc_number: Option<u32>,
    /// The track's composer, copied from [`crate::library::Song::composer`]; `""` means the
    /// source supplied none, and the File info panel leaves the composer line out.
    pub composer: String,
    /// The track's content rating, copied from [`crate::library::Song::content_rating`]; `None`
    /// means the source supplied none, and the File info panel leaves the rating line out.
    pub content_rating: Option<crate::library::ContentRating>,
    /// The cached `"<n>. "` prefix naming the track's 1-based position in the
    /// list row that selected it; `""` when no number is known.
    pub number: String,
    /// The track's formatted length ([`crate::ui::views::format_track_time`]), cached when the
    /// track is recorded so a per-frame bar refresh borrows it instead of
    /// formatting the same duration again.
    pub time: String,
    /// The track's raw length in milliseconds, the value the remaining
    /// readout subtracts the playback position from; `0` means the source
    /// supplied no duration.
    pub duration_ms: u64,
    /// The track's cover-art URL; `None` means the source supplied none. The
    /// File info panel fetches and draws it, and a missing URL leaves the
    /// panel's text unchanged.
    pub artwork_url: Option<String>,
}

impl KnownTrack {
    /// Builds the entry a [`crate::library::Song`] maps to, so every production
    /// site that turns a song into a known track shares one field mapping and
    /// they cannot drift apart. Every field maps exactly as `track_selected`'s
    /// original struct literal did.
    ///
    /// `number` is the caller-supplied `"<n>. "` playlist prefix: the play path
    /// passes the 1-based position of the row that selected the track; paths
    /// with no playlist position pass `""` (the panel never renders the
    /// prefix), while the title-format preview passes `"1. "` for its sample
    /// entry. A display format line (`256 KBPS  44 KHZ
    /// STEREO`) is not part of the entry: the panel draws it beside the entry,
    /// from the loaded preview's `PlaybackFormat`, which an entry alone cannot
    /// report.
    pub fn from_song(song: &crate::library::Song, number: String) -> Self {
        Self {
            title: song.title.clone(),
            artist: song.artist.clone(),
            album: song.album.clone(),
            year: song.year,
            genre: song.genre.clone(),
            track_number: song.track_number,
            disc_number: song.disc_number,
            composer: song.composer.clone(),
            content_rating: song.content_rating,
            number,
            time: crate::ui::views::format_track_time(song.duration_ms),
            duration_ms: song.duration_ms,
            artwork_url: song.artwork_url.clone(),
        }
    }
}

/// The stream URL a synthetic `url:<url>` current-track id carries: the id
/// with exactly one leading `url:` prefix stripped, only when a non-empty
/// remainder follows. `AppleMusicService::play_url` commits that synthetic id
/// for a URL played from the Play URL panel, and a stream never enters the
/// known-track index, so this is the one place the internal marker becomes a
/// display name: the Now Playing bar's label, the iced window title, and the
/// `now-playing` query all name the stream by this URL. The URL renders as the
/// validated string itself — no scheme stripping, and no title-format
/// application, because a stream has no number, artist, or title fields for
/// the format's tokens. A bare `url:` id with no remainder (unreachable
/// through `play_url`, which validates a non-blank URL before commit, but
/// constructible in state and in tests) and every other id yield `None`, and
/// their raw ids stay the display.
pub fn stream_url(id: &str) -> Option<&str> {
    id.strip_prefix("url:").filter(|rest| !rest.is_empty())
}

/// The Now Playing bar label: the title of `current_track` when `tracks` knows
/// it; the stream's URL for a `url:`-prefixed synthetic id (see [`stream_url`]);
/// the raw id for any other unknown id; "Nothing" when no track is current
/// (Stop keeps the interrupted track's title). `tracks` is the player's known
/// id→track index, so this per-frame resolution is a single map get rather
/// than a scan of every song the player has ever loaded. The result borrows
/// the title from `tracks` (or the `"Nothing"` literal) in the common cases,
/// so a per-frame refresh allocates only for the fallback cases — a stream URL
/// or a raw unknown id, copied into the label as today's raw-id fallback did
/// — instead of cloning the title on every view. Pure data → `Cow` so the
/// title resolution is testable without an iced renderer.
pub fn now_playing_label<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
) -> Cow<'a, str> {
    match current_track {
        Some(id) => known_track_for(tracks, Some(id))
            .map(|track| Cow::Borrowed(track.title.as_str()))
            .unwrap_or_else(|| Cow::Owned(stream_url(id).unwrap_or(id).to_string())),
        None => Cow::Borrowed("Nothing"),
    }
}

/// Looks up the [`KnownTrack`] for `current_track` in `tracks`, returning `None` when no track is
/// current or the id is unknown. Shared by [`now_playing_label`], [`now_playing_artist`],
/// [`now_playing_number`], [`now_playing_elapsed`], and [`now_playing_time`] so the five stay in
/// sync on the lookup.
fn known_track_for<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
) -> Option<&'a KnownTrack> {
    current_track.and_then(|id| tracks.get(id))
}

/// The Now Playing bar's artist for `current_track`: the artist of the track
/// `tracks` knows, or the `""` literal when the track is unknown or none is
/// current. Mirrors [`now_playing_label`], so resolving the artist adds no
/// per-frame `String` allocation — the known case borrows from `tracks`.
/// Pure data → `Cow` so the artist resolution is testable without an iced
/// renderer.
pub fn now_playing_artist<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
) -> Cow<'a, str> {
    known_track_for(tracks, current_track)
        .map(|track| Cow::Borrowed(track.artist.as_str()))
        .unwrap_or(Cow::Borrowed(""))
}

/// The Now Playing bar's playlist number prefix for `current_track`: the
/// cached `"<n>. "` in [`KnownTrack::number`] for the row that selected it, or
/// the `""` literal when the track is unknown or none is current. Mirrors
/// [`now_playing_label`] and [`now_playing_artist`], so resolving the prefix
/// adds no per-frame `String` allocation — the known case borrows from
/// `tracks`. Pure data → `Cow` so the resolution is testable without an iced
/// renderer.
pub fn now_playing_number<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
) -> Cow<'a, str> {
    known_track_for(tracks, current_track)
        .map(|track| Cow::Borrowed(track.number.as_str()))
        .unwrap_or(Cow::Borrowed(""))
}

/// The compact strips' length readout for `current_track` — the library
/// footer, the shade strip, and the playlist strip: the plain total cached in
/// [`KnownTrack::time`], or `"--:--"` when the track is unknown or none is
/// current. The LCD's title line no longer carries it; its right end shows
/// [`now_playing_elapsed`]'s readout instead. A reported playback position never changes
/// this readout; it drives [`now_playing_elapsed`] instead. The known case
/// borrows from `tracks`, so a per-frame bar refresh formats and allocates
/// nothing. Mirrors [`now_playing_label`], [`now_playing_artist`], and
/// [`now_playing_elapsed`]. Pure data → `Cow` so the resolution is testable
/// without an iced renderer.
pub fn now_playing_time<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
) -> Cow<'a, str> {
    known_track_for(tracks, current_track)
        .map(|track| Cow::Borrowed(track.time.as_str()))
        .unwrap_or(Cow::Borrowed("--:--"))
}

/// The Now Playing bar's time readout for `current_track`, as chosen by `display`:
/// elapsed `MM:SS` (the default) or the remaining time with a leading `-`. In
/// [`TimeDisplay::Elapsed`] the backend-reported position formats as zero-padded `MM:SS` when there
/// is one (`"00:53"`), `"00:00"` when the track is known but no position is reported (no preview
/// loaded, a failed start, or a backend that cannot answer), or `"--:--"` when the track is unknown
/// or none is current. In [`TimeDisplay::Remaining`] a known track with a length reads `-MM:SS`
/// counting down from that length, treating a missing position as zero so a stopped track computes
/// its full length remaining (which the stopped view then paints transparent); a missing position
/// past the length saturates at `"-00:00"`, and a known track whose source supplied no length
/// (`duration_ms == 0`) or an unknown/absent track reads the `"--:--"` placeholder. Mirrors
/// [`now_playing_label`], [`now_playing_artist`], and [`now_playing_time`]. The placeholder cases
/// borrow static strings, while a reported position allocates its formatted `String`. Pure data →
/// `Cow` so the resolution is testable without an iced renderer.
pub fn now_playing_elapsed<'a>(
    tracks: &'a HashMap<String, KnownTrack>,
    current_track: Option<&str>,
    position: Option<Duration>,
    display: TimeDisplay,
) -> Cow<'a, str> {
    let Some(track) = known_track_for(tracks, current_track) else {
        return Cow::Borrowed("--:--");
    };
    match display {
        TimeDisplay::Elapsed => match position {
            Some(position) => Cow::Owned(format_lcd_elapsed(duration_millis(position))),
            None => Cow::Borrowed("00:00"),
        },
        TimeDisplay::Remaining => {
            if track.duration_ms == 0 {
                return Cow::Borrowed("--:--");
            }
            let position_ms = position.map(duration_millis).unwrap_or(0);
            Cow::Owned(format_lcd_remaining(
                track.duration_ms.saturating_sub(position_ms),
            ))
        }
    }
}

/// `duration` in milliseconds, saturating at [`u64::MAX`] rather than wrapping
/// for a position that large (which no real preview reaches).
fn duration_millis(duration: Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}

/// Formats an elapsed playback position in milliseconds as the LCD's zero-padded `MM:SS` form, so
/// `0` reads `"00:00"`, `53_000` reads `"00:53"`, and `192_000` reads `"03:12"`. Minutes are
/// unbounded, so an hour or more reads `"60:00"`/`"61:05"` rather than rolling over.
pub fn format_lcd_elapsed(position_ms: u64) -> String {
    let total_seconds = position_ms / 1000;
    format!("{:02}:{:02}", total_seconds / 60, total_seconds % 60)
}

/// Formats a remaining time in milliseconds as the LCD's countdown form with
/// a leading `-`, so `0` reads `"-00:00"`, `157_000` reads `"-02:37"`, and
/// `3_600_000` reads `"-60:00"`. Shares [`format_lcd_elapsed`]'s unbounded
/// minutes and zero padding after the sign.
pub fn format_lcd_remaining(remaining_ms: u64) -> String {
    format!("-{}", format_lcd_elapsed(remaining_ms))
}

/// Formats a loaded preview's bitrate and sample rate as the LCD status row's
/// prefix, `"{kbps} KBPS  {khz} KHZ"` (for example `256 KBPS  44 KHZ`). The
/// rate is truncated to whole kilohertz (`44_100` reads `44`, `48_000` reads
/// `48`), and the bitrate is omitted when the backend could not compute it,
/// leaving `44 KHZ`. The row draws the channel labels beside this prefix. Pure
/// so the formatting is testable without an iced renderer.
pub fn format_playback_prefix(format: PlaybackFormat) -> String {
    let rate = format!("{} KHZ", format.sample_rate_hz / 1000);
    match format.bitrate_kbps {
        Some(kbps) => format!("{kbps} KBPS  {rate}"),
        None => rate,
    }
}

/// Names the loaded preview's channel mode: one channel is `MONO` and any
/// other count is `STEREO`. Pure so the row's label mapping is testable
/// without an iced renderer.
pub fn channel_mode_label(channels: u16) -> &'static str {
    if channels == 1 { "MONO" } else { "STEREO" }
}
