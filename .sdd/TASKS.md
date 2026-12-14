# SDD Tasks

Task register for the hierarchy `FR-001 > WI > Task` defined in [`PLAN.md`](./PLAN.md). Every task has exactly one parent Work Item.

`$SKILL_DIR` is the directory containing the `sdd-init` skill's `SKILL.md` (see "Running the tooling" there); commands run from the project root.

Every Work Item and task carries a checkbox: `[ ]` is the template value and `[x]` means done. A Work Item is checked only when every task under it is checked, in the same change as its last task. This register is immutable, so progress is not tracked before TASK-010: TASK-010 carries it into `.sdd/TASKS.md`, checks TASK-001 through TASK-009 and the Work Items they complete (WI-001 and WI-002), and WI-003 is checked when TASK-010 is. Progress is tracked there from then on. Work Items and tasks added to `.sdd/TASKS.md` carry the same boxes and follow the same rule.

## WI-001 — Run the discovery skill and create PRODUCT.md

- [x] **Done** (checked only when every task below is checked)

### TASK-001 — Execute the discovery workflow

- [x] **Done**
- **Work Item:** WI-001
- **Depends on:** none
- **Acceptance criteria:** AC-FR001-01
- **Action:** Run all six phases of `$SKILL_DIR/SKILL.md`, including the Governance & Workflow checklist, except that writing `docs/PRODUCT.md` and seeding `adr.md` are TASK-003, and approving PRODUCT.md and accepting the seeded ADRs are TASK-004. Nothing else in FR-001 may start before this task.

### TASK-002 — Collect discovery outputs

- [x] **Done**
- **Work Item:** WI-001
- **Depends on:** TASK-001
- **Acceptance criteria:** AC-FR001-01
- **Action:** Assemble use cases, requirements, user stories, stack evaluation, ADRs (seeded into the root `adr.md` in TASK-003), environment and governance decisions, risks, and roadmap.

### TASK-003 — Write PRODUCT.md

- [x] **Done**
- **Work Item:** WI-001
- **Depends on:** TASK-002
- **Acceptance criteria:** AC-FR001-01
- **Action:** Write `docs/PRODUCT.md` from `$SKILL_DIR/templates/product-template.md`, filling each numbered section from its phase fragment. Seed the root `adr.md` from the ADRs in section 5 as Phase 4 step 5 of `$SKILL_DIR/SKILL.md` describes, and keep it in sync while iterating. Use three-digit IDs, each defined once and every reference resolving; give each FR an EARS pattern that matches its statement and one MoSCoW priority; score risks as Impact × Probability. Mark every open decision with `UNRESOLVED:`, and run `python "$SKILL_DIR/scripts/validate_discovery.py" --draft docs/PRODUCT.md` until it passes. Draft mode lists the template placeholders still to replace; approval fails while any remain.

### TASK-004 — Resolve open decisions and record approval

- [x] **Done**
- **Work Item:** WI-001
- **Depends on:** TASK-003
- **Acceptance criteria:** AC-FR001-01
- **Action:** Ask the user about every `UNRESOLVED:` item and update `docs/PRODUCT.md`, applying any change to a section 5 ADR to its `adr.md` block in the same step. Present the document for approval and record it in its `## Approval` section (`Approved by:`, `First approved on: YYYY-MM-DD`, `Approved on: YYYY-MM-DD`, and `Approved content:` with the hash printed by `validate_discovery.py --hash docs/PRODUCT.md` once the user has approved). Run the validator without `--draft`; it must pass. Any later edit outside the Approval and Configuration Decisions sections invalidates the approval until the user approves again. This is the entry gate of WI-002, enforced by `validate_config.py`. Then accept the seeded ADRs as Phase 6 step 5 of `$SKILL_DIR/SKILL.md` describes (reconcile with section 5, accept, re-read). `validate_config.py` does not check the ADR acceptance; it is a manual gate. This task is not done, and TASK-005 does not start, until every seeded ADR in `adr.md` is `Accepted` with `Approved by` and `Approved on` filled.

## WI-002 — Create config.yaml

- [x] **Done** (checked only when every task below is checked)

### TASK-005 — Scaffold config.yaml and fill stated values

- [x] **Done**
- **Work Item:** WI-002
- **Depends on:** TASK-004
- **Acceptance criteria:** AC-FR001-02
- **Action:** Run `validate_config.py scaffold`. It writes the `config.yaml` skeleton, with the PRODUCT.md section each key usually comes from, and appends the `Configuration Decisions` table to `docs/PRODUCT.md`. Fill only values that `docs/PRODUCT.md` states explicitly, and record each one in the table with source `PRODUCT.md § <section>`; `check` verifies that the section exists, has no subsections, and contains the value (every item, for lists and maps) as a whole token, so `3.1` is not evidence for "3.12.2". The Approval and Configuration Decisions sections are never evidence. Record lists and maps as compact JSON and escape `|` in values as `\|`.

### TASK-006 — Define domain sections

- [x] **Done**
- **Work Item:** WI-002
- **Depends on:** TASK-005
- **Acceptance criteria:** AC-FR001-02
- **Action:** From the use cases, functional requirements, ADRs, and risks in `docs/PRODUCT.md`, propose the domain-specific constitution sections (for example models, services, storage, AI behavior, evaluation) as `domain_sections` entries with a `title` and `rules`. Confirm them with the user, write them to `config.yaml`, and record the `domain_sections` row as compact JSON with source `user, YYYY-MM-DD` (`check` rejects a `PRODUCT.md §` source here) so `check` detects any later change. An empty list is valid only when the user confirms the project needs none.

### TASK-007 — Ask the user for every remaining value

- [x] **Done**
- **Work Item:** WI-002
- **Depends on:** TASK-006
- **Acceptance criteria:** AC-FR001-02
- **Action:** This task is the only place configuration questions are asked. For every value `docs/PRODUCT.md` does not state, ask a context-rich question. A value the document only implies is proposed to the user and confirmed, never written silently. Record each answer in the table with source `user, YYYY-MM-DD`. Propose `.github/workflows/validators.yml` as `quality.ci_file`: the project's quality gates replace the template's maintenance steps in that workflow, so it stays the single CI file.

### TASK-008 — Validate config.yaml

- [x] **Done**
- **Work Item:** WI-002
- **Depends on:** TASK-007
- **Acceptance criteria:** AC-FR001-02
- **Action:** Run `validate_config.py check`. It fails on missing or empty keys, keys without a valid recorded source, and recorded values that differ from `config.yaml`. Return to TASK-007 for every reported key.

## WI-003 — Render constitution.md and synchronize SDD objects

- [x] **Done** (checked only when every task below is checked)

### TASK-009 — Render constitution.md

- [x] **Done**
- **Work Item:** WI-003
- **Depends on:** TASK-008
- **Acceptance criteria:** AC-FR001-03
- **Action:** Run `validate_config.py render` to create `.sdd/constitution.md` from root `config.yaml` and the immutable `$SKILL_DIR/memory/constitution.md`. Rendering re-runs `check` and fails on any missing value or leftover placeholder. Do not edit the rendered file by hand; re-run `render` after any `config.yaml` change.

### TASK-010 — Synchronize all SDD objects

- [x] **Done**
- **Work Item:** WI-003
- **Depends on:** TASK-009
- **Acceptance criteria:** AC-FR001-03
- **Action:** Create or update `.sdd/SPEC.md`, `.sdd/PLAN.md`, `.sdd/TASKS.md`, and `.sdd/CHANGELOG.md` to match the approved `docs/PRODUCT.md` and preserve traceability. Keep `FR-001` and its Work Items as the initialization requirement and add the product requirements from `docs/PRODUCT.md`, which are numbered from `FR-002`. Carry this task register into `.sdd/TASKS.md` with TASK-001 through TASK-009, WI-001, and WI-002 checked; progress is tracked there from now on. Finish with `validate_config.py render --verify`.

## WI-004 — Create folders and non-programmatic dependencies

- [x] **Done** (checked only when every task below is checked)

### TASK-011 — Create the approved project structure

- [x] **Done**
- **Work Item:** WI-004
- **Depends on:** TASK-010
- **Acceptance criteria:** AC-FR001-04
- **Action:** Create approved folders, configuration locations, documentation paths, environment templates, and other non-programmatic dependencies.

### TASK-012 — Verify non-programmatic dependencies

- [x] **Done**
- **Work Item:** WI-004
- **Depends on:** TASK-011
- **Acceptance criteria:** AC-FR001-04
- **Action:** Check that the structure matches PRODUCT.md and constitution.md without adding application source code.

## WI-005 — Set up the system environment

- [x] **Done** (checked only when every task below is checked)

### TASK-013 — Implement the selected environment setup

- [x] **Done**
- **Work Item:** WI-005
- **Depends on:** TASK-012
- **Acceptance criteria:** AC-FR001-05
- **Action:** Configure the approved devcontainer, Docker, host-only, or explicitly no-container environment.

### TASK-014 — Run baseline environment checks

- [x] **Done**
- **Work Item:** WI-005
- **Depends on:** TASK-013
- **Acceptance criteria:** AC-FR001-05
- **Action:** Create the environment and run the documented baseline checks without committing secrets.

## WI-006 — Automate environment reproduction

- [x] **Done** (checked only when every task below is checked)

### TASK-015 — Create initialization automation

- [x] **Done**
- **Work Item:** WI-006
- **Depends on:** TASK-014
- **Acceptance criteria:** AC-FR001-06
- **Action:** Create `scripts/init.sh` or the approved equivalent to reproduce the environment from a clean checkout. Configure the project's pre-commit hook (the configured `quality.commit_hook`, which also enforces the commit convention) and its CI workflow with the project's own quality gates. The discovery and configuration validators serve initialization only; they are run during WI-001 to WI-003 and are not part of the project's hook or CI.

### TASK-016 — Verify reproducibility and document recovery

- [x] **Done**
- **Work Item:** WI-006
- **Depends on:** TASK-015
- **Acceptance criteria:** AC-FR001-06
- **Action:** Re-run initialization, verify actionable failures, and document the recovery/reproduction procedure for contributors.

## WI-007 — Application shell and API key validation

- [x] **Done** (checked only when every task below is checked)

### TASK-017 — Add the Tauri crate, relocate the Rust folders, and make CI run on Windows

- [x] **Done**
- **Work Item:** WI-007
- **Depends on:** WI-006 (complete)
- **Acceptance criteria:** AC-FR002-01
- **Action:** Files: modify `src-tauri/Cargo.toml` (add `tauri`), create `src-tauri/tauri.conf.json` and `src-tauri/src/main.rs`; move the placeholder folders `src-tauri/commands`, `src-tauri/parser`, `src-tauri/config` to `src-tauri/src/commands`, `src-tauri/src/parser`, `src-tauri/src/config`; modify `.github/workflows/validators.yml` so the `quality` job runs on `windows-latest` (the target platform) with `shell: bash`, the gitleaks Windows build (pinned version and checksum), and the same gate order; the Python `test` job stays on Ubuntu. Verify: `cargo test --manifest-path src-tauri/Cargo.toml` passes locally and the Windows `quality` job is green on the PR that adds Tauri. Tauri is already approved by adr-001.

### TASK-018 — Add the frontend toolchain and the Home screen

- [x] **Done**
- **Work Item:** WI-007
- **Depends on:** TASK-017
- **Acceptance criteria:** AC-FR002-01
- **Action:** Files: create `index.html`, `vite.config.ts`, `src/main.tsx`, `src/pages/Home.tsx`, the Tailwind and shadcn/ui configuration. Test: `tests/app/pages/Home.test.tsx` named `home_shows_the_application_title` asserts the text `Research Evaluation Assistant`. Also switch `frontendDist` in `src-tauri/tauri.conf.json` from `../assets` to the Vite output, set `devUrl` and `beforeDevCommand`, and delete the placeholder `assets/index.html`. Verify: `pnpm test` passes and `pnpm tauri build --debug` succeeds locally; CI does not run the bundle build (the installer build is WI-023). React, Tailwind and shadcn/ui are already approved by adr-001.

### TASK-019 — Add the LlmProvider trait and the DeepSeek key check

- [x] **Done**
- **Work Item:** WI-007
- **Depends on:** TASK-018
- **Acceptance criteria:** AC-FR002-01
- **Action:** Files: create `src-tauri/src/llm/mod.rs` and `src-tauri/src/llm/deepseek.rs`. Interface: `trait LlmProvider { async fn validate_key(&self, key: &str) -> Result<(), LlmError>; }` and `DeepSeekProvider::new(base_url: String)`; `LlmError` has `Unauthorized`, `Unreachable`, `Other(String)`. Tests with a mock HTTP server: `deepseek_rejects_a_401_key`, `deepseek_accepts_a_200_key`, `deepseek_reports_unreachable_on_network_error`. Adds the dependencies `reqwest` and `wiremock` (dev); ask for approval first.

### TASK-020 — Build the Settings screen and the validate command

- [x] **Done**
- **Work Item:** WI-007
- **Depends on:** TASK-019
- **Acceptance criteria:** AC-FR002-01
- **Action:** The command trims surrounding whitespace from the pasted key before calling the provider, which rejects a key that is empty or has invalid characters without altering it. Files: create `src/pages/Settings.tsx`, `src/services/settings.ts`, `src-tauri/src/commands/settings.rs`. Interface: Tauri command `validate_api_key(key: String) -> Result<(), String>`; the service exposes `validateApiKey(key: string): Promise<void>`. Tests: `tests/app/pages/Settings.test.tsx` named `settings_shows_the_reason_when_validation_fails` and `settings_shows_success_for_a_valid_key`, with the service mocked.

