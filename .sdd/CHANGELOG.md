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
- Fixed the constitution template so each domain section rule renders on its own line, with a regression test, and re-rendered the constitution.
- Verification: `validate_config.py render --verify` passes; all `.sdd/` objects agree with `docs/PRODUCT.md`.

### WI-004 — Create folders and non-programmatic dependencies (TASK-011, TASK-012)

- Created `src/` (components, pages, hooks, services, types, report), `src-tauri/` (commands, parser, config, tests), `prompts/`, `assets/`, and `tests/app/fixtures/` with `.gitkeep` placeholders, plus `.env.example`, `.vscode/` settings and recommended extensions, the tracked `CLAUDE.md` instruction file, and `node_modules/` in `.gitignore`.
- Differences from the PRD layout: `src-tauri/pdf` is replaced by `src/report` (`adr-005`), and `storage/` and `reports/` are runtime data outside the repository.
- Verification: the structure matches `docs/PRODUCT.md` section 6 and `.sdd/constitution.md` paths; no application source files exist.

### WI-005 — Set up the system environment (TASK-013, TASK-014)

- Set up the approved host-only environment: installed pnpm 12, Rust stable 1.100.1 and gitleaks 8.30.1, pinned Node 22.23.5 per project (`node@runtime`), and added `package.json`, `pnpm-workspace.yaml`, `.nvmrc`, `tsconfig.json`, `vitest.config.ts`, `eslint.config.js`, `.prettierrc`, `commitlint.config.js`, `.gitleaks.toml`, `rust-toolchain.toml`, `rustfmt.toml`, a Cargo manifest with an empty library, and the husky `pre-commit` and `commit-msg` hooks.
- Documented the prerequisites and baseline checks in `docs/DEVELOPMENT.md`.
- Verification: `pnpm test`, `pnpm test:ci`, `pnpm lint`, `pnpm format:check`, `pnpm tsc --noEmit`, `cargo fmt --check`, `cargo clippy`, `cargo test`, and `gitleaks dir .` pass; the commit-msg hook rejects a subject without the traceability suffix, and the secret scan blocks a staged fake credential.

### WI-006 — Automate environment reproduction (TASK-015, TASK-016)

- Added `scripts/init.sh`: it checks the prerequisites (reporting every missing one with its fix), installs the locked dependencies and the pinned Rust toolchain, creates `.env`, confirms the husky hooks, and runs the baseline checks; it is safe to re-run.
- Added a `quality` CI job running the project gates in the order of `config.yaml` (`quality.ci_gate_order`: gitleaks, `cargo fmt --check`, `cargo clippy`, `cargo test`, ESLint, Prettier, `tsc --noEmit`, frontend tests); the gate order was extended with gitleaks and Prettier at the user's request and the constitution was re-rendered.
- Forced LF line endings for tooling files in `.gitattributes`, found by running the script from a clean Windows clone.
- Documented the setup and recovery procedure in `docs/DEVELOPMENT.md`.
- Verification: `scripts/init.sh` succeeds from a clean clone and on a second run, and exits 1 with actionable messages when prerequisites are missing.

### WI-007 — Application shell and API key validation (TASK-017, TASK-018, TASK-019, TASK-020)

- TASK-017: added the Tauri crate (`src-tauri/Cargo.toml`, `build.rs`, `tauri.conf.json`, capability, icons, `lib.rs`, `main.rs`), moved the placeholder folders under `src-tauri/src`, set a restrictive production CSP, and moved the CI `quality` job to `windows-latest` with a pinned Rust cache. Verification: `cargo test` (5 tests), clippy, fmt, and the Windows `quality` job pass.
- TASK-018: added the Vite, React, Tailwind and shadcn/ui configuration, the Home page (test `home_shows_the_application_title` written first), and pointed `frontendDist` at the Vite output. Verification: `pnpm test`, `cargo test`, ESLint, Prettier, `tsc`, and `pnpm tauri build --debug --no-bundle` pass.
- TASK-019: added `src-tauri/src/llm` with the `LlmProvider` trait, `LlmError` (`Unauthorized`, `Unreachable`, `Other`) and `DeepSeekProvider`, which validates a key with an authenticated `GET /models` call that spends no tokens. Dependencies approved by the product owner on 2026-12-03: `reqwest`, and `wiremock` and `tokio` (macros, rt) as dev-dependencies. Verification: four mock-server tests (`deepseek_accepts_a_200_key`, `deepseek_rejects_a_401_key`, `deepseek_reports_unreachable_on_network_error`, `deepseek_reports_other_errors_with_the_status`) fail before the provider exists and pass afterwards, stable over three runs; clippy and fmt pass. After the manager review the provider also refuses to send a key over plain HTTP to a non-loopback host, reports TLS failures as a secure-connection error instead of `Unreachable`, does not follow redirects, rejects an empty key or one with characters that cannot go in a header (without altering it), and the decision is recorded in `adr-008`.
- TASK-020: added the `validate_api_key` Tauri command (`src-tauri/src/commands/settings.rs`: trims the pasted key, calls the provider, returns a reason that never contains the key), the `validateApiKey` service, the Settings page (password field, success and failure messages, empty-key guard) and a minimal Home/Settings navigation in `src/App.tsx`. New dependency: `@tauri-apps/api` (the JavaScript side of Tauri, covered by `adr-001`). Verification: five Rust tests with a fake provider and five frontend tests (Settings and navigation) fail before the code exists and pass afterwards; clippy, fmt, ESLint, Prettier, `tsc` and `pnpm tauri build --debug --no-bundle` pass. The key is validated but not stored (WI-008). WI-007 is complete.

