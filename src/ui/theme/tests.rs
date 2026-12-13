//! Tests for the chrome palette: the base-skin color values, the pack-to-palette
//! mapping, the launch install path, and the cached iced theme.

use std::collections::BTreeMap;
use std::time::Duration;

use iced::Theme;

use crate::skin::{Image, PlaylistColors, Skin};

use super::boot::{boot_colors_with, cached_theme};
use super::skin::{color, contrast, darken, lighten, scale};
use super::*;

use crate::test_support::unique_temp_path as temp_path;

#[test]
fn palette_uses_the_named_base_skin_colors() {
    let palette = winamp_theme().palette();
    assert_eq!(palette.background, window_background());
    assert_eq!(palette.text, text());
    assert_eq!(palette.primary, title_blue());
    assert_eq!(palette.success, lcd_green());
}

// The named-color test above pins four of the palette's six slots; the
// remaining two, `warning` and `danger`, are inline literals in `palette`
// with no named accessor, so an accidental swap or edit would clear the
// whole suite while iced's extended palette rendered the wrong amber/red
// ramp for a future error state. Pin the documented
// conventional values, and that the two stay distinct from each other and
// from the success green.
#[test]
fn palette_keeps_conventional_warning_and_danger_colors() {
    let palette = winamp_theme().palette();
    assert_eq!(palette.warning, Color::from_rgb(1.0, 0.65, 0.0));
    assert_eq!(palette.danger, Color::from_rgb(1.0, 0.2, 0.2));
    assert_ne!(palette.warning, palette.danger);
    assert_ne!(palette.warning, palette.success);
    assert_ne!(palette.danger, palette.success);
}

// The palette tests above read the six palette slots. The row highlight,
// the playing row's white text, and the LCD's pure-black display inset
// are base-skin colors that inline style closures apply:
// `views::browse::rows::scrollable_list` and `bevel::lcd_inset` read them
// where iced's `Element` API exposes no way to introspect. Their RGB
// values are the skin contract — a regression could turn the playlist
// selection bar or an inset into any other color and clear the whole
// suite. Pin all of them, and that they keep their documented roles: the
// display inset is pure black against the face-colored well it breaks,
// the selection bar stands apart from both, and the playing text stands
// apart from an ordinary row's green.
#[test]
fn panel_recess_and_row_highlight_keep_their_base_skin_colors() {
    assert_eq!(lcd_inset_black(), Color::from_rgb8(0, 0, 0));
    assert_eq!(playlist_background(), Color::from_rgb8(0, 0, 0));
    assert_eq!(lcd_background(), Color::from_rgb(0.05, 0.05, 0.05));
    assert_eq!(row_highlight(), Color::from_rgb8(0, 0, 188));
    assert_eq!(playing_row_text(), Color::from_rgb(1.0, 1.0, 1.0));
    // The playing row relies on white text alone, so it must not look like
    // an ordinary green row.
    assert_ne!(playing_row_text(), lcd_green());

    // An inset reads as a block cut into the face only if it is darker
    // than the face-colored well it sits on, and pure black against the
    // face is darker than the old near-black groove would be in either
    // channel. Bound to locals so the comparison is a runtime check
    // rather than the constant assertion clippy rejects.
    let inset = lcd_inset_black();
    let face = window_background();
    assert!(inset.r < face.r);
    assert!(inset.g < face.g);
    assert!(inset.b < face.b);
    assert_ne!(inset, lcd_background());

    // The selection bar must stand out from the window face and the
    // playlist well's black.
    assert_ne!(row_highlight(), window_background());
    assert_ne!(row_highlight(), lcd_inset_black());
}

