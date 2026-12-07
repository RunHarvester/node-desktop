use std::{io::Write, process::ExitCode};

use rh_node_core::{CancellationToken, Node, NodeConfig, NodeState};

use crate::{Command, limits, update};

/// `run` stopped in a state only the owner can resolve (signed out, revoked, update, replaced). The systemd unit in
/// docs/HEADLESS.md lists it in `RestartPreventExitStatus` so such a node does not restart in a loop.
const EXIT_NEEDS_OWNER: u8 = 3;
/// How long `run` waits for the release the gateway requires before giving the problem to the owner.
const UPDATE_REQUIRED_WAIT: std::time::Duration = std::time::Duration::from_secs(15 * 60);

const BYTES_PER_MEGABYTE: f64 = 1_000_000.0;

pub async fn execute(command: Command, config: NodeConfig, update_url: &str) -> anyhow::Result<ExitCode> {
    let node = Node::new(config)?;

    match command {
        Command::Login { manual } => login(&node, manual).await?,
        Command::Run => return run(node, update_url).await,
        Command::Status => status(&node)?,
        Command::Logout => {
            node.sign_out().await?;
            println!("Signed out. The refresh token and device key were removed from this computer.");
        }
        Command::Limits { action } => limits::execute(&node, action)?,
        Command::Update { action } => update::execute(&node, action, update_url).await?,
    }

    Ok(ExitCode::SUCCESS)
}

async fn login(node: &Node, manual: bool) -> anyhow::Result<()> {
    if manual {
        let request = node.manual_sign_in();

        println!(
            "Open this link in any browser, sign in and approve:\n\n  {}\n",
            request.url
        );
        print!("Paste the code shown on the page: ");
        std::io::stdout().flush()?;

        let mut code = String::new();

        std::io::stdin().read_line(&mut code)?;
        node.finish_sign_in(&request, &code).await?;
    } else {
        node.sign_in_with_browser(|url| {
            println!("Your browser should open the sign-in page. If it does not, open:\n\n  {url}\n");
            println!("No browser on this machine? Cancel and run `rh-node login --manual`.");
        })
        .await?;
    }

    println!("Signed in; this computer is registered as a node. Start it with `rh-node run`.");

    Ok(())
}

async fn run(node: Node, update_url: &str) -> anyhow::Result<ExitCode> {
    if !node.is_signed_in()? {
        eprintln!("Not signed in. Run `rh-node login` (or `rh-node login --manual` on a headless machine) first.");
        return Ok(ExitCode::from(EXIT_NEEDS_OWNER));
    }

    let cancel = CancellationToken::new();
    // The node stops for an update without stopping the updater that is about to install it.
    let node_cancel = cancel.child_token();
    let mut states = node.subscribe_state();
    let updater = update::updater(&node, update_url)?;
    let host = update::NodeHost::new(&node);

    tokio::spawn(stop_on_signal(cancel.clone()));
    tokio::spawn(async move {
        loop {
            tracing::info!(state = %states.borrow_and_update().describe(), "node state");

            if states.changed().await.is_err() {
                break;
            }
        }
    });

    match &updater {
        Some(updater) => {
            tokio::spawn(update::log_status(updater.subscribe()));
        }
        None => tracing::info!("self-update is not available for this OS and CPU"),
    }

    let node_run = node.run(node_cancel.clone());
    let update_run = update::wait_for_update(updater.as_ref(), &host, cancel.clone());

    tokio::pin!(node_run, update_run);

    let (end, ready) = tokio::select! {
        end = &mut node_run => match &updater {
            Some(updater) if end == NodeState::UpdateRequired && !cancel.is_cancelled() => {
                tracing::warn!("the gateway requires a newer version; installing it now (Ctrl-C to stop)");
                host.mark_gateway_refused();
                updater.check_now();

                // Without a newer release in the manifest the updater would wait forever while the node is down.
                let ready = tokio::select! {
                    ready = tokio::time::timeout(UPDATE_REQUIRED_WAIT, &mut update_run) => ready.unwrap_or_else(|_| {
                        tracing::warn!("no installable update was found for the version the gateway requires");
                        None
                    }),
                    _ = cancel.cancelled() => None,
                };

                (end, ready)
            }
            _ => (end, None),
        },
        ready = &mut update_run => {
            node_cancel.cancel();
            (node_run.await, ready)
        }
    };

    if let (Some(ready), Some(updater)) = (ready, &updater) {
        // Exit 1 would make systemd restart into the same failing install; the owner has to look at it.
        if let Err(error) = updater.install(&ready) {
            tracing::error!(%error, version = %ready.target.version, "could not install the update");
            return Ok(ExitCode::from(EXIT_NEEDS_OWNER));
        }

        if cancel.is_cancelled() {
            tracing::info!(version = %ready.target.version, "update installed; stopped as asked");
            return Ok(ExitCode::SUCCESS);
        }

        if cfg!(windows) {
            tracing::info!(version = %ready.target.version, "installer started; run `rh-node run` again when it finishes");
        } else {
            tracing::info!(version = %ready.target.version, "update installed; restarting");
        }

        rh_node_update::restart()?;
    }

    if cancel.is_cancelled() {
        tracing::info!("stopped");
        return Ok(ExitCode::SUCCESS);
    }

    tracing::warn!(state = %end.describe(), "node stopped; it needs your action");

    if matches!(end, NodeState::SignedOut | NodeState::AccessRevoked) {
        eprintln!("Sign in again with `rh-node login`, then start `rh-node run`.");
    }

    Ok(ExitCode::from(EXIT_NEEDS_OWNER))
}

async fn stop_on_signal(cancel: CancellationToken) {
    #[cfg(unix)]
    {
        use tokio::signal::unix::{SignalKind, signal};

        match signal(SignalKind::terminate()) {
            Ok(mut terminate) => {
                tokio::select! {
                    _ = tokio::signal::ctrl_c() => {}
                    _ = terminate.recv() => {}
                }
            }
            Err(_) => {
                let _ = tokio::signal::ctrl_c().await;
            }
        }
    }

    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;

    cancel.cancel();
}

fn status(node: &Node) -> anyhow::Result<()> {
    let settings = node.settings();
    let stats = node.stats();
    let megabytes = |bytes: u64| bytes as f64 / BYTES_PER_MEGABYTE;

    println!("Signed in:     {}", if node.is_signed_in()? { "yes" } else { "no" });
    println!(
        "Node id:       {}",
        settings.node_id.as_deref().unwrap_or("not registered")
    );
    println!(
        "Node name:     {}",
        settings.node_name.as_deref().unwrap_or("computer name")
    );
    println!("Secrets:       {}", node.secret_store());
    println!("Data dir:      {}", node.config().data_dir.display());
    println!(
        "Today:         {:.1} MB up, {:.1} MB down, {} sessions",
        megabytes(stats.bytes_today_up),
        megabytes(stats.bytes_today_down),
        stats.sessions_today
    );
    println!("Limits:");
    limits::print(&settings.limits);

    Ok(())
}
