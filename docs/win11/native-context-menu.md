# Native Windows context menu (P1-native-menu)

The clone now asks Windows for the context menu instead of drawing its own rows:

- `win11::force_settings()` reads the Windows choice on every `Settings::load()`: the
  `HKCU\Software\Classes\CLSID\{86ca1aa0-34aa-4e8b-a509-50c905bae2a2}\InprocServer32` key means the
  classic menu is set; when it is absent Windows 11's new menu is the default.
  - classic set → `menu.always_classic = true`, right-click goes through
    `rf_win::ctxmenu::show_native_menu` (native Win32 menu).
  - new menu default → `menu.always_classic = false`, the clone shows its Win11-shaped menu. It is
    still fed by the shell: labels, accelerator keys, icons (`ShellIcon`), disabled states and the
    shell's own verbs come from `IContextMenu`/`IExplorerCommand`; only the drawing is GPUI.
- That path builds the menu with `IContextMenu`/`IContextMenu2`/`IContextMenu3`, sends
  `WM_INITMENUPOPUP`/`WM_DRAWITEM`/`WM_MEASUREITEM` to the shell, and shows it with
  `TrackPopupMenuEx`. Windows therefore supplies the labels, the accelerator keys, the icons
  (`ShellIcon`), the disabled states, the colours and the DPI scaling.
- Commands are invoked through `IContextMenu::InvokeCommand`, i.e. the same verbs Explorer uses;
  shell extensions registered by other programs appear and work as they do in Explorer.

## What "native" means here

Windows 11's default right-click surface is the XAML menu drawn by Explorer itself. Third-party
hosts cannot embed that surface: the public shell API (`IContextMenu`) returns the classic Win32
menu — what Explorer shows under **Show more options** / Shift+F10. So:
  - with Windows set to the **classic** menu, the clone shows Windows' own menu, drawn by Windows.
  - with Windows set to the **new** menu, the clone shows its Win11-shaped menu with the shell's
    native labels/icons/verbs; Windows offers no API to host the XAML surface itself. Getting the
    exact XAML menu requires being Explorer or shipping a shell extension inside it, outside the
    brief's "no shell replacement" rule.

## Verification

- `cargo check -p rf-app` clean; full local `rf-app` suite has no new failures (the remaining
  Linux-only Windows-semantics failures are the same as before).
- Windows CI: `cargo test --workspace`, release build, portable zip.
- On a Win11 machine: right-click a file, a folder and empty space; the menu must be Windows' own
  (classic layout with "Show more options" commands), with native icons and theme colours. Shift+
  right-click behaves the same; no rustyfiles-drawn rows should appear.