// The named-color tests above compare accessors with one another, so a
// recolored `Colors` field still passes them. The base-skin RGB values
// are this project's visual contract — a Winamp 2.x clone lives or dies
// on its palette — and the remaining named colors are read only
// accessor-to-accessor (or by inline widget closures iced exposes no way
// to introspect). Pin every literal here, plus the bevel and button-face
// orderings their doc comments promise, so an accidental recolor is
// caught rather than shipped.
#[test]
fn base_skin_colors_keep_their_documented_literal_values() {
    assert_eq!(window_background(), Color::from_rgb8(53, 53, 84));
    assert_eq!(text(), Color::from_rgb(0.87, 0.87, 0.87));
    assert_eq!(title_blue(), Color::from_rgb(0.0, 0.0, 0.55));
    // The title bar is the base skin's navy fill with a white label, not
    // the mockups' bright blue band: `winamp-2.x-stack.png` (60,3) reads
    // (33,33,49) on the bar and (120,6) reads white on the label.
    assert_eq!(title_bar_fill(), Color::from_rgb8(33, 33, 49));
    assert_eq!(title_text(), Color::from_rgb8(255, 255, 255));
    // The tape colors are the base skin's ribbon, not the mockups': the
    // 2.95 stack capture draws the title-bar ribbon's gold face as
    // (225,222,117) (e.g. at (25,5)), an olive groove directly under
    // the white shine slat ((60,7) reads (47,44,33)), and a brushed-gold
    // lower face ((60,8) reads (142,143,72)).
    assert_eq!(title_tape(), Color::from_rgb8(225, 222, 117));
    assert_eq!(title_tape_shadow(), Color::from_rgb8(47, 44, 33));
    assert_eq!(title_tape_brushed(), Color::from_rgb8(142, 143, 72));
    // The green is the base skin's dimmer stop, not pure #00FF00: the
    // 2.95 stack capture's playlist glyphs sample (0,198,0), as do the
    // windowshade marquee's glyphs in `winamp-2.05-windowshade.gif`.
    assert_eq!(lcd_green(), Color::from_rgb8(0, 198, 0));
    assert_eq!(lcd_green_dim(), Color::from_rgb(0.0, 0.35, 0.0));
    assert_eq!(lcd_red(), Color::from_rgb(1.0, 0.1, 0.1));
    assert_eq!(row_highlight(), Color::from_rgb8(0, 0, 188));
    assert_eq!(playing_row_text(), Color::from_rgb(1.0, 1.0, 1.0));
    assert_eq!(panel_edge_light(), Color::from_rgb8(98, 98, 118));
    assert_eq!(panel_edge_dark(), Color::from_rgb8(49, 57, 74));
    assert_eq!(window_edge_outline(), Color::from_rgb8(20, 20, 31));
    assert_eq!(button_face(), Color::from_rgb8(185, 196, 209));
    assert_eq!(button_face_hovered(), Color::from_rgb8(195, 206, 219));
    assert_eq!(button_face_pressed(), Color::from_rgb8(167, 178, 191));
    assert_eq!(button_text(), Color::from_rgb8(57, 57, 90));
    assert_eq!(button_edge_light(), Color::from_rgb8(239, 255, 255));
    assert_eq!(led_on(), Color::from_rgb8(0, 232, 0));
    assert_eq!(led_off(), Color::from_rgb8(16, 20, 15));
    // The display inset is pure black — the base skin's socket fill
    // ((0,0,0) inside the visualizer and time blocks and the playlist
    // editor's well) — not the groove's near-black, which is one notch
    // up.
    assert_eq!(lcd_inset_black(), Color::from_rgb8(0, 0, 0));
    assert_ne!(lcd_inset_black(), lcd_background());
    // The LED must read as its own status marker, not as one of the LCD's
    // green readouts used beside it on the same row.
    assert_ne!(led_on(), lcd_green());
    // The light-metal convention the transport row is measured against: the
    // face and its bezel highlight are lighter than the engraved glyph color.
    let (face, text, edge_light) = (button_face(), button_text(), button_edge_light());
    assert!(face.r + face.g + face.b > text.r + text.g + text.b);
    assert!(edge_light.r + edge_light.g + edge_light.b > text.r + text.g + text.b);
    // The LED square's two states must stay distinguishable against the
    // light metal face they sit on and the dark engraved glyph beside
    // them: the dark square dimmer than the engraved color, so it cannot
    // read as a third glyph, and the lit square brighter green than the
    // face, so it cannot disappear into the metal.
    let (led_on, led_off) = (led_on(), led_off());
    assert!(led_off.r + led_off.g + led_off.b < led_on.r + led_on.g + led_on.b);
    assert!(led_off.g < text.g);
    assert!(led_on.g > face.g);
    assert_eq!(volume_slider_fill(), Color::from_rgb(0.88, 0.49, 0.15));
    assert_eq!(balance_slider_fill(), Color::from_rgb(0.09, 0.57, 0.04));
    assert_eq!(eq_gain_low(), lcd_green());
    assert_eq!(eq_gain_mid(), Color::from_rgb(0.85, 0.85, 0.0));
    assert_eq!(eq_gain_high(), Color::from_rgb(1.0, 0.2, 0.1));
    // The analyzer ramp and peak are chrome colors too: pin every step so
    // a moved or recolored ramp cannot pass on the view tests alone.
    assert_eq!(
        analyzer_ramp(),
        [
            Color::from_rgb8(24, 132, 8),
            Color::from_rgb8(41, 148, 0),
            Color::from_rgb8(49, 156, 8),
            Color::from_rgb8(57, 181, 16),
            Color::from_rgb8(50, 190, 16),
            Color::from_rgb8(41, 206, 16),
            Color::from_rgb8(148, 222, 33),
            Color::from_rgb8(189, 222, 41),
            Color::from_rgb8(214, 181, 33),
            Color::from_rgb8(222, 165, 24),
            Color::from_rgb8(198, 123, 8),
            Color::from_rgb8(214, 115, 0),
        ]
    );
    assert_eq!(analyzer_peak(), Color::from_rgb8(150, 150, 150));

    // The two level fills must read apart from each other and from the
    // neutral groove, or the volume and balance sliders would look
    // identical again.
    let (volume_fill, balance_fill, groove) = (
        volume_slider_fill(),
        balance_slider_fill(),
        lcd_background(),
    );
    assert_ne!(volume_fill, balance_fill);
    assert_ne!(volume_fill, groove);
    assert_ne!(balance_fill, groove);

    // The title tapes must read apart from the blue band they cross, or
    // the strip disappears into the title bar.
    let (tape, tape_shadow, title_blue) = (title_tape(), title_tape_shadow(), title_blue());
    assert_ne!(tape, title_blue);
    assert_ne!(tape_shadow, title_blue);
    assert_ne!(tape, tape_shadow);

    // The bevel's two edges must stay distinct, with the light edge
    // actually lighter, or a raised panel reads flat and a sunken one
    // disappears. Bound to locals so each comparison is a runtime check
    // rather than the constant assertion clippy rejects.
    let (light, dark) = (panel_edge_light(), panel_edge_dark());
    assert!(light.r > dark.r);

    // The button face must sit above the window face and darken on hover,
    // then sink below the resting face while pressed — the doc comments'
    // promised ordering, which drives whether a button reads as raised.
    let (face, hovered, pressed) = (button_face(), button_face_hovered(), button_face_pressed());
    let window = window_background();
    assert!(face.r > window.r);
    assert!(hovered.r > face.r);
    assert!(pressed.r < face.r);
}

