# Architecture Decision Records (ADRs)

Live ADR log. Rules: the constitution's Architecture decisions section. Discovery snapshot: `docs/PRODUCT.md` § 5.

### `adr-001`: Use Tauri with a React/TypeScript frontend and Rust backend

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The PRD requires a lightweight Windows desktop app (installer under 20 MB, low memory, strong security model) for a single user.
- **Decision Drivers**: N/A
- **Considered Options**: N/A
- **Decision**: Build with Tauri 2, React, TypeScript, TailwindCSS, and shadcn/ui. The Rust side owns file access, parsing orchestration, AI calls, storage, and secrets.
- **Consequences (Positive)**: Small installer, low memory, narrow permission surface, native Windows packaging.
- **Consequences (Trade-offs)**: Smaller Rust library ecosystem for document parsing; mitigated by `adr-003`. Depends on the WebView2 runtime on Windows.
- **Mitigation**: N/A
- **Rejected Options**: N/A
- **Traceability**: `FR-004`, `FR-012`, `UC-002`
- **External Docs**: N/A

### `adr-002`: One evaluation skill with ordered steps, behind a provider interface

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The PRD defines a single orchestrator invoking seven skills. The user prefers one skill that carries all the steps, in the style of `sdd-init`, with scripts doing the mechanical work to limit token use. The PRD also lists future models (deepseek-reasoner, GPT-5, Claude, Gemini).
- **Decision Drivers**: N/A
- **Considered Options**: N/A
- **Decision**: Implement one evaluation skill whose steps (one per rubric dimension) each use a versioned prompt and a strict JSON output schema (score, justification, evidence, recommendations). Steps call the LLM through an `LlmProvider` interface with DeepSeek `deepseek-chat` as the only MVP implementation. Prompts live in `prompts/` and are recorded in `prompt_versions`.
- **Consequences (Positive)**: A single entry point; steps are testable alone; adding a provider or step does not change the flow; scores are reproducible per prompt version.
- **Consequences (Trade-offs)**: Requires schema validation and bounded retries for malformed model output; one call per step costs more than one monolithic prompt, bounded by section-scoped input and the cost cap (`FR-016`).
- **Mitigation**: N/A
- **Rejected Options**: N/A
- **Traceability**: `FR-007`, `FR-008`, `FR-010`, `FR-016`, `UC-002`
- **External Docs**: N/A

### `adr-003`: Extract structure and metrics with local scripts, not the LLM

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: Metrics, section detection, and every evaluation step depend on reliable PDF and DOCX parsing; PDFs have no semantic structure; sending whole documents to the LLM would exceed context limits and the cost target.
- **Decision Drivers**: N/A
- **Considered Options**: N/A
- **Decision**: Local extraction scripts parse the file into one normalized document model (sections, paragraphs, tables, figures, citations, references) and compute all metrics. Section detection uses heading heuristics; the LLM is not used for extraction. Each evaluation step receives only its section from this model.
- **Consequences (Positive)**: Low and predictable token use; one model for metrics and steps; works offline up to the AI call.
- **Consequences (Trade-offs)**: Metric accuracy for PDFs (figures, citations) is heuristic and must be labeled approximate; scanned PDFs are unsupported in the MVP (no OCR); the scripts are written in Rust inside the Tauri backend (see section 4), so parser library choice carries risk (`RSK-005`).
- **Mitigation**: N/A
- **Rejected Options**: N/A
- **Traceability**: `FR-004`, `FR-005`, `FR-006`, `FR-009`, `UC-002`
- **External Docs**: N/A

### `adr-004`: Store the API key in the OS credential store; other data in SQLite

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The PRD requires encrypted secrets storage and no document persistence unless enabled.
- **Decision Drivers**: N/A
- **Considered Options**: N/A
- **Decision**: Keep the API key in Windows Credential Manager through the Rust backend, never in SQLite or logs. SQLite holds settings, prompt versions, and (only when enabled) evaluations and reports.
- **Consequences (Positive)**: Key is protected by the OS account; the frontend never sees the stored key.
- **Consequences (Trade-offs)**: Tied to Windows credential APIs; a future macOS/Linux port needs a keyring abstraction.
- **Mitigation**: N/A
- **Rejected Options**: N/A
- **Traceability**: `FR-003`, `FR-015`, `UC-001`
- **External Docs**: N/A

