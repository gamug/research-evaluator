# Technical Discovery Specification Package

## Application: Research Evaluation Assistant

- **Project Name**: Research Evaluation Assistant
- **Document Version**: `1.0.0`
- **Author**: Technical Discovery (draft derived from `Research_Evaluation_Assistant_PRD_Full.md`)

---

## 1. Executive Summary & Vision

- **Problem Statement**: Graduate students, researchers, thesis advisors, and reviewers have no fast, structured, explainable way to check the quality of an academic document (problem, objectives, results, conclusions) before submission or review. Manual review is slow and inconsistent.
- **Vision**: A lightweight, single-user Windows desktop application. The user supplies a PDF or DOCX and their own DeepSeek API key, and receives a scored (0-5), evidence-based evaluation as an on-screen result and a professional PDF report with recommendations.
- **Success Metrics**: DeepSeek cost under $0.50 per evaluation. This is a personal project, so no other hard targets are committed; the PRD's installer size under 20 MB is an aspiration, not a gate.
- **Personas**:
  - Graduate Student (Master's/PhD): wants a pre-submission check of the thesis; pain: no early, objective feedback.
  - Thesis Advisor / Professor: wants a quick structured first-pass review of student work; pain: review time.
  - Peer Reviewer / Editorial Board Member (secondary): wants a consistent rubric-based assessment; pain: inconsistent criteria.

---

## 2. Use Case Specifications

### Use Case `UC-001`: Configure the AI provider

- **Primary Actor**: Researcher
- **Secondary Actors**: DeepSeek API
- **Brief Description**: The researcher stores a DeepSeek API key, model, and report language so evaluations can run.
- **Preconditions**: The application is installed and open.
- **Triggers**: First launch, or the user opens Settings.

#### Basic Flow (Happy Path)
1. On first launch the system shows a notice that document text is sent to DeepSeek, and the Researcher accepts it.
2. The Researcher opens Settings and enters the API key, model (`deepseek-chat`), and report language.
3. The system validates the key with a lightweight call to DeepSeek.
4. The system stores the key in encrypted local storage and the other values in SQLite settings.
5. The system confirms the configuration is ready.

#### Exception Flow `UC-001-EX1`: Invalid or unreachable key
1. At step 3, if DeepSeek rejects the key or is unreachable, the system shows the reason and does not store the key.

#### Postconditions
- **Success**: Configuration is saved and evaluations are enabled.
- **Failure**: No key is stored and evaluations stay disabled.

### Use Case `UC-002`: Evaluate an academic document

- **Primary Actor**: Researcher
- **Secondary Actors**: DeepSeek API
- **Brief Description**: The researcher uploads a document and receives section scores, findings, recommendations, and an overall weighted score.
- **Preconditions**: `UC-001` is complete.
- **Triggers**: The user drops or selects a PDF or DOCX and clicks "Generate Evaluation".

#### Basic Flow (Happy Path)
1. The Researcher drops a PDF or DOCX file on the home screen and clicks Generate Evaluation.
2. The extraction scripts parse the file locally and detect its structure (sections, headings), without calling the LLM.
3. The extraction scripts compute general metrics (pages, words, tables, figures, citations, references) locally.
4. The evaluation skill runs each evaluation step on only its detected section, and each step returns a score, justification, and recommendations from DeepSeek.
5. The system aggregates the weighted score and builds the evaluation payload.
6. The system shows the Results screen (overall score, radar chart, score matrix, recommendations).

#### Exception Flow `UC-002-EX1`: Unsupported or unreadable file
1. At step 2, if the file is not a valid PDF/DOCX, is encrypted, or has no extractable text (scanned image), the system reports the reason and stops.

#### Exception Flow `UC-002-EX2`: Required section not found
1. At step 2, if a section a skill needs (for example Objectives) cannot be identified, the system marks that section "Not found" and scores it accordingly instead of failing the whole evaluation.

#### Exception Flow `UC-002-EX3`: AI call fails
1. At step 4, if DeepSeek times out, rate-limits, or returns an invalid payload, the system retries a bounded number of times, then reports which steps failed and offers to retry them.

#### Postconditions
- **Success**: The evaluation is stored locally and displayed.
- **Failure**: No partial score is presented as a final result.

### Use Case `UC-003`: Export the PDF report

- **Primary Actor**: Researcher
- **Preconditions**: An evaluation result exists (`UC-002`).
- **Triggers**: The user clicks PDF Export.

#### Basic Flow (Happy Path)
1. The Researcher clicks PDF Export and chooses a destination.
2. The system renders the report (cover, executive summary, metrics dashboard, evaluation matrix, detailed assessments, improvement opportunities, final recommendation).
3. The system saves the PDF and offers to open it.

#### Exception Flow `UC-003-EX1`: Destination not writable
1. At step 3, if the file cannot be written, the system reports the error and asks for another location.

### Use Case `UC-004`: Install the application

- **Primary Actor**: Researcher
- **Preconditions**: A Windows 10 or Windows 11 computer.
- **Triggers**: The user runs the Windows installer.

#### Basic Flow (Happy Path)
1. The Researcher runs the installer.
2. The system installs the application and creates a Start menu shortcut.
3. The Researcher launches the application.

#### Exception Flow `UC-004-EX1`: WebView2 runtime missing
1. At step 2, if the WebView2 runtime is not installed, the installer installs it before continuing.

### Use Case `UC-005`: Keep revisions of a document in a project

- **Primary Actor**: Researcher
- **Preconditions**: `UC-001` is complete.
- **Triggers**: The user opens the project manager, or picks a project before evaluating a file.

#### Basic Flow (Happy Path)
1. The Researcher creates a project and opens it.
2. The Researcher evaluates a file inside the project (`UC-002`).
3. The system stores the result as a new revision with its date, scores, metrics and content fingerprints.
4. The system shows the revisions of the project on a timeline.
5. The Researcher selects two revisions and the system shows the change in scores, metrics and sections, locally, without the LLM.
6. The Researcher may delete a revision or clone the project.

#### Exception Flow `UC-005-EX1`: Same content already in the project
1. At step 2, if the content matches a revision of the project, the system refuses the file, names the matching revision, and makes no LLM call.

### Use Case `UC-006`: Understand what changed between two revisions (approved by gamug on 2026-12-03)

- **Primary Actor**: Researcher
- **Preconditions**: `UC-005` is complete and the project has two revisions whose text was kept.
- **Triggers**: The user selects two revisions and opens the comparison.

#### Basic Flow (Happy Path)
1. The system shows the score, metric and section changes locally, with what was added, removed and kept in each changed section, and which findings were resolved, are new or remain.
2. The Researcher asks for a change report; the system shows the estimated cost and asks for confirmation.
3. The system sends each changed section (both versions and their evaluations) to the LLM, one call per section, and writes a short report of the changes and improvements in that section.
4. The system keeps the reports so reopening the comparison does not call the LLM again.

#### Exception Flow `UC-006-EX1`: A revision has no stored text
1. At step 1, if a revision has no stored text, the system shows only the hash-based comparison and says why; the change report is not offered.

#### Exception Flow `UC-006-EX2`: One section report fails
1. At step 3, if the call for a section fails, the other reports are kept and the failed section offers a retry.

### Use Case `UC-007`: Chat with a revision (approved by gamug on 2026-12-03)

- **Primary Actor**: Researcher
- **Preconditions**: `UC-005` is complete and the revision's text has been indexed.
- **Triggers**: The user opens the Chat tab of a revision.

#### Basic Flow (Happy Path)
1. After a revision is saved, the system keeps its text in pieces and indexes them in the background; the user is not made to wait.
2. The Researcher opens the Chat tab of the revision and asks a question about the document.
3. The system finds the most relevant pieces locally, sends only those pieces and the question to the LLM, and shows the answer with the sections it came from.
4. The conversation is kept with the revision and can be cleared.

#### Exception Flow `UC-007-EX1`: Indexing is not finished
1. At step 2, if indexing is still running or failed, the chat says so and offers a retry; the rest of the application is not blocked.

#### Exception Flow `UC-007-EX2`: The answer is not in the document
1. At step 3, if no relevant piece is found, the system says the document does not answer the question and makes no LLM call.

### Use Case `UC-008`: Organise revisions and projects in one workspace (approved by gamug on 2026-12-04)

- **Primary Actor**: Researcher
- **Preconditions**: `UC-005` is complete.
- **Triggers**: The user opens the application, or evaluates a document.

#### Basic Flow (Happy Path)
1. The Researcher sees a sidebar with the revisions that belong to no project (Unfiled) and the projects with their revisions, and can search them.
2. The Researcher starts an evaluation, chooses a project, Unfiled or a new project to save it to, and, when it finishes, lands on the new revision.
3. The Researcher renames the revision, moves it to another project, compares it with another revision of its project, chats with it or deletes it.
4. The Researcher renames, clones or deletes a project from the sidebar.

#### Exception Flow `UC-008-EX1`: The target project has the same content
1. At step 3, if the target project already holds a revision with the same content, the move is refused with a message and nothing changes.

### Scope Boundary

- **In scope**: Single-user Windows desktop, PDF/DOCX input, DeepSeek, scoring, PDF report.
- **Out of scope**: Multi-user, cloud sync, plagiarism detection, citation verification, collaborative review, LMS integrations. (Projects with revision history, `UC-005`, were brought forward from Phase 2 on 2026-12-03. Change reports and revision chat, `UC-006` and `UC-007`, were approved by gamug on 2026-12-03. The one-workspace redesign, `UC-008`, was approved on 2026-12-04.)

---

## 3. Functional Requirements & User Stories

### Functional Requirements (EARS Syntax)

| Requirement ID | EARS Pattern | Statement | MoSCoW Priority | Traceability |
| :--- | :--- | :--- | :--- | :--- |
| `FR-002` | Event-Driven | WHEN the user saves a DeepSeek API key, the system shall validate it against DeepSeek before storing it. | Must Have | `UC-001` |
| `FR-003` | Ubiquitous | The system shall store the API key only in encrypted local storage. | Must Have | `UC-001` |
| `FR-004` | Event-Driven | WHEN the user submits a PDF or DOCX file, the extraction scripts shall parse it and detect its sections locally, without calling the LLM. | Must Have | `UC-002` |
| `FR-005` | Unwanted | IF the file is not a valid, readable PDF or DOCX, THEN the system shall report the reason and not start an evaluation. | Must Have | `UC-002` |
| `FR-006` | Event-Driven | WHEN parsing completes, the extraction scripts shall compute the general metrics (pages, sections, words, paragraphs, tables, figures, citations, references, average paragraph length, heading count) locally. | Must Have | `UC-002` |
| `FR-007` | Event-Driven | WHEN the user starts an evaluation, the evaluation skill shall run its steps (Research Problem, Objectives, Literature Review, Methodology, Results, Conclusions, Academic Consistency), each sending only its detected section to the LLM and obtaining a 0-5 score, justification, and recommendations. | Must Have | `UC-002` |
| `FR-008` | Ubiquitous | The system shall compute the overall score as the weighted sum of the section scores using the rubric weights. | Must Have | `UC-002` |
| `FR-009` | Unwanted | IF a section required by an evaluation step is not found, THEN the system shall mark it "Not found" and exclude or score it per the rubric rule. | Must Have | `UC-002` |
| `FR-010` | Unwanted | IF an AI call fails or returns an invalid payload, THEN the system shall retry a bounded number of times and then report the failed steps. | Must Have | `UC-002` |
| `FR-011` | State-Driven | WHILE an evaluation is running, the system shall display per-step progress and allow the user to cancel. | Should Have | `UC-002` |
| `FR-012` | Event-Driven | WHEN an evaluation completes, the system shall display the overall score, radar chart, score matrix, and recommendations. | Must Have | `UC-002` |
| `FR-013` | Event-Driven | WHEN the user clicks PDF Export, the system shall generate the report with the sections defined in the PRD and save it to the chosen location. | Must Have | `UC-003` |
| `FR-014` | Ubiquitous | The system shall write evaluation text in the language set in the configuration. | Should Have | `UC-001` |
| `FR-015` | Optional | WHERE document persistence is enabled, the system shall store evaluations and reports locally in SQLite. | Could Have | `UC-002` |
| `FR-016` | Event-Driven | WHEN the estimated cost of an evaluation exceeds the configured cap, the system shall ask the user to confirm before calling the LLM. | Should Have | `UC-002` |
| `FR-017` | Event-Driven | WHEN the application is launched for the first time, the system shall show a notice that document text is sent to DeepSeek and require acceptance before any evaluation. | Must Have | `UC-001` |
| `FR-018` | Ubiquitous | The system shall be distributable as a single Windows installer built from the repository. | Must Have | `UC-004` |

- **MVP Won't Have**: Multi-user support, cloud synchronization, plagiarism detection, citation verification, collaborative review, LMS integrations, multiple AI providers, custom rubrics, Research Maturity Index, benchmark mode, AI improvement assistant.

Decisions recorded with the user:

- The MVP covers all seven evaluation dimensions of the PRD rubric, delivered as one evaluation skill with step-by-step instructions, as `sdd-init` works, so the PRD's seven separate skills and orchestrator collapse into one skill (`adr-002`).
- Deterministic work (parsing, section detection, metrics) runs in local scripts so the LLM receives only the section text for each step. This keeps token consumption and cost low (`adr-003`).
- Document persistence stays off by default. Projects always save their revisions (`UC-005`, approved 2026-12-03). From 2026-12-04 every evaluation is stored as a revision, in a project or in Unfiled, and the setting is removed (`adr-021`).

### User Story `US-001`: Configure the API key

- **Card**: As a graduate student, I want to enter my DeepSeek API key once, so that I can run evaluations without further setup.
- **Priority**: Must Have
- **Traceability**: `FR-002`, `FR-003`, `UC-001`

#### Acceptance Criteria (Given-When-Then)
```gherkin
SCENARIO: Valid key is stored
  GIVEN the Settings screen is open
  WHEN I enter a valid API key and save
  THEN the key is validated, stored encrypted, and evaluations are enabled

SCENARIO: Invalid key is rejected
  GIVEN the Settings screen is open
  WHEN I enter an invalid API key and save
  THEN an error is shown and no key is stored
```

### User Story `US-002`: Evaluate my thesis

- **Card**: As a graduate student, I want to upload my thesis and get section scores with recommendations, so that I can improve it before submission.
- **Priority**: Must Have
- **Traceability**: `FR-004`, `FR-006`, `FR-007`, `FR-008`, `FR-012`, `FR-016`, `UC-002`

#### Acceptance Criteria (Given-When-Then)
```gherkin
SCENARIO: Successful evaluation
  GIVEN a valid API key and a readable DOCX thesis
  WHEN I click Generate Evaluation
  THEN I see an overall score from 0 to 5, a radar chart, a score matrix, and recommendations per section

SCENARIO: Unreadable file
  GIVEN a scanned PDF without extractable text
  WHEN I upload it
  THEN the system explains why it cannot be evaluated and starts no AI call

SCENARIO: First-run consent
  GIVEN the application is launched for the first time
  WHEN the notice is shown
  THEN no evaluation can start until I accept it
```

### User Story `US-003`: Export a report

- **Card**: As a thesis advisor, I want a professional PDF report of the evaluation, so that I can share it with my student.
- **Priority**: Must Have
- **Traceability**: `FR-013`, `UC-003`

#### Acceptance Criteria (Given-When-Then)
```gherkin
SCENARIO: Export succeeds
  GIVEN an evaluation result is displayed
  WHEN I click PDF Export and choose a location
  THEN a PDF with cover, summary, metrics, matrix, detailed assessments, and recommendations is saved there
```

### User Story `US-004`: Recover from AI failure

- **Card**: As a researcher, I want to retry only the steps that failed, so that a transient API error does not cost me the whole evaluation.
- **Priority**: Should Have
- **Traceability**: `FR-010`, `FR-011`, `UC-002`

#### Acceptance Criteria (Given-When-Then)
```gherkin
SCENARIO: Partial failure
  GIVEN one step's call fails after retries
  WHEN the evaluation ends
  THEN the failed step is listed and I can retry it without re-running the others
```

---

## 4. Technology Stack Selection & MCDM Matrix

### Multi-Criteria Decision-Making (MCDM) Evaluation

Evaluating the desktop framework. Scores are the discovery team's proposal (1-5) and are for the user to challenge; the PRD already names Tauri.

| Evaluation Criteria | Weight (1-5) | Option A: Tauri + React/TS (Rust) | Option B: Electron + React/TS | Option C: .NET (WPF/WinUI) |
| :--- | :---: | :---: | :---: | :---: |
| **Installer / memory footprint** | 4 | 5 | 2 | 4 |
| **Team skill alignment** | 5 | 3 (no Rust experience, willing to learn) | 4 | 2 |
| **Ecosystem for PDF/DOCX parsing and PDF reports** | 4 | 2 | 5 | 4 |
| **AI coding proficiency (LLM support)** | 3 | 4 | 5 | 4 |
| **Security model and secret storage** | 4 | 5 | 3 | 4 |
| **Weighted Score Total** | -- | **75 / 100** | **75 / 100** | **70 / 100** |

**Decision**: Tauri + React + TypeScript + Tailwind + Rust + SQLite, as the PRD recommends. Tauri ties with Electron on score; the tie is broken in Tauri's favor by the installer-size and security goals and by the user's stated willingness to learn Rust. Report generation uses HTML rendered in the webview and printed to PDF (`adr-005`), which removes the weakest Rust ecosystem gap.

The extraction scripts are written in Rust inside the Tauri backend (single small binary), accepting a smaller DOCX/PDF library ecosystem (`RSK-005`).

---

## 5. Architecture Decision Records (ADRs)

### `adr-001`: Use Tauri with a React/TypeScript frontend and Rust backend

- **Context**: The PRD requires a lightweight Windows desktop app (installer under 20 MB, low memory, strong security model) for a single user.
- **Decision**: Build with Tauri 2, React, TypeScript, TailwindCSS, and shadcn/ui. The Rust side owns file access, parsing orchestration, AI calls, storage, and secrets.
- **Consequences (Positive)**: Small installer, low memory, narrow permission surface, native Windows packaging.
- **Consequences (Trade-offs)**: Smaller Rust library ecosystem for document parsing; mitigated by `adr-003`. Depends on the WebView2 runtime on Windows.
- **Traceability**: `FR-004`, `FR-012`, `UC-002`

### `adr-002`: One evaluation skill with ordered steps, behind a provider interface

- **Context**: The PRD defines a single orchestrator invoking seven skills. The user prefers one skill that carries all the steps, in the style of `sdd-init`, with scripts doing the mechanical work to limit token use. The PRD also lists future models (deepseek-reasoner, GPT-5, Claude, Gemini).
- **Decision**: Implement one evaluation skill whose steps (one per rubric dimension) each use a versioned prompt and a strict JSON output schema (score, justification, evidence, recommendations). Steps call the LLM through an `LlmProvider` interface with DeepSeek `deepseek-chat` as the only MVP implementation. Prompts live in `prompts/` and are recorded in `prompt_versions`.
- **Consequences (Positive)**: A single entry point; steps are testable alone; adding a provider or step does not change the flow; scores are reproducible per prompt version.
- **Consequences (Trade-offs)**: Requires schema validation and bounded retries for malformed model output; one call per step costs more than one monolithic prompt, bounded by section-scoped input and the cost cap (`FR-016`).
- **Traceability**: `FR-007`, `FR-008`, `FR-010`, `FR-016`, `UC-002`

### `adr-003`: Extract structure and metrics with local scripts, not the LLM

- **Context**: Metrics, section detection, and every evaluation step depend on reliable PDF and DOCX parsing; PDFs have no semantic structure; sending whole documents to the LLM would exceed context limits and the cost target.
- **Decision**: Local extraction scripts parse the file into one normalized document model (sections, paragraphs, tables, figures, citations, references) and compute all metrics. Section detection uses heading heuristics; the LLM is not used for extraction. Each evaluation step receives only its section from this model.
- **Consequences (Positive)**: Low and predictable token use; one model for metrics and steps; works offline up to the AI call.
- **Consequences (Trade-offs)**: Metric accuracy for PDFs (figures, citations) is heuristic and must be labeled approximate; scanned PDFs are unsupported in the MVP (no OCR); the scripts are written in Rust inside the Tauri backend (see section 4), so parser library choice carries risk (`RSK-005`).
- **Traceability**: `FR-004`, `FR-005`, `FR-006`, `FR-009`, `UC-002`

### `adr-004`: Store the API key in the OS credential store; other data in SQLite

- **Context**: The PRD requires encrypted secrets storage and no document persistence unless enabled.
- **Decision**: Keep the API key in Windows Credential Manager through the Rust backend, never in SQLite or logs. SQLite holds settings, prompt versions, and (only when enabled) evaluations and reports.
- **Consequences (Positive)**: Key is protected by the OS account; the frontend never sees the stored key.
- **Consequences (Trade-offs)**: Tied to Windows credential APIs; a future macOS/Linux port needs a keyring abstraction.
- **Traceability**: `FR-003`, `FR-015`, `UC-001`

### `adr-005`: Generate the PDF report from HTML printed by the webview

- **Context**: The report design needs Inter/IBM Plex fonts, a radar chart, cards, and a color palette; Rust PDF libraries make this costly.
- **Decision**: Render the report as an HTML/CSS page (reusing the React chart components) and print it to PDF through the webview.
- **Consequences (Positive)**: The on-screen results and the report share one design; no Rust PDF library; fast iteration.
- **Consequences (Trade-offs)**: Pagination and print CSS need care; output quality depends on the WebView2 print engine.
- **Traceability**: `FR-013`, `UC-003`

---

## 6. Development Environment Setup

- **Target platforms**: Windows 10 and Windows 11 (runtime); development on Windows 11.
- **Source hosting**: Git hosted on GitHub (existing repository).
- **Runtimes and version managers**: Rust stable via `rustup` pinned with `rust-toolchain.toml`; Node.js 22 LTS pinned in `.nvmrc` and `package.json` engines; `pnpm`.
- **Environment isolation**: Host-only: Tauri builds need the Windows WebView2 runtime and MSVC build tools, which do not containerize well.
- **Local services**: None.
- **Editor configuration**: Shared `.vscode/settings.json` and recommended extensions (rust-analyzer, Tauri, ESLint, Prettier, Tailwind CSS IntelliSense).
- **Configuration variables**: `.env.example` lists `DEEPSEEK_API_KEY` (used only by tests and development, never packaged); the real key is entered in the app and lives in the OS credential store. Local values stay out of Git.
- **Code quality**: `cargo fmt`, `cargo clippy`, ESLint, Prettier, and `tsc --noEmit`, run by the pre-commit hook.
- **Verification command**:
  ```bash
  pnpm install && pnpm test && cargo test --manifest-path src-tauri/Cargo.toml
  ```

---

## 7. Risk Assessment & MVP Roadmap

### Risk Matrix

Impact and Probability use 1 (Low) to 3 (High); Score = Impact × Probability. A score of 6 or more requires a mitigation plan.

| Risk ID | Description | Impact | Probability | Score | Mitigation Plan |
| :--- | :--- | :---: | :---: | :---: | :--- |
| `RSK-001` | PDF structure detection is unreliable (no headings, two-column layouts, scanned files), so skills evaluate the wrong text. | High (3) | High (3) | **9** | Build a parser test corpus of real theses and papers; flag low-confidence sections in the UI; allow manual section correction (UNRESOLVED scope); reject scanned PDFs explicitly. |
| `RSK-002` | LLM scores are inconsistent or unjustified, undermining trust in a "0-5" number. | High (3) | High (3) | **9** | Strict JSON schema with required evidence quotes; temperature 0; anchored rubric descriptors per score level; run-to-run variance test before release; label scores as AI-assisted. |
| `RSK-003` | Long documents exceed context limits or make costs and latency unacceptable. | High (3) | Medium (2) | **6** | Section-scoped prompts from local extraction (`adr-003`), a pre-run cost estimate with a confirmation cap (`FR-016`), and a size limit. |
| `RSK-004` | Confidential unpublished research is sent to a third-party API, causing privacy or institutional-policy objections. | High (3) | Medium (2) | **6** | First-run consent notice (`FR-017`), no persistence by default, no logging of document content, and the provider named in the report. |
| `RSK-005` | Rust ecosystem lacks mature DOCX and PDF parsing, slowing the MVP. | Medium (2) | High (3) | **6** | Spike parsing in week 1; report generation avoids Rust via `adr-005`; if the spike fails, move extraction to a bundled sidecar (open question in section 4). |
| `RSK-006` | The DeepSeek API changes, is rate-limited, or is unavailable in the user's region. | Medium (2) | Medium (2) | **4** | Provider interface (`adr-002`), bounded retries, and clear error reporting. |
| `RSK-007` | No prior Rust experience slows development of the backend. | Medium (2) | High (3) | **6** | Keep Rust glue thin, build the UI and prompts first, use a tutorial project first, and rely on the coding agent with the project's tests. |
| `RSK-008` | The Windows installer is unsigned, so SmartScreen warns users; the WebView2 bootstrapper needs internet access on first install; and the installer may behave differently on Windows 10 and Windows 11. | Medium (2) | High (3) | **6** | Ship unsigned in the MVP and document the SmartScreen warning in the README; document the internet requirement of the WebView2 bootstrapper; test the installer on a Windows 10 and a Windows 11 virtual machine; code signing becomes a Phase 2 item. |

### Phased Roadmap

- **MVP**: First-run consent and settings with key storage, local PDF/DOCX extraction with metrics, the single evaluation skill covering all seven dimensions, weighted scoring, cost confirmation above a configurable cap, Results screen, PDF export, and a Windows installer. The PRD's 3-5 week estimate is indicative only, since this is a personal project.
- **Next phases**: Phase 2 (4-6 weeks per the PRD): code signing, evaluation history and persistence, rubric engine, visual analytics, explainable scores. Phase 3: multi-model support, benchmark mode, citation consistency engine.

---

## 8. Governance & Workflow

- **Version control**: integration branch `master`; no direct commits to it. Unrelated work on an in-flight pull request goes to a new branch after asking the user.
- **Commits**: Conventional Commits with the `[FR][WI][TASK]` suffix, enforced by a commit hook; hooks and CI scan for secrets with `gitleaks`.
- **CI**: `.github/workflows/validators.yml` (inherited) also runs, in order: `cargo fmt --check`, `cargo clippy`, `cargo test`, ESLint, `tsc --noEmit`, and the frontend tests.
- **Tool configuration**: `rust-toolchain.toml`, `eslint.config.js`, and `.prettierrc` are canonical; Rust tests live beside the code and in `src-tauri/tests/`; frontend tests mirror `src/`; tests use fixture documents and a mocked DeepSeek, never the live API.
- **Coding agent**: Claude Code, instruction file `CLAUDE.md` (created with `/init`, tracked in Git), which must reference `.sdd/constitution.md` and `.sdd/SPEC.md`.
- **Agent limits**: New external services, new heavy dependencies, changes to the SQLite schema, and changes to the secret-storage approach require approval; never rewrite history already pushed to `master`. Agents leave the working tree on the pushed PR branch.
- **Naming**: "evaluation" for one run over a document; "step" for one evaluation dimension inside the evaluation skill; "report" for the exported PDF.
- **Governance**: Constitution version `1.0.0`, ratified on approval; amendments are logged in `.sdd/CHANGELOG.md`.

---

## 9. Approval

- **Approved by**: gamug
- **First approved on**: 2026-12-02
- **Approved on**: 2026-12-02
- **Approved content**: sha256:9500715dcc7f0d9e8d393f8d610c9b8b6cacfba7e7b40793d83aaf2529b6a5ee

## Configuration Decisions

Source is `PRODUCT.md § <section>` (an existing heading, or its number, with no subsections and whose text contains the value) or `user, YYYY-MM-DD` for values the user decided or confirmed. Lists and maps are recorded as compact JSON; escape `|` as `\|`.

| Key | Value | Source |
| :--- | :--- | :--- |
| `agent.destructive_history_boundary` | {"pushed history":"never rewrite history already pushed to master","working tree":"never discard uncommitted changes with checkout or reset without approval"} | user, 2026-12-02 |
| `agent.init_command_if_missing` | /init | user, 2026-12-02 |
| `agent.instruction_file` | CLAUDE.md | PRODUCT.md § 8 |
| `agent.leave_on_pr_branch` | yes | user, 2026-12-02 |
| `agent.must_exist` | yes | user, 2026-12-02 |
| `agent.must_reference` | [".sdd/constitution.md",".sdd/SPEC.md"] | PRODUCT.md § 8 |
| `agent.scope_expansion_requires_approval` | ["New external services or providers","New heavy dependencies","SQLite schema changes","Secret-storage changes"] | user, 2026-12-02 |
| `agent.tracked` | yes | user, 2026-12-02 |
| `code_git.direct_commits_to_integration_branch` | no | PRODUCT.md § 8 |
| `code_git.unrelated_work_on_inflight_pr` | create a new branch after asking the user | user, 2026-12-02 |
| `commands.ci_test` | pnpm test:ci && cargo test --manifest-path src-tauri/Cargo.toml | user, 2026-12-02 |
| `commands.dependency_install` | pnpm install | user, 2026-12-02 |
| `commands.format_check` | pnpm format:check && cargo fmt --manifest-path src-tauri/Cargo.toml --check | user, 2026-12-02 |
| `commands.lint` | pnpm lint && cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings | user, 2026-12-02 |
| `commands.pre_commit` | pnpm run precommit | user, 2026-12-02 |
| `commands.test` | pnpm test && cargo test --manifest-path src-tauri/Cargo.toml | user, 2026-12-02 |
| `commands.type_check` | pnpm tsc --noEmit | user, 2026-12-02 |
| `domain_sections` | [{"title":"Document extraction","rules":["Parsing, section detection, and metrics run locally in Rust and never call the LLM (adr-003).","All extraction output goes through one normalized document model of sections, paragraphs, tables, figures, citations, and references.","PDF-derived metrics are heuristic and must be labeled approximate in the UI and the report.","Scanned PDFs without extractable text are rejected with an explicit reason; there is no OCR in the MVP.","A section that cannot be detected is marked Not found, never guessed (FR-009)."]},{"title":"Evaluation and LLM integration","rules":["The application has one evaluation skill whose ordered steps cover the seven rubric dimensions (adr-002).","Each step sends only its detected section to the LLM and uses a versioned prompt from prompts/ with a strict JSON output schema.","LLM calls go through the LlmProvider interface; DeepSeek deepseek-chat is the only MVP provider.","Invalid model output is retried a bounded number of times, then reported per failed step (FR-010).","The estimated cost is shown before the run and confirmed when it exceeds the configured cap (FR-016).","The overall score is the weighted sum of the step scores with the rubric weights (FR-008)."]},{"title":"Security and privacy","rules":["The DeepSeek API key lives only in Windows Credential Manager and is never written to SQLite, logs, or the frontend (adr-004).","The first-run consent notice must be accepted before any evaluation (FR-017).","Document content is never logged, and document persistence is off by default (FR-015).","Communication with DeepSeek uses TLS, and the provider is named in the report.","Tests use a mocked provider and never a real API key."]},{"title":"Report generation","rules":["The PDF report is rendered as HTML and CSS in the webview and printed to PDF (adr-005).","The on-screen Results screen and the report share the same chart components and design tokens.","The report follows the PRD structure: cover, executive summary, metrics dashboard, evaluation matrix, detailed assessments, improvement opportunities, final recommendation (FR-013)."]}] | user, 2026-12-02 |
| `governance.amendment_log_source` | .sdd/CHANGELOG.md | PRODUCT.md § 8 |
| `governance.last_amended` | 2026-12-02 | user, 2026-12-02 |
| `governance.ratified` | 2026-12-02 | user, 2026-12-02 |
| `governance.version` | 1.0.0 | PRODUCT.md § 8 |
| `known_constraints` | ["Scanned PDFs are unsupported in the MVP (no OCR).","PDF-derived metrics are approximate.","Evaluation cost is targeted under $0.50 per evaluation.","The application targets Windows 10 and Windows 11 only.","Projects keep revisions without document text; there is no text diff."] | user, 2026-12-02 |
| `naming.mappings` | {"evaluation":"one run over a document","step":"one evaluation dimension inside the evaluation skill","report":"the exported PDF","section":"a detected part of the document in the normalized document model"} | user, 2026-12-02 |
| `project.excluded_components` | ["Multi-user support","Cloud synchronization","Plagiarism detection","Citation verification","Collaborative review","LMS integrations"] | user, 2026-12-02 |
| `project.integration_branch` | master | PRODUCT.md § 8 |
| `project.kind` | Windows desktop application (Tauri, single-user) | user, 2026-12-02 |
| `project.name` | Research Evaluation Assistant | user, 2026-12-02 |
| `project.source_dir` | src | user, 2026-12-02 |
| `project.tests_dir` | tests/app | user, 2026-12-02 |
| `project_structure.config` | {"typescript":"tsconfig.json","eslint":"eslint.config.js","prettier":".prettierrc","rust_toolchain":"rust-toolchain.toml","rust_format":"rustfmt.toml","commits":"commitlint.config.js","secrets":".gitleaks.toml","tauri":"src-tauri/tauri.conf.json"} | user, 2026-12-02 |
| `project_structure.tests` | {"frontend":"Vitest tests in tests/app mirror src/ and stay hermetic","rust":"unit tests beside the code and integration tests in src-tauri/tests","fixtures":"sample PDF and DOCX fixtures only; DeepSeek is always mocked, never the live API"} | user, 2026-12-02 |
| `quality.ci_file` | .github/workflows/validators.yml | PRODUCT.md § 8 |
| `quality.ci_gate_order` | ["gitleaks","cargo fmt --check","cargo clippy","cargo test","ESLint","Prettier","tsc --noEmit","frontend tests"] | user, 2026-12-02 |
| `quality.commit_hook` | commitlint, run by a husky commit-msg hook | user, 2026-12-02 |
| `quality.secret_scanner` | gitleaks | PRODUCT.md § 8 |
| `runtime.dependency_manifest` | package.json and src-tauri/Cargo.toml | user, 2026-12-02 |
| `runtime.language` | TypeScript and Rust | user, 2026-12-02 |
| `runtime.lockfile` | pnpm-lock.yaml | user, 2026-12-02 |
| `runtime.package_manager` | pnpm | PRODUCT.md § 6 |
| `runtime.version` | Node 22 LTS, Rust stable | user, 2026-12-02 |
