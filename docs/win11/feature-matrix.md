# Feature matrix — Win11 1:1 (first pass)

Legend: **KEEP** = Win11 has it; **REMOVE** = not in Win11, delete entry then code; **ADD/ALIGN** = Win11 has it but upstream differs or lacks it; **TBD** = needs real-machine confirmation.

## 1. Keep (Win11 core, from upstream engine)

| Area | Upstream evidence | Notes |
|---|---|---|
| Async directory enumeration, virtualized list | `rf-win` engine; `folder_view/`; bench 100k | Protect; no UI-thread disk work. |
| Tabs (new/close/reorder/duplicate/reopen, drag out) | actions `NewTab`, `CloseTab`, `ReopenClosedTab`, `DuplicateTab`, `CloseOtherTabs`, `CloseTabsToRight/Left`, `tab_split.rs` | Win11 tabs are a single pane; drag-out-to-window is Win11 23H2+. |
| Navigation: back/forward/up/refresh/home, address breadcrumb + edit | `shell_address.rs`, `address_cmd.rs`, actions `GoBack/GoForward/GoUp/GoHome/Refresh/FocusAddress` | Align breadcrumb chevrons/edit behavior. |
| Search box + results page | `quick_search/`, `search_kinds.rs`, `search_pipe.rs` | Win11 uses Windows Search; decide whether to call Windows index vs custom folder scan. Custom disk-wide index (`HyperSearch`) is out. |
| Nav pane: Home, Gallery, Quick Access, This PC, Network, Recycle Bin | `places/`, `sidebar_tree.rs`, `recycle_view.rs`, `network_menu.rs`, `drive_picker.rs` | Win11 24H2 has Home + Gallery; must add Gallery if missing. |
| File views: extra-large/large/medium/small icons, list, details, tiles, content | `folder_view/`, actions `ViewDetails/ViewGrid/ViewList` | Win11 has 8 modes incl. tiles/content; verify each. Remove `ViewCards/ViewPhotos/flip_tiles/f3d` extras. |
| Sort/group/columns, per-folder view memory | `auto_cols.rs`, `prop_cols.rs`, `sort_ext.rs`, `fold_memory.rs` | Keep. |
| Details pane, Preview pane, nav pane toggles | actions `TogglePreview`, `ToggleSidebar`; `preview.rs` | Keep Win11 panes; remove DirectLook overlay/space preview. |
| Command bar | `toolbar_layout.rs`, `command_bar_height` settings | Align button order/states/overflow with Win11. |
| Status bar (items, selected, size) | `statusbar_*` settings | Align Win11 states ("N items", "M items selected", size). |
| File ops: copy/cut/paste/delete/recycle/rename/new folder/new text/undo/conflicts/properties | `ops.rs`, `undo.rs`, `conflict_dialog.rs`, `properties_view.rs`, `recycle_*` | Use upstream engine; match Win11 dialogs/progress. |
| Shell context menu + "Show more options" | `ctx_menu.rs`, `fluent_menu.rs`, `rf-win` shell extensions | Win11 two-stage menu needs work; third-party extensions must appear in stage 2. |
| Drag & drop with Explorer/desktop, drag out | `rf-win` shell | Keep; test both directions. |
| Mica/dark/light/accent, DPI 100–200% | `rf-glass`? `theme.rs`, `design.rs`, settings Appearance* | Keep only Win11 materials (Mica/Acrylic); remove HyperGlass extras. |
| Keyboard: Win11 shortcut table | `actions.rs` (147 actions), keymap | Prune extras; match Win11 exactly (Ctrl+Shift+N, Alt+Up, F2, Shift+Del, etc.). |
| Session/window restore, last window, folder history | `last_window.rs`, `folder_history.rs`, `saveSession` | Keep, align with Win11 "Restore previous folder windows". |
| Network drives: map/disconnect, network browsing | `network_menu.rs`, `network_ask.rs`, actions `MapNetworkDrive`, `DisconnectNetworkDrive` | Keep. |
| OneDrive status column + menu | `rf-win` shell | Needs real machine + OneDrive account. |
| Zip/unzip entry points | `rf-archive` engine + context menu | Keep "Compress/Extract All" shell entries; remove archive-as-folder browsing UI. |
| Recycle Bin page | `recycle_view.rs`, `recycle_settings_view.rs` | Keep page; remove custom recycle settings beyond Win11 behavior. |

## 2. Remove (not in Win11) — by feature → entry points