## WI-008 — Encrypted API key storage

- [x] **Done** (checked only when every task below is checked)

### TASK-021 — Add the secret store

- [x] **Done**
- **Work Item:** WI-008
- **Depends on:** WI-007 (complete)
- **Acceptance criteria:** AC-FR003-01
- **Action:** Files: create `src-tauri/src/config/secrets.rs`. Interface: `fn save_api_key(key: &str) -> Result<(), SecretError>`, `fn load_api_key() -> Result<Option<String>, SecretError>`, `fn delete_api_key() -> Result<(), SecretError>`, backed by the `keyring` crate through a `SecretBackend` trait so tests use an in-memory backend. Tests: `secret_round_trips_through_the_backend`, `delete_removes_the_secret`. Adds `keyring`; ask for approval first.

### TASK-022 — Save the key through a command that never returns it

- [x] **Done**
- **Work Item:** WI-008
- **Depends on:** TASK-021
- **Acceptance criteria:** AC-FR003-01
- **Action:** Files: modify `src-tauri/src/commands/settings.rs`, `src/pages/Settings.tsx`. Interface: command `save_api_key(key: String) -> Result<(), String>` validates (WI-007) and then stores; command `has_api_key() -> bool`. Tests: `save_requires_validation_first`, `has_api_key_returns_only_a_boolean`, `key_never_appears_in_log_output`, and `stored_key_rejected_by_deepseek_prompts_to_re_enter_it` (loading a saved key that DeepSeek now rejects shows a message asking the user to re-enter it). The database check lives in TASK-022 (WI-009).

## WI-009 — SQLite settings and first-run consent

- [x] **Done** (checked only when every task below is checked)

### TASK-023 — Add the SQLite settings store

- [x] **Done**
- **Work Item:** WI-009
- **Depends on:** WI-007 (complete)
- **Acceptance criteria:** AC-FR017-01
- **Action:** Files: create `src-tauri/src/config/store.rs`, `src-tauri/migrations/001_settings.sql`. Interface: `Store::open(path: &Path) -> Result<Store, StoreError>`, `Store::get(&self, key: &str) -> Result<Option<String>, StoreError>`, `Store::set(&self, key: &str, value: &str) -> Result<(), StoreError>`; the `settings` table only (schema changes need approval). Tests: `store_returns_none_for_a_missing_key`, `store_persists_across_reopen`, `settings_database_contains_no_api_key` (after saving a key through the WI-008 command, no table or column in the database holds it). Adds `rusqlite`; ask for approval first.

### TASK-024 — Add the consent gate

- [x] **Done**
- **Work Item:** WI-009
- **Depends on:** TASK-023
- **Acceptance criteria:** AC-FR017-01
- **Action:** Files: create `src/components/ConsentDialog.tsx`, `src-tauri/src/commands/consent.rs`. Interface: commands `consent_accepted() -> bool` and `accept_consent() -> Result<(), String>`; the frontend route guard blocks the evaluation screen until true. Tests: `evaluation_is_blocked_until_consent_is_accepted`, `accepted_consent_persists_after_restart`. The notice text names DeepSeek and says document text is sent to it.

## WI-010 — Document parsing and section detection

- [x] **Done** (checked only when every task below is checked)

### TASK-025 — Define the document model

- [x] **Done**
- **Work Item:** WI-010
- **Depends on:** WI-007 (complete)
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: create `src-tauri/src/parser/model.rs`. Interface: `enum SectionKind { Problem, Objectives, LiteratureReview, Methodology, Results, Conclusions, Other }`; `struct Section { kind: SectionKind, title: String, text: String }`; `struct Document { sections: Vec<Section>, paragraphs: Vec<String>, tables: usize, figures: usize, citations: usize, references: usize, pages: Option<usize>, source: FileKind }`; `enum FileKind { Pdf, Docx }`; `fn classify_heading(title: &str) -> SectionKind`. Recognizes English and Spanish headings (adr-006). Tests: `classify_heading_maps_known_english_titles`, `classify_heading_maps_known_spanish_titles` (for example `Planteamiento del problema`, `Objetivos`, `Marco teórico`, `Metodología`, `Resultados`, `Conclusiones`), `classify_heading_returns_other_for_unknown_titles`.

### TASK-026 — Parse DOCX files

- [x] **Done**
- **Work Item:** WI-010
- **Depends on:** TASK-025
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: create `src-tauri/src/parser/docx.rs`, fixtures in `src-tauri/tests/fixtures/`. Interface: `fn parse_docx(path: &Path) -> Result<Document, ParseError>` reading heading styles from the document XML (candidate crates `zip` and `quick-xml`; ask for approval). Tests: `docx_fixture_yields_expected_sections`, `docx_without_headings_yields_no_sections`.

### TASK-027 — Parse PDF files

- [x] **Done**
- **Work Item:** WI-010
- **Depends on:** TASK-026
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: create `src-tauri/src/parser/pdf.rs`. Interface: `fn parse_pdf(path: &Path) -> Result<Document, ParseError>` and `pub fn parse_document(path: &Path) -> Result<Document, ParseError>` dispatching by file kind; heading detection by text patterns (numbered headings, known titles). Candidate crate `pdf-extract` or `lopdf`; spike both on the fixtures and ask for approval. Tests: `pdf_fixture_yields_expected_sections`, `unheaded_pdf_yields_no_sections`, `parse_document_makes_no_network_call`.

## WI-011 — Reject invalid files

- [x] **Done** (checked only when every task below is checked)

### TASK-028 — Validate the file before parsing

- [x] **Done**
- **Work Item:** WI-011
- **Depends on:** WI-010 (complete)
- **Acceptance criteria:** AC-FR005-01
- **Action:** Files: create `src-tauri/src/parser/validate.rs`. Interface: `enum ParseError { Unsupported, Corrupt, Encrypted, NoText }` with `Display` giving the user-facing reason; `fn validate_file(path: &Path) -> Result<FileKind, ParseError>` checking magic bytes, not the extension. Tests: `renamed_text_file_is_unsupported`, `truncated_pdf_is_corrupt`, `password_protected_pdf_is_encrypted`, `scanned_pdf_without_text_has_no_text`, `valid_files_return_their_kind`.

### TASK-029 — Show the reason in the UI

- [x] **Done**
- **Work Item:** WI-011
- **Depends on:** TASK-028
- **Acceptance criteria:** AC-FR005-01
- **Action:** Files: create `src/components/FileDropZone.tsx`, `src/services/evaluation.ts`. Interface: command `inspect_file(path: String) -> Result<FileKind, String>`. Tests: `tests/app/components/FileDropZone.test.tsx` named `drop_zone_shows_the_reason_for_an_invalid_file` and `drop_zone_starts_nothing_for_an_invalid_file`.

## WI-012 — Local document metrics

- [x] **Done** (checked only when every task below is checked)

### TASK-030 — Compute the metrics

- [x] **Done**
- **Work Item:** WI-012
- **Depends on:** WI-010 (complete)
- **Acceptance criteria:** AC-FR006-01
- **Action:** Files: create `src-tauri/src/parser/metrics.rs`. Interface: `struct Metrics { pages, sections, words, paragraphs, tables, figures, citations, references, avg_paragraph_words: f32, headings, approximate: bool }`; `fn compute_metrics(doc: &Document) -> Metrics` with `approximate` true for PDFs. Tests: `metrics_match_the_docx_fixture_counts`, `pdf_metrics_are_flagged_approximate`, `empty_document_has_zero_metrics_without_panicking`.

## WI-013 — Handle missing sections

- [x] **Done** (checked only when every task below is checked)

### TASK-031 — Expose section presence

- [x] **Done**
- **Work Item:** WI-013
- **Depends on:** WI-010 (complete)
- **Acceptance criteria:** AC-FR009-01
- **Action:** Files: modify `src-tauri/src/parser/model.rs`. Interface: `enum SectionPresence<'a> { Found(&'a Section), NotFound }` and `Document::section(&self, kind: SectionKind) -> SectionPresence<'_>`. Tests: `missing_objectives_is_not_found`, `duplicate_headings_use_the_first_section`. How a Not found section counts in the score is decided in adr-007 (excluded, weights renormalized).

## WI-014 — Evaluation skill steps

- [x] **Done** (checked only when every task below is checked)

### TASK-032 — Add completions to the provider

- [x] **Done**
- **Work Item:** WI-014
- **Depends on:** WI-008, WI-013 (complete)
- **Acceptance criteria:** AC-FR007-01
- **Action:** Files: modify `src-tauri/src/llm/mod.rs`, `src-tauri/src/llm/deepseek.rs`. Interface: `struct CompletionRequest { system: String, user: String }` (temperature fixed at 0, JSON output requested) and `async fn complete(&self, req: &CompletionRequest) -> Result<String, LlmError>`; the API key is read from the secret store, never passed from the UI. Tests: `complete_sends_temperature_zero_and_the_model_deepseek_chat`, `complete_maps_429_to_rate_limited`.

### TASK-033 — Add the prompts and the result schema

- [x] **Done**
- **Work Item:** WI-014
- **Depends on:** TASK-032
- **Acceptance criteria:** AC-FR007-01
- **Action:** Files: create `prompts/problem.md`, `objectives.md`, `literature.md`, `methodology.md`, `results.md`, `conclusions.md`, `consistency.md` (each starting with a `version:` line) and `src-tauri/src/skill/schema.rs`. Interface: `struct StepResult { score: f32, justification: String, evidence: Vec<String>, recommendations: Vec<String> }`; `fn StepResult::parse(json: &str) -> Result<StepResult, SchemaError>`; `fn load_prompt(step: Step) -> Prompt`. Tests: `parse_accepts_a_valid_result`, `parse_rejects_a_score_above_5`, `parse_rejects_a_negative_score`, `parse_rejects_missing_evidence`, `every_step_has_a_versioned_prompt`.

### TASK-034 — Run the steps

- [x] **Done**
- **Work Item:** WI-014
- **Depends on:** TASK-033
- **Acceptance criteria:** AC-FR007-01
- **Action:** Files: create `src-tauri/src/skill/run.rs`. Interface: `enum Step { Problem, Objectives, LiteratureReview, Methodology, Results, Conclusions, Consistency }`; `async fn evaluate_document(doc: &Document, provider: &dyn LlmProvider) -> EvaluationRun` where `EvaluationRun { steps: Vec<(Step, Result<StepResult, StepError>)> }`. Tests with a fake provider: `each_step_sends_only_its_own_section`, `a_not_found_section_makes_no_llm_call`, `all_seven_steps_run_for_a_complete_document`. Decision first: the Consistency step receives the other steps' justifications, not full text (proposed). The product owner confirms it; do not start this task until the decision is recorded in `adr.md`.

## WI-015 — Weighted overall score

- [x] **Done** (checked only when every task below is checked)

### TASK-035 — Compute the overall score

- [x] **Done**
- **Work Item:** WI-015
- **Depends on:** WI-014 (complete)
- **Acceptance criteria:** AC-FR008-01
- **Action:** Files: create `src-tauri/src/skill/rubric.rs`. Interface: `fn weight(step: Step) -> f32` (Problem 0.20, Objectives 0.20, Literature Review 0.10, Methodology 0.20, Results 0.15, Conclusions 0.10, Consistency 0.05) and `fn overall_score(steps: &[(Step, f32)]) -> f32`. Tests: `all_fives_give_five`, `prd_example_scores_match_the_weighted_sum`, `weights_sum_to_one`, `not_found_sections_are_excluded_and_weights_renormalized` (for example Methodology missing: the other six weights are divided by 0.80), and `all_sections_missing_gives_no_overall_score`.

## WI-016 — Retry and failed-step reporting

- [x] **Done** (checked only when every task below is checked)

### TASK-036 — Add bounded retries

- [x] **Done**
- **Work Item:** WI-016
- **Depends on:** WI-014 (complete)
- **Acceptance criteria:** AC-FR010-01
- **Action:** Files: create `src-tauri/src/skill/retry.rs`. Interface: `async fn with_retries<T>(max_attempts: u32, op: impl FnMut() -> Fut<T>) -> Result<T, StepError>` with exponential backoff (3 attempts) retrying only timeouts, 429, 5xx and schema errors. Tests with a fake provider: `transient_500_is_retried_then_succeeds`, `malformed_json_is_retried_then_fails_the_step`, `unauthorized_is_not_retried`.

### TASK-037 — Retry only the failed steps

- [x] **Done**
- **Work Item:** WI-016
- **Depends on:** TASK-036
- **Acceptance criteria:** AC-FR010-01
- **Action:** Files: modify `src-tauri/src/skill/run.rs`; create command `retry_steps(steps: Vec<Step>)` in `src-tauri/src/commands/evaluation.rs`. Every command in that file (`retry_steps` and the later estimate, start and cancel commands) must begin by calling `consent_accepted_with` and return a clear error when consent was not accepted, because the frontend gate alone can be bypassed (FR-017); test `evaluation_commands_refuse_without_consent`. Tests: `retry_reruns_only_the_failed_steps`, `partial_run_has_no_overall_score`, `key_revoked_mid_run_fails_remaining_steps_with_unauthorized`.

## WI-017 — Cost estimate and confirmation

- [x] **Done** (checked only when every task below is checked)

### TASK-038 — Estimate the cost

