//! Tests for reading and decoding a skin pack.

use std::io::Write;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::*;

use crate::test_support::unique_temp_path as temp_path;

mod bmp_validation;
mod color_tables;

const FACE: [u8; 3] = [0x10, 0x10, 0x20];
const OTHER: [u8; 3] = [0x40, 0x50, 0x60];
const GLYPH: [u8; 3] = [0x00, 0xcc, 0x44];

#[test]
fn loads_a_pack_with_bmp_images_and_color_tables() {
    let main = bmp_8(2, 2, &[FACE, OTHER], &[0, 0, 0, 1]);
    let numbers = bmp_24(2, -2, &[[0, 0, 0], GLYPH, GLYPH, GLYPH]);
    let text = bmp_8(2, 1, &[GLYPH], &[0, 0]);
    let pledit = b"[Text]\r\nNormal=#aabbcc\r\nCurrent=32, 64, 128\r\n\
        NormalBG=#000010\r\nSelectedBG=#204080\r\nMbFG=1,2,3\r\n\
        MbBG=#112233\r\nBogus=not-a-color\r\n";
    let vis: String = (0..24).map(|row| format!("{row},0,0\n")).collect();
    let vis = format!("not a row\n{vis}");
    let pack = zip_of(&[
        ("MAIN.BMP", &main),
        ("numbers.bmp", &numbers),
        ("Text.BMP", &text),
        ("Pledit.TXT", pledit),
        ("viscolor.txt", vis.as_bytes()),
    ]);

    let skin = Skin::load(&pack).expect("pack should load");

    let main = &skin.images["main.bmp"];
    assert_eq!((main.width, main.height), (2, 2));
    assert_eq!(main.pixel(0, 0), Some(FACE));
    assert_eq!(main.pixel(1, 1), Some(OTHER));
    assert_eq!(main.pixel(2, 0), None);
    assert_eq!(main.pixel(0, 2), None);
    assert_eq!(main.dominant_color(), Some(FACE));

    let numbers = &skin.images["numbers.bmp"];
    assert_eq!(numbers.pixel(0, 0), Some([0, 0, 0]));
    assert_eq!(numbers.pixel(1, 0), Some(GLYPH));
    assert_eq!(numbers.pixel(0, 1), Some(GLYPH));
    assert_eq!(numbers.dominant_color_except([0, 0, 0]), Some(GLYPH));

    assert_eq!(skin.images["text.bmp"].pixel(1, 0), Some(GLYPH));
    assert_eq!(skin.playlist.normal, Some([0xaa, 0xbb, 0xcc]));
    assert_eq!(skin.playlist.current, Some([32, 64, 128]));
    assert_eq!(skin.playlist.normal_bg, Some([0x00, 0x00, 0x10]));
    assert_eq!(skin.playlist.selected_bg, Some([0x20, 0x40, 0x80]));
    assert_eq!(skin.playlist.mb_fg, Some([1, 2, 3]));
    assert_eq!(skin.playlist.mb_bg, Some([0x11, 0x22, 0x33]));
    assert_eq!(skin.vis.len(), 24);
    assert_eq!(skin.vis[0], [0, 0, 0]);
    assert_eq!(skin.vis[23], [23, 0, 0]);
}

#[test]
fn a_pack_with_only_main_bmp_has_empty_optional_tables() {
    let main = bmp_8(1, 1, &[FACE], &[0]);
    let pack = zip_of(&[("main.bmp", &main)]);
    let skin = Skin::load(&pack).expect("main.bmp alone is enough");
    assert_eq!(skin.images.len(), 1);
    assert_eq!(skin.playlist, PlaylistColors::default());
    assert!(skin.vis.is_empty());
}

#[test]
fn reads_a_pack_from_the_path_it_is_given() {
    let path = temp_path("skin-present");
    let main = bmp_8(1, 1, &[FACE], &[0]);
    std::fs::write(&path, zip_of(&[("main.bmp", &main)])).unwrap();

    let skin = load_file(&path).expect("the written pack should load");

    assert_eq!(skin.images["main.bmp"].dominant_color(), Some(FACE));
    std::fs::remove_file(&path).unwrap();
}

