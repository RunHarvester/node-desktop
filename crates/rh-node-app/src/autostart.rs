//! Launch at login for the current user only: `HKCU\...\Run` on Windows, `~/.config/autostart` on Linux, and the
//! package's `windows.startupTask` in the Microsoft Store build (a packaged app's registry writes are virtualized, so
//! a Run entry from inside the package would never be seen by Windows).
//! Never system-wide and never with admin rights; off unless the owner turns it on, because a proxy that adds
//! itself to autostart looks like malware.

use anyhow::Context as _;
#[cfg(not(all(windows, feature = "store")))]
use auto_launch::{AutoLaunch, AutoLaunchBuilder, LinuxLaunchMode, WindowsEnableMode};

#[cfg(not(all(windows, feature = "store")))]
use crate::strings::APP_NAME;

#[cfg(not(all(windows, feature = "store")))]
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

#[cfg(all(windows, feature = "store"))]
pub fn set_enabled(enabled: bool) -> anyhow::Result<()> {
    use windows::{ApplicationModel::StartupTask, ApplicationModel::StartupTaskState, core::h};

    // TaskId of the uap5:StartupTask in packaging/windows/msix/AppxManifest.xml.
    let task = StartupTask::GetAsync(h!("RunHarvesterNodeStartup"))?
        .join()
        .context("startup task not found")?;

    if !enabled {
        task.Disable()?;
        return Ok(());
    }

    match task.RequestEnableAsync()?.join()? {
        StartupTaskState::Enabled | StartupTaskState::EnabledByPolicy => Ok(()),
        StartupTaskState::DisabledByUser => {
            anyhow::bail!("launch at login was turned off in Task Manager > Startup apps; turn it on there")
        }
        state => anyhow::bail!("Windows refused launch at login ({state:?})"),
    }
}

#[cfg(not(all(windows, feature = "store")))]
pub fn set_enabled(enabled: bool) -> anyhow::Result<()> {
    let launcher = launcher()?;

    if enabled {
        launcher.enable()?;
    } else if launcher.is_enabled().unwrap_or(true) {
        launcher.disable()?;
    }

    Ok(())
}