### WI-008 — Encrypted API key storage (TASK-021, TASK-022)

- TASK-021: added `src-tauri/src/config/secrets.rs` with the `SecretBackend` trait, `SecretStore` (`save_api_key`, `load_api_key`, `delete_api_key`), `KeyringBackend` over the Windows Credential Manager and an in-memory backend for tests. Dependency approved by the product owner on 2026-12-03 and recorded as `adr-009`: `keyring` 4 with only the `v1` and `windows-native-keyring-store` features. Verification: six tests with the memory backend (round trip, replace, delete, delete of a missing secret, empty key, no key in errors) fail before the code exists and pass afterwards; the ignored test `windows_credential_manager_round_trip` passes against the real Credential Manager; clippy and fmt pass. After the manager review the store refuses a key with whitespace or control characters, redacts the key from backend errors, and the real Credential Manager tests use unique throw-away entries and also cover the missing-entry cases.
- TASK-022: added the Tauri commands `save_api_key` (validates, then stores the trimmed key in the Credential Manager), `has_api_key` (a boolean only) and `check_stored_api_key` (a rejected stored key asks the user to enter it again), their testable cores `save_with`, `has_key_with` and `check_stored_with`, the frontend service functions, and the Settings page, which now says whether a key is saved and still accepted on open and saves on submit. Verification: seven Rust tests with a fake provider and the memory backend (including the four named in the task) and eight page tests fail before the code exists and pass afterwards. `key_never_appears_in_log_output` guards the only leak path that exists today, print and logging macros in the backend sources; a logging policy that redacts the key must come before any logging is added. The `validate_api_key` command is kept but no longer used by the page. Collapsing a credential-store read error to `false` in `has_api_key` is deliberate (the `bool` interface is fixed by the spec); `save_api_key` reports store errors. After the manager review the Settings field and button are locked while a save is in flight, and the empty-key message survives a late open check. WI-008 is complete.

### WI-009 — SQLite settings and first-run consent (TASK-023, TASK-024)

- TASK-023: added `src-tauri/src/config/store.rs` (`Store::open`, `get`, `set`, plus `table_names` and `dump_text` for diagnostics) and `src-tauri/migrations/001_settings.sql`, which creates the single `settings` table. Dependencies approved by the product owner on 2026-12-03 and recorded as `adr-010`: `rusqlite` with the bundled SQLite, and `tempfile` as a dev-dependency (not named in the approval; it is dev-only and small, and is called out in the pull request). Verification: seven tests fail before the code exists and pass afterwards, including `store_persists_across_reopen`, `the_database_has_only_the_settings_table` and `settings_database_contains_no_api_key`, which saves a key through the WI-008 logic and proves that neither the database dump nor the file bytes contain it; clippy and fmt pass. After the manager review the store versions its migrations with `PRAGMA user_version` (each in a transaction, a newer database is refused), the test-only methods are hidden from the docs, and `.gitattributes` forces LF for `*.sql`.
- TASK-024: added the consent commands `consent_accepted` and `accept_consent` (`src-tauri/src/commands/consent.rs`, stored as `consent_accepted=true` in the settings database; any other value or a read error counts as not accepted), the app setup that opens `settings.db` in the per-user app data folder and manages the `Store`, the frontend `services/consent.ts`, the `ConsentDialog` notice (names DeepSeek and says document text is sent to it) and the `ConsentGate` route guard, which now wraps the Home page, the future evaluation entry; Settings stays reachable so the key can be entered. Verification: four Rust tests (including `accepted_consent_persists_after_restart`) and seven frontend tests (including `evaluation_is_blocked_until_consent_is_accepted` and an App-level guard test) fail before the code exists and pass afterwards. I also built the debug exe, launched it from a clean app data folder and confirmed that it starts and creates `settings.db` there; I did not click through the notice in the window. After the manager review the notice also says that checking the key contacts DeepSeek, the dialog focuses its accept button, a start-up failure names the database path and the cause (`open_settings_store`; reset procedure in `docs/DEVELOPMENT.md`), and TASK-037 now requires every evaluation command to check consent in Rust. Follow-ups, not done: store a notice version so a wording change can ask again, and a way to read the notice after accepting. WI-009 is complete.

### WI-010 — Document parsing and section detection (in progress: TASK-025)

- TASK-025: added `src-tauri/src/parser/model.rs` with `FileKind`, `SectionKind`, `Section`, `Document` (`Document::new`) and `classify_heading`, which recognizes English and Spanish headings (adr-006). Matching ignores case, accents, punctuation and leading numbering (`1.`, `2.1`, `III.`, `Chapter 3:`, `Capítulo II -`), and a heading matches a known phrase when it equals it or starts with it followed by whole words (`Methodology and Study Design`; not `Resulting Effects`). Decision to confirm: `Introduction` and `Introducción` classify as `Problem`, because papers rarely have a separate problem statement; other headings, including `Abstract` and `References`, are `Other`. Verification: eight tests fail before the module exists and pass afterwards; clippy and fmt pass. After the manager review a longer heading matches only after a connector word (`and`, `y`, `e`, `of`, `de`, `del`, `for`), so `Problem Solving Strategies` and `Introduction to Neural Networks` are `Other`; `&` and `/` count as `and`; and decomposed accents (a letter plus a combining mark, as Word and many PDF extractors write them) are folded instead of splitting the word. The DOCX fixture in TASK-026 must keep a decomposed example; when two headings of the same kind appear, the parser tasks decide which wins.
