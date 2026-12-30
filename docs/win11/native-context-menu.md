# Native Windows context menu (P1-native-menu)

The clone now asks Windows for the context menu instead of drawing its own rows:

- `win11::force_settings()` sets `menu.always_classic = true` (and `shift_classic`) on every
  `Settings::load()`, so right-click on files, folders and the background goes through
  `rf_win::ctxmenu::show_native_menu`.
- That path builds the menu with `IContextMenu`/`IContextMenu2`/`IContextMenu3`, sends
  `WM_INITMENUPOPUP`/`WM_DRAWITEM`/`WM_MEASUREITEM` to the shell, and shows it with
  `TrackPopupMenuEx`. Windows therefore supplies the labels, the accelerator keys, the icons
  (`ShellIcon`), the disabled states, the colours and the DPI scaling.
- Commands are invoked through `IContextMenu::InvokeCommand`, i.e. the same verbs Explorer uses;
  shell extensions registered by other programs appear and work as they do in Explorer.

## What "native" means here

Windows 11's default right-click surface is the XAML menu drawn by Explorer itself. Third-party
hosts cannot embed that surface: the public shell API (`IContextMenu`) returns the classic Win32
menu — what Explorer shows under **Show more options** / Shift+F10. The clone now shows exactly
that native menu (native text/icons/colours), not a GPUI imitation. Getting the compact XAML menu
would require being Explorer or shipping a shell extension inside it; that is outside the brief's
"no shell replacement" rule.

## Verification

- `cargo check -p rf-app` clean; full local `rf-app` suite has no new failures (the remaining
  Linux-only Windows-semantics failures are the same as before).
- Windows CI: `cargo test --workspace`, release build, portable zip.
- On a Win11 machine: right-click a file, a folder and empty space; the menu must be Windows' own
  (classic layout with "Show more options" commands), with native icons and theme colours. Shift+
  right-click behaves the same; no rustyfiles-drawn rows should appear.
