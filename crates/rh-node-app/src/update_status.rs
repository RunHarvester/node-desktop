//! What the self-updater tells the window, and what the window asks of it.

use std::sync::Arc;

use rh_node_core::{APP_VERSION, CancellationToken, Node, NodeState};
use rh_node_update::{
    InstallBlock, Platform, UpdateHost, UpdateStatus as LibraryStatus, Updater, UpdaterConfig, Version,
};
use tokio::{
    runtime::Handle,
    sync::{Notify, mpsc, watch},
};

/// The Microsoft Store build (the `store` feature): the store updates the app, which must not replace itself, so the
/// updater never starts and the window points at the store instead of offering update controls.
pub const STORE_BUILD: bool = cfg!(feature = "store");

/// Pause before trying again after an update failed to install.
const INSTALL_RETRY_DELAY: std::time::Duration = std::time::Duration::from_secs(60 * 60);

#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub enum UpdateStatus {
    #[default]
    Idle,
    Downloading {
        version: String,
        percent: Option<u8>,
    },
    /// Downloaded and verified; installs when the node is idle or on "Restart now".
    Ready {
        version: String,
    },
    Installing {
        version: String,
    },
    /// The last attempt failed; the updater tries again on its next check.
    Failed {
        reason: String,
    },
    /// macOS: the update is downloaded but the app may not replace itself where it sits; the owner fixes that.
    Blocked(InstallBlock),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UpdateCommand {
    RestartNow,
    CheckNow,
}

pub struct UpdateChannels {
    pub status: watch::Receiver<UpdateStatus>,
    pub commands: mpsc::UnboundedSender<UpdateCommand>,
}

/// Wires `rh-node-update` into the window: maps its status for the views and installs a ready update when the node
/// has no open sessions, or at once on "Restart now" or a mandatory version. A gateway that refuses this version
/// triggers a check right away instead of waiting for the periodic one.
pub fn start_updater(runtime: &Handle, node: Arc<Node>) -> UpdateChannels {
    let (status_tx, status) = watch::channel(UpdateStatus::Idle);
    let (commands, mut command_rx) = mpsc::unbounded_channel();

    if STORE_BUILD {
        tracing::info!("updates are delivered by the store");
        return UpdateChannels { status, commands };
    }

    let updater = match desktop_updater(&node) {
        Ok(Some(updater)) => Arc::new(updater),
        Ok(None) => {
            tracing::info!("self-update is not available for this OS and CPU");
            return UpdateChannels { status, commands };
        }
        Err(error) => {
            tracing::warn!(%error, "self-update is disabled");
            return UpdateChannels { status, commands };
        }
    };

    let mut library_status = updater.subscribe();

    runtime.spawn(async move {
        while library_status.changed().await.is_ok() {
            let mapped = map_status(&library_status.borrow_and_update());

            if status_tx.send(mapped).is_err() {
                break;
            }
        }
    });

    let required_updater = Arc::clone(&updater);
    let mut node_state = node.subscribe_state();

    runtime.spawn(async move {
        while node_state.changed().await.is_ok() {
            let required = matches!(*node_state.borrow_and_update(), NodeState::UpdateRequired);

            if required {
                required_updater.check_now();
            }
        }
    });

    let command_updater = Arc::clone(&updater);
    let check_requested = Arc::new(Notify::new());
    let retry = Arc::clone(&check_requested);

    runtime.spawn(async move {
        while let Some(command) = command_rx.recv().await {
            match command {
                UpdateCommand::RestartNow => command_updater.restart_now(),
                UpdateCommand::CheckNow => {
                    command_updater.check_now();
                    check_requested.notify_waiters();
                }
            }
        }
    });

    runtime.spawn(async move {
        let host = AppHost { node };

        let ready = loop {
            let Some(ready) = updater.run(&host, CancellationToken::new()).await else {
                return;
            };

            match updater.install(&ready) {
                Ok(()) => break ready,
                // Keep the updater alive: the banner promises a retry, after the pause or on "Check now".
                Err(error) => {
                    tracing::warn!(%error, "update install failed; staying on the current version");
                    let _ = tokio::time::timeout(INSTALL_RETRY_DELAY, retry.notified()).await;
                }
            }
        };

        tracing::info!(version = %ready.target.version, "update installed; restarting");

        let Err(error) = rh_node_update::restart();

        tracing::warn!(%error, "restart after update failed");
    });

    UpdateChannels { status, commands }
}

fn desktop_updater(node: &Node) -> anyhow::Result<Option<Updater>> {
    let Some(platform) = Platform::for_desktop() else {
        return Ok(None);
    };

    let mut config = UpdaterConfig::new(node.config().data_dir.clone(), Version::parse(APP_VERSION)?, platform);

    config.relaunch_desktop_app = true;

    Ok(Some(Updater::new(config)?))
}

fn map_status(status: &LibraryStatus) -> UpdateStatus {
    match status {
        LibraryStatus::Downloading { version, percent } => UpdateStatus::Downloading {
            version: version.to_string(),
            percent: Some(*percent),
        },
        LibraryStatus::ReadyToInstall { version, .. } | LibraryStatus::UpdateAvailable { version } => {
            UpdateStatus::Ready {
                version: version.to_string(),
            }
        }
        LibraryStatus::Installing { version } => UpdateStatus::Installing {
            version: version.to_string(),
        },
        LibraryStatus::Failed { reason } => UpdateStatus::Failed { reason: reason.clone() },
        LibraryStatus::InstallBlocked { reason } => UpdateStatus::Blocked(*reason),
        LibraryStatus::Idle | LibraryStatus::Checking | LibraryStatus::UpToDate => UpdateStatus::Idle,
    }
}

/// What the updater reads from the running node; settings are re-read at every check.
struct AppHost {
    node: Arc<Node>,
}

impl UpdateHost for AppHost {
    fn node_id(&self) -> Option<String> {
        self.node.settings().node_id
    }

    fn auto_install(&self) -> bool {
        self.node.settings().install_updates_automatically
    }

    fn open_sessions(&self) -> u64 {
        self.node.stats().active_sessions
    }

    fn gateway_requires_update(&self) -> bool {
        matches!(self.node.state(), NodeState::UpdateRequired)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_install_block_keeps_its_kind_for_the_banner() {
        for block in [InstallBlock::MoveToApplications, InstallBlock::BundleNotWritable] {
            assert_eq!(
                map_status(&LibraryStatus::InstallBlocked { reason: block }),
                UpdateStatus::Blocked(block)
            );
        }
    }
}
