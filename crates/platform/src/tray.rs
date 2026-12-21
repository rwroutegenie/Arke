//! The notification area icon of the resident Routgenie Explorer (Windows: `windows/tray.rs`): what it can
//! ask of Routgenie Explorer.

/// What the icon or its menu asks for; queued for the UI thread.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayCommand {
    /// Open a new window
    Open,
    /// Switch "Open folders in Routgenie Explorer" (the setting) on or off
    ToggleTakeover,
    /// Quit Routgenie Explorer
    Quit,
    /// Show the update that was found (its notes and Download)
    Update,
}
