//! How the frames of a window reach the screen on Windows.

use std::env;

/// GPUI reads this when it starts: with `1` it draws into the window itself, and does not lay the
/// picture over the window with DirectComposition.
const SWITCH: &str = "GPUI_DISABLE_DIRECT_COMPOSITION";

/// Has GPUI draw into the window itself. Laid over it, the picture leaves the new part of a window
/// that grows transparent until the next frame, and what is behind shows through as a stripe. A
/// value given from outside is left as it is.
///
/// Call it before GPUI starts.
pub(crate) fn draw_into_the_window() {
    if env::var_os(SWITCH).is_none() {
        // SAFETY: this module is built for Windows only, where the environment may be changed
        // while other threads read it.
        unsafe { env::set_var(SWITCH, "1") };
    }
}

#[cfg(test)]
mod tests {
    use std::env;

    use super::{SWITCH, draw_into_the_window};

    // One test for both cases: they share the variable.
    #[test]
    fn gpui_is_told_to_draw_into_the_window_unless_told_otherwise() {
        // SAFETY: on Windows the environment may be changed while other threads read it.
        unsafe { env::remove_var(SWITCH) };
        draw_into_the_window();
        assert_eq!(env::var(SWITCH).as_deref(), Ok("1"));

        // SAFETY: as above.
        unsafe { env::set_var(SWITCH, "0") };
        draw_into_the_window();
        assert_eq!(env::var(SWITCH).as_deref(), Ok("0"));
    }
}
