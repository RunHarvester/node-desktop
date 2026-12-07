//! The Control Center typefaces, embedded so the app looks the same on every machine (licenses in
//! `assets/fonts/OFL.txt`).

use std::borrow::Cow;

use gpui::App;

pub const SANS: &str = "Manrope";
pub const MONO: &str = "IBM Plex Mono";

const FACES: [&[u8]; 6] = [
    include_bytes!("../assets/fonts/Manrope-Regular.ttf"),
    include_bytes!("../assets/fonts/Manrope-Medium.ttf"),
    include_bytes!("../assets/fonts/Manrope-SemiBold.ttf"),
    include_bytes!("../assets/fonts/Manrope-Bold.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Regular.ttf"),
    include_bytes!("../assets/fonts/IBMPlexMono-Medium.ttf"),
];

/// Without the faces GPUI falls back to the system UI font, so a failure is logged rather than fatal.
pub fn register(cx: &App) {
    let faces = FACES.iter().map(|face| Cow::Borrowed(*face)).collect();

    if let Err(error) = cx.text_system().add_fonts(faces) {
        tracing::warn!(%error, "could not load the bundled fonts");
    }
}
