# Development environment

The environment is host-only on Windows 10 or 11: the Tauri build needs the Windows WebView2 runtime and the MSVC build tools, which do not containerize well (`docs/PRODUCT.md` section 6).

## Prerequisites

- Node.js with `pnpm` 12 (`npm install -g pnpm`). The project pins Node 22.23.5 as a dev dependency, so scripts run on it whatever Node is installed globally.
- Rust stable through `rustup`, with `rustfmt` and `clippy`; `rust-toolchain.toml` selects them.
- Visual Studio Build Tools 2022 with the C++ workload, and the WebView2 runtime.
- `gitleaks` on your PATH, for the secret scan run by the pre-commit hook and CI.
- Git, with the repository cloned over SSH or HTTPS.

## Setup

From a clean checkout, run the initialization script in Git Bash:

```bash
scripts/init.sh
```

It checks the prerequisites, runs `pnpm install --frozen-lockfile` (which also installs the Git hooks through husky: `pre-commit` runs `pnpm run precommit` and `commit-msg` runs commitlint), installs the pinned Rust toolchain, creates `.env` from `.env.example` if it is missing, confirms the hooks, and runs the baseline checks. Use `scripts/init.sh --skip-checks` to stop before the baseline checks.

## Recovery

The script is safe to re-run. It reports every missing prerequisite at once, each with the action that fixes it, and exits with status 1 without changing anything. If a later step fails, it prints the failing command and stops: fix the cause and run it again.

- **A tool is not found after installing it**: open a new terminal so the PATH is reloaded.
- **The hooks are not active**: run `pnpm exec husky`.
- **Dependencies are out of sync with the lockfile**: run `pnpm install` once, review the lockfile change, and commit it.
- **`.env` is wrong**: delete it and run the script again.

## Configuration variables

`.env.example` lists every key. Copy it to `.env` for local runs; `.env` stays out of Git. The DeepSeek key entered in the application lives only in Windows Credential Manager, never in `.env`.

## Baseline checks

```bash
pnpm test && cargo test --manifest-path src-tauri/Cargo.toml
pnpm lint && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings
pnpm format:check && cargo fmt --manifest-path src-tauri/Cargo.toml --check
pnpm tsc --noEmit
gitleaks dir . --redact --no-banner
```

`pnpm run precommit` runs the fast local gates: lint-staged, the staged secret scan, the type check, and the Rust format and clippy checks. CI runs the full set in this order: gitleaks, `cargo fmt --check`, `cargo clippy`, `cargo test`, ESLint, Prettier, `tsc --noEmit`, and the frontend tests.

## Commits

Commit subjects use Conventional Commits with the traceability suffix, for example `feat(env): add the tooling [FR-001][WI-005][TASK-013]`. Do not commit directly to `master`; open a pull request from a branch.

## Releases

This applies once the installer Work Item (WI-023) is done. Set the same version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` in one pull request; a test fails when the three differ. After it is merged into `master`, push the tag `vX.Y.Z` on `master`. The `bundle` CI job builds the Windows installer and uploads it as the artifact of that run. The installer is unsigned in the MVP, so Windows SmartScreen shows a warning on first run: the README explains how to continue.
