//! One app per data directory. Two copies would run two tunnels for the same node and take turns replacing each
//! other, so a second start only asks the running one to show its window, then exits.
//!
//! The running copy holds an exclusive lock on `app.lock` for its whole life (the OS drops it if the process dies)
//! and listens on a loopback port written to `app.port`; the request carries no data.

use std::{
    fs::{self, File, OpenOptions, TryLockError},
    io::{BufRead, BufReader, Read, Write},
    net::{Ipv4Addr, TcpListener, TcpStream},
    path::Path,
    thread,
    time::Duration,
};

use crate::tray::{self, TrayCommand};

const LOCK_FILE: &str = "app.lock";
const PORT_FILE: &str = "app.port";
const SHOW_REQUEST: &str = "show";
const CONNECT_TIMEOUT: Duration = Duration::from_secs(2);
const REQUEST_TIMEOUT: Duration = Duration::from_secs(2);
const MAX_REQUEST_BYTES: u64 = 64;

pub enum Instance {
    /// This process is the app; keep the guard alive until it exits.
    First(Guard),
    /// Another copy is running and was asked to show its window.
    AlreadyRunning,
}

pub struct Guard {
    _lock: File,
}

pub fn claim(data_dir: &Path) -> std::io::Result<Instance> {
    fs::create_dir_all(data_dir)?;

    let lock = OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(data_dir.join(LOCK_FILE))?;

    match lock.try_lock() {
        Ok(()) => {}
        Err(TryLockError::WouldBlock) => {
            if let Err(error) = ask_to_show(data_dir) {
                tracing::warn!(%error, "another copy is running but did not answer");
            }

            return Ok(Instance::AlreadyRunning);
        }
        Err(TryLockError::Error(error)) => return Err(error),
    }

    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;

    fs::write(data_dir.join(PORT_FILE), listener.local_addr()?.port().to_string())?;
    thread::Builder::new()
        .name("single-instance".into())
        .spawn(move || serve(listener))?;

    Ok(Instance::First(Guard { _lock: lock }))
}

fn ask_to_show(data_dir: &Path) -> std::io::Result<()> {
    let port: u16 = fs::read_to_string(data_dir.join(PORT_FILE))?
        .trim()
        .parse()
        .map_err(|_| std::io::Error::other("unreadable port file"))?;
    let mut stream = TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), CONNECT_TIMEOUT)?;

    writeln!(stream, "{SHOW_REQUEST}")
}

fn serve(listener: TcpListener) {
    for stream in listener.incoming().flatten() {
        let mut line = String::new();

        // One client at a time: a local process that connects and stays silent must not block later launches.
        if stream.set_read_timeout(Some(REQUEST_TIMEOUT)).is_err() {
            continue;
        }

        if BufReader::new(stream)
            .take(MAX_REQUEST_BYTES)
            .read_line(&mut line)
            .is_ok()
            && line.trim() == SHOW_REQUEST
        {
            tray::send(TrayCommand::Open);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_claim_on_the_same_directory_is_refused() {
        let dir = std::env::temp_dir().join(format!("rh-node-single-{}", std::process::id()));
        let first = claim(&dir).unwrap();

        assert!(matches!(first, Instance::First(_)));
        assert!(matches!(claim(&dir).unwrap(), Instance::AlreadyRunning));

        drop(first);
        assert!(matches!(claim(&dir).unwrap(), Instance::First(_)));
        let _ = fs::remove_dir_all(&dir);
    }
}
