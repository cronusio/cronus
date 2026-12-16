//! What the person can ask the application to do from more than one place.

use gpui::actions;

actions!(
    cronus,
    [OpenSettings, CloseSettings, Quit, ToggleFullScreen]
);
