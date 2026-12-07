//! `rh-node`: sign in, run headless, inspect and set limits. See docs/HEADLESS.md.

mod commands;
mod limits;
mod update;

use std::{path::PathBuf, process::ExitCode};

use clap::{Parser, Subcommand, ValueEnum};
use rh_node_core::{
    NodeConfig, SecretBackend,
    config::{DEFAULT_API_URL, DEFAULT_SITE_URL},
};

#[derive(Parser)]
#[command(
    name = "rh-node",
    version,
    about = "RunHarvester Node: carry your RunHarvester scrapes through this computer."
)]
struct Cli {
    #[arg(long, global = true, env = "RH_NODE_API_URL", default_value = DEFAULT_API_URL)]
    api_url: String,

    #[arg(long, global = true, env = "RH_NODE_SITE_URL", default_value = DEFAULT_SITE_URL)]
    site_url: String,

    /// Settings, today's counters and the fallback secret file. Defaults to the per-user data directory.
    #[arg(long, global = true, env = "RH_NODE_DATA_DIR")]
    data_dir: Option<PathBuf>,

    /// `file` keeps secrets in an owner-only file in the data directory instead of the OS keychain.
    #[arg(long, global = true, env = "RH_NODE_SECRET_STORE", value_enum, default_value_t = SecretStoreArg::Auto)]
    secret_store: SecretStoreArg,

    /// Signed release manifest checked by `run` and `update`; its signature is at the same URL plus `.sig`.
    #[arg(long, global = true, env = "RH_NODE_UPDATE_MANIFEST_URL", default_value = rh_node_update::DEFAULT_MANIFEST_URL)]
    update_manifest_url: String,

    #[command(subcommand)]
    command: Command,
}

#[derive(Clone, Copy, ValueEnum)]
enum SecretStoreArg {
    Auto,
    File,
}

#[derive(Subcommand)]
enum Command {
    /// Sign in with your RunHarvester account and register this computer as a node.
    Login {
        /// For machines without a browser: open the printed link anywhere and paste the code shown.
        #[arg(long)]
        manual: bool,
    },
    /// Run the node in the foreground until Ctrl-C (or SIGTERM).
    Run,
    /// Show sign-in, node and today's traffic.
    Status,
    /// Revoke the sign-in and wipe the refresh token and device key from this computer.
    Logout,
    /// Show or change the limits you set for this node.
    Limits {
        #[command(subcommand)]
        action: limits::LimitsAction,
    },
    /// Check for or install a newer signed release from the website.
    Update {
        #[command(subcommand)]
        action: update::UpdateAction,
    },
}

impl Cli {
    fn config(&self) -> anyhow::Result<NodeConfig> {
        let data_dir = match &self.data_dir {
            Some(dir) => dir.clone(),
            None => NodeConfig::default_data_dir()?,
        };

        Ok(NodeConfig {
            api_url: self.api_url.clone(),
            site_url: self.site_url.clone(),
            data_dir,
            secret_backend: match self.secret_store {
                SecretStoreArg::Auto => SecretBackend::Auto,
                SecretStoreArg::File => SecretBackend::File,
            },
        })
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let cli = Cli::parse();

    rh_node_core::logging::init_tracing();

    let result = match cli.config() {
        Ok(config) => commands::execute(cli.command, config, &cli.update_manifest_url).await,
        Err(error) => Err(error),
    };

    match result {
        Ok(code) => code,
        Err(error) => {
            eprintln!("error: {error:#}");
            ExitCode::FAILURE
        }
    }
}