// A pack's face, glyph and playlist colors are mapped into the palette,
// and every chrome shade around them is derived from the face by the
// documented fractions. The fixture mirrors the acceptance pack: a
// mostly #101020 main.bmp, a #00cc44 numbers glyph, SelectedBG #204080,
// and a 24-row viscolor ramp.
#[test]
fn from_skin_maps_the_pack_colors_and_derives_the_chrome() {
    let face = [0x10, 0x10, 0x20];
    let glyph = [0x00, 0xcc, 0x44];
    let selected = [0x20, 0x40, 0x80];
    let normal = [0xaa, 0xbb, 0xcc];
    let normal_bg = [0x10, 0x20, 0x30];
    let current = [0xff, 0xee, 0xdd];
    let volume = [0x88, 0x44, 0x00];
    let balance = [0x00, 0x44, 0x88];
    let mut images = BTreeMap::new();
    images.insert(
        "main.bmp".to_string(),
        Image::from_pixels(2, 2, vec![face, face, face, [0x20, 0x20, 0x30]]),
    );
    images.insert(
        "numbers.bmp".to_string(),
        Image::from_pixels(2, 2, vec![[0, 0, 0], [0, 0, 0], [0, 0, 0], glyph]),
    );
    images.insert(
        "volume.bmp".to_string(),
        Image::from_pixels(1, 3, vec![[0, 0, 0], [0, 0, 0], volume]),
    );
    images.insert(
        "balance.bmp".to_string(),
        Image::from_pixels(1, 3, vec![[0, 0, 0], [0, 0, 0], balance]),
    );
    let vis: Vec<[u8; 3]> = (0..24).map(|row| [row, row, row]).collect();
    let skin = Skin {
        images,
        playlist: PlaylistColors {
            normal: Some(normal),
            normal_bg: Some(normal_bg),
            current: Some(current),
            selected_bg: Some(selected),
            ..PlaylistColors::default()
        },
        vis,
    };
    let base = Colors::base();
    let colors = Colors::from_skin(&skin);

    assert_eq!(colors.window_background, color(face));
    assert_eq!(colors.text, color(normal));
    assert_eq!(colors.playlist_background, color(normal_bg));
    assert_eq!(colors.row_highlight, color(selected));
    assert_eq!(colors.title_blue, color(selected));
    assert_eq!(colors.playing_row_text, color(current));
    assert_eq!(colors.lcd_green, color(glyph));
    assert_eq!(colors.lcd_green_dim, scale(color(glyph), 0.35));
    assert_eq!(colors.led_on, color(glyph));
    assert_eq!(colors.led_off, darken(color(glyph), 0.80));
    assert_eq!(colors.volume_slider_fill, color(volume));
    assert_eq!(colors.balance_slider_fill, color(balance));
    assert_eq!(colors.panel_edge_light, lighten(color(face), 0.20));
    assert_eq!(colors.panel_edge_dark, darken(color(face), 0.12));
    assert_eq!(colors.window_edge_outline, darken(color(face), 0.25));
    assert_eq!(colors.title_bar_fill, darken(color(face), 0.10));
    assert_eq!(colors.title_text, contrast(darken(color(face), 0.10)));
    assert_eq!(colors.button_face, lighten(color(face), 0.35));
    assert_eq!(colors.button_face_hovered, lighten(color(face), 0.40));
    assert_eq!(colors.button_face_pressed, lighten(color(face), 0.26));
    assert_eq!(colors.button_text, contrast(lighten(color(face), 0.35)));
    assert_eq!(
        colors.button_edge_light,
        lighten(lighten(color(face), 0.35), 0.25)
    );
    assert_eq!(colors.lcd_background, darken(color(face), 0.35));
    assert_eq!(colors.lcd_inset_black, Color::from_rgb8(0, 0, 0));
    assert_eq!(colors.lcd_red, base.lcd_red);

    // The tape is drawn chrome, so every pack keeps the base ribbon.
    assert_eq!(colors.title_tape, base.title_tape);
    assert_eq!(colors.title_tape_shadow, base.title_tape_shadow);
    assert_eq!(colors.title_tape_brushed, base.title_tape_brushed);

    // The ramp takes every even viscolor row and the peak takes the last
    // row; the equalizer gains are steps 3, 8 and 11 of that ramp.
    for (step, swatch) in colors.analyzer_ramp.iter().enumerate() {
        let row = (step * 2) as u8;
        assert_eq!(*swatch, Color::from_rgb8(row, row, row));
    }
    assert_eq!(colors.analyzer_peak, Color::from_rgb8(23, 23, 23));
    assert_eq!(colors.eq_gain_low, colors.analyzer_ramp[3]);
    assert_eq!(colors.eq_gain_mid, colors.analyzer_ramp[8]);
    assert_eq!(colors.eq_gain_high, colors.analyzer_ramp[11]);
}

