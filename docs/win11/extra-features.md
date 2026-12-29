# Extra features & entry points — first inventory

Everything below is **out of scope for the Win11 clone** and must lose its UI entry first, then its code. Entry types: action id (keyboard/menu), settings page, module, background service/process.

## Settings pages to drop (from `crates/rf-app/src/settings_spec.rs`)

Dock, DockLook, DockStart, DockApps, DockTray, DockAltTab, DockDesktop, DualPane, DirectLook, DirectLookContent, HyperSearch, AddonStore, AddonHyperDownload, AddonHyperTask, AddonInalterm, AddonHypersnip, AddonHyperdrive, Ferry, Organizer, FilesTags, FilesAliases, AppearanceDecorations (check), Tools (extra tools only), Diagnostics (keep internal logs? Win11 has none — hide).

Keep-but-slim: AppearanceGlass (Mica/Acrylic only; drop hg_* HyperGlass keys), AppearanceBars (no bookmarks bar), AppearanceHome (Win11 Home), AppearanceSidebar (Win11 nav pane), FilesView/FilesLayout/FilesBehaviour/FilesDelete/FilesCopy/FilesArchives/FilesSizes/FilesTypes (Win11 behaviors only), PreviewPane (Win11 pane), SearchFiles (Win11 search), Shortcuts (Win11 keys only), Mouse (Win11 basics), Performance (keep minimal), Permissions, Updates, Backup, Language, About, Help.

## Actions to remove (from `crates/rf-app/src/actions.rs`, 147 total)

Dual pane: ToggleDualPane, SwitchPane, FocusNextPane, FocusPrevPane, CopyToOtherPane, MoveToOtherPane, ComparePanes, CompareContents, CompareSubfolders, SelectCompareDifferences, SplitPaneSideBySide, SplitPaneStacked, CloseActivePane, ShowInOtherPane, OpenSelectedInOtherPane, DrivePickerLeft, DrivePickerRight.

DirectLook/preview extras: OpenInDirectLook.

Custom search index: (actions in quick_search / command palette flows) ToggleCommandPalette, QuickJump (verify Win11 has no command palette), SearchTabs (Win11 has tab search? verify), SearchFolderHistory (verify).

Shelf / bookmarks: AddToShelf, ToggleShelf, ToggleBookmarksBar.

Not in Win11: ViewPhotos, ViewCards, OrganizeFolder, ToggleAllGroups, DuplicateItems (Win11 has no duplicate command; copy-paste covers it), DownloadFromLink, OpenInIde, CopyPathQuoted (verify), ToggleCompactOverlay, ToggleAlwaysOnTop, ToggleSingleClick (Win11 has single-click option in Folder Options — keep behavior, not action), RotateRight/Left (Win11 Photos app, not Explorer), ToggleToolbar (Win11 command bar is fixed; verify), RestartApp, SaveSession (Win11 restores automatically; verify), MapNetworkDrive keep, DisconnectNetworkDrive keep.

Keep Win11 set: navigation (GoBack, BackspaceBack, GoForward, LeaveTree, GoUp, GoHome, Refresh), selection/movement (SelectNext.., Extend.., PageUp/Down, SelectAll, InvertSelection, ToggleSelection, ClearSelection), tabs (NewTab, CloseTab, NextTab, PrevTab, ReopenClosedTab, DuplicateTab?, CloseOtherTabs, CloseTabsToRight/Left, SelectTab1–9, NextRecentTab/PrevRecentTab verify), address/search focus, open (OpenSelected, OpenWith, Properties, OpenTerminal? Win11 has "Open in Terminal" in menu on Win11 — keep), file ops (CopyItems, CutItems, PasteItems, PasteIntoSelected, PasteShortcut, DeleteItems, DeletePermanently, RenameItem, NewFolder, NewTextFile, Undo, Redo), views (ViewDetails, ViewGrid, ViewList, TogglePreview, ToggleSidebar), CopyPath/CopyName/CopyNameWithoutExtension (Win11 context menu has Copy path — verify), ShowContextMenu, NewWindow, ZoomIn/ZoomOut, ToggleHidden, ToggleFullscreen, ToggleTheme (Win11 follows system; action optional), Sort* (menu-driven), ToggleFilter (Win11 search filter? verify).

## Modules to delete (after entry removal)

UI: `dock/`, `dock_page.rs`, `desktop_page.rs`, `status_center.rs`, `taskbar_preview.rs`, `taskbar_pin.rs`, `preview_dock.rs`, `preview_wide.rs`, `preview_histogram.rs`, `quicklook.rs`, `archive_view.rs`, `archive_edits.rs`, `archive_dialog.rs`, `archive_collision.rs`, `bulk_rename.rs`, `multi_rename.rs`, `quick_search/`, `quick_search.rs`, `search_pipe.rs`, `search_kinds.rs`, `addons.rs`, `addons_page.rs`, `addon_look.rs`, `themes_market.rs`, `open_rules_page.rs`, `hyperdownload.rs`, `hyperdrive/`, `hyperdrive.rs`, `hd_history.rs`, `downloads_view.rs`, `torrent_choice.rs`, `transfer_view.rs` (keep copy/move progress UI separately — verify), `ferry.rs`, `organizer/`, `shelf_view.rs`, `command_palette.rs`, `quick_commands.rs`, `bookmarks_bar.rs`, `bookmarks.rs`, `tags.rs`, `aliases.rs`, `git_ui.rs`, `disk_usage.rs`, `disk_dupes.rs`, `hash_panel.rs`, `sftp_ask.rs`, `ftp_ask.rs`, `cloud_preview.rs`, `workspace.rs`, `layouts.rs`, `layout_panel.rs`, `projects.rs`, `projects_view.rs`, `photos.rs`, `flip_tiles.rs`, `f3d.rs`, `emoji_panel/`, `sound_tiles.rs`, `sound_waves.rs`, `snip/`, `seasonal.rs`, `donate.rs`, `whats_new.rs`, `keymap_editor.rs` (Win11 has no keymap editor — remove), `hotkey_field.rs`, `usb_hotkey.rs`.

Shared/nearby: `rf-nearby` (Ferry), `rf-launcher`/`directlook.exe`, `rf-shellguard` (dock taskbar restore), much of `rf-elevate` (admin helper for extras; keep only if a Win11 behavior needs elevation).

Background services/processes: tray icon + run-in-background + start-with-Windows (`WindowsStartup`), USB hotkey daemon, taskbar pin/preview, shellguard watcher, update splash (`update_splash.rs`), `fast_start.rs` (verify; Win11 has startup boost? no), `launch_prefetch.rs`, `restart_windows.rs`.

## Settings keys (649 total) — removal targets by group

Dock: dock_opaque, dock_opacity, dock_adaptive_tone, dock_icon_shadow, dock_performance, dock_* (~284 hits in spec).
HyperGlass: hg_frost, hg_tint, hg_refraction, hg_saturation, hg_surface, hg_flat_maximized, hg_freeze_behind, liquid.rs, glass_preset.rs, cursor_blur.rs (Win11 has no glass refraction cursor blur).
Addons/Hyper*: addon keys, hyperdownload keys, torch/下载 keys.
Bookmarks bar keys.
Tags/aliases keys.
Dual pane/split keys.
Organizer keys.
Ferry keys.
Git keys.
Photos/flip/f3d keys.

## Win11-only additions (reverse direction)

See `feature-matrix.md` section 3: Home, Gallery, command bar order, address suggestions, Win11 search integration, two-stage context menu, Folder Options dialog, details/preview panes, OneDrive column, tab drag-out, status bar, exact shortcuts.
