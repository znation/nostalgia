//! Rendering a [`Settings`] snapshot as the line-based `key=value` text the
//! settings file holds, plus the free-text flattening the writer applies to
//! every name and seam id it emits.

use std::borrow::Cow;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;
use std::sync::{Arc, Weak};

use super::Settings;
use crate::settings::SavedPlaylist;

// Counts the snapshot renderings the current test thread performs, so a test
// can prove a save with nothing to merge renders its snapshot once, not twice.
#[cfg(test)]
thread_local! {
    static RENDER_COUNT: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many snapshots the current test thread has rendered. Test-only.
#[cfg(test)]
pub(crate) fn render_count() -> usize {
    RENDER_COUNT.with(std::cell::Cell::get)
}

/// The free-text form of a name or a seam id as the writer emits it: every
/// line break flattened to a space.
///
/// The file is line-based, so a value carrying a line break would split its
/// `key=value` row in two and let the value's tail be read as settings lines
/// of its own (`song-7\neq_auto=on` would even flip a visible setting), so
/// the writer flattens every line break and the value keeps one whole row.
/// The naming panels (`save_preset.rs`, `save_list/save.rs`) refuse a line-broken
/// name outright; this guard covers the producers that have no panel — the
/// play and save seams' ids — and stays as defense in depth over those
/// panels. The writer applies it to every free-text row it emits: the
/// `eq_custom_preset=` and `user_playlist=` names, the `user_playlist=` and
/// `recently_played=` id lists (through [`push_joined_ids`]), the
/// `bookmark=` URLs, and `current_track=`. A value with no line break is
/// returned borrowed, so the
/// common case — every id row, name, and note — pays no allocation or copy.
fn one_line(value: &str) -> Cow<'_, str> {
    if value
        .as_bytes()
        .iter()
        .any(|byte| matches!(byte, b'\r' | b'\n'))
    {
        Cow::Owned(value.replace(['\r', '\n'], " "))
    } else {
        Cow::Borrowed(value)
    }
}

/// Pushes `ids` onto `text` joined with commas, each flattened through
/// [`one_line`]: ids are seam text copied verbatim from the showing list or
/// the play reply, and the seams have no naming panel to refuse a line-broken
/// id at, so the writer flattens each one itself.
fn push_joined_ids(text: &mut String, ids: &[String]) {
    for (position, id) in ids.iter().enumerate() {
        if position > 0 {
            text.push(',');
        }
        text.push_str(&one_line(id));
    }
}

// The rendered text of the two collections that grow with the library. A
// resume-position save rewrites the whole snapshot every second while a
// preview plays, but the notes and saved lists are unchanged between those
// saves. Keeping their rendered lines here, keyed by the shared value they
// came from, skips rescanning every note and song id on that steady path.
type CachedSegment<T> = (Weak<T>, Rc<str>);
type SegmentSlot<T> = RefCell<Option<CachedSegment<T>>>;

thread_local! {
    static SAVED_PLAYLISTS_SEGMENT: SegmentSlot<Vec<SavedPlaylist>> =
        const { RefCell::new(None) };
    static NOTES_SEGMENT: SegmentSlot<BTreeMap<String, String>> = const { RefCell::new(None) };
}

