# AI outline with manual review: implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans. One task, one pull request, two review rounds.

**Goal:** Let the model propose the section headings of a file and the user correct them before the evaluation.

**Architecture:** The parser exposes the lines of a file and rebuilds its sections from chosen heading lines. A command sends line openings to the provider and validates the answer. The review screen passes the confirmed outline back to the existing estimate and start commands.

**Spec:** `docs/superpowers/specs/2026-12-14-ai-outline-design.md`

## Global constraints

- Tests use the mock provider; the key never enters a prompt; no schema change; no new dependency.
- Every call to the model needs consent and a confirmed estimate.

## Review focus

- The file changes between the proposal and the evaluation: refused with a message, not silently misread.
- An answer with duplicate, unsorted, blank or out-of-range line numbers.
- A heading that is the last line, or two headings in a row: an empty section, not a crash.
- An outline with no heading: refused before the evaluation.
- A document whose openings do not fit the context window: refused, never cut down.

## TASK-126: the parser

Create `src-tauri/src/parser/outline.rs`; modify `parser/mod.rs`, `parser/pdf.rs`, `parser/docx.rs`. Test `src-tauri/tests/document_outline.rs`.

Produces:

- `parse_for_outline(path: &Path) -> Result<OutlineSource, ParseError>`, with `OutlineSource { document: Document, lines: Vec<String> }`; `""` separates paragraphs.
- `OutlineEntry { line: usize, kind: SectionKind, title: String }`.
- `apply_outline(source: OutlineSource, entries: &[OutlineEntry]) -> Result<Document, OutlineError>`; `OutlineError::{Empty, Stale}`.

## TASK-127: the call and the commands

Create `src-tauri/src/skill/outline.rs` and its prompt file; modify `commands/evaluation.rs`, `lib.rs`. Test `src-tauri/tests/outline_command.rs`.

Consumes TASK-126. Produces:

- Command `estimate_outline(path) -> { usd, input_tokens }`.
- Command `propose_outline(path) -> { entries: [{ line, kind, title, chars }] }`.
- Commands `estimate_evaluation` and `start_evaluation` take an optional `outline: [{ line, kind, title }]`.

## TASK-128: the review screen

Create `src/components/OutlineReview.tsx` and `src/components/OutlineConfirmDialog.tsx`; modify `src/pages/NewEvaluation.tsx`, `src/services/evaluation.ts`. Tests under `tests/app/`.

Consumes TASK-127's command names and shapes.