| Feature | UI actions | Modules / crates | Settings pages/keys |
|---|---|---|---|
| Dock / desktop shell takeover | (dock UI, no Action ids) | `dock/`, `dock_page.rs`, `desktop_page.rs`, `status_center.rs`, `taskbar_preview.rs`, `taskbar_pin.rs`, `app_menu`, `hyperisland`, `rf-shellguard` | `Dock`, `DockLook`, `DockStart`, `DockApps`, `DockTray`, `DockAltTab`, `DockDesktop`; `catch_explorer_windows`, `run_in_background`, `hide_tray_icon`, `dock_*` |
| Dual pane | `ToggleDualPane`, `SwitchPane`, `CopyToOtherPane`, `MoveToOtherPane`, `ComparePanes`, `CompareContents`, `CompareSubfolders`, `SelectCompareDifferences`, `SplitPaneSideBySide`, `SplitPaneStacked`, `CloseActivePane`, `ShowInOtherPane`, `OpenSelectedInOtherPane`, `DrivePickerLeft/Right` | `tab_split.rs`, `compare.rs` | `DualPane`, `split_*` |
| DirectLook (Space quick preview) | `OpenInDirectLook` | `quicklook.rs`, `preview_dock.rs`, `preview_wide.rs`, `preview_histogram.rs`, `rf-launcher` (`directlook.exe`) | `DirectLook`, `DirectLookContent` |
| Archive-as-folder + edit | (archive view actions) | `archive_view.rs`, `archive_edits.rs`, `archive_dialog.rs`, `archive_collision.rs`, `rf-archive` (keep engine for zip menu) | `FilesArchives` (keep only zip/extract basics) |
| Bulk/advanced rename dialog | (rename actions are core; advanced dialog extra) | `bulk_rename.rs`, `multi_rename.rs` | `FilesBehaviour` (rename-related) |
| HyperSearch / disk-wide name index | (search UI extras) | `quick_search/`, `search_pipe.rs`, `search_kinds.rs` | `HyperSearch`, `SearchFiles` |
| Add-on store / plugins / theme market | `OpenIconThemesFolder`? | `addons.rs`, `addons_page.rs`, `addon_look.rs`, `themes_market.rs`, `open_rules_page.rs` | `AddonStore`, `AddonHyperDownload`, `AddonHyperTask`, `AddonInalterm`, `AddonHypersnip`, `AddonHyperdrive` |
| Hyper* tools (download/transfer/task/mouse) | `DownloadFromLink` | `hyperdownload.rs`, `hyperdrive/`, `downloads_view.rs`, `torrent_choice.rs`, `transfer_view.rs`, `hyperdrive.rs`, `hd_history.rs` | `HyperMouse`, Addon* keys, download keys |
| Ferry nearby transfer | (Ferry UI) | `ferry.rs`, `rf-nearby` | `Ferry` |
| Organizer | `OrganizeFolder`, `ToggleAllGroups` | `organizer/` | `Organizer` |
| Shelf | `AddToShelf`, `ToggleShelf` | `shelf_view.rs` | (shelf keys absent) |
| Command palette | `ToggleCommandPalette` | `command_palette.rs`, `quick_commands.rs` | `Toggles` |
| Bookmarks bar | `ToggleBookmarksBar` | `bookmarks_bar.rs`, `bookmarks.rs` | `AppearanceBars` (bookmarks keys) |
| Tags / color labels / aliases | (tag/label UI) | `tags.rs`, `aliases.rs`, `file_age`? | `FilesTags`, `FilesAliases`, `file_type_colors` |
| Git status column | (git column) | `git_ui.rs` | git keys |
| Disk usage / duplicate finder / hash | (tools pages) | `disk_usage.rs`, `disk_dupes.rs`, `hash_panel.rs` | `Tools` (extra tools) |
| FTP/SFTP/cloud aggregator | (cloud/sftp UI) | `sftp_ask.rs`, `ftp_ask.rs`, `cloud_preview.rs` | `Network`? (keep Windows network only) |
| Workspaces/projects/layouts | (workspace UI) | `workspace.rs`, `layouts.rs`, `layout_panel.rs`, `projects.rs`, `projects_view.rs` | `FilesLayout` (extras) |
| Photos/cards/flip/3D views | `ViewPhotos`, `ViewCards` | `photos.rs`, `flip_tiles.rs`, `f3d.rs`, `preview_*` | view mode keys |
| Extra toys: emoji panel, sound tiles, snip, seasonal, donate | (UI) | `emoji_panel/`, `sound_tiles.rs`, `sound_waves.rs`, `snip/`, `seasonal.rs`, `donate.rs`, `whats_new.rs` | `About` extras |
| macOS/Linux surfaces | — | `rf-linux`, `rf-mac`, `xwayland.rs`, `linux_stubs.rs`, macos/ | — |

## 3. Add / align (Win11 has it; upstream missing or different)

| Item | Action |
|---|---|
| Home page (Quick Access/Favorites/Recent, Win11 24H2 layout) | Build/align; upstream has `places/` home candidates. |
| Gallery page (Win11 24H2) | Build if absent; check `places/` and `photos.rs` (photos view is not Gallery). |
| Command bar exact order/states/overflow | Align `toolbar_layout.rs`; needs reference screenshots. |
| Address breadcrumb chevrons and edit-mode suggestions | Align `shell_address.rs`/`suggest.rs` (suggest may be custom; verify). |
| Search options + results page + Windows Search integration | Align search; remove custom index. |
| View menu (8 modes), sort/group menus, column chooser | Align menus/labels. |
| Win11 context menu (compact + Show more options) | Implement two-stage shell menu. |
| Details/Preview pane content and toggles | Align panes. |
| OneDrive column and context entries | Implement/verify on real machine. |
| Folder Options dialog (General/View/Search) | Build dialog; upstream settings pages differ. |
| Tabs: drag out to new window, tab overflow, middle-click close | Verify/fix. |
| Status bar exact text/size formats | Align. |
| Shortcut table exactly Win11 | Prune/remap `keymap` + `settings_keys`. |

## 4. TBD (needs Win11 real machine)

- Win11 build/version baseline (24H2 vs 25H2) and File Explorer version.
- Tabs in File Explorer (23H2+), Gallery (24H2), Home (24H2), "Show more options" behavior.
- OneDrive availability and status icons.
- Third-party shell extensions in the Win11 menu.
- Touch/pen, high contrast, RTL exact behavior.
- Whether Win11 search uses index-only or also live folder scan.