// Counts the saved-list and note segments the current test thread renders, so
// a test can prove a repeated snapshot reuses them and a changed shared value
// renders its segment again.
#[cfg(test)]
thread_local! {
    static SAVED_PLAYLIST_SEGMENT_RENDERS: std::cell::Cell<usize> =
        const { std::cell::Cell::new(0) };
    static NOTE_SEGMENT_RENDERS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

/// How many saved-list segments the current test thread has rendered.
#[cfg(test)]
pub(crate) fn saved_playlist_segment_render_count() -> usize {
    SAVED_PLAYLIST_SEGMENT_RENDERS.with(std::cell::Cell::get)
}

/// How many note segments the current test thread has rendered.
#[cfg(test)]
pub(crate) fn note_segment_render_count() -> usize {
    NOTE_SEGMENT_RENDERS.with(std::cell::Cell::get)
}

/// Drops the cached saved-list block. The parser mutates a snapshot's list in
/// place when it owns the only reference, so a render followed by a parse must
/// not reuse text that no longer describes the list.
pub(super) fn invalidate_saved_playlists_segment() {
    SAVED_PLAYLISTS_SEGMENT.with(|slot| *slot.borrow_mut() = None);
}

/// Drops the cached note block for the same reason as
/// [`invalidate_saved_playlists_segment`].
pub(super) fn invalidate_notes_segment() {
    NOTES_SEGMENT.with(|slot| *slot.borrow_mut() = None);
}

/// The rendered text for `arc`, reusing the cached one while the same shared
/// value is current and re-rendering when it is replaced.
///
/// The cache holds only a [`Weak`] reference, so it keeps no superseded note
/// map or saved-list vector alive. A weak reference whose allocation has been
/// freed cannot match a newer value that happens to reuse its address: the
/// strong count is zero, so the lookup misses and renders again.
fn cached_segment<T: 'static>(
    arc: &Arc<T>,
    cache: &'static std::thread::LocalKey<SegmentSlot<T>>,
    render: impl FnOnce() -> String,
) -> Rc<str> {
    cache.with(|slot| {
        let mut slot = slot.borrow_mut();
        if let Some((cached, text)) = slot.as_ref()
            && cached.strong_count() > 0
            && std::ptr::eq(Weak::as_ptr(cached), Arc::as_ptr(arc))
        {
            return Rc::clone(text);
        }
        let text: Rc<str> = Rc::from(render());
        *slot = Some((Arc::downgrade(arc), Rc::clone(&text)));
        text
    })
}