// `dominant_color` documents that a tie for the most frequent color is broken
// by ascending red, green, blue order. `BTreeMap` already visits colors in that
// order, so the tie must keep the first (smallest) color rather than overwrite
// it with a later, larger one.
#[test]
fn dominant_color_breaks_a_tie_by_the_smallest_rgb_color() {
    let smaller = [0x10, 0x20, 0x00];
    let larger = [0x10, 0x20, 0x01];
    let image = Image::from_pixels(2, 2, vec![larger, smaller, larger, smaller]);
    assert_eq!(image.dominant_color(), Some(smaller));
}

// `dominant_color_except` promises `None` when nothing but `excluded` is left,
// which `glyph_color` relies on to keep the base glyph color for a one-color
// bitmap instead of returning its background as the glyph.
#[test]
fn dominant_color_except_of_a_one_color_image_is_none() {
    let only = [0x11, 0x22, 0x33];
    let image = Image::from_pixels(2, 1, vec![only, only]);
    assert_eq!(image.dominant_color(), Some(only));
    assert_eq!(image.dominant_color_except(only), None);
}

// The documented empty-image answer: no color is dominant, for either accessor.
#[test]
fn dominant_color_of_an_empty_image_is_none() {
    let image = Image::from_pixels(0, 0, Vec::new());
    assert_eq!(image.dominant_color(), None);
    assert_eq!(image.dominant_color_except([0, 0, 0]), None);
}

// A load that finishes is returned as-is; the bound adds no behavior of its
// own to the happy path.
#[test]
fn run_load_within_returns_a_load_that_finishes() {
    let path = temp_path("skin-within-finishes");

    let error = run_load_within::<()>(&path, Duration::from_secs(5), |path| {
        Err(SkinError::new(
            None,
            format!("fake load for {}", path.display()),
        ))
    })
    .unwrap_err();

    assert!(error.to_string().contains("fake load for"), "{error}");
}

// A regular file on a wedged mount can block a read forever. The caller must
// get a named failure at the bound instead of waiting on it; the abandoned
// helper exits when the read finally returns.
#[test]
fn run_load_within_reports_a_load_that_does_not_finish() {
    let path = temp_path("skin-within-hangs");
    let (release, held) = std::sync::mpsc::channel::<()>();
    let started = std::time::Instant::now();

    let error = run_load_within::<()>(&path, Duration::from_millis(50), move |path| {
        let _ = held.recv();
        Err(SkinError::new(
            None,
            format!("released for {}", path.display()),
        ))
    })
    .unwrap_err();

    let elapsed = started.elapsed();
    drop(release);
    let message = error.to_string();
    assert!(message.contains("did not finish within"), "{message}");
    assert!(
        message.contains(&path.display().to_string()),
        "the report names the path: {message}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the bound must return instead of waiting on the load: {elapsed:?}"
    );
}

// A mount that wedges every read leaves each timed-out load's helper behind.
// Once the cap is spent, another load is refused before it starts its own
// helper, and the slot is reusable after a stalled load finally returns.
#[test]
fn a_load_refuses_another_when_the_cap_is_spent_on_stalls() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let path = temp_path("skin-within-cap");
    let (release, blocked) = std::sync::mpsc::channel::<()>();
    let first = run_load_within_with_cap::<()>(
        &path,
        Duration::from_millis(20),
        move |_| {
            let _ = blocked.recv();
            Err(SkinError::new(None, "late load"))
        },
        spawn_load,
        1,
        &ACTIVE,
    );
    assert!(
        first
            .unwrap_err()
            .to_string()
            .contains("did not finish within"),
        "the first load is abandoned at the bound"
    );

    let second = run_load_within_with_cap::<()>(
        &path,
        Duration::from_secs(5),
        |_| Ok(()),
        spawn_load,
        1,
        &ACTIVE,
    );
    let message = second.unwrap_err().to_string();
    assert!(
        message
            .contains("all 1 skin-pack loads are still stalled; refusing another until one ends"),
        "the refused load names the spent cap: {message}"
    );

    release.send(()).expect("the stalled load must still wait");
    let deadline = Instant::now() + Duration::from_secs(5);
    while ACTIVE.load(Ordering::SeqCst) != 0 {
        assert!(
            Instant::now() < deadline,
            "a released load must free its slot"
        );
        std::thread::sleep(Duration::from_millis(5));
    }

    let third = run_load_within_with_cap::<()>(
        &path,
        Duration::from_secs(5),
        |_| Ok(()),
        spawn_load,
        1,
        &ACTIVE,
    );
    assert_eq!(third, Ok(()));
}

