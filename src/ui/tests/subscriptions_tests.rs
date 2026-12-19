use super::*;
use crate::settings::keymap::Keymap;

/// How many subscriptions `subscriptions` returns with only `active` turned on.
/// `jump_file_open`, `options_open`, `sort_menu_open`, `browse_context_open`,
/// `add_to_list_open`, `bookmarks_open`, and `eq_preset_menu_open` swap which
/// mapper the single key listener routes through, so they never change the
/// count.
fn subscription_count(active: SubscriptionFlags) -> usize {
    subscriptions(active, &Keymap::default(), None).len()
}

// The app builder's `.subscription` closure maps the player's state onto
// `SubscriptionFlags` field by field through `subscription_flags` (in
// `src/ui/subscriptions/mod.rs`); the count tests above and below build the
// flags directly, so a flag wired to the wrong player state at that one
// production call site would compile silently. This test pins the mapping:
// every flag reads the state its field doc names. The settled player keeps
// them all off; the stateful players alternate true and false across the
// sources so a flag wired to a source of the opposite value fails an
// asserted field.
#[test]
fn subscription_flags_routes_each_player_state_to_its_flag() {
    use crate::ui::handlers::browse::row_drag::RowDrag;

    // The settled player: no panel, no drag, playback stopped, no flash —
    // every flag off.
    let (player, _state) = test_player();
    let flags = subscription_flags(&player);
    assert!(!flags.marquee_needed);
    assert!(!flags.position_needed);
    assert!(!flags.spectrum_needed);
    assert!(!flags.mixer_readout_showing);
    assert!(!flags.jump_file_open);
    assert!(!flags.options_open);
    assert!(!flags.sort_menu_open);
    assert!(!flags.browse_context_open);
    assert!(!flags.add_to_list_open);
    assert!(!flags.bookmarks_open);
    assert!(!flags.eq_preset_menu_open);
    assert!(!flags.transient_panel_open);
    assert!(!flags.title_drag_active);
    assert!(!flags.row_drag_active);
    assert!(!flags.visualization_fullscreen);

    // The row-drag player: the row drag, a mixer readout, four panels, and
    // fullscreen are on; the title drag and Options, the context menu, and
    // BOOKMARKS are off; the volume flash ticks the LCD and the stored
    // position refreshes, while stopped playback keeps the spectrum out.
    let (mut player, _state) = test_player();
    player.jump_file_visible = true;
    player.sort_menu_open = true;
    player.add_to_list_open = true;
    player.eq_preset_menu_open = true;
    player.visualization_fullscreen = true;
    player.mixer_drag = Some(views::MixerDrag::Volume);
    player.row_drag = Some(RowDrag {
        epoch: 0,
        source: 0,
    });
    player.mixer_flash_ticks = 2;
    player.playback_position = Some(Duration::from_secs(45));
    let flags = subscription_flags(&player);
    assert!(flags.marquee_needed, "the volume flash ticks the LCD");
    assert!(flags.position_needed, "a stored position refreshes");
    assert!(!flags.spectrum_needed, "playback is stopped");
    assert!(flags.mixer_readout_showing);
    assert!(flags.jump_file_open);
    assert!(!flags.options_open);
    assert!(flags.sort_menu_open);
    assert!(!flags.browse_context_open);
    assert!(flags.add_to_list_open);
    assert!(!flags.bookmarks_open);
    assert!(flags.eq_preset_menu_open);
    assert!(
        flags.transient_panel_open,
        "Jump to File is open, so the Escape listener joins"
    );
    assert!(!flags.title_drag_active);
    assert!(flags.row_drag_active);

    // The title-drag player: the LCD hand-scroll drag is the active one and
    // no panel is open; the flash and stored position still tick the LCD and
    // the position poll.
    let (mut player, _state) = test_player();
    player.mixer_drag = Some(views::MixerDrag::Volume);
    player.playback_position = Some(Duration::from_secs(45));
    let _ = update(&mut player, Message::TitleDragPressed);
    let flags = subscription_flags(&player);
    assert!(flags.title_drag_active);
    assert!(!flags.row_drag_active);
    assert!(flags.mixer_readout_showing);
    assert!(
        !flags.marquee_needed,
        "the title drag suppresses the marquee, and no flash or fade runs"
    );
    assert!(flags.position_needed);
    assert!(!flags.transient_panel_open);
}

