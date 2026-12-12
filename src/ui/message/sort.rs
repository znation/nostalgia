//! The transient Sort panel's vocabulary: the field a row reorders the showing
//! list by and the direction it reorders it in.

/// A field the Sort panel can reorder the showing list by. Which fields the
/// panel offers depends on the browse level (see
/// `handlers::browse::ordering::sort_fields_for`); a field pressed on a level
/// that does not offer it is a no-op in that handler.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortField {
    /// Each list's own name or display title: song and album lists sort by
    /// their `artist - title` rendering, the group and playlist lists by name.
    Name,
    /// The artist's display name; song and album lists only.
    Artist,
    /// The album's title; song lists only.
    Album,
    /// The track number on the album; song lists only. A song with no reported
    /// track number sorts last.
    TrackNumber,
    /// The song's length, or an album's summed length; song and album lists
    /// only. A row with no reported length sorts last.
    Length,
    /// The release year; album lists only. An album with no reported year
    /// sorts last.
    Year,
}

/// The direction a Sort panel row reorders the showing list in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum SortOrder {
    /// Smallest key first — the order [`crate::ui::message::Message::SortBrowse`]
    /// gives; a key that is absent sorts last.
    Ascending,
    /// Largest key first: the reverse of [`Self::Ascending`] where the keys
    /// differ, with an absent key still last.
    Descending,
}
