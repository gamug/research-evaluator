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

