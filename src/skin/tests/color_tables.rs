//! Parsing the `pledit.txt` and `viscolor.txt` color tables.

use super::*;

// A pack load in the parent module reaches the color tables through the skin
// loader, so these call the parsers directly to pin section scoping and the
// color grammar.

#[test]
fn playlist_colors_stop_at_a_section_other_than_text() {
    let pledit = b"[Text]\r\nNormal=#112233\r\n[Playlist]\r\nNormal=#445566\r\nCurrent=#778899\r\n";

    let colors = PlaylistColors::parse(pledit);

    assert_eq!(colors.normal, Some([0x11, 0x22, 0x33]));
    assert_eq!(colors.current, None);
}

#[test]
fn playlist_colors_read_a_later_text_section_after_another() {
    let pledit = b"[Playlist]\r\nNormal=#111111\r\n[Text]\r\nCurrent=#223344\r\n";

    let colors = PlaylistColors::parse(pledit);

    assert_eq!(colors.normal, None);
    assert_eq!(colors.current, Some([0x22, 0x33, 0x44]));
}

#[test]
fn playlist_colors_match_the_text_header_and_keys_without_case() {
    let pledit = b"[TEXT]\r\nNORMAL=#AABBCC\r\nNormalBG=1, 2, 3\r\n";

    let colors = PlaylistColors::parse(pledit);

    assert_eq!(colors.normal, Some([0xaa, 0xbb, 0xcc]));
    assert_eq!(colors.normal_bg, Some([1, 2, 3]));
}

#[test]
fn playlist_colors_leave_a_malformed_color_none() {
    let pledit = b"[Text]\r\n\
        Normal=#12345\r\n\
        Current=#gggggg\r\n\
        NormalBG=1,2\r\n\
        SelectedBG=1,2,3,4\r\n\
        MbFG=300,0,0\r\n\
        MbBG=not-a-color\r\n";

    assert_eq!(PlaylistColors::parse(pledit), PlaylistColors::default());
}

#[test]
fn playlist_colors_refuse_a_non_ascii_hex_color_without_panicking() {
    // `é` takes two bytes and straddles the second component's 2-byte slice:
    // without the ASCII guard, `hex[2..4]` would panic on a non-char-boundary
    // rather than leaving the field `None`.
    let pledit = "[Text]\r\nNormal=#1\u{e9}234\r\n";

    assert_eq!(
        PlaylistColors::parse(pledit.as_bytes()),
        PlaylistColors::default()
    );
}

#[test]
fn viscolor_keeps_each_color_line_and_skips_the_rest() {
    let vis = b"#010203\r\n4, 5, 6\r\nnot a color\r\n1,2,3,4\r\n\r\n7,8,9\r\n";

    assert_eq!(
        super::super::colors::parse_viscolor(vis),
        vec![[1, 2, 3], [4, 5, 6], [7, 8, 9]]
    );
}