// A load that unwinds never sends a result, so the caller gets the named
// failure instead of waiting out the bound, and the slot the helper took is
// freed rather than leaking the cap.
#[test]
fn a_load_that_ends_without_a_result_reports_it_and_frees_its_slot() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let path = temp_path("skin-within-no-result");
    let error = run_load_within_with_cap::<()>(
        &path,
        Duration::from_secs(5),
        |_| panic!("the load ends without a result"),
        spawn_load,
        1,
        &ACTIVE,
    )
    .unwrap_err();
    let message = error.to_string();
    assert!(
        message.contains("the load thread ended without a result"),
        "the report names the missing result: {message}"
    );
    assert!(
        message.contains(&path.display().to_string()),
        "the report names the path: {message}"
    );
    let deadline = Instant::now() + Duration::from_secs(5);
    while ACTIVE.load(Ordering::SeqCst) != 0 {
        assert!(
            Instant::now() < deadline,
            "a load that ends without a result must free its slot"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

// A spawn the OS refuses must free the slot taken before it, so one refused
// spawn cannot leave the cap one slot smaller for every later launch,
// Preferences check, or --set-skin attempt.
#[test]
fn a_refused_load_spawn_frees_its_slot() {
    static ACTIVE: AtomicUsize = AtomicUsize::new(0);

    let path = temp_path("skin-within-refused-spawn");
    let refused = run_load_within_with_cap::<()>(
        &path,
        Duration::from_secs(5),
        |_| Ok(()),
        |_work| Err(std::io::Error::other("no threads")),
        1,
        &ACTIVE,
    );
    let message = refused.unwrap_err().to_string();
    assert!(
        message.contains("starting the load thread failed: no threads"),
        "the report names the refused spawn: {message}"
    );
    assert_eq!(
        ACTIVE.load(Ordering::SeqCst),
        0,
        "a refused spawn must not spend one of the cap's slots"
    );

    let served = run_load_within_with_cap::<()>(
        &path,
        Duration::from_secs(5),
        |_| Ok(()),
        spawn_load,
        1,
        &ACTIVE,
    );
    assert_eq!(
        served,
        Ok(()),
        "the load after a refused spawn is served, not refused for a slot the spawn never used"
    );
}

#[test]
fn load_file_names_a_missing_path() {
    let path = temp_path("skin-missing");
    let _ = std::fs::remove_file(&path);
    let error = load_file(&path).unwrap_err();
    let message = error.to_string();
    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(message.contains("could not read"), "{message}");
}

// A file whose bytes are not a pack is read fine and rejected by the loader,
// so the path must be named there too: otherwise two selected packs with the
// same defect produce the same report and the reader cannot tell which file
// to fix. A rejected entry keeps its own name alongside the path.
#[test]
fn load_file_names_a_malformed_pack_path() {
    let path = temp_path("skin-malformed");
    let shown = path.display().to_string();

    std::fs::write(&path, b"not a zip archive").unwrap();
    let message = load_file(&path).unwrap_err().to_string();

    let main = bmp_32(2, 2);
    std::fs::write(&path, zip_of(&[("main.bmp", &main)])).unwrap();
    let entry_message = load_file(&path).unwrap_err().to_string();
    let _ = std::fs::remove_file(&path);

    assert!(message.contains(&shown), "{message}");
    assert!(message.contains("not a zip archive"), "{message}");
    assert!(entry_message.contains(&shown), "{entry_message}");
    assert!(entry_message.contains("main.bmp"), "{entry_message}");
}

// `canonical_pack_path` returns the absolute path the launch can reopen, and
// only after the pack at that path loaded.
#[test]
fn canonical_pack_path_resolves_a_readable_pack_to_an_absolute_path() {
    let path = temp_path("skin-canonical");
    let main = bmp_8(1, 1, &[FACE], &[0]);
    std::fs::write(&path, zip_of(&[("main.bmp", &main)])).unwrap();

    let canonical = canonical_pack_path(&path).expect("the written pack should load");

    assert!(canonical.is_absolute(), "{}", canonical.display());
    assert_eq!(canonical, path.canonicalize().unwrap());
    std::fs::remove_file(&path).unwrap();
}

// A path that cannot be read is refused with a message naming the typed path,
// so the CLI's refused-pack report points at what the user passed.
#[test]
fn canonical_pack_path_names_a_path_it_cannot_read() {
    let path = temp_path("skin-canonical-missing");
    let _ = std::fs::remove_file(&path);

    let error = canonical_pack_path(&path).unwrap_err();

    let message = error.to_string();
    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(message.contains("could not read"), "{message}");
}

// The remote `--set-skin` command canonicalizes and loads the pack in the
// command process before it contacts the player, so a regular file on a wedged
// mount could hold that command forever. The whole step must return a named
// failure at the bound instead of waiting on the load.
#[test]
fn canonical_pack_path_reports_a_pack_load_that_does_not_finish() {
    let path = temp_path("skin-canonical-hangs");
    std::fs::write(&path, b"the injected load never reads this").unwrap();
    let (release, held) = std::sync::mpsc::channel::<()>();
    let started = std::time::Instant::now();

    let error = canonical_pack_path_within(&path, Duration::from_millis(50), move |_canonical| {
        let _ = held.recv();
        Ok(())
    })
    .unwrap_err();

    let elapsed = started.elapsed();
    drop(release);
    let message = error.to_string();
    assert!(message.contains("did not finish within"), "{message}");
    assert!(
        message.contains(&path.display().to_string()),
        "the report names the typed path: {message}"
    );
    assert!(
        elapsed < Duration::from_secs(5),
        "the bound must return instead of waiting on the load: {elapsed:?}"
    );
    let _ = std::fs::remove_file(&path);
}

// The saved path is carried on the remote command's UTF-8 line and stored as
// text, so a canonical path with a non-UTF-8 byte would be saved lossily and
// fail at the next launch. A symlink with a UTF-8 name can still resolve to a
// non-UTF-8 target, so the canonical path, not the typed one, is what must be
// checked; the pack itself reads fine, proving the refusal is the encoding.
// Linux-only: macOS rejects a non-UTF-8 path when the target pack file is
// created (errno 92, "Illegal byte sequence", from the open — symlink(2)
// itself accepts a non-UTF-8 target), and the fixture needs that file to
// prove the refusal is the encoding, so it cannot be built there.
#[cfg(target_os = "linux")]
#[test]
fn canonical_pack_path_refuses_a_canonical_path_that_is_not_utf8() {
    use std::ffi::OsString;
    use std::os::unix::ffi::OsStringExt;

    let directory = temp_path("skin-canonical-non-utf8");
    std::fs::create_dir(&directory).unwrap();
    let target = directory.join(OsString::from_vec(b"pack-\xff.wsz".to_vec()));
    let main = bmp_8(1, 1, &[FACE], &[0]);
    std::fs::write(&target, zip_of(&[("main.bmp", &main)])).unwrap();
    let link = directory.join("link.wsz");
    std::os::unix::fs::symlink(&target, &link).unwrap();

    let error = canonical_pack_path(&link).unwrap_err();

    assert!(error.to_string().contains("not valid UTF-8"), "{error}");
    let _ = std::fs::remove_dir_all(&directory);
}

// The saved path is carried on the settings file's one `skin=` row and on the
// remote command's newline-delimited line, so a canonical path carrying a
// control character would be flattened to a different path or split the wire
// line. A symlink whose UTF-8 target name adds one is refused even though the
// pack itself reads fine.
#[cfg(unix)]
#[test]
fn canonical_pack_path_refuses_a_canonical_path_with_a_control_character() {
    for (index, control) in ['\n', '\u{1b}'].into_iter().enumerate() {
        let directory = temp_path(&format!("skin-canonical-control-{index}"));
        std::fs::create_dir(&directory).unwrap();
        let target = directory.join(format!("pack{control}.wsz"));
        let main = bmp_8(1, 1, &[FACE], &[0]);
        std::fs::write(&target, zip_of(&[("main.bmp", &main)])).unwrap();
        let link = directory.join("link.wsz");
        std::os::unix::fs::symlink(&target, &link).unwrap();

        let error = canonical_pack_path(&link).unwrap_err();

        assert!(error.to_string().contains("control character"), "{error:?}");
        let _ = std::fs::remove_dir_all(&directory);
    }
}

// An entry name is archive text, and the launch and Preferences reports
// quote it: a name carrying terminal controls must read as text rather
// than drive the terminal.
#[test]
fn a_skin_error_escapes_terminal_controls_in_an_entry_name() {
    let error = SkinError::new(Some("evil\u{1b}[31m.bmp"), "unusable");

    let message = error.to_string();

    assert!(!message.contains('\u{1b}'), "{message}");
    assert!(message.contains("evil\\u{1b}[31m.bmp"), "{message}");
}

// `load_file` runs at launch and from the Preferences row on iced's update
// thread, and the saved path can sit in a settings directory a legacy
// install left group-writable. Before the cap it read the whole file into
// memory before discovering it was not a zip; a sparse file reports the
// oversize without writing it to disk.
#[test]
fn load_file_refuses_a_pack_file_larger_than_the_cap() {
    let path = temp_path("skin-oversized");
    let file = std::fs::File::create(&path).unwrap();
    file.set_len(MAX_PACK_BYTES + 1).unwrap();
    drop(file);

    let error = load_file(&path).unwrap_err();
    let message = error.to_string();
    let _ = std::fs::remove_file(&path);

    assert!(message.contains(&path.display().to_string()), "{message}");
    assert!(
        message.contains(&(MAX_PACK_BYTES + 1).to_string()),
        "the report names the oversized file's length: {message}"
    );
    assert!(message.contains("larger than the 64 MiB cap"), "{message}");
}

// A FIFO planted at the saved pack path used to make `std::fs::read` wait
// for a writer forever, freezing iced's update thread at launch; a symlink
// to `/dev/zero` would have been read until memory ran out. The read must
// refuse the non-regular file on the opened handle instead. rustix provides
// `mkfifoat` only off Apple platforms (its own gate is `not(apple)`), so this
// case runs wherever the seam exists.
#[cfg(all(unix, not(target_vendor = "apple")))]
#[test]
fn load_file_refuses_a_non_regular_pack_file_without_blocking() {
    let path = temp_path("skin-fifo");
    // `mkfifo(1)`: rustix's `mkfifoat` is Linux-only and std's `mkfifo` is
    // still unstable, so the FIFO is made through the command both platforms ship.
    let status = std::process::Command::new("mkfifo")
        .arg(&path)
        .status()
        .unwrap();
    assert!(status.success(), "mkfifo should have created the FIFO");
    let (sender, receiver) = std::sync::mpsc::channel();
    let thread_path = path.clone();
    std::thread::spawn(move || {
        let message = match load_file(&thread_path) {
            Ok(_) => String::new(),
            Err(error) => error.to_string(),
        };
        let _ = sender.send(message);
    });

    let message = receiver
        .recv_timeout(std::time::Duration::from_secs(5))
        .expect("a non-regular pack path must be refused without waiting for a writer");
    let _ = std::fs::remove_file(&path);
    assert!(message.contains("not a regular file"), "{message}");
}

#[test]
fn rejects_bytes_that_are_not_a_zip() {
    let error = Skin::load(b"not a zip archive").unwrap_err();
    assert!(error.to_string().contains("zip"), "{error}");
}

#[test]
fn rejects_a_pack_without_main_bmp() {
    let numbers = bmp_24(2, 1, &[GLYPH, GLYPH]);
    let pack = zip_of(&[("numbers.bmp", &numbers)]);
    let error = Skin::load(&pack).unwrap_err();
    assert!(error.to_string().contains("main.bmp"), "{error}");
}

#[test]
fn rejects_a_pack_over_the_entry_cap() {
    let names: Vec<String> = (0..=MAX_ENTRIES).map(|i| format!("{i}.bin")).collect();
    let pack = zip_of_names(&names);
    let error = Skin::load(&pack).unwrap_err();
    assert!(error.to_string().contains("entries"), "{error}");
}

#[test]
fn rejects_an_entry_over_the_size_cap_naming_it() {
    let oversized = vec![0u8; MAX_ENTRY_BYTES as usize + 1];
    let pack = zip_of(&[("main.bmp", &oversized)]);
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("main.bmp"), "{message}");
    assert!(message.contains("size"), "{message}");
}

// The pack cap totals every entry's declared size, not just each entry's
// own. A pack of individually legal entries that add past the total cap
// must be refused before any of them is read or decoded.
#[test]
fn rejects_a_pack_whose_entries_add_up_over_the_total_size_cap() {
    let chunk = vec![0u8; MAX_ENTRY_BYTES as usize];
    let names: Vec<String> = (0..=MAX_TOTAL_BYTES / MAX_ENTRY_BYTES)
        .map(|i| format!("{i}.bin"))
        .collect();
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for name in &names {
        writer.start_file(name, options).unwrap();
        writer.write_all(&chunk).unwrap();
    }
    let pack = writer.finish().unwrap().into_inner();
    let error = Skin::load(&pack).unwrap_err();
    let message = error.to_string();
    assert!(message.contains("pack's declared size"), "{message}");
    assert!(
        message.contains(names.last().unwrap().as_str()),
        "{message}"
    );
}

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for (name, data) in entries {
        writer.start_file(*name, options).unwrap();
        writer.write_all(data).unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn zip_of_names(names: &[String]) -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(Cursor::new(Vec::new()));
    let options =
        zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Stored);
    for name in names {
        writer.start_file(name, options).unwrap();
        writer.write_all(b"x").unwrap();
    }
    writer.finish().unwrap().into_inner()
}

