# Win11 File Explorer 1:1 — baseline & recon (batch 1)

## Upstream lock

| Item | Value |
|---|---|
| Upstream | https://github.com/gelenmedya/rustyfiles |
| Baseline commit | `2b6b5f5b8e574cbee0b716bc79a3947868339f0d` (2026-12-29, "Merge main: the supporters list") |
| Version | 1.3.6-beta.1 |
| License | MIT (keep `LICENSE`, `THIRD-PARTY-NOTICES.md`) |
| Rust | edition 2024, `rust-version = 1.100`; Windows: stable + MSVC (VS Build Tools, Desktop C++) |
| UI stack | Rust + GPUI (own fork, `vendor/`), Windows shell layer in `rf-win` |
| CRATES | rf-app (UI), rf-win (Windows/shell/engine), rf-core (shared model), rf-ui, rf-settings, rf-archive, rf-dialog, rf-shellguard, rf-elevate, rf-launcher, rf-linux/rf-mac (out of scope) |

Local work tree: `/opt/rustyfiles/work`, branch `win11/main`, remote `origin=/opt/rustyfiles/upstream` (temporary; replaced by the GitHub fork once authenticated).

## Build map

- CI (upstream): `.github/workflows/ci.yml` — `windows-latest`, `cargo test --workspace`, release build `cargo build --release -p rf-app -p rf-dialog`; ARM64 build; Linux check (advisory); cargo-deny.
- Release (upstream): `.github/workflows/release.yml` — tag `v*`, builds x64/ARM64, collects `rustyfiles.exe`, `directlook.exe`, `rustyfiles-shellguard.exe`, `rustyfiles-elevated.exe`, `rustyfiles-launcher.exe`, `rustyfiles_dialog.dll`, `LICENSE`, then Velopack/SignPath.
- Why those extra exes: `rf-shellguard` restores Explorer's taskbar if the dock dies; `rf-elevate` is the admin helper; `rf-launcher` builds `directlook.exe`. For the Win11 clone these are candidates for removal (dock/shell takeover and DirectLook are out of scope), but stage 0 keeps the full upstream set so the first artifact runs.

## Upstream rules that matter to us

- `AGENTS.md`: the tree is **not rustfmt-formatted** — do not run `cargo fmt` across it; keep diffs minimal. Our CI therefore does not run a tree-wide fmt check.
- Tests: `cargo test -p rf-app -p rf-win -p rf-core`; CI runs the whole workspace.
- A change must not block the UI thread; disk/shell/network work stays on background executors.
- Settings text needs a Turkish source + English pair; over 600 setting keys exist (see matrix).

## First risks

1. `rf-app` is ~38 MB of source, 194 top-level modules plus `dock/`, `organizer/`, `hyperdrive/`, `look/`, `places/`, `shell/`, `snip/`, `themes/` subdirectories. Deleting Dock/Addons/Hyper*/Ferry touches hundreds of files and their settings pages.
2. The settings system is generated from `settings_spec.rs` (649 keys, ~60 pages). Removing features means pruning pages/keys and their migrations, not just hiding UI.
3. `rf-win` is the Windows shell layer; Dock/desktop/status-center modules also live there. The slimming pass must not cut shell APIs the core window needs (context menu, thumbnails, drives, recycle, OneDrive, default-app registration).
4. Upstream is a moving target; we only cherry-pick engine/shell/compat fixes (see `docs/win11/upstream-sync-policy.md` later).
5. Visual parity cannot be verified on this Linux VPS: every pixel claim needs a CI artifact + screenshots from a real Windows 11 machine.

## Batch 1 status

- [x] clone + baseline commit recorded
- [x] repo/build/license/CI read
- [x] GitHub fork + remote (`zergfff/rustyfiles_fork`)
- [x] first Windows CI run: tests 37m46s, build-x64 29m47s, both green (run 52575490782)
- [x] first portable artifact: `win11-explorer-clone-1.3.6-beta.1-b8917f6-win-x64-portable.zip`, 46,780,937 bytes, SHA-256 `C7A4D8DB75DAA38502B4139470BD41F63D633859E7BF78ACBA5AE1997CDC44CE` (exes PE32+ x86-64 verified)
- [x] first feature matrix + extra-feature inventory (first pass)
- [x] performance baseline plan (upstream has a built-in A/B bench: `crates/rf-app/src/bench.rs`, `rf_win::bench`, folders `rf-bench 1000/10000/100000`)
- [ ] reference screenshots (need user)
