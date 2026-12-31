# Acceleration (P1-speed)

What changed for speed, and how to measure it.

## Build

- `[profile.release]`: `lto = "fat"`, `codegen-units = 1`, `opt-level = 3`, `panic = "abort"`,
  strip. Slower CI builds (expect 45–60 min), faster and smaller code at runtime.
- Windows app process uses **mimalloc** as its global allocator (`crates/rf-app/src/main.rs`,
  `mimalloc 0.1`). Folder enumeration, icon/thumbnail caches and the shell menu path make many
  short-lived allocations; mimalloc's small-block paths avoid the Windows heap's locks there.
  The library and test harness keep the system allocator, so `cargo test` sees normal Rust behavior.

## Already removed from the hot path

- Dock/desktop/taskbar host, shell takeover, tray, Win-key/Alt-Tab hooks (never start).
- Search index, name index, quick search, Ferry, archive-as-folder, DirectLook process.
- Command palette and extra toolbar buttons.
- Extra detail columns (tags/git/sync) are off, so those cells are not formatted.
- Thumbnail cache: per-window budget 256 MB (up from 64), the cross-window shared cache 192 MB
  (up from 48), icon cache 8192 entries (up from 4096). Revisiting folders and scrolling back
  stays instant; memory use grows, which is accepted for speed.
- Folder-size calculations are off (calculate/on-hover/on-request/network/Everything/button):
  Explorer has no size column for folders, and each one walked the tree.
- Extra executables (`directlook.exe`, `rustyfiles-shellguard.exe`, `rustyfiles-launcher.exe`)
  are neither built nor shipped.

## Measuring (use the same machine and disk for both builds)

1. Upstream-style frame/scroll benchmark: `pwsh tools\hybrid-bench.ps1 -Scenario frames -Mode auto
   -Load idle -Path C:\Windows\System32 -Presses 40` (and `-Load cpu`, `-Load gpu`). It reports frame
   percentiles, backend, and PgDn/PgUp wall time.
2. Built-in benchmark view: start the app, open `--bench` / the benchmark page; run the
   empty / 1,000 / 10,000 / 100,000 / images scenarios three times and take the median.
3. Cold start: stop the process, start a stopwatch to first interactive window (the app logs
   startup timings with `RUST_LOG=info`), 5 runs, median.
4. File operations: copy 10,000 small files, delete to Recycle Bin, then paste back; time both.

Compare the previous package (`48da0c6`) and this one on the same machine. A regression is a bug.

## What is not proven

- No A/B numbers yet: this VPS has no Win11 GUI. The changes are standard allocator/LTO
  improvements, but only the real machine can show the percentage.
- `lto = "fat"` raises build time; the `fast` profile remains for quick iteration.
