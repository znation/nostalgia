//! The app model's presentation helpers: resolving what [`WinampPlayer`] holds
//! into the window title and the Now Playing bar's labels, time readouts, and
//! readout position. The views draw these; the model's own fields and
//! construction stay in [`super`], where `persist` and `timers` hold the
//! settings snapshot and the subscription predicates.

use std::borrow::Cow;
use std::time::Duration;

use super::WinampPlayer;
use crate::state::TransportMode;
use crate::ui::handlers::browse::{showing_album_list, showing_song_list};
use crate::ui::views;

/// The title `init_ui` gives iced when no known track is current.
const APP_TITLE: &str = "nostalgia";

impl WinampPlayer {
    /// The current track resolved against [`Self::known_tracks`], or `None`
    /// with no current track or an unknown id. The state lock is released
    /// before this returns.
    pub(in crate::ui) fn current_known_track(&self) -> Option<&views::KnownTrack> {
        let id = self.state.blocking_lock().current_track.clone()?;
        self.known_tracks.get(&id)
    }

    /// The showing song list's selected row: album songs (`Songs`), All Songs,
    /// or Recently Played, the three levels the File info panel resolves a
    /// selected song from. `None` on every other view or when no row is
    /// selected. Shared by [`Self::file_info_track`] and
    /// [`Self::file_info_track_id`], so the track the panel names and the id
    /// its note is keyed to cannot drift.
    fn selected_song(&self) -> Option<&crate::library::Song> {
        showing_song_list(self).and_then(|songs| songs.selected_item())
    }

    /// The track the File info panel names: the showing song list's selected
    /// row when one is picked, otherwise the current loaded track with its
    /// loaded preview's `playback_format` (which renders the panel's `Format:`
    /// line). The list is the same one `handlers::playback::track_selected`
    /// resolves presses against: album songs (`CurrentView::Songs`), All Songs
    /// (`CurrentView::AllSongs`), and Recently Played (`CurrentView::RecentlyPlayed`).
    /// A selected row builds its entry with `views::KnownTrack::from_song(song,
    /// String::new())` — an ephemeral value that is never stored into
    /// `known_tracks`, with no `Format:` line because no preview is loaded for
    /// it. Any other view, no selection, and an out-of-range index fall back to
    /// `current_known_track`.
    ///
    /// No staleness re-check is needed for a stored selection:
    /// `BrowseList::selected` already drops a selection whenever the rows are
    /// replaced (`src/ui/browse.rs`), reordered (`src/ui/browse/ordering.rs`),
    /// or removed (`src/ui/browse/removal.rs`),
    /// so an index it reports names
    /// a row of this list's current contents.
    pub(in crate::ui) fn file_info_track(
        &self,
    ) -> Option<(views::KnownTrack, Option<crate::audio::PlaybackFormat>)> {
        match self.selected_song() {
            Some(song) => Some((views::KnownTrack::from_song(song, String::new()), None)),
            None => self
                .current_known_track()
                .map(|track| (track.clone(), self.playback_format)),
        }
    }

    /// The song id of the track [`Self::file_info_track`] names, resolved the
    /// same way — the selected row's `Song::id` when one is picked, otherwise
    /// the current track id — so the Edit note box's submit and the File info
    /// panel's `Notes:` line key the note to the song the panel names.
    pub(in crate::ui) fn file_info_track_id(&self) -> Option<String> {
        self.selected_song()
            .map(|song| song.id.clone())
            .or_else(|| self.state.blocking_lock().current_track.clone())
    }

    /// The cover-art URL of the track [`Self::file_info_track`] names, or
    /// `None` when the panel names no track or its source supplied no artwork.
    /// `handlers::file_info::request_artwork` fetches this URL, and
    /// [`Self::file_info_artwork`] reads the cached handle it produces.
    pub(in crate::ui) fn file_info_artwork_url(&self) -> Option<String> {
        self.file_info_track()
            .and_then(|(track, _)| track.artwork_url)
    }

    /// The cached cover-art handle for the track [`Self::file_info_track`]
    /// names, or `None` while no fetch has answered (or its fetch failed).
    pub(in crate::ui) fn file_info_artwork(&self) -> Option<iced::widget::image::Handle> {
        let url = self.file_info_artwork_url()?;
        self.artwork.get(&url)
    }

