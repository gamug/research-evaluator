# Specification

## Functional requirements

### FR-001 — Discover and initialize the project

The project must complete the ordered Work Items in [`PLAN.md`](./PLAN.md). The hierarchy is strictly:

```text
FR-001
└── Work Items
    └── Tasks
```

FR-001 does not define the project's purpose, scope, product, stack, or architecture in advance. Those decisions are discovered through WI-001 and then applied by the remaining Work Items. FR-001 is reserved for initialization: the product requirements discovered in WI-001 are numbered from `FR-002`, and `validate_discovery.py` rejects an `FR-001` row in `docs/PRODUCT.md`.

## Product functional requirements

These requirements come from the approved `docs/PRODUCT.md` section 3 and are numbered from `FR-002`. The statements below are copied from it; Work Items for them are planned before implementation starts, not during initialization.

### FR-002 — Validate the API key before storing it

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-001`
- **Statement**: WHEN the user saves a DeepSeek API key, the system shall validate it against DeepSeek before storing it.

### FR-003 — Store the API key encrypted

- **Pattern**: Ubiquitous
- **Priority**: Must Have
- **Traceability**: `UC-001`
- **Statement**: The system shall store the API key only in encrypted local storage.

### FR-004 — Parse documents and detect sections locally

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: WHEN the user submits a PDF or DOCX file, the extraction scripts shall parse it and detect its sections locally, without calling the LLM.

### FR-005 — Reject invalid files

- **Pattern**: Unwanted
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: IF the file is not a valid, readable PDF or DOCX, THEN the system shall report the reason and not start an evaluation.

### FR-006 — Compute document metrics locally

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: WHEN parsing completes, the extraction scripts shall compute the general metrics (pages, sections, words, paragraphs, tables, figures, citations, references, average paragraph length, heading count) locally.

### FR-007 — Run the evaluation steps

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: WHEN the user starts an evaluation, the evaluation skill shall run its steps (Research Problem, Objectives, Literature Review, Methodology, Results, Conclusions, Academic Consistency), each sending only its detected section to the LLM and obtaining a 0-5 score, justification, and recommendations.

### FR-008 — Compute the weighted overall score

- **Pattern**: Ubiquitous
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: The system shall compute the overall score as the weighted sum of the section scores using the rubric weights.

### FR-009 — Handle missing sections

- **Pattern**: Unwanted
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: IF a section required by an evaluation step is not found, THEN the system shall mark it "Not found" and exclude or score it per the rubric rule.

### FR-010 — Retry and report failed AI calls

- **Pattern**: Unwanted
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: IF an AI call fails or returns an invalid payload, THEN the system shall retry a bounded number of times and then report the failed steps.

### FR-011 — Show progress and allow cancel

- **Pattern**: State-Driven
- **Priority**: Should Have
- **Traceability**: `UC-002`
- **Statement**: WHILE an evaluation is running, the system shall display per-step progress and allow the user to cancel.

### FR-012 — Display the evaluation results

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-002`
- **Statement**: WHEN an evaluation completes, the system shall display the overall score, radar chart, score matrix, and recommendations.

### FR-013 — Export the PDF report

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-003`
- **Statement**: WHEN the user clicks PDF Export, the system shall generate the report with the sections defined in the PRD and save it to the chosen location.

### FR-014 — Write evaluations in the configured language

- **Pattern**: Ubiquitous
- **Priority**: Should Have
- **Traceability**: `UC-001`
- **Statement**: The system shall write evaluation text in the language set in the configuration.

### FR-015 — Persist evaluations when enabled

- **Pattern**: Optional
- **Priority**: Could Have
- **Traceability**: `UC-002`
- **Statement**: WHERE document persistence is enabled, the system shall store evaluations and reports locally in SQLite.

### FR-016 — Confirm cost above the cap

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-002`
- **Statement**: WHEN the estimated cost of an evaluation exceeds the configured cap, the system shall ask the user to confirm before calling the LLM.