### `adr-005`: Generate the PDF report from HTML printed by the webview

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The report design needs Inter/IBM Plex fonts, a radar chart, cards, and a color palette; Rust PDF libraries make this costly.
- **Decision Drivers**: N/A
- **Considered Options**: N/A
- **Decision**: Render the report as an HTML/CSS page (reusing the React chart components) and print it to PDF through the webview.
- **Consequences (Positive)**: The on-screen results and the report share one design; no Rust PDF library; fast iteration.
- **Consequences (Trade-offs)**: Pagination and print CSS need care; output quality depends on the WebView2 print engine.
- **Mitigation**: N/A
- **Rejected Options**: N/A
- **Traceability**: `FR-013`, `UC-003`
- **External Docs**: N/A

### `adr-006`: Detect section headings in English and Spanish

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: Section detection (`adr-003`) classifies headings by keyword, so the languages it knows decide which documents can be evaluated. The report language is configurable (`FR-014`) and the target users include thesis advisors and students who write in Spanish.
- **Decision Drivers**: Cover the likely document languages; keep detection local and deterministic.
- **Considered Options**: English only; English and Spanish.
- **Decision**: Recognize English and Spanish heading keywords for the seven section kinds. Other languages yield no detected sections and are reported as Not found.
- **Consequences (Positive)**: Spanish theses can be evaluated without sending the whole document to the LLM for structure.
- **Consequences (Trade-offs)**: Two keyword lists to maintain and test; other languages are unsupported in the MVP.
- **Mitigation**: N/A
- **Rejected Options**: English only: smaller, but non-English documents would get no sections.
- **Traceability**: `FR-004`, `FR-009`, `UC-002`
- **External Docs**: N/A

### `adr-007`: Exclude Not found sections from the overall score and renormalize the weights

- **Status**: Accepted
- **Proposed on**: 2026-12-02
- **Approved by**: gamug
- **Approved on**: 2026-12-02
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-009` marks an undetected section Not found and `FR-008` computes a weighted overall score, so a rule is needed for the missing weight.
- **Decision Drivers**: Do not penalize a section the document may not contain; keep the score explainable.
- **Considered Options**: Exclude and renormalize the remaining weights; score the section 0.
- **Decision**: A Not found section is excluded from the overall score and the remaining rubric weights are renormalized to sum to 1. The Results screen and the report list the excluded sections.
- **Consequences (Positive)**: A partial document is scored fairly on what it contains and the exclusion is visible.
- **Consequences (Trade-offs)**: Scores of documents with different sections are not directly comparable; mitigated by listing the excluded sections.
- **Mitigation**: N/A
- **Rejected Options**: Score 0: pushes users to complete the document, but rates a partial document badly.
- **Traceability**: `FR-008`, `FR-009`, `UC-002`
- **External Docs**: N/A

### `adr-008`: Use reqwest with the native TLS stack for provider calls, and wiremock and tokio for tests

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-002` validates the DeepSeek key over HTTPS from the Rust backend, and the evaluation skill calls the same provider. CLAUDE.md requires approval before adding a heavy dependency.
- **Decision Drivers**: One maintained HTTP client; no extra C toolchain on the Windows build; tests must run without the network or a real key.
- **Considered Options**: `reqwest` with its default TLS; `reqwest` with a different TLS backend that needs a C toolchain; `ureq` (blocking); hand-rolled HTTP.
- **Decision**: Use `reqwest` with its default features for the `LlmProvider` implementations. Use `wiremock` and `tokio` (macros, rt) as dev-dependencies only, so the provider tests run against a local mock server. The provider sends the key only over HTTPS; plain HTTP is allowed for loopback hosts so tests can use the mock server.
- **Consequences (Positive)**: Async calls with timeouts, one client for all providers, deterministic tests, no key in test traffic.
- **Consequences (Trade-offs)**: A larger dependency tree and longer cold builds; mitigated by the CI Rust cache.
- **Mitigation**: The CI `quality` job caches the Rust build.
- **Rejected Options**: `ureq`: blocking calls would need a thread per request. Hand-rolled HTTP: more code and more security risk than the dependency.
- **Traceability**: `FR-002`, `FR-010`
- **External Docs**: N/A

