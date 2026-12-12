//! The process-wide palette and the custom [`iced::Theme`] built from it:
//! installing the launch palette once, reporting a pack that cannot be used,
//! and caching the app-wide theme that iced rebuilds against.

use std::path::Path;
use std::sync::OnceLock;
use std::time::Duration;

use iced::{Color, Theme};

use super::{Colors, lcd_green, text, title_blue, window_background};

/// The process-wide palette, initialized once from [`Colors::base`] until a
/// skin pack replaces it.
static COLORS: OnceLock<Colors> = OnceLock::new();

/// The palette every chrome color accessor reads.
pub fn colors() -> &'static Colors {
    COLORS.get_or_init(Colors::base)
}

/// Install `colors` as the process-wide palette.
///
/// The first installer wins; a later call leaves the installed palette alone
/// and returns `false`. [`boot_colors`] is the launch path that calls this
/// before the first view reads an accessor.
#[must_use]
pub fn install_colors(colors: Colors) -> bool {
    COLORS.set(colors).is_ok()
}

/// Resolve the launch palette from the saved `skin=` path.
///
/// `None` returns the base palette with no report. A readable pack is mapped
/// through [`Colors::from_skin`]. A path that cannot be read or parsed falls
/// back to the base palette with a report naming the path, the reason, and
/// the fallback, for the caller to print once on stderr.
#[must_use]
pub fn boot_colors(path: Option<&str>) -> (Colors, Option<String>) {
    boot_colors_with(path, crate::skin::LOAD_TIMEOUT, |path| {
        crate::skin::load_file(path)
    })
}

/// [`boot_colors`] with its load and bound injected, so a test can prove a
/// load that never returns is reported instead of hanging the launch.
pub(super) fn boot_colors_with(
    path: Option<&str>,
    timeout: Duration,
    load: impl FnOnce(&Path) -> Result<crate::skin::Skin, crate::skin::SkinError> + Send + 'static,
) -> (Colors, Option<String>) {
    let Some(path) = path else {
        return (Colors::base(), None);
    };
    match crate::skin::run_load_within(Path::new(path), timeout, load) {
        Ok(skin) => (Colors::from_skin(&skin), None),
        Err(error) => (Colors::base(), Some(skin_failure_report(path, &error))),
    }
}

/// The one-line report a launch prints when its saved pack cannot be used.
/// The path is escaped: the `skin=` line comes from the settings file, which
/// a legacy group-writable install can let another account replace, and the
/// report goes to the user's terminal.
fn skin_failure_report(path: &str, error: &crate::skin::SkinError) -> String {
    format!(
        "could not load skin {}: {error}; using the base skin",
        crate::report_text::escaped_report_text(path)
    )
}

/// The base-skin colors as an iced [`Palette`](iced::theme::Palette): the
/// dark window face and light text are the background/foreground pair,
/// [`title_blue()`] drives interactive accents, and [`lcd_green()`] is the
/// success color. Warning and danger keep conventional amber/red so a
/// future error state reads correctly against the dark face.
fn palette() -> iced::theme::Palette {
    iced::theme::Palette {
        background: window_background(),
        text: text(),
        primary: title_blue(),
        success: lcd_green(),
        warning: Color::from_rgb(1.0, 0.65, 0.0),
        danger: Color::from_rgb(1.0, 0.2, 0.2),
    }
}

/// The process-wide cache behind [`winamp_theme`], so the theme is built at
/// most once.
static WINAMP_THEME: OnceLock<Theme> = OnceLock::new();

/// Returns the shared Winamp theme, building it at most once.
///
/// iced calls the app's theme function on every UI rebuild — every message,
/// including each slider tick — and `Theme::custom` allocates its `Arc` and
/// generates the full extended palette each time it runs. Caching the theme
/// here turns that per-rebuild construction into an `Arc` clone; the palette
/// is installed once at launch before the first view and does not change
/// afterward, so every rebuild can share one instance.
pub(super) fn cached_theme() -> &'static Theme {
    WINAMP_THEME.get_or_init(|| Theme::custom("Winamp", palette()))
}

/// The app-wide Winamp theme: a custom [`Theme`] named `"Winamp"` over the
/// base-skin `palette`. Applied by `init_ui` so every widget that follows
/// the theme renders on the dark Winamp face. A cheap clone of the cached
/// [`cached_theme`], so the per-rebuild call allocates nothing new.
pub fn winamp_theme() -> Theme {
    cached_theme().clone()
}