// A pack with only main.bmp still maps to a complete palette: the face
// and its derived shades come from the image, every missing input keeps
// its base value, and the tape stays base.
#[test]
fn from_skin_with_only_main_bmp_keeps_the_base_fallbacks() {
    let face = [0x10, 0x10, 0x20];
    let mut images = BTreeMap::new();
    images.insert("main.bmp".to_string(), Image::from_pixels(1, 1, vec![face]));
    let skin = Skin {
        images,
        playlist: PlaylistColors::default(),
        vis: Vec::new(),
    };
    let base = Colors::base();
    let colors = Colors::from_skin(&skin);

    assert_eq!(colors.window_background, color(face));
    assert_eq!(colors.text, contrast(color(face)));
    assert_eq!(colors.row_highlight, lighten(color(face), 0.30));
    assert_eq!(
        colors.playing_row_text,
        contrast(lighten(color(face), 0.30))
    );
    assert_eq!(colors.lcd_green, base.lcd_green);
    assert_eq!(colors.led_on, base.led_on);
    assert_eq!(colors.playlist_background, base.playlist_background);
    assert_eq!(colors.playlist_background, Color::from_rgb8(0, 0, 0));
    assert_eq!(colors.volume_slider_fill, base.volume_slider_fill);
    assert_eq!(colors.balance_slider_fill, base.balance_slider_fill);
    assert_eq!(colors.analyzer_ramp, base.analyzer_ramp);
    assert_eq!(colors.analyzer_peak, base.analyzer_peak);
    assert_eq!(colors.eq_gain_low, base.eq_gain_low);
    assert_eq!(colors.eq_gain_mid, base.eq_gain_mid);
    assert_eq!(colors.eq_gain_high, base.eq_gain_high);
    assert_eq!(colors.title_tape, base.title_tape);
    assert_eq!(colors.title_tape_shadow, base.title_tape_shadow);
    assert_eq!(colors.title_tape_brushed, base.title_tape_brushed);

    // Every field is a real color, not a transparent placeholder.
    let fields = [
        colors.window_background,
        colors.text,
        colors.title_blue,
        colors.title_bar_fill,
        colors.title_text,
        colors.lcd_green,
        colors.lcd_green_dim,
        colors.lcd_red,
        colors.row_highlight,
        colors.playing_row_text,
        colors.panel_edge_light,
        colors.panel_edge_dark,
        colors.window_edge_outline,
        colors.button_face,
        colors.button_face_hovered,
        colors.button_face_pressed,
        colors.button_text,
        colors.button_edge_light,
        colors.led_on,
        colors.led_off,
        colors.lcd_background,
        colors.lcd_inset_black,
        colors.playlist_background,
        colors.volume_slider_fill,
        colors.balance_slider_fill,
        colors.eq_gain_low,
        colors.eq_gain_mid,
        colors.eq_gain_high,
        colors.analyzer_peak,
    ];
    assert!(fields.iter().all(|color| color.a == 1.0));
    assert!(colors.analyzer_ramp.iter().all(|color| color.a == 1.0));
}