### `adr-009`: Store the API key with keyring (v1 mode, Windows store only)

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-003` requires the API key to live only in encrypted local storage, and CLAUDE.md forbids changing secret storage or adding heavy dependencies without approval.
- **Decision Drivers**: Use the Windows Credential Manager, keep the key out of SQLite and logs, keep tests free of the OS store, and avoid pulling Linux and macOS stores into a Windows-only app.
- **Considered Options**: `keyring` with the `v1` feature and only `windows-native-keyring-store`; `keyring-core` plus the Windows store directly; an encrypted file with a derived key.
- **Decision**: Use `keyring` 4 with `default-features = false` and the features `v1` and `windows-native-keyring-store`, behind a `SecretBackend` trait. Tests use an in-memory backend, and one ignored test exercises the real Credential Manager.
- **Consequences (Positive)**: The OS protects the key per user; the application holds no encryption key; tests are deterministic.
- **Consequences (Trade-offs)**: The `keyring` crate recommends `keyring-core` for applications; the `v1` mode is simpler and enough for one secret, and the trait lets us switch later without touching callers.
- **Mitigation**: The `SecretBackend` trait isolates the crate.
- **Rejected Options**: Encrypted file: the application would have to protect the encryption key itself.
- **Traceability**: `FR-003`, `UC-001`
- **External Docs**: N/A

### `adr-010`: Store non-secret settings in SQLite with rusqlite (bundled)

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-017` needs persisted settings, starting with the consent flag, and the plan names SQLite. CLAUDE.md requires approval for a new dependency and for SQLite schema changes.
- **Decision Drivers**: Settings must survive a restart; no external database service; no SQLite installation required on the user's machine; the API key must never be in the database.
- **Considered Options**: `rusqlite` with the bundled SQLite; `rusqlite` against a system SQLite; a JSON settings file.
- **Decision**: Use `rusqlite` with the `bundled` feature and one migration, `migrations/001_settings.sql`, that creates the single table `settings(key TEXT PRIMARY KEY, value TEXT)`. Any further table or column needs a new approval and a new migration. `tempfile` is added as a dev-dependency for tests.
- **Consequences (Positive)**: One self-contained binary, a tested persistence layer, and a test that proves no secret is in the file.
- **Consequences (Trade-offs)**: A longer cold build because SQLite is compiled from C; mitigated by the CI Rust cache.
- **Mitigation**: The CI `quality` job caches the Rust build.
- **Rejected Options**: JSON file: no atomic updates and no path to the later history feature. System SQLite: not present on Windows by default.
- **Traceability**: `FR-017`, `UC-001`
- **External Docs**: N/A

