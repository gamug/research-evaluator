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
- **Note (2026-12-04)**: Superseded in practice by `FR-032` and `adr-021`: every evaluation is now stored as a revision (in a project or in Unfiled) and the persistence setting is removed. The older `evaluations` table is no longer written.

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

> **Proposed and approved by gamug on 2026-12-03 (approval of `UC-006`, `UC-007`, `adr-017` to `adr-020`, and the dependencies they name; the exact crates and model are still confirmed after the spike in `TASK-073`).** `FR-026` to `FR-031` make the comparison deeper and add a chat with each revision. They keep the text of a revision (the owner chose this on 2026-12-03), which replaces the no-text rule of `adr-016`. The gate in `PLAN.md` is cleared for the schema changes and the design.

### FR-026 — Compare revisions in depth

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-006`
- **Statement**: WHEN the user compares two revisions, the system shall also show locally, for each changed section, the paragraphs added, removed and kept and the change in word count, and for each step the findings resolved, new and remaining, and shall refuse a comparison that cannot be made (the same revision twice, revisions of two projects, an unknown revision) instead of showing a wrong one.

### FR-027 — Report the changes of each section

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-006`
- **Statement**: WHEN the user confirms the estimated cost, the system shall write, for each changed section, a report of the changes and improvements between the two revisions using one LLM call per changed section, make no call for an unchanged section, keep the reports with the comparison, and keep the reports that succeeded when another section fails.

### FR-028 — Keep the text of a revision and index it in the background

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-007`
- **Statement**: WHEN a revision is saved, the system shall return the evaluation to the user first and then, in the background, split the document text into pieces, compute a vector for each piece with a model that runs on the computer, and store the pieces and vectors in SQLite with the revision, without blocking the interface and without an LLM call.

### FR-029 — Chat with a revision

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-007`
- **Statement**: WHEN the user asks a question in the Chat tab of a revision whose index is ready, the system shall retrieve the most relevant pieces of that revision only, send those pieces and the question to the LLM after the user has confirmed once, and show the answer with the sections it used; IF no piece is relevant, THEN the system shall say that the document does not answer it and make no LLM call.

### FR-030 — Keep the chat of each revision

- **Pattern**: Ubiquitous
- **Priority**: Could Have
- **Traceability**: `UC-007`
- **Statement**: The system shall keep the messages of each revision's chat with that revision, reload them when the revision is opened, let the user clear them after confirming, and delete them with the revision.

### FR-031 — Add the text to a revision saved before text was kept

- **Pattern**: Event-Driven
- **Priority**: Could Have
- **Traceability**: `UC-006`, `UC-007`
- **Statement**: WHEN the user chooses a file for a revision that has no stored text, the system shall accept it only if its content fingerprint equals the revision's, then keep and index its text; otherwise it shall refuse and say the file is not that revision.

> **Proposed and approved by gamug on 2026-12-04 (approval of `UC-008`, the design and the stage 1 plan; migration `008` is approved with them).** `FR-032` and `FR-033` replace the Home, Projects and Project pages with one workspace and let an evaluation exist without a project.

### FR-032 — Evaluate without a project and file it later

- **Pattern**: Event-Driven
- **Priority**: Must Have
- **Traceability**: `UC-008`
- **Statement**: WHEN the user evaluates a document without choosing a project, the system shall store the evaluation as a revision that belongs to no project (Unfiled), and shall let the user rename any revision and move it to an existing or new project or back to Unfiled; IF the target project already holds the same content, THEN the system shall refuse the move and change nothing.

### FR-033 — Work in one workspace

- **Pattern**: Ubiquitous
- **Priority**: Must Have
- **Traceability**: `UC-008`
- **Statement**: The system shall show one sidebar with a search box, the Unfiled revisions and the projects with their revisions, and one workspace beside it; project actions (rename, clone, delete) and revision actions (rename, move, delete, compare, chat) shall be offered where the item is shown; and WHEN an evaluation finishes, the system shall open the new revision in the workspace.

