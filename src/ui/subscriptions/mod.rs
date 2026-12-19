//! The iced subscriptions the UI runs, and the event filters behind them.
//!
//! [`subscriptions`] builds the active set from the player's state: the
//! always-on keyboard, mixer, and window-move listeners, the Escape listener
//! while a transient panel is open, and the marquee, playback-position, and
//! spectrum timers while each has something to refresh. Each timer lives in its
//! own module — [`marquee`], [`position`], and [`spectrum`] — fed from the
//! shared std-thread tick source in [`ticks`], because iced's timed subscription
//! is gated behind backend features the app does not enable; each only schedules
//! the actual backend query from its `update` arm, so the UI thread never waits
//! on the audio backend. The event filters that turn iced events into messages
//! live in [`listeners`].

mod listeners;
mod marquee;
mod position;
mod remote;
mod spectrum;
mod ticks;

use std::hash::Hash;

use super::player::WinampPlayer;

use super::{
    Message,
    shortcuts::{
        message_for_add_to_list_with, message_for_bookmarks_with, message_for_browse_context_with,
        message_for_eq_presets_with, message_for_jump_file_with, message_for_options_with,
        message_for_sort_menu_with, message_for_with,
    },
};
use crate::settings::keymap::Keymap;

use marquee::marquee_ticks;
use position::position_ticks;
use remote::remote_commands;
use spectrum::spectrum_ticks;

pub(super) use listeners::{
    escape_key_message, mixer_key_message, mixer_wheel_message, modifiers_message,
    row_drag_message, title_drag_message, visualization_escape_message, window_event_message,
};

// The timer internals are exercised by `ui::tests`, so only a test build needs
// them reachable through this module; `subscriptions` calls the tick
// subscriptions through the imports above.
#[cfg(test)]
pub(super) use marquee::{
    MARQUEE_TICK, marquee_thread_failure_report, marquee_tick_stream, marquee_tick_stream_with,
    spawn_marquee_thread,
};
#[cfg(test)]
pub(super) use position::{
    position_thread_failure_report, position_tick_stream, position_tick_stream_with,
    spawn_position_thread,
};
#[cfg(test)]
pub(super) use spectrum::{
    spawn_spectrum_thread, spectrum_thread_failure_report, spectrum_tick_stream,
    spectrum_tick_stream_with,
};

/// Which keyboard mapper the always-on listener installs: the normal player
/// table, the Jump to File panel's Up/Down pages, the Options menu's, the
/// Sort panel's, the BROWSE context menu's Up/Down/Enter capture, the ADD
/// TO LIST panel's Up/Down pick-list capture, the BOOKMARKS panel's
/// Up/Down/Enter/Delete capture, or the equalizer preset menu's
/// Up/Down/Enter capture.
#[derive(Clone, Copy, Hash)]
enum KeyMode {
    Normal,
    JumpFile,
    Options,
    SortMenu,
    ContextMenu,
    AddToList,
    Bookmarks,
    EqPresets,
}

/// The keyboard listener with the launch's saved overrides captured in its
/// recipe. `listen_with` only takes a plain function, so a keymap (which is
/// not a constant) needs a small custom recipe; the keymap and mode are the
/// recipe's identity, so a different table is a different subscription rather
/// than a silently reused stream.
struct KeyboardListener {
    keymap: Keymap,
    mode: KeyMode,
}

impl iced::advanced::subscription::Recipe for KeyboardListener {
    type Output = Message;

    fn hash(&self, state: &mut iced::advanced::subscription::Hasher) {
        self.keymap.hash(state);
        self.mode.hash(state);
    }

    fn stream(
        self: Box<Self>,
        input: iced::advanced::subscription::EventStream,
    ) -> iced::futures::stream::BoxStream<'static, Self::Output> {
        use iced::futures::{StreamExt, future};

