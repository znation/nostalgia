//! The title bar's window buttons must draw fully inside the bar's face: the
//! pixel-font metrics inside a `Button` degenerate, and the renderer paints the
//! glyph ink a few pixels below the laid-out text box, so an oversized glyph
//! lands flush with — or past — the bar's bottom bevel and reads as cut off.
//! These tests paint the root view and pin each window-button glyph's ink rows
//! inside the face rows with a margin, which is what the user's capture of the
//! clipped `□`/`–`/`✕` group asked for.

use super::*;

/// Paints the root view and, per glyph column band, returns the face rows
/// (the bright bar face) and the ink rows (glyph strokes) inside that band.
fn face_and_ink_rows(bands: &[(usize, usize)]) -> (Vec<u32>, Vec<Vec<u32>>) {
    let (player, _state) = test_player();
    let mut renderer = layout_capture::headless_renderer();
    let mut element = view(&player);
    let (_text, pixels) = layout_capture::capture_text_and_pixels(
        &mut element,
        &mut renderer,
        &theme::winamp_theme(),
    );
    let w = pixels.size().width as usize;
    let mut faces = Vec::new();
    let mut inks = Vec::new();
    for (xa, xb) in bands {
        let mut sums_per_row: Vec<u32> = Vec::new();
        for y in 0..16u32 {
            let row = pixels.region(iced::Rectangle::with_size(iced::Size::new(
                pixels.size().width as f32,
                y as f32 + 1.0,
            )));
            let mut lightest = 0;
            for x in *xa..*xb {
                let i = (y as usize * w + x) * 4;
                let sum = row[i] as u32 + row[i + 1] as u32 + row[i + 2] as u32;
                lightest = lightest.max(sum);
            }
            sums_per_row.push(lightest);
        }
        let face: Vec<u32> = (0..sums_per_row.len() as u32)
            .filter(|&y| sums_per_row[y as usize] > 580)
            .collect();
        let face_first = face.first().copied().unwrap_or(0);
        let face_last = face.last().copied().unwrap_or(0);
        let ink: Vec<u32> = (face_first..=face_last)
            .filter(|&y| {
                let row = pixels.region(iced::Rectangle::with_size(iced::Size::new(
                    pixels.size().width as f32,
                    y as f32 + 1.0,
                )));
                {
                    let mut any = false;
                    for x in *xa..*xb {
                        let i = (y as usize * w + x) * 4;
                        let sum = row[i] as u32 + row[i + 1] as u32 + row[i + 2] as u32;
                        if sum < 560 {
                            any = true;
                        }
                    }
                    any
                }
            })
            .collect();
        faces.push(face);
        inks.push(ink);
    }
    (faces[0].clone(), inks)
}

#[test]
fn title_bar_window_button_glyphs_draw_inside_the_bar_face() {
    // The bands sit over the shade, minimize, and close glyphs: the ink
    // columns of the right-pinned button row at the layout square's width.
    let w = 1000;
    let bands = [(w - 60, w - 51), (w - 38, w - 29), (w - 16, w - 7)];
    let (face, inks) = face_and_ink_rows(&bands);
    let face_first = *face.first().unwrap();
    let face_last = *face.last().unwrap();
    // The bar's face is the bright band between the bevel highlight and the
    // bottom shadow; a glyph must keep a row of margin inside it so no stroke
    // lands on the shadow row the way the clipped capture showed.
    assert!(
        face_last > face_first + 4,
        "face rows {face_first}..{face_last}"
    );
    for (i, ink) in inks.iter().enumerate() {
        let first = *ink
            .first()
            .unwrap_or_else(|| panic!("button {i} drew no ink"));
        let last = *ink.last().unwrap();
        assert!(
            first > face_first && last < face_last,
            "button {i} ink rows {first}..{last} outside face {face_first}..{face_last}"
        );
    }
}