#[test]
fn alt_o_routes_captured_text_with_options_open_or_closed() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    for (jump_file_open, options_open) in [(false, false), (false, true), (true, false)] {
        let listener = subscriptions(
            SubscriptionFlags {
                jump_file_open,
                options_open,
                transient_panel_open: true,
                ..SubscriptionFlags::default()
            },
            &Keymap::default(),
            None,
        )
        .remove(0);
        let recipe = subscription::into_recipes(listener).remove(0);
        let (mut player, _) = test_player();
        player.search_query = "test".into();
        player.options_visible = options_open;
        player.jump_file_visible = jump_file_open;
        let mut renderer = layout_capture::headless_renderer();
        let mut interface = iced_runtime::user_interface::UserInterface::build(
            screen::view(&player),
            layout_capture::limits().max(),
            iced_runtime::user_interface::Cache::new(),
            &mut renderer,
        );
        interface.operate(
            &renderer,
            &mut iced::advanced::widget::operation::focusable::focus::<()>(BROWSE_SEARCH_ID.into()),
        );
        // Exercise printable Alt+O through the real focused widget tree.
        let events = [Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Character("o".into()),
            modified_key: keyboard::Key::Character("o".into()),
            physical_key: keyboard::key::Physical::Code(keyboard::key::Code::KeyO),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::ALT,
            text: Some("o".into()),
            repeat: false,
        })];
        let mut messages = Vec::new();
        let (_, statuses) = interface.update(
            &events,
            iced::mouse::Cursor::Unavailable,
            &mut renderer,
            &mut iced::advanced::clipboard::Null,
            &mut messages,
        );
        assert!(
            !messages
                .iter()
                .any(|message| matches!(message, Message::SearchChanged(_)))
        );
        drop(interface);
        let mut interactions: Vec<_> = events
            .into_iter()
            .zip(statuses)
            .map(|(event, status)| subscription::Event::Interaction {
                window: iced::window::Id::unique(),
                event,
                status,
            })
            .collect();
        interactions.extend(["p"].map(|text| subscription::Event::Interaction {
            window: iced::window::Id::unique(),
            event: Event::Keyboard(keyboard::Event::KeyPressed {
                key: keyboard::Key::Character(text.into()),
                modified_key: keyboard::Key::Character(text.into()),
                physical_key: keyboard::key::Physical::Code(if text == "o" {
                    keyboard::key::Code::KeyO
                } else {
                    keyboard::key::Code::KeyP
                }),
                location: keyboard::Location::Standard,
                modifiers: keyboard::Modifiers::ALT,
                text: Some(text.into()),
                repeat: false,
            }),
            status: Status::Captured,
        }));
        let routed = block_on(
            recipe
                .stream(Box::pin(stream::iter(interactions)))
                .collect::<Vec<_>>(),
        );
        assert!(matches!(routed.as_slice(), [Message::ToggleOptions]));
        for message in messages.into_iter().chain(routed) {
            let _ = update(&mut player, message);
        }
        assert_eq!(player.search_query, "test");
        assert_eq!(player.options_visible, !options_open);
    }
}

#[test]
fn options_navigation_routes_captured_search_keys_without_submitting() {
    use iced::advanced::{subscription, widget::operation::focusable};
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard, mouse};

    let (mut player, _) = test_player();
    player.search_query = "test".into();
    let _ = update(&mut player, Message::ToggleOptions);
    let mut renderer = layout_capture::headless_renderer();
    let mut interface = iced_runtime::user_interface::UserInterface::build(
        screen::view(&player),
        layout_capture::limits().max(),
        iced_runtime::user_interface::Cache::new(),
        &mut renderer,
    );
    // Ctrl+F can focus the search box even while the menu is open.
    interface.operate(
        &renderer,
        &mut focusable::focus::<()>(BROWSE_SEARCH_ID.into()),
    );
    let events: Vec<_> = [
        keyboard::key::Named::ArrowDown,
        keyboard::key::Named::ArrowUp,
        keyboard::key::Named::Enter,
    ]
    .into_iter()
    .map(|named| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: keyboard::Key::Named(named),
            modified_key: keyboard::Key::Named(named),
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        })
    })
    .collect();
    let mut messages = Vec::new();
    let (_, statuses) = interface.update(
        &events,
        mouse::Cursor::Unavailable,
        &mut renderer,
        &mut iced::advanced::clipboard::Null,
        &mut messages,
    );
    assert_eq!(statuses[2], Status::Captured);
    assert!(
        !messages
            .iter()
            .any(|m| matches!(m, Message::SearchSubmitted))
    );
    drop(interface);

    // Exercise the installed subscription, including its event-status filter.
    let listener = subscriptions(
        SubscriptionFlags {
            options_open: true,
            transient_panel_open: true,
            ..SubscriptionFlags::default()
        },
        &Keymap::default(),
        None,
    )
    .remove(0);
    let recipe = subscription::into_recipes(listener).remove(0);
    let input = stream::iter(events.into_iter().zip(statuses).map(|(event, status)| {
        subscription::Event::Interaction {
            window: iced::window::Id::unique(),
            event,
            status,
        }
    }));
    let routed = block_on(recipe.stream(Box::pin(input)).collect::<Vec<_>>());
    assert!(matches!(
        routed.as_slice(),
        [
            Message::OptionsSelectionDown,
            Message::OptionsSelectionUp,
            Message::OptionsActivate
        ]
    ));
    for message in messages.into_iter().chain(routed) {
        let _ = update(&mut player, message);
    }
    assert!(player.always_on_top);
    assert!(!player.options_visible);
    assert!(!player.search_active);
}

