# Performance baseline — method and acceptance

## Environment

- Real Windows 11 x64 machine, Win11 build recorded (24H2/25H2), File Explorer version recorded.
- Power plan: Balanced for "user-like" runs, High Performance for max-speed A/B; never mix within one comparison.
- Same machine, same drive, same test folders for A and B. A = upstream fork build (baseline), B = our build. Same settings state (fresh `RUSTYFILES_CONFIG_DIR` per run, `RUSTYFILES_MULTI_INSTANCE=1`).
- Run each measurement 3 times after 1 warm-up; report median and worst.

## Built-in A/B (preferred)

Upstream ships a speed test: `crates/rf-app/src/bench.rs` + `rf_win::bench` (Settings → Performance page, `bench_view.rs`). It creates/keeps:

- `rf-bench empty` (cold start)
- `rf-bench 1000`, `rf-bench 10000`, `rf-bench 100000` (open time)
- `rf-bench images` (2 000 pictures, thumbnails)
- copy of 10 000 small files, extraction, engines vs Windows, recycle 20 000 files

It measures rustyfiles as a fresh process with its own settings folder and compares against Windows' own engines and other file managers. Use it for the official numbers; add our build as the measured app and record the same table for A and B.

## Custom measurements

1. Cold start → usable window: start `rustyfiles.exe <folder>` (fresh config), poll `MainWindowHandle`, then first frame/tab ready from the app's log (`RUSTYFILES_FRAME_LOG`, `RUST_LOG=info,gpui_windows=debug`). Record to `main window handle` and `first frame`.
2. Large-folder open in a new tab (existing window): use `ui.ps1` SendKeys helper or manual stopwatch; 3 runs.
3. Scroll frame time: `tools/hybrid-bench.ps1 -Scenario frames -Mode auto -Load idle` (and `-Load gpu` for stress), reads the app's frame log; report p50/p95/max and backends.
4. Sort toggle on 100k folder (Name↔Date), 3 runs.
5. Copy 10 000 small files / delete→Recycle Bin 20 000: built-in bench + Task Manager/`Get-Process` I/O counters.
6. Memory: `Get-Process rustyfiles | Select WorkingSet64, PrivateMemorySize64` after opening 100k and after 5 min idle.

## Acceptance

- B must not be >10% slower than A on any metric above; any regression must be explained and approved.
- Target: strictly faster than File Explorer on 100k open and scrolling; copy/delete at least as fast as A.
- Performance regression is a bug: no UI-thread disk work, no per-frame list rebuild, no synchronous icon/thumbnail loads.

## Record

Store results in `docs/win11/perf-runs/<date>-<machine>.md` with machine spec, Win11 build, A/B commit hashes, medians, p95, notes. Do not claim numbers without the log files.
