# UI map — where the window lives

First-pass map from Win11 File Explorer regions to upstream code. Line numbers are from baseline `2b6b5f5b`; they will drift.

| Win11 region | Upstream location | Notes |
|---|---|---|
| Window frame, titlebar, Mica, caption buttons | `crates/rf-app/src/workspace.rs::render_titlebar` (~8323); `theme.rs`, `design.rs`, `glass.rs`, `look/window.rs`, `rf-glass` | HyperGlass extras (`hg_*`) to remove; keep Mica/Acrylic and caption buttons. |
| Tab strip (new tab, overflow, close, drag, drag-out) | `workspace.rs::render_top_tab_strip` (~7709), `tab_pill` (~175), `TabDrag`/`TabDragPopup*` (~137–800), `recent_tab_list.rs` | Win11 tabs; drag-out-to-window behavior must match 23H2+. Vertical tabs are extra (remove). |
| Toolbar / command bar | `workspace.rs::render_toolbar` (~10033), `render_commandbar` (~10323), `render_pane_toolbar` (~7665), `toolbar_layout.rs`; setting `command_bar_height` | Align button order, disabled states, overflow, separators, selection-sensitive buttons. |
| Address bar / breadcrumbs / edit mode | `workspace.rs::render_breadcrumb` (~11148), `render_pane_address` (~7605), `begin_address_edit`/`address_key` (~7282–7357); `shell_address.rs`, `address_cmd.rs`, `suggest.rs` | Win11 breadcrumb chevrons, edit mode, suggestions, `shell:` paths. |
| Search box + results page | `workspace.rs::render_search_history` (~7472); `quick_search/`, `quick_search.rs`, `search_kinds.rs`, `search_pipe.rs` | Custom index (HyperSearch) to remove; decide Windows Search vs folder scan. |
| Nav pane (Home, Gallery, Quick Access, This PC, Network, Recycle Bin) | `workspace.rs::render_sidebar` (~12187); `sidebar_tree.rs`, `sidebar_groups.rs`, `places.rs`, `places/`, `recycle_view.rs`, `network_menu.rs` | Win11 24H2 Home + Gallery. |
| File list / views / grid / details | `folder_view.rs` (~20.8k lines; render grid/list/details), `folder_view/` (`auto_cols.rs`, `prop_cols.rs`, `sort_ext.rs`, `fold_memory.rs`), `folder_view/compare.rs` (remove) | 8 Win11 view modes; virtualization and async icons must stay. |
| Details pane / Preview pane | `preview.rs`, `device_preview.rs`, `preview_*` (remove dock/wide/histogram extras) | Win11 panes only. |
| Status bar | `workspace.rs::render_statusbar` (~13165), `format_selection_status` (~13447) | Items/selected/size strings. |
| Context menu (compact + more options) | `ctx_menu.rs`, `fluent_menu.rs`, `shell/`, `rf-win` shell | Two-stage Win11 menu; third-party extensions in stage 2. |
| Menus / flyouts | `fluent_menu.rs`, `flyout.rs`, `workspace.rs` menu builders | Win11 wording and order. |
| File operations UI | `ops.rs`, `conflict_dialog.rs`, `transfer_view.rs` (keep copy progress core), `undo.rs` | Engine in `rf-win`; dialogs must match Win11. |
| Tabs/panes layout | `workspace.rs` pane functions, `tab_split.rs` (dual pane; remove) | Single pane only. |
| Settings UI | `settings_view.rs`, `settings_spec.rs`, `settings_nav.rs`, `settings_*` | 649 keys; stage 1 prunes pages. |

## Entry points to touch in stage 2 (main window)

`workspace.rs` render functions above; `folder_view.rs` view rendering; `toolbar_layout.rs`; `shell_address.rs`; `suggest.rs`; `ctx_menu.rs`/`fluent_menu.rs`; `theme.rs`/`design.rs`; `statusbar` helpers; shortcuts in `actions.rs` + keymap.

## Never touch (engine)

`rf-win` enumeration/copy/recycle/thumbnails/shell APIs, `rf-core` models, `rf-archive` extraction used by the zip menu. Changes here only for compat/perf fixes, with measurements.
