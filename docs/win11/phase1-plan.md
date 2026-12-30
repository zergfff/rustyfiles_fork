# Phase 1 — slimming plan (entry removal → code deletion)

Goal: open the app and see only what Windows 11 File Explorer has. Every batch must compile on Windows CI, produce a portable zip, and keep performance within the acceptance in `perf-baseline.md`.

## Order (each batch = one PR-sized change, merged after a green CI run)

1. **P1-a — Menus/actions/shortcuts (no code deletion).** Remove action bindings, menu entries, keybindings, context-menu items for out-of-scope features (list in `extra-features.md`). Ui only; no engine changes. Verify no orphan actions remain reachable. **Status: first pass on `win11/p1-a`** — 25 shortcuts removed, item/background menus gated by `win11::strict_menu` + `win11::EXTRAS`, cards/photos/columns view rows and command-palette/everywhere-search buttons gone; tab menu, sidebar extras and settings pages follow in P1-b/P1-c. See `p1a-entry-removal.md`.
2. **P1-b — Settings surface.** Hide/replace settings pages: drop Dock*, DualPane, DirectLook*, HyperSearch, Addon*, Ferry, Organizer, FilesTags, FilesAliases; slim AppearanceGlass to Mica/Acrylic, AppearanceBars (no bookmarks), Tools/Diagnostics. Keep migration of removed keys to defaults.
3. **P1-c — Shell takeover / dock.** Remove `dock/`, `dock_page.rs`, `desktop_page.rs`, `status_center.rs`, `taskbar_*`, `rf-shellguard` from the Windows product build, tray/run-in-background/startup entries, app menu, HyperIsland, control centre. Check `rf-win` for shared APIs used by the main window; only prune dock-only code.
4. **P1-d — Panes/preview extras.** Remove dual pane (`tab_split.rs`, compare), DirectLook/quicklook/preview-dock/wide/histogram, `rf-launcher`/directlook.exe. Keep Win11 preview pane (`preview.rs` core) and details pane.
5. **P1-e — Add-ons & Hyper tools.** Remove `addons*`, `themes_market`, `open_rules_page`, `hyperdownload`, `hyperdrive/`, `downloads_view`, `torrent_choice`, transfer-view extras (keep copy/move progress if same module), settings pages. Remove `rf-elevate` unless a Win11 behavior needs it.
6. **P1-f — Content extras.** Remove archive-as-folder UI/edit/collision, bulk/multi rename dialogs (keep Win11 batch rename behavior), custom search index (keep Windows Search/folder search), shelf, command palette/quick commands, bookmarks bar, tags/aliases, git column, disk usage/dupes/hash, FTP/SFTP/cloud, workspaces/layouts/projects, photos/cards/flip/3D views, emoji/sound/snip/seasonal/donate/whats-new, keymap editor/hotkey field/USB hotkey.
7. **P1-g — Platform surface.** Remove `rf-linux`/`rf-mac`/`xwayland`/`linux_stubs` from the Windows build path (cfg gates or workspace membership), keep shared crates compiling.
8. **P1-h — Clean pass.** Remaining strings, translations, icons, docs; delete dead dependencies; shrink settings keys from 649 to the Win11 set; verify no dangling references with `cargo check --workspace`/CI.

## Per-batch acceptance

- Windows CI: tests green + portable zip produced.
- Startup, 1k/10k/100k open, scroll: no >10% regression vs previous batch (built-in bench, same machine).
- No extra-feature entry point reachable by menu, shortcut, context menu, settings, tray, startup.
- Binary/zip size and idle memory recorded (expected to drop).

## Risks

- `rf-win` dock/shell code may share shell APIs with the main window; deletion can break context menus or taskbar hooks. Dependency graph before deletion.
- Settings keys have migrations/tests; removing keys needs defaults/migration handling.
- I18n tests require Turkish sources per setting; deleting pages removes text pairs, but new Win11 texts will need Turkish + English pairs.
- Removing `rf-shellguard` must not leave a registry/taskbar hook from earlier runs — provide an uninstall/cleanup step in the portable build.
- Dock removal must not touch Explorer's taskbar by default (brief §10). Verify no startup task is created by the clone.
