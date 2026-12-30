# P1-a — entry removal (first pass)

Branch `win11/p1-a`, baseline `2b6b5f5b` + docs. Goal: make the clone open as a file manager with the
extra features gone from menus and shortcuts, without touching the engine or the layout.

## Done

- **Shortcuts removed** (25 bindings in `actions.rs`): Ctrl+Enter DirectLook; Ctrl+Alt+D duplicate;
  Shift+F5/F6 other-pane copy/move; Ctrl+Shift+4 cards; Ctrl+Shift+6 photos; Ctrl+Shift+3 columns;
  Ctrl+Shift+B toolbar; Ctrl+Shift+K duplicate tab; Ctrl+Alt+C quoted path; Ctrl+Alt+T theme; Ctrl+Shift+D
  dual pane; Shift+F2 compare; Alt+F1/F2 drive pickers; F6 switch pane; Ctrl+Shift+P and F1 command
  palette; Ctrl+Alt+Shift+R restart; Ctrl+P folder history; Ctrl+Shift+A tab search; Ctrl+G
  quick jump; Ctrl+Shift+S shelf; Ctrl+Shift+G group toggle; Ctrl+Shift+W close pane.
- **Menu preferences forced** in `win11::strict_menu()` for both item and background menus: converter
  (`convert`, `convert_ring`), tags, select submenu, shelf, move-to-folder, disk usage, Git menu,
  RustyTree, Adobe Bridge, print.
- **Context menu blocks gated** with `win11::EXTRAS` (false): dual-pane rows, duplicate/lockers/permanent
  delete, "folder with selection", flatten folder, open in other pane, HyperDownload link row, Ferry
  send, bulk rename, search-index exclusion, organizer rules.
- **View menu**: cards, photos and columns rows removed (`layout_items`); their shortcuts gone.
- **Command palette / shortcut list**: 39 command entries removed from `command_palette.rs` (dual pane family, compare, drive pickers, DirectLook, command palette itself, shelf/bookmarks, cards/photos/columns, organize, theme, quick jump, tab search, folder history, aliases, single-click/compact/always-on-top, rotate).
- **Command bar**: all "extra" toolbar buttons (dual, shelf, organize, select*) suppressed; the command
  palette button and the everywhere-search globe in the address bar hidden.
- **Workspace menu**: tags submenu and sidebar disk-usage row suppressed.
- **Tests updated** for the four shortcut-filter expectations that named the removed bindings.

## Deliberately not in this batch (cleanup tasks)

1. Tab menu still lists duplicate tab, pin/rename tab, dual pane, save session (P1-c with dual pane).
2. Sidebar still lists folder groups, drive-place add/remove, aliases, "Aramada dizine alma" (P1-c/P1-f).
3. Settings pages still expose Dock/Add-ons/Hyper*/Ferry/DualPane/DirectLook keys (P1-b).
4. Dock, desktop, status center, command palette, shelf view, converter ring, organizer, Ferry and
   Hyper* code still compiled; only their entries are gone (P1-c/P1-e).
5. Win11 view modes are incomplete: upstream has details/list/grid; tiles and content modes come in
   stage 2; icon-size rows in stage 2.
6. Rotate-image rows, shortcut creation, "run as administrator" stay: they are Windows shell verbs,
   re-checked against Win11 in stage 3/4.

## Verification for this batch

- `cargo check -p rf-app` clean (Linux, local).
- Windows CI: `cargo test --workspace` + portable zip.
- Manual: open menus, shortcut list, command bar; assert no row/shortcut from the removed list is
  reachable; performance unchanged (no engine edits).
