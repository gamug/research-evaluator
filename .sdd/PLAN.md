# Implementation Plan

## FR-001 — Discover and initialize the project

FR-001 is the initialization requirement. It is fulfilled by completing WI-001 through WI-006 in order; the product requirements `FR-002` to `FR-018` are planned in the Product delivery plan below. The project remains intentionally undefined until discovery produces `docs/PRODUCT.md`.

### Acceptance criteria

The acceptance criteria `AC-FR001-01` through `AC-FR001-06` are defined in [`SPEC.md`](./SPEC.md#acceptance-criteria). Each Work Item below names the criterion it satisfies.

## Work items

### WI-001 — Run the discovery skill and create PRODUCT.md

**Parent:** FR-001  
**Depends on:** none  
**Acceptance criteria:** AC-FR001-01

Run [`SKILL.md`](../SKILL.md) through all six phases. Collect the user's problem definition, actors, workflows, requirements, user stories, stack evaluation, ADRs, environment and governance decisions, risks, and roadmap in `docs/PRODUCT.md`, built from the skill's `templates/product-template.md`, and seed the root `adr.md` from its ADRs. Discovery runs first: no other FR-001 work starts before it, and `validate_config.py` refuses to run until `docs/PRODUCT.md` is approved; it does not check `adr.md`, so the acceptance of the seeded ADRs is a manual exit criterion below.

The skill must ask focused questions interactively. It must not guess missing inputs. When an answer is required, the question must state what decision is needed, why it affects the project, and what concrete options or examples the user should consider.

**Exit criteria:** Every `UNRESOLVED:` decision has been resolved with the user, `docs/PRODUCT.md` records the user's approval and the hash of the approved content in its `## Approval` section, `validate_discovery.py docs/PRODUCT.md` passes without `--draft`, and every seeded ADR in `adr.md` is `Accepted` with `Approved by` and `Approved on` filled from the approver and first approval date recorded in `docs/PRODUCT.md`.

### WI-002 — Create config.yaml

**Parent:** FR-001  
**Depends on:** WI-001 (approved `docs/PRODUCT.md` and accepted seeded ADRs)  
**Acceptance criteria:** AC-FR001-02

Build root `config.yaml` from scratch with `validate_config.py scaffold`, which lists every key required by the generic `$SKILL_DIR/memory/constitution.md` template and the PRODUCT.md section each one usually comes from.

1. Fill values that `docs/PRODUCT.md` states explicitly, with source `PRODUCT.md § <section>`. The cited section must have no subsections and contain each value (every item, for lists and maps) as a whole token.
2. Define the project's domain sections (`domain_sections`) from the use cases, requirements, ADRs, and risks, and confirm them with the user. The template carries no domain rules of its own. Their source is always `user, YYYY-MM-DD`.
3. Ask the user for every other value. A value PRODUCT.md only implies is proposed and confirmed, never written silently. Record answers with source `user, YYYY-MM-DD`.

Every value and its source is recorded in the `Configuration Decisions` table of `docs/PRODUCT.md`. `validate_config.py check` must pass.

**Exit criteria:** `check` passes: every key is defined and has a recorded source matching its value.

### WI-003 — Render constitution.md and synchronize SDD objects

**Parent:** FR-001  
**Depends on:** WI-002  
**Acceptance criteria:** AC-FR001-03

Render `.sdd/constitution.md` from root `config.yaml` and the immutable `$SKILL_DIR/memory/constitution.md` template with `validate_config.py render`. Rendering re-runs `check` and fails on any missing value or leftover placeholder; no questions are asked in this WI. The rendered file is never edited by hand: any later `config.yaml` change updates its `Configuration Decisions` row and re-runs `render`.

Then create or update all SDD objects under `.sdd/`—`SPEC.md`, `PLAN.md`, `TASKS.md`, and `CHANGELOG.md`—to match the approved `docs/PRODUCT.md` definition while preserving the `FR > WI > Task` hierarchy and traceability. `FR-001` stays the initialization requirement; product requirements are numbered from `FR-002`. Task and Work Item progress starts being tracked in `.sdd/TASKS.md` here, with the tasks completed so far, and the Work Items they complete, checked.

**Exit criteria:** `validate_config.py render --verify` passes, and all SDD objects agree with `docs/PRODUCT.md`.

### WI-004 — Create folders and non-programmatic dependencies

**Parent:** FR-001  
**Depends on:** WI-003  
**Acceptance criteria:** AC-FR001-04

Create the directories, configuration locations, documentation locations, environment templates, container metadata, and other non-programmatic dependencies selected in `docs/PRODUCT.md`. Do not implement application source code in this WI.

**Exit criteria:** Required non-programmatic project structure exists and matches the approved constitution and PRODUCT definition.

### WI-005 — Set up the system environment

**Parent:** FR-001  
**Depends on:** WI-004  
**Acceptance criteria:** AC-FR001-05

Set up the development environment using the approach selected in `docs/PRODUCT.md`: devcontainer, Docker, host tooling, or an explicitly approved no-container setup. Configure runtimes, package managers, services, environment variables, quality tools, and CI prerequisites as applicable.

**Exit criteria:** The selected environment can be created and the documented baseline checks can run without committed secrets.

### WI-006 — Automate environment reproduction

**Parent:** FR-001  
**Depends on:** WI-005  
**Acceptance criteria:** AC-FR001-06

Create the automation needed to reproduce the environment setup from a clean checkout. Prefer `scripts/init.sh` when compatible with the approved environment; otherwise use the project-appropriate equivalent and document why. Configure the fork's pre-commit hook and `.github/workflows/validators.yml` with the project's own quality gates. The discovery and configuration validators serve initialization only and are not part of them.

**Exit criteria:** Re-running the initialization automation produces the documented environment or reports actionable errors, the procedure is documented for contributors, and the pre-commit hook and CI run the project's quality gates.

## Product delivery plan

This plan implements `FR-002` through `FR-018` from the approved `docs/PRODUCT.md`, specified in [`SPEC.md`](./SPEC.md#product-functional-requirements). Each requirement has exactly one Work Item, and the tasks are in [`TASKS.md`](./TASKS.md). Implementation starts only after the plan is approved.

**Architecture**: Tauri shell with a React and TypeScript UI; a Rust backend that owns local extraction, the single evaluation skill behind an `LlmProvider` interface (DeepSeek `deepseek-chat`), SQLite settings, and the OS credential store; the report is HTML printed to PDF by the webview (`adr-001` to `adr-005`).

### Plan approval

- **Approved by**: gamug (product owner), after the manager review of PR #7
- **Approved on**: 2026-12-02
- **Gate**: open. Work Items may start in dependency order, beginning with WI-007.

### Execution order

WI-007, then only the PDF printing spike (TASK-043) of WI-020 as soon as WI-007 is done, then the remaining Work Items in dependency order. WI-020 stays open until its second task, which needs WI-019.

Rule: a Work Item may be started early only for a task whose own `Depends on` line is already satisfied, and its header then lists each dependency with the task it applies to. WI-020 is the only Work Item written this way.

### Global constraints

- CI runs the project gates on Windows (the target platform); the Python template tests stay on Ubuntu.
- Windows 10 and 11 only; Node 22.23.5, Rust stable, `pnpm`.
- One LLM call per evaluation step, sending only that step's section; temperature 0; model `deepseek-chat`.
- Estimated cost per evaluation stays under $0.50 and is confirmed above the cap.
- The API key lives only in Windows Credential Manager; document text is never logged; persistence is off by default.
- Scanned PDFs are rejected; there is no OCR; PDF-derived metrics are labeled approximate.
- Tests are hermetic: DeepSeek is always mocked; fixtures are sample PDF and DOCX files in `src-tauri/tests/fixtures/`.
- Rust unit tests sit beside the code; integration tests are in `src-tauri/tests/`; frontend tests are in `tests/app/` and mirror `src/`.
- New dependencies, SQLite schema changes and secret-storage changes need your approval before the task that adds them; commits carry the `[FR][WI][TASK]` suffix.

### Task method

Every task follows the same steps: write the failing test, run it and see it fail, write the minimal implementation, run it and see it pass, run `pnpm run precommit`, then commit with the suffix.

### Review focus

These cases are implied by the use cases but easy to miss. Each has a test in the named task.

- A document with no headings or unusual heading names yields no sections instead of wrong ones (`unheaded_pdf_yields_no_sections`, WI-010).
- A password-protected, corrupt or scanned PDF gets a specific reason and no AI call (`password_protected_pdf_is_encrypted`, `scanned_pdf_without_text_has_no_text`, WI-011).
- The model returns malformed JSON or an out-of-range score (`parse_rejects_a_score_above_5`, `malformed_json_is_retried_then_fails_the_step`, WI-014 and WI-016).
- The key is revoked or the network drops mid-run, leaving a partial result that is never shown as final (`partial_run_has_no_overall_score`, `key_revoked_mid_run_fails_remaining_steps_with_unauthorized`, WI-016).
- A section larger than the per-call limit is reported, not silently cut (`section_over_the_token_limit_is_reported_not_truncated`, WI-017).

### Decisions

Decided (recorded in `adr.md`):

- Section detection recognizes English and Spanish headings (`adr-006`).
- A Not found section is excluded from the overall score and the remaining weights are renormalized (`adr-007`).

Still open. Dates follow the schedule once the start date is set; until then the deadline is the start of the named Work Item.

| Decision | Owner | Needed by | Notes |
| :--- | :--- | :--- | :--- |
| Consistency step input: the other steps' justifications, not full text | Developer proposes, product owner confirms | Start of WI-014 | Keeps the one-section-per-call rule |
| Current DeepSeek prices and context limit | Developer | Start of WI-017 | Taken from the provider documentation |
| WebView2 print-to-PDF acceptable, or a new ADR | Developer, then product owner | End of the spike (two working days after WI-007) | Fallback: propose an ADR |
| New dependency for WI-025: `tauri-plugin-dialog` (Rust crate) and `@tauri-apps/plugin-dialog` (npm package), the official native open and save dialogs | Product owner approves; recorded as `adr-015` | Start of TASK-051 | Options and the recommendation are in TASK-051 |
| New dependencies: `reqwest`, `wiremock`, `keyring`, `rusqlite`, `zip`, `quick-xml`, a PDF crate, a charting library, `webview2-com` | Product owner approves | Task that adds each one | Each task names its dependency |

### Estimates and MVP cut

Sizes are rough developer-day estimates for one developer who is new to Rust: S is up to 2 days, M is 3 to 4, L is 5 or more. The MVP is every Must Have requirement plus `FR-016` (cost confirmation, which protects the $0.50 target; its Should Have label in PRODUCT.md is unchanged). `FR-011`, `FR-014` and `FR-015` follow the MVP.

MVP effort in developer-days: best 38.5, likely 47.5, worst 66. Best is 80 percent of likely; worst is 150 percent of likely for the least certain items (WI-007, WI-010, WI-014, WI-020) and 125 percent for the rest. On top of the likely figure there is a contingency of 3.8 days, 20 percent of the likely effort of WI-010, WI-014 and WI-020, covering parser library surprises, prompt tuning and the PDF printing outcome. Likely plus contingency is 51.3 days, about 10.3 weeks at 5 days a week, against the PRD's 3 to 5 weeks, so the MVP does not fit the PRD estimate as scoped. The work after the MVP is 6 days.

Options for fitting the PRD estimate, in the order I would cut: the installer (WI-023, 3 days) before the cost confirmation (WI-017, 3 days), because the confirmation protects the only success metric. Cutting both still leaves 41.5 likely days, about 8.3 weeks, so the PRD's 3 to 5 weeks is not reachable either way. Both are in the approved MVP in PRODUCT.md, so cutting either needs a re-approval.

### Milestones

Cumulative likely days, using the execution order above, with the PDF spike's 2 days counted in M1.

| Milestone | Work Items | Cumulative days | Demo |
| :--- | :--- | :--- | :--- |
| M1 | WI-007, WI-008, WI-009, PDF spike | 11.5 | The app opens, accepts and stores a key, shows the consent notice, and the spike result is written. |
| M2 | WI-010 to WI-013 | 24.5 | A PDF and a DOCX are parsed with sections and metrics; invalid files are rejected with a reason. |
| M3 | WI-014 to WI-017 | 37.5 | A document is evaluated end to end with the cost confirmation and a failed step can be retried. |
| M4 | WI-019, WI-020, WI-023 | 47.5 | The Results screen, the PDF report, and the Windows installer. |

### Product Work Items

| Requirement | Priority | Work Item | Size | Best / likely / worst (days) | In MVP |
| :--- | :--- | :--- | :--- | :--- | :--- |
| `FR-002` | Must Have | WI-007 | L | 4 / 5 / 7.5 | Yes |
| `FR-003` | Must Have | WI-008 | S | 1 / 1.5 / 2 | Yes |
| `FR-004` | Must Have | WI-010 | L | 6.5 / 8 / 12 | Yes |
| `FR-005` | Must Have | WI-011 | S | 1.5 / 2 / 2.5 | Yes |
| `FR-006` | Must Have | WI-012 | S | 1.5 / 2 / 2.5 | Yes |
| `FR-007` | Must Have | WI-014 | L | 5 / 6 / 9 | Yes |
| `FR-008` | Must Have | WI-015 | S | 1 / 1 / 1 | Yes |
| `FR-009` | Must Have | WI-013 | S | 1 / 1 / 1 | Yes |
| `FR-010` | Must Have | WI-016 | M | 2.5 / 3 / 4 | Yes |
| `FR-011` | Should Have | WI-018 | M | 2.5 / 3 / 4 | After the MVP |
| `FR-012` | Must Have | WI-019 | M | 3 / 4 / 5 | Yes |
| `FR-013` | Must Have | WI-020 | L | 4 / 5 / 7.5 | Yes |
| `FR-014` | Should Have | WI-021 | S | 1 / 1 / 1 | After the MVP |
| `FR-015` | Could Have | WI-022 | S | 1.5 / 2 / 2.5 | After the MVP |
| `FR-016` | Should Have | WI-017 | M | 2.5 / 3 / 4 | Yes |
| `FR-017` | Must Have | WI-009 | M | 2.5 / 3 / 4 | Yes |
| `FR-018` | Must Have | WI-023 | M | 2.5 / 3 / 4 | Yes |
| `FR-019` | Should Have | WI-026 | S | 1.5 / 2 / 2.5 | After the MVP |
| `FR-021` | Should Have | WI-027 | M | 2.5 / 3 / 4 | After the MVP |
| `FR-020` | Should Have | WI-028 | M | 2.5 / 3 / 4 | After the MVP |
| `FR-019` | Should Have | WI-029 | M | 2.5 / 3 / 4 | After the MVP |
| `FR-022` | Should Have | WI-030 | M | 2.5 / 3 / 4 | After the MVP |
| `FR-023` | Should Have | WI-031 | M | 3 / 4 / 5 | After the MVP |
| `FR-024` | Could Have | WI-032 | S | 1 / 1.5 / 2 | After the MVP |
| `FR-025` | Could Have | WI-033 | S | 1 / 1.5 / 2 | After the MVP |

#### WI-007 — Application shell and API key validation

**Parent:** FR-002  
**Depends on:** WI-006  
**Acceptance criteria:** AC-FR002-01

Create the Tauri, React, TypeScript, Tailwind and shadcn/ui shell, the `LlmProvider` abstraction, and the Settings screen that validates a DeepSeek key before anything is stored.

**Exit criteria:** A user can open the app, enter a key in Settings, and see it accepted or rejected with the reason; no key is stored yet.

#### WI-008 — Encrypted API key storage

**Parent:** FR-003  
**Depends on:** WI-007  
**Acceptance criteria:** AC-FR003-01

Store the validated key only in Windows Credential Manager and keep it away from the frontend, SQLite and logs.

**Exit criteria:** A saved key survives a restart, is retrievable only by the Rust backend, and appears nowhere else.

#### WI-009 — SQLite settings and first-run consent

**Parent:** FR-017  
**Depends on:** WI-007  
**Acceptance criteria:** AC-FR017-01

Add the SQLite settings store and the consent notice that blocks evaluation until accepted.

**Exit criteria:** On first launch the notice is shown and no evaluation can start until it is accepted; acceptance persists.

#### WI-010 — Document parsing and section detection

**Parent:** FR-004  
**Depends on:** WI-007  
**Acceptance criteria:** AC-FR004-01

Parse PDF and DOCX locally into one normalized document model and detect sections without calling the LLM.

**Exit criteria:** `parse_document` returns the section model for the DOCX and PDF fixtures; sections that cannot be found are absent, never guessed.

#### WI-011 — Reject invalid files

**Parent:** FR-005  
**Depends on:** WI-010  
**Acceptance criteria:** AC-FR005-01

Reject files that are not readable PDF or DOCX and explain why, before any AI call.

**Exit criteria:** Each invalid input class produces a specific, user-readable reason and no evaluation starts.

#### WI-012 — Local document metrics

**Parent:** FR-006  
**Depends on:** WI-010  
**Acceptance criteria:** AC-FR006-01

Compute the PRD metrics from the document model, locally.

**Exit criteria:** `compute_metrics` returns every metric for the fixtures and marks PDF-derived values as approximate.

#### WI-013 — Handle missing sections

**Parent:** FR-009  
**Depends on:** WI-010  
**Acceptance criteria:** AC-FR009-01

Represent absent sections explicitly so later steps never guess.

**Exit criteria:** A document missing a section still evaluates; the section is marked Not found.

#### WI-014 — Evaluation skill steps

**Parent:** FR-007  
**Depends on:** WI-008, WI-013  
**Acceptance criteria:** AC-FR007-01

Implement the single evaluation skill: versioned prompts, strict result schema, and one step per rubric dimension, each seeing only its section.

**Exit criteria:** A run over a parsed document returns a schema-valid result for each of the seven steps using a fake provider.

#### WI-015 — Weighted overall score

**Parent:** FR-008  
**Depends on:** WI-014  
**Acceptance criteria:** AC-FR008-01

Compute the overall score from step scores with the PRD rubric weights.

**Exit criteria:** The overall score equals the weighted sum, with the missing-section rule applied.

#### WI-016 — Retry and failed-step reporting

**Parent:** FR-010  
**Depends on:** WI-014  
**Acceptance criteria:** AC-FR010-01

Retry transient failures with bounded backoff, report failed steps, and never present a partial score as final.

**Exit criteria:** A run with a failing step reports it, lets the user retry only that step, and shows no overall score until all required steps succeed.

#### WI-017 — Cost estimate and confirmation

**Parent:** FR-016  
**Depends on:** WI-014  
**Acceptance criteria:** AC-FR016-01

Estimate the cost before any call and require confirmation above the cap.

**Exit criteria:** Starting an evaluation above the cap asks for confirmation first; no LLM call precedes it.

#### WI-018 — Progress and cancel

**Parent:** FR-011  
**Depends on:** WI-014  
**Acceptance criteria:** AC-FR011-01

Stream per-step progress to the UI and let the user cancel a running evaluation.

**Exit criteria:** The UI shows each step's status as it runs and cancel stops further calls.

#### WI-019 — Results screen

**Parent:** FR-012  
**Depends on:** WI-015, WI-016, WI-012  
**Acceptance criteria:** AC-FR012-01

Show the overall score, radar chart, score matrix, metrics and recommendations.

**Exit criteria:** After a successful run the Results screen shows all four elements from the evaluation payload.

#### WI-020 — PDF report export

**Parent:** FR-013  
**Depends on:** WI-007 (spike task), WI-019 (export task)  
**Acceptance criteria:** AC-FR013-01

Render the report as HTML in the webview and print it to PDF.

**Exit criteria:** Export writes a PDF with every section of the PRD report structure at the chosen path.

#### WI-021 — Report language

**Parent:** FR-014  
**Depends on:** WI-014  
**Acceptance criteria:** AC-FR014-01

Make evaluation text follow the configured language.

**Exit criteria:** Changing the language changes the instruction sent with every step.

#### WI-022 — Optional evaluation persistence

**Parent:** FR-015  
**Depends on:** WI-009, WI-019  
**Acceptance criteria:** AC-FR015-01

Store evaluations and reports only when persistence is enabled.

**Exit criteria:** With persistence off nothing is written; with it on a finished evaluation is stored.

#### WI-023 — Windows installer

**Parent:** FR-018  
**Depends on:** WI-020  
**Acceptance criteria:** AC-FR018-01

Build a single Windows installer from the repository and check it installs and launches.

**Exit criteria:** The installer build produces one installer that installs on Windows 10 and 11 and starts the application.

#### WI-024 — Evaluation flow on the Home screen

**Parent:** FR-012  
**Depends on:** WI-016, WI-017, WI-018, WI-019, WI-020  
**Acceptance criteria:** AC-FR004-01, AC-FR012-01, AC-FR013-01

Added after the product owner found no file uploader in the app: connect the finished components (uploader, cost confirmation, progress, results, export, retry) on the Home screen. Done.

**Exit criteria:** A user can choose a file on the Home screen and reach the results and the export without any other entry point.

#### WI-025 — File dialogs and report file names

**Parent:** FR-013  
**Depends on:** WI-024  
**Acceptance criteria:** AC-FR013-01, AC-FR004-01

Added after the product owner tested WI-024: the uploader only accepts a dragged file or a typed path, and the exporter asks for a typed path. Add a native file picker to the uploader (a Browse button; AC-FR004-01), and give the exporter a folder choice, a generated unique report name the user can replace with their own, and the `.pdf` extension added when it is missing (AC-FR013-01).

**Exit criteria:** A user can browse the file system to pick the document, and can export with the suggested name `report_YYYY_MM_DD.pdf` or a name of their own, in a folder they choose, with `.pdf` always present and an existing file never replaced without asking.

Order: TASK-052 (the file name rules, in Rust, no new dependency) can start at once. TASK-051 and TASK-053 need the product owner's approval of the dialog plugin first.

### Projects and revision history (proposed 2026-12-03)

Added after the product owner asked for projects whose revisions can be tracked, compared, deleted and cloned. Storage stays in SQLite (`adr-010`, `adr-014`), not MySQL, so the installer stays a single file. Projects always save their evaluations, independent of the `FR-015` toggle. The LLM is used only by the existing evaluation steps: fingerprints, duplicate checks, the timeline, the comparison, deletion and cloning are local code. **Gate (cleared by gamug on 2026-12-03):** the product owner re-approved `docs/PRODUCT.md` (new `UC-005`, history screen removed from the exclusions), and approved the schema change, the `sha2` crate and `adr-016`, before WI-026 starts (`CLAUDE.md`: ask before schema changes and new dependencies). Order: WI-026, WI-027, WI-028, WI-029, WI-030, then WI-031, WI-032, WI-033 in any order.

#### WI-026 — Project storage and store API

**Parent:** FR-019  
**Depends on:** WI-022  
**Acceptance criteria:** AC-FR019-01

Add migration `003_projects.sql` with a `projects` table and a `revisions` table, and the Rust store functions to create, list, rename and delete projects. Deleting a project removes its revisions.

**Exit criteria:** `cargo test` shows projects created, listed, renamed and deleted, and a deleted project leaves no revision rows. The migration is applied once on an existing database.

#### WI-027 — Content fingerprint and duplicate refusal

**Parent:** FR-021  
**Depends on:** WI-026, WI-010  
**Acceptance criteria:** AC-FR021-01

Compute locally a SHA-256 fingerprint of the normalized extracted text (whitespace, case and line breaks normalized) and one per detected section, so a document saved again in another format or by Word with new timestamps still matches. Refuse a file whose fingerprint matches a revision of the project before the cost estimate and before any LLM call. Needs the `sha2` crate approved.

**Exit criteria:** Submitting the same content twice to one project is refused with the matching revision named and zero LLM calls; the same content in another project is accepted.

#### WI-028 — Save revisions from the evaluation flow

**Parent:** FR-020  
**Depends on:** WI-026, WI-027, WI-024  
**Acceptance criteria:** AC-FR020-01

When an evaluation finishes in a project, store a revision (date, file name, overall, per-step results, metrics, fingerprints; no document text, no evidence quotes) whatever the `persist_evaluations` setting says. Let the Home screen choose the project, with an optional revision label. A partial or failed run stores nothing.

**Exit criteria:** A completed evaluation in a project adds exactly one revision with persistence off; an evaluation outside a project still follows `FR-015`; a failed run adds none.

#### WI-029 — Project manager screen

**Parent:** FR-019  
**Depends on:** WI-026, WI-024  
**Acceptance criteria:** AC-FR019-01

A Projects screen in the navigation that lists projects (name, revision count, last revision date, latest score), creates, renames, deletes (with confirmation) and opens them.

**Exit criteria:** A user can create, rename and delete a project from the screen and open one to see its revisions.

#### WI-030 — Revision history timeline

**Parent:** FR-022  
**Depends on:** WI-028, WI-029  
**Acceptance criteria:** AC-FR022-01

An SVG timeline on the project screen with one dated point per revision (overall score, label), ordered by date, with selection of one or two points and a view of the selected revision's results. Built from stored data only.

**Exit criteria:** A project with three revisions shows three dated points in order; selecting one shows its evaluation.

#### WI-031 — Compare two revisions

**Parent:** FR-023  
**Depends on:** WI-028, WI-030  
**Acceptance criteria:** AC-FR023-01

A local comparison in Rust: deltas of the overall score, each step score, each metric, and a changed or unchanged flag per section from the section fingerprints. The screen shows it with improvements and regressions marked. Document text is not stored (`adr-014`), so there is no text diff.

**Exit criteria:** Selecting two revisions shows every delta and the changed sections with no LLM call; a swapped selection gives the opposite signs.

#### WI-032 — Delete a revision

**Parent:** FR-024  
**Depends on:** WI-030  
**Acceptance criteria:** AC-FR024-01

Delete the revision selected on the timeline after confirmation, remove its fingerprints from the duplicate check, and refresh the timeline.

**Exit criteria:** Deleting a revision removes its point, leaves the others, and lets the same content be evaluated again in that project.

#### WI-033 — Clone a project

**Parent:** FR-025  
**Depends on:** WI-026, WI-029  
**Acceptance criteria:** AC-FR025-01

A clone action in the project manager that asks for a new name and copies the project's revisions into a new project (new ids, same dates and fingerprints, a record of the source project). The clone's duplicate check includes the copied revisions.

**Exit criteria:** The clone has the same revisions as the source, edits to one do not change the other, and re-submitting a copied revision's content to the clone is refused.

### Comparison reports and revision chat (approved 2026-12-03)

Added after the product owner asked for a more robust comparison, a written report of the changes and improvements in each section, and a chat with each revision that answers questions about the document with retrieval-augmented generation (RAG). The owner chose on 2026-12-03: keep the text of each revision as chunks, indexed at the very end of the revision process in the background; embeddings from a local ONNX model; vectors in `sqlite-vec` inside the same SQLite file; a local diff plus one LLM summary per changed section.

How it fits together:

- **Text and index**: after a revision is saved and the evaluation has been returned, one background worker chunks the document (paragraph-aligned, never across a section), embeds each chunk locally and stores chunks and vectors in the revision's rows. Chunks joined in order give back each section's text, so the comparison needs no second copy of the text. Deleting a revision removes its chunks, vectors, comparison reports and chat.
- **Comparison**: local first (section text diff, finding changes, guards), then an optional LLM report per changed section after the cost is confirmed. Reports are stored, so reopening costs nothing.
- **Chat**: the question is embedded locally, the nearest chunks of that revision are retrieved, and only those chunks plus the question and a few recent turns go to DeepSeek. No relevant chunk means a local "not found" with no call.
- **Revisions saved before this work** have no text. Their comparison stays hash-based and says so. Choosing the original file can add the text, if its fingerprint matches (`WI-038`).
- **Tests stay hermetic**: DeepSeek is mocked and the embedder is a deterministic fake behind a trait. Only one ignored test loads the real model.

**Gate (cleared by gamug on 2026-12-03, except the exact crates and model, which `TASK-073` confirms after its spike):** the owner approved `UC-006` and `UC-007` in `docs/PRODUCT.md`, `adr-017` to `adr-020` (they replace the no-text rule of `adr-016`, add `sqlite-vec`, the ONNX runtime crate and a model of about 100 MB or more, and widen what is sent to the LLM), the SQLite migrations 004 to 007, and the exact crates and model after the spike in `TASK-073` (`CLAUDE.md`: ask before schema changes, heavy dependencies and external services). Order: WI-034, WI-035, WI-036, WI-037, then WI-039 and WI-040 and WI-041, WI-042 to WI-044, and WI-038 last.

#### WI-034 — Revision text storage

**Parent:** FR-028  
**Depends on:** WI-026, WI-010  
**Acceptance criteria:** AC-FR028-01

Migration `004_revision_text.sql` adds `revision_chunks` and `revision_index` (state `none`, `pending`, `indexing`, `ready` or `failed`, with the model name and an error text), and a pure chunker that keeps paragraphs whole and never crosses a section.

**Exit criteria:** Chunks of a section join back to the section text, deleting a revision removes its chunks, and existing databases migrate once with their revisions untouched.

#### WI-035 — Local embedder

**Parent:** FR-028  
**Depends on:** WI-034  
**Acceptance criteria:** AC-FR028-01

An `Embedder` trait with a deterministic fake for tests, then an ONNX implementation that runs a small multilingual sentence model on the CPU, with the model shipped in the installer and checked by SHA-256. The spike (`TASK-073`) ends with the owner confirming the crate, the model and the installer size.

**Exit criteria:** Texts embed to fixed-size normalized vectors; a missing or altered model file gives a clear error; the installer contains the model.

#### WI-036 — Vector store

**Parent:** FR-028  
**Depends on:** WI-035  
**Acceptance criteria:** AC-FR028-01

Load `sqlite-vec` when the store opens, add migration `005_vectors.sql` with a `vec0` table keyed by chunk and partitioned by revision, search limited to one revision, and make revision deletion and project cloning handle vectors explicitly (virtual tables have no foreign-key cascade).

**Exit criteria:** Nearest-chunk search returns only chunks of the asked revision; deleting a revision removes its vectors; a clone carries chunks and vectors.

#### WI-037 — Background indexing

**Parent:** FR-028  
**Depends on:** WI-034, WI-035, WI-036, WI-028  
**Acceptance criteria:** AC-FR028-01

An indexing function (chunk, embed in batches, store in one transaction) and a single background worker started after the revision is saved, so the evaluation is returned first. Pending work resumes at the next start, deleting a revision cancels its job, and a failure marks the index `failed` without touching the evaluation. The revision list shows `Indexing…`, `Ready for chat` or `Indexing failed — Retry`.

**Exit criteria:** The run returns before indexing ends; an interrupted index resumes; a failed index leaves the evaluation intact and can be retried.

#### WI-038 — Add text to an older revision

**Parent:** FR-031  
**Depends on:** WI-037  
**Acceptance criteria:** AC-FR031-01

For a revision with no stored text, choose its file; accept it only if the whole-text fingerprint equals the stored one, then index it.

**Exit criteria:** The matching file is indexed; a different file is refused with a message.

#### WI-039 — Deeper local comparison

**Parent:** FR-026  
**Depends on:** WI-031, WI-034  
**Acceptance criteria:** AC-FR026-01

A paragraph-level text diff per changed section from the stored chunks, a local match of findings between the two revisions (resolved, new, remaining), guards for comparisons that cannot be made, and a hash-only fallback for a revision without text. The comparison view shows them.

**Exit criteria:** A changed section shows added, removed and kept paragraphs and the word count change; findings are classed; invalid comparisons are refused; legacy revisions fall back with a notice.

#### WI-040 — Change report of each section (backend)

**Parent:** FR-027  
**Depends on:** WI-039, WI-015, WI-017  
**Acceptance criteria:** AC-FR027-01

A skill and a strict JSON schema for one changed section (both texts and both step evaluations in; summary, improvements, regressions and open issues out), an orchestrator with an estimate and confirmation, one call per changed section and none for unchanged ones, isolation of a failed section, and storage in migration `006_comparison_reports.sql`.

**Exit criteria:** Three changed and two unchanged sections give three calls; a failed section keeps the others; a second open makes no call; deleting a revision removes its reports.

#### WI-041 — Change report of each section (screen)

**Parent:** FR-027  
**Depends on:** WI-040  
**Acceptance criteria:** AC-FR027-01

Each changed section in the comparison view carries its report, with a `Write change reports` action that shows the estimate and asks for confirmation, progress per section, and a retry for a failed section.

**Exit criteria:** Confirming fills the reports section by section; cancelling makes no call; a failed section can be retried alone.

#### WI-042 — Retrieval and answering (backend)

**Parent:** FR-029  
**Depends on:** WI-037, WI-015  
**Acceptance criteria:** AC-FR029-01

Retrieve the nearest chunks of one revision for a question, build a prompt that tells the model to answer only from the excerpts and to name the section, answer through the provider after one confirmation per session, refuse while the index is not ready, and answer locally as not found when nothing is close enough.

**Exit criteria:** Only the retrieved excerpts, the question and recent turns reach the mocked provider; an unrelated question makes no call; an unready index is refused with the reason.

#### WI-043 — Chat tab

**Parent:** FR-029  
**Depends on:** WI-042, WI-030  
**Acceptance criteria:** AC-FR029-01

A Chat tab beside the evaluation on the revision view: messages, an input, the sections shown under each answer, the confirmation notice the first time, a disabled state that explains an unready index, and errors with a retry.

**Exit criteria:** A user can ask, see a sourced answer and an error with retry; the tab explains why it is unavailable when the index is not ready.

#### WI-044 — Keep the chat with the revision

**Parent:** FR-030  
**Depends on:** WI-043  
**Acceptance criteria:** AC-FR030-01

Migration `007_chat.sql` stores messages with the revision (cascade delete); the chat reloads when the revision is opened; the last few exchanges are used as context for follow-up questions; `Clear chat` asks first; a clone does not copy chat.

**Exit criteria:** Messages survive a restart, follow-ups use recent turns, clearing and deleting remove them, and a clone starts with no chat.

### Workspace redesign (approved 2026-12-04)

Added after the product owner found the application hard to use once projects arrived: an evaluation always had to be made inside a project or lost, adding a revision left the user on Home, and the actions were spread over three pages. The owner chose on 2026-12-04: layout A (a permanent sidebar and one workspace); the project is chosen before an evaluation runs; revisions with no project are shown in a fixed Unfiled group; clones do not copy chats; every evaluation is stored and the "Save evaluations locally" setting is removed (the older `evaluations` table stays untouched); `migrations/008_revisions_without_project.sql` (a nullable `project_id`) is approved. The design is `docs/superpowers/specs/2026-12-04-project-workspace-redesign-design.md` and the stage 1 plan is `docs/superpowers/plans/2026-12-04-stage-1-workspace-shell.md`. `TASKS.md` is the register of tasks; the plan holds their steps. Stages 2 (chat backend) and 3 (chat interface, streaming, dock) are planned separately.

#### WI-045 — Revisions without a project (backend)

**Parent:** FR-032  
**Depends on:** WI-044  
**Acceptance criteria:** AC-FR032-01

Migration 008, queries that accept "no project", move and rename a revision, and every evaluation stored.

**Exit criteria:** A version-7 database upgrades with every row intact; an evaluation with no project is an Unfiled revision; a revision can be renamed and moved, and a move into a project with the same content is refused.

#### WI-046 — Revision and project actions

**Parent:** FR-033  
**Depends on:** WI-045  
**Acceptance criteria:** AC-FR033-01

The revision actions, the revision workspace (Report, Compare, Chat), and the project overview with the project actions.

**Exit criteria:** A revision can be renamed, moved, deleted and compared from its workspace; a project can be renamed, cloned and deleted from its overview.

#### WI-047 — Sidebar, new evaluation screen and shell

**Parent:** FR-033  
**Depends on:** WI-046  
**Acceptance criteria:** AC-FR033-01

The sidebar with search, the new evaluation screen with its Save to choice, and the application shell that replaces the Home, Projects and Project pages.

**Exit criteria:** A finished evaluation opens its revision selected in the sidebar; the old pages are gone and nothing they offered is lost.

#### WI-048 — Sections below an unknown chapter heading, and steps that read every section of their kind

**Parent:** FR-004  
**Depends on:** WI-010  
**Acceptance criteria:** AC-FR004-01

Added after the product owner evaluated a real thesis (DOCX) and the Literature Review step reported "Not found" although the document has "MARCO CONCEPTUAL" and "ESTADO DEL ARTE". Diagnosis on that file (the file is not in the repository on purpose; its heading structure is reproduced, with generic text, in `src-tauri/tests/fixtures/nested_known_headings.docx`): the sections are Heading 2 under a Heading 1 "MARCO REFERENCIAL" that is not in the heading vocabulary. `assemble` (`parser/blocks.rs`) takes the shallowest level among the known headings (1) as the section level, so the two known Heading 2 headings become lines of an `Other` section, which `Document::section` never returns. The same file has "INTRODUCCIÓN" and "PLANTEAMIENTO DEL PROBLEMA" as two `Problem` sections, and `Document::section` returns only the first, so the real problem statement is never sent to the model. Two rules fix both: a known heading starts a section when it sits below an unknown chapter heading, and a step reads every section of its kind joined in document order.

**Exit criteria:** The four tests in `src-tauri/tests/section_nesting.rs` pass with no `ignore`; every existing parser, fingerprint and evaluation test still passes; and the original thesis gives a found Literature Review and a Research Problem that includes both of its sections.

#### WI-049 — Make the CI tests reliable

**Parent:** FR-001  
**Depends on:** WI-006  
**Acceptance criteria:** AC-FR001-06

Added 2026-12-04 after PR #109 (Rust-only) needed two CI reruns, each failing on a different test unrelated to the change, and after a search of the failed runs showed the same kinds of failure before (TASK-095, TASK-096, TASK-098). Three separate causes, none of them planned until now. (1) Frontend focus tests: `RevisionChat.test.tsx` `focus_goes_back_to_the_box_when_the_notice_closes` (line 425) and `ChangeReports.test.tsx` `the_safe_choice_has_the_focus` read `document.activeElement` after a one-second `waitFor` and find `body`; six earlier commits fixed one test each. (2) Rust: `index_worker.rs` `the_model_is_loaded_once_for_many_jobs` failed with `database is locked` in the helper `add_revision`, which opens a second raw connection to the file the worker writes through the `Store` (81 such connections in the tests); the test took about 14 s against 1 to 3 s for its neighbours, consistent with the 5 s busy timeout running out on a slow runner; the application itself uses one connection behind a mutex. (3) Python: `Lists differ: [31] != []` failed twice on TASK-095 and once on `master`; it looks like a real failure, not a timing one, and is not understood yet. Neither (1) nor (2) reproduced locally in 100 and 16 runs, so the first task measures before it changes anything.

**Exit criteria:** The three causes are each explained in the task that handles them; the Python failure is fixed or shown to be harmless; the focus and database tests pass 30 times in a row under CPU load; and a CI rerun is no longer needed to merge a change that passes locally.

### Chat interface (proposed 2026-12-04, stages 2 and 3 of the workspace redesign)

The chat part of the design the owner approved on 2026-12-04: several named chats per revision, reply to a message, copy, regenerate, answers shown as they are written, a summary of old messages, and a chat that is a tab or docked beside the report. `migrations/009_chats.sql` (chats, a chat id and a reply-to id on messages, summaries) is approved in that design. Stage 2 is the backend (WI-050) and stage 3 the interface (WI-051); each needs its own plan in `docs/superpowers/plans/`, written before its first task starts, and the two are independent of WI-049. Calls that cost money (a question, a regeneration, a summary) share the one confirmation the user gives per session (anti-goal of the design). Streaming has not been tried with DeepSeek in this application, so its first task checks the stream format against the provider documentation and a mocked provider before any screen depends on it.

#### WI-050 — Chats, replies, regeneration and summary (backend)

**Parent:** FR-034  
**Depends on:** WI-044, WI-045  
**Acceptance criteria:** AC-FR034-01

Migration 009 and the storage of chats; commands to create, list, rename and delete chats; a question that takes a chat and an optional message to reply to; regeneration; the summary of old messages and the context built from it.

**Exit criteria:** A version-8 database upgrades with every chat message kept, in one chat per revision; each chat keeps its own messages; a reply, a regeneration and a summary work against a mocked provider with a fake embedder and make no call when no piece is relevant; deleting a revision deletes its chats and a clone has none.

#### WI-051 — The chat interface

**Parent:** FR-035  
**Depends on:** WI-050, WI-047  
**Acceptance criteria:** AC-FR035-01

The provider call that streams, the events that carry it to the window and its cancellation, the chat list, the conversation with copy, quote and regenerate, the answer as it arrives, and the tab or dock layout.

**Exit criteria:** An answer appears as it is written and can be stopped; a failed stream keeps what arrived and is marked incomplete; a chat can be created, renamed, deleted, quoted from, copied and regenerated from the window; the chat can be a tab or docked beside the report, with focus and live-region behaviour as in the rest of the application.

#### WI-052 — Recognise misspelled headings

**Parent:** FR-004  
**Depends on:** WI-010  
**Acceptance criteria:** AC-FR004-01

Added 2026-12-14 after a proposal whose methodology heading reads "Metolodologia" was parsed with no Methodology section, so "Objetivos específicos" held most of the document. The owner approved local heading rules first and an AI outline with manual review after them (the outline gets its own requirement and Work Item).

**Exit criteria:** A known heading with one misspelled long word is recognised; a near word that is a different word stays unknown; every existing parser test passes.

#### WI-053 — Keep the Windows quality job installable

**Parent:** FR-001  
**Depends on:** WI-006  
**Acceptance criteria:** AC-FR001-06

Added 2026-12-14 after the `quality` job failed twice at "Install gitleaks" with `unzip: command not found`, which blocks every pull request. The job passed on 2026-12-04, so the runner changed, not the repository.

**Exit criteria:** The `quality` job installs the pinned gitleaks, with its checksum still verified, and runs the project gates.

#### WI-054 — AI outline with manual review

**Parent:** FR-036  
**Depends on:** WI-052, WI-017  
**Acceptance criteria:** AC-FR036-01

Plan: `docs/superpowers/plans/2026-12-14-ai-outline.md`. The parser rebuilds sections from chosen heading lines (`TASK-126`), a command asks the model for them (`TASK-127`) and a review screen confirms them (`TASK-128`). No schema change.

**Exit criteria:** A file with unrecognised headings can be evaluated with sections the user confirmed; without confirmation nothing is sent; the local path is unchanged when the option is off.

#### WI-055 — Unstyled Word files and empty results

**Parent:** FR-004  
**Depends on:** WI-054  
**Acceptance criteria:** AC-FR004-02, AC-FR004-03

Added 2026-12-14 after a Word proposal typed with no styles was evaluated with every section Not found, while the same document as a PDF had four. The owner approved both changes: read such a file by its heading names (`TASK-129`, adr-023), and say why when no section is recognised (`TASK-130`).

**Exit criteria:** An unstyled Word file gets the sections its heading names give; a styled file is read as before; a run with no section says so and points to the AI outline.

## Planning rules

- `TASKS.md` must contain the tasks for these Work Items, with one explicit parent WI per task.
- Work Items and tasks must be completed in dependency order.
- Material ambiguity is a question for the user, not an implementation guess.
