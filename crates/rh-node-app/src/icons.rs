//! Stroke icons (Lucide paths, the same 24px / 2px-stroke family the Control Center uses) served to GPUI as SVG
//! assets. GPUI paints an SVG as a mask in the text colour, so the stroke colour here only has to be opaque. The
//! country flags (`flags`) are served by the same asset source.

use std::borrow::Cow;

use gpui::{AssetSource, SharedString};

const PREFIX: &str = "icons/";
const SUFFIX: &str = ".svg";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Logo,
    Home,
    Power,
    Activity,
    Users,
    UserPlus,
    Sliders,
    Globe,
    Monitor,
    Lock,
    Shield,
    Battery,
    Wifi,
    Clock,
    Gauge,
    Down,
    Up,
    More,
    Refresh,
    Alert,
    Info,
    Check,
    Coin,
    Logout,
    Update,
    External,
    Edit,
    Copy,
    Close,
    Layers,
    ChevronRight,
    ChevronLeft,
    /// A quarter arc that spins around the power button while connecting.
    Arc,
    WindowMinimize,
    WindowMaximize,
    WindowRestore,
    WindowClose,
}

const ALL: [Icon; 37] = [
    Icon::Logo,
    Icon::Home,
    Icon::Power,
    Icon::Activity,
    Icon::Users,
    Icon::UserPlus,
    Icon::Sliders,
    Icon::Globe,
    Icon::Monitor,
    Icon::Lock,
    Icon::Shield,
    Icon::Battery,
    Icon::Wifi,
    Icon::Clock,
    Icon::Gauge,
    Icon::Down,
    Icon::Up,
    Icon::More,
    Icon::Refresh,
    Icon::Alert,
    Icon::Info,
    Icon::Check,
    Icon::Coin,
    Icon::Logout,
    Icon::Update,
    Icon::External,
    Icon::Edit,
    Icon::Copy,
    Icon::Close,
    Icon::Layers,
    Icon::ChevronRight,
    Icon::ChevronLeft,
    Icon::Arc,
    Icon::WindowMinimize,
    Icon::WindowMaximize,
    Icon::WindowRestore,
    Icon::WindowClose,
];

impl Icon {
    pub fn path(self) -> SharedString {
        format!("{PREFIX}{self:?}{SUFFIX}").into()
    }

