//! Owns the node's run loop on the tokio runtime; the window only says "on", "off" or "restart".

use std::{future::Future, sync::Arc, time::Duration};

use rh_node_core::{CancellationToken, Node};
use tokio::{runtime::Handle, task::JoinHandle};

/// Long enough for the run loop to save today's counters on quit.
const SHUTDOWN_GRACE: Duration = Duration::from_secs(2);

pub struct NodeController {
    pub node: Arc<Node>,
    runtime: Handle,
    run: Option<(CancellationToken, JoinHandle<()>)>,
}

impl NodeController {
    pub fn new(node: Arc<Node>, runtime: Handle) -> Self {
        Self {
            node,
            runtime,
            run: None,
        }
    }

    /// Starts the run loop unless it is already running; a loop that ended in a terminal state is restarted.
    pub fn start(&mut self) {
        if self.run.as_ref().is_some_and(|(_, task)| !task.is_finished()) {
            return;
        }

        let cancel = CancellationToken::new();
        let node = Arc::clone(&self.node);
        let token = cancel.clone();
        let task = self.runtime.spawn(async move {
            let end = node.run(token).await;

            tracing::info!(state = %end.describe(), "node run loop ended");
        });

        self.run = Some((cancel, task));
    }

    pub fn stop(&mut self) {
        if let Some((cancel, _)) = self.run.take() {
            cancel.cancel();
        }
    }

    pub fn restart(&mut self) {
        self.stop();
        self.start();
    }

    /// Stops the loop and waits briefly so the core can persist its counters.
    pub fn shutdown(&mut self) {
        if let Some((cancel, task)) = self.run.take() {
            cancel.cancel();

            let _ = self.runtime.block_on(tokio::time::timeout(SHUTDOWN_GRACE, task));
        }
    }

    /// Runs a core call on the tokio runtime; the returned handle can be awaited from the GPUI executor.
    pub fn spawn<F, T>(&self, call: impl FnOnce(Arc<Node>) -> F) -> JoinHandle<T>
    where
        F: Future<Output = T> + Send + 'static,
        T: Send + 'static,
    {
        self.runtime.spawn(call(Arc::clone(&self.node)))
    }
}