### FR-017 — Require first-run consent

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-001`
- **Statement**: WHEN the application is launched for the first time, the system shall show a notice that document text is sent to DeepSeek and require acceptance before any evaluation.

### FR-018 — Build a Windows installer

- **Pattern**: Ubiquitous
- **Priority**: Must Have
- **Traceability**: `UC-004`
- **Statement**: The system shall be distributable as a single Windows installer built from the repository.

> **Added 2026-12-03, approved by gamug the same day (UC-005 in `docs/PRODUCT.md`, adr-016, `sha2`).** `FR-019` to `FR-025` bring the Phase 2 history work forward as projects with revisions. They need `UC-005` in `docs/PRODUCT.md`, the removal of the evaluation history screen from the MVP exclusions, and `adr-016` accepted. No Work Item `WI-026` to `WI-033` starts before that.

### FR-019 — Create and manage projects

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-005`
- **Statement**: WHEN the user creates a project, the system shall store it locally in SQLite and list it in the project manager, where the user can open, rename and delete it.

### FR-020 — Keep each evaluation as a revision of a project

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-005`
- **Statement**: WHEN an evaluation of a file completes inside a project, the system shall always store it in SQLite as a new revision of that project, with its date, file name, scores, metrics and content fingerprints, regardless of the persistence setting of `FR-015`.

### FR-021 — Refuse a file whose content is already in the project

- **Pattern**: Unwanted
- **Priority**: Should Have
- **Traceability**: `UC-005`
- **Statement**: IF the content of the submitted file matches a revision already in the project, THEN the system shall refuse to evaluate it, name the matching revision, and make no LLM call.

### FR-022 — Show the revision history as a timeline

- **Pattern**: Ubiquitous
- **Priority**: Should Have
- **Traceability**: `UC-005`
- **Statement**: The system shall show the revisions of a project on a timeline ordered by date, with each revision as a dated point carrying its overall score.

### FR-023 — Compare two revisions

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-005`
- **Statement**: WHEN the user selects two revisions, the system shall compare them locally and show the change in the overall score, each step score, each metric, and which sections changed, without calling the LLM.

### FR-024 — Delete a revision

- **Pattern**: Event-Driven
- **Priority**: Could Have
- **Traceability**: `UC-005`
- **Statement**: WHEN the user selects a revision on the timeline and confirms, the system shall delete that revision and its stored evaluation from the project.

### FR-025 — Clone a project

- **Pattern**: Event-Driven
- **Priority**: Could Have
- **Traceability**: `UC-005`
- **Statement**: WHEN the user clones a project in the project manager, the system shall create a new project with a new name that carries a copy of the revisions of the source project.

**MVP Won't Have**: multi-user support, cloud synchronization, plagiarism detection, citation verification, collaborative review, LMS integrations, multiple AI providers, custom rubrics, Research Maturity Index, benchmark mode, AI improvement assistant, evaluation history screen.

## Acceptance criteria

Each criterion uses the constitution's executable GIVEN-WHEN-THEN form. A criterion may have several scenarios under the same ID.

- **AC-FR001-01:**

  ```gherkin
  SCENARIO: Discovery package approved
    GIVEN the discovery phases are complete
    WHEN the user approves `docs/PRODUCT.md`
    THEN it contains the complete discovery package
    AND it has no unresolved decisions
    AND it records the user's approval
    AND `validate_discovery.py` passes without `--draft`
  ```

  ```gherkin
  SCENARIO: Discovery ADRs accepted
    GIVEN `docs/PRODUCT.md` is approved
    WHEN the seeded ADRs are accepted
    THEN the root `adr.md` holds the discovery ADRs
    AND each is `Accepted` with `Approved by` and `Approved on` filled from the approver and first approval date recorded in `docs/PRODUCT.md`
  ```

- **AC-FR001-02:**

  ```gherkin
  SCENARIO: Configuration built
    GIVEN an approved `docs/PRODUCT.md`
    WHEN root `config.yaml` is built
    THEN it defines every key the constitution template requires
    AND each value's source (`PRODUCT.md § <section>` or `user, YYYY-MM-DD`) is recorded in the `Configuration Decisions` table of `docs/PRODUCT.md`
    AND `validate_config.py check` passes
  ```

- **AC-FR001-03:**

  ```gherkin
  SCENARIO: Constitution rendered
    GIVEN a `config.yaml` that passes `validate_config.py check`
    WHEN `validate_config.py render` runs
    THEN `.sdd/constitution.md` has no placeholders left
  ```

  ```gherkin
  SCENARIO: SDD objects synchronized
    GIVEN a rendered `.sdd/constitution.md`
    WHEN the other canonical `.sdd/` artifacts are created
    THEN they are synchronized with `docs/PRODUCT.md`
  ```