    /// The saved note of the track [`Self::file_info_track`] names, or `None`
    /// when the track has none (or the panel names no track). The File info
    /// branch of `ui::screen::overlay` passes this to
    /// `views::view_file_info_overlay` for its `Notes:` line.
    pub(in crate::ui) fn file_info_note(&self) -> Option<String> {
        let id = self.file_info_track_id()?;
        self.state.blocking_lock().notes.get(&id).cloned()
    }

    /// The artists-list row the File info panel's `Artist:` line names: the
    /// first index in `WinampPlayer::artists` whose `Artist::name`
    /// (`crate::library::Artist::name`) equals the track's artist exactly,
    /// paired with that list's epoch. An empty artist resolves to nothing —
    /// the panel leaves the line out — and so does a name no row carries.
    /// `handlers::file_info::file_info_artist` presses the line against this
    /// target, so the click jumps to the row the line names.
    pub(in crate::ui) fn file_info_artist_target(
        &self,
        track: &views::KnownTrack,
    ) -> Option<(u64, usize)> {
        if track.artist.is_empty() {
            return None;
        }
        let index = self
            .artists
            .items
            .iter()
            .position(|artist| artist.name == track.artist)?;
        Some((self.artists.epoch, index))
    }

    /// The album-list row the File info panel's `Album:` line names: the same
    /// exact-match resolution against `Album::title` (`crate::library::Album::title`,
    /// the bare album title, not the row's display title) in the list the
    /// current view resolves — the choice `handlers::browse::showing_album_list`
    /// makes (Albums → `albums`, `AllAlbums` → `all_albums`, `RecentlyAdded` →
    /// `recently_added`), with `albums` as the fallback for every other view,
    /// the same resolution `handlers::browse::selection::albums::album_at`
    /// applies — paired with that list's epoch, so the target's epoch always
    /// names the list the click's `album_selected` reads. A loading, failed,
    /// or empty list holds no rows and resolves to nothing, as does a title
    /// no row carries or an empty album field.
    pub(in crate::ui) fn file_info_album_target(
        &self,
        track: &views::KnownTrack,
    ) -> Option<(u64, usize)> {
        if track.album.is_empty() {
            return None;
        }
        let albums = showing_album_list(self).unwrap_or(&self.albums);
        let index = albums
            .items
            .iter()
            .position(|album| album.title == track.album)?;
        Some((albums.epoch, index))
    }

    /// The title iced gives the application window. It follows the Now Playing
    /// bar: the current track's number, artist, and title, resolved against
    /// [`Self::known_tracks`], then ` - nostalgia`. A `url:`-prefixed stream id
    /// the index does not know names the stream by its URL
    /// ([`views::stream_url`]) in the same shape. With no current track, or an
    /// unknown non-stream id, it is the plain [`APP_TITLE`]. This names the iced
    /// window (what the desktop environment shows), not the custom title bar,
    /// whose label is the fixed `NOSTALGIA`. A known track's title ends in
    /// ` [Paused]` while paused and ` [Stopped]` while stopped, like Winamp's
    /// taskbar title; the plain fallback never gets a suffix. Stop leaves
    /// `current_track` in place, so the interrupted track's name stays in the
    /// title as it does on the LCD, now ending in ` [Stopped]`.
    pub(in crate::ui) fn window_title(&self) -> String {
        let state = self.state.blocking_lock();
        let mut title = match state
            .current_track
            .as_deref()
            .and_then(|id| self.known_tracks.get(id))
        {
            Some(track) => track_name(self.title_format.as_deref(), track),
            // A stream the index does not know (the Play URL route never
            // records one) names its URL instead of the plain app name; every
            // other unknown id keeps the plain fallback.
            None => match state.current_track.as_deref().and_then(views::stream_url) {
                Some(url) => url.to_string(),
                None => return APP_TITLE.to_string(),
            },
        };
        // The ` - nostalgia` app suffix and the paused/stopped suffixes below
        // are chrome, not the naming, so they follow the format in both modes.
        title.push_str(" - ");
        title.push_str(APP_TITLE);
        match state.transport_mode() {
            TransportMode::Playing => {}
            TransportMode::Paused => title.push_str(" [Paused]"),
            TransportMode::Stopped => title.push_str(" [Stopped]"),
        }
        title
    }

