//! Win11-clone switches.
//!
//! The upstream tree keeps every feature for now; this batch hides the ones Windows 11's File
//! Explorer does not have, so the first clone build shows a File Explorer and nothing else. Code
//! deletion follows in the slimming batches (P1-c...P1-h); every `EXTRAS` gate marks one.

use crate::settings::MenuPrefs;

/// We are building the Win11 clone (not upstream).
pub(crate) const WIN11: bool = true;

/// Out-of-scope features still reachable in upstream. Keep `false`: a `true` here brings a
/// feature back (Dock, Hyper*, Ferry, dual pane, shelf, converter, tags, ...).
pub(crate) const EXTRAS: bool = false;

/// Menu preferences forced for the clone: the context menu must not grow the upstream rows
/// (convert, tags, select, shelf, move-to, disk usage, git, RustyTree, Adobe Bridge).
pub(crate) fn strict_menu(p: &mut MenuPrefs) {
    if !WIN11 {
        return;
    }
    p.convert = false;
    p.convert_ring = false;
    p.tags = false;
    p.select = false;
    p.shelf = false;
    p.move_to = false;
    p.disk_usage = false;
    p.git_menu = false;
    p.rustytree = false;
    p.open_in_bridge = false;
    p.print = false;
}

/// Settings pages Windows 11's File Explorer does not have. The categories with no visible
/// page left (Dock and desktop, Add-ons) drop out of the list by themselves.
pub(crate) fn settings_hidden(sub: crate::settings_nav::Sub) -> bool {
    use crate::settings_nav::Sub;
    WIN11 && matches!(
        sub,
        Sub::DockGeneral | Sub::DockLook | Sub::DockLeft | Sub::DockMiddle | Sub::DockRight
            | Sub::DockAltTab | Sub::Desktop
            | Sub::Addons | Sub::AddonHyperDownload | Sub::AddonHyperTask | Sub::AddonInalterm
            | Sub::AddonHypersnip | Sub::AddonHyperdrive | Sub::Ferry | Sub::Organizer
            | Sub::TwinPane | Sub::Tags | Sub::Aliases
            | Sub::HyperMouse | Sub::HyperSearch | Sub::GeneralSeasonal
    )
}
