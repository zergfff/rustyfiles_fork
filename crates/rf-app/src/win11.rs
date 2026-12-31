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

/// Whether Windows 11 is set to show its new (default) context menu. The classic menu is forced
/// by an empty `InprocServer32` under this CLSID; when the key is absent the new menu is the default.
pub(crate) fn new_context_menu_is_default() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::System::Registry::{RegCloseKey, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ};
        use windows::core::PCWSTR;
        const KEY: &str = r"Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32";
        let w = rf_win::wide::wide(KEY);
        let mut key = HKEY::default();
        let opened = unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(w.as_ptr()), Some(0), KEY_READ, &mut key) };
        if opened.is_ok() {
            unsafe { let _ = RegCloseKey(key); }
            false
        } else {
            true
        }
    }
    #[cfg(not(windows))]
    {
        true
    }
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
            | Sub::WindowsExplorer | Sub::WindowsStartup | Sub::WindowsDialogs
            | Sub::LookWindow | Sub::LookContent
    )
}

/// Runtime guard: the clone never offers shell takeover, whatever an old settings file says.
pub(crate) fn force_settings(s: &mut crate::settings::Settings) {
    if !WIN11 {
        return;
    }
    s.hide_tray_icon = true;
    s.catch_explorer_windows = false;
    s.dock_enabled = false;
    s.desktop_only = false;
    s.shell_win_key = false;
    s.shell_own_switcher = false;
    s.shell_tray_host = false;
    s.shell_hide_taskbar = false;
    s.shell_taskbar_fully_hidden = false;
    s.shell_volume_keys = false;
    s.shell_clip_panel = false;
    s.shell_desktop_cover = false;
    s.browse_archives = false;
    s.archive_remember_passwords = false;
    s.search_index = false;
    s.name_index = false;
    s.quick_search = false;
    s.ferry_enabled = false;
    strict_menu(&mut s.menu);
    // Detail columns Explorer has no equivalent for.
    s.columns.tags = false;
    s.columns.git = false;
    s.columns.sync = false;
    // Folder sizes are not an Explorer column and walk the tree on demand.
    s.calculate_folder_sizes = false;
    s.folder_sizes_button = false;
    s.preview_folder_size_on_request = false;
    s.folder_sizes_on_network = false;
    s.folder_sizes_everything = false;
    s.folder_size_on_hover = false;
    s.show_perf_info = false;
    // Bigger in-memory thumbnail cache: revisiting a folder stays instant (memory is cheap, the file may grow).
    s.thumb_cache_mb = Some(256);
    // Follow the Windows setting: the native classic menu when Windows is set to it, the clone's
    // Win11-shaped menu (native shell labels/icons under the hood) when the new menu is default.
    s.menu.always_classic = !new_context_menu_is_default();
    s.menu.shift_classic = true;
    apply_machine_settings(s);
}

/// Follow the Windows 11 machine's own File Explorer settings, so the clone opens the way the
/// Explorer of this machine is set up (Folder Options, LaunchTo, thumbnails, check boxes, title).
/// Values the machine does not write keep Windows' own default.
pub(crate) fn apply_machine_settings(s: &mut crate::settings::Settings) {
    if !WIN11 { return; }
    s.windows_file_explorer_theme = true;
    s.explorer_metrics = true;
    s.sidebar_windows_icons = true;
    s.sidebar_drive_bars = false;
    s.sidebar_drive_space = false;
    s.sidebar_drive_free = false;
    s.toolbar_windows_icons = true;
    s.hide_app_name_in_title = true;
    s.show_statusbar = true;
    #[cfg(windows)]
    {
        let adv = |name: &str| {
            windows_registry::CURRENT_USER
                .open(rf_core::desktop::virtuals::KEY_ADVANCED)
                .ok()?
                .get_u32(name)
                .ok()
        };
        // Folder Options → View (HKCU\...\Explorer\Advanced), with Explorer's own defaults when absent.
        if let Some(v) = adv("Hidden") {
            s.show_hidden = v == 1;
        } else {
            s.show_hidden = false;
        }
        s.show_system_files = adv("ShowSuperHidden") == Some(1);
        s.show_extensions = adv("HideFileExt") == Some(0);
        s.show_checkboxes = adv("AutoCheckSelect") == Some(1);
        s.show_thumbnails = adv("IconsOnly") != Some(1);
        s.home_as_this_pc = adv("LaunchTo") == Some(1);
        s.compact_items = adv("UseCompactMode") == Some(1);
        s.restore_session = adv("PersistBrowsers") == Some(1);
        if let Some(v) = adv("NavPaneShowAllFolders") {
            s.sidebar_tree = v == 1;
        }
        if let Some(v) = adv("NavPaneExpandToCurrentFolder") {
            s.sidebar_tree_follow = v == 1;
        }
        if let Some(v) = adv("ShowInfoTip") {
            s.item_hover_details = v == 1;
        }
        s.hide_shortcut_arrows = adv("ShowTypeOverlay") == Some(0);
        // Home shows Quick Access (pinned + recent) like Explorer's Home; tags are a clone extra.
        s.home_hidden.retain(|k| k != "tags" && k != "recent");
        s.home_hidden.push("tags".to_string());
        if adv("ShowRecent") == Some(0) {
            s.home_hidden.push("recent".to_string());
        }
    }
    // Windows 11's navigation pane has no Recycle Bin, Devices or Libraries sections; tags are a clone extra.
    s.sidebar_hidden.retain(|k| !["tags", "recycle", "devices", "libraries"].contains(&k.as_str()));
    for key in ["tags", "recycle", "devices", "libraries"] {
        s.sidebar_hidden.push(key.to_string());
    }
}
