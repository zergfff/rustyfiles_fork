# P1-b — settings surface & package (first pass)

Branch `win11/p1-b`, on top of P1-a.

## Done

- `win11::settings_hidden(sub)` hides pages Windows 11's File Explorer does not have:
  - Dock pages (DockGeneral/Look/Left/Middle/Right/AltTab), Desktop
  - Add-ons store and AddonHyperDownload/HyperTask/Inalterm/Hypersnip/Hyperdrive, Ferry, Organizer
  - TwinPane, Tags, Aliases, HyperMouse, HyperSearch, GeneralSeasonal
  - Windows takeover pages (WindowsExplorer/Startup/Dialogs): the whole Windows category drops out
  - DirectLook's pages (LookWindow/LookContent); FilesPreview (the Win11 preview pane) stays
- `settings_nav::on_this_system()` consults it, so the pages disappear from the settings list,
  settings search and page links; categories whose pages all disappear (Dock and desktop, Add-ons)
  drop out of the category list by themselves.
- Tests updated: the category-empty invariant allows the two clone-hidden categories; old
  argument/link assertions keep resolving the hidden pages (direct links still open them, but the
  list no longer offers them); a page-name search test that used HyperMouse was removed.
- `win11::force_settings()` runs on every `Settings::load()` and pins `dock_enabled=false`,
  `catch_explorer_windows=false`, tray hidden and all shell takeover switches (Win key, own switcher,
  tray host, hide taskbar, volume keys, clip panel, desktop cover) off, so an old settings file
  cannot turn the clone into a shell replacement.
- `directlook.exe` and `rustyfiles-shellguard.exe`/`rustyfiles-launcher.exe` are no longer built or
  shipped: no DirectLook process, no taskbar guard for a Dock the clone does not offer. The portable
  zip is now `rustyfiles.exe`, `rustyfiles-elevated.exe`, `rustyfiles_dialog.dll`, `LICENSE`.

## Not in this batch

- Settings categories Look (preview settings incl. DirectLook pages) still shows while LookWindow/
  LookContent remain visible; P1-d removes DirectLook and those pages.
- The underlying Dock/Addons/Hyper/Ferry/Organizer modules and their settings keys still compile.
- Win11 Folder Options dialog, exact settings wording, and the command-bar layout are stage 2/5 work.

## Verification

- `cargo check -p rf-app` clean locally; targeted settings_nav/settings_view/settings_keys/keymap/
  command-palette tests 55 passed.
- Windows CI: `cargo test --workspace` + smaller portable zip.
- Manual: Settings list no longer shows Dock/Dock pages, Desktop, Add-ons, Ferry, Organizer, tags,
  aliases, HyperMouse/HyperSearch, dual pane, seasonal; no extra exe in the zip besides the app,
  dialog dll and the elevated helper.
