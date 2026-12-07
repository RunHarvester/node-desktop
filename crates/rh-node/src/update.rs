//! `rh-node update` and the background updater of `rh-node run`.

use std::sync::atomic::{AtomicBool, Ordering};

use clap::Subcommand;
use rh_node_core::{APP_VERSION, CancellationToken, Node};
use rh_node_update::{
    Platform, ReadyUpdate, UpdateDecision, UpdateHost, UpdateStatus, Updater, UpdaterConfig, Version,
};

#[derive(Subcommand)]
pub enum UpdateAction {
    /// Check the website for a newer signed release.
    Check,
    /// Download, verify and install the newest release now, even when automatic install is off.
    Apply,
}

/// What the updater reads from the node. Settings are re-read at every check, so `install_updates_automatically`
/// changes apply without a restart.
pub struct NodeHost<'a> {
    node: &'a Node,
    gateway_refused: AtomicBool,
    force_install: bool,
}

impl<'a> NodeHost<'a> {
    pub fn new(node: &'a Node) -> Self {
        Self {
            node,
            gateway_refused: AtomicBool::new(false),
            force_install: false,
        }
    }

    pub fn mark_gateway_refused(&self) {
        self.gateway_refused.store(true, Ordering::SeqCst);
    }
}

impl UpdateHost for NodeHost<'_> {
    fn node_id(&self) -> Option<String> {
        self.node.settings().node_id
    }

    fn auto_install(&self) -> bool {
        self.force_install || self.node.settings().install_updates_automatically
    }

    fn open_sessions(&self) -> u64 {
        self.node.stats().active_sessions
    }

    fn gateway_requires_update(&self) -> bool {
        self.gateway_refused.load(Ordering::SeqCst)
    }
}

/// `None` where no artifact exists for this OS and CPU; the node then runs without self-update.
pub fn updater(node: &Node, manifest_url: &str) -> anyhow::Result<Option<Updater>> {
    let Some(platform) = Platform::for_cli() else {
        return Ok(None);
    };
    let mut config = UpdaterConfig::new(node.config().data_dir.clone(), Version::parse(APP_VERSION)?, platform);

    config.manifest_url = manifest_url.to_owned();

    Ok(Some(Updater::new(config)?))
}

/// Resolves when an update may be installed; never resolves without an updater.
pub async fn wait_for_update(
    updater: Option<&Updater>,
    host: &NodeHost<'_>,
    cancel: CancellationToken,
) -> Option<ReadyUpdate> {
    match updater {
        Some(updater) => updater.run(host, cancel).await,
        None => std::future::pending().await,
    }
}

pub async fn log_status(mut status: tokio::sync::watch::Receiver<UpdateStatus>) {
    while status.changed().await.is_ok() {
        let current = status.borrow_and_update().clone();

        match current {
            UpdateStatus::Downloading { .. } | UpdateStatus::Checking | UpdateStatus::Idle => {}
            UpdateStatus::Failed { reason } => tracing::warn!(%reason, "update"),
            other => tracing::info!(status = ?other, "update"),
        }
    }
}

pub async fn execute(node: &Node, action: UpdateAction, manifest_url: &str) -> anyhow::Result<()> {
    let Some(updater) = updater(node, manifest_url)? else {
        anyhow::bail!("self-update is not available for this OS and CPU; download a build from the website");
    };
    let mut host = NodeHost::new(node);

    host.force_install = matches!(action, UpdateAction::Apply);

    let decision = updater.check(&host).await?;

    match (action, decision) {
        (_, UpdateDecision::None) => println!("No update for this computer right now (running {APP_VERSION})."),
        (_, UpdateDecision::Notify(version)) => {
            println!("RunHarvester Node {version} is available. Install it with `rh-node update apply`.");
        }
        (UpdateAction::Check, UpdateDecision::DownloadAndInstallWhenIdle(target)) => println!(
            "RunHarvester Node {} is available. `rh-node run` installs it when no session is open; \
             `rh-node update apply` installs it now.",
            target.version
        ),
        (UpdateAction::Check, UpdateDecision::InstallNow(target)) => println!(
            "RunHarvester Node {} is required: this version is no longer supported. `rh-node run` installs it \
             automatically; `rh-node update apply` installs it now.",
            target.version
        ),
        (
            UpdateAction::Apply,
            UpdateDecision::DownloadAndInstallWhenIdle(target) | UpdateDecision::InstallNow(target),
        ) => {
            println!("Downloading RunHarvester Node {}…", target.version);

            let ready = updater.download(target).await?;

            updater.install(&ready)?;

            match Platform::for_cli() {
                Some(platform) if platform.is_windows() => println!(
                    "The installer for {} is running in the background. Start `rh-node run` again when it finishes.",
                    ready.target.version
                ),
                _ => println!(
                    "Installed {}. Restart `rh-node run` (with systemd: `systemctl --user restart rh-node`).",
                    ready.target.version
                ),
            }
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use rh_node_core::{NodeConfig, SecretBackend, Settings};

    use super::*;

    fn node_with(auto_install: bool, label: &str) -> Node {
        let dir = std::env::temp_dir().join(format!("rh-node-update-host-{label}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);

        Settings {
            install_updates_automatically: auto_install,
            ..Settings::default()
        }
        .save(&dir)
        .unwrap();

        let mut config = NodeConfig::new(dir);

        config.secret_backend = SecretBackend::File;
        Node::new(config).unwrap()
    }

    #[test]
    fn host_follows_the_setting_and_apply_overrides_it() {
        let node = node_with(false, "setting");
        let mut host = NodeHost::new(&node);

        assert!(!host.auto_install());
        assert_eq!(host.open_sessions(), 0);
        assert!(!host.gateway_requires_update());

        host.mark_gateway_refused();
        host.force_install = true;

        assert!(host.auto_install());
        assert!(host.gateway_requires_update());
        assert!(NodeHost::new(&node_with(true, "default")).auto_install());
    }
}