> **Proposed on 2026-12-04, from the chat part of the design the owner approved the same day (`docs/superpowers/specs/2026-12-04-project-workspace-redesign-design.md`); migration `009` is approved in that design.** `FR-034` and `FR-035` replace the single chat of a revision with a chat interface. They extend `FR-029` and `FR-030` and keep their rules: only the pieces of the revision and the question are sent, the user confirms once, and nothing is sent when no piece is relevant.

### FR-034 — Keep several chats per revision, with replies, regenerated answers and a summary

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-007`
- **Statement**: The system shall keep several named chats for each revision (the earlier messages of a revision become its first chat); WHEN the user asks a question, optionally replying to an earlier message of that chat, the system shall answer from the pieces of that revision only, treating the quoted message and the summary as context and not as evidence; WHEN the user asks to regenerate an answer, the system shall replace it with a new one; and WHEN the earlier messages of a chat no longer fit the context budget, the system shall summarise them and send the summary with the recent exchanges; the confirmation the user gave once for the session shall cover questions, regenerations and summaries, and cloning a project shall not copy chats.

### FR-035 — Read and use the answers in a chat interface

- **Pattern**: Event-Driven
- **Priority**: Should Have
- **Traceability**: `UC-007`
- **Statement**: WHEN the model writes an answer, the system shall show it as it arrives and let the user stop it; IF the answer fails midway, THEN the system shall keep what arrived, mark it incomplete and not store it as a finished answer; and the system shall let the user copy any answer, quote an earlier message in a new question, and show the chat either as a tab of the revision or docked beside its report.

> **Added on 2026-12-14.** The owner asked for an AI outline with manual review after the local heading rules (`WI-052`). Design: `docs/superpowers/specs/2026-12-14-ai-outline-design.md`; decision: `adr-022`.

### FR-036 — Propose the sections with the model and let the user correct them

- **Pattern**: Optional-Feature
- **Priority**: Should Have
- **Traceability**: `UC-002`
- **Statement**: WHERE the user asks for proposed sections, the system shall state what will be sent and its estimated cost, send only the opening of each line of the file after the user confirms, receive only line numbers and section kinds, show the proposed sections for the user to change or remove, and evaluate with the confirmed sections; the system shall not change the text of the document. IF no usable proposal is obtained (the provider fails, the answer is not valid twice or no heading is proposed), THEN the system shall say why, evaluate nothing and let the user evaluate without the option.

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

- **AC-FR004-02:**

  ```gherkin
  SCENARIO: Read a Word file that marks no heading
    GIVEN a DOCX file with no heading style and no outline level on any paragraph
    WHEN the user submits it
    THEN a paragraph that reads as a heading by the rules for a PDF opens a section
    AND a numbered line with no known name opens one only when the known headings are numbered
    AND a file with at least one marked heading is read by its marks only
  ```

- **AC-FR004-03:**

  ```gherkin
  SCENARIO: Explain a file with no recognised section
    GIVEN a file in which no section that is evaluated is recognised
    WHEN the evaluation ends
    THEN the screen says that no heading was recognised as an evaluated section
    AND it offers the AI outline, which sends nothing until the user confirms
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

- **AC-FR026-01:**

  ```gherkin
  SCENARIO: Compare two revisions in depth
    GIVEN two revisions of a project whose text was kept
    WHEN the user compares them
    THEN each changed section shows the paragraphs added, removed and kept and the word count change
    AND each step shows its findings as resolved, new or remaining
    AND comparing a revision with itself, or revisions of two projects, is refused with the reason
    AND a revision without text gives the hash-based comparison and says why
  ```

- **AC-FR027-01:**

  ```gherkin
  SCENARIO: Write the change report of each section
    GIVEN two revisions with three changed sections and two unchanged sections
    WHEN the user confirms the estimate
    THEN three LLM calls are made, one per changed section
    AND each changed section shows a report of its changes and improvements
    AND a failed section keeps the other reports and offers a retry
    AND reopening the comparison shows the reports with no new call
  ```

- **AC-FR028-01:**

  ```gherkin
  SCENARIO: Index a revision in the background
    GIVEN an evaluation finishes in a project
    WHEN the revision is saved
    THEN the evaluation is shown before indexing ends
    AND the text pieces and their vectors are stored with the revision
    AND no LLM call is made for indexing
    AND a failed indexing leaves the evaluation intact and can be retried
  ```

