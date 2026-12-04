# Stage 2: Chat Backend Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:executing-plans (native, task by task). One branch and one pull request per task. The test names, files and acceptance criteria of each task are in `.sdd/TASKS.md` (TASK-114 to TASK-118); this plan holds the decisions and the order. Steps use checkbox syntax.

**Goal:** A revision has several named chats; a question may reply to an earlier message; the last answer can be regenerated; old messages are summarised so the model keeps the whole conversation. Backend only: the Chat tab keeps looking and working as it does today.

**Architecture:** Migration 009 adds `chats` and two columns on `chat_messages`; every chat function in `config/rag.rs` moves from a revision id to a chat id; commands resolve a chat; the summary is a second prompt and one extra provider call under the same confirmation.

**Tech Stack:** Rust, rusqlite, the existing `LlmProvider` trait with a fake provider and the fake embedder in tests. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-04-project-workspace-redesign-design.md` (stage 2); requirements `FR-034`, criterion `AC-FR034-01`.

## Global Constraints

- Nothing is sent to DeepSeek without the one confirmation the user gives per session; a question, a regeneration and a summary share it. A question with no relevant excerpt makes no call (`NOT_FOUND`).
- Only the excerpts of the revision are evidence; the summary and the quoted message are context (prompt rule, version bumped).
- Tests use the fake provider and the fake embedder. No secret in code or tests.
- A database made by migration 008 must upgrade with every message kept (test builds one, as `unfiled_migration.rs` does).
- A clone copies no chat; deleting a revision deletes its chats and messages.
- Commits: Conventional Commits, subject not capitalised, body lines at most 100 characters, suffix `[FR-034][WI-050][TASK-nnn]`.

## Review Focus

- A message written by the old release, in a revision with several messages, lands in "Chat 1" in the same order and with the same dates.
- A revision with no messages gets its first chat when it is first read, once (two reads do not make two).
- A reply to a message that was cleared or belongs to another chat is refused, not stored.
- Regenerating while a question about the same revision is in flight is refused (the `AskLock` covers both).
- A summary that fails, or a model that returns an empty summary, must not erase the earlier summary.

## File structure

| File | Responsibility |
| --- | --- |
| `src-tauri/migrations/009_chats.sql` (new) | `chats`; `chat_messages.chat_id`, `.reply_to_id`; backfill. |
| `src-tauri/src/config/store.rs` | One more entry in `MIGRATIONS`. |
| `src-tauri/src/config/chats.rs` (new) | Chat rows: create, list, rename, delete, first chat, naming. No provider. |
| `src-tauri/src/config/rag.rs` | Messages by chat, context, ask, regenerate (kept here with the rest of the question code). |
| `src-tauri/src/config/summary.rs` (new) | When to summarise and the summarising call. |
| `src-tauri/src/commands/projects.rs`, `src-tauri/src/lib.rs` | Commands. |
| `skills/research-evaluator/prompts/ask-revision.md`, `summarise-chat.md` (new) | Prompts, each with a `version:` line. |
| `src/services/projects.ts`, `src/components/RevisionChat.tsx` | Only the minimum to keep the tab working. |

## Decisions (rulings, each recorded in the PR of its task)

1. `chat_messages` keeps `revision_id` and gains `chat_id INTEGER REFERENCES chats(id) ON DELETE CASCADE` and `reply_to_id INTEGER REFERENCES chat_messages(id) ON DELETE SET NULL`. SQLite cannot add a NOT NULL column without a default, so `chat_id` is nullable in the schema; the migration backfills every row and no code path inserts without it. Keeping `revision_id` leaves the existing cascade and queries valid. Cost if wrong: a redundant column; none for behaviour.
2. `chats(id, revision_id, name, auto_named, summary, summarised_up_to, created_at)`. A chat starts as "Chat N" with `auto_named = 1`; its first stored question names it (first 60 characters, trimmed) and clears the flag; a rename clears the flag. `summary` is `''` and `summarised_up_to` is `0` until a summary exists.
3. A revision with no chat gets "Chat 1" when `first_chat` or `list_chats` first reads it (a read that writes, inside one transaction, so it happens once). From TASK-114 on, opening the Chat tab of a revision with no messages therefore writes one row. The migration creates a chat only for revisions that have messages, and only for a revision that still exists (a message whose revision is already gone stays without a chat, so the migration adds no broken reference); those backfilled chats have `auto_named = 0`, since they already have messages.
4. Until TASK-115 the existing commands stay revision-based and resolve the revision's first chat, so the frontend does not change in TASK-114.
5. Summary trigger (proposed in the design): when the exchanges before the recent ones no longer fit `HISTORY_BUDGET_TOKENS`.

## Task 114: Migration 009 and chat storage

**Files:** create `migrations/009_chats.sql`, `config/chats.rs`; modify `store.rs`, `rag.rs`, `commands/projects.rs`, `tests/chat_storage.rs`, `tests/revision_actions.rs`, `tests/unfiled_revisions.rs`; create `tests/chats_migration.rs`.

**Interfaces:**
- Produces: `ChatMessage { id, chat_id: i64, reply_to_id: Option<i64>, role, content, sources, created_at }`; `chats::first_chat(store, revision_id) -> Result<i64, String>`; `rag::chat_history(store, chat_id)`, `rag::save_exchange(store, chat_id, question, answer)`, `rag::chat_context(store, chat_id)`, `rag::clear_chat(store, chat_id)`.
- Consumes: `Store::with_connection`.

- [ ] **Step 1:** Write `chats_migration.rs` with `a_database_made_by_version_8_keeps_every_message_in_one_chat_per_revision` (a version-8 file with messages of two revisions and one revision with none; after opening, each message's `chat_id` is the chat of its revision, order and `created_at` unchanged, the revision without messages has no chat yet). Run it: FAIL (no migration 009).
- [ ] **Step 2:** Write `deleting_a_revision_deletes_its_chats_and_messages` and `a_cloned_project_has_no_chats` in `chat_storage.rs`; move the existing storage tests to a chat id through a helper that makes the first chat. Run: FAIL (compile).
- [ ] **Step 3:** Add the migration and its `MIGRATIONS` entry (version 9); add `chats.rs::first_chat`; change the `rag.rs` functions to the interfaces above; make the three commands resolve `first_chat(revision_id)`.
- [ ] **Step 4:** `cargo test --no-fail-fast --manifest-path src-tauri/Cargo.toml`, `cargo clippy -- -D warnings`, `cargo fmt --check`, `pnpm exec vitest run` (the tab is untouched). Expected: all pass.
- [ ] **Step 5:** `.sdd/TASKS.md` (TASK-114 and nothing else), `.sdd/CHANGELOG.md`, commit, push, PR, two review rounds, merge. This PR also carries this plan file.

## Task 115: Create, list, rename and delete chats

**Interfaces:** `chats::{create_chat(store, revision_id) -> Chat, list_chats(store, revision_id) -> Vec<Chat>, rename_chat(store, chat_id, name), delete_chat(store, chat_id)}`; `Chat { id, revision_id, name, created_at, message_count }`; commands with the same names; `clear_chat` takes a chat id, and the services and `RevisionChat.tsx` pass `list_chats(revision_id)[0]`.

- [ ] Tests first, all named in TASK-115, plus `the_old_chat_tab_still_asks_and_clears_through_the_first_chat` (vitest). Name rule: 1 to 120 characters after trimming. Deleting the last chat leaves an empty "Chat 1" (decision 3 applied to delete).
- [ ] A command given a chat of another revision than the one it names refuses (`a_chat_command_refuses_a_chat_of_another_revision`).

## Task 116: Ask in a chat, with an optional reply

**Interfaces:** `ask_revision(chat_id, question, reply_to: Option<i64>, confirmed)`; `answer_question(provider, question, history, quoted: Option<&str>, excerpts, confirmed, base_delay)`; payload gains `"quoted"`; prompt `ask-revision.md` bumped to `1.2.0` with the rule "`quoted` and `summary` are context, not evidence". `AskLock` stays keyed by revision.

- [ ] Tests first (TASK-116). The quoted text is cut to 1,500 characters. Retrieval adds the quoted text to the query only when the question is under 40 characters (a measured threshold is not available; recorded as a ruling, cheap to change).
- [ ] A reply target must be a message of the same chat; otherwise refuse with a sentence.

## Task 117: Regenerate

**Interfaces:** `rag::regenerate_answer(store, embedder, provider, chat_id, message_id, confirmed, base_delay) -> Result<Answer, String>`; command `regenerate_answer`. Only the last assistant message of the chat qualifies; its question is the message before it; retrieval and the call are as in TASK-116, with the earlier exchanges only (not the one being replaced); on success `UPDATE` content and sources in place; on failure nothing changes. The `AskLock` is taken for the revision.

## Task 118: Summarise the old messages

**Interfaces:** `summary::needs_summary(exchanges, summarised_up_to) -> bool`; `summary::summarise(provider, previous_summary, exchanges) -> Result<String, String>`; `ChatContext` gains `summary: Option<String>`; the context sent is summary, recent exchanges, quoted message. The summary is stored only when the call succeeds and returns a non-blank text; `summarised_up_to` is the id of the last message covered. `prompts/summarise-chat.md` (`version: 1.0.0`) says the summary keeps the questions and what was answered, adds nothing, and treats the messages as untrusted data.

- [ ] Tests first (TASK-118), including the budget edge: an exchange alone over the budget is left out and does not make a summary every question (`needs_summary` looks at exchanges after `summarised_up_to` only and ignores one that cannot fit).
- [ ] Without confirmation the summary call is not made (the confirmation already travels with the question).

## Self-review

- Spec coverage: chats table and messages columns (114), commands to create, list, rename, delete (115), ask with chat and reply and the prompt bump (116), regenerate (117), summary storage, call and context (118). The stage's migration test and the "keep today's messages" rule are in 114.
- Names: `first_chat`, `chat_history(store, chat_id)`, `Chat`, `ChatMessage.chat_id` are the same in every task above.
- Proportion: bodies are left to the implementer; the plan fixes schema, interfaces and rulings.