- [x] **Done**
- **Work Item:** WI-017
- **Depends on:** WI-014 (complete)
- **Acceptance criteria:** AC-FR016-01
- **Action:** Files: create `src-tauri/src/skill/cost.rs`. Interface: `struct CostEstimate { input_tokens: u64, usd: f64 }`; `fn estimate_cost(doc: &Document) -> CostEstimate`; the cap is the setting `cost_cap_usd` (default 0.50). Tests: `estimate_grows_with_section_length`, `estimate_includes_the_safety_margin`, `section_over_the_token_limit_is_reported_not_truncated`. Method: the token count is estimated as characters divided by 4 with a 20 percent safety margin added (DeepSeek's tokenizer is not available in Rust), and the UI labels the figure estimated. Current DeepSeek prices and context limit are taken from the provider documentation when this task starts.

### TASK-039 — Confirm above the cap

- [x] **Done**
- **Work Item:** WI-017
- **Depends on:** TASK-038
- **Acceptance criteria:** AC-FR016-01
- **Action:** Files: create `src/components/CostConfirmDialog.tsx`; modify `src-tauri/src/commands/evaluation.rs` and `src/pages/Settings.tsx` (a field for `cost_cap_usd`, default 0.50). Interface: command `estimate_evaluation(path: String) -> CostEstimate`. Tests: `estimate_above_the_cap_requires_confirmation`, `declining_makes_no_llm_call`, `estimate_below_the_cap_starts_directly`, `cap_setting_changes_the_confirmation_threshold`.

## WI-018 — Progress and cancel

- [x] **Done** (checked only when every task below is checked)

### TASK-040 — Emit progress and support cancel

- [x] **Done**
- **Work Item:** WI-018
- **Depends on:** WI-014 (complete)
- **Acceptance criteria:** AC-FR011-01
- **Action:** Files: modify `src-tauri/src/skill/run.rs`, `src-tauri/src/commands/evaluation.rs`. Interface: event `evaluation://progress` with payload `{ step: Step, status: Pending|Running|Done|Failed }`; command `cancel_evaluation()` backed by a cancellation token checked between steps. Tests: `progress_events_follow_step_order`, `cancel_stops_before_the_next_step`.

### TASK-041 — Show progress in the UI

- [x] **Done**
- **Work Item:** WI-018
- **Depends on:** TASK-040
- **Acceptance criteria:** AC-FR011-01
- **Action:** Files: create `src/components/EvaluationProgress.tsx`, `src/hooks/useEvaluationProgress.ts`. Tests: `progress_lists_all_steps_with_their_status`, `cancel_button_calls_cancel_evaluation`.

## WI-019 — Results screen

- [x] **Done** (checked only when every task below is checked)

### TASK-042 — Build the results view

- [x] **Done**
- **Work Item:** WI-019
- **Depends on:** WI-015, WI-016, WI-012 (complete)
- **Acceptance criteria:** AC-FR012-01
- **Action:** Files: create `src/pages/Results.tsx`, `src/components/ScoreMatrix.tsx`, `src/components/RadarChart.tsx`, `src/types/evaluation.ts`. Interface: `type EvaluationPayload = { overall: number; steps: StepPayload[]; metrics: Metrics; language: string }`. The radar chart uses a charting library chosen by a spike (candidate `recharts`; ask for approval). Tests: `results_show_the_overall_score_out_of_5`, `results_show_one_matrix_row_per_step`, `results_list_excluded_sections`, `results_label_pdf_metrics_approximate`.

## WI-020 — PDF report export

- [x] **Done** (checked only when every task below is checked)

### TASK-043 — Spike printing HTML to PDF

- [x] **Done**
- **Work Item:** WI-020
- **Depends on:** WI-007 (complete)
- **Acceptance criteria:** AC-FR013-01
- **Action:** Run this task right after WI-007, before the evaluation pipeline: it does not depend on evaluation results. Time box: two working days. Files: create `docs/spikes/pdf-printing.md`. Compare the WebView2 print-to-PDF call through the `webview2-com` crate against alternatives on the report page; write the result. If WebView2 cannot do it acceptably, propose a new ADR in `adr.md` and stop for approval before continuing. Fallback decision to write at the end of the time box: WebView2 print-to-PDF is accepted, or a new ADR is proposed.

### TASK-044 — Build the report and the export command

- [x] **Done**
- **Work Item:** WI-020
- **Depends on:** TASK-043, WI-019 (complete)
- **Acceptance criteria:** AC-FR013-01
- **Action:** Files: create `src/report/Report.tsx`, `src/report/report.css`, `src-tauri/src/commands/export.rs`. Interface: command `export_report(path: String) -> Result<(), String>`. The report has a cover, executive summary, metrics dashboard, evaluation matrix, detailed assessments, improvement opportunities by priority, and final recommendation. Tests: `report_contains_every_prd_section`, `export_reports_an_unwritable_destination`.

## WI-021 — Report language

- [x] **Done** (checked only when every task below is checked)

### TASK-045 — Apply the language setting

- [x] **Done**
- **Work Item:** WI-021
- **Depends on:** WI-014 (complete)
- **Acceptance criteria:** AC-FR014-01
- **Action:** Files: modify `src-tauri/src/skill/run.rs`, `src/pages/Settings.tsx`. Interface: setting `language` (default `English`) appended to every system prompt as `Write the justification and recommendations in <language>.`. Tests: `system_prompt_includes_the_configured_language`, `changing_the_language_changes_later_requests`.

## WI-022 — Optional evaluation persistence

- [x] **Done** (checked only when every task below is checked)

### TASK-046 — Add the persistence tables and the setting

- [x] **Done**
- **Work Item:** WI-022
- **Depends on:** WI-009, WI-019 (complete)
- **Acceptance criteria:** AC-FR015-01
- **Action:** Files: create `src-tauri/migrations/002_evaluations.sql`, `src-tauri/src/config/history.rs`. Interface: `fn save_evaluation(store: &Store, payload: &EvaluationPayload) -> Result<i64, StoreError>`; setting `persist_evaluations` (default false). A schema change needs your approval. Tests: `nothing_is_stored_when_persistence_is_disabled`, `evaluation_is_stored_when_enabled`, `stored_evaluation_excludes_the_document_text`.

### TASK-047 — Add the persistence toggle

- [x] **Done**
- **Work Item:** WI-022
- **Depends on:** TASK-046
- **Acceptance criteria:** AC-FR015-01
- **Action:** Files: modify `src/pages/Settings.tsx`. Tests: `toggle_updates_the_persistence_setting`. The history screen stays out of the MVP.

## WI-023 — Windows installer

- [x] **Done** (checked only when every task below is checked)

### TASK-048 — Configure the installer build

- [x] **Done**
- **Work Item:** WI-023
- **Depends on:** WI-020 (complete)
- **Acceptance criteria:** AC-FR018-01
- **Action:** Files: replace the placeholder `src-tauri/icons/icon.ico` with a multi-size icon (16 to 256 px), modify `src-tauri/tauri.conf.json` (bundle target `nsis`, WebView2 bootstrapper, Start menu shortcut), create `scripts/build-installer.sh` and `scripts/check-installer.sh`. `scripts/build-installer.sh` runs `pnpm tauri build` and prints the installer path. `scripts/check-installer.sh` exits 1 if the installer is missing and prints its size in MB; above 20 MB it prints a warning (the figure is an aspiration, not a gate) and the warning is reported in the task's completion note to the product owner. Manual verification, recorded per target in the task: on a Windows 10 virtual machine and on a Windows 11 virtual machine, install, find the Start menu shortcut, launch, and uninstall; note the SmartScreen prompt (the installer is unsigned in the MVP, `RSK-008`) and that the WebView2 bootstrapper needs internet access on first install. Add an Installing section to `README.md` that explains the SmartScreen warning (choose More info, then Run anyway) and the internet requirement of the WebView2 bootstrapper.

### TASK-049 — Build the installer in CI

- [x] **Done**
- **Work Item:** WI-023
- **Depends on:** TASK-048
- **Acceptance criteria:** AC-FR018-01
- **Action:** Files: modify `.github/workflows/validators.yml`: a `bundle` job on `windows-latest` that runs `scripts/build-installer.sh` when a tag `vX.Y.Z` is pushed and uploads the installer as a workflow artifact; it is not part of the pull request gate order. Release procedure (also written in `docs/DEVELOPMENT.md` under Releases): set the same version in `package.json`, `src-tauri/Cargo.toml` and `src-tauri/tauri.conf.json` in one pull request, merge it into `master`, then push the tag `vX.Y.Z` on `master`; the installer is the artifact of the `bundle` run. Test: `tests/app/release/versions.test.ts` named `versions_agree_across_manifests` fails when the three versions differ; it runs in the normal test gate. Verify: a test tag produces the artifact.

## WI-024 — Evaluation flow on the Home screen

- [x] **Done** (checked only when every task below is checked)

### TASK-050 — Wire the evaluation flow into Home

- [x] **Done**
- **Work Item:** WI-024
- **Depends on:** WI-019 (complete), WI-020 (complete), WI-017 (complete), WI-018 (complete), WI-016 (complete)
- **Acceptance criteria:** AC-FR004-01, AC-FR012-01, AC-FR013-01
- **Action:** Added after the product owner saw that the Home screen had no file uploader: the components existed but no screen used them. Files: modify `src/pages/Home.tsx`, `src/pages/Results.tsx`, `src/services/evaluation.ts`. Home shows the file uploader, then estimates the cost, asks for confirmation above the cap, shows progress with a cancel button, shows the results with a PDF export, and offers to retry only the failed steps. Tests: `home_shows_the_file_uploader`, `a_file_below_the_cap_is_evaluated_directly_and_the_results_are_shown`, `a_file_above_the_cap_asks_first_and_declining_starts_nothing`, `a_failed_step_offers_a_retry_of_only_that_step`, `the_report_is_exported_to_the_typed_path_and_a_failure_is_shown`.

## WI-025 — File dialogs and report file names

- [x] **Done** (checked only when every task below is checked)

Parent: FR-013 (the picker in TASK-051 also serves AC-FR004-01). Start with TASK-052, which needs no new dependency; TASK-051 and TASK-053 wait for the dialog plugin to be approved.

### TASK-052 — Report file name rules and a unique suggested name

- [x] **Done**
- **Work Item:** WI-025
- **Depends on:** WI-020 (complete)
- **Acceptance criteria:** AC-FR013-01
- **Action:** Files: create `src-tauri/src/commands/report_name.rs`; modify `src-tauri/src/commands/export.rs`, `src-tauri/src/lib.rs`, `src/services/evaluation.ts`. Behavior and interface:
  - `normalize_report_name(name: &str) -> Result<String, String>`: trims the name; refuses an empty name; adds `.pdf` when the name does not end in it (any case) and does not add it twice (`Thesis` becomes `Thesis.pdf`, `Thesis.PDF` keeps a single `.pdf`, `notes.docx` becomes `notes.docx.pdf`); refuses the characters `< > : " / \ | ? *` and control characters, a path in the name (the folder is chosen separately), the reserved Windows names (`CON`, `PRN`, `AUX`, `NUL`, `COM1` to `COM9`, `LPT1` to `LPT9`, with or without an extension), a name ending in a dot or a space, and a name longer than 120 characters; each refusal says why.
  - `suggest_report_name(folder: &Path, year: i32, month: u32, day: u32) -> String`: `report_YYYY_MM_DD.pdf`, and when that file already exists in the folder `report_YYYY_MM_DD_2.pdf`, `_3` and so on, so the suggestion never collides. The date comes from the frontend (the user's local date); there is no date library.
  - Commands `default_report_folder() -> String` (the user's Documents folder from Tauri's path resolver, or the home folder when there is none) and `suggest_report_name(folder, year, month, day) -> String`.
  - `export_report(folder: String, file_name: String, overwrite: bool)` replaces `export_report(path)`: it normalizes the name, joins it to the folder and, when the file exists and `overwrite` is false, refuses with the message `The file already exists.` so the interface can ask the user. The atomic write and the destination checks of TASK-044 stay.
  - Tests: `default_name_has_the_date`, `suggested_name_skips_existing_files`, `a_missing_pdf_extension_is_added`, `an_existing_pdf_extension_is_not_added_twice`, `another_extension_is_kept_and_pdf_added`, `invalid_characters_and_paths_are_refused`, `reserved_windows_names_are_refused`, `a_long_name_is_refused`, `export_refuses_to_replace_a_file_unless_told`, `export_replaces_a_file_when_told`, `export_adds_the_extension_to_the_saved_file`.

### TASK-051 — Choose the file with a native picker

- [x] **Done**
- **Work Item:** WI-025
- **Depends on:** WI-024 (complete)
- **Acceptance criteria:** AC-FR004-01
- **Action:** Decision first: do not start until the dependency is approved and recorded in `adr.md` as `adr-015`. Recommendation: the official `tauri-plugin-dialog` (Rust) and `@tauri-apps/plugin-dialog` (npm), both maintained by the Tauri project, using the Windows common dialogs. Alternatives to record: the `rfd` crate behind our own command (the same dialogs, more code to own), and the Windows file dialog through the `windows` crate that is already a dependency (no new crate, the most code and the most `unsafe`). Files: modify `src-tauri/Cargo.toml`, `package.json`, `pnpm-lock.yaml`, `src-tauri/src/lib.rs` (register the plugin) and `src-tauri/capabilities/default.json` (only the open and save permissions, and only for the main window, not for the hidden report window); create `src/services/dialogs.ts` with `pickDocument(): Promise<string | null>` (filter `PDF and Word documents`: `pdf`, `docx`; `null` when the user cancels); modify `src/components/FileDropZone.tsx`: a `Browse…` button beside the drop area that opens the picker. The typed path stays for keyboard and assistive-technology users, and so does the drop. A picked file goes through the same `inspect_file` check as a dropped one, so the picker adds no new trust. Tests: `browse_opens_the_picker_with_pdf_and_word_filters`, `a_cancelled_picker_changes_nothing`, `a_picked_file_goes_through_the_same_check_as_a_dropped_one`, `a_picker_failure_is_shown`. Manual check in the real window: pick a PDF and a Word file, cancel the picker, pick a scanned PDF and read the reason.

### TASK-053 — Export panel with a folder choice and a generated name

- [x] **Done**
- **Work Item:** WI-025
- **Depends on:** TASK-051, TASK-052
- **Acceptance criteria:** AC-FR013-01
- **Action:** Files: create `src/components/ExportPanel.tsx`; modify `src/pages/Home.tsx` (replace the typed-path export form), `src/services/evaluation.ts`, `src/services/dialogs.ts` (add `pickFolder(start?: string): Promise<string | null>`). The panel shows: the folder (Documents by default, from `default_report_folder`) with a `Choose folder…` button that opens the folder picker; a `File name` field already filled with the suggested name (`report_YYYY_MM_DD.pdf`, unique in that folder, asked again whenever the folder changes) that the user can replace with a name of their own; a line `Will be saved as: <folder>\<name>.pdf` that updates as they type and shows the `.pdf` that will be added when they leave it out; and the `Export PDF` button. A name the rules refuse shows the reason and disables the button. When the file already exists the panel asks `A file with this name already exists. Replace it?` with `Replace` and `Choose another name`; nothing is overwritten without that answer. Success shows the saved path; a failure shows the reason. Tests: `the_name_starts_as_a_report_name_with_todays_date`, `a_custom_name_is_kept`, `the_preview_adds_the_pdf_extension`, `choose_folder_changes_the_destination_and_the_suggestion`, `a_cancelled_folder_picker_changes_nothing`, `a_refused_name_shows_why_and_disables_export`, `an_existing_file_asks_before_replacing`, `export_sends_the_folder_the_name_and_the_overwrite_flag`. Manual check in the real window: export with the suggested name, with a custom name without `.pdf`, into another folder, and over an existing file (decline, then replace).

## WI-026 — Project storage and store API

- [x] **Done** (checked only when every task below is checked)

Parent: FR-019. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-054 — Migration for projects and revisions

- [x] **Done**
- **Work Item:** WI-026
- **Depends on:** WI-022 (complete)
- **Acceptance criteria:** AC-FR019-01
- **Action:** Schema approved by gamug on 2026-12-03 (`adr-016`). Files: create `src-tauri/migrations/003_projects.sql` (or the folder `store.rs` uses), modify `src-tauri/src/config/store.rs` to register it. Tables: `projects(id, name UNIQUE, created_at, cloned_from NULL)` and `revisions(id, project_id REFERENCES projects ON DELETE CASCADE, created_at, label, file_name, content_hash, section_hashes, overall, payload)` with an index on `(project_id, content_hash)`. Tests: `migration_003_creates_both_tables`, `migration_runs_once_on_an_existing_database`, `deleting_a_project_removes_its_revisions`.

### TASK-055 — Project store functions and commands

- [x] **Done**
- **Work Item:** WI-026
- **Depends on:** TASK-054
- **Acceptance criteria:** AC-FR019-01
- **Action:** Files: create `src-tauri/src/config/projects.rs`, `src-tauri/src/commands/projects.rs`; modify `commands/mod.rs`, `lib.rs`. Functions: `create_project`, `list_projects` (name, revision count, last date, latest overall), `rename_project`, `delete_project`. Names are trimmed, non-empty, unique, at most 120 characters. Tests: `create_and_list_a_project`, `a_duplicate_or_empty_name_is_refused`, `rename_keeps_the_revisions`, `delete_removes_the_project`.


## WI-027 — Content fingerprint and duplicate refusal

- [x] **Done** (checked only when every task below is checked)

Parent: FR-021. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-056 — Content and section fingerprints

- [x] **Done**
- **Work Item:** WI-027
- **Depends on:** WI-010 (complete), WI-026
- **Acceptance criteria:** AC-FR021-01
- **Action:** `sha2` approved by gamug on 2026-12-03 (`adr-016`). Files: create `src-tauri/src/parser/fingerprint.rs`; modify `parser/mod.rs`, `Cargo.toml`. `fingerprint(document) -> Fingerprint { whole, sections }` hashes the normalized text (Unicode NFC not required; lowercase, whitespace collapsed). Tests: `same_text_in_pdf_and_docx_has_the_same_whole_hash`, `whitespace_and_case_changes_do_not_change_the_hash`, `one_changed_word_changes_the_hash_and_only_its_section`, `no_text_is_returned_only_hashes`.

### TASK-057 — Refuse a duplicate before any cost or LLM call

- [x] **Done**
- **Work Item:** WI-027
- **Depends on:** TASK-056, TASK-055
- **Acceptance criteria:** AC-FR021-01
- **Action:** Files: modify `src-tauri/src/commands/evaluation.rs`, `src/services/evaluation.ts`, `src/pages/Home.tsx`. When a project is selected, the estimate command compares the whole hash with the project's revisions and returns `Duplicate { revision_id, created_at, label }`; the run command checks again. Home shows `This content is already in revision <label> (<date>).` Tests: `a_duplicate_is_refused_and_names_the_revision`, `a_duplicate_makes_no_llm_call`, `the_same_content_in_another_project_is_accepted`, `a_duplicate_is_refused_before_the_cost_estimate`.


## WI-028 — Save revisions from the evaluation flow

- [x] **Done** (checked only when every task below is checked)

Parent: FR-020. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-058 — Store a revision when an evaluation completes

- [x] **Done**
- **Work Item:** WI-028
- **Depends on:** WI-026, WI-027
- **Acceptance criteria:** AC-FR020-01
- **Action:** Files: modify `src-tauri/src/config/history.rs`, `commands/evaluation.rs`. Reuse the evidence-stripping of `save_evaluation`. A revision is stored only for a complete run in a project, ignoring `persist_evaluations`; outside a project the old rule stays. A retry of a failed step updates the same revision instead of adding one (this fixes the ADR-014 trade-off for projects). Tests: `a_complete_run_in_a_project_adds_a_revision_with_persistence_off`, `a_failed_or_partial_run_adds_none`, `no_evidence_or_document_text_is_stored`, `a_retried_step_updates_the_same_revision`, `a_run_outside_a_project_still_follows_the_toggle`.

### TASK-059 — Choose the project and label on Home

- [x] **Done**
- **Work Item:** WI-028
- **Depends on:** TASK-058
- **Acceptance criteria:** AC-FR020-01
- **Action:** Files: modify `src/pages/Home.tsx`, `src/services/evaluation.ts`; create `src/components/ProjectPicker.tsx`. A selector (`No project` by default, then the projects) and an optional revision label. Tests: `the_run_uses_the_chosen_project`, `no_project_keeps_the_old_flow`, `the_label_is_sent_with_the_run`.


## WI-029 — Project manager screen

- [x] **Done** (checked only when every task below is checked)

Parent: FR-019. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-060 — Projects page: list, create, rename, delete

- [x] **Done**
- **Work Item:** WI-029
- **Depends on:** WI-026
- **Acceptance criteria:** AC-FR019-01
- **Action:** Files: create `src/pages/Projects.tsx`, `src/services/projects.ts`; modify `src/App.tsx`. Tests: `the_page_lists_projects_with_count_and_latest_score`, `creating_a_project_adds_it_to_the_list`, `a_refused_name_shows_why`, `deleting_asks_for_confirmation_first`.

### TASK-061 — Open a project

- [x] **Done**
- **Work Item:** WI-029
- **Depends on:** TASK-060
- **Acceptance criteria:** AC-FR019-01
- **Action:** Files: create `src/pages/ProjectDetail.tsx`; modify `src/App.tsx`. Shows the project's name, its revisions as a list and a `New revision` action that goes to Home with the project selected. Tests: `opening_a_project_shows_its_revisions`, `new_revision_preselects_the_project`.


## WI-030 — Revision history timeline

- [x] **Done** (checked only when every task below is checked)

Parent: FR-022. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-062 — Timeline data command

- [x] **Done**
- **Work Item:** WI-030
- **Depends on:** WI-028
- **Acceptance criteria:** AC-FR022-01
- **Action:** Files: modify `src-tauri/src/config/projects.rs`, `commands/projects.rs`. `project_timeline(project_id)` returns `[ { revision_id, created_at, label, overall } ]` ordered by date with no payload. `get_revision(revision_id)` returns the stored report. Tests: `the_timeline_is_ordered_by_date`, `the_timeline_carries_no_payload`, `get_revision_returns_the_stored_report`.

### TASK-063 — Timeline component

- [x] **Done**
- **Work Item:** WI-030
- **Depends on:** TASK-062, TASK-061
- **Acceptance criteria:** AC-FR022-01
- **Action:** Files: create `src/components/Timeline.tsx`; modify `src/pages/ProjectDetail.tsx`. SVG, no chart library: points spaced by date, overall score on the vertical axis, label and date under each point, keyboard-focusable points, selection of one (shows its evaluation) or two (enables Compare). Tests: `three_revisions_show_three_ordered_points`, `selecting_a_point_shows_its_evaluation`, `selecting_two_points_enables_compare`, `points_are_reachable_by_keyboard`. Manual check in the real window.


## WI-031 — Compare two revisions

- [x] **Done** (checked only when every task below is checked)

Parent: FR-023. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-064 — Local comparison of two revisions

- [x] **Done**
- **Work Item:** WI-031
- **Depends on:** WI-028
- **Acceptance criteria:** AC-FR023-01
- **Action:** Files: create `src-tauri/src/config/compare.rs`; modify `commands/projects.rs`. `compare_revisions(a, b)` returns the overall delta, a delta per step, a delta per metric, and `changed | unchanged | added | removed` per section from the section hashes. No LLM. Tests: `deltas_are_b_minus_a`, `swapping_the_revisions_flips_the_signs`, `unchanged_sections_are_flagged_by_hash`, `a_step_not_found_in_one_side_is_reported_not_zero`, `compare_makes_no_llm_call`.

### TASK-065 — Comparison screen

- [x] **Done**
- **Work Item:** WI-031
- **Depends on:** TASK-064, TASK-063
- **Acceptance criteria:** AC-FR023-01
- **Action:** Files: create `src/components/CompareView.tsx`; modify `src/pages/ProjectDetail.tsx`. Two-column view with the score and metric deltas, improvements and regressions marked by symbol as well as colour, and the changed sections listed. Tests: `improvements_and_regressions_are_marked_with_text_not_only_colour`, `changed_sections_are_listed`, `the_view_shows_which_revision_is_older`.


## WI-032 — Delete a revision

- [x] **Done** (checked only when every task below is checked)

Parent: FR-024. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-066 — Delete a revision (backend)

- [x] **Done**
- **Work Item:** WI-032
- **Depends on:** WI-030
- **Acceptance criteria:** AC-FR024-01
- **Action:** Files: modify `src-tauri/src/config/projects.rs`, `commands/projects.rs`. `delete_revision(revision_id)`. Tests: `deleting_a_revision_leaves_the_others`, `the_deleted_content_can_be_evaluated_again`, `deleting_an_unknown_revision_reports_it`.

### TASK-067 — Delete a revision (timeline)

- [x] **Done**
- **Work Item:** WI-032
- **Depends on:** TASK-066
- **Acceptance criteria:** AC-FR024-01
- **Action:** Files: modify `src/components/Timeline.tsx`, `src/pages/ProjectDetail.tsx`. A `Delete revision` action on the selected point with a confirmation naming its date and label. Tests: `delete_asks_for_confirmation_with_the_date`, `confirming_removes_the_point`, `cancelling_changes_nothing`.


## WI-033 — Clone a project

- [x] **Done** (checked only when every task below is checked)

Parent: FR-025. Proposed 2026-12-03; gate cleared 2026-12-03 (`PLAN.md`, Projects and revision history).

### TASK-068 — Clone a project (backend)

- [x] **Done**
- **Work Item:** WI-033
- **Depends on:** WI-026
- **Acceptance criteria:** AC-FR025-01
- **Action:** Files: modify `src-tauri/src/config/projects.rs`, `commands/projects.rs`. `clone_project(source_id, new_name)` copies the project and its revisions in one transaction, keeping dates and hashes and setting `cloned_from`. Tests: `the_clone_has_the_same_revisions`, `editing_the_clone_does_not_change_the_source`, `the_clone_refuses_a_copied_content`, `a_failed_clone_leaves_nothing_behind`.

### TASK-069 — Clone action in the project manager

- [x] **Done**
- **Work Item:** WI-033
- **Depends on:** TASK-068, TASK-060
- **Acceptance criteria:** AC-FR025-01
- **Action:** Files: modify `src/pages/Projects.tsx`, `src/services/projects.ts`. A `Clone` action that asks for the new name (prefilled `<name> copy`). Tests: `clone_asks_for_a_name_and_adds_the_project`, `a_refused_name_shows_why`.


# Comparison reports and revision chat (approved 2026-12-03; the crate and model choice waits for the TASK-073 spike)


## WI-034 — Revision text storage

- [x] **Done** (checked only when every task below is checked)

Parent: FR-028. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-070 — Migration 004 and the chunk store

- [x] **Done**
- **Work Item:** WI-034
- **Depends on:** WI-026
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `src-tauri/migrations/004_revision_text.sql`; modify `config/store.rs`. Tables `revision_chunks(id, revision_id REFERENCES revisions ON DELETE CASCADE, ordinal, section, text)` and `revision_index(revision_id PRIMARY KEY REFERENCES revisions ON DELETE CASCADE, state, model, error, updated_at)`; store functions to write the chunks of a revision in one transaction, read them in order, read the text of a section, and set the state. Schema version becomes 4 (update `tests/settings_store.rs`). Gate: `adr-017` and the schema change approved. Tests: `migration_004_applies_once_on_an_existing_database`, `existing_revisions_are_untouched`, `deleting_a_revision_removes_its_chunks_and_index_row`, `a_section_text_is_its_chunks_joined_in_order`, `chunks_are_written_in_one_transaction`.

### TASK-071 — Chunker

- [x] **Done**
- **Work Item:** WI-034
- **Depends on:** TASK-070
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `src-tauri/src/parser/chunk.rs`; modify `parser/mod.rs`. `chunk(document) -> Vec<Chunk { section, ordinal, text }>` keeps paragraphs whole, targets about 900 characters, never crosses a section, splits a longer paragraph at sentence ends, and does not overlap, so joining a section's chunks gives its text. Tests: `chunks_never_cross_a_section`, `joining_the_chunks_gives_the_section_text`, `a_long_paragraph_is_split_at_sentence_ends`, `a_document_with_no_text_gives_no_chunks`, `the_same_document_gives_the_same_chunks`.


## WI-035 — Local embedder

- [x] **Done** (checked only when every task below is checked)

Parent: FR-028. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-072 — Embedder trait and the fake embedder

- [x] **Done**
- **Work Item:** WI-035
- **Depends on:** TASK-071
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `src-tauri/src/embed/mod.rs` and `embed/fake.rs`; modify `lib.rs`. `trait Embedder { fn dimension(&self) -> usize; fn model_id(&self) -> &str; fn embed(&self, texts: &[String]) -> Result<Vec<Vec<f32>>, EmbedError>; }` and a deterministic fake (hashed word counts, normalized) for every other test. Tests: `the_same_text_gives_the_same_vector`, `vectors_are_normalized_and_have_the_stated_dimension`, `related_texts_are_closer_than_unrelated_ones`.

### TASK-073 — ONNX embedder (spike, then implementation)

- [x] **Done**
- **Work Item:** WI-035
- **Depends on:** TASK-072
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: modify `src-tauri/Cargo.toml`; create `src-tauri/src/embed/onnx.rs`. First a short spike: try a small multilingual sentence model (candidate: a 384-dimension multilingual e5 or MiniLM model in ONNX) with the `ort` crate and `tokenizers`, measure the size, the load time and the time to embed a 30-page document on a laptop CPU, and record the numbers in `adr-019`. Then stop for the owner to confirm the crates, the model and the installer size (gate). Then implement `OnnxEmbedder` (batching, mean pooling, normalization, intra-op threads limited to 2 so the interface stays responsive). The model file is not committed. Tests: `a_missing_model_file_gives_a_clear_error`, `a_model_with_a_wrong_checksum_is_refused`, and one `#[ignore]` test `embeds_a_sentence_to_the_model_dimension` that runs only where the model is present.

### TASK-074 — Ship the model in the installer

- [x] **Done**
- **Work Item:** WI-035
- **Depends on:** TASK-073
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `scripts/fetch-model.mjs`; modify `src-tauri/tauri.conf.json`, `.github/workflows/ci.yml`, `.gitignore`. The script downloads the model once at build time, verifies its SHA-256 against a value in the repository and writes it to `src-tauri/resources/models/` (ignored by git); `tauri.conf.json` lists it as a resource; the `bundle` job runs the script before building. The runtime never downloads anything. Tests: `the_script_rejects_a_wrong_checksum`, `the_resource_list_includes_the_model`.


## WI-036 — Vector store

- [x] **Done** (checked only when every task below is checked)

Parent: FR-028. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-075 — sqlite-vec and migration 005

- [x] **Done**
- **Work Item:** WI-036
- **Depends on:** TASK-073, TASK-070
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: modify `src-tauri/Cargo.toml`, `config/store.rs`; create `migrations/005_vectors.sql` and `src-tauri/src/config/vectors.rs`. Register `sqlite-vec` for every connection when the store opens, create `chunk_vectors` as a `vec0` table (`chunk_id`, `revision_id` as partition key, `embedding float[N]` with N from `adr-019`), and add `put_vectors` and `nearest(revision_id, vector, k)`. Gate: `adr-018` and the crate approved; check the C build on the Windows CI image. Tests: `the_extension_loads_when_the_store_opens`, `nearest_returns_the_closest_chunks_first`, `search_is_limited_to_one_revision`, `a_vector_of_the_wrong_size_is_refused`.

### TASK-076 — Delete and clone chunks and vectors

- [x] **Done**
- **Work Item:** WI-036
- **Depends on:** TASK-075
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: modify `config/projects.rs`. `delete_revision` and `delete_project` also delete the vectors (virtual tables have no cascade); `clone_project` copies chunks, vectors and index state in the same transaction. Tests: `deleting_a_revision_removes_its_vectors`, `deleting_a_project_removes_all_its_vectors`, `a_clone_carries_chunks_vectors_and_state`, `a_failed_clone_leaves_no_vectors_behind`.


## WI-037 — Background indexing

- [x] **Done** (checked only when every task below is checked)

Parent: FR-028. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-077 — Index a revision

- [x] **Done**
- **Work Item:** WI-037
- **Depends on:** TASK-071, TASK-072, TASK-076
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `src-tauri/src/config/indexing.rs`. `index_revision(store, embedder, revision_id, document)` sets `indexing`, chunks, embeds in batches, writes chunks and vectors in one transaction, sets `ready`; on any error it writes nothing and sets `failed` with the message. No LLM call. Tests: `a_ready_index_has_a_vector_for_every_chunk`, `an_embedder_failure_leaves_no_partial_rows_and_marks_failed`, `indexing_again_replaces_the_old_chunks`, `indexing_makes_no_llm_call`, `a_revision_deleted_while_indexing_leaves_no_rows` (chunks and vectors are written in one transaction, chunks first, so a deleted revision makes the chunk insert fail on its foreign key and nothing is left, including vectors).

### TASK-078 — Background worker

- [x] **Done**
- **Work Item:** WI-037
- **Depends on:** TASK-077, TASK-058
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: create `src-tauri/src/config/index_worker.rs`; modify `commands/evaluation.rs`, `lib.rs`. After the revision row is saved and the evaluation result is returned, enqueue the revision (state `pending`, document held in memory) to one worker thread that runs `index_revision` at low priority and emits an `index-state` event. At startup, `pending` and `indexing` rows with no document are marked `failed: interrupted` so the user can retry through `WI-038`; a retry from the same session reuses the held document. Deleting a revision cancels its job. Tests: `the_evaluation_returns_before_indexing_finishes` (an embedder that waits for a signal), `a_failed_index_does_not_fail_the_evaluation`, `deleting_a_revision_cancels_its_job`, `an_interrupted_index_is_marked_at_startup`, `jobs_run_one_at_a_time`.

### TASK-079 — Index status in the revision list

- [x] **Done**
- **Work Item:** WI-037
- **Depends on:** TASK-078, TASK-061
- **Acceptance criteria:** AC-FR028-01
- **Action:** Files: modify `src/pages/ProjectDetail.tsx`, `src/services/projects.ts`; create `src/components/IndexStatus.tsx`. Show `Indexing…`, `Ready for chat` or `Indexing failed — Retry` beside each revision, updated by the `index-state` event, never blocking any other action. Tests: `the_status_follows_the_event`, `a_failed_index_offers_retry`, `nothing_else_is_disabled_while_indexing`. Manual check in the real window.


## WI-038 — Add text to an older revision

- [x] **Done** (checked only when every task below is checked)

Parent: FR-031. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-080 — Add text to an older revision (backend)

- [x] **Done**
- **Work Item:** WI-038
- **Depends on:** TASK-077
- **Acceptance criteria:** AC-FR031-01
- **Action:** Files: modify `commands/projects.rs`, `config/indexing.rs`. `index_revision_from_file(revision_id, path)` extracts the file with the existing parser, computes the fingerprint and accepts it only if the whole-text hash equals the revision's, then enqueues indexing; otherwise `This file is not the one this revision was made from.` Tests: `the_matching_file_is_indexed`, `a_different_file_is_refused_with_a_message`, `a_revision_that_already_has_text_is_not_indexed_twice`.

### TASK-081 — Add text to an older revision (screen)

- [x] **Done**
- **Work Item:** WI-038
- **Depends on:** TASK-080, TASK-079
- **Acceptance criteria:** AC-FR031-01
- **Action:** Files: modify `src/pages/ProjectDetail.tsx`. A revision with no text shows `Add text from the file…`, which opens the file picker. Tests: `the_action_appears_only_for_a_revision_without_text`, `a_refused_file_shows_the_reason`.


## WI-039 — Deeper local comparison

- [x] **Done** (checked only when every task below is checked)

Parent: FR-026. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-082 — Section text diff

- [x] **Done**
- **Work Item:** WI-039
- **Depends on:** TASK-070, TASK-064
- **Acceptance criteria:** AC-FR026-01
- **Action:** Files: create `src-tauri/src/config/section_diff.rs`; modify `config/compare.rs`. For each changed section, a paragraph-level diff of the two revisions' section texts (longest common subsequence on normalized paragraphs): paragraphs added, removed and kept, words in each revision and the change, and the added and removed paragraphs themselves (the view shows a bounded number). Tests: `an_added_paragraph_is_reported_as_added`, `a_removed_paragraph_is_reported_as_removed`, `an_unchanged_section_has_no_diff`, `word_counts_are_per_revision_and_the_delta_is_b_minus_a`, `a_very_long_section_is_diffed_within_a_time_bound`.

### TASK-083 — Finding changes between revisions

- [x] **Done**
- **Work Item:** WI-039
- **Depends on:** TASK-064
- **Acceptance criteria:** AC-FR026-01
- **Action:** Files: create `src-tauri/src/config/finding_match.rs`; modify `config/compare.rs`. For each step, match the findings of the stored evaluations of the two revisions by normalized word overlap above a fixed threshold: `resolved` (only in the older), `new` (only in the newer), `remaining` (in both). No LLM. Tests: `a_finding_present_only_in_the_older_revision_is_resolved`, `a_finding_present_only_in_the_newer_revision_is_new`, `a_reworded_finding_is_matched_as_remaining`, `swapping_the_revisions_swaps_resolved_and_new`, `a_step_without_findings_in_both_has_no_changes`.

### TASK-084 — Comparison guards and the no-text fallback

- [x] **Done**
- **Work Item:** WI-039
- **Depends on:** TASK-082, TASK-083
- **Acceptance criteria:** AC-FR026-01
- **Action:** Files: modify `config/compare.rs`, `commands/projects.rs`. Refuse the same revision twice, revisions of two projects, and an unknown revision, each with its reason; when either revision has no stored text return the hash-based result with `text_available: false` and a reason; handle sections that exist in only one revision, moved sections, and revisions with different sets of steps. The result is the same whatever order the two are given apart from the signs. Tests: `the_same_revision_twice_is_refused`, `revisions_of_two_projects_are_refused`, `an_unknown_revision_is_reported`, `a_revision_without_text_falls_back_to_hashes_and_says_why`, `a_section_present_in_only_one_revision_is_added_or_removed`, `a_moved_section_is_not_reported_as_changed`, `the_order_only_flips_the_signs`.

### TASK-085 — Comparison view: text changes and findings

- [x] **Done**
- **Work Item:** WI-039
- **Depends on:** TASK-084, TASK-065
- **Acceptance criteria:** AC-FR026-01
- **Action:** Files: modify `src/components/CompareView.tsx`, `src/services/projects.ts`. Under each changed section show the counts and the added and removed paragraphs (collapsed, marked by symbol and text as well as colour), and for each step the resolved, new and remaining findings; show the fallback reason when text is not available. Tests: `a_changed_section_lists_added_and_removed_paragraphs`, `findings_are_grouped_as_resolved_new_and_remaining`, `the_fallback_reason_is_shown_when_text_is_missing`, `marks_are_not_only_colour`.


## WI-040 — Change report of each section (backend)

- [x] **Done** (checked only when every task below is checked)

Parent: FR-027. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-086 — Section change report: skill and schema

- [x] **Done**
- **Work Item:** WI-040
- **Depends on:** TASK-084, TASK-033
- **Acceptance criteria:** AC-FR027-01
- **Action:** Files: create `prompts/compare-section.md` (with a `version:` line, like the step prompts) and `src-tauri/src/config/change_report.rs`. One call takes the two versions of one section and the two step evaluations of that section and returns JSON `{ summary, improvements[], regressions[], open_issues[] }`, validated like the step answers (malformed JSON retried once, then the section fails). The prompt contains only that section. Tests with the mock provider: `a_valid_answer_is_parsed`, `malformed_json_is_retried_then_fails_the_section`, `the_prompt_contains_only_the_two_versions_of_that_section`, `an_empty_improvements_list_is_accepted`, `the_api_key_is_never_in_the_prompt`.

### TASK-087 — Change reports: estimate, run and storage

- [x] **Done**
- **Work Item:** WI-040
- **Depends on:** TASK-086, TASK-084
- **Acceptance criteria:** AC-FR027-01
- **Action:** Files: create `migrations/006_comparison_reports.sql`; modify `config/change_report.rs`, `commands/projects.rs`, `lib.rs`. Table `comparison_reports(revision_a, revision_b, section, report, created_at)` with both revisions `ON DELETE CASCADE`. `estimate_change_reports(a, b)` returns the number of calls, tokens and cost; `write_change_reports(a, b, confirmed)` refuses without confirmation, calls once per changed section, none for unchanged, keeps successes when a section fails, reuses stored reports, and emits progress. Gate: the schema change approved. Tests: `three_changed_and_two_unchanged_sections_make_three_calls`, `nothing_is_called_without_confirmation`, `a_failed_section_does_not_lose_the_others`, `a_stored_report_is_reused_with_no_call`, `deleting_a_revision_deletes_its_reports`, `a_revision_without_text_is_refused_for_reports`, `a_retry_calls_only_the_failed_section`.


## WI-041 — Change report of each section (screen)

- [x] **Done** (checked only when every task below is checked)

Parent: FR-027. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-088 — Change reports in the comparison view

- [x] **Done**
- **Work Item:** WI-041
- **Depends on:** TASK-087, TASK-085
- **Acceptance criteria:** AC-FR027-01
- **Action:** Files: modify `src/components/CompareView.tsx`, `src/services/projects.ts`. A `Write change reports` button shows the estimate and asks for confirmation; each changed section then shows its report (summary, improvements, regressions, open issues) as it arrives, a spinner while pending, and `Retry` on a failed one; stored reports are shown on open without any button. Tests: `the_button_shows_the_estimate_before_any_call`, `cancelling_makes_no_call`, `reports_appear_section_by_section`, `a_failed_section_offers_retry_and_keeps_the_others`, `stored_reports_are_shown_on_open`. Manual check in the real window.


## WI-042 — Retrieval and answering (backend)

- [x] **Done** (checked only when every task below is checked)

Parent: FR-029. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-089 — Retrieve the chunks for a question

- [x] **Done**
- **Work Item:** WI-042
- **Depends on:** TASK-077
- **Acceptance criteria:** AC-FR029-01
- **Action:** Files: create `src-tauri/src/config/rag.rs`. `retrieve(store, embedder, revision_id, question, k)` embeds the question, takes the nearest chunks of that revision, drops those below a similarity threshold and returns them with section and position. Tests: `the_nearest_chunks_of_that_revision_only_are_returned`, `a_question_with_no_close_chunk_returns_nothing`, `the_number_of_chunks_is_bounded_by_k`, `an_index_that_is_not_ready_is_refused_with_the_reason`.

### TASK-090 — Answer a question about a revision

- [x] **Done**
- **Work Item:** WI-042
- **Depends on:** TASK-089, TASK-032
- **Acceptance criteria:** AC-FR029-01
- **Action:** Files: modify `config/rag.rs`, `commands/projects.rs`, `lib.rs`. `ask_revision(revision_id, question, confirmed)` builds the prompt (answer only from the excerpts, name the section, say when the excerpts do not answer), sends only the retrieved chunks and the question through the provider, and returns `{ answer, sources: [section] }`. With no relevant chunk it answers `The document does not answer this.` locally with no call. Without `confirmed` it asks for confirmation first. Tests with the mock provider: `only_the_retrieved_excerpts_and_the_question_are_sent`, `the_whole_document_is_never_sent`, `an_unrelated_question_makes_no_call`, `the_answer_carries_its_sections`, `a_provider_error_is_reported`, `no_call_without_confirmation`, `the_api_key_is_never_in_the_prompt`.


## WI-043 — Chat tab

- [x] **Done** (checked only when every task below is checked)

Parent: FR-029. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-091 — Chat tab

- [x] **Done**
- **Work Item:** WI-043
- **Depends on:** TASK-090, TASK-063
- **Acceptance criteria:** AC-FR029-01
- **Action:** Files: create `src/components/RevisionChat.tsx`; modify `src/pages/ProjectDetail.tsx`, `src/services/projects.ts`. A revision shows tabs `Evaluation` and `Chat`; the chat has a message list, an input sent with Enter, a busy state, the sections under each answer, and a disabled state that explains `Indexing…`, `Indexing failed` or `No text stored` and links to the action that fixes it. Tests: `a_question_shows_the_answer_and_its_sections`, `the_input_is_disabled_with_the_reason_while_indexing`, `enter_sends_and_shift_enter_adds_a_line`, `the_tab_for_a_revision_without_text_explains_how_to_add_it`. Manual check in the real window.

### TASK-092 — Chat consent notice and errors

- [x] **Done**
- **Work Item:** WI-043
- **Depends on:** TASK-091
- **Acceptance criteria:** AC-FR029-01
- **Action:** Files: modify `src/components/RevisionChat.tsx`. The first question of a session shows what is sent (the question and a few excerpts, never the whole file) and the DeepSeek name, and asks once; errors (no key, network, provider) show the reason with a `Retry` that resends the same question. Tests: `the_first_question_asks_for_confirmation_once`, `cancelling_sends_nothing`, `an_error_shows_the_reason_and_retry_resends_the_question`.


## WI-044 — Keep the chat with the revision

- [x] **Done** (checked only when every task below is checked)

Parent: FR-030. Proposed and approved 2026-12-03 (`PLAN.md`, Comparison reports and revision chat).

### TASK-093 — Store the chat

- [x] **Done**
- **Work Item:** WI-044
- **Depends on:** TASK-090, TASK-070
- **Acceptance criteria:** AC-FR030-01
- **Action:** Files: create `migrations/007_chat.sql`; modify `config/rag.rs`, `commands/projects.rs`. Table `chat_messages(id, revision_id REFERENCES revisions ON DELETE CASCADE, role, content, sources JSON, created_at)`; `chat_history(revision_id)` and `clear_chat(revision_id)`; every question and answer is stored; `clone_project` does not copy chat. Gate: the schema change approved. Tests: `history_is_per_revision`, `history_survives_a_restart`, `clearing_removes_only_that_revisions_messages`, `deleting_a_revision_removes_its_chat`, `a_clone_starts_with_no_chat`.

### TASK-094 — Recent turns as context

- [x] **Done**
- **Work Item:** WI-044
- **Depends on:** TASK-093
- **Acceptance criteria:** AC-FR030-01
- **Action:** Files: modify `config/rag.rs`. A follow-up question is sent with the last three exchanges, bounded by a token budget, and retrieval uses the follow-up joined with the previous question so "and the second one?" finds the right chunks. Tests: `a_follow_up_carries_the_last_three_exchanges`, `the_history_is_trimmed_to_the_budget`, `retrieval_for_a_follow_up_uses_the_previous_question`, `an_empty_history_sends_only_the_question`.

### TASK-095 — Reload and clear the chat

- [x] **Done**
- **Work Item:** WI-044
- **Depends on:** TASK-093, TASK-091
- **Acceptance criteria:** AC-FR030-01
- **Action:** Files: modify `src/components/RevisionChat.tsx`, `src/services/projects.ts`. Open the revision, see its earlier messages; `Clear chat` asks first and then empties it. Tests: `earlier_messages_are_shown_when_the_revision_opens`, `clear_chat_asks_first`, `clearing_empties_the_list`, `cancelling_keeps_the_messages`.

## WI-045 — Revisions without a project (backend)

- [x] **Done** (checked only when every task below is checked)

Parent: FR-032. Proposed and approved 2026-12-04 (`PLAN.md`, Workspace redesign).

### TASK-096 — SDD artifacts for the workspace redesign

- [x] **Done**
- **Work Item:** WI-045
- **Depends on:** TASK-095
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: modify `SPEC.md`, `PLAN.md`, `TASKS.md`, `CHANGELOG.md`, `docs/PRODUCT.md`, `.gitignore`; add the design and the stage 1 plan under `docs/superpowers/`. Tests: the SDD validators and `pnpm run precommit` pass.

### TASK-097 — Migration 008 and a foreign-key-safe migrate

- [x] **Done**
- **Work Item:** WI-045
- **Depends on:** TASK-096
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: create `migrations/008_revisions_without_project.sql`; modify `config/store.rs`. `revisions.project_id` becomes nullable by rebuilding the table with foreign keys off and a foreign-key check before commit. Gate: the schema change approved 2026-12-04. Tests: `a_version_7_database_keeps_every_row_through_the_upgrade`, `a_revision_can_be_stored_without_a_project_after_the_upgrade`, `a_fresh_database_is_at_version_8`, `foreign_keys_are_on_again_after_the_migrations`, `a_migration_that_breaks_a_foreign_key_is_not_committed`.

### TASK-098 — Unfiled revisions in the store and the queries

- [x] **Done**
- **Work Item:** WI-045
- **Depends on:** TASK-097
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: modify `config/store.rs`, `config/projects.rs`, `config/history.rs`, `config/compare.rs`, `commands/projects.rs`, `commands/indexing.rs`, `lib.rs`. Project arguments become `Option<i64>`; `list_revisions` returns `RevisionRow`; a revision with no project cannot be compared. Tests: `an_unfiled_revision_is_listed_in_the_unfiled_timeline_and_in_no_project`, `list_revisions_returns_project_and_unfiled_rows_without_the_payload`, `the_same_content_is_refused_twice_in_unfiled_but_allowed_in_a_project`, `deleting_a_project_leaves_unfiled_revisions`, `cloning_a_project_does_not_copy_unfiled_revisions_or_chat`, `two_unfiled_revisions_cannot_be_compared`, `an_unfiled_and_a_project_revision_cannot_be_compared`, `index_states_can_be_listed_for_unfiled`.

### TASK-099 — Move and rename a revision

- [x] **Done**
- **Work Item:** WI-045
- **Depends on:** TASK-098
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: modify `config/projects.rs`, `commands/projects.rs`, `lib.rs`. `move_revision(revision_id, project_id)` and `rename_revision(revision_id, label)`. Tests: `a_revision_moves_from_unfiled_into_a_project_and_back`, `moving_refuses_a_project_that_already_has_the_same_content_and_changes_nothing`, `moving_to_the_project_it_is_already_in_is_a_no_op`, `moving_to_a_project_that_does_not_exist_is_refused`, `moving_deletes_the_comparison_reports_of_that_revision_only`, `moving_keeps_the_chat_the_text_and_the_index_of_the_revision`, `renaming_trims_and_clears_a_blank_name_to_none`, `renaming_refuses_a_name_over_120_characters`, `renaming_a_missing_revision_is_refused`.

### TASK-100 — Always store; remove the persistence setting

- [x] **Done**
- **Work Item:** WI-045
- **Depends on:** TASK-098
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: modify `commands/evaluation.rs`, `config/history.rs`, `skill/run.rs`, `lib.rs`, `src/pages/Settings.tsx`, `src/services/settings.ts`, `src/services/evaluation.ts`, `src/types/evaluation.ts`. Every evaluation is stored as a revision (Unfiled when no project) and the report carries `revision_id`; the setting and its commands are removed. Tests: `an_evaluation_with_no_project_is_stored_as_an_unfiled_revision_and_reports_its_id`, `an_evaluation_in_a_project_reports_the_id_of_its_revision`, `an_incomplete_evaluation_stores_nothing_and_has_no_revision_id`, `retrying_a_step_updates_the_unfiled_revision_it_created`, `the_same_file_twice_with_no_project_is_refused_with_the_duplicate_sentence`, `the_settings_page_has_no_save_locally_switch`.

## WI-046 — Revision and project actions

- [x] **Done** (checked only when every task below is checked)

Parent: FR-033. Proposed and approved 2026-12-04 (`PLAN.md`, Workspace redesign).

### TASK-101 — Services and the revision actions

- [x] **Done**
- **Work Item:** WI-046
- **Depends on:** TASK-099, TASK-100
- **Acceptance criteria:** AC-FR033-01
- **Action:** Files: modify `src/services/projects.ts`; create `src/lib/selection.ts`, `src/components/RevisionActions.tsx`. Rename, move to a project or Unfiled (or a new project) and delete. Tests: `rename_saves_the_trimmed_name_and_calls_onChanged`, `rename_shows_the_backend_reason_and_keeps_the_form_open`, `move_to_unfiled_calls_moveRevision_with_null`, `move_to_a_new_project_creates_it_then_moves_the_revision`, `a_move_refused_for_duplicate_content_shows_the_reason_and_changes_nothing`, `delete_asks_first_and_keep_it_is_focused`, `delete_confirmed_calls_deleteRevision_then_onDeleted`, `escape_closes_the_menu_variant_and_returns_focus_to_its_button`.

### TASK-102 — The revision workspace

- [x] **Done**
- **Work Item:** WI-046
- **Depends on:** TASK-101
- **Acceptance criteria:** AC-FR033-01
- **Action:** Files: create `src/hooks/useIndexStates.ts`, `src/components/RevisionWorkspace.tsx`. Header with the revision actions; tabs Report, Compare (a Compare with picker) and Chat. Tests: `the_report_tab_shows_the_stored_evaluation`, `the_export_panel_is_shown_only_when_exportable`, `an_unfiled_revision_explains_that_it_cannot_be_compared`, `choosing_a_sibling_shows_the_comparison_with_the_older_revision_first`, `the_compare_picker_lists_only_revisions_of_the_same_project`, `the_chat_stays_mounted_when_the_tab_changes`, `arrow_keys_move_between_tabs_and_focus_follows`, `the_header_shows_unfiled_or_the_project_name`.

### TASK-103 — The project overview and project actions

- [x] **Done**
- **Work Item:** WI-046
- **Depends on:** TASK-101
- **Acceptance criteria:** AC-FR033-01
- **Action:** Files: create `src/components/ProjectActions.tsx`, `src/components/ProjectOverview.tsx`. Rename, clone and delete a project; the timeline and the revision list. Tests: `rename_clone_and_delete_use_the_same_wording_and_reasons_as_before`, `delete_names_how_many_revisions_go_with_the_project`, `a_clone_is_offered_with_a_copy_name_and_calls_onCloned_with_the_new_id`, `the_overview_lists_the_revisions_and_opening_one_calls_onOpenRevision`, `an_empty_project_says_no_revisions_yet_and_still_offers_new_revision`, `new_revision_calls_onNewEvaluation_with_the_project_id`.

## WI-047 — Sidebar, new evaluation screen and shell

- [x] **Done** (checked only when every task below is checked)

Parent: FR-033. Proposed and approved 2026-12-04 (`PLAN.md`, Workspace redesign).

### TASK-104 — The sidebar

- [x] **Done**
- **Work Item:** WI-047
- **Depends on:** TASK-102, TASK-103
- **Acceptance criteria:** AC-FR033-01
- **Action:** Files: create `src/components/Sidebar.tsx`. Search, Unfiled first, collapsed projects, row menus. Tests: `unfiled_is_first_with_its_count_and_projects_follow_newest_first`, `only_the_open_project_is_expanded_at_first`, `a_group_header_toggles_its_revisions_and_reports_aria_expanded`, `search_filters_by_project_name_revision_label_and_file_name_ignoring_case`, `a_match_inside_a_collapsed_project_opens_it`, `a_search_with_no_match_says_nothing_matches_and_keeps_the_input_focused`, `clearing_the_search_restores_the_previous_expansion`, `selecting_a_row_calls_onSelect_and_marks_it_current`, `the_row_menu_opens_with_the_actions_and_escape_closes_it_and_returns_focus`, `new_evaluation_carries_the_open_project`, `thirty_projects_with_five_revisions_each_render_only_the_expanded_ones`.

### TASK-105 — The new evaluation screen

- [x] **Done**
- **Work Item:** WI-047
- **Depends on:** TASK-100
- **Acceptance criteria:** AC-FR032-01
- **Action:** Files: create `src/pages/NewEvaluation.tsx`. Save to: a project, Unfiled or a new project; a finished run reports its revision. Tests: `save_to_defaults_to_the_open_project_or_unfiled`, `a_new_project_is_created_before_the_run_and_used_for_it`, `a_finished_run_calls_onFinished_with_the_revision_id_and_the_chosen_project`, `a_run_that_could_not_be_saved_stays_on_the_screen_with_the_save_error`, `a_duplicate_is_refused_with_the_backend_sentence_and_the_form_stays`, `failed_steps_can_be_retried_and_then_finish_on_the_revision`, and the cases ported from `Home.test.tsx`.

### TASK-106 — The shell, and the old pages removed

- [x] **Done**
- **Work Item:** WI-047
- **Depends on:** TASK-104, TASK-105
- **Acceptance criteria:** AC-FR033-01
- **Action:** Files: rewrite `src/App.tsx`; delete `pages/Home.tsx`, `pages/Projects.tsx`, `pages/ProjectDetail.tsx`, `components/ProjectPicker.tsx` and their tests. Tests: `the_app_starts_on_new_evaluation_with_the_sidebar_beside_it`, `finishing_an_evaluation_lands_on_the_new_revision_report_selected_in_the_sidebar`, `the_export_panel_is_offered_on_the_revision_just_evaluated_and_not_on_others`, `an_unfiled_revision_can_be_moved_into_a_project_and_the_tree_updates`, `deleting_the_open_revision_selects_its_project`, `deleting_the_open_project_selects_new_evaluation`, `cloning_selects_the_copy`, `a_stale_selection_falls_back_to_new_evaluation`, `new_evaluation_is_behind_the_consent_gate`, `a_failed_load_shows_load_again_and_keeps_the_last_data`, `settings_opens_from_the_sidebar`.

## WI-048 — Sections below an unknown chapter heading, and steps that read every section of their kind

- [x] **Done** (checked only when every task below is checked)

Parent: FR-004. Proposed 2026-12-04 after a real thesis lost its Literature Review (`PLAN.md`, WI-048). The failing tests and the fixture are already on the integration branch, ignored.

### TASK-107 — A known heading below an unknown chapter heading starts a section

- [x] **Done**
- **Work Item:** WI-048
- **Depends on:** WI-010 (complete)
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: modify `src-tauri/src/parser/blocks.rs`; remove the `ignore` from `a_known_heading_below_an_unknown_chapter_heading_is_a_section` and `the_unknown_chapter_does_not_keep_the_text_of_the_literature_review` in `src-tauri/tests/section_nesting.rs`. Rule: in `assemble`, a heading of a known kind starts a section whatever its level, when the section above it at a shallower level is not a known kind; a deeper heading below a known section stays inside it as before (`a_section_keeps_its_text_and_its_subsections` must keep passing). No section is started after the reference-list heading, so a "Metodología" subheading inside the annexes stays annex text (precision over recall, as the classifier states). Tests to add: `a_known_heading_under_a_known_section_stays_inside_it`, `the_unknown_chapter_keeps_only_text_before_its_first_known_subsection`, `a_known_looking_heading_after_the_references_is_not_a_section`, plus the two un-ignored tests. Check the PDF path too, which shares `assemble`.

### TASK-108 — A step reads every section of its kind

- [x] **Done**
- **Work Item:** WI-048
- **Depends on:** TASK-107
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: modify `src-tauri/src/parser/model.rs` (`Document::section`), and every caller that relies on a single section (`skill/`, `parser/fingerprint.rs`, the section comparison); remove the `ignore` from `the_literature_review_holds_both_of_its_sections_and_their_subsections` and `the_problem_holds_the_introduction_and_the_problem_statement`. Rule: the section of a kind is every section of that kind joined in document order with a blank line, its title the first title; `Other` stays never found. Effect to state in the PR: section fingerprints and the per-section change report of a revision are computed from this text, so a stored revision's section hashes can differ from a new run of the same file; no schema change. Tests: the two un-ignored tests, `two_sections_of_one_kind_are_joined_in_order`, `an_other_section_is_still_never_found`, `the_fingerprint_of_a_joined_section_changes_when_either_part_changes`.

### TASK-109 — Record the rule and check it on the original file

- [x] **Done**
- **Work Item:** WI-048
- **Depends on:** TASK-108
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: modify `adr.md` (note on `adr-006`: sections below an unknown chapter heading, and joined sections), `.sdd/CHANGELOG.md`. Manual check with the product owner's thesis: the Literature Review is found and includes both subsections, the Research Problem includes both sections, and nothing else is reported "Not found" that is in the document. Add the vocabulary only if the check shows a missing name, and ask before adding names such as "marco referencial".

## WI-049 — Make the CI tests reliable

- [ ] **Done** (checked only when every task below is checked)

Parent: FR-001. Proposed 2026-12-04 (`PLAN.md`, WI-049). Test and tooling changes only; no product behaviour changes unless TASK-111 shows a real focus defect.

### TASK-110 — Find the failing Python test and fix or explain it

- [ ] **Done**
- **Work Item:** WI-049
- **Depends on:** WI-006 (complete)
- **Acceptance criteria:** AC-FR001-06
- **Action:** Start with the logs of runs 47298393545 (`master`), 47297157239 and 47297085539 (`feat/task-095-chat-reload`): the failing assertion is `Lists differ: [31] != []` in the `test (3.10)` and `test (3.x)` jobs, which run `python -m unittest discover -s tests`. Find the test, reproduce it locally under both Python versions, and say why it failed then and passes now (a changed fixture, a date, an environment variable, a file that was not yet merged). Fix the cause; if it is a real defect in a validator, the test stays and the validator is fixed. Do not mark it skipped. Tests: the failing test, run 30 times.

### TASK-111 — Measure the two timing flakes under load

- [ ] **Done**
- **Work Item:** WI-049
- **Depends on:** TASK-110
- **Acceptance criteria:** AC-FR001-06
- **Action:** Neither reproduced in the quiet runs (the database test 0 of 100, the chat focus test 0 of 16). Add no fix yet. Make a script (`scripts/repeat-test.sh`, a loop with the number of runs and a command) and use it while the machine is busy (for example four busy loops in the background, or the full suite in parallel) to reproduce each failure. For the focus test, record what `document.activeElement` is after every step (after the click on Cancel, after the state update, after the effect) to find why the focus stays on `body`: a disabled box at the time of `.focus()`, an element removed by React, or only a slow runner. For the database test, time the worker's write transactions and find the one that holds the lock for more than a few seconds. Write the cause of each in the PR; if one still does not reproduce, say so and use the strongest hypothesis.

### TASK-112 — Fix the focus tests as a family

- [ ] **Done**
- **Work Item:** WI-049
- **Depends on:** TASK-111
- **Acceptance criteria:** AC-FR001-06
- **Action:** Files: create `tests/app/helpers/focus.ts` with `expectFocus(element: () => HTMLElement | null)` (`waitFor` with a 5 s timeout, a message that names the element that has the focus instead) and use it in `RevisionChat.test.tsx`, `ChangeReports.test.tsx`, the consent dialog and the other tests that read `document.activeElement`. If TASK-111 finds a real defect in `RevisionChat.tsx` (a `.focus()` that runs while the box is disabled, or an effect that loses the race with an unmount), fix the component first and say so. Tests: the existing focus tests with the helper; a new test for the helper (`it_names_the_element_that_has_the_focus_when_it_fails`). Check: the repeat script from TASK-111, 30 runs of the full frontend suite under load, no failure.

### TASK-113 — Stop the tests from locking their own database

- [ ] **Done**
- **Work Item:** WI-049
- **Depends on:** TASK-111
- **Acceptance criteria:** AC-FR001-06
- **Action:** Files: modify `src-tauri/tests/common/mod.rs` (a helper `open_side_connection(path)` that sets a `busy_timeout` of 30 s) and replace the raw `Connection::open(path)` calls in the tests that write while a worker runs (`index_worker.rs` first; then the other tests that open a second connection). Decide, with the evidence of TASK-111, whether the application also needs `journal_mode = WAL` and a `busy_timeout` in `Store::open`; WAL changes how the database file is stored on disk, so ask the product owner before changing it. Tests: the existing ones; `a_side_connection_waits_for_the_worker_instead_of_failing`. Check: `cargo test --test index_worker` 50 times under load, no failure.

## WI-050 — Chats, replies, regeneration and summary (backend)

- [ ] **Done** (checked only when every task below is checked)

Parent: FR-034. Proposed 2026-12-04 (`PLAN.md`, Chat interface). Needs its own plan in `docs/superpowers/plans/` before TASK-114 starts. Migration 009 is approved in the design of 2026-12-04.

### TASK-114 — Migration 009: chats, and the existing messages kept

- [x] **Done**
- **Work Item:** WI-050
- **Depends on:** WI-044, WI-045 (complete)
- **Acceptance criteria:** AC-FR034-01
- **Action:** Files: create `src-tauri/migrations/009_chats.sql`; modify `src-tauri/src/config/rag.rs` (storage) and `src-tauri/tests/chat_storage.rs`. Schema: table `chats(id, revision_id, name, summary, summarised_up_to, created_at)` with `ON DELETE CASCADE` from the revision; `chat_messages` gains `chat_id` (not null, cascade) and `reply_to_id` (nullable). The migration moves each revision's existing messages into one chat named "Chat 1" and keeps their order and dates. Interface: `ChatMessage` gains `chat_id: i64` and `reply_to_id: Option<i64>`; `chat_history(store, chat_id)`. Tests: `a_database_made_by_version_8_keeps_every_message_in_one_chat_per_revision` (build a v8 file with messages of two revisions and upgrade it), `deleting_a_revision_deletes_its_chats_and_messages`, `a_cloned_project_has_no_chats`, and the existing storage tests moved to a chat id. The old Chat tab keeps working through the revision's first chat until WI-051.

### TASK-115 — Create, list, rename and delete chats

- [ ] **Done**
- **Work Item:** WI-050
- **Depends on:** TASK-114
- **Acceptance criteria:** AC-FR034-01
- **Action:** Files: modify `src-tauri/src/config/rag.rs`, `src-tauri/src/commands/projects.rs`, `src-tauri/src/lib.rs`; modify `src/services/projects.ts`. Interface: commands `create_chat(revision_id) -> Chat`, `list_chats(revision_id) -> Vec<Chat>`, `rename_chat(chat_id, name)`, `delete_chat(chat_id)`, and `clear_chat(chat_id)` (was per revision). The TypeScript `ChatMessage` type gains `chat_id` and `reply_to_id`. `RevisionChat.tsx` and the functions in `src/services/projects.ts` are adapted in this task to use the first chat of the revision (`list_chats(revision_id)[0]`), so the Chat tab behaves as before; a test `the_old_chat_tab_still_asks_and_clears_through_the_first_chat` keeps that. A chat is named from its first question (the first 60 characters, trimmed) until the user renames it; a blank or over-long name is refused with a sentence; a revision always has at least one chat, so deleting the last one makes an empty "Chat 1". Tests: `a_new_chat_is_empty_and_listed_newest_last`, `a_chat_is_named_from_its_first_question_until_renamed`, `a_blank_name_is_refused`, `deleting_the_last_chat_leaves_an_empty_one`, `clearing_one_chat_keeps_the_others`, `a_chat_command_refuses_a_chat_of_another_revision`.

### TASK-116 — Ask in a chat, with an optional reply

- [ ] **Done**
- **Work Item:** WI-050
- **Depends on:** TASK-115
- **Acceptance criteria:** AC-FR034-01
- **Action:** Files: modify `src-tauri/src/config/rag.rs` (`ask_revision`, `answer_question`), `src-tauri/src/commands/projects.rs`, the ask prompt, `src/services/projects.ts`. Interface: `ask_revision(chat_id, question, reply_to: Option<i64>, confirmed)`; the stored user message keeps `reply_to_id`. The frontend call and the existing Chat tab pass the first chat until WI-051, with no other change to the tab. The quoted message (question or answer, at most 1,500 characters) is added to the prompt under a heading that says it is context and not evidence; the prompt version is bumped and says the same of the summary. Retrieval uses the question as before, with the quoted text added to it only when the question is short. A reply to a message of another chat is refused. Tests with the mocked provider and the fake embedder: `a_reply_sends_the_quoted_message_as_context_and_stores_its_id`, `the_quoted_message_is_not_offered_as_a_source`, `a_reply_to_a_message_of_another_chat_is_refused`, `a_question_with_no_relevant_piece_makes_no_call_even_with_a_reply`, `the_prompt_version_changes`.

### TASK-117 — Regenerate an answer

- [ ] **Done**
- **Work Item:** WI-050
- **Depends on:** TASK-116
- **Acceptance criteria:** AC-FR034-01
- **Action:** Files: modify `src-tauri/src/config/rag.rs`, `src-tauri/src/commands/projects.rs`, `src/services/projects.ts`. Interface: command `regenerate_answer(chat_id, message_id, confirmed) -> Answer`; only the last answer of a chat can be regenerated (an earlier one would leave later messages answering text that no longer exists); the new answer replaces the stored one in place, keeps its position and its reply-to, and is one more paid call under the same confirmation. If the call fails the old answer stays. Tests: `regenerating_replaces_the_last_answer_and_keeps_its_place`, `an_earlier_answer_cannot_be_regenerated`, `a_failed_regeneration_keeps_the_old_answer`, `regeneration_without_confirmation_makes_no_call`.

### TASK-118 — Summarise the old messages and build the context from the summary

- [ ] **Done**
- **Work Item:** WI-050
- **Depends on:** TASK-116
- **Acceptance criteria:** AC-FR034-01
- **Action:** Files: create `prompts/summarise_chat.md` (versioned) and `src-tauri/src/config/summary.rs`; modify `rag.rs` (`chat_context`), the commands, and the Rust command tests. Rule (proposed, to confirm with the product owner in the PR): when the exchanges before the recent ones no longer fit `HISTORY_BUDGET_TOKENS`, they are summarised once, together with the earlier summary, by one call; `summarised_up_to` records the last message covered; the context sent is summary, then the recent exchanges that fit, then the quoted message. A failed summary call leaves the chat as it was and the older exchanges are left out of that question, as today. The summary is shown to nobody as an answer and is never offered as a source. Tests: `no_summary_is_made_while_the_history_fits`, `old_exchanges_are_summarised_once_the_budget_is_exceeded`, `the_summary_is_replaced_by_one_that_covers_the_earlier_summary`, `a_failed_summary_leaves_the_chat_unchanged`, `the_summary_call_needs_the_confirmation_already_given`, `a_summary_is_not_a_source`, `an_exchange_alone_over_the_budget_is_left_out_and_does_not_trigger_a_summary_every_question`.

## WI-051 — The chat interface

- [ ] **Done** (checked only when every task below is checked)

Parent: FR-035. Proposed 2026-12-04 (`PLAN.md`, Chat interface). Needs its own plan before TASK-119 starts. No schema change.

### TASK-119 — The provider can stream

- [ ] **Done**
- **Work Item:** WI-051
- **Depends on:** WI-050 (complete)
- **Acceptance criteria:** AC-FR035-01
- **Action:** Files: modify `src-tauri/src/llm/mod.rs`, `src-tauri/src/llm/deepseek.rs`. First step: read the provider documentation for streamed chat completions (stream format, the final marker, how errors arrive midway, whether usage is reported) and write what was found in the PR; nothing here has been run against the real service. Interface: `fn complete_stream(&self, request: &CompletionRequest) -> impl Stream<Item = Result<String, LlmError>>` yielding text pieces; the same key handling and error mapping as `complete`. Tests against a local mock server: `pieces_arrive_in_order_and_join_to_the_whole_answer`, `an_error_midway_is_yielded_after_the_pieces_that_arrived`, `a_429_before_the_first_piece_maps_to_rate_limited`, `dropping_the_stream_closes_the_request`. Ask before adding a crate for server-sent events; use what `reqwest` already offers first.

### TASK-120 — Stream an answer to the window and stop it

- [ ] **Done**
- **Work Item:** WI-051
- **Depends on:** TASK-119, TASK-116
- **Acceptance criteria:** AC-FR035-01
- **Action:** Files: modify `src-tauri/src/config/rag.rs`, `src-tauri/src/commands/projects.rs`, `src/services/projects.ts`. Interface: the ask and regenerate commands send the events `chat://piece` with `{ chat_id, request_id, text }`, and end with `chat://done` or `chat://failed`; command `cancel_answer(request_id)`. A finished answer is stored as before; an answer that fails or is stopped keeps what arrived in the window, is marked incomplete, and is not stored as a finished answer. Today `keep_exchange` stores the question and the answer together or not at all; this task splits that: the question is stored when the call starts and the answer only when it finishes, so a stopped or failed answer leaves a question with no answer, which the interface shows as such. Test `a_question_whose_answer_was_stopped_stays_in_the_chat_without_an_answer`. Tests with the mocked stream: `pieces_are_emitted_in_order_with_the_request_id`, `a_stopped_answer_is_not_stored_as_finished`, `a_failed_stream_reports_what_arrived_and_the_reason`, `a_finished_stream_stores_the_whole_answer_with_its_sources`, `cancel_of_an_unknown_request_does_nothing`.

### TASK-121 — The chat list

- [ ] **Done**
- **Work Item:** WI-051
- **Depends on:** TASK-115
- **Acceptance criteria:** AC-FR035-01
- **Action:** Files: create `src/components/ChatList.tsx`; modify `src/services/projects.ts`. Several named chats of the open revision: a list with the active one marked (`aria-current`), "New chat", rename and delete from a row menu (delete asks first, naming how many messages go), the focus moving to the chat that was opened or created and, after a delete, to the next one. Tests: `the_list_shows_the_chats_with_the_open_one_marked`, `new_chat_opens_an_empty_chat_and_moves_the_focus_to_the_box`, `rename_shows_the_backend_reason_for_a_blank_name`, `delete_names_how_many_messages_go_and_keeps_the_safe_choice_first`, `deleting_the_open_chat_opens_the_next_one`.

### TASK-122 — The conversation: stream, stop, copy, quote and regenerate

- [ ] **Done**
- **Work Item:** WI-051
- **Depends on:** TASK-120, TASK-121
- **Acceptance criteria:** AC-FR035-01
- **Action:** Files: rewrite `src/components/RevisionChat.tsx` into the conversation of one chat (a smaller `ChatMessageView.tsx` for one message); keep the cost confirmation and the index-state notices. The answer grows as pieces arrive inside a polite live region that announces the end, not every piece; "Stop" cancels and leaves the text marked "incomplete"; every answer has "Copy" (confirmed by a status message); every message has "Reply", which shows the quoted message above the box with a way to remove it; the last answer has "Regenerate". The one confirmation covers questions, regenerations and summaries. Tests: `an_answer_grows_as_pieces_arrive_and_is_announced_once_when_done`, `stop_keeps_what_arrived_and_marks_it_incomplete`, `a_failed_stream_shows_the_reason_and_the_partial_text`, `copy_puts_the_answer_on_the_clipboard_and_says_so`, `reply_shows_the_quote_and_sends_its_id`, `only_the_last_answer_offers_regenerate`, `the_confirmation_is_asked_once_for_a_question_a_regeneration_and_a_summary`, and the existing chat tests ported.

### TASK-123 — Tab or dock

- [ ] **Done**
- **Work Item:** WI-051
- **Depends on:** TASK-122
- **Acceptance criteria:** AC-FR035-01
- **Action:** Files: modify `src/components/RevisionWorkspace.tsx`, `src/App.tsx`, create `src/components/ChatDock.tsx`; a switch on the chat ("Open as a tab" / "Dock beside the report") whose choice is kept for the session (not stored). The dock shows the report and the chat side by side; the chat stays mounted when the tab changes, as now; focus follows the switch. Tests: `the_chat_can_be_docked_beside_the_report_and_back_to_a_tab`, `a_conversation_in_progress_survives_the_switch`, `the_switch_keeps_the_focus_on_the_control`. Check by hand in a window with a real answer when the product owner can, and say in the PR that it was or was not done.

## WI-052 — Recognise misspelled headings

- [x] **Done** (checked only when every task below is checked)

Parent: FR-004. Proposed and approved 2026-12-14 (`PLAN.md`, WI-052).

### TASK-124 — Forgive a typo in a known heading

- [x] **Done**
- **Work Item:** WI-052
- **Depends on:** WI-010 (complete)
- **Acceptance criteria:** AC-FR004-01
- **Action:** Files: modify `src-tauri/src/parser/model.rs` (`classify_heading`). An exact name wins; otherwise the whole title may match a known phrase with one long word misspelled (same first letter; one edit from 9 letters, two from 11 when no letter is missing); a singular or plural is not a typo. Tests: `a_misspelled_known_heading_is_still_recognised`, `a_near_word_that_is_not_a_typo_of_a_heading_stays_unknown`.

## WI-053 — Keep the Windows quality job installable

- [x] **Done** (checked only when every task below is checked)

Parent: FR-001. Added 2026-12-14 (`PLAN.md`, WI-053).

### TASK-125 — Extract gitleaks without unzip

- [x] **Done**
- **Work Item:** WI-053
- **Depends on:** WI-006 (complete)
- **Acceptance criteria:** AC-FR001-06
- **Action:** Files: modify `.github/workflows/validators.yml` (`Install gitleaks`). Extract with Windows' `System32/tar.exe` in place of `unzip`; keep the version and the checksum line. Test: the `quality` job of the pull request.

## WI-054 — AI outline with manual review

- [x] **Done** (checked only when every task below is checked)

Parent: FR-036. Added 2026-12-14 (`PLAN.md`, WI-054). Plan: `docs/superpowers/plans/2026-12-14-ai-outline.md`.

### TASK-126 — Rebuild the sections from chosen heading lines

- [x] **Done**
- **Work Item:** WI-054
- **Depends on:** WI-052 (complete)
- **Acceptance criteria:** AC-FR036-01
- **Action:** Files: create `src-tauri/src/parser/outline.rs`, modify `parser/mod.rs`, `parser/pdf.rs`, `parser/docx.rs`. `parse_for_outline` gives the local parse and the lines of the file; `apply_outline` replaces the sections, the preamble and the heading count, keeps the body paragraphs, ends a section at the reference list, and refuses an empty outline or one whose titles no longer match the file. Tests: `src-tauri/tests/document_outline.rs`.

### TASK-127 — Ask the model for the headings

- [x] **Done**
- **Work Item:** WI-054
- **Depends on:** TASK-126
- **Acceptance criteria:** AC-FR036-01
- **Action:** Files: create `src-tauri/src/skill/outline.rs` and its prompt, modify `commands/evaluation.rs`, `lib.rs`. Commands `estimate_outline` and `propose_outline` (consent required; line openings of at most 60 characters up to the reference list; an invalid answer is asked for once more); `estimate_evaluation` and `start_evaluation` take an optional confirmed outline. Tests with the mock provider: `src-tauri/tests/outline_command.rs`.

### TASK-128 — Review the proposed sections

- [x] **Done**
- **Work Item:** WI-054
- **Depends on:** TASK-127
- **Acceptance criteria:** AC-FR036-01
- **Action:** Files: create `src/components/OutlineReview.tsx`, `src/components/OutlineConfirmDialog.tsx`, modify `src/pages/NewEvaluation.tsx`, `src/services/evaluation.ts`. A checkbox, off by default; a confirmation that says what is sent and the estimated cost; a review where a kind can be changed and a heading removed; then the usual estimate and evaluation. Tests under `tests/app/`. Say in the PR whether it was checked in a real window with a real answer.

## WI-055 — Unstyled Word files and empty results

- [x] **Done** (checked only when every task below is checked)

Parent: FR-004. Added 2026-12-14 (`PLAN.md`, WI-055).

### TASK-129 — Read an unstyled Word file by its heading names

- [x] **Done**
- **Work Item:** WI-055
- **Depends on:** WI-054 (complete)
- **Acceptance criteria:** AC-FR004-02
- **Action:** Files: modify `src-tauri/src/parser/docx.rs`, `parser/pdf.rs`. When no paragraph of a Word file has a heading style or outline level, apply the PDF heading rule to its paragraphs. Tests: `src-tauri/tests/docx_parser.rs`.

### TASK-130 — Say why when no section is recognised

- [x] **Done**
- **Work Item:** WI-055
- **Depends on:** TASK-129
- **Acceptance criteria:** AC-FR004-03
- **Action:** Files: modify `src/pages/NewEvaluation.tsx`. A run whose every step is Not found says that no section heading was recognised and offers the AI outline. Tests under `tests/app/`.