    fn svg(self) -> String {
        match self {
            Self::Logo => format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="22.03 23.84 512 512"><g fill="black">{LOGO}</g></svg>"#
            ),
            Self::Arc => r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120"><path d="M60 1.5A58.5 58.5 0 0 1 118.5 60" fill="none" stroke="black" stroke-width="2" stroke-linecap="round"/></svg>"#.to_owned(),
            Self::WindowMinimize | Self::WindowMaximize | Self::WindowRestore | Self::WindowClose => format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" fill="none" stroke="black" stroke-width="1">{}</svg>"#,
                self.body()
            ),
            other => format!(
                r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="2" stroke-linecap="round" stroke-linejoin="round">{}</svg>"#,
                other.body()
            ),
        }
    }

    fn body(self) -> &'static str {
        match self {
            Self::Power => r#"<path d="M12 2v10"/><path d="M18.4 6.6a9 9 0 1 1-12.77.04"/>"#,
            Self::Home => {
                r#"<path d="M15 21v-8a1 1 0 0 0-1-1h-4a1 1 0 0 0-1 1v8"/><path d="M3 10a2 2 0 0 1 .709-1.528l7-5.999a2 2 0 0 1 2.582 0l7 5.999A2 2 0 0 1 21 10v9a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/>"#
            }
            Self::Activity => r#"<path d="M22 12h-4l-3 9L9 3l-3 9H2"/>"#,
            Self::Users => {
                r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M22 21v-2a4 4 0 0 0-3-3.87"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/>"#
            }
            Self::UserPlus => {
                r#"<path d="M16 21v-2a4 4 0 0 0-4-4H6a4 4 0 0 0-4 4v2"/><circle cx="9" cy="7" r="4"/><path d="M19 8v6M22 11h-6"/>"#
            }
            Self::Sliders => r#"<path d="M21 4h-7M10 4H3M21 12h-9M8 12H3M21 20h-5M12 20H3M14 2v4M8 10v4M16 18v4"/>"#,
            Self::Globe => {
                r#"<circle cx="12" cy="12" r="10"/><path d="M12 2a14.5 14.5 0 0 0 0 20 14.5 14.5 0 0 0 0-20"/><path d="M2 12h20"/>"#
            }
            Self::Monitor => r#"<rect width="20" height="14" x="2" y="3" rx="2"/><path d="M8 21h8M12 17v4"/>"#,
            Self::Lock => r#"<rect width="18" height="11" x="3" y="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/>"#,
            Self::ChevronRight => r#"<path d="m9 18 6-6-6-6"/>"#,
            Self::ChevronLeft => r#"<path d="m15 18-6-6 6-6"/>"#,
            Self::Shield => {
                r#"<path d="M20 13c0 5-3.5 7.5-7.66 8.95a1 1 0 0 1-.67-.01C7.5 20.5 4 18 4 13V6a1 1 0 0 1 1-1c2 0 4.5-1.2 6.24-2.72a1.17 1.17 0 0 1 1.52 0C14.51 3.81 17 5 19 5a1 1 0 0 1 1 1z"/><path d="m9 12 2 2 4-4"/>"#
            }
            Self::Battery => r#"<rect width="16" height="10" x="2" y="7" rx="2"/><path d="M22 11v2"/>"#,
            Self::Wifi => {
                r#"<path d="M12 20h.01"/><path d="M2 8.82a15 15 0 0 1 20 0"/><path d="M5 12.86a10 10 0 0 1 14 0"/><path d="M8.5 16.43a5 5 0 0 1 7 0"/>"#
            }
            Self::Clock => r#"<circle cx="12" cy="12" r="10"/><path d="M12 6v6l4 2"/>"#,
            Self::Gauge => r#"<path d="m12 14 4-4"/><path d="M3.34 19a10 10 0 1 1 17.32 0"/>"#,
            Self::Down => r#"<path d="M12 5v14"/><path d="m19 12-7 7-7-7"/>"#,
            Self::Up => r#"<path d="m5 12 7-7 7 7"/><path d="M12 19V5"/>"#,
            Self::More => {
                r#"<circle cx="12" cy="12" r="1"/><circle cx="12" cy="5" r="1"/><circle cx="12" cy="19" r="1"/>"#
            }
            Self::Refresh => {
                r#"<path d="M3 12a9 9 0 0 1 9-9 9.75 9.75 0 0 1 6.74 2.74L21 8"/><path d="M21 3v5h-5"/><path d="M21 12a9 9 0 0 1-9 9 9.75 9.75 0 0 1-6.74-2.74L3 16"/><path d="M8 16H3v5"/>"#
            }
            Self::Alert => {
                r#"<path d="m21.73 18-8-14a2 2 0 0 0-3.48 0l-8 14A2 2 0 0 0 4 21h16a2 2 0 0 0 1.73-3"/><path d="M12 9v4M12 17h.01"/>"#
            }
            Self::Info => r#"<circle cx="12" cy="12" r="10"/><path d="M12 16v-4M12 8h.01"/>"#,
            Self::Check => r#"<path d="M20 6 9 17l-5-5"/>"#,
            Self::Coin => {
                r#"<circle cx="8" cy="8" r="6"/><path d="M18.09 10.37A6 6 0 1 1 10.34 18"/><path d="M7 6h1v4"/><path d="m16.71 13.88.7.71-2.82 2.82"/>"#
            }
            Self::Logout => r#"<path d="M9 21H5a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h4"/><path d="m16 17 5-5-5-5M21 12H9"/>"#,
            Self::Update => r#"<path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><path d="m7 10 5 5 5-5M12 15V3"/>"#,
            Self::External => {
                r#"<path d="M15 3h6v6"/><path d="M10 14 21 3"/><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/>"#
            }
            Self::Edit => {
                r#"<path d="M21.17 6.81a1 1 0 0 0-3.99-3.99L3.84 16.17a2 2 0 0 0-.5.83l-1.32 4.35a.5.5 0 0 0 .62.62l4.35-1.32a2 2 0 0 0 .83-.5z"/><path d="m15 5 4 4"/>"#
            }
            Self::Copy => {
                r#"<rect width="14" height="14" x="8" y="8" rx="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/>"#
            }
            Self::Close => r#"<path d="M18 6 6 18M6 6l12 12"/>"#,
            Self::Layers => {
                r#"<path d="M12.83 2.18a2 2 0 0 0-1.66 0L2.6 6.08a1 1 0 0 0 0 1.83l8.58 3.91a2 2 0 0 0 1.66 0l8.58-3.9a1 1 0 0 0 0-1.83z"/><path d="m22 17.65-9.17 4.16a2 2 0 0 1-1.66 0L2 17.65"/><path d="m22 12.65-9.17 4.16a2 2 0 0 1-1.66 0L2 12.65"/>"#
            }
            Self::WindowMinimize => r#"<path d="M0 5.5h10"/>"#,
            Self::WindowMaximize => r#"<rect x="0.5" y="0.5" width="9" height="9" rx="1"/>"#,
            Self::WindowRestore => {
                r#"<rect x="0.5" y="2.5" width="7" height="7" rx="1"/><path d="M2.5 2.5V1.5a1 1 0 0 1 1-1h5a1 1 0 0 1 1 1v5a1 1 0 0 1-1 1h-1"/>"#
            }
            Self::WindowClose => r#"<path d="M0.5 0.5l9 9M9.5 0.5l-9 9"/>"#,
            Self::Logo | Self::Arc => "",
        }
    }
}