### `adr-011`: Read DOCX files with zip and quick-xml

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-004` requires local parsing of DOCX files into sections without any model call (adr-003). A DOCX is a zip of XML parts, and the section structure lives in the heading styles.
- **Decision Drivers**: Read heading styles reliably, keep parsing local, keep the dependency set small and maintained, and bound memory use on untrusted files.
- **Considered Options**: `zip` with `quick-xml`; a DOCX-specific crate that exposes a high-level document tree; converting DOCX to text with an external tool.
- **Decision**: Use `zip` (default features off, only the pure-Rust `deflate-flate2-zlib-rs` backend) and `quick-xml`. The parser reads `word/document.xml`, `word/styles.xml` and `docProps/app.xml`, caps each part at 64 MiB, and never executes or renders content.
- **Consequences (Positive)**: Full control over heading detection (style names, outline levels, localized style ids), no external process, small attack surface.
- **Consequences (Trade-offs)**: We maintain a small amount of OOXML-reading code; documents that mark headings only by visual formatting (bold, size) have no detectable sections.
- **Mitigation**: Such documents are reported with no sections, and the user sees every step as Not found rather than a wrong match (adr-007).
- **Rejected Options**: High-level DOCX crate: hides the style information we need. External converter: needs an installed tool.
- **Traceability**: `FR-004`, `UC-001`
- **External Docs**: N/A

### `adr-012`: Read PDF text with pdf-extract

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-004` requires local parsing of PDF files into sections without any model call (adr-003). A PDF has no heading styles, so sections must be found from the extracted text. The crate choice (`pdf-extract` or `lopdf`) was approved on condition that a spike on the fixtures picked one.
- **Decision Drivers**: Keep line breaks so headings can be told from body text, survive damaged files, keep the dependency set small, and stay local.
- **Considered Options**: `pdf-extract`; `lopdf` alone (its `extract_text`); an external converter such as `pdftotext`.
- **Decision**: Use `pdf-extract` 0.12 (MIT; it builds on `lopdf`). Spike result on the three fixtures: `pdf-extract` returned every line separately and per page; `lopdf::Document::extract_text` returned each page as one run of text with no separator between lines, so `Abstract`, a heading and the next sentence were glued together and headings could not be found without writing our own layout code. Both reject a non-PDF; on a file cut short `pdf-extract` returned an error and `lopdf` returned an empty page. Headings are then detected from the text: a short line that does not end like a sentence and either names a known section (adr-006) or starts with a section number (`1.`, `2.1`; a bare `3 Related Work` only when it names a known section). Captions (`Table 1:`, `Figura 2.`) give the table and figure counts, and the page count is the number of pages extracted.
- **Consequences (Positive)**: Line structure for free, bilingual accents extracted correctly, no external process, the file is read from memory and never executed.
- **Consequences (Trade-offs)**: About 70 extra crates in the tree (`lopdf`, font and encoding parsers). The library can panic on hostile input, so the call runs inside `catch_unwind`. Scanned PDFs (images of text) yield no text and therefore no sections; two-column layouts can interleave lines; tables and figures without a caption are not counted. Repeated page headers and footers stay in the text, and words hyphenated at a line end are not rejoined.
- **Mitigation**: A PDF with no detectable sections is reported as such and every step shows Not found rather than a wrong match (adr-007). The fixtures are hand-built; real papers must be tried by the owner before release.
- **Rejected Options**: `lopdf` alone: no line structure. External converter: needs an installed tool.
- **Traceability**: `FR-004`, `UC-001`
- **External Docs**: N/A

