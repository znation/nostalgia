//! Overlay selection for the root screen: at most one panel is drawn over the
//! base tree, chosen by a fixed precedence, and none while the window is
//! shaded.

use crate::ui::player::CurrentView;
use crate::ui::{message::Message, player::WinampPlayer, views};
use iced::Element;

/// The OPTIONS menu's current toggle state: the player's layout flags, plus
/// the Repeat, Shuffle, and manual-advance flags the shared playback state
/// owns. The playlist window's row follows `playlist_window_visible`, the same
/// pressed-state flag the `PL` button draws, rather than the stored window id:
/// the id lingers until `Message::WindowClosed` confirms a close, and during
/// that interval the shared toggle reopens a fresh window instead of closing
/// the closing one, so the row must already read `Hidden`.
pub(in crate::ui) fn options_state(player: &WinampPlayer) -> views::OptionsState {
    let (repeat, shuffle, manual_advance) = {
        let state = player.state.blocking_lock();
        (state.repeat, state.shuffle, state.manual_advance)
    };
    views::OptionsState {
        always_on_top: player.always_on_top,
        time_remaining: player.time_display == views::TimeDisplay::Remaining,
        autoscroll: player.marquee_autoscroll,
        visualizer_visible: player.visualizer_visible,
        visualization_window_visible: player.visualization_window.is_some(),
        playlist_window_visible: player.playlist_window_visible,
        eq_panel_visible: player.eq_panel_visible,
        library_panel_visible: player.library_panel_visible,
        stop_after_current: player.stop_after_current,
        repeat,
        shuffle,
        manual_advance,
    }
}

/// Draws at most one panel over `base`. The first visible panel in this order
/// wins — About, the options menu, Preferences, the Edit note box, File info,
/// Jump to time, Save list, Save preset, Play URL, Sort, the browse context
/// menu, Jump to File — and every panel is
/// skipped while `player.shaded`
/// holds. Jump to File also draws only over a list whose titles it can filter
/// (`Songs`, `AllSongs`, `RecentlyPlayed`); a panel with nothing to show (no
/// File info track, no loaded duration) leaves `base` untouched.
pub(super) fn apply_overlays<'a>(
    base: Element<'a, Message>,
    player: &'a WinampPlayer,
) -> Element<'a, Message> {
    if player.about_visible && !player.shaded {
        views::view_about_overlay(base, player.apple_music_service.session().is_some())
    } else if player.options_visible && !player.shaded {
        views::view_options_overlay(base, options_state(player), player.options_selected)
    } else if player.preferences_open && !player.shaded {
        views::view_preferences_overlay(
            base,
            views::PreferencesState {
                fade_text: &player.preferences_fade_text,
                title_text: &player.preferences_title_text,
                skin_text: &player.preferences_skin_text,
                devices: &player.preferences_devices,
                audio_device: player.audio_device.as_deref(),
                note: player
                    .preferences_device_note
                    .as_deref()
                    .or(player.preferences_note.as_deref()),
                skin_note: player.preferences_skin_note.as_deref(),
                signed_in: player.apple_music_service.session().is_some()
                    && !player.sign_in_pending,
                signed_out: player.signed_out && !player.sign_in_pending,
                sign_in_available: player.apple_music_service.has_retained_developer_token()
                    && !player.sign_in_pending,
            },
        )
    } else if player.note_edit_open && player.file_info_visible && !player.shaded {
        views::view_note_edit_overlay(base, &player.note_edit_text)
    } else if player.file_info_visible && !player.shaded {
        match player.file_info_track() {
            Some((track, format)) => views::view_file_info_overlay(
                base,
                track,
                format,
                player.file_info_note().as_deref(),
                player.file_info_artwork(),
            ),
            None => base,
        }
    } else if player.jump_time_visible && !player.shaded {
        match player.playback_duration {
            Some(length) => views::view_jump_time_overlay(
                base,
                &player.jump_time_query,
                length,
                player.jump_time_note,
            ),
            None => base,
        }
    } else if player.save_list_open && !player.shaded {
        views::view_save_list_overlay(base, &player.save_list_name, player.save_list_note)
    } else if player.save_preset_open && !player.shaded {
        views::view_save_preset_overlay(base, &player.save_preset_name, player.save_preset_note)
    } else if player.play_url_open && !player.shaded {
        views::view_play_url_overlay(base, &player.play_url_url, player.play_url_note.as_deref())
    } else if player.sort_menu_open && !player.shaded {
        views::view_sort_menu_overlay(base, &player.current_view)
    } else if player.browse_context_open && !player.shaded {
        views::view_browse_context_overlay(base, &player.current_view)
    } else if player.jump_file_visible && !player.shaded {
        match player.current_view {
            CurrentView::Songs => views::view_jump_file_overlay(
                base,
                &player.jump_file_query,
                &player.songs.titles,
                player.songs.epoch,
                player.jump_file_selected,
            ),
            CurrentView::AllSongs => views::view_jump_file_overlay(
                base,
                &player.jump_file_query,
                &player.all_songs.titles,
                player.all_songs.epoch,
                player.jump_file_selected,
            ),
            CurrentView::RecentlyPlayed => views::view_jump_file_overlay(
                base,
                &player.jump_file_query,
                &player.recently_played.titles,
                player.recently_played.epoch,
                player.jump_file_selected,
            ),
            _ => base,
        }
    } else {
        base
    }
}