// `scale` multiplies each channel by its fraction and keeps the alpha, so
// a shade of a translucent color stays as translucent as its source.
#[test]
fn scale_multiplies_channels_and_keeps_the_alpha() {
    let translucent = Color::from_rgba(0.8, 0.4, 0.2, 0.25);
    let scaled = scale(translucent, 0.5);
    assert!((scaled.r - 0.4).abs() < 1e-6);
    assert!((scaled.g - 0.2).abs() < 1e-6);
    assert!((scaled.b - 0.1).abs() < 1e-6);
    assert_eq!(scaled.a, 0.25);
}

// `lighten` adds its fraction to each channel, and a bright face's channel
// stops at full intensity instead of overflowing.
#[test]
fn lighten_clamps_each_channel_at_full_intensity() {
    let face = Color::from_rgb(0.9, 0.25, 0.0);
    let lit = lighten(face, 0.5);
    assert!((lit.r - 1.0).abs() < 1e-6);
    assert!((lit.g - 0.375).abs() < 1e-6);
    assert!((lit.b - 0.0).abs() < 1e-6);
}

// `darken` removes its fraction from each channel, never going past black.
#[test]
fn darken_removes_its_fraction_and_clamps_at_zero() {
    let dark = darken(Color::from_rgb(0.8, 0.4, 0.2), 0.25);
    assert!((dark.r - 0.6).abs() < 1e-6);
    assert!((dark.g - 0.3).abs() < 1e-6);
    assert!((dark.b - 0.15).abs() < 1e-6);
    assert_eq!(
        darken(Color::from_rgb(0.2, 0.5, 0.9), 2.0),
        Color::from_rgb(0.0, 0.0, 0.0)
    );
}