    /// The Preferences panel's live `Preview:` line: the text currently in
    /// its title-format box, trimmed, rendered against the current known
    /// track; with no track current it renders against the sample library's
    /// first song with its `1. ` playlist prefix, so the panel previews at
    /// launch. An empty or blank box renders the built-in
    /// `<number><artist> - <title>` naming. This reads
    /// [`Self::preferences_title_text`] rather than the saved
    /// [`Self::title_format`] and writes no setting, so the line follows
    /// typing and Enter still saves exactly the box text. `String::new()`
    /// when neither a track nor a sample song is available.
    pub(in crate::ui) fn title_format_preview(&self) -> String {
        let trimmed = self.preferences_title_text.trim();
        let format = if trimmed.is_empty() {
            None
        } else {
            Some(trimmed)
        };
        if let Some(track) = self.current_known_track() {
            return track_name(format, track);
        }
        match crate::sample_library::sample_library().first_song() {
            Some(song) => track_name(
                format,
                &views::KnownTrack::from_song(song, "1. ".to_string()),
            ),
            None => String::new(),
        }
    }

    /// The Now Playing bar's label for `current_track`, resolved against the
    /// accumulated [`Self::known_tracks`] index rather than the currently
    /// loaded song list: `view` renders the bar from this, so the bar keeps
    /// naming a playing track even after a browse replaced the visible song
    /// buffer. The browse-away regression test asserts this same path. With
    /// a saved `title_format=` line the formatted text carries the whole
    /// naming, so the artist and number resolvers below hand the view empty
    /// strings and the bar draws the formatted text alone; the unknown-id
    /// and no-track fallbacks keep the label path's shapes, with a
    /// `url:`-prefixed stream naming its URL (see [`views::stream_url`]) in
    /// both — a stream has no fields for the format's tokens, so the saved
    /// format never renders against it.
    pub(in crate::ui) fn now_playing_label<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        if let Some(format) = self.title_format.as_deref() {
            return match current_track.and_then(|id| self.known_tracks.get(id)) {
                Some(track) => Cow::Owned(format_track_text(format, track)),
                None => match current_track {
                    Some(id) => Cow::Owned(views::stream_url(id).unwrap_or(id).to_string()),
                    None => Cow::Borrowed("Nothing"),
                },
            };
        }
        views::now_playing_label(&self.known_tracks, current_track)
    }

    /// The Now Playing bar's naming for `current_track` as one string: the
    /// saved `title_format`'s [`format_track_text`] output when a format is
    /// saved, otherwise the built-in `<number><artist> - <title>` string the
    /// bar's number, artist, and title parts add up to, the stream's URL for a
    /// `url:`-prefixed id the index does not know (see [`views::stream_url`]),
    /// and the raw id for any other unknown id. The remote `now-playing` query
    /// prints exactly this label, so the query and the bar cannot drift.
    pub(in crate::ui) fn now_playing_query_label<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        match current_track.and_then(|id| self.known_tracks.get(id)) {
            Some(track) => Cow::Owned(track_name(self.title_format.as_deref(), track)),
            None => match current_track {
                Some(id) => Cow::Owned(views::stream_url(id).unwrap_or(id).to_string()),
                None => Cow::Borrowed("Nothing"),
            },
        }
    }

    /// The Now Playing bar's artist for `current_track`, resolved against the
    /// accumulated [`Self::known_tracks`] index like
    /// [`Self::now_playing_label`]: the artist is borrowed from the index, or
    /// the `""` literal when the track is unknown or none is current, so
    /// `view` renders the artist before the title only when one is known.
    pub(in crate::ui) fn now_playing_artist<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        // A saved `title_format=` line moves the artist into the formatted
        // label, so the view's `artist before the title` push gets nothing
        // and draws no second artist.
        if self.title_format.is_some() {
            return Cow::Borrowed("");
        }
        views::now_playing_artist(&self.known_tracks, current_track)
    }

    /// The Now Playing bar's playlist number prefix for `current_track`,
    /// resolved against the accumulated [`Self::known_tracks`] index like
    /// [`Self::now_playing_label`]: the cached `"<n>. "` is borrowed from the
    /// index, or the `""` literal when the track is unknown or none is
    /// current, so `view` draws a number only for a track selected from a row.
    pub(in crate::ui) fn now_playing_number<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        // A saved `title_format=` line moves the number into the formatted
        // label, so the view's number push gets nothing and draws no second
        // prefix.
        if self.title_format.is_some() {
            return Cow::Borrowed("");
        }
        views::now_playing_number(&self.known_tracks, current_track)
    }

    /// The Now Playing bar's right-edge length readout for `current_track`: the
    /// plain total borrowed from the label cached in [`Self::known_tracks`], or
    /// the static `--:--` placeholder for a track the index does not know. A
    /// reported playback position never changes it; the big elapsed readout
    /// comes from [`Self::now_playing_elapsed`] instead. Like the label and
    /// artist, the known case borrows from the index, so `view` renders the bar
    /// without formatting or allocating a `String` per frame.
    pub(in crate::ui) fn now_playing_time<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        views::now_playing_time(&self.known_tracks, current_track)
    }

    /// The one position the seek thumb and the LCD time readout both
    /// show: an in-progress drag wins, otherwise the position
    /// [`Self::playback_position`] reports. Resolving both through this method
    /// keeps them from drifting apart. A drag is only a preview: it never
    /// touches the backend, so clearing it falls back to the reported position.
    pub(in crate::ui) fn readout_position(&self) -> Option<Duration> {
        self.seek_preview.or(self.playback_position)
    }

    /// The Now Playing bar's time readout for
    /// `current_track`, in the mode [`Self::time_display`] selects: the
    /// position [`Self::readout_position`] resolves as zero-padded `MM:SS` by
    /// default, or the countdown from the known track's length when the user
    /// has clicked the readout. A held seek drag therefore previews its target
    /// time in both modes. The placeholder cases borrow, so a per-frame
    /// refresh allocates only while an actual time is shown.
    pub(in crate::ui) fn now_playing_elapsed<'a>(
        &'a self,
        current_track: Option<&str>,
    ) -> Cow<'a, str> {
        views::now_playing_elapsed(
            &self.known_tracks,
            current_track,
            self.readout_position(),
            self.time_display,
        )
    }
}

