//! The icon of the application, which the build puts into the executable.

const ICON: &[u8] = include_bytes!("../assets/icon.ico");
const RESOURCES: &str = include_str!("../app.rc");

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

fn word(at: usize) -> usize {
    usize::from(u16::from_le_bytes([ICON[at], ICON[at + 1]]))
}

fn long(at: usize) -> usize {
    let bytes = [ICON[at], ICON[at + 1], ICON[at + 2], ICON[at + 3]];
    u32::from_le_bytes(bytes) as usize
}

/// The side of every picture in the file, in the order they are listed.
fn sides() -> Vec<usize> {
    assert_eq!((word(0), word(2)), (0, 1), "not an icon file");
    (0..word(4))
        .map(|picture| match ICON[6 + 16 * picture] {
            // The directory has no room for 256, and writes it as 0.
            0 => 256,
            side => usize::from(side),
        })
        .collect()
}

#[test]
fn the_icon_has_every_size_the_system_asks_for() {
    let sides = sides();

    // The title of a window, the taskbar, the list of windows and the file in a folder.
    for wanted in [16, 24, 32, 48, 256] {
        assert!(sides.contains(&wanted), "no {wanted}: {sides:?}");
    }
}

#[test]
fn every_picture_of_the_icon_lies_inside_the_file_and_is_a_png() {
    for picture in 0..word(4) {
        let entry = 6 + 16 * picture;
        let (size, offset) = (long(entry + 8), long(entry + 12));

        assert!(offset + size <= ICON.len(), "picture {picture}");
        assert!(
            ICON[offset..offset + size].starts_with(PNG_SIGNATURE),
            "picture {picture}"
        );
    }
}

#[test]
fn the_window_asks_for_the_icon_by_the_number_one() {
    let lines: Vec<&str> = RESOURCES.lines().map(str::trim).collect();

    assert!(lines.contains(&r#"1 ICON "assets/icon.ico""#), "{lines:?}");
}
