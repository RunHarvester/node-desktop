//! The window material: glass (translucent surfaces over the system's own backdrop blur) where the OS gives one,
//! a matte opaque palette elsewhere. The blur is never drawn by the app: macOS blurs the window itself and Windows 11
//! paints the system's Acrylic behind it, so the cost of the material is the compositor's, not a shader of ours.
//!
//! Which one applies is decided by [`choose`] from plain inputs. The "reduce transparency" setting is read when the
//! app starts and each time its window is activated, never polled.

use std::sync::{
    OnceLock,
    atomic::{AtomicBool, Ordering},
};

use gpui::{Window, WindowBackgroundAppearance};

/// `glass` or `opaque` forces a material for debugging, like `RH_NODE_THEME` does for the theme. Glass is still
/// refused where the OS has no backdrop to show.
const ENV_MATERIAL: &str = "RH_NODE_MATERIAL";
/// The first Windows build that honours `DWMWA_SYSTEMBACKDROP_TYPE` (11 22H2); Windows 10 and the first Windows 11
/// release have no such backdrop and a transparent window would show the desktop through it.
const ACRYLIC_BUILD: u32 = 22_621;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Material {
    Glass,
    Opaque,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[allow(
    dead_code,
    reason = "each platform builds one variant; the choice is tested for all of them"
)]
pub enum System {
    Windows {
        build: u32,
    },
    MacOs,
    /// Linux and the rest: compositors differ too much for a blur we cannot ask for.
    Other,
}

/// The material for this machine. `transparency` is the system's "transparency effects" switch.
pub fn choose(os: System, transparency: bool, forced: Option<Material>) -> Material {
    let has_backdrop = match os {
        System::Windows { build } => build >= ACRYLIC_BUILD,
        System::MacOs => true,
        System::Other => false,
    };

    if !has_backdrop {
        return Material::Opaque;
    }

    match forced {
        Some(forced) => forced,
        None if transparency => Material::Glass,
        None => Material::Opaque,
    }
}

/// What the window asks of GPUI. macOS blurs the window itself. On Windows 11 the Acrylic comes from DWM
/// ([`attach`]) and the GPUI accent stays off: its `Transparent` (`ACCENT_ENABLE_TRANSPARENTGRADIENT`) paints black
/// behind the window and hides the backdrop, while the window's premultiplied alpha already lets DWM's through.
pub fn background(os: System, material: Material) -> WindowBackgroundAppearance {
    match (material, os) {
        (Material::Glass, System::MacOs) => WindowBackgroundAppearance::Blurred,
        _ => WindowBackgroundAppearance::Opaque,
    }
}

fn forced() -> Option<Material> {
    static FORCED: OnceLock<Option<Material>> = OnceLock::new();

    *FORCED.get_or_init(|| match std::env::var(ENV_MATERIAL).as_deref() {
        Ok("glass") => Some(Material::Glass),
        Ok("opaque") => Some(Material::Opaque),
        _ => None,
    })
}

static GLASS: AtomicBool = AtomicBool::new(false);

/// The material the window is drawn with now; themes read it on every render.
pub fn current() -> Material {
    if GLASS.load(Ordering::Relaxed) {
        Material::Glass
    } else {
        Material::Opaque
    }
}

fn set_current(material: Material) {
    GLASS.store(material == Material::Glass, Ordering::Relaxed);
}

/// Reads the system and remembers the answer; call before the window opens. Returns what to open it with.
pub fn detect() -> WindowBackgroundAppearance {
    let os = platform::os();
    let material = choose(os, platform::transparency_enabled(), forced());

    set_current(material);

    background(os, material)
}

/// Puts the backdrop on a window that was just created. A refusal from the system falls back to the matte palette.
pub fn attach(window: &mut Window) {
    if !platform::set_backdrop(window, current() == Material::Glass, crate::theme::is_dark(window)) {
        set_current(Material::Opaque);
        window.set_background_appearance(background(platform::os(), Material::Opaque));
    }
}

/// Re-reads the transparency setting (the window was just activated) and switches the window when it changed.
/// Returns whether the material changed, so the caller can redraw.
pub fn refresh(window: &mut Window) -> bool {
    let os = platform::os();
    let next = choose(os, platform::transparency_enabled(), forced());

    if next == current() {
        return false;
    }

    set_current(next);
    window.set_background_appearance(background(os, next));
    attach(window);

    true
}

#[cfg(windows)]
mod platform {
    use std::ffi::c_void;

    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::{
        Win32::{
            Foundation::HWND,
            Graphics::Dwm::{
                DWM_SYSTEMBACKDROP_TYPE, DWMSBT_NONE, DWMSBT_TRANSIENTWINDOW, DWMWA_SYSTEMBACKDROP_TYPE,
                DWMWA_USE_IMMERSIVE_DARK_MODE, DwmExtendFrameIntoClientArea, DwmSetWindowAttribute,
            },
            System::Registry::{
                HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, REG_ROUTINE_FLAGS, RRF_RT_REG_DWORD, RRF_RT_REG_SZ,
                RegGetValueW,
            },
            UI::Controls::MARGINS,
        },
        core::{BOOL, PCWSTR, w},
    };

    use super::System;

    const PERSONALIZE: PCWSTR = w!(r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize");
    const WINDOWS_NT: PCWSTR = w!(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");

    fn read(
        root: HKEY,
        key: PCWSTR,
        value: PCWSTR,
        flags: REG_ROUTINE_FLAGS,
        data: *mut c_void,
        size: &mut u32,
    ) -> bool {
        // SAFETY: `data` points at a buffer of `size` bytes that the caller keeps alive for the call.
        unsafe { RegGetValueW(root, key, value, flags, None, Some(data), Some(size)) }.is_ok()
    }

    pub fn os() -> System {
        let mut text = [0u16; 16];
        let mut size = std::mem::size_of_val(&text) as u32;
        let build = read(
            HKEY_LOCAL_MACHINE,
            WINDOWS_NT,
            w!("CurrentBuildNumber"),
            RRF_RT_REG_SZ,
            text.as_mut_ptr().cast(),
            &mut size,
        )
        .then(|| String::from_utf16_lossy(&text[..(size as usize / 2).saturating_sub(1)]))
        .and_then(|text| text.trim().parse().ok());

        // An unreadable build counts as an old one: the matte palette works everywhere.
        System::Windows {
            build: build.unwrap_or(0),
        }
    }

    /// `EnableTransparency` is absent until the owner touches the switch, which means on.
    pub fn transparency_enabled() -> bool {
        let mut flag = 0u32;
        let mut size = std::mem::size_of::<u32>() as u32;
        let found = read(
            HKEY_CURRENT_USER,
            PERSONALIZE,
            w!("EnableTransparency"),
            RRF_RT_REG_DWORD,
            (&raw mut flag).cast(),
            &mut size,
        );

        !found || flag != 0
    }

    /// Acrylic (`DWMSBT_TRANSIENTWINDOW`, the system's blur of the windows and the wallpaper behind) under the whole
    /// window: the backdrop type, plus the frame extended over the client area, which is what lets it show through
    /// the transparent client. It is dark or light with the window's dark-mode flag, so the flag is set to the theme
    /// in use, which is not the system's when `RH_NODE_THEME` forces one. Windows itself makes an inactive window's
    /// Acrylic solid.
    pub fn set_backdrop(window: &Window, glass: bool, dark: bool) -> bool {
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return false;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return false;
        };
        let hwnd = HWND(win32.hwnd.get() as *mut c_void);
        let backdrop = if glass { DWMSBT_TRANSIENTWINDOW } else { DWMSBT_NONE };
        let inset = if glass { -1 } else { 0 };
        let margins = MARGINS {
            cxLeftWidth: inset,
            cxRightWidth: inset,
            cyTopHeight: inset,
            cyBottomHeight: inset,
        };

        let dark_mode = BOOL::from(dark);

        // SAFETY: the handle belongs to a live GPUI window owned by this thread; the calls only read their arguments.
        unsafe {
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_USE_IMMERSIVE_DARK_MODE,
                (&raw const dark_mode).cast(),
                std::mem::size_of::<BOOL>() as u32,
            )
            .ok();
            DwmSetWindowAttribute(
                hwnd,
                DWMWA_SYSTEMBACKDROP_TYPE,
                (&raw const backdrop).cast(),
                std::mem::size_of::<DWM_SYSTEMBACKDROP_TYPE>() as u32,
            )
            .is_ok()
                && DwmExtendFrameIntoClientArea(hwnd, &margins).is_ok()
        }
    }
}

#[cfg(target_os = "macos")]
mod platform {
    use gpui::Window;

    use super::{System, reduce_transparency};

    pub fn os() -> System {
        System::MacOs
    }

    /// "Reduce transparency" in Accessibility. shortcut: asks `defaults` (a short process, run only at start and on
    /// window activation) instead of `NSWorkspace`; upgrade if the preference domain ever stops being readable.
    pub fn transparency_enabled() -> bool {
        std::process::Command::new("defaults")
            .args(["read", "com.apple.universalaccess", "reduceTransparency"])
            .output()
            .map_or(true, |output| {
                !reduce_transparency(&String::from_utf8_lossy(&output.stdout))
            })
    }

    /// The window blur is made by GPUI's `Blurred` background; nothing else to attach.
    pub fn set_backdrop(_window: &Window, _glass: bool, _dark: bool) -> bool {
        true
    }
}

#[cfg(not(any(windows, target_os = "macos")))]
mod platform {
    use gpui::Window;

    use super::System;

    pub fn os() -> System {
        System::Other
    }

    pub fn transparency_enabled() -> bool {
        true
    }

    pub fn set_backdrop(_window: &Window, _glass: bool, _dark: bool) -> bool {
        true
    }
}

/// `defaults read` prints `1` when "Reduce transparency" is on, and fails or prints `0` otherwise.
#[cfg(any(target_os = "macos", test))]
fn reduce_transparency(defaults_output: &str) -> bool {
    defaults_output.trim() == "1"
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOWS_10: System = System::Windows { build: 19_045 };
    const WINDOWS_11_21H2: System = System::Windows { build: 22_000 };
    const WINDOWS_11: System = System::Windows { build: 22_631 };

    #[test]
    fn glass_needs_a_system_backdrop_and_allowed_transparency() {
        // Windows 10 and the first Windows 11 release have no system backdrop.
        assert_eq!(choose(WINDOWS_10, true, None), Material::Opaque);
        assert_eq!(choose(WINDOWS_11_21H2, true, None), Material::Opaque);
        // Linux is always matte.
        assert_eq!(choose(System::Other, true, None), Material::Opaque);
        // "Reduce transparency" wins on both systems that could show glass.
        assert_eq!(choose(WINDOWS_11, false, None), Material::Opaque);
        assert_eq!(choose(System::MacOs, false, None), Material::Opaque);
        assert_eq!(choose(WINDOWS_11, true, None), Material::Glass);
        assert_eq!(choose(System::MacOs, true, None), Material::Glass);
    }

    #[test]
    fn the_override_can_ignore_the_setting_but_not_the_missing_backdrop() {
        assert_eq!(choose(WINDOWS_11, true, Some(Material::Opaque)), Material::Opaque);
        assert_eq!(choose(WINDOWS_11, false, Some(Material::Glass)), Material::Glass);
        assert_eq!(choose(WINDOWS_10, true, Some(Material::Glass)), Material::Opaque);
        assert_eq!(choose(System::Other, false, Some(Material::Glass)), Material::Opaque);
    }

    #[test]
    fn the_window_background_follows_the_material() {
        assert_eq!(
            background(System::MacOs, Material::Glass),
            WindowBackgroundAppearance::Blurred
        );
        assert_eq!(
            background(WINDOWS_11, Material::Glass),
            WindowBackgroundAppearance::Opaque,
            "the Acrylic is DWM's"
        );
        assert_eq!(
            background(WINDOWS_11, Material::Opaque),
            WindowBackgroundAppearance::Opaque
        );
        assert_eq!(
            background(System::Other, Material::Glass),
            WindowBackgroundAppearance::Opaque
        );
    }

    #[test]
    fn only_a_one_means_reduce_transparency() {
        assert!(reduce_transparency("1\n"));
        assert!(!reduce_transparency("0\n"));
        assert!(!reduce_transparency(""), "an unset key is the default: transparency on");
    }
}
