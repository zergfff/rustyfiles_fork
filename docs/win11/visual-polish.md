# Visual polish: native assets, sidebar, flash

- Icon sets: `windows_file_explorer_theme`, `explorer_metrics`, `sidebar_windows_icons`,
  `toolbar_windows_icons` are all on. The sidebar, tabs and toolbar use Windows' own shell
  pictures / theme glyphs (`icons::windows_theme_icon_glyph`) instead of the drawn Lucide set
  wherever Windows has one. `explorer_metrics` also switches the interface to Segoe UI and
  Explorer's row heights.
- Navigation pane: the title-bar "sidebar" button is gone in normal windows. Windows 11's File
  Explorer has no such button; the pane is toggled from View > Navigation pane (the clone's
  layout menu / Ctrl+B remains, hidden from the bare title bar). The compact-width tab-actions
  button is kept because it opens the tab menu there.
- Navigation pane defaults: Recycle Bin, Devices and Libraries rows are hidden, as in Explorer's
  default navigation pane; the clone's extra Tags row stays hidden too. Users can still add them
  through the pane's own show/hide list.
- Folder-switch flash: the content transition no longer fades the new listing from fully
  transparent (that left the bare window visible for a frame). It now slides only. While the
  first listing is being read the content surface is painted immediately; the spinner appears
  only after the usual 400 ms slow-source delay.