- **AC-FR029-01:**

  ```gherkin
  SCENARIO: Ask a question about a revision
    GIVEN a revision whose index is ready
    WHEN the user asks a question in its Chat tab and has confirmed once
    THEN only the most relevant pieces of that revision and the question are sent to the LLM
    AND the answer is shown with the sections it used
    AND a question with no relevant piece is answered locally as not found
  ```

- **AC-FR030-01:**

  ```gherkin
  SCENARIO: Keep the chat with the revision
    GIVEN a revision with a chat
    WHEN the user reopens the revision
    THEN the earlier messages are shown
    AND clearing the chat after confirmation removes them
    AND deleting the revision removes its chat
  ```

- **AC-FR031-01:**

  ```gherkin
  SCENARIO: Add text to an older revision
    GIVEN a revision with no stored text
    WHEN the user chooses the file it came from
    THEN its text is kept and indexed
    AND a different file is refused with a message
  ```

- **AC-FR032-01:**

  ```gherkin
  SCENARIO: Evaluate without a project and file it later
    GIVEN the user evaluates a document and chooses Unfiled
    WHEN the evaluation finishes
    THEN the revision is stored in Unfiled
    AND the user can rename it and move it to a project
    AND a move into a project that already holds the same content is refused and changes nothing
  ```

- **AC-FR033-01:**

  ```gherkin
  SCENARIO: Navigate and act from one workspace
    GIVEN a sidebar with Unfiled revisions and projects
    WHEN the user searches, opens a revision and uses its actions
    THEN the matching items are shown and the revision opens in the workspace
    AND rename, move, delete, compare and chat are available for it
    AND rename, clone and delete are available for each project
    AND a finished evaluation opens its new revision
  ```

- **AC-FR034-01:**

  ```gherkin
  SCENARIO: Keep several chats, replies, regenerated answers and a summary
    GIVEN a revision with an index that is ready and a chat confirmed once
    WHEN the user starts a second chat, asks a question that replies to an earlier message and regenerates an answer
    THEN each chat keeps its own messages, and a database made before migration 009 keeps its messages in one chat per revision
    AND the quoted message and the summary are sent as context while the answer still comes from the pieces of the revision
    AND the regenerated answer replaces the old one
    AND when the earlier messages exceed the budget a summary is made and used
    AND a question with no relevant piece makes no LLM call
    AND a cloned project has no chats
  ```

- **AC-FR035-01:**

  ```gherkin
  SCENARIO: Read and use the answers in the chat interface
    GIVEN a chat of a revision
    WHEN the model writes an answer
    THEN the answer appears as it arrives and can be stopped
    AND an answer that fails midway keeps what arrived, is marked incomplete and is not stored as finished
    AND any answer can be copied and any message can be quoted in a new question
    AND the chat can be a tab of the revision or docked beside its report
  ```

- **AC-FR036-01:**

  ```gherkin
  SCENARIO: Review the sections the model proposes
    GIVEN a file whose headings the local rules do not recognise
    WHEN the user asks for proposed sections and confirms what is sent
    THEN each proposed heading is shown with its section kind
    AND the user can change the kind or remove the heading
    AND the evaluation reads the sections the user confirmed, with the document's own text
    AND nothing is sent to the model when the user does not confirm
    AND when no usable proposal is obtained the reason is shown and nothing is evaluated
  ```

## Traceability

- FR-001 contains WI-001 through WI-006.
- WI-001 through WI-006 implement `AC-FR001-01` through `AC-FR001-06`, respectively.
- Each WI contains its own implementation tasks in [`TASKS.md`](./TASKS.md).
- Every task must identify exactly one parent WI.
- Every task must reference the acceptance-criteria ID it implements.
- No task may exist without a WI, and no WI may exist without FR-001.
- Each product requirement `FR-002` through `FR-036` has one acceptance criterion `AC-FRxxx-01` and traces to the use cases named in `docs/PRODUCT.md`.
- Work Items and tasks for the product requirements are added to `PLAN.md` and `TASKS.md` before implementation starts, each with one parent FR.
