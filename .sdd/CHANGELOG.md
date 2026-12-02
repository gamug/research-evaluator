# Changelog

## Usage

Record completed Work Items and their associated tasks here after verification. Include the relevant WI/task identifiers, a concise summary of the delivered change, and the verification result. Keep active work in `TASKS.md`; this file is the historical record of completed work.

## 2026-12-02

### WI-001 — Run the discovery skill and create PRODUCT.md (TASK-001 to TASK-004)

- Produced the approved `docs/PRODUCT.md` and seeded `adr.md` with five accepted ADRs (PR #1).
- Verification: `validate_discovery.py docs/PRODUCT.md` passes without `--draft`.

### WI-002 — Create config.yaml (TASK-005 to TASK-008)

- Created `config.yaml` with all 41 keys, four domain sections, and the `Configuration Decisions` table (PR #2).
- Verification: `validate_config.py check` passes.

### WI-003 — Render constitution.md and synchronize SDD objects (TASK-009, TASK-010)

- Rendered `.sdd/constitution.md` and created `.sdd/SPEC.md`, `.sdd/PLAN.md`, `.sdd/TASKS.md`, and this changelog from the approved `docs/PRODUCT.md`, adding product requirements `FR-002` to `FR-017` with acceptance criteria.
- Verification: `validate_config.py render --verify` passes; all `.sdd/` objects agree with `docs/PRODUCT.md`.

### WI-004 — Create folders and non-programmatic dependencies (TASK-011, TASK-012)

- Created `src/` (components, pages, hooks, services, types, report), `src-tauri/` (commands, parser, config, tests), `prompts/`, `assets/`, and `tests/app/fixtures/` with `.gitkeep` placeholders, plus `.env.example`, `.vscode/` settings and recommended extensions, the tracked `CLAUDE.md` instruction file, and `node_modules/` in `.gitignore`.
- Differences from the PRD layout: `src-tauri/pdf` is replaced by `src/report` (`adr-005`), and `storage/` and `reports/` are runtime data outside the repository.
- Verification: the structure matches `docs/PRODUCT.md` section 6 and `.sdd/constitution.md` paths; no application source files exist.

