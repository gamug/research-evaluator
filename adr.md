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