- **AC-FR001-04:**

  ```gherkin
  SCENARIO: Project structure created
    GIVEN the approved constitution and `docs/PRODUCT.md`
    WHEN the project structure is created
    THEN the approved project structure and non-programmatic dependencies exist
    AND no product source code has been implemented
  ```

- **AC-FR001-05:**

  ```gherkin
  SCENARIO: Environment created
    GIVEN the approved project structure exists
    WHEN the selected development environment is created
    THEN its documented baseline checks pass without committed secrets
  ```

- **AC-FR001-06:**

  ```gherkin
  SCENARIO: Environment reproduced
    GIVEN a clean checkout and every documented prerequisite
    WHEN the environment initialization is run
    THEN it reproduces the documented setup
  ```

  ```gherkin
  SCENARIO: Missing prerequisite reported
    GIVEN a clean checkout missing a documented prerequisite
    WHEN the environment initialization is run
    THEN it reports an actionable error
  ```

- **AC-FR002-01:**

  ```gherkin
  SCENARIO: Validate the API key before storing it
    GIVEN the Settings screen is open
    WHEN the user saves an API key
    THEN the key is validated against DeepSeek before it is stored
    AND an invalid key is rejected with the reason and not stored
  ```

- **AC-FR003-01:**

  ```gherkin
  SCENARIO: Store the API key encrypted
    GIVEN a valid API key is saved
    WHEN storage is inspected
    THEN the key is only in the encrypted OS credential store
    AND it appears in neither SQLite nor logs
  ```

- **AC-FR004-01:**

  ```gherkin
  SCENARIO: Parse documents and detect sections locally
    GIVEN a valid PDF or DOCX file
    WHEN the user submits it
    THEN local scripts produce the section model without any LLM call
  ```

- **AC-FR005-01:**

  ```gherkin
  SCENARIO: Reject invalid files
    GIVEN a file that is not a valid, readable PDF or DOCX
    WHEN the user submits it
    THEN the reason is reported
    AND no evaluation or AI call starts
  ```

- **AC-FR006-01:**

  ```gherkin
  SCENARIO: Compute document metrics locally
    GIVEN a parsed document
    WHEN parsing completes
    THEN pages, sections, words, paragraphs, tables, figures, citations, references, average paragraph length, and heading count are computed locally
  ```

- **AC-FR007-01:**

  ```gherkin
  SCENARIO: Run the evaluation steps
    GIVEN a parsed document and a valid configuration
    WHEN the user starts an evaluation
    THEN each of the seven steps sends only its detected section to the LLM
    AND each returns a 0-5 score, justification, and recommendations
  ```

- **AC-FR008-01:**

  ```gherkin
  SCENARIO: Compute the weighted overall score
    GIVEN step scores for the evaluated sections
    WHEN the overall score is computed
    THEN it equals the weighted sum using the rubric weights
  ```

- **AC-FR009-01:**

  ```gherkin
  SCENARIO: Handle missing sections
    GIVEN a document with no detectable Objectives section
    WHEN the evaluation runs
    THEN that section is marked Not found
    AND the evaluation completes for the other sections
  ```

- **AC-FR010-01:**

  ```gherkin
  SCENARIO: Retry and report failed AI calls
    GIVEN a step whose AI call fails or returns an invalid payload
    WHEN retries are exhausted
    THEN the failed step is reported
    AND the user can retry only that step
  ```

- **AC-FR011-01:**

  ```gherkin
  SCENARIO: Show progress and allow cancel
    GIVEN an evaluation is running
    WHEN the user watches the screen
    THEN per-step progress is shown
    AND the user can cancel
  ```

- **AC-FR012-01:**

  ```gherkin
  SCENARIO: Display the evaluation results
    GIVEN an evaluation completes
    WHEN the Results screen opens
    THEN it shows the overall score, radar chart, score matrix, and recommendations
  ```

- **AC-FR013-01:**

  ```gherkin
  SCENARIO: Export the PDF report
    GIVEN an evaluation result is displayed
    WHEN the user clicks PDF Export and chooses a location
    THEN a PDF with the sections defined in the PRD is saved there
  ```

