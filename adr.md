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
- **Note (2026-12-04, `WI-048`)**: A real Spanish thesis lost its Literature Review because its two sections ("Marco conceptual" and "Estado del arte") sat one level below an unknown chapter heading ("Marco referencial"), and the problem was stated in two sections. Two rules refine this decision without changing the vocabulary. (1) A heading of a known kind starts a section at any level when the section above it, at a shallower level, is not a known kind; below a known section a deeper heading stays inside it, and once the reference list has begun no section is started this way, so a "Metodología" in the annexes stays annex text. The unknown chapter keeps only the text before its first known subsection. (2) The section of a kind is every section of that kind joined in document order with a blank line, with the title of the first; `Other` is never found. Trade-off: the rule is keyed on the heading name, so an unknown chapter such as "Case study" with its own "Results" subheading adds a Results part that the step reads together with the real one. Precision over recall still holds after the references. Checked on the product owner's thesis: all six evaluated kinds are found, none is reported Not found.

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


### `adr-017`: Keep the text of each revision as chunks in SQLite, indexed in the background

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
- **Supersedes**: `adr-016` (in part: the no-text rule for revisions)
- **Superseded By**: N/A
- **Context**: The owner wants a chat with each revision and per-section change reports. Both need the document text, which `adr-016` chose not to store. The owner decided on 2026-12-03 to store chunks per revision, written at the very end of the revision process in the background so the user's experience is not affected.
- **Decision Drivers**: Chat and text comparison need text; single-file installer; one SQLite file for backup and clone; the evaluation must not wait for indexing; the user must keep control of what leaves the computer.
- **Considered Options**: Do not store text (current `adr-016`); store chunks for every revision; store only where the user opts in per project; re-read the file on demand.
- **Decision**: Migration `004_revision_text.sql` adds `revision_chunks` (paragraph-aligned, non-overlapping chunks that never cross a section, so a section's text is its chunks joined) and `revision_index` (state `none`, `pending`, `indexing`, `ready`, `failed`). After a revision is saved and its evaluation returned, one background worker chunks, embeds and stores in one transaction; a failure writes nothing and marks `failed`. Chunks are deleted with the revision and copied by a clone. Evidence quotes in the stored evaluation stay removed (`adr-014`). `adr-016`'s rule "no document text in the database" no longer holds for revisions; the persistence toggle of `FR-015` is unchanged.
- **Consequences (Positive)**: Chat and a real text diff become possible; one file holds everything; deleting a revision removes its text.
- **Consequences (Trade-offs)**: The database now contains document text, so a copy of the file exposes the document; older revisions have no text until the user adds it; storage grows by about the size of the text plus the vectors.
- **Mitigation**: The text stays on the computer and is sent to the LLM only after confirmation (`adr-020`); `WI-038` adds text to older revisions by matching the fingerprint; the Settings screen should say that revision text is stored (checked in `TASK-070`'s review).
- **Rejected Options**: Opt-in per project: two code paths and a surprise when chat is off. Re-reading the file: breaks when the file moves and cannot diff what changed.
- **Traceability**: `FR-026` to `FR-031`, `UC-006`, `UC-007`, `WI-034`, `WI-037`
- **External Docs**: N/A


### `adr-018`: Store vectors with sqlite-vec in the same SQLite file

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
- **Context**: Chat needs nearest-neighbour search over chunk vectors. `adr-017` keeps chunks in SQLite.
- **Decision Drivers**: Small; same file and same cascade and clone rules; Windows build; one document per revision means hundreds of chunks, not millions.
- **Considered Options**: `sqlite-vec` extension; plain BLOB vectors with cosine in Rust; a separate embedded store such as LanceDB.
- **Decision**: Add the `sqlite-vec` crate, register it for every connection when the store opens, and create a `vec0` table `chunk_vectors` with `revision_id` as the partition key so a search covers one revision only. Virtual tables do not cascade, so deleting a revision, a project and cloning delete or copy vectors explicitly in the same transaction (`TASK-076`). The vector size comes from the embedding model (`adr-019`) and is stored in `revision_index`, so a different model means a re-index. `TASK-075` pinned `sqlite-vec` to `=0.1.9`, the latest stable release, and sized the table at 384 numbers with cosine distance.
- **Consequences (Positive)**: One file, one backup, no second service; fast enough with room to grow.
- **Consequences (Trade-offs)**: A C extension compiled at build time, and a virtual table that needs explicit cleanup; the vector size is fixed per model. A SQLite tool without the extension cannot read `chunk_vectors`: measured with Python `sqlite3` on 2026-12-03, every ordinary table reads and `PRAGMA integrity_check` returns `ok`, and only a query on `chunk_vectors` fails with `no such module: vec0`.
- **Mitigation**: The Windows CI build proves the C compile; tests assert that deletes and clones leave no orphan vectors.
- **Rejected Options**: Plain BLOBs: no new dependency and enough speed today, but we would own the search code; revisit if the extension fails to build. LanceDB: a second data folder and a heavier crate tree.
- **Traceability**: `FR-028`, `WI-036`
- **External Docs**: https://github.com/asg017/sqlite-vec


### `adr-019`: Embed text with a local ONNX model shipped in the installer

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
- **Context**: Retrieval needs a vector for each chunk and each question. DeepSeek offers no embeddings endpoint that we use, and sending the whole document to a second provider would widen the privacy boundary.
- **Decision Drivers**: Indexing must not send the document anywhere; no second API key; works offline; must not freeze the interface; documents may be in more than one language.
- **Considered Options**: A local ONNX sentence model run in Rust; a hosted embeddings API; keyword search only (FTS5).
- **Decision**: Run a small multilingual sentence-embedding model (a 384-dimension e5 or MiniLM class model, chosen in the spike `TASK-073`) through the `ort` crate with `tokenizers`, on the CPU with two threads, behind an `Embedder` trait. The model file is fetched once at build time by `scripts/fetch-model.mjs`, verified by SHA-256 and shipped as an installer resource; the program never downloads it. Tests use a deterministic fake.

  **Spike result and owner confirmation (2026-12-03, `TASK-073`):** gamug confirmed `multilingual-e5-small` int8 (`Xenova/multilingual-e5-small`, `onnx/model_quantized.onnx`, 118,308,185 bytes, 384 dimensions, SHA-256 `f80102d3...c193`) with `ort` pinned to `=2.0.0-rc.15` and `tokenizers` pinned to `=0.22.2` (the stable line, with only the `fancy-regex` feature: no C regex library, no HTTP, no progress bar; the 1.0 release candidate has a different, read-only API). Measured in a release build on the development laptop: loading with both SHA-256 checks 2.0 s; 100 chunks of about 920 characters (about 30 pages) in 3.7 s with two threads. A Spanish sentence and its English translation were closer than an unrelated sentence, and a question in either language found its passage. The e5 models need `query: ` and `passage: ` markers, which `embed` and `embed_query` add. `ort` downloads its prebuilt ONNX Runtime at build time and links it statically; the installer built in `TASK-074` is 86.9 MiB (91,160,884 bytes) with the model, which NSIS compresses from 118 MB, and the runtime linked in. The model is staged next to the program as `models/multilingual-e5-small/`.
- **Consequences (Positive)**: The document text never leaves the computer for indexing; works offline; no extra key.
- **Consequences (Trade-offs)**: The installer grows by the model size (about 100 MB or more) and by the ONNX runtime; the build needs one network download; indexing a long document takes seconds to minutes of CPU in the background.
- **Mitigation**: Two-thread limit and the background worker keep the interface responsive; the checksum protects the supply chain; the fake embedder keeps CI fast and offline.
- **Rejected Options**: Hosted embeddings: a second third party sees the text and a second key must be stored. Keyword search only: not the vector retrieval the owner asked for.
- **Traceability**: `FR-028`, `WI-035`
- **External Docs**: https://onnxruntime.ai/


### `adr-020`: Send changed sections and retrieved excerpts to DeepSeek, only after confirmation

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
- **Supersedes**: `adr-003` (in part: what may be sent)
- **Superseded By**: N/A
- **Context**: Until now the LLM received each section for one evaluation step (`adr-003`). Change reports send two versions of a changed section; the chat sends retrieved excerpts and recent turns.
- **Decision Drivers**: The user must know and approve what leaves the computer; cost must stay visible; the LLM must not be used where local code is enough.
- **Considered Options**: Send nothing new (local rules only); send only on confirmation with an estimate; send always.
- **Decision**: Change reports show a call count and an estimated cost and need a confirmation (`FR-027`); one call per changed section, none for an unchanged one; reports are stored so reopening is free. The chat asks once per session, names what is sent (the question, at most a few excerpts of that revision and the last three exchanges, never the whole file), and answers locally with no call when nothing relevant is found (`FR-029`). Retrieval, embedding, diffing and finding matching are local. Prompts are versioned files; the key never enters a prompt; tests use the mock provider.
- **Consequences (Positive)**: The user sees and approves every new kind of transmission; cost stays predictable.
- **Consequences (Trade-offs)**: The LLM now sees text of two document versions and excerpts, which is more than one section at a time; a mistaken answer is possible when retrieval misses the right chunk.
- **Mitigation**: The answer names its sections so the user can check it; the prompt says to answer only from the excerpts and to admit when they do not answer.
- **Rejected Options**: No confirmation: hides cost and transmission. Local rules only for the reports: cheap but not the readable summaries the owner asked for.
- **Traceability**: `FR-027`, `FR-029`, `WI-040`, `WI-042`
- **External Docs**: N/A

### `adr-021`: Store every evaluation as a revision and remove the persistence setting

- **Status**: Accepted
- **Proposed on**: 2026-12-04
- **Approved by**: gamug
- **Approved on**: 2026-12-04
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: `adr-014` (the `persist_evaluations` setting; the table stays)
- **Superseded By**: N/A
- **Context**: Until now an evaluation outside a project was stored only when `persist_evaluations` was on, in the `evaluations` table, while a project always stored its revisions. The owner wants to evaluate without a project and file the result later, rename it, chat with it and compare it once filed; all of that needs a stored revision.
- **Decision Drivers**: One way to keep an evaluation; no feature that works only for stored revisions but is offered for one-off ones; the owner is the only user and is the one who chose this.
- **Considered Options**: Always store and remove the setting; add a "Don't save" choice and keep one-off runs; keep the setting as it was.
- **Decision**: Migration `008_revisions_without_project.sql` makes `revisions.project_id` nullable. An evaluation with no project is stored as a revision that belongs to no project ("Unfiled"). The setting `persist_evaluations`, its commands and its switch are removed. The `evaluations` table and its rows stay in the database, untouched and no longer written.
- **Consequences (Positive)**: Every evaluation can be renamed, filed, chatted with and compared; one storage path.
- **Consequences (Trade-offs)**: The application now keeps the scores and the text of every document the user evaluates until the user deletes the revision; there is no one-off mode. This reverses the "no persistence by default" stance of `FR-015`, `RSK-004` and the security rule in `config.yaml`.
- **Mitigation**: A revision can be deleted at any time from the sidebar, with its chunks, vectors, reports and chat; the data stays in the local SQLite file and never leaves the computer except as described in `adr-020`. The `config.yaml` rule that names `FR-015` is rendered into the constitution and is not edited here: it is left for the owner to change.
- **Rejected Options**: A "Don't save" choice: more states to explain and no chat for those runs. Keeping the setting: Unfiled would exist only when it is on.
- **Traceability**: `FR-032`, `FR-015`, `WI-045`, `TASK-100`
- **External Docs**: N/A


### `adr-022`: Send line openings to DeepSeek to propose sections, only on request

- **Status**: Accepted
- **Proposed on**: 2026-12-14
- **Approved by**: gamug
- **Approved on**: 2026-12-14
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: `adr-003` (in part: what may be sent, and that only local code finds sections)
- **Superseded By**: N/A
- **Context**: Local rules miss headings they do not know (`adr-012`). The owner asked for an AI outline with manual review on 2026-12-14. The limits below were stated to the owner the same day and can be corrected.
- **Decision Drivers**: The user must know what leaves the computer; the evaluated text must stay the author's; cost must stay visible.
- **Considered Options**: Local rules only; the model marks heading lines; the model rewrites the document with sections.
- **Decision**: Only when the user turns the option on and confirms an estimate, send the numbered lines of the file, each cut to 60 characters, up to the reference list. The answer holds line numbers and section kinds only. The user reviews them before the evaluation. The outline is used for that run and not stored.
- **Consequences (Positive)**: Sections of unusual documents can be found and corrected; no schema change.
- **Consequences (Trade-offs)**: Most lines are shorter than the limit, so nearly the whole text is sent in one call, which is more than one section at a time; one more call to pay for.
- **Mitigation**: The confirmation says that nearly the whole text is sent; the option is off by default. The `config.yaml` rules that say section detection never calls the LLM and that each step sends only its section are rendered into the constitution and are not edited here: they are left for the owner to change.
- **Rejected Options**: Local rules only: already done and not enough. Rewriting: changes the text being scored and sends more.
- **Traceability**: `FR-036`, `WI-054`, `TASK-126`
- **External Docs**: N/A

### `adr-023`: Read a Word file that marks no heading by its heading names

- **Status**: Accepted
- **Proposed on**: 2026-12-14
- **Approved by**: gamug
- **Approved on**: 2026-12-14
- **Rejected by**: N/A
- **Rejected on**: N/A
- **Rejection reason**: N/A
- **Deprecated by**: N/A
- **Deprecated on**: N/A
- **Deprecation reason**: N/A
- **Supersedes**: `adr-011` (in part: that the section structure of a Word file comes only from its styles)
- **Superseded By**: N/A
- **Context**: A Word document typed with no heading styles had no sections, although its PDF export had them.
- **Decision Drivers**: The user should not have to restyle a document; detection stays local; styled documents must not change.
- **Considered Options**: Ask the user to add styles; apply the PDF heading rule when nothing is marked; apply it to every Word file.
- **Decision**: When no paragraph has a heading style or outline level, judge each paragraph by the PDF heading rule, except that a numbered line with no known name counts only when the known headings are numbered too.
- **Consequences (Positive)**: Typed documents are read without changes to them.
- **Consequences (Trade-offs)**: A short line that names a section can be taken as a heading, as in a PDF; where headings are numbered, so can an item of a typed list. One marked heading switches the rule off, so a partly styled file is read by its marks only.
- **Mitigation**: The AI outline with review (`adr-022`) stays available.
- **Rejected Options**: Asking the user to restyle: work the app can do. Applying to every file: would override what authors marked.
- **Traceability**: `FR-004`, `WI-055`, `TASK-129`

