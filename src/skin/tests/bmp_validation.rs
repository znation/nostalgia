//! BMP header, dimension, pixel-store, and palette validation for skin pack images.

use super::*;

#[test]
fn rejects_an_unsupported_bmp_depth_naming_the_entry() {
    let main = bmp_32(2, 2);
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(message.contains("32"), "{message}");
}

#[test]
fn rejects_a_compressed_bmp_naming_the_entry() {
    let mut main = bmp_8(1, 1, &[FACE], &[0]);
    main[30..34].copy_from_slice(&1u32.to_le_bytes());
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(message.contains("compression"), "{message}");
}

// The declared width and height bound the pixel store `decode` allocates
// before it reads a pixel, so a hostile or malformed pack's header must be
// refused rather than trusted.
#[test]
fn rejects_a_bmp_whose_width_is_not_positive() {
    for width in [0, -1] {
        let main = bmp_file(width, 1, 24, 4, 54);
        let pack = zip_of(&[("main.bmp", &main)]);
        let error = Skin::load(&pack).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("main.bmp"), "{message}");
        assert!(
            message.contains(&format!("BMP width {width} is not positive")),
            "{message}"
        );
    }
}

#[test]
fn rejects_a_bmp_wider_than_the_dimension_cap() {
    let width = MAX_DIMENSION + 1;
    let stride = (width as usize * 3).div_ceil(4) * 4;
    let main = bmp_file(width as i32, 1, 24, stride, 54);
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains(&format!("BMP width {width} is outside 1..={MAX_DIMENSION}")),
        "{message}"
    );
}

// A negative BMP height means a bottom-up row order, so its magnitude is the
// decoded height and the same dimension cap applies to it.
#[test]
fn rejects_a_bottom_up_bmp_taller_than_the_dimension_cap() {
    let height = -(MAX_DIMENSION as i32 + 1);
    let main = bmp_file(1, height, 24, 4, 54);
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains(&format!(
            "BMP height {} is outside 1..={MAX_DIMENSION}",
            MAX_DIMENSION + 1
        )),
        "{message}"
    );
}

#[test]
fn accepts_bmp_dimensions_at_the_dimension_cap() {
    for (width, height) in [(MAX_DIMENSION as i32, 1), (1, MAX_DIMENSION as i32)] {
        let pixels = vec![GLYPH; (width * height) as usize];
        let main = bmp_24(width, height, &pixels);
        let pack = zip_of(&[("main.bmp", &main)]);
        let skin = Skin::load(&pack).expect("the cap itself is a supported dimension");
        let image = &skin.images["main.bmp"];
        assert_eq!((image.width, image.height), (width as u32, height as u32));
    }
}

// A BMP entry shorter than its 54-byte file and info headers cannot carry
// the fields the decoder reads, so it must be refused by length alone.
#[test]
fn rejects_a_bmp_entry_shorter_than_its_file_header() {
    let main = bmp_24(1, 1, &[GLYPH]);
    let truncated = &main[..53];
    let pack = zip_of(&[("main.bmp", truncated)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains("BMP header truncated at 53 bytes"),
        "{message}"
    );
}

#[test]
fn rejects_a_bmp_missing_its_bm_signature() {
    let mut main = bmp_24(1, 1, &[GLYPH]);
    main[0..2].copy_from_slice(b"XX");
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains("not a BMP (missing BM signature)"),
        "{message}"
    );
}

#[test]
fn rejects_a_bmp_with_an_info_header_shorter_than_40_bytes() {
    let mut main = bmp_24(1, 1, &[GLYPH]);
    main[14..18].copy_from_slice(&12u32.to_le_bytes());
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains("unsupported BMP header size 12, need at least 40"),
        "{message}"
    );
}

#[test]
fn rejects_a_bmp_whose_pixel_data_is_truncated() {
    let complete = bmp_24(2, 2, &[GLYPH; 4]);
    let truncated = &complete[..complete.len() - 1];
    let pack = zip_of(&[("main.bmp", truncated)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains(&format!(
            "BMP pixel data needs {} bytes but the entry has {}",
            complete.len(),
            complete.len() - 1
        )),
        "{message}"
    );
}

// A palette's declared colors must end before the pixel data starts; a pack
// whose palette runs into the pixels must be refused, not read.
#[test]
fn rejects_a_palette_that_overlaps_its_pixel_data() {
    let mut main = bmp_8(1, 1, &[FACE], &[0]);
    main[46..50].copy_from_slice(&2u32.to_le_bytes());
    main.extend_from_slice(&[0, 0, 0, 0]);
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains("BMP palette extends past the pixel data or the entry"),
        "{message}"
    );
}

// The other side of the palette guard: a palette can end before the declared
// pixel offset but still run past the bytes the entry actually carries.
#[test]
fn rejects_a_palette_that_extends_past_its_entry() {
    let mut main = bmp_8(1, 1, &[FACE], &[0]);
    main[46..50].copy_from_slice(&2u32.to_le_bytes());
    main.truncate(60);
    main[10..14].copy_from_slice(&1000u32.to_le_bytes());
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(
        message.contains("BMP palette extends past the pixel data or the entry"),
        "{message}"
    );
}

// An 8-bit pixel indexes the palette it declares, and a pack can name an
// index the palette does not have. That must be a load error naming the
// entry, not a panic while the palette is looked up on the update thread.
#[test]
fn rejects_an_8bit_pixel_index_outside_its_palette() {
    let main = bmp_8(1, 1, &[FACE], &[1]);
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(message.contains("palette index 1"), "{message}");
}

// The declared palette count sizes the palette read, so a count past the
// 8-bit ceiling must be refused before any color is read from the entry.
#[test]
fn rejects_a_palette_declaring_more_than_256_colors() {
    let mut main = bmp_8(1, 1, &[FACE], &[0]);
    main[46..50].copy_from_slice(&257u32.to_le_bytes());
    let pack = zip_of(&[("main.bmp", &main)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(message.contains("257"), "{message}");
}

// BMP's `biClrUsed` field may be zero, meaning "use the full palette for
// the bit depth" — 256 colors for 8-bit pixels — and writers emit it that
// way. The declared count must resolve zero to 256 and read the whole
// palette, or a real 8-bit pack whose pixel indexes past the colors it
// physically carries would fail to load.
#[test]
fn an_8bit_palette_with_a_zero_color_count_defaults_to_256() {
    let palette: Vec<[u8; 3]> = (0..=255u8).map(|value| [value, 0, 0]).collect();
    let mut main = bmp_8(1, 1, &palette, &[200]);
    main[46..50].copy_from_slice(&0u32.to_le_bytes());
    let pack = zip_of(&[("main.bmp", &main)]);

    let skin = Skin::load(&pack).expect("a zero color count means the full 256-color palette");

    assert_eq!(skin.images["main.bmp"].pixel(0, 0), Some([200, 0, 0]));
}
