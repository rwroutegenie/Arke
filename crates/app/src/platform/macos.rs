//! macOS's glue: what is ported so far ([`shell`]), over the stand-ins of `unported.rs` for
//! everything else, under the same names. As more is ported, the stand-ins taken from there give
//! way to modules of macOS's own, as Linux's port did.

mod file_ops;
mod menu;
pub(crate) mod shell;
pub(crate) mod sys;
pub(crate) mod takeover;
mod trash;
pub(crate) mod tray;

pub(crate) use super::unported::{Extraction, SharedTexture, VirtualDrop, http};
pub(crate) use shell::SystemShell;
