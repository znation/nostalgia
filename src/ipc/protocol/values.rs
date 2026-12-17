//! The sort-field and browse-view values the remote `sort`, `sort-desc`, and
//! `view` commands name, and the wire words their `key` and `from_key` methods
//! map.

/// One field the remote `sort` and `sort-desc` commands reorder the showing
/// browse list by, matching the Sort panel's field rows. Which fields the
/// showing level offers depends on its view: song lists offer Name, Artist,
/// Album, Track #, and Length; album lists offer Name, Artist, Year, and
/// Length; the artist, playlist, genre, year, and composer lists offer Name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SortField {
    /// The list's own name or title: `Title` on song and album lists, `Name` on
    /// the artist, playlist, genre, year, and composer lists.
    Name,
    /// The artist's display name; song and album lists.
    Artist,
    /// The album's title; song lists.
    Album,
    /// The track number on the album; song lists.
    TrackNumber,
    /// The song's length, or an album's summed length; song and album lists.
    Length,
    /// The release year; album lists.
    Year,
}

impl SortField {
    /// Every field the sort commands accept.
    pub const ALL: [Self; 6] = [
        Self::Name,
        Self::Artist,
        Self::Album,
        Self::TrackNumber,
        Self::Length,
        Self::Year,
    ];

    /// The word the sort commands use for this field.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Artist => "artist",
            Self::Album => "album",
            Self::TrackNumber => "track",
            Self::Length => "length",
            Self::Year => "year",
        }
    }

    /// The field a command word names, or `None` for an unknown word; the exact
    /// inverse of [`Self::key`].
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|field| field.key() == key)
    }
}

/// One of the browse view's eight root lists, as the remote `view` command
/// names it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewName {
    /// The flat All Songs list.
    AllSongs,
    /// The flat All Albums list.
    AllAlbums,
    /// The Recently Added list.
    RecentlyAdded,
    /// The Recently Played list.
    RecentlyPlayed,
    /// The library's playlists.
    Playlists,
    /// The library's songs grouped by genre.
    Genres,
    /// The library's songs grouped by release year.
    Years,
    /// The library's songs grouped by composer.
    Composers,
}

impl ViewName {
    /// Every root view the `view` command accepts.
    pub const ALL: [Self; 8] = [
        Self::AllSongs,
        Self::AllAlbums,
        Self::RecentlyAdded,
        Self::RecentlyPlayed,
        Self::Playlists,
        Self::Genres,
        Self::Years,
        Self::Composers,
    ];

    /// The word the `view` command uses for this list.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::AllSongs => "all-songs",
            Self::AllAlbums => "all-albums",
            Self::RecentlyAdded => "recently-added",
            Self::RecentlyPlayed => "recently-played",
            Self::Playlists => "playlists",
            Self::Genres => "genres",
            Self::Years => "years",
            Self::Composers => "composers",
        }
    }

    /// The view a command word names, or `None` for an unknown word; the exact
    /// inverse of [`Self::key`].
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|view| view.key() == key)
    }
}

#[cfg(test)]
mod tests {
    use super::ViewName;

    /// The eight words `--view` accepts and `--print-views` prints, in
    /// `ViewName::ALL` order: the literals are the wire vocabulary itself, so
    /// the flag's output and `--view`'s parsing are pinned to the same words.
    #[test]
    fn view_name_keys_are_the_eight_root_words_in_all_order() {
        let keys: Vec<&str> = ViewName::ALL.iter().map(|view| view.key()).collect();
        assert_eq!(
            keys,
            vec![
                "all-songs",
                "all-albums",
                "recently-added",
                "recently-played",
                "playlists",
                "genres",
                "years",
                "composers",
            ]
        );
    }
}
