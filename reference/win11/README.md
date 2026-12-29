# Win11 reference screenshots — checklist

Every pixel claim needs a real Windows 11 machine. Put captures here, named
`win11/<theme>-<scale>-<scene>.png` (e.g. `light-100-folder.png`), and fill one
`session.md` per capture set:

- Windows build (`winver`), File Explorer version, display resolution, scale,
  theme (light/dark), accent color, font settings, DPI.
- Screenshot tool and whether the window was maximized.

## Required scenes (P0 for stage 2)

1. light + dark × 100% (required), 125%/150% (required), 175%/200% (later):
   - Home
   - normal folder (mixed files, long names, Chinese names)
   - This PC
   - Recycle Bin
   - search results page
2. Every view mode: extra-large icons, large, medium, small, list, details,
   tiles, content.
3. Command bar: default, each menu open, overflow open, selection state,
   disabled states (e.g. Paste empty clipboard).
4. Context menu: Win11 compact menu, "Show more options" second stage, on
   blank area and on a file.
5. Address bar: breadcrumb, edit mode, suggestions dropdown, invalid path.
6. Tabs: one, many (overflow), dragging, tab context menu.
7. Nav pane: expanded, collapsed, item context menu, Quick Access pins.
8. Details pane open, Preview pane open, both closed.
9. Window states: maximized, restored, snapped half, narrow width.
10. Hover/selected/focus/disabled states for file items and toolbar buttons.

Ask the user for any missing scene; never invent Win11 behavior.
