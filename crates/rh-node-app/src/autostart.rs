//! Launch at login for the current user only: `HKCU\...\Run` on Windows, `~/.config/autostart` on Linux.
//! Never system-wide and never with admin rights; off unless the owner turns it on, because a proxy that adds
//! itself to autostart looks like malware.

use anyhow::Context as _;
use auto_launch::{AutoLaunch, AutoLaunchBuilder, LinuxLaunchMode, WindowsEnableMode};

use crate::strings::APP_NAME;

fn launcher() -> anyhow::Result<AutoLaunch> {
    let exe = std::env::current_exe().context("cannot locate the app executable")?;
    // An AppImage runs from a temporary mount; the stable path is the image itself.
    let path = std::env::var("APPIMAGE").unwrap_or_else(|_| exe.to_string_lossy().into_owned());

    AutoLaunchBuilder::new()
        .set_app_name(APP_NAME)
        .set_app_path(&path)
        .set_windows_enable_mode(WindowsEnableMode::CurrentUser)
        .set_linux_launch_mode(LinuxLaunchMode::XdgAutostart)
        .build()
        .context("cannot set up launch at login")
}

pub fn set_enabled(enabled: bool) -> anyhow::Result<()> {
    let launcher = launcher()?;

    if enabled {
        launcher.enable()?;
    } else if launcher.is_enabled().unwrap_or(true) {
        launcher.disable()?;
    }

    Ok(())
}