// The Sort panel's and the BROWSE context menu's navigation messages join the
// options menu's captured-event allowance: with either menu open, plain
// Up/Down/Enter route to its selection messages even while focus can remain
// in a covered search box, and every other captured key stays local — the
// trailing `x` press below is captured, so it must route to nothing.
#[test]
fn sort_menu_and_context_menu_navigation_joins_the_captured_event_allowance() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    let key_event = |key: keyboard::Key| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        })
    };
    let statuses = vec![Status::Captured; 4];

    for (sort_menu_open, browse_context_open) in [(true, false), (false, true)] {
        let events = [
            key_event(keyboard::Key::Named(keyboard::key::Named::ArrowDown)),
            key_event(keyboard::Key::Named(keyboard::key::Named::ArrowUp)),
            key_event(keyboard::Key::Named(keyboard::key::Named::Enter)),
            key_event(keyboard::Key::Character("x".into())),
        ];
        let listener = subscriptions(
            SubscriptionFlags {
                sort_menu_open,
                browse_context_open,
                ..SubscriptionFlags::default()
            },
            &Keymap::default(),
            None,
        )
        .remove(0);
        let recipe = subscription::into_recipes(listener).remove(0);
        let input = stream::iter(events.into_iter().zip(statuses.clone()).map(
            |(event, status)| subscription::Event::Interaction {
                window: iced::window::Id::unique(),
                event,
                status,
            },
        ));
        let routed = block_on(recipe.stream(Box::pin(input)).collect::<Vec<_>>());
        if sort_menu_open {
            assert!(
                matches!(
                    routed.as_slice(),
                    [
                        Message::SortMenuSelectionDown,
                        Message::SortMenuSelectionUp,
                        Message::SortMenuSelectionActivate
                    ]
                ),
                "the Sort panel's mapper must route its selection messages: {routed:?}"
            );
        } else {
            assert!(
                matches!(
                    routed.as_slice(),
                    [
                        Message::BrowseContextSelectionDown,
                        Message::BrowseContextSelectionUp,
                        Message::BrowseContextSelectionActivate
                    ]
                ),
                "the context menu's mapper must route its selection messages: {routed:?}"
            );
        }
    }
}

// The BOOKMARKS panel's row navigation joins the same allowance: with the
// panel open, plain Up, Down, Enter, and Delete route to its selection
// messages even while a covered control has focus and captures them — Delete
// included, so the key removes the highlighted bookmark instead of the showing
// songs list's selected row — and the trailing captured `x` press routes
// nothing.
#[test]
fn bookmarks_navigation_joins_the_captured_event_allowance() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    let key_event = |key: keyboard::Key| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        })
    };
    let statuses = vec![Status::Captured; 5];

    let events = [
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowDown)),
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowUp)),
        key_event(keyboard::Key::Named(keyboard::key::Named::Enter)),
        key_event(keyboard::Key::Named(keyboard::key::Named::Delete)),
        key_event(keyboard::Key::Character("x".into())),
    ];
    let listener = subscriptions(
        SubscriptionFlags {
            bookmarks_open: true,
            ..SubscriptionFlags::default()
        },
        &Keymap::default(),
        None,
    )
    .remove(0);
    let recipe = subscription::into_recipes(listener).remove(0);
    let input = stream::iter(events.into_iter().zip(statuses).map(|(event, status)| {
        subscription::Event::Interaction {
            window: iced::window::Id::unique(),
            event,
            status,
        }
    }));
    let routed = block_on(recipe.stream(Box::pin(input)).collect::<Vec<_>>());
    assert!(
        matches!(
            routed.as_slice(),
            [
                Message::BookmarksSelectionDown,
                Message::BookmarksSelectionUp,
                Message::BookmarksSelectionActivate,
                Message::BookmarksSelectionDelete
            ]
        ),
        "the BOOKMARKS panel's mapper must route its selection messages: {routed:?}"
    );
}

// The equalizer preset menu's row navigation joins the same allowance: with
// the menu open, plain Up, Down, and Enter route to its selection messages
// even while focus can remain in a covered search box or a slider, and the
// trailing captured `x` press routes to nothing.
#[test]
fn eq_preset_menu_navigation_joins_the_captured_event_allowance() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    let key_event = |key: keyboard::Key| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        })
    };
    let statuses = vec![Status::Captured; 4];

    let events = [
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowDown)),
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowUp)),
        key_event(keyboard::Key::Named(keyboard::key::Named::Enter)),
        key_event(keyboard::Key::Character("x".into())),
    ];
    let listener = subscriptions(
        SubscriptionFlags {
            eq_preset_menu_open: true,
            ..SubscriptionFlags::default()
        },
        &Keymap::default(),
        None,
    )
    .remove(0);
    let recipe = subscription::into_recipes(listener).remove(0);
    let input = stream::iter(events.into_iter().zip(statuses).map(|(event, status)| {
        subscription::Event::Interaction {
            window: iced::window::Id::unique(),
            event,
            status,
        }
    }));
    let routed = block_on(recipe.stream(Box::pin(input)).collect::<Vec<_>>());
    assert!(
        matches!(
            routed.as_slice(),
            [
                Message::EqPresetSelectionDown,
                Message::EqPresetSelectionUp,
                Message::EqPresetSelectionActivate
            ]
        ),
        "the preset menu's mapper must route its selection messages: {routed:?}"
    );
}

