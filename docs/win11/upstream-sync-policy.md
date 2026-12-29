# Upstream sync policy

Upstream moves daily. Our branch must stay close to its engine while drifting away from its UI.

## Remotes

- `origin` = our fork (GitHub) — all project branches are pushed here.
- `upstream` = `https://github.com/gelenmedya/rustyfiles.git` — read-only reference.
- `win11/main` = the product line. `upstream/main` is never merged wholesale.

## What we take

Take, when they touch engine/shell/reliability only:

- `crates/rf-win` — shell calls, file operations, enumeration, thumbnails, drives, recycle, OneDrive, context-menu plumbing.
- `crates/rf-core`, `rf-archive` (engine parts), `rf-convert` (only if used by kept features).
- Security fixes (`SECURITY.md` advisories), crashes, memory leaks, data-loss fixes.
- Dependency security updates (with `Cargo.lock`).

Skip:

- New UI features, new settings keys/pages, Dock/Addons/Hyper*/Ferry expansion, redesigns, new extra file-manager features.
- Release/CI workflow changes (except security fixes we need to copy deliberately).
- macOS/Linux-only changes, unless shared crates need them to keep compiling.

## Procedure

1. `git fetch upstream main`
2. `git log --oneline <last-synced>..upstream/main` and triage by files touched (`git show --stat <sha>`).
3. Cherry-pick the engine compat fixes onto `win11/main` (one per commit, `-x`), or merge a small range when it is all engine.
4. Run `cargo test -p rf-core -p rf-win -p rf-app` on Windows CI; run the built-in bench (A/B) on the same machine.
5. Record in `docs/win11/upstream-sync-log.md`: date, range, taken commits, skipped commits, conflicts, perf result.
6. Update the "last synced upstream commit" in `baseline.md`.

## Conflict rules

- `rf-app` conflicts: resolve toward the Win11 layout; never import upstream UI features to "fix" a conflict.
- `rf-win` conflicts: resolve toward upstream (engine correctness wins).
- Settings schema conflicts: keep our pruned schema; add a migration only for keys users might still have.
- Cargo.lock: regenerate only when dependencies changed; commit it with the sync.

## Cadence

- Sync weekly, or immediately for a security/crash fix in `rf-win`/`rf-core`.
- Never let `win11/main` fall more than ~2 weeks behind on engine fixes; UI drift is expected and fine.