- **AC-FR014-01:**

  ```gherkin
  SCENARIO: Write evaluations in the configured language
    GIVEN a configured report language
    WHEN an evaluation completes
    THEN justifications and recommendations are written in that language
  ```

- **AC-FR015-01:**

  ```gherkin
  SCENARIO: Persist evaluations when enabled
    GIVEN document persistence is enabled
    WHEN an evaluation completes
    THEN the evaluation and report are stored in SQLite
    AND nothing is stored when persistence is disabled
  ```

- **AC-FR016-01:**

  ```gherkin
  SCENARIO: Confirm cost above the cap
    GIVEN the estimated cost exceeds the configured cap
    WHEN the user starts an evaluation
    THEN the user must confirm before any LLM call
  ```

- **AC-FR017-01:**

  ```gherkin
  SCENARIO: Require first-run consent
    GIVEN the application is launched for the first time
    WHEN the consent notice is shown
    THEN no evaluation can start until it is accepted
  ```

- **AC-FR018-01:**

  ```gherkin
  SCENARIO: Build a Windows installer
    GIVEN the repository at a release commit
    WHEN the installer build runs
    THEN a single Windows installer is produced
    AND installing it on Windows 10 or 11 creates a Start menu shortcut that launches the application
  ```

- **AC-FR019-01:**

  ```gherkin
  SCENARIO: Create and manage projects
    GIVEN the project manager is open
    WHEN the user creates a project named "Thesis"
    THEN the project is stored in SQLite and listed
    AND the user can open, rename and delete it, and a deleted project disappears with all its revisions
  ```

- **AC-FR020-01:**

  ```gherkin
  SCENARIO: Keep each evaluation as a revision
    GIVEN a project exists and document persistence is disabled
    WHEN an evaluation of a file completes in that project
    THEN a new revision with its date, scores, metrics and content fingerprints is stored
    AND no document text and no verbatim quote is stored
    AND an incomplete or failed evaluation stores no revision
  ```

- **AC-FR021-01:**

  ```gherkin
  SCENARIO: Refuse a file whose content is already in the project
    GIVEN a project holds a revision with some content
    WHEN the user submits a file with the same extracted content, even under another name or format
    THEN the evaluation is refused and the matching revision is named
    AND no LLM call is made and no cost estimate is requested
  ```

- **AC-FR022-01:**

  ```gherkin
  SCENARIO: Show the revision history as a timeline
    GIVEN a project has three revisions
    WHEN the user opens the project
    THEN a timeline shows three points ordered by date, each with its overall score
    AND selecting a point shows that revision's evaluation
  ```

- **AC-FR023-01:**

  ```gherkin
  SCENARIO: Compare two revisions
    GIVEN a project has two revisions
    WHEN the user selects both and compares
    THEN the overall score change, each step score change, each metric change and the sections that changed are shown
    AND no LLM call is made
  ```

- **AC-FR024-01:**

  ```gherkin
  SCENARIO: Delete a revision
    GIVEN a project has several revisions
    WHEN the user selects one on the timeline and confirms the deletion
    THEN that revision is removed and the others are unchanged
    AND the same content can be evaluated again in that project
  ```

- **AC-FR025-01:**

  ```gherkin
  SCENARIO: Clone a project
    GIVEN a project with revisions
    WHEN the user clones it with a new name
    THEN a new project holds copies of those revisions
    AND changes to the clone do not affect the source
  ```

## Traceability

- FR-001 contains WI-001 through WI-006.
- WI-001 through WI-006 implement `AC-FR001-01` through `AC-FR001-06`, respectively.
- Each WI contains its own implementation tasks in [`TASKS.md`](./TASKS.md).
- Every task must identify exactly one parent WI.
- Every task must reference the acceptance-criteria ID it implements.
- No task may exist without a WI, and no WI may exist without FR-001.
- Each product requirement `FR-002` through `FR-025` has one acceptance criterion `AC-FRxxx-01` and traces to the use cases named in `docs/PRODUCT.md`.
- Work Items and tasks for the product requirements are added to `PLAN.md` and `TASKS.md` before implementation starts, each with one parent FR.