// `contrast` returns black for a face brighter than the midpoint luminance
// and white for a darker one, straddling the midpoint at 128/255.
#[test]
fn contrast_picks_black_for_a_bright_face_and_white_for_a_dark_one() {
    assert_eq!(contrast(color([255, 255, 255])), Color::from_rgb8(0, 0, 0));
    assert_eq!(contrast(color([0, 0, 0])), Color::from_rgb8(255, 255, 255));
    assert_eq!(contrast(color([128, 128, 128])), Color::from_rgb8(0, 0, 0));
    assert_eq!(
        contrast(color([127, 127, 127])),
        Color::from_rgb8(255, 255, 255)
    );
}

#[test]
fn boot_colors_without_a_path_is_the_base_palette() {
    assert_eq!(boot_colors(None), (Colors::base(), None));
}

#[test]
fn boot_colors_reports_a_missing_pack_and_keeps_the_base_palette() {
    let path = temp_path("missing-skin");
    let _ = std::fs::remove_file(&path);
    let path = path.display().to_string();

    let (colors, report) = boot_colors(Some(&path));

    assert_eq!(colors, Colors::base());
    let report = report.expect("a missing pack must be reported");
    assert!(report.contains(&path), "{report}");
    assert!(report.contains("could not read"), "{report}");
    assert!(report.contains("base skin"), "{report}");
}

// The saved `skin=` path comes from a settings file a legacy install may leave
// group-writable, and the launch report goes to the user's terminal: a path
// carrying terminal controls must read as text, both where the report names
// the path and in the read error the report quotes.
#[test]
fn boot_colors_escapes_terminal_controls_in_a_skin_path() {
    let path = format!("{}\u{1b}[31m", temp_path("escaped-skin").display());
    let _ = std::fs::remove_file(&path);

    let (colors, report) = boot_colors(Some(&path));

    assert_eq!(colors, Colors::base());
    let report = report.expect("a missing pack must be reported");
    assert!(!report.contains('\u{1b}'), "{report}");
    assert!(report.contains("\\u{1b}[31m"), "{report}");
    assert!(report.contains("could not read"), "{report}");
    assert!(report.contains("using the base skin"), "{report}");
}

// The missing-pack test above pins the read failure. A saved path that
// reads but is not a zip is the other documented reject arm: it must
// fall back to the base palette with a report naming the reason, not
// panic or install a partial palette.
// A regular pack on a wedged mount can block its read forever. The launch
// must report it at the bound and install the base palette instead of never
// opening a window.
#[test]
fn boot_colors_reports_a_pack_load_that_does_not_finish() {
    let (release, held) = std::sync::mpsc::channel::<()>();

    let (colors, report) = boot_colors_with(
        Some("/packs/slow.wsz"),
        Duration::from_millis(50),
        move |_path| {
            let _ = held.recv();
            crate::skin::load_file(std::path::Path::new("/nonexistent/released.wsz"))
        },
    );

    drop(release);
    assert_eq!(colors, Colors::base());
    let report = report.expect("a load that does not finish must be reported");
    assert!(report.contains("/packs/slow.wsz"), "{report}");
    assert!(report.contains("did not finish within"), "{report}");
    assert!(report.contains("using the base skin"), "{report}");
}

#[test]
fn boot_colors_reports_an_unparseable_pack_and_keeps_the_base_palette() {
    let path = temp_path("unparseable-skin");
    std::fs::write(&path, b"definitely not a zip archive").unwrap();
    let path = path.display().to_string();

    let (colors, report) = boot_colors(Some(&path));
    let _ = std::fs::remove_file(&path);

    assert_eq!(colors, Colors::base());
    let report = report.expect("an unparseable pack must be reported");
    assert!(report.contains(&path), "{report}");
    assert!(report.contains("could not load skin"), "{report}");
    assert!(report.contains("not a zip archive"), "{report}");
    assert!(report.contains("using the base skin"), "{report}");
}

