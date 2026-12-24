//! rtty's pane: a terminal on its pty, the GPUI view that draws it, and everything under them.

mod borders;
pub mod config;
mod copy;
pub mod editor;
mod glyphs;
mod keys;
pub mod layout;
pub mod links;
pub mod pane;
pub mod progress;
mod prompt;
mod quick;
mod render;
pub mod scheme;
mod search;
mod selection;
mod shell;
mod title;
pub mod tutti;
pub mod view;

use std::fs::OpenOptions;
use std::io::Write;
use std::os::unix::fs::OpenOptionsExt;
use std::path::PathBuf;
use std::sync::OnceLock;

/// The log `note` appends to, once the app names one. rtty's is `rtty.log`, beside the socket: when
/// each rtty started and quit, its panes' lives, and panics with their backtraces. Never what a
/// pane shows or is sent.
pub static LOG: OnceLock<PathBuf> = OnceLock::new();

/// Appends a line to the log, after the local time and this process's pid.
pub fn note(line: &str) {
    let Some(path) = LOG.get() else { return };
    // SAFETY: time and localtime_r only write the struct they are given.
    let tm = unsafe {
        let now = libc::time(std::ptr::null_mut());
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&now, &mut tm);
        tm
    };
    let entry = format!(
        "{}-{:02}-{:02} {:02}:{:02}:{:02} pid {} {line}\n",
        tm.tm_year + 1900,
        tm.tm_mon + 1,
        tm.tm_mday,
        tm.tm_hour,
        tm.tm_min,
        tm.tm_sec,
        std::process::id()
    );
    let file = OpenOptions::new().create(true).append(true).mode(0o600).open(path);
    let _ = file.and_then(|mut file| file.write_all(entry.as_bytes()));
}