/// A 40-byte BITMAPINFOHEADER plus file header, sized for `stride` rows.
fn bmp_file(width: i32, height: i32, bpp: u16, stride: usize, pixel_offset: usize) -> Vec<u8> {
    let rows = height.unsigned_abs() as usize;
    let file_len = pixel_offset + stride * rows;
    let mut bytes = vec![0u8; file_len];
    bytes[0..2].copy_from_slice(b"BM");
    bytes[2..6].copy_from_slice(&(file_len as u32).to_le_bytes());
    bytes[10..14].copy_from_slice(&(pixel_offset as u32).to_le_bytes());
    bytes[14..18].copy_from_slice(&40u32.to_le_bytes());
    bytes[18..22].copy_from_slice(&width.to_le_bytes());
    bytes[22..26].copy_from_slice(&height.to_le_bytes());
    bytes[26..28].copy_from_slice(&1u16.to_le_bytes());
    bytes[28..30].copy_from_slice(&bpp.to_le_bytes());
    bytes[34..38].copy_from_slice(&((stride * rows) as u32).to_le_bytes());
    bytes
}

fn bmp_8(width: i32, height: i32, palette: &[[u8; 3]], indices: &[u8]) -> Vec<u8> {
    let width_u = width.unsigned_abs() as usize;
    let rows = height.unsigned_abs() as usize;
    let stride = width_u.div_ceil(4) * 4;
    let pixel_offset = 54 + palette.len() * 4;
    let mut bytes = bmp_file(width, height, 8, stride, pixel_offset);
    bytes[46..50].copy_from_slice(&(palette.len() as u32).to_le_bytes());
    for (index, color) in palette.iter().enumerate() {
        let offset = 54 + index * 4;
        bytes[offset] = color[2];
        bytes[offset + 1] = color[1];
        bytes[offset + 2] = color[0];
    }
    for y in 0..rows {
        let file_row = if height > 0 { rows - 1 - y } else { y };
        for x in 0..width_u {
            bytes[pixel_offset + file_row * stride + x] = indices[y * width_u + x];
        }
    }
    bytes
}

fn bmp_24(width: i32, height: i32, pixels: &[[u8; 3]]) -> Vec<u8> {
    let width_u = width.unsigned_abs() as usize;
    let rows = height.unsigned_abs() as usize;
    let stride = (width_u * 3).div_ceil(4) * 4;
    let mut bytes = bmp_file(width, height, 24, stride, 54);
    for y in 0..rows {
        let file_row = if height > 0 { rows - 1 - y } else { y };
        for x in 0..width_u {
            let color = pixels[y * width_u + x];
            let offset = 54 + file_row * stride + x * 3;
            bytes[offset] = color[2];
            bytes[offset + 1] = color[1];
            bytes[offset + 2] = color[0];
        }
    }
    bytes
}

fn bmp_32(width: i32, height: i32) -> Vec<u8> {
    let width_u = width.unsigned_abs() as usize;
    let stride = width_u * 4;
    bmp_file(width, height, 32, stride, 54)
}