const LOGO: &str = r#"<path d="m350.11 130.981 1.739-.039c13.06-.255 33.397 5.07 34.324 20.358.764 12.608 2.317 41.36 1.153 53.037-3.853 38.691-58.429 77.829-89.423 96.482-22.082 13.345-40.219 13.406-58.264 33.168-20.969 22.963 9.51 92.855-34.424 93.426-2.761 1.892-17.283-.19-20.827-1.197-5.052-4.157-10.219-9.29-13.063-14.958-3.496-10.405-3.797-57.505-.517-65.514 20.386-49.786 72.155-75.317 119.513-91.336 37.395-15.851 37.908-45.41 35.321-80.684-1.765-24.06 4.167-33.83 24.468-42.743"/><path d="m380.334 261.127 6.681-6.629.083 99.821c.007 11.338 1.424 49.412-2.223 57.984-7.121 10.273-17.224 17.715-30.482 16.308-44.815-4.758-21.664-55.712-30.142-83.951-2.766-9.209-10.161-16.118-16.557-23.117.403-4.643 16.951-12.164 22.492-16.103a313.6 313.6 0 0 0 50.148-44.313M191.965 130.978l7.451-.031c37.244-.216 31.756 36.258 31.737 61.906l-.12 64.965c-14.463 7.291-29.314 17.976-41.661 28.351-8.779 9.469-12.519 7.73-19.072 20.167l-1.391-.01c.163-20.232-2.397-145.428 1.787-156.57 3.654-9.733 12.325-14.715 21.269-18.778"/>"#;

pub struct Assets;

impl AssetSource for Assets {
    fn load(&self, path: &str) -> anyhow::Result<Option<Cow<'static, [u8]>>> {
        if let Some(flag) = crate::flags::load(path) {
            return Ok(Some(Cow::Borrowed(flag)));
        }

        Ok(ALL
            .iter()
            .find(|icon| icon.path() == path)
            .map(|icon| Cow::Owned(icon.svg().into_bytes())))
    }

    fn list(&self, path: &str) -> anyhow::Result<Vec<SharedString>> {
        Ok(ALL
            .iter()
            .map(|icon| icon.path())
            .filter(|icon| icon.starts_with(path))
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_icon_is_served() {
        for icon in ALL {
            let svg = Assets.load(&icon.path()).unwrap().expect("icon asset");

            assert!(svg.starts_with(b"<svg"), "{icon:?}");
        }
    }
}
