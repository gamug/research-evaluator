# Development environment

The environment is host-only on Windows 10 or 11: the Tauri build needs the Windows WebView2 runtime and the MSVC build tools, which do not containerize well (`docs/PRODUCT.md` section 6).

## Prerequisites

- Node.js with `pnpm` 12 (`npm install -g pnpm`). The project pins Node 22.23.5 as a dev dependency, so scripts run on it whatever Node is installed globally.
- Rust stable through `rustup`, with `rustfmt` and `clippy`; `rust-toolchain.toml` selects them.
- Visual Studio Build Tools 2022 with the C++ workload, and the WebView2 runtime.
- `gitleaks` on your PATH, for the secret scan run by the pre-commit hook and CI.
- Git, with the repository cloned over SSH or HTTPS.

## Setup

```bash
pnpm install
```

`pnpm install` also installs the Git hooks through husky: `pre-commit` runs `pnpm run precommit` and `commit-msg` runs commitlint.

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

`pnpm run precommit` runs the fast local gates: lint-staged, the staged secret scan, the type check, and the Rust format and clippy checks.

## Commits

Commit subjects use Conventional Commits with the traceability suffix, for example `feat(env): add the tooling [FR-001][WI-005][TASK-013]`. Do not commit directly to `master`; open a pull request from a branch.