        input
            .filter_map(move |event| {
                let iced::advanced::subscription::Event::Interaction { event, status, .. } = event
                else {
                    return future::ready(None);
                };
                future::ready(route_key(event, status, &self.keymap, self.mode))
            })
            .boxed()
    }
}

fn keyboard_listener(keymap: Keymap, mode: KeyMode) -> iced::Subscription<Message> {
    iced::advanced::subscription::from_recipe(KeyboardListener { keymap, mode })
}

fn route_key(
    event: iced::Event,
    status: iced::event::Status,
    keymap: &Keymap,
    mode: KeyMode,
) -> Option<Message> {
    let iced::Event::Keyboard(event) = event else {
        return None;
    };
    let message = match mode {
        KeyMode::Normal => message_for_with(keymap, event),
        KeyMode::JumpFile => message_for_jump_file_with(keymap, event),
        KeyMode::Options => message_for_options_with(keymap, event),
        KeyMode::SortMenu => message_for_sort_menu_with(keymap, event),
        KeyMode::ContextMenu => message_for_browse_context_with(keymap, event),
        KeyMode::AddToList => message_for_add_to_list_with(keymap, event),
        KeyMode::Bookmarks => message_for_bookmarks_with(keymap, event),
        KeyMode::EqPresets => message_for_eq_presets_with(keymap, event),
    }?;
    // Focus can remain in the covered search box or a slider. Menu
    // navigation must still work, but captured editing keys stay local.
    // Each selection message belongs to its own menu's mode; the modes are
    // mutually exclusive, so one combined match admits them all.
    (status == iced::event::Status::Ignored
        || matches!(message, Message::ToggleOptions)
        || (matches!(
            mode,
            KeyMode::Options
                | KeyMode::SortMenu
                | KeyMode::ContextMenu
                | KeyMode::AddToList
                | KeyMode::Bookmarks
                | KeyMode::EqPresets
        ) && matches!(
            message,
            Message::OptionsSelectionUp
                | Message::OptionsSelectionDown
                | Message::OptionsActivate
                | Message::SortMenuSelectionUp
                | Message::SortMenuSelectionDown
                | Message::SortMenuSelectionActivate
                | Message::BrowseContextSelectionUp
                | Message::BrowseContextSelectionDown
                | Message::BrowseContextSelectionActivate
                | Message::AddToListSelectionUp
                | Message::AddToListSelectionDown
                | Message::BookmarksSelectionUp
                | Message::BookmarksSelectionDown
                | Message::BookmarksSelectionActivate
                | Message::BookmarksSelectionDelete
                | Message::EqPresetSelectionUp
                | Message::EqPresetSelectionDown
                | Message::EqPresetSelectionActivate
        )))
    .then_some(message)
}

/// The player-state flags [`subscriptions`] builds its subscription set from:
/// which timers need a tick, which listeners a panel or drag has joined, and
/// which keyboard mapper is installed. Named fields, not positional
/// parameters — fourteen same-typed flags in a row let a swapped argument
/// compile silently, while a struct makes each call site spell out what it
/// turns on, and `Default` keeps a partial construction short.
#[derive(Default)]
pub(super) struct SubscriptionFlags {
    /// The LCD title needs to scroll, a volume flash is counting down, or a
    /// fade-out is running.
    pub marquee_needed: bool,
    /// Playback is running, or the backend still holds a preview position a
    /// seek can move.
    pub position_needed: bool,
    /// Playback is running and the spectrum bars can move.
    pub spectrum_needed: bool,
    /// A volume or balance readout is showing, so its wheel listener joins.
    pub mixer_readout_showing: bool,
    /// The Jump to File panel is open, swapping in its Up/Down page mapper.
    pub jump_file_open: bool,
    /// The OPTIONS menu is open, swapping in its mapper.
    pub options_open: bool,
    /// The Sort panel is open, swapping in its mapper.
    pub sort_menu_open: bool,
    /// The BROWSE context menu is open, swapping in its Up/Down/Enter
    /// capture.
    pub browse_context_open: bool,
    /// The ADD TO LIST panel is open, swapping in its Up/Down pick-list
    /// capture.
    pub add_to_list_open: bool,
    /// The BOOKMARKS panel is open, swapping in its Up/Down/Enter/Delete
    /// capture.
    pub bookmarks_open: bool,
    /// The equalizer preset menu is open, swapping in its Up/Down/Enter
    /// capture.
    pub eq_preset_menu_open: bool,
    /// A transient panel is open, so the Escape listener joins.
    pub transient_panel_open: bool,
    /// A hand-scroll drag of the LCD title is active.
    pub title_drag_active: bool,
    /// A song-row drag is active.
    pub row_drag_active: bool,
    /// The visualization window is fullscreen, so its Escape listener joins.
    pub visualization_fullscreen: bool,
}

