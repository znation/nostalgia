//! Overlay selection for the root screen: at most one panel is drawn over the
//! base tree, chosen by a fixed precedence, and none while the window is
//! shaded.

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

/// Draws at most one panel over `base`: the first visible one in the order the
/// checks below are written wins, and every panel is skipped while
/// `player.shaded` holds. Jump to File also draws only over a list whose titles
/// it can filter (`Songs`, `AllSongs`, `RecentlyPlayed`); a panel with nothing
/// to show (no File info track, no loaded duration) leaves `base` untouched.
pub(super) fn apply_overlays<'a>(
    base: Element<'a, Message>,
    player: &'a WinampPlayer,
) -> Element<'a, Message> {
    if player.shaded {
        return base;
    }
    if player.about_visible {
        return views::view_about_overlay(base, player.apple_music_service.session().is_some());
    }
    if player.options_visible {
        return views::view_options_overlay(base, options_state(player), player.options_selected);
    }
    if player.preferences_open {
        return views::view_preferences_overlay(
            base,
            views::PreferencesState {
                fade_text: &player.preferences_fade_text,
                title_text: &player.preferences_title_text,
                title_preview: player.title_format_preview(),
                skin_text: &player.preferences_skin_text,
                devices: &player.preferences_devices,
                audio_device: player.audio_device.as_deref(),
                note: player
                    .preferences_device_note
                    .as_deref()
                    .or(player.preferences_note.as_deref()),
                skin_note: player.preferences_skin_note.as_deref(),
                key_action: player.preferences_key_action,
                key_binding: player.keymap.binding_text(player.preferences_key_action),
                key_text: &player.preferences_key_text,
                key_note: player.preferences_key_note.as_deref(),
                signed_in: player.apple_music_service.session().is_some()
                    && !player.sign_in_pending,
                signed_out: player.signed_out && !player.sign_in_pending,
                sign_in_available: player.apple_music_service.has_retained_developer_token()
                    && !player.sign_in_pending,
            },
        );
    }
    if player.note_edit_open && player.file_info_visible {
        return views::view_note_edit_overlay(base, &player.note_edit_text, player.note_edit_note);
    }
    if player.file_info_visible {
        return match player.file_info_track() {
            Some((track, format)) => {
                // Resolve both navigation targets before the track moves into
                // the view, so the panel's `Artist:`/`Album:` lines can draw
                // as buttons against the rows they name.
                let artist_target = player.file_info_artist_target(&track);
                let album_target = player.file_info_album_target(&track);
                views::view_file_info_overlay(
                    base,
                    track,
                    format,
                    player.file_info_note().as_deref(),
                    player.file_info_artwork(),
                    artist_target,
                    album_target,
                )
            }
            None => base,
        };
    }
    if player.jump_time_visible {
        return match player.playback_duration {
            Some(length) => views::view_jump_time_overlay(
                base,
                &player.jump_time_query,
                length,
                player.jump_time_note,
            ),
            None => base,
        };
    }
    if player.add_to_list_open {
        return views::view_add_to_list_overlay(
            base,
            &player.add_to_list_name,
            player.add_to_list_note,
            &player.saved_playlists,
            player.add_to_list_selected,
        );
    }
    if player.save_list_open {
        return if player.rename_list_target.is_some() {
            views::view_rename_list_overlay(base, &player.save_list_name, player.save_list_note)
        } else {
            views::view_save_list_overlay(base, &player.save_list_name, player.save_list_note)
        };
    }
    if player.export_list_open {
        return views::view_export_list_overlay(
            base,
            &player.export_list_path,
            player.export_list_note.as_deref(),
        );
    }
    if player.import_list_open {
        return views::view_import_list_overlay(
            base,
            &player.import_list_path,
            player.import_list_note.as_deref(),
        );
    }
    if player.save_preset_open {
        return if player.delete_preset_open {
            views::view_delete_preset_overlay(
                base,
                &player.save_preset_name,
                player.save_preset_note,
            )
        } else if player.rename_preset_target.is_some() {
            views::view_rename_preset_overlay(
                base,
                &player.save_preset_name,
                player.save_preset_note,
            )
        } else {
            views::view_save_preset_overlay(base, &player.save_preset_name, player.save_preset_note)
        };
    }
    if player.play_url_open {
        return views::view_play_url_overlay(
            base,
            &player.play_url_url,
            player.play_url_note.as_deref(),
        );
    }
    if player.bookmarks_open {
        return views::view_bookmarks_overlay(base, &player.bookmarks, player.bookmarks_selected);
    }
    if player.sort_menu_open {
        return views::view_sort_menu_overlay(
            base,
            &player.current_view,
            player.sort_menu_selected,
        );
    }
    if player.eq_preset_menu_open {
        // The rows rebuild every refresh — an AUTO song change can add or
        // remove the Rename/Delete rows — so the menu draws the current
        // `preset_choices` list, the same one the keyboard handlers clamp and
        // activate against.
        return views::view_eq_preset_menu_overlay(
            base,
            &views::preset_choices(
                &player.custom_eq_presets,
                player.applied_custom_preset.is_some(),
            ),
            player.eq_preset_menu_selected,
        );
    }
    if player.browse_context_open {
        let (saved_list, saved_lists_exist, queued_here, row_move) =
            crate::ui::handlers::browse::context::context_menu_args(player);
        return views::view_browse_context_overlay(
            base,
            &player.current_view,
            saved_list,
            saved_lists_exist,
            queued_here,
            row_move,
            player.browse_context_selected,
        );
    }
    if player.jump_file_visible {
        let Some((titles, epoch)) = crate::ui::handlers::jump::song_list(player) else {
            return base;
        };
        // Hand the view the player's cached match list when it is current for
        // this list revision and query, so a moved highlight does not filter
        // the whole title list again; a stale cache passes `None` and the
        // rows filter themselves.
        let cached = player.jump_file_matches.current(
            &player.current_view,
            titles.len(),
            epoch,
            &player.jump_file_query,
        );
        return views::view_jump_file_overlay(
            base,
            &player.jump_file_query,
            titles,
            epoch,
            player.jump_file_selected,
            cached,
            Some(player.jump_file_matches.highlight_cell()),
        );
    }
    base
}
