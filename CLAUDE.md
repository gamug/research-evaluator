# CLAUDE.md

Instructions for Claude Code in this repository. The SDD artifacts take precedence over this file.

## Read first

- `.sdd/constitution.md`: the governing rules, rendered from `config.yaml` (never edit it by hand).
- `.sdd/SPEC.md`, `.sdd/PLAN.md`, `.sdd/TASKS.md`: requirements, plan, and task register. Check boxes in `.sdd/TASKS.md` as work completes.
- `docs/PRODUCT.md`: the approved discovery package. `adr.md`: the live architecture decision log.

## Project

Research Evaluation Assistant: a single-user Windows desktop app (Tauri, React, TypeScript, Rust, SQLite) that evaluates an academic PDF or DOCX with DeepSeek and exports a PDF report. Local Rust scripts extract structure and metrics, and one evaluation skill sends only each section to the LLM.

## Commands

- Install: `pnpm install`
- Test: `pnpm test && cargo test --manifest-path src-tauri/Cargo.toml`
- Lint: `pnpm lint && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`
- Type check: `pnpm tsc --noEmit`
- All local gates: `pnpm run precommit`

## Working rules

- Integration branch is `master`: no direct commits; work on a branch and open a pull request, and leave the working tree on the pushed PR branch.
- Commits use Conventional Commits with the traceability suffix, for example `docs(sdd): update the plan [FR-001][WI-004][TASK-012]`.
- Never commit secrets. The DeepSeek key lives only in Windows Credential Manager; tests use a mocked provider.
- Ask before adding external services, heavy dependencies, SQLite schema changes, or changing secret storage.
- Use the project terms: evaluation, step, report, section.