// The ADD TO LIST panel's pick-list navigation joins the same allowance: with
// the panel open, plain Up/Down route to its selection messages even while
// the name box has focus and captures them. Enter is not captured by the
// panel's mapper — it is the box's submit — so its fall-through `OpenSelected`
// mapping is not on the allowance and a Captured Enter routes nothing, and the
// trailing captured `x` press routes nothing either.
#[test]
fn add_to_list_navigation_joins_the_captured_event_allowance() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    let key_event = |key: keyboard::Key| {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers: keyboard::Modifiers::NONE,
            text: None,
            repeat: false,
        })
    };
    let statuses = vec![Status::Captured; 4];

    let events = [
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowDown)),
        key_event(keyboard::Key::Named(keyboard::key::Named::ArrowUp)),
        key_event(keyboard::Key::Named(keyboard::key::Named::Enter)),
        key_event(keyboard::Key::Character("x".into())),
    ];
    let listener = subscriptions(
        SubscriptionFlags {
            add_to_list_open: true,
            ..SubscriptionFlags::default()
        },
        &Keymap::default(),
        None,
    )
    .remove(0);
    let recipe = subscription::into_recipes(listener).remove(0);
    let input = stream::iter(
        events
            .into_iter()
            .zip(statuses.clone())
            .map(|(event, status)| subscription::Event::Interaction {
                window: iced::window::Id::unique(),
                event,
                status,
            }),
    );
    let routed = block_on(recipe.stream(Box::pin(input)).collect::<Vec<_>>());
    assert!(
        matches!(
            routed.as_slice(),
            [
                Message::AddToListSelectionDown,
                Message::AddToListSelectionUp
            ]
        ),
        "the ADD TO LIST mapper must route only its two selection messages under Captured events: {routed:?}"
    );
}

// `route_key`'s status filter: a mapped shortcut routes only when no widget
// captured its event, apart from the exceptions the tests above pin —
// Alt+O's `ToggleOptions` in any mode, the Up/Down/Enter of the options
// menu, the Sort panel, and the BROWSE context menu while that menu is open,
// and the ADD TO LIST panel's Up/Down while it is open.
// This pins the general rule those exceptions carve out: a
// mapped message that is not an exception routes nothing when its event
// arrives `Captured` (a focused search box keeps the letters and Enter typed
// into it), and routes the same message when the event arrives `Ignored`.
// Captured and Ignored events go through separate streams so an inverted
// filter — routing the Captured ones instead of the Ignored ones — fails too:
// the two streams would swap contents. Jump to File mode is the documented
// case (docs/invariants.md, "Jump to File panel"): the filter box captures
// printable keys, so a `Captured` `j` must not toggle the panel — typing
// filters instead.
//
// The expected messages come from the default keymap's action table
// (`settings::keymap::actions`): `x`→play→`Play`, `Enter`→open-selected→
// `OpenSelected`, `ArrowUp`→volume-up→`VolumeUp`, `j`→jump-file→
// `ToggleJumpFile`.
#[test]
fn a_captured_mapped_shortcut_is_dropped_while_an_ignored_one_routes() {
    use iced::advanced::subscription;
    use iced::futures::{StreamExt, executor::block_on, stream};
    use iced::{Event, event::Status, keyboard};

    fn pressed(key: keyboard::Key, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }

    // Build the Normal-mode (jump_file_open=false) or JumpFile-mode keyboard
    // listener, feed it these interactions, and return the messages it routed.
    let route = |jump_file_open: bool, events: Vec<(Event, Status)>| -> Vec<Message> {
        let listener = subscriptions(
            SubscriptionFlags {
                jump_file_open,
                ..SubscriptionFlags::default()
            },
            &Keymap::default(),
            None,
        )
        .remove(0);
        let recipe = subscription::into_recipes(listener).remove(0);
        let interactions: Vec<_> = events
            .into_iter()
            .map(|(event, status)| subscription::Event::Interaction {
                window: iced::window::Id::unique(),
                event,
                status,
            })
            .collect();
        block_on(
            recipe
                .stream(Box::pin(stream::iter(interactions)))
                .collect::<Vec<_>>(),
        )
    };

    let x = || keyboard::Key::Character("x".into());
    let enter = || keyboard::Key::Named(keyboard::key::Named::Enter);
    let up = || keyboard::Key::Named(keyboard::key::Named::ArrowUp);
    let j = || keyboard::Key::Character("j".into());
    let none = keyboard::Modifiers::NONE;

    // Normal mode: a Captured mapped shortcut routes nothing — the focused
    // widget keeps it.
    assert!(
        route(
            false,
            vec![
                (pressed(x(), none), Status::Captured),
                (pressed(enter(), none), Status::Captured),
                (pressed(up(), none), Status::Captured),
            ]
        )
        .is_empty(),
        "Captured shortcuts must not route while a widget holds focus"
    );
    // The same keys with Status::Ignored route their mapped messages.
    let ignored = route(
        false,
        vec![
            (pressed(x(), none), Status::Ignored),
            (pressed(enter(), none), Status::Ignored),
            (pressed(up(), none), Status::Ignored),
        ],
    );
    assert_eq!(
        ignored.len(),
        3,
        "all three Ignored shortcuts route: {ignored:?}"
    );
    assert!(matches!(ignored[0], Message::Play));
    assert!(matches!(ignored[1], Message::OpenSelected));
    assert!(matches!(ignored[2], Message::VolumeUp));

    // Jump to File mode: a Captured `j` types into the filter box instead of
    // toggling the panel; an Ignored `j` routes ToggleJumpFile.
    assert!(
        route(true, vec![(pressed(j(), none), Status::Captured)]).is_empty(),
        "a Captured j must not toggle the panel — typing filters"
    );
    let ignored_j = route(true, vec![(pressed(j(), none), Status::Ignored)]);
    assert_eq!(
        ignored_j.len(),
        1,
        "an Ignored j routes ToggleJumpFile: {ignored_j:?}"
    );
    assert!(matches!(ignored_j[0], Message::ToggleJumpFile));
}