/// Maps the player's state onto [`SubscriptionFlags`], one field per source
/// the closure in the app builder names. The mapping lives in this named
/// function so the coupling test in `src/ui/tests/subscriptions_tests.rs`
/// can call it: the flags' own tests build the struct directly, so a field
/// wired to the wrong player state at the production call site would
/// otherwise compile silently.
pub(super) fn subscription_flags(player: &WinampPlayer) -> SubscriptionFlags {
    SubscriptionFlags {
        marquee_needed: player.needs_lcd_tick(),
        position_needed: player.needs_position_poll(),
        spectrum_needed: player.needs_spectrum_poll(),
        mixer_readout_showing: player.mixer_drag.is_some(),
        jump_file_open: player.jump_file_visible,
        options_open: player.options_visible,
        sort_menu_open: player.sort_menu_open,
        browse_context_open: player.browse_context_open,
        add_to_list_open: player.add_to_list_open,
        bookmarks_open: player.bookmarks_open,
        eq_preset_menu_open: player.eq_preset_menu_open,
        transient_panel_open: player.transient_panel_open(),
        title_drag_active: player.title_drag.is_some(),
        row_drag_active: player.row_drag.is_some(),
        visualization_fullscreen: player.visualization_fullscreen,
    }
}

/// The subscriptions the UI runs: the keyboard listener and the always-on window-move listener,
/// plus the marquee timer while the Now Playing line is too long to fit the LCD's character
/// budget, a volume flash shows, or a fade-out is running, plus the position poll while there is
/// a position to refresh, plus the spectrum poll while playback is running.
///
/// The marquee timer exists to advance the Now Playing title window, and the
/// view ignores that window while the line fits — so ticking for a fitting line
/// would advance nothing. Every message makes iced rebuild the whole visible
/// screen (the library panel included while it shows), so an always-on timer
/// would rebuild the UI four times a second to redraw a bar that cannot change.
/// The timer is therefore subscribed only while the line needs to scroll, a
/// volume flash counts down, or a fade-out is running, and dropped again once none holds.
///
/// The position poll has the same shape: each tick and its replies rebuild the same whole screen,
/// and a stopped player's view clears its current track's time readout (except the `--:--`
/// placeholder), so there is nothing to refresh. It is subscribed while playback is running or the
/// backend still holds a preview (a paused player's position a seek can still move, even before the
/// first position reply); a stopped player leaves it out.
///
/// The spectrum poll runs only while playback is running: a paused or stopped
/// player keeps the last bars the view stored, so ticking would rebuild the
/// whole screen for an unchanged strip.
///
/// Up and Down choose a Jump to File match only while that panel is open;
/// otherwise they keep their normal volume bindings, so the keyboard mapper
/// switches with `jump_file_open`. Otherwise `options_open` selects the
/// options Up/Down/Enter mapper, `sort_menu_open` the Sort panel's, and
/// `browse_context_open` the BROWSE context menu's, then `add_to_list_open`
/// the ADD TO LIST panel's Up/Down pick-list capture, then `bookmarks_open`
/// the BOOKMARKS panel's Up/Down/Enter/Delete capture, then
/// `eq_preset_menu_open` the preset menu's Up/Down/Enter capture, before
/// falling back to normal player shortcuts.
///
/// The Escape listener joins only while a transient panel is open, so Escape
/// outside a panel rebuilds no screen. It uses the event-with-status form
/// because the panel boxes hold focus and the focused `TextInput` captures
/// Escape, which an ignored-only keyboard feed would drop.
///
/// The visualization Escape listener joins only while the visualization window is fullscreen, so
/// Escape outside fullscreen rebuilds no screen. It uses the event-with-status form for the same
/// reason as the panel Escape listener.
///
/// The title-drag listener joins only while a hand-scroll drag of the LCD title is active, so
/// cursor moves rebuild the screen only then.
///
/// The window-move listener is always on: it maps iced's `Moved` window event to
/// `Message::WindowMoved`, so a move stores the window's screen position for the next launch
/// after the minimized check drops a parked window's placement. A move that leaves the stored
/// position unchanged writes nothing.
///
/// The window close-request listener is always on:
/// it turns the window manager's request into `Message::WindowCloseRequested`, which exits the
/// daemon for the main window and closes the playlist editor for its own. The close-event feed
/// is always on too, so the playlist editor's window-manager close reaches `Message::WindowClosed`
/// and clears the PL pressed state.
///
/// The remote-control listener joins when the socket listener started; it is
/// always on otherwise a second invocation could connect to a player that
/// never reads its command. `None` means remote control is off for this run.
pub(super) fn subscriptions(
    flags: SubscriptionFlags,
    keymap: &Keymap,
    remote_channel: Option<&std::sync::Arc<std::sync::Mutex<std::sync::mpsc::Receiver<Message>>>>,
) -> Vec<iced::Subscription<Message>> {
    let keyboard_listener = if flags.jump_file_open {
        keyboard_listener(keymap.clone(), KeyMode::JumpFile)
    } else if flags.options_open {
        keyboard_listener(keymap.clone(), KeyMode::Options)
    } else if flags.sort_menu_open {
        keyboard_listener(keymap.clone(), KeyMode::SortMenu)
    } else if flags.browse_context_open {
        keyboard_listener(keymap.clone(), KeyMode::ContextMenu)
    } else if flags.add_to_list_open {
        keyboard_listener(keymap.clone(), KeyMode::AddToList)
    } else if flags.bookmarks_open {
        keyboard_listener(keymap.clone(), KeyMode::Bookmarks)
    } else if flags.eq_preset_menu_open {
        keyboard_listener(keymap.clone(), KeyMode::EqPresets)
    } else {
        keyboard_listener(keymap.clone(), KeyMode::Normal)
    };
    let mut subscriptions = vec![
        keyboard_listener,
        iced::event::listen_with(mixer_key_message),
        iced::event::listen_with(modifiers_message),
        iced::event::listen_with(window_event_message),
        iced::window::close_requests().map(Message::WindowCloseRequested),
        iced::window::close_events().map(Message::WindowClosed),
    ];
    if flags.mixer_readout_showing {
        subscriptions.push(iced::event::listen_with(mixer_wheel_message));
    }
    if flags.marquee_needed {
        subscriptions.push(marquee_ticks());
    }
    if flags.position_needed {
        subscriptions.push(position_ticks());
    }
    if flags.spectrum_needed {
        subscriptions.push(spectrum_ticks());
    }
    if flags.transient_panel_open {
        subscriptions.push(iced::event::listen_with(escape_key_message));
    }
    if flags.title_drag_active {
        subscriptions.push(iced::event::listen_with(title_drag_message));
    }
    if flags.row_drag_active {
        subscriptions.push(iced::event::listen_with(row_drag_message));
    }
    if flags.visualization_fullscreen {
        subscriptions.push(iced::event::listen_with(visualization_escape_message));
    }
    if let Some(remote) = remote_channel {
        subscriptions.push(remote_commands(std::sync::Arc::clone(remote)));
    }
    subscriptions
}