/// Renders one track's naming: the user's `title_format=` text when `format`
/// holds one, otherwise the built-in `<number><artist> - <title>` string. Both
/// [`WinampPlayer::window_title`] and [`WinampPlayer::title_format_preview`]
/// choose their naming here, so the preview and the title a save produces
/// cannot drift apart.
fn track_name(format: Option<&str>, track: &views::KnownTrack) -> String {
    if let Some(format) = format {
        return format_track_text(format, track);
    }
    let mut name = String::with_capacity(track.number.len() + track.artist.len() + 48);
    name.push_str(&track.number);
    if !track.artist.is_empty() {
        name.push_str(&track.artist);
        name.push_str(" - ");
    }
    name.push_str(&track.title);
    name
}

/// Renders one track's naming text from the user's `title_format=` string:
/// `%a` the artist, `%t` the title, `%n` the playlist-number prefix, `%l`
/// the formatted length, `%b` the album, `%y` the release year, `%g` the
/// genre, `%c` the composer, `%d` the disc number, `%r` the content rating
/// (`Explicit` or `Clean`), and `%%` a literal percent. A missing album,
/// genre, or composer renders as the empty string; a missing year, disc
/// number, or rating renders as nothing rather than `None` or `0`. An
/// unknown token, and a trailing lone `%`, render verbatim rather than
/// failing, so a hand-edited format can only look odd, never break.
/// [`WinampPlayer::window_title`] and the Now Playing bar's label path both
/// feed through this one function, so the two cannot drift apart. Pure so
/// the exact tokens are testable without a renderer.
pub(in crate::ui) fn format_track_text(format: &str, track: &views::KnownTrack) -> String {
    let mut text = String::with_capacity(
        format.len()
            + track.title.len()
            + track.artist.len()
            + track.album.len()
            + track.genre.len()
            + track.composer.len(),
    );
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            text.push(c);
            continue;
        }
        push_format_token(&mut text, chars.next(), track);
    }
    text
}

/// Appends one `%` token to `text`: `token` is the character after the
/// percent, or `None` at the end of the format. An unknown token, and a
/// trailing lone `%`, render verbatim.
fn push_format_token(text: &mut String, token: Option<char>, track: &views::KnownTrack) {
    match token {
        Some('a') => text.push_str(&track.artist),
        Some('t') => text.push_str(&track.title),
        Some('n') => text.push_str(&track.number),
        Some('l') => text.push_str(&track.time),
        Some('b') => text.push_str(&track.album),
        Some('y') => {
            if let Some(year) = track.year {
                text.push_str(&year.to_string());
            }
        }
        Some('g') => text.push_str(&track.genre),
        Some('c') => text.push_str(&track.composer),
        Some('d') => {
            if let Some(disc) = track.disc_number {
                text.push_str(&disc.to_string());
            }
        }
        Some('r') => {
            if let Some(rating) = track.content_rating {
                text.push_str(rating.label());
            }
        }
        Some('%') => text.push('%'),
        // An unknown token, or a trailing lone `%`, renders verbatim.
        Some(other) => {
            text.push('%');
            text.push(other);
        }
        None => text.push('%'),
    }
}