// The marquee timer advances the title window by one character without
// scheduling any work. The timer itself runs only while the LCD needs a tick
// (see `the_marquee_timer_runs_only_while_the_lcd_needs_a_tick`), so a tick
// either scrolls the bar or counts down a volume flash.
#[test]
fn marquee_tick_advances_the_offset() {
    let (mut player, _state) = test_player();

    assert_message_schedules_no_work(&mut player, Message::MarqueeTick);
    assert_eq!(player.marquee_offset, 1);
    assert_message_schedules_no_work(&mut player, Message::MarqueeTick);
    assert_eq!(player.marquee_offset, 2);
}

// Every message makes iced rebuild the whole visible screen, the library panel
// included while it shows, so the marquee timer must not run for a line that
// fits the LCD whole with no flash or fade: it would rebuild the UI four times a second
// to redraw a bar that cannot change. The keyboard and window-move listeners and
// the close-request and close-event feeds always run, so the subscription set is six listeners
// until the LCD needs a tick.
#[test]
fn the_marquee_timer_runs_only_while_the_lcd_needs_a_tick() {
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            marquee_needed: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
    assert_eq!(
        subscription_count(SubscriptionFlags {
            mixer_readout_showing: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
}

// The key listener that clears a mixer readout is always subscribed: a slider's
// arrow-key change sets the readout during the very event the listener must
// then see. The wheel listener joins only while a readout shows, so plain list
// scrolling rebuilds no screen.
// The Escape listener joins only while a transient panel is open, so Escape
// outside a panel rebuilds no screen.
#[test]
fn the_escape_listener_runs_only_while_a_transient_panel_is_open() {
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            transient_panel_open: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
}

// A plain or Shift-held Escape press is the panel-dismiss key, and the status
// is ignored so a focused text box that captures the press cannot swallow it.
// Modifier chords, the release, and other keys send nothing and keep their
// existing bindings.
#[test]
fn escape_key_message_maps_escape_but_not_its_chords_or_other_keys() {
    use iced::{Event, event::Status, keyboard, window};
    fn press(key: keyboard::Key, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }
    let escape = keyboard::Key::Named(keyboard::key::Named::Escape);

    assert!(matches!(
        escape_key_message(
            press(escape.clone(), keyboard::Modifiers::NONE),
            Status::Captured,
            window::Id::unique()
        ),
        Some(Message::EscapePressed)
    ));
    assert!(matches!(
        escape_key_message(
            press(escape.clone(), keyboard::Modifiers::SHIFT),
            Status::Captured,
            window::Id::unique()
        ),
        Some(Message::EscapePressed)
    ));
    for modifiers in [
        keyboard::Modifiers::CTRL,
        keyboard::Modifiers::ALT,
        keyboard::Modifiers::LOGO,
    ] {
        assert!(
            escape_key_message(
                press(escape.clone(), modifiers),
                Status::Ignored,
                window::Id::unique()
            )
            .is_none()
        );
    }

    let release = Event::Keyboard(keyboard::Event::KeyReleased {
        key: escape.clone(),
        modified_key: escape,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::NONE,
    });
    assert!(escape_key_message(release, Status::Ignored, window::Id::unique()).is_none());
    assert!(
        escape_key_message(
            press(
                keyboard::Key::Named(keyboard::key::Named::Enter),
                keyboard::Modifiers::NONE
            ),
            Status::Ignored,
            window::Id::unique()
        )
        .is_none()
    );
}

#[test]
fn the_mixer_nudge_listener_is_always_subscribed() {
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            marquee_needed: true,
            position_needed: true,
            spectrum_needed: true,
            ..SubscriptionFlags::default()
        }),
        9
    );
    assert_eq!(
        subscription_count(SubscriptionFlags {
            mixer_readout_showing: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
}

// The position poll has the same cost as the marquee: every tick and reply
// rebuilds the whole visible screen, the library panel included while it
// shows. A stopped player's view clears its current track's time readout
// (except the `--:--` placeholder), so the poll must leave the subscription
// set then, and join it again only while playback is running or the backend
// still holds a preview whose position a seek can move.
#[test]
fn the_position_timer_runs_only_while_there_is_a_position_to_refresh() {
    assert_eq!(
        subscription_count(SubscriptionFlags {
            position_needed: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
    assert_eq!(
        subscription_count(SubscriptionFlags {
            marquee_needed: true,
            position_needed: true,
            ..SubscriptionFlags::default()
        }),
        8
    );

    let (mut player, state) = test_player();
    assert!(!player.needs_position_poll());

    state.blocking_lock().play();
    assert!(player.needs_position_poll());

    player.playback_position = Some(Duration::from_secs(45));
    state.blocking_lock().pause();
    assert!(player.needs_position_poll());

    player.playback_position = None;
    state.blocking_lock().stop();
    assert!(!player.needs_position_poll());
}

// The spectrum poll costs the same as the others: it is subscribed only while
// playback runs, since a paused or stopped player keeps the last bars the view
// already stored. Shading the main window also drops it while no visualization
// window is open, because the shade strip draws no visualizer.
#[test]
fn the_spectrum_timer_runs_only_while_playback_runs() {
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            spectrum_needed: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
    assert_eq!(
        subscription_count(SubscriptionFlags {
            marquee_needed: true,
            position_needed: true,
            spectrum_needed: true,
            ..SubscriptionFlags::default()
        }),
        9
    );

    let (mut player, state) = test_player();
    assert!(!player.needs_spectrum_poll());

    state.blocking_lock().play();
    assert!(player.needs_spectrum_poll());

    // The shade strip draws no visualizer, so a rolled-up window leaves the
    // poll out; an open visualization window still draws the same stored bars
    // and keeps it subscribed.
    player.shaded = true;
    assert!(!player.needs_spectrum_poll());
    player.visualization_window = Some(iced::window::Id::unique());
    assert!(player.needs_spectrum_poll());
    player.visualization_window = None;
    player.shaded = false;
    assert!(player.needs_spectrum_poll());

    state.blocking_lock().pause();
    assert!(!player.needs_spectrum_poll());

    state.blocking_lock().play();
    assert!(player.needs_spectrum_poll());

    state.blocking_lock().stop();
    assert!(!player.needs_spectrum_poll());
}

// The timer is subscribed from the player's own view of the bar: the same
// number, label, and artist the view renders, measured the same way. A line
// that fits leaves the timer unsubscribed; a line past the LCD's character
// budget needs it, and the playlist number prefix counts toward that budget.
#[test]
fn the_player_knows_when_the_now_playing_line_needs_the_marquee() {
    let (mut player, state) = test_player();

    // Nothing is current: the bar reads "Nothing", which fits.
    assert!(!player.needs_marquee());

    // A known track with a short title fits — until its row number joins the
    // line. "One" (3) plus "The Sample Band" (15) and " - " (3) is 21
    // characters; the 3-character `"1. "` prefix pushes it past the
    // 22-character budget.
    player.known_tracks.insert(
        "song-1".to_string(),
        known_track("One", "The Sample Band", ""),
    );
    state.blocking_lock().current_track = Some("song-1".to_string());
    assert!(!player.needs_marquee());
    player
        .known_tracks
        .get_mut("song-1")
        .expect("seeded")
        .number = "1. ".to_string();
    assert!(player.needs_marquee());

    // A title that pushes the line past the LCD's budget needs the marquee.
    player.known_tracks.insert(
        "song-2".to_string(),
        known_track("A Title Too Long For The LCD", "The Sample Band", "2. "),
    );
    state.blocking_lock().current_track = Some("song-2".to_string());
    assert!(player.needs_marquee());
}

// Autoscroll off silences the marquee for the same too-long line that
// scrolls while it is on, and the drag guards ahead of the flag keep their
// seats: an in-progress scroll still pauses the tick either way.
#[test]
fn autoscroll_off_silences_the_marquee_and_the_drag_guard_wins() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-2".to_string(),
        known_track("A Title Too Long For The LCD", "The Sample Band", "2. "),
    );
    state.blocking_lock().current_track = Some("song-2".to_string());
    assert!(player.needs_marquee());

    player.marquee_autoscroll = false;
    assert!(!player.needs_marquee());

    // A hand scroll pauses the timer with autoscroll back on, too.
    player.marquee_autoscroll = true;
    let _ = update(&mut player, Message::TitleDragPressed);
    assert!(!player.needs_marquee());
    let _ = update(&mut player, Message::TitleDragReleased);
    assert!(player.needs_marquee());

    // The gate sits inside `needs_marquee`, so the whole LCD tick drops out
    // with autoscroll off while no flash or fade is counting down — and a
    // tick that does arrive only while the timer is subscribed leaves the
    // stopped offset alone, so turning autoscroll back on resumes from there.
    assert!(player.needs_lcd_tick());
    player.marquee_autoscroll = false;
    assert!(!player.needs_lcd_tick());
}

// The shade strip draws no title, so a rolled-up window leaves the marquee out
// even for a line that scrolls when unshaded, while a fade-out still counts
// down: the fade must stop the transport while shaded.
#[test]
fn shading_leaves_the_marquee_out_while_a_fade_still_counts_down() {
    let (mut player, state) = test_player();
    player.known_tracks.insert(
        "song-2".to_string(),
        known_track("A Title Too Long For The LCD", "The Sample Band", "2. "),
    );
    state.blocking_lock().current_track = Some("song-2".to_string());
    assert!(player.needs_lcd_tick());

    player.shaded = true;
    assert!(!player.needs_lcd_tick());

    player.fade_out_ticks = 1;
    assert!(player.needs_lcd_tick());
    player.fade_out_ticks = 0;

    player.mixer_flash_ticks = 1;
    assert!(player.needs_lcd_tick());
    player.mixer_flash_ticks = 0;

    player.shaded = false;
    assert!(player.needs_lcd_tick());
}

// A slow UI must not kill the timer: the futures channel holds
// `buffer + senders` messages — two for its one sender — so after the receiver
// lets two ticks queue, the next send finds it full. The sender must drop that
// tick and keep running rather than stop forever. Sleeping through several
// tick periods without polling first forces those full-channel sends; the
// third tick read below can then only arrive if the thread survived them.
#[test]
fn marquee_ticks_keep_ticking_when_the_receiver_falls_behind() {
    use futures::StreamExt;

    let mut ticks = marquee_tick_stream();
    // Queue both messages the channel can hold, then leave the sender several
    // ticks to attempt more sends while the channel is full.
    std::thread::sleep(MARQUEE_TICK * 6);

    let first = futures::executor::block_on(await_or_timeout(
        "first marquee tick",
        TASK_TIMEOUT,
        ticks.next(),
    ));
    assert!(matches!(first, Some(Message::MarqueeTick)));
    let second = futures::executor::block_on(await_or_timeout(
        "second marquee tick",
        TASK_TIMEOUT,
        ticks.next(),
    ));
    assert!(matches!(second, Some(Message::MarqueeTick)));
    let third = futures::executor::block_on(await_or_timeout(
        "marquee tick after a full channel",
        TASK_TIMEOUT,
        ticks.next(),
    ));
    assert!(
        matches!(third, Some(Message::MarqueeTick)),
        "the timer stopped after a full channel"
    );
}

// A newly selected song must start its title at character zero rather than
// inheriting the previous song's scroll position.
#[test]
fn track_selected_resets_the_marquee_offset() {
    let (mut player, _state) = test_player();
    let _ = update(&mut player, Message::SongsLoaded(stepping_songs()));
    player.marquee_offset = 7;

    let _ = update(&mut player, Message::TrackSelected { epoch: 1, index: 0 });

    assert_eq!(player.marquee_offset, 0);
}

#[test]
fn spectrum_tick_queries_spectrum_and_carries_the_epoch() {
    let (_recording, mut player, _state) = player_with_recording();
    let epoch = player.position_epoch;
    let replies = task_outputs(update(&mut player, Message::SpectrumTick), "spectrum tick");

    assert!(
        replies.iter().any(|message| matches!(
            message,
            Message::Spectrum { epoch: reply_epoch, spectrum: Some(spectrum) }
                if *reply_epoch == epoch && **spectrum == recording_spectrum()
        )),
        "the tick must query the spectrum at its epoch: {replies:?}"
    );
}

#[test]
fn position_tick_stream_emits_position_ticks() {
    use futures::StreamExt;

    let mut ticks = position_tick_stream();
    for what in ["first position tick", "second position tick"] {
        let tick = futures::executor::block_on(await_or_timeout(what, TASK_TIMEOUT, ticks.next()));
        assert!(
            matches!(tick, Some(Message::PositionTick)),
            "{what} did not yield PositionTick: {tick:?}"
        );
    }
}

// The spectrum poll's stream emits the tick its `update` arm turns into a
// backend query, just as the position stream does: without this, the
// visualizer would never refresh even though the subscription is wired.
#[test]
fn spectrum_tick_stream_emits_spectrum_ticks() {
    use futures::StreamExt;

    let mut ticks = spectrum_tick_stream();
    for what in ["first spectrum tick", "second spectrum tick"] {
        let tick = futures::executor::block_on(await_or_timeout(what, TASK_TIMEOUT, ticks.next()));
        assert!(
            matches!(tick, Some(Message::SpectrumTick)),
            "{what} did not yield SpectrumTick: {tick:?}"
        );
    }
}

// The visualization window's Escape listener joins only while that window is
// fullscreen, so Escape outside fullscreen rebuilds no screen and keeps its
// normal bindings. A plain or Shift-held press leaves fullscreen; chords, the
// release, and other keys send nothing.
#[test]
fn the_visualization_escape_listener_runs_only_while_fullscreen() {
    use iced::{Event, event::Status, keyboard, window};
    fn press(key: keyboard::Key, modifiers: keyboard::Modifiers) -> Event {
        Event::Keyboard(keyboard::Event::KeyPressed {
            key: key.clone(),
            modified_key: key,
            physical_key: keyboard::key::Physical::Unidentified(
                keyboard::key::NativeCode::Unidentified,
            ),
            location: keyboard::Location::Standard,
            modifiers,
            text: None,
            repeat: false,
        })
    }
    let escape = keyboard::Key::Named(keyboard::key::Named::Escape);

    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            visualization_fullscreen: true,
            ..SubscriptionFlags::default()
        }),
        7
    );

    let map = |event| visualization_escape_message(event, Status::Captured, window::Id::unique());
    assert!(matches!(
        map(press(escape.clone(), keyboard::Modifiers::NONE)),
        Some(Message::ExitVisualizationFullscreen)
    ));
    assert!(matches!(
        map(press(escape.clone(), keyboard::Modifiers::SHIFT)),
        Some(Message::ExitVisualizationFullscreen)
    ));
    for modifiers in [
        keyboard::Modifiers::CTRL,
        keyboard::Modifiers::ALT,
        keyboard::Modifiers::LOGO,
    ] {
        assert!(map(press(escape.clone(), modifiers)).is_none());
    }
    let release = Event::Keyboard(keyboard::Event::KeyReleased {
        key: escape.clone(),
        modified_key: escape,
        physical_key: keyboard::key::Physical::Unidentified(
            keyboard::key::NativeCode::Unidentified,
        ),
        location: keyboard::Location::Standard,
        modifiers: keyboard::Modifiers::NONE,
    });
    assert!(map(release).is_none());
    assert!(
        map(press(
            keyboard::Key::Named(keyboard::key::Named::Enter),
            keyboard::Modifiers::NONE
        ))
        .is_none()
    );
}

// The title-drag listener joins only while a title drag is active, so cursor moves rebuild the
// screen only then. It maps a cursor move, a left release and the cursor leaving the window, and
// ignores everything else.
#[test]
fn title_drag_listener_is_subscribed_only_while_dragging_and_maps_pointer_events() {
    use iced::{Event, event::Status, keyboard, mouse, window};
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            title_drag_active: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
    let map = |event| title_drag_message(event, Status::Captured, window::Id::unique());
    assert!(matches!(
        map(Event::Mouse(mouse::Event::CursorMoved {
            position: iced::Point::new(42.0, 7.0)
        })),
        Some(Message::TitleDragMoved(x)) if x == 42.0
    ));
    assert!(matches!(
        map(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left
        ))),
        Some(Message::TitleDragReleased)
    ));
    assert!(matches!(
        map(Event::Mouse(mouse::Event::CursorLeft)),
        Some(Message::TitleDragReleased)
    ));
    assert!(
        map(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Right
        )))
        .is_none()
    );
    assert!(
        map(Event::Keyboard(keyboard::Event::ModifiersChanged(
            keyboard::Modifiers::NONE
        )))
        .is_none()
    );
}

