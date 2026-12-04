# Project workspace and chat redesign: design

Status: draft for approval, 2026-12-04. Not yet committed (master takes no direct commits; it goes in with the first stage's branch).

## Intent and why

The app began as "evaluate one document". Projects, revisions, comparison and chat were added later, and the frontend still reflects the first shape: adding a revision drops you on the home page, there is no way to evaluate without a project, actions are scattered, and the chat is a small panel inside a tab. The owner (single user, maximized window, dozens of revisions) wants an app that is easy to navigate, where actions are grouped by what they act on, and where the chat is a proper conversation interface.

## Goals

1. A revision can exist with no project ("Unfiled") and be moved into any existing or new project later.
2. One navigation model, always visible, that scales to dozens of revisions.
3. Actions grouped by object: project actions (rename, clone, delete) and revision actions (rename, move, compare, delete, chat).
4. After an evaluation finishes, the user lands on the new revision, selected in the navigation.
5. A chat interface with: several named chats per revision, reply to a message, copy an answer, regenerate an answer, answers shown as they are written, and a summary of old messages so the model keeps the whole conversation.

## Non-goals

- Changing how evaluations, scoring, comparison or change reports work.
- Changing what is sent to DeepSeek (ADR 020) or where the key lives.
- Multi-user, sync, or export of chats.
- Selecting which messages the model remembers by hand (the user chose summarising instead).

## Anti-goals

- Revisions that get lost: an unfiled revision must always be visible and reachable.
- Paid calls the user did not confirm. Streaming, regeneration and summarising must not weaken the confirmation rule.
- A half-working app between stages: each stage ships something usable.

## Decisions made with the owner

**Layout (sidebar tree).** A permanent left sidebar and one workspace on the right.
- Sidebar, top to bottom: search box; "New evaluation" button; an "Unfiled" group (fixed, with a count); the projects, collapsed except the open one, each with its revision count.
- Search filters projects and revisions by name or label.
- Workspace: for the selected revision, a header with its name and the actions Rename, Move to project, Delete; tabs Report | Compare | Chat.
- Each revision row in the tree has a "..." menu: Rename, Move to project, Compare with..., Delete.
- Each project row has a menu: Rename, Clone, Delete.
- Clone copies revisions, reports and text, but not chats.

**New evaluation.** A screen with the file, a "Save to" selector (the open project by default, otherwise Unfiled; also "+ New project..."), and an optional label. Cost estimate and confirmation work as today. When the run finishes the user lands on the new revision's Report, selected in the tree.

**Unfiled.** A visible fixed group in the sidebar. Its revisions can be opened, compared (see below), chatted with, renamed, moved and deleted like any other.

**Compare.** From a revision, a "Compare with..." picker lists the other revisions of the same project; the Compare tab then shows the pair, older first (as today). A revision with no project has nothing to compare with until it is moved.

**Chat.**
- Several chats per revision, named from the first question and renamable.
- Reply to a message: the user quotes an earlier question or answer and asks about it.
- Copy on every answer; regenerate replaces the answer (one more paid call).
- Answers stream in as they are written.
- Old messages are summarised so the model keeps the whole conversation; the summary is an extra paid call now and then.
- The chat can be a full tab of the revision or docked beside the report, switchable.
- Cost confirmation stays once per session and covers questions, regenerations and summaries.

## Approaches considered

1. **Three stages, each usable (chosen).** Stage 1 shell, Unfiled, move and rename (migration 008). Stage 2 chat backend: chats, reply, regenerate, summary (migration 009). Stage 3 chat interface, streaming, dock. Trade-off: the chat stays as it is until stage 3.
2. **Chat first, shell second.** Fixes the chat sooner but builds it inside a layout about to be replaced.
3. **One big rewrite.** Everything lands together; hardest to review and test, and leaves the app broken longest.

## Constraints

- Tauri 2, React, TypeScript, Rust, SQLite; Windows only. Keep the repo rules: one PR per task, tests first, two manager reviews per PR, Conventional Commits with traceability suffix, no secrets, a mocked provider in tests.
- The owner approved both schema changes: migration 008 (a revision may have no project) and migration 009 (chats, reply-to, summaries). Each needs a test that upgrades a database made by the previous version, and 009 must keep today's chat messages by moving them into one chat per revision.
- SQLite cannot drop `NOT NULL` in place, so 008 means rebuilding the `revisions` table; foreign keys and the existing indexes must survive the rebuild.
- Accessibility rules already applied in the app (focus handling, text not colour alone, live regions) apply to every new component.

## Backend work, by stage

- **Stage 1.** Allow a revision without a project. Commands: list unfiled revisions, move a revision to a project (or to Unfiled), rename a revision, start an evaluation with an optional project. Deleting or cloning a project must leave unfiled revisions untouched.
- **Stage 2.** Chats table; messages gain a chat id and a reply-to id; commands to create, list, rename and delete chats; ask takes a chat id and an optional reply-to; regenerate; summary storage and the summarising call; the context builder uses summary plus the recent exchanges within the token budget. The ask prompt is bumped and says that the summary and quoted message are context, not evidence.
- **Stage 3.** The provider call gains a streaming form; progress reaches the frontend through events or a channel; a stop button cancels the call; a stream that fails midway keeps what arrived and is marked incomplete, and is not stored as a finished answer.

## What is left to the builder

- Exact visuals (spacing, colours, icons); the look of the dock and of the reply quote.
- Whether the summary runs after N messages or when the token budget is exceeded (my suggestion: when the budget is exceeded).
- Keyboard shortcuts, and whether the sidebar width can be dragged.
- The order of work inside a stage and the task split; this goes through the project's normal planning.

## Risks and unverified items

- Streaming from DeepSeek has not been tried in this app; the real stream format and error behaviour must be checked against a mocked provider first and a real run later.
- The tree has not been tried with dozens of real revisions; the search and collapse behaviour is untested at that size.
- The exact existing clone behaviour for chats must be confirmed in code before stage 1 (the decision is that clones carry no chats).
- Nothing here has been run in a real window.
