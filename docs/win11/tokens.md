# Win11 design tokens — to be measured, not guessed

All values TBD from real Windows 11 screenshots at 100/125/150/175/200%. Do not fill a value from memory; each row needs a reference file and a measurement.

File `light-100-folder.png` etc. in `reference/win11/`. Record in a table:

## Chrome

| Token | Light | Dark | Source |
|---|---|---|---|
| Titlebar height (maximized / restored) | TBD | TBD | `light-100-folder.png` |
| Tab strip height | TBD | TBD | |
| Tab min/max width, gap, corner radius | TBD | TBD | |
| Tab close button size/hit box | TBD | TBD | |
| Command bar height | TBD | TBD | |
| Command button height, icon size, label gap | TBD | TBD | |
| Command bar separator inset | TBD | TBD | |
| Address bar height, breadcrumb chevron size | TBD | TBD | |
| Search box width/height (expanded/collapsed) | TBD | TBD | |
| Window corner radius, border color, shadow | TBD | TBD | |
| Mica tint / fallback color | TBD | TBD | |
| Caption button size/spacing | TBD | TBD | |

## Nav pane

| Token | Light | Dark | Source |
|---|---|---|---|
| Default width, min/max | TBD | TBD | |
| Row height, indent per level | TBD | TBD | |
| Icon size (16/20?), chevron size | TBD | TBD | |
| Section header height/style | TBD | TBD | |
| Selection/hover colors, focus ring | TBD | TBD | |

## File list

| Token | Light | Dark | Source |
|---|---|---|---|
| Row height (details/list) | TBD | TBD | |
| Icon cell size per view mode | TBD | TBD | |
| Column header height, sort arrow | TBD | TBD | |
| Cell paddings, text baseline | TBD | TBD | |
| Grid gap, label lines, label height | TBD | TBD | |
| Selection fill (active/inactive), hover, focus | TBD | TBD | |
| Alternating row (details view) | TBD | TBD | |

## Status bar / panes

| Token | Light | Dark | Source |
|---|---|---|---|
| Status bar height, text size, padding | TBD | TBD | |
| Details pane width, section spacing | TBD | TBD | |
| Preview pane width | TBD | TBD | |

## Type

| Token | Value | Source |
|---|---|---|
| Font family (Segoe UI Variable Text/Display?) | TBD | |
| Sizes: caption, body, tab label, command label, status | TBD | |
| Weight per role | TBD | |
| Text color roles (primary/secondary/disabled) | TBD | |

## Motion

| Token | Value | Source |
|---|---|---|
| Hover fade ms | TBD | |
| Tab open/close ms | TBD | |
| Pane toggle ms | TBD | |

Until a token has a reference file and two independent measurements, hard-code it only behind a `win11/tokens` module and mark `TODO(measure)`.
