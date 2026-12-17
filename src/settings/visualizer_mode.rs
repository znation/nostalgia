//! The LCD visualizer's mode: the fine spectrum bars, the oscilloscope
//! waveform, or hidden. Persisted as the settings file's
//! `visualizer_mode=` line.

/// What the LCD's visualizer row draws: the spectrum analyzer's bars, the
/// oscilloscope's waveform, or nothing. The row's click cycles
/// spectrum → scope → off → spectrum; the indicator strip's `V` shows or
/// hides it without forgetting which drawing was showing.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum VisualizerMode {
    /// The fine analyzer's bars, the base skin's default analyzer surface.
    #[default]
    Spectrum,
    /// The oscilloscope: one normalized waveform sample per analyzer column.
    Scope,
    /// Hidden. The stored spectrum and its poll keep running.
    Off,
}

impl VisualizerMode {
    /// Every mode in the order the row's click visits them: the words
    /// `--visualizer` accepts and `--print-visualizers` prints.
    pub const ALL: [VisualizerMode; 3] = [
        VisualizerMode::Spectrum,
        VisualizerMode::Scope,
        VisualizerMode::Off,
    ];

    /// The word the settings file stores for this mode.
    #[must_use]
    pub fn key(self) -> &'static str {
        match self {
            Self::Spectrum => "spectrum",
            Self::Scope => "scope",
            Self::Off => "off",
        }
    }

    /// The mode a stored word names, or `None` for an unrecognized word; the
    /// exact inverse of [`Self::key`].
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|mode| mode.key() == key)
    }

    /// The mode the visualizer row's click moves to:
    /// spectrum → scope → off → spectrum.
    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Spectrum => Self::Scope,
            Self::Scope => Self::Off,
            Self::Off => Self::Spectrum,
        }
    }

    /// Whether the visualizer draws anything in this mode.
    #[must_use]
    pub fn visible(self) -> bool {
        self != Self::Off
    }

    /// The mode the old `visualizer_visible=true|false` line named, for files
    /// written before the three-state mode replaced it: `true` was the
    /// spectrum's bars and `false` was hidden. `None` for any other word.
    #[must_use]
    pub fn from_legacy_visible(value: &str) -> Option<Self> {
        match value {
            "true" => Some(Self::Spectrum),
            "false" => Some(Self::Off),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_round_trip_for_every_mode() {
        for mode in [
            VisualizerMode::Spectrum,
            VisualizerMode::Scope,
            VisualizerMode::Off,
        ] {
            assert_eq!(VisualizerMode::from_key(mode.key()), Some(mode));
        }
        assert_eq!(VisualizerMode::from_key("maybe"), None);
    }

    #[test]
    fn all_names_the_three_words_the_cli_accepts() {
        // The literals `--print-visualizers` prints and `--visualizer`
        // accepts, in `ALL` order. The round-trip test above derives its
        // words from `key()` itself and would not catch a changed literal.
        let keys: Vec<&'static str> = VisualizerMode::ALL.iter().map(|mode| mode.key()).collect();
        assert_eq!(keys, ["spectrum", "scope", "off"]);
    }

    #[test]
    fn the_row_click_cycles_spectrum_scope_off() {
        assert_eq!(VisualizerMode::Spectrum.next(), VisualizerMode::Scope);
        assert_eq!(VisualizerMode::Scope.next(), VisualizerMode::Off);
        assert_eq!(VisualizerMode::Off.next(), VisualizerMode::Spectrum);
    }

    #[test]
    fn only_off_hides_the_visualizer() {
        assert!(VisualizerMode::Spectrum.visible());
        assert!(VisualizerMode::Scope.visible());
        assert!(!VisualizerMode::Off.visible());
    }

    #[test]
    fn the_legacy_boolean_names_spectrum_or_off() {
        assert_eq!(
            VisualizerMode::from_legacy_visible("true"),
            Some(VisualizerMode::Spectrum)
        );
        assert_eq!(
            VisualizerMode::from_legacy_visible("false"),
            Some(VisualizerMode::Off)
        );
        assert_eq!(VisualizerMode::from_legacy_visible("maybe"), None);
    }
}