// The row-drag listener joins only while a song-row drag is active, so cursor
// events rebuild the screen only then. It maps a left release to the drop and
// the cursor leaving the window to the cancel, and ignores everything else —
// the hover that follows the cursor comes from the dragged-over rows' own
// MouseArea, not from this listener.
#[test]
fn row_drag_listener_is_subscribed_only_while_dragging_and_maps_release_and_cancel() {
    use iced::{Event, event::Status, keyboard, mouse, window};
    assert_eq!(subscription_count(SubscriptionFlags::default()), 6);
    assert_eq!(
        subscription_count(SubscriptionFlags {
            row_drag_active: true,
            ..SubscriptionFlags::default()
        }),
        7
    );
    let map = |event| row_drag_message(event, Status::Captured, window::Id::unique());
    assert!(matches!(
        map(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Left
        ))),
        Some(Message::RowDragDrop)
    ));
    assert!(matches!(
        map(Event::Mouse(mouse::Event::CursorLeft)),
        Some(Message::RowDragCancel)
    ));
    assert!(
        map(Event::Mouse(mouse::Event::ButtonReleased(
            mouse::Button::Right
        )))
        .is_none()
    );
    assert!(
        map(Event::Mouse(mouse::Event::CursorMoved {
            position: iced::Point::new(42.0, 7.0)
        }))
        .is_none(),
        "the hover comes from the row's MouseArea, not this listener"
    );
    assert!(
        map(Event::Keyboard(keyboard::Event::ModifiersChanged(
            keyboard::Modifiers::NONE
        )))
        .is_none()
    );
}
