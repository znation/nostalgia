//! The configurable actions and the classic Winamp bindings they keep
//! when no settings row moves them.

use super::{ChordKey, KeyChord, NamedKey};

/// One configurable action and the binding(s) the classic table gives it.
pub(crate) struct ActionDef {
    /// The action name a `key-<action>=` row uses.
    pub(crate) name: &'static str,
    /// The chords the action answers to when no override is saved.
    pub(crate) defaults: &'static [KeyChord],
}

const fn character(character: char) -> ChordKey {
    ChordKey::Character(character)
}

const fn named(name: NamedKey) -> ChordKey {
    ChordKey::Named(name)
}

const fn chord(key: ChordKey) -> KeyChord {
    KeyChord {
        key,
        shift: false,
        control: false,
        alt: false,
        logo: false,
    }
}

const fn shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        shift: true,
        ..chord(key)
    }
}

const fn controlled(key: ChordKey) -> KeyChord {
    KeyChord {
        control: true,
        ..chord(key)
    }
}

const fn controlled_shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        control: true,
        shift: true,
        ..chord(key)
    }
}

const fn alted(key: ChordKey) -> KeyChord {
    KeyChord {
        alt: true,
        ..chord(key)
    }
}

const fn alted_shifted(key: ChordKey) -> KeyChord {
    KeyChord {
        alt: true,
        shift: true,
        ..chord(key)
    }
}

/// The actions a `key-<action>=` row can move, with the classic Winamp
/// bindings they keep when the row is absent. Chords the mapper matches by
/// physical key (Alt+E, Alt+G, Alt+O, Alt+3, Ctrl+Shift+1) and the keypad and
/// media-key bindings stay fixed: they are either layout-independent by
/// position or hardware keys rather than letter collisions.
pub(crate) const ACTIONS: &[ActionDef] = &[
    ActionDef {
        name: "previous",
        defaults: &[chord(character('z'))],
    },
    // Nostalgia's own album steps, beside the one-track Previous and Next
    // they extend. Unlike the classic table's Shift tolerance, each is an
    // exact shifted chord: moving or unbinding it stops that chord rather
    // than leaving a one-track step behind.
    ActionDef {
        name: "previous-album",
        defaults: &[shifted(character('z'))],
    },
    ActionDef {
        name: "play",
        defaults: &[chord(character('x'))],
    },
    ActionDef {
        name: "pause",
        defaults: &[chord(character('c'))],
    },
    ActionDef {
        name: "stop",
        defaults: &[chord(character('v'))],
    },
    ActionDef {
        name: "fade-out",
        defaults: &[shifted(character('v'))],
    },
    ActionDef {
        name: "next",
        defaults: &[chord(character('b'))],
    },
    ActionDef {
        name: "next-album",
        defaults: &[shifted(character('b'))],
    },
    ActionDef {
        name: "repeat",
        defaults: &[chord(character('r'))],
    },
    ActionDef {
        name: "shuffle",
        defaults: &[chord(character('s'))],
    },
    ActionDef {
        name: "always-on-top",
        defaults: &[chord(character('a')), controlled(character('a'))],
    },
    ActionDef {
        name: "time-display",
        defaults: &[chord(character('t')), controlled(character('t'))],
    },
    ActionDef {
        name: "equalizer-panel",
        defaults: &[chord(character('e'))],
    },
    ActionDef {
        name: "library-panel",
        defaults: &[chord(character('l')), shifted(character('l'))],
    },
    ActionDef {
        name: "preferences",
        defaults: &[controlled(character('p'))],
    },
    ActionDef {
        name: "jump-file",
        defaults: &[chord(character('j'))],
    },
    ActionDef {
        name: "play-url",
        defaults: &[controlled(character('l'))],
    },
    ActionDef {
        name: "save-list",
        defaults: &[controlled(character('s'))],
    },
    ActionDef {
        name: "bookmarks",
        defaults: &[controlled(character('d'))],
    },
    ActionDef {
        name: "open-selected",
        defaults: &[chord(named(NamedKey::Enter))],
    },
    ActionDef {
        name: "open-browse-context",
        defaults: &[shifted(named(NamedKey::F10))],
    },
    ActionDef {
        name: "back",
        defaults: &[chord(named(NamedKey::Backspace))],
    },
    ActionDef {
        name: "remove-selected",
        defaults: &[chord(named(NamedKey::Delete))],
    },
    ActionDef {
        name: "scroll-top",
        defaults: &[chord(named(NamedKey::Home))],
    },
    ActionDef {
        name: "scroll-bottom",
        defaults: &[chord(named(NamedKey::End))],
    },
    ActionDef {
        name: "scroll-page-down",
        defaults: &[chord(named(NamedKey::PageDown))],
    },
    ActionDef {
        name: "scroll-page-up",
        defaults: &[chord(named(NamedKey::PageUp))],
    },
    ActionDef {
        name: "reload-library",
        defaults: &[chord(named(NamedKey::F5))],
    },
    ActionDef {
        name: "volume-up",
        defaults: &[chord(named(NamedKey::Up))],
    },
    ActionDef {
        name: "volume-down",
        defaults: &[chord(named(NamedKey::Down))],
    },
    ActionDef {
        name: "balance-left",
        defaults: &[shifted(named(NamedKey::Left))],
    },
    ActionDef {
        name: "balance-right",
        defaults: &[shifted(named(NamedKey::Right))],
    },
    ActionDef {
        name: "seek-backward",
        defaults: &[chord(named(NamedKey::Left))],
    },
    ActionDef {
        name: "seek-forward",
        defaults: &[chord(named(NamedKey::Right))],
    },
    ActionDef {
        name: "search",
        defaults: &[controlled(character('f'))],
    },
    ActionDef {
        name: "first-track",
        defaults: &[controlled(character('z'))],
    },
    ActionDef {
        name: "last-track",
        defaults: &[controlled(character('b'))],
    },
    ActionDef {
        name: "reverse-browse",
        defaults: &[controlled(character('r'))],
    },
    ActionDef {
        name: "randomize-browse",
        defaults: &[controlled_shifted(character('r'))],
    },
    ActionDef {
        name: "window-shade",
        defaults: &[controlled(character('w'))],
    },
    ActionDef {
        name: "visualization-window",
        defaults: &[controlled_shifted(character('e'))],
    },
    ActionDef {
        name: "jump-time",
        defaults: &[controlled(character('j'))],
    },
    ActionDef {
        name: "stop-after-current",
        defaults: &[controlled(character('v'))],
    },
    ActionDef {
        name: "remove-all",
        defaults: &[controlled_shifted(named(NamedKey::Delete))],
    },
    ActionDef {
        name: "move-browse-selection-up",
        defaults: &[controlled(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-browse-selection-down",
        defaults: &[controlled(named(NamedKey::Down))],
    },
    ActionDef {
        name: "about",
        defaults: &[controlled(named(NamedKey::F1))],
    },
    ActionDef {
        name: "move-row-up",
        defaults: &[alted(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-row-down",
        defaults: &[alted(named(NamedKey::Down))],
    },
    ActionDef {
        name: "move-row-to-top",
        defaults: &[alted_shifted(named(NamedKey::Up))],
    },
    ActionDef {
        name: "move-row-to-bottom",
        defaults: &[alted_shifted(named(NamedKey::Down))],
    },
];