impl Settings {
    /// Render the snapshot as the line-based `key=value` text the settings
    /// file holds. Floats use their shortest round-tripping `Display` form,
    /// and a custom curve stores an empty `eq_preset` value. Visible crate-
    /// wide so the UI-level round-trip tests can drive the file format too.
    pub(crate) fn to_text(&self) -> String {
        #[cfg(test)]
        RENDER_COUNT.with(|count| count.set(count.get() + 1));
        let mut text = String::new();
        text.push_str(&format!("volume={}\n", self.volume));
        text.push_str(&format!("balance={}\n", self.balance));
        text.push_str(&format!("repeat={}\n", self.repeat));
        text.push_str(&format!("shuffle={}\n", self.shuffle));
        text.push_str(&format!("manual_advance={}\n", self.manual_advance));
        text.push_str(&format!("eq_enabled={}\n", self.eq_enabled));
        text.push_str(&format!("eq_auto={}\n", self.eq_auto));
        text.push_str(&format!("eq_preamp={}\n", self.eq_preamp));
        for (band, gain) in self.eq_bands.iter().enumerate() {
            text.push_str(&format!("eq_band_{band}={gain}\n"));
        }
        // One line per saved custom curve, written before `eq_preset=` like
        // the equalizer values it repeats. The gains use the same float
        // format the `eq_preamp`/`eq_band_*` lines use.
        for preset in &self.eq_custom_presets {
            text.push_str("eq_custom_preset=");
            // A preset name is free text; `one_line` keeps it on one whole
            // row. The naming panel refuses a line-broken name outright;
            // this guard covers any other producer of a saved curve.
            text.push_str(&one_line(&preset.name));
            text.push(':');
            text.push_str(&format!("{}", preset.preamp));
            for gain in preset.bands {
                text.push(',');
                text.push_str(&format!("{gain}"));
            }
            text.push('\n');
        }
        text.push_str(&format!(
            "eq_preset={}\n",
            self.eq_preset.map_or("", |preset| preset.name)
        ));
        // One line per saved song list, after `eq_preset=` like the
        // equalizer values before it. A name is file text and a song id is
        // a catalog id or a `song-N`-shaped sample id, so the comma-split
        // after the first `:` is safe; `parse_user_playlist` skips its
        // malformed forms. The whole block is cached while the shared list
        // value is unchanged: a resume-position save rewrites the snapshot
        // every second, and its saved lists usually did not change.
        let saved_lists = cached_segment(&self.saved_playlists, &SAVED_PLAYLISTS_SEGMENT, || {
            #[cfg(test)]
            SAVED_PLAYLIST_SEGMENT_RENDERS.with(|count| count.set(count.get() + 1));
            let mut segment = String::new();
            for saved in self.saved_playlists.iter() {
                segment.push_str("user_playlist=");
                // A list's name is free text; `one_line` keeps it on one
                // whole row. The naming panel refuses a line-broken name
                // outright; this guard covers any other producer of a
                // saved list.
                segment.push_str(&one_line(&saved.name));
                segment.push(':');
                // A list's ids are seam text, copied verbatim from the
                // showing list by the save flow: `push_joined_ids`
                // flattens each one, like the `recently_played=` and
                // `current_track=` id rows below.
                push_joined_ids(&mut segment, &saved.song_ids);
                segment.push('\n');
            }
            segment
        });
        text.push_str(&saved_lists);
        // One line per saved list whose signed-in save created an Apple Music
        // playlist, after the `user_playlist=` lines they belong to: the
        // list's name, a `:`, and the created playlist's id. A `BTreeMap`
        // keeps the lines in name order so a rewritten file is stable.
        // Conditional, like `recently_played=`: a list with no successful
        // create writes no line. Both halves are free text in principle and
        // go through `one_line`, though the name came from the naming panel
        // and the id from the API's reply.
        for (name, remote) in &self.saved_playlist_remotes {
            if name.is_empty() || remote.is_empty() {
                continue;
            }
            text.push_str("user_playlist_remote=");
            text.push_str(&one_line(name));
            text.push(':');
            text.push_str(&one_line(remote));
            text.push('\n');
        }
        // One line per saved resume position, beside the id rows above: the
        // key is `resume-` plus the song id, so a later play of that song
        // starts where the last one stopped. The map holds at most the
        // current track's entry, so the file carries one such line at a
        // time; a `BTreeMap` keeps the lines in id order so a rewritten file
        // is stable. A conditional line, like `window_position=`: an empty
        // map writes none, so its absence is the no-resume-position
        // documentation.
        for (id, seconds) in &self.resume_positions {
            text.push_str("resume-");
            text.push_str(&one_line(id));
            text.push_str(&format!("={seconds}\n"));
        }
        // One line per user note, beside the resume rows above: the key is
        // `note-` plus the song id, and the value is the note's one whole
        // row (the Edit note box submits one line, and `one_line` keeps any
        // other producer honest). Unlike the resume map, every entry is
        // kept, so a rewritten file carries one row per noted song; a
        // `BTreeMap` keeps the lines in id order so the file is stable. A
        // conditional line, like `resume-<id>=`: an empty map writes none,
        // so its absence is the no-notes documentation. Cached like the
        // saved-list block above while the shared note map is unchanged.
        let notes = cached_segment(&self.notes, &NOTES_SEGMENT, || {
            #[cfg(test)]
            NOTE_SEGMENT_RENDERS.with(|count| count.set(count.get() + 1));
            let mut segment = String::new();
            for (id, note) in self.notes.iter() {
                segment.push_str("note-");
                segment.push_str(&one_line(id));
                segment.push('=');
                segment.push_str(&one_line(note));
                segment.push('\n');
            }
            segment
        });
        text.push_str(&notes);
        // One line for the signed-out Recently Played list, beside the saved
        // lists it shares the id-list shape with: ids only (an id is a
        // catalog id or a `song-N`-shaped sample id), no name, so no `:`
        // split, newest first — the order the view shows and the newest-first
        // reply restores. A conditional line, like `window_position=` and
        // unlike `current_track=`: an empty list writes no line, so its
        // absence is the empty-list documentation.
        if !self.recently_played.is_empty() {
            text.push_str("recently_played=");
            // A played id is seam text: `push_joined_ids` flattens each one,
            // like the `user_playlist=`/`current_track=` id rows around it
            // (the play seams have no naming panel to refuse at).
            push_joined_ids(&mut text, &self.recently_played);
            text.push('\n');
        }
        // One whole row per saved stream URL, after the `recently_played=`
        // row and in saved order (oldest first). A URL is free text typed in
        // the Play URL box, so `one_line` keeps it on one whole row. A
        // conditional row, like `recently_played=`: no saved URL writes no
        // line, so its absence is the empty-bookmarks documentation.
        for bookmark in &self.bookmarks {
            text.push_str("bookmark=");
            text.push_str(&one_line(bookmark));
            text.push('\n');
        }
        text.push_str(&format!(
            "time_display={}\n",
            if self.time_display_remaining {
                "remaining"
            } else {
                "elapsed"
            }
        ));
        text.push_str(&format!("visualizer_mode={}\n", self.visualizer_mode.key()));
        text.push_str(&format!("autoscroll={}\n", self.autoscroll));
        text.push_str(&format!("eq_panel_visible={}\n", self.eq_panel_visible));
        text.push_str(&format!(
            "library_panel_visible={}\n",
            self.library_panel_visible
        ));
        text.push_str(&format!(
            "playlist_window_visible={}\n",
            self.playlist_window_visible
        ));
        text.push_str(&format!(
            "playlist_window_shaded={}\n",
            self.playlist_window_shaded
        ));
        text.push_str(&format!(
            "visualization_window_visible={}\n",
            self.visualization_window_visible
        ));
        text.push_str(&format!("always_on_top={}\n", self.always_on_top));
        text.push_str(&format!("shade={}\n", self.shade));
        if let Some((x, y)) = self.window_position {
            text.push_str(&format!("window_position={x},{y}\n"));
        }
        if let Some((x, y)) = self.playlist_window_position {
            text.push_str(&format!("playlist_window_position={x},{y}\n"));
        }
        if let Some((width, height)) = self.playlist_window_size {
            text.push_str(&format!("playlist_window_size={width},{height}\n"));
        }
        if let Some((x, y)) = self.visualization_window_position {
            text.push_str(&format!("visualization_window_position={x},{y}\n"));
        }
        if let Some((width, height)) = self.visualization_window_size {
            text.push_str(&format!("visualization_window_size={width},{height}\n"));
        }
        // The same line-based guard over the last-played id, from the same
        // seams: `one_line` keeps the `current_track=` row whole like the
        // `recently_played=` row above.
        text.push_str("current_track=");
        text.push_str(&one_line(self.current_track.as_deref().unwrap_or("")));
        text.push('\n');
        text.push_str(&format!("library_view={}\n", self.library_view.key()));
        // Always written, like `volume=` above: the fade length always has a
        // value, and its absence at load means the default.
        text.push_str(&format!("fade_out_secs={}\n", self.fade_out_secs));
        // A conditional line, like `window_position` and
        // `music_kit_user_token=` below: an unset device writes none, so its
        // absence is the host-default documentation. A device name is free
        // text; `one_line` keeps it on one whole row, like the format below.
        if let Some(device) = self.audio_device.as_deref() {
            text.push_str("audio_device=");
            text.push_str(&one_line(device));
            text.push('\n');
        }
        // A conditional line, like `window_position` and
        // `music_kit_user_token=` below: an unset format writes none, so its
        // absence is the built-in naming's documentation. A format is free
        // text; `one_line` keeps it on one whole row, like the id rows
        // around it.
        if let Some(format) = self.title_format.as_deref() {
            text.push_str("title_format=");
            text.push_str(&one_line(format));
            text.push('\n');
        }
        // A conditional line like `audio_device=` above: an unset skin writes
        // none, so its absence means the base skin. A path is free text;
        // `one_line` keeps it on one whole row like the format above.
        if let Some(skin) = self.skin.as_deref() {
            text.push_str("skin=");
            text.push_str(&one_line(skin));
            text.push('\n');
        }
        // A conditional line like `skin=` above: no URL has played yet writes
        // none. A URL is free text; `one_line` keeps it on one whole row.
        if let Some(url) = self.last_play_url.as_deref() {
            text.push_str("last_play_url=");
            text.push_str(&one_line(url));
            text.push('\n');
        }
        // One line per keyboard override, after `title_format=` with the
        // other free-text rows: the action name and its canonical keysym (an
        // empty value is the unbound action). A `BTreeMap` keeps the lines in
        // action-name order so a rewritten file is stable; no overrides writes
        // no lines, so their absence is the classic-table documentation.
        for (action, binding) in self.keymap.overrides() {
            text.push_str("key-");
            text.push_str(action);
            text.push('=');
            if let Some(chord) = binding {
                text.push_str(&chord.to_string());
            }
            text.push('\n');
        }
        // A conditional line, like `window_position` and unlike
        // `current_track`'s always-line: an absent token's absence is itself
        // the clear-the-line documentation, and a token that was never stored
        // must not put an empty line into the file.
        if let Some(token) = self.music_kit_user_token.as_ref() {
            text.push_str(&format!("music_kit_user_token={token}\n"));
        }
        text
    }
}
