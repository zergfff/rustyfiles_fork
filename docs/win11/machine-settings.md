# Machine settings (Win11 defaults)

`win11::apply_machine_settings()` runs from `Settings::load()` after the clone's runtime guards.
It makes a fresh profile open the way this machine's File Explorer is set up, instead of upstream's
own defaults:

| Windows 11 setting | Registry (HKCU\Software\Microsoft\Windows\CurrentVersion\Explorer\Advanced) | Clone field |
| --- | --- | --- |
| Show hidden files | `Hidden`=1 (2 hides) | `show_hidden` |
| Show protected operating-system files | `ShowSuperHidden`=1 | `show_system_files` |
| File name extensions | `HideFileExt`=0 shows; 1/absent hides | `show_extensions` |
| Use check boxes to select items | `AutoCheckSelect`=1 | `show_checkboxes` |
| Show thumbnails instead of icons | `IconsOnly`=1 turns them off | `show_thumbnails` |
| Open File Explorer to | `LaunchTo`=1 This PC, 2/absent Home | `home_as_this_pc` |
| Show recently used files in Home | `ShowRecent`=0 hides them | `home_hidden` (`recent`) |
| Compact view | `UseCompactMode`=1 | `compact_items` |
| Restore previous folder windows | `PersistBrowsers`=1 | `restore_session` |
| Show all folders in the navigation pane | `NavPaneShowAllFolders`=1 | `sidebar_tree` |
| Expand the navigation pane to the open folder | `NavPaneExpandToCurrentFolder`=1 | `sidebar_tree_follow` |
| Show pop-up descriptions | `ShowInfoTip`=1 | `item_hover_details` |
| Shortcut arrows | `ShowTypeOverlay`=0 hides them | `hide_shortcut_arrows` |

Fixed to Explorer's own behaviour, because these are not in the registry the same way:
`windows_file_explorer_theme=true` (Explorer fonts/row heights), `sidebar_windows_icons=true`
(shell file/folder icons), `hide_app_name_in_title=true` (title is the folder's name),
`show_statusbar=true`, theme follows the system (`ThemePref::System`), accent colour comes from
Windows' own accent palette (`rf_win::accent`), delete confirmation is `PermanentOnly` (Explorer's
behaviour), default view is `Adaptive` (Explorer's per-folder types), default sort is Name/A-Z.

Missing values keep Windows' own defaults rather than upstream's: hidden files off, system files
off, extensions hidden, check boxes off, thumbnails on, Home as the start page, compact view off,
previous windows not restored. Navigation-pane and info-tip values are only overridden when the
machine writes them. The clone's own extra Home/sidebar Tags section is always hidden.

The context-menu choice is read from the machine too (classic CLSID key), see
`native-context-menu.md`.

## Limits

- Per-folder view mode/column widths live in Explorer's binary shell bags, not in a readable
  `Advanced` value; they are not imported yet. The clone's own per-folder layouts still win.
- Separate-process behaviour and per-drive letter options have no clone setting yet.
- Settings the clone has no equivalent for (e.g. sync-provider notifications) are left out.

## Verification

- `cargo check -p rf-app` clean; full local `rf-app` suite unchanged (Linux-only Windows-semantics
  failures aside).
- Windows CI: `cargo test --workspace`, release build, portable zip.
- On the Win11 machine: set  Show hidden files / extensions / check boxes / thumbnails / This PC in
  Folder Options, restart the clone, and the folder view and start page must match Explorer.
