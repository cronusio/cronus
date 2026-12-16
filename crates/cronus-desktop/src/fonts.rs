//! The fonts the application carries, so that it looks the same on every computer.
//!
//! Geist for the interface and JetBrains Mono for code, both under the SIL Open Font License; the
//! license of each lies beside the files.

use std::borrow::Cow;

use gpui::App;

/// The name the font of the interface is chosen by.
pub(crate) const FAMILY: &str = "Geist";

/// The name the font of code is chosen by: every character as wide as every other.
pub(crate) const MONO_FAMILY: &str = "JetBrains Mono";

/// The weights that are drawn.
const FILES: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/Geist-Regular.ttf"),
    include_bytes!("../assets/fonts/Geist-Medium.ttf"),
    include_bytes!("../assets/fonts/Geist-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Geist-Bold.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Regular.ttf"),
    include_bytes!("../assets/fonts/JetBrainsMono-Bold.ttf"),
];

/// Makes the fonts known to the application. Without it the text is drawn in a font of the system.
pub(crate) fn load(cx: &mut App) {
    let fonts = FILES.into_iter().map(Cow::Borrowed).collect();
    if let Err(error) = cx.text_system().add_fonts(fonts) {
        tracing::warn!(%error, "the fonts of the application could not be loaded");
    }
}