### `adr-013`: The Academic Consistency step reads the other steps' justifications, not the document

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-007` has six steps that each read one section and a seventh, Academic Consistency, that must judge whether the parts agree. `TASK-034` required a decision on what the seventh step receives before it is built. The approval is taken from the skill package the owner supplied, `skills/research-evaluator/` (`prompts/consistency.md`, `references/step-contract.json`), which defines exactly this input; the owner should correct this entry if that reading is wrong.
- **Decision Drivers**: Keep the rule that only one section leaves the machine per call (`adr-003`, `RSK-003`), keep the cost of the seventh call small, and give it enough to judge alignment.
- **Considered Options**: Justifications and scores of the steps that succeeded, plus the local metrics; the full text of every section; short excerpts of each section.
- **Decision**: The Consistency step receives `previous_steps` (`step`, `score`, `justification` of each step that succeeded) and the local metrics, and never any section text. It is skipped when no other step succeeded. Its evidence quotes are copied from those justifications.
- **Consequences (Positive)**: Nothing new from the document leaves the machine in the last call, the call is cheap, and the input is already validated text.
- **Consequences (Trade-offs)**: It cannot catch an inconsistency that no earlier justification mentions, and a weak earlier justification weakens it. Its weight is only 0.05, which bounds the effect.
- **Mitigation**: The prompt tells the model to note missing steps and approximate metrics; revisit with short excerpts if golden documents show it misses real inconsistencies.
- **Rejected Options**: Full text: breaks the section-only rule and costs the most. Excerpts: more tokens and a way to choose them that is not yet designed.
- **Traceability**: `FR-007`, `FR-009`, `RSK-003`, `TASK-034`
- **External Docs**: N/A

### `adr-014`: Save evaluations in an `evaluations` table when persistence is on

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: `FR-015` stores evaluations locally where persistence is enabled. `adr-010` allows a table or column beyond `settings` only with a new approval and a new migration. The owner approved this schema when `TASK-046` asked.
- **Decision Drivers**: Persistence is off by default; no document text may be written to the database (`docs/PRODUCT.md`, security rules); the history screen is Phase 2, so only what a later screen needs is stored.
- **Considered Options**: Store the evidence quotes with the evaluation; store everything except the quotes.
- **Decision**: Migration `002_evaluations.sql` adds one table, `evaluations(id, created_at, file_name, language, overall, payload)`. `payload` is the JSON of the report (scores, justifications, recommendations, metrics) with the verbatim `evidence` quotes removed. The file name is stored without its folder. Rows are written only when the setting `persist_evaluations` is exactly `true` (default `false`) and the evaluation is complete.
- **Consequences (Positive)**: No document text reaches the database, a test proves it, and the history screen can be built later without another migration for the basics.
- **Consequences (Trade-offs)**: A saved evaluation cannot rebuild the report's evidence section. Retrying a step of a complete evaluation saves it again as a new row.
- **Mitigation**: If the owner later wants the quotes, that is a new decision, since it puts document text in the database.
- **Rejected Options**: Storing the quotes: puts document text in the database.
- **Traceability**: `FR-015`, `UC-002`, `TASK-046`
- **External Docs**: N/A


### `adr-015`: Use the Tauri dialog plugin for the file and folder pickers

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The owner found that a file can only be chosen by dragging it or typing its path, and that the export destination is a typed path. `FR-004` and `FR-013` need the native Windows open and folder dialogs.
- **Decision Drivers**: Maintained by the Tauri project; uses the Windows common dialogs; small; permissions can be limited to the main window.
- **Considered Options**: `tauri-plugin-dialog` with `@tauri-apps/plugin-dialog`; the `rfd` crate behind our own command; the Windows file dialog through the `windows` crate that is already a dependency.
- **Decision**: Add `tauri-plugin-dialog` (Rust) and `@tauri-apps/plugin-dialog` (npm). A separate capability grants only `dialog:allow-open` to the `main` window; the hidden `report` window gets no dialog permission. The picked path goes through the same `inspect_file` check as a dropped file, so the plugin adds no new trust.
- **Consequences (Positive)**: Native pickers with little code and no `unsafe` of our own.
- **Consequences (Trade-offs)**: One more Rust crate tree and one npm package; the plugin's `fs` scope is not enabled, so it only returns paths.
- **Mitigation**: The permission list is minimal and tested by reading the capability file.
- **Rejected Options**: `rfd` behind our own command: the same dialogs with more code to own. Raw `windows` dialog: most code and most `unsafe`.
- **Traceability**: `FR-004`, `FR-013`, `WI-025`, `TASK-051`
- **External Docs**: https://v2.tauri.app/plugin/dialog/


### `adr-016`: Store projects and revisions in SQLite, with local content fingerprints

- **Status**: Accepted
- **Proposed on**: 2026-12-03
- **Approved by**: gamug
- **Approved on**: 2026-12-03
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: N/A
- **Superseded By**: N/A
- **Context**: The product owner wants projects that hold several revisions of a file, a dated history, comparison of two revisions, deletion of a revision, refusal of repeated content, and cloning. `adr-010` and `adr-014` already keep data in SQLite; `PRODUCT.md` lists the history screen as Phase 2.
- **Decision Drivers**: Single-file installer and single user; LLM only for semantic steps; no document text in the database (`adr-014`); comparison must work without the LLM.
- **Considered Options**: MySQL server (rejected); SQLite with `projects` and `revisions` tables; SQLite plus a copy of each file on disk.
- **Decision**: Migration `003_projects.sql` adds `projects` and `revisions`. Each revision stores the report payload without evidence quotes, a SHA-256 of the normalized extracted text, and one SHA-256 per section. Projects always save, independent of `persist_evaluations`. Adds the `sha2` crate. Duplicates are detected within one project by the whole-text hash; a clone copies the hashes.
- **Consequences (Positive)**: No server, works offline, the duplicate check and the comparison are local and free, section hashes show which sections changed without storing any text.
- **Consequences (Trade-offs)**: No text-level diff, because the text is not stored. A revision can no longer be re-read from its file unless the user keeps the file. A one-character change is a new revision.
- **Mitigation**: If a text diff is wanted later, store the files in a project folder under a new ADR.
- **Rejected Options**: MySQL: needs a server and breaks the installer. Copying files: puts document text on disk without a consent decision.
- **Traceability**: `FR-019` to `FR-025`, `UC-005`
- **External Docs**: N/A
