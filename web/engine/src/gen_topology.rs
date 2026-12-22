//! `gen-topology`, plus the report writer the other commands borrow from it.
//!
//! The terminal writes a report through a temporary file named after its
//! process. A tab has one program and no process id, so here a report is
//! written straight to the page's in-memory file system.
#[path = "topology_command.rs"]
mod command;

pub(crate) use command::run;

pub(crate) fn write_report(path: &std::path::Path, bytes: &[u8]) -> std::io::Result<()> {
    std::fs::write(path, bytes)
}