// A readable pack is the launch path's success arm, and the only one
// that turns a file into the live palette. Build a minimal one-file
// pack and pin that `boot_colors` maps its dominant color into the
// window face and derived button face while keeping the base glyph
// color for the missing `numbers.bmp`, with no report. The expected
// shades are `Colors::from_skin`'s documented fractions over the face.
#[test]
fn boot_colors_maps_a_readable_pack_without_a_report() {
    let face = [0x10, 0x10, 0x20];
    let path = temp_path("readable-skin");
    std::fs::write(&path, pack_with_main(face)).unwrap();
    let path = path.display().to_string();

    let (colors, report) = boot_colors(Some(&path));
    let _ = std::fs::remove_file(&path);

    assert_eq!(report, None);
    assert_eq!(colors.window_background, color(face));
    assert_eq!(colors.button_face, lighten(color(face), 0.35));
    assert_eq!(colors.lcd_green, Colors::base().lcd_green);
}

/// A stored zip whose only entry is a 1×1 24-bpp `main.bmp` of `face`.
fn pack_with_main(face: [u8; 3]) -> Vec<u8> {
    use std::io::Write;

    let mut bmp = vec![0u8; 58];
    bmp[0..2].copy_from_slice(b"BM");
    bmp[2..6].copy_from_slice(&58u32.to_le_bytes());
    bmp[10..14].copy_from_slice(&54u32.to_le_bytes());
    bmp[14..18].copy_from_slice(&40u32.to_le_bytes());
    bmp[18..22].copy_from_slice(&1i32.to_le_bytes());
    bmp[22..26].copy_from_slice(&1i32.to_le_bytes());
    bmp[26..28].copy_from_slice(&1u16.to_le_bytes());
    bmp[28..30].copy_from_slice(&24u16.to_le_bytes());
    bmp[34..38].copy_from_slice(&4u32.to_le_bytes());
    bmp[54] = face[2];
    bmp[55] = face[1];
    bmp[56] = face[0];

    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    writer.start_file("main.bmp", options).unwrap();
    writer.write_all(&bmp).unwrap();
    writer.finish().unwrap().into_inner()
}

#[test]
fn theme_reads_as_dark() {
    // The dark face is what makes the light chrome text legible; the
    // generated extended palette classifies the theme accordingly.
    assert!(winamp_theme().extended_palette().is_dark);
}

#[test]
fn theme_is_named_winamp() {
    assert_eq!(winamp_theme().to_string(), "Winamp");
}

// `winamp_theme` is cached in a `OnceLock` so the app's per-rebuild theme
// call clones one shared `Arc` instead of constructing a fresh
// `Theme::custom` (an allocation plus extended-palette generation) each
// time. Pointer identity across calls is the observable guarantee of that
// caching.
#[test]
fn winamp_theme_is_cached_as_a_singleton() {
    assert!(std::ptr::eq(cached_theme(), cached_theme()));
}

// The singleton test above pins `cached_theme`'s address, which the
// `OnceLock` guarantees on its own. The public contract is that
// `winamp_theme` *uses* that cache: iced calls it on every UI rebuild, so
// it must return a clone of the one cached `Theme::Custom` rather than
// constructing a fresh one. A regression inlining
// `Theme::custom("Winamp", palette())` into `winamp_theme` would leave
// `cached_theme`'s identity intact and pass every existing test while
// rebuilding the theme (an allocation plus extended-palette generation)
// on each frame. The inner `Arc` is the shared allocation, so pointer
// identity across two public calls is the observable guarantee.
#[test]
fn winamp_theme_returns_clones_of_the_cached_theme() {
    let first = winamp_theme();
    let second = winamp_theme();
    match (&first, &second) {
        (Theme::Custom(first), Theme::Custom(second)) => {
            assert!(std::sync::Arc::ptr_eq(first, second));
        }
        _ => panic!("the Winamp theme must be a custom theme"),
    }
}
