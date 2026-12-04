# Stage 1: Unfiled revisions and the workspace shell, implementation plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Let an evaluation exist with no project and be filed later, and replace the Home / Projects / Project pages with one sidebar-and-workspace shell, so that revision actions and project actions are where the user expects them.

**Architecture:** Migration 008 makes `revisions.project_id` nullable (NULL = Unfiled). The backend gains `list_revisions`, `move_revision`, `rename_revision`, and every project-scoped query accepts "no project". The frontend gets a `Sidebar` (tree, search), a `RevisionWorkspace` (Report / Compare / Chat), a `ProjectOverview`, and a `NewEvaluation` screen, all routed from `App.tsx` by one `Selection` value.

**Tech Stack:** Tauri 2, Rust, rusqlite (SQLite, sqlite-vec), React, TypeScript, Vitest, Testing Library. No new dependency.

**Spec:** `docs/superpowers/specs/2026-12-04-project-workspace-redesign-design.md` (stage 1 of its three stages). Stages 2 (chat backend) and 3 (chat interface, streaming, dock) get their own plans; the Chat tab keeps today's `RevisionChat` until then.

## Global Constraints

- Branch `feat/task-0NN-<slug>` (`docs/task-096-...` for the first) per task, one PR per task, never a direct commit to `master`; two manager review rounds with developer fixes per PR, then CI (`quality`) green on the head SHA, then merge. The owner's standing instruction.
- Tests first. Tests use a mocked provider and the fake embedder; the DeepSeek key is never printed or committed.
- Commits are Conventional Commits, header at most 120 characters, subject starting lowercase, ending `[FR-0xx][WI-0xx][TASK-0xx]`, with the trailer `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>`. PR bodies end `🤖 Generated with [Claude Code](https://claude.com/claude-code)`.
- Each task ticks its box in `.sdd/TASKS.md` (and the WI box with its last task) and adds a `.sdd/CHANGELOG.md` entry.
- Migration 008 is approved by the owner (2026-12-04). No other schema change is in this plan.
- Project terms: evaluation, step, report, section. The word for a revision with no project is **Unfiled**.
- Keep today's accessibility rules: text not colour alone, symbols `aria-hidden` beside words, dialogs move focus in and back, menus close on Escape and return focus, live regions announce once.
- Decided with the owner: every evaluation is stored (project or Unfiled); the "Save evaluations locally" setting is removed; the older `evaluations` table stays untouched; clone does not copy chats; moving into a project that already holds the same content is refused (my call, consistent with FR-021).
- Windows only. Run `pnpm run precommit` before each commit.

## Review Focus

1. A v7 database with rows in every table that points at `revisions` (chunks, index state, comparison reports, chat, vectors) must come out of migration 008 with all rows and ids intact; a cascade during the table rebuild would silently delete them.
2. Moving a revision into a project that already has its content is refused and changes nothing; moving it out removes its stored comparison reports but keeps its chat and text.
3. A revision name that is blank, only spaces, or over 120 characters; clearing a name goes back to "Revision #id".
4. Deleting or cloning a project never touches Unfiled revisions; deleting the last revision of a project leaves a valid empty project.
5. With dozens of revisions the sidebar must stay usable: search with no match says so, a match inside a collapsed project opens it, and a selection whose revision was just deleted falls back instead of showing a blank workspace.

---

## File structure

Backend (`src-tauri/`):
- `migrations/008_revisions_without_project.sql` (new)
- `src/config/store.rs` (`migrate`, `NewRevision`)
- `src/config/projects.rs` (queries take `Option<i64>`; `list_revisions`, `move_revision`, `rename_revision`)
- `src/config/compare.rs` (refuse Unfiled pairs)
- `src/config/history.rs`, `src/commands/evaluation.rs`, `src/skill/run.rs` (always store; `RunReport.revision_id`)
- `src/commands/projects.rs`, `src/commands/indexing.rs`, `src/lib.rs` (commands)
- tests: `tests/unfiled_migration.rs`, `tests/unfiled_revisions.rs`, `tests/revision_actions.rs`; existing migration tests bump the version assert 7 → 8.

Frontend (`src/`):
- `lib/selection.ts` (new): the `Selection` type.
- `services/projects.ts`, `services/evaluation.ts`, `types/evaluation.ts`
- `hooks/useIndexStates.ts` (new, extracted from `ProjectDetail`)
- `components/RevisionActions.tsx`, `ProjectActions.tsx`, `RevisionWorkspace.tsx`, `ProjectOverview.tsx`, `Sidebar.tsx` (new)
- `pages/NewEvaluation.tsx` (new, replaces `Home.tsx`); `App.tsx` (rewritten)
- removed at the end: `pages/Home.tsx`, `pages/Projects.tsx`, `pages/ProjectDetail.tsx`, `components/ProjectPicker.tsx` and their tests.

---

### Task 1 (TASK-096): SDD artifacts for stage 1

**Files:** Modify `.sdd/SPEC.md`, `.sdd/PLAN.md`, `.sdd/TASKS.md`, `.sdd/CHANGELOG.md`, `docs/PRODUCT.md` (use case), `.gitignore`. Commit `docs/superpowers/specs/2026-12-04-project-workspace-redesign-design.md` and this plan.

**Interfaces:** Produces the IDs the other tasks cite: FR-032 (revisions without a project: evaluate, rename, move), FR-033 (one workspace: sidebar, project and revision actions), AC-FR032-01, AC-FR033-01; WI-045 (TASK-096 to TASK-100, FR-032), WI-046 (TASK-101 to TASK-103, FR-033), WI-047 (TASK-104 to TASK-106, FR-033).

- [ ] **Step 1:** Add FR-032 and FR-033 to `SPEC.md` in the style of FR-031, each with one acceptance criterion; add the use case they trace to in `docs/PRODUCT.md`; record the owner's decisions of 2026-12-04 and the removal of the persistence setting in `PLAN.md`.
- [ ] **Step 2:** Add WI-045 to WI-047 and TASK-096 to TASK-106 to `TASKS.md`, copying each task's files, dependencies and test names from this plan.
- [ ] **Step 3:** Add `.superpowers/` to `.gitignore`.
- [ ] **Step 4:** Run the SDD validators the pre-commit hook runs and `pnpm run precommit`; Expected: pass.
- [ ] **Step 5:** Branch `docs/task-096-stage-1-sdd`, commit, PR, reviews, merge.

---

### Task 2 (TASK-097): Migration 008 and a foreign-key-safe `migrate`

**Files:** Create `src-tauri/migrations/008_revisions_without_project.sql`, `src-tauri/tests/unfiled_migration.rs`. Modify `src-tauri/src/config/store.rs`, and every existing test that asserts schema version 7 (search for `user_version` / `7`).

**Interfaces:** Produces schema version 8: `revisions.project_id INTEGER REFERENCES projects (id) ON DELETE CASCADE` (nullable); ids, other columns and the index `revisions_project_content` unchanged. `migrate` runs each migration with foreign keys off and refuses to commit if `PRAGMA foreign_key_check` returns rows.

- [ ] **Step 1: Write the failing tests** in `unfiled_migration.rs`, modelled on `comparison_reports_migration.rs`, using `Store::open_with_migrations` to build a version-7 database first:
  - `a_version_7_database_keeps_every_row_through_the_upgrade`: seed one project, two revisions, chunks, vectors, an index row, a comparison report and chat messages; after upgrade each table has the same row count and the same ids, and `foreign_key_check` is empty.
  - `a_revision_can_be_stored_without_a_project_after_the_upgrade`: `insert_revision` with no project succeeds.
  - `a_fresh_database_is_at_version_8`.
  - `foreign_keys_are_on_again_after_the_migrations`.
  - `a_migration_that_breaks_a_foreign_key_is_not_committed` (a test-only migration that inserts an orphan row; the database stays at the old version).
- [ ] **Step 2:** Run `cargo test --manifest-path src-tauri/Cargo.toml --test unfiled_migration`; Expected: FAIL (no migration 008).
- [ ] **Step 3:** Write `008_...sql` as the rebuild: create `revisions_new` with the nullable column, copy with explicit ids, drop `revisions`, rename, recreate the index. In `migrate`: turn `foreign_keys` off before each transaction (it cannot change inside one), run `foreign_key_check` before commit and fail with a sentence if it returns rows, turn it on after commit, also on the error path.
- [ ] **Step 4:** Add `(8, include_str!(...))` to `MIGRATIONS`; bump the version asserts in the existing migration tests.
- [ ] **Step 5:** Run `cargo test --manifest-path src-tauri/Cargo.toml`; Expected: all pass. Then the PR flow.

---

### Task 3 (TASK-098): Unfiled revisions in the store and the queries

**Files:** Modify `src-tauri/src/config/store.rs` (`NewRevision`), `config/projects.rs`, `config/history.rs` (`save_revision`), `config/compare.rs`, `commands/projects.rs`, `commands/indexing.rs`, `lib.rs`. Test: `src-tauri/tests/unfiled_revisions.rs`; adapt `project_revisions.rs`, `project_timeline.rs`, `duplicate_refusal.rs`, `index_status.rs` where signatures change.

**Interfaces:**
- `NewRevision.project_id: Option<i64>`; `save_revision(store, project_id: Option<i64>, label, document, report)`.
- `projects::project_timeline(store, project_id: Option<i64>) -> Result<Vec<TimelinePoint>, String>` (`None` = Unfiled; SQL `project_id IS ?1`).
- `projects::find_duplicate(store, project_id: Option<i64>, content_hash)` likewise.
- `project_index_states(store, project_id: Option<i64>)`; the commands `project_timeline` and `project_index_state` take `project_id: Option<i64>`.
- New: `pub struct RevisionRow { revision_id: i64, project_id: Option<i64>, created_at: String, label: Option<String>, file_name: Option<String>, overall: Option<f64> }` (Serialize) and `projects::list_revisions(store) -> Result<Vec<RevisionRow>, String>`, newest first, payload not read; command `list_revisions`.
- `compare_revisions` refuses a revision with no project: `"A revision that is not in a project cannot be compared. Move it to a project first."`

- [ ] **Step 1: Write the failing tests** in `unfiled_revisions.rs`:
  - `an_unfiled_revision_is_listed_in_the_unfiled_timeline_and_in_no_project`
  - `list_revisions_returns_project_and_unfiled_rows_without_the_payload`
  - `the_same_content_is_refused_twice_in_unfiled_but_allowed_in_a_project`
  - `deleting_a_project_leaves_unfiled_revisions`
  - `cloning_a_project_does_not_copy_unfiled_revisions_or_chat`
  - `two_unfiled_revisions_cannot_be_compared` (message above), `an_unfiled_and_a_project_revision_cannot_be_compared`
  - `index_states_can_be_listed_for_unfiled`
- [ ] **Step 2:** Run `cargo test --manifest-path src-tauri/Cargo.toml --test unfiled_revisions`; Expected: FAIL.
- [ ] **Step 3:** Implement the signatures above; change SQL equality on `project_id` to `IS ?`; in `compare.rs` read `project_id` as `Option<i64>` and refuse when either is `None` before the existing different-projects check; register `list_revisions` in `lib.rs`.
- [ ] **Step 4:** Run the whole Rust suite and `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings`; Expected: pass. Then the PR flow.

---

### Task 4 (TASK-099): Move and rename a revision

**Files:** Modify `src-tauri/src/config/projects.rs`, `commands/projects.rs`, `lib.rs`. Test: `src-tauri/tests/revision_actions.rs`.

**Interfaces:**
- `projects::move_revision(store, revision_id: i64, project_id: Option<i64>) -> Result<(), String>`; command `move_revision(revision_id, project_id)`.
- `projects::rename_revision(store, revision_id: i64, label: &str) -> Result<(), String>`; command `rename_revision(revision_id, label)`. Trims; empty after trim stores `NULL`; more than `MAX_NAME_CHARS` (120) characters is refused with `"A revision name can have at most 120 characters."`.
- Errors: `"The revision does not exist."`, `"The project does not exist."`, and for a duplicate the existing `Duplicate::message()` sentence.

- [ ] **Step 1: Write the failing tests** in `revision_actions.rs`:
  - `a_revision_moves_from_unfiled_into_a_project_and_back`
  - `moving_refuses_a_project_that_already_has_the_same_content_and_changes_nothing`
  - `moving_to_the_project_it_is_already_in_is_a_no_op`
  - `moving_to_a_project_that_does_not_exist_is_refused`
  - `moving_deletes_the_comparison_reports_of_that_revision_only`
  - `moving_keeps_the_chat_the_text_and_the_index_of_the_revision`
  - `renaming_trims_and_clears_a_blank_name_to_none`
  - `renaming_refuses_a_name_over_120_characters`
  - `renaming_a_missing_revision_is_refused`
- [ ] **Step 2:** Run `cargo test --manifest-path src-tauri/Cargo.toml --test revision_actions`; Expected: FAIL.
- [ ] **Step 3:** Implement both in one transaction each; the duplicate check and the update happen under the same store lock; register the commands.
- [ ] **Step 4:** Run the Rust suite and clippy; Expected: pass. Then the PR flow.

---

### Task 5 (TASK-100): Always store; remove the persistence setting

**Files:** Modify `src-tauri/src/commands/evaluation.rs`, `config/history.rs`, `skill/run.rs`, `lib.rs`; `src/pages/Settings.tsx`, `src/services/settings.ts`, `src/types/evaluation.ts`, `src/services/evaluation.ts`; delete or rewrite `src-tauri/tests/persistence.rs` and the persistence cases in `settings_store.rs`, `consent.rs`, `project_revisions.rs`, `tests/app/pages/Settings.test.tsx`. Keep the `evaluations` table and `Store::insert_evaluation`.

**Interfaces:**
- `RunReport.revision_id: Option<i64>` (`#[serde(default, skip_serializing_if = "Option::is_none")]`); the TS type gets `revision_id?: number | null`.
- `ProjectBinding.project_id: Option<i64>`; every evaluation carries a binding, so `start_evaluation(path, confirmed, project_id: Option<i64>, label)` stores a revision whether or not `project_id` is set. `save_if_enabled`, `save_evaluation`, `persist_evaluations_with`, `set_persist_evaluations_with` and the commands `get_persist_evaluations` / `set_persist_evaluations` are removed.
- After a new revision is stored, `report.revision_id = Some(id)`; a retry that updates a stored revision keeps it. An incomplete evaluation (no overall) stores nothing and has `revision_id: None`.

- [ ] **Step 1: Write the failing tests** (Rust, in the renamed or new `persistence.rs`; JS in `Settings.test.tsx`):
  - `an_evaluation_with_no_project_is_stored_as_an_unfiled_revision_and_reports_its_id`
  - `an_evaluation_in_a_project_reports_the_id_of_its_revision`
  - `an_incomplete_evaluation_stores_nothing_and_has_no_revision_id`
  - `retrying_a_step_updates_the_unfiled_revision_it_created`
  - `the_same_file_twice_with_no_project_is_refused_with_the_duplicate_sentence`
  - JS: `the_settings_page_has_no_save_locally_switch`
- [ ] **Step 2:** Run both suites; Expected: the new tests FAIL.
- [ ] **Step 3:** Implement as above; remove the switch from `Settings.tsx` and its two service functions; remove the dead tests, not the live ones.
- [ ] **Step 4:** Run `pnpm test`, `cargo test --manifest-path src-tauri/Cargo.toml`, `pnpm lint`, clippy, `pnpm tsc --noEmit`; Expected: pass. Then the PR flow.

---

### Task 6 (TASK-101): Services and the revision actions

**Files:** Modify `src/services/projects.ts`. Create `src/lib/selection.ts`, `src/components/RevisionActions.tsx`, `tests/app/components/RevisionActions.test.tsx`.

**Interfaces:**
- `projects.ts`: `export type RevisionRow = { revision_id: number; project_id: number | null; created_at: string; label: string | null; file_name: string | null; overall: number | null }`; `listRevisions(): Promise<RevisionRow[]>`; `moveRevision(revisionId: number, projectId: number | null): Promise<void>`; `renameRevision(revisionId: number, label: string): Promise<void>`; `projectTimeline` and `listIndexStates` accept `projectId: number | null`. Each rejects with the backend sentence, as the other functions do.
- `selection.ts`: `export type Selection = { kind: 'new'; projectId: number | null } | { kind: 'project'; id: number } | { kind: 'revision'; id: number; tab?: 'report' | 'compare' | 'chat' } | { kind: 'settings' }`.
- `RevisionActions`: `({ revision: { id: number; label: string | null; projectId: number | null }; projects: ProjectSummary[]; variant: 'bar' | 'menu'; onChanged: () => void; onDeleted: () => void; onCompare?: () => void }) => JSX.Element`. Shows Rename, Move to project, Delete (and Compare with… when `onCompare` is given). Rename is an inline form (Save name / Cancel); Move is a select of Unfiled, the projects and "+ New project…" (asks a name, calls `createProject` then `moveRevision`); Delete is an `alertdialog` with "Keep it" focused first.

- [ ] **Step 1: Write the failing tests** in `RevisionActions.test.tsx` (mock `services/projects`):
  - `rename_saves_the_trimmed_name_and_calls_onChanged`
  - `rename_shows_the_backend_reason_and_keeps_the_form_open`
  - `move_to_unfiled_calls_moveRevision_with_null`
  - `move_to_a_new_project_creates_it_then_moves_the_revision`
  - `a_move_refused_for_duplicate_content_shows_the_reason_and_changes_nothing`
  - `delete_asks_first_and_keep_it_is_focused`
  - `delete_confirmed_calls_deleteRevision_then_onDeleted`
  - `escape_closes_the_menu_variant_and_returns_focus_to_its_button`
- [ ] **Step 2:** Run `pnpm exec vitest run tests/app/components/RevisionActions.test.tsx`; Expected: FAIL.
- [ ] **Step 3:** Implement. Reuse the rename-form and dialog patterns from `src/pages/Projects.tsx` and `ProjectDetail.tsx`.
- [ ] **Step 4:** Run the JS suite, lint and tsc; Expected: pass. Then the PR flow.

---

### Task 7 (TASK-102): The revision workspace

**Files:** Create `src/hooks/useIndexStates.ts`, `src/components/RevisionWorkspace.tsx`, `tests/app/components/RevisionWorkspace.test.tsx`.

**Interfaces:**
- `useIndexStates(projectId: number | null)` returns `{ indexes: Record<number, RevisionIndex>; indexesKnown: boolean; retry: (revisionId: number) => void; addText: (revisionId: number) => void; error: string | null; reload: () => void }`: the index-state, event-merging and retry logic moved unchanged from `ProjectDetail.tsx`.
- `RevisionWorkspace({ row: RevisionRow; siblings: RevisionRow[]; projects: ProjectSummary[]; tab: 'report' | 'compare' | 'chat'; onTab: (tab) => void; exportable: boolean; onChanged: () => void; onDeleted: () => void })`. Header: the revision name, its date and project (or "Unfiled"), then `RevisionActions variant="bar"`. Tabs Report | Compare | Chat with the ARIA tab pattern already in `ProjectDetail`, panels kept mounted. Report shows `Results` for `getRevision(row.revision_id)`, plus `ExportPanel` when `exportable`. Compare shows a "Compare with" select of the other revisions of the same project (older first is decided by date then id) and then `CompareView`; for an Unfiled revision it shows "Move this revision to a project to compare it." Chat is `RevisionChat` with the index props as today.

- [ ] **Step 1: Write the failing tests**:
  - `the_report_tab_shows_the_stored_evaluation`
  - `the_export_panel_is_shown_only_when_exportable`
  - `an_unfiled_revision_explains_that_it_cannot_be_compared`
  - `choosing_a_sibling_shows_the_comparison_with_the_older_revision_first`
  - `the_compare_picker_lists_only_revisions_of_the_same_project`
  - `the_chat_stays_mounted_when_the_tab_changes` (type, switch tab, switch back, text kept)
  - `arrow_keys_move_between_tabs_and_focus_follows`
  - `the_header_shows_unfiled_or_the_project_name`
  - Port the index-state cases of `ProjectDetail.test.tsx` that concern one revision (retry, add text, unknown states).
- [ ] **Step 2:** Run `pnpm exec vitest run tests/app/components/RevisionWorkspace.test.tsx`; Expected: FAIL.
- [ ] **Step 3:** Implement; leave `ProjectDetail.tsx` in place until Task 11.
- [ ] **Step 4:** Run the JS suite, lint and tsc; Expected: pass. Then the PR flow.

---

### Task 8 (TASK-103): The project overview and project actions

**Files:** Create `src/components/ProjectActions.tsx`, `src/components/ProjectOverview.tsx`, `tests/app/components/ProjectActions.test.tsx`, `tests/app/components/ProjectOverview.test.tsx`.

**Interfaces:**
- `ProjectActions({ project: ProjectSummary; variant: 'bar' | 'menu'; onChanged: () => void; onDeleted: () => void; onCloned: (newId: number) => void })`: Rename, Clone (name prefilled "<name> copy"), Delete (`alertdialog` naming the revision count, "Keep it" first). Forms and wording moved from `Projects.tsx`.
- `ProjectOverview({ project: ProjectSummary; rows: RevisionRow[]; onOpenRevision: (id: number) => void; onNewEvaluation: (projectId: number) => void; onChanged; onDeleted; onCloned })`: h1 with the project name, `ProjectActions variant="bar"`, "New revision" button, `Timeline` (a click opens that revision), and the revision list with `IndexStatus`, as `ProjectDetail` shows today.

- [ ] **Step 1: Write the failing tests**:
  - `rename_clone_and_delete_use_the_same_wording_and_reasons_as_before` (ported from `Projects.test.tsx`)
  - `delete_names_how_many_revisions_go_with_the_project`
  - `a_clone_is_offered_with_a_copy_name_and_calls_onCloned_with_the_new_id`
  - `the_overview_lists_the_revisions_and_opening_one_calls_onOpenRevision`
  - `an_empty_project_says_no_revisions_yet_and_still_offers_new_revision`
  - `new_revision_calls_onNewEvaluation_with_the_project_id`
- [ ] **Step 2:** Run both new test files; Expected: FAIL.
- [ ] **Step 3:** Implement.
- [ ] **Step 4:** Run the JS suite, lint and tsc; Expected: pass. Then the PR flow.

---

### Task 9 (TASK-104): The sidebar

**Files:** Create `src/components/Sidebar.tsx`, `tests/app/components/Sidebar.test.tsx`.

**Interfaces:** `Sidebar({ projects: ProjectSummary[]; rows: RevisionRow[]; selection: Selection; onSelect: (s: Selection) => void; onChanged: () => void; onDeleted: (what: { revisionId?: number; projectId?: number }) => void; onCloned: (id: number) => void })`. A `nav` landmark named "Projects and revisions", top to bottom: search input labelled "Search projects and revisions"; "New evaluation" button (selects `{ kind: 'new', projectId: <open project or null> }`); the Unfiled group (fixed, first, count); the projects, newest first, with counts; a "Settings" button at the bottom. Group headers are buttons with `aria-expanded`; the open project (or the project of the open revision) starts expanded, the rest collapsed. Each revision row shows name, date, score; each project and revision row has an "Actions for <name>" button opening the `menu` variant of `ProjectActions` / `RevisionActions` (the revision menu includes Compare with…, which selects `{ kind: 'revision', id, tab: 'compare' }`). The selected row has `aria-current="page"`.

- [ ] **Step 1: Write the failing tests**:
  - `unfiled_is_first_with_its_count_and_projects_follow_newest_first`
  - `only_the_open_project_is_expanded_at_first`
  - `a_group_header_toggles_its_revisions_and_reports_aria_expanded`
  - `search_filters_by_project_name_revision_label_and_file_name_ignoring_case`
  - `a_match_inside_a_collapsed_project_opens_it`
  - `a_search_with_no_match_says_nothing_matches_and_keeps_the_input_focused`
  - `clearing_the_search_restores_the_previous_expansion`
  - `selecting_a_row_calls_onSelect_and_marks_it_current`
  - `the_row_menu_opens_with_the_actions_and_escape_closes_it_and_returns_focus`
  - `new_evaluation_carries_the_open_project`
  - `thirty_projects_with_five_revisions_each_render_only_the_expanded_ones` (counts rendered revision rows)
- [ ] **Step 2:** Run `pnpm exec vitest run tests/app/components/Sidebar.test.tsx`; Expected: FAIL.
- [ ] **Step 3:** Implement; filtering is client-side over `rows`.
- [ ] **Step 3b (from the review of TASK-103):** `ProjectActions` and `RevisionActions` repeat about 150 lines (menu keys, focus return, busy guard, delete dialog), and a fix made in one had to be copied by hand to the other. The sidebar is the third place that shows these menus: extract the shared bar and menu part into one component if the row menus need it, with the existing tests of both components as the safety net.
- [ ] **Step 4:** Run the JS suite, lint and tsc; Expected: pass. Then the PR flow.

---

### Task 10 (TASK-105): The new evaluation screen

**Files:** Create `src/pages/NewEvaluation.tsx`, `tests/app/pages/NewEvaluation.test.tsx`. Modify `src/services/evaluation.ts` only if the types need it.

**Interfaces:** `NewEvaluation({ projects: ProjectSummary[]; initialProjectId: number | null; onFinished: (result: { revisionId: number; projectId: number | null }) => void; onProjectsChanged: () => void })`. Content moved from `Home.tsx`: file drop, cost estimate and confirmation, progress, retry of failed steps, incomplete-evaluation view. "Save to" replaces `ProjectPicker`: a select with the projects, Unfiled and "+ New project…" (asks a name, creates it, selects it, calls `onProjectsChanged`), default `initialProjectId` (Unfiled when null), then the optional label. When a run completes with `report.revision_id` set, call `onFinished`; when it completes without one (the save failed) stay on the screen with the results and the `save_error`, as `Home` does.

- [ ] **Step 1: Write the failing tests** (port the cases of `Home.test.tsx`, plus):
  - `save_to_defaults_to_the_open_project_or_unfiled`
  - `a_new_project_is_created_before_the_run_and_used_for_it`
  - `a_finished_run_calls_onFinished_with_the_revision_id_and_the_chosen_project`
  - `a_run_that_could_not_be_saved_stays_on_the_screen_with_the_save_error`
  - `a_duplicate_is_refused_with_the_backend_sentence_and_the_form_stays`
  - `failed_steps_can_be_retried_and_then_finish_on_the_revision`
- [ ] **Step 2:** Run `pnpm exec vitest run tests/app/pages/NewEvaluation.test.tsx`; Expected: FAIL.
- [ ] **Step 3:** Implement; keep `Home.tsx` until Task 11.
- [ ] **Step 4:** Run the JS suite, lint and tsc; Expected: pass. Then the PR flow.

---

### Task 11 (TASK-106): The shell, and the old pages removed

**Files:** Rewrite `src/App.tsx`, `tests/app/App.test.tsx`. Delete `src/pages/Home.tsx`, `Projects.tsx`, `ProjectDetail.tsx`, `src/components/ProjectPicker.tsx` and `tests/app/pages/Home.test.tsx`, `Projects.test.tsx`, `ProjectDetail.test.tsx` once every case they held is covered by Tasks 6 to 10 (list any case that is not and port it first).

**Interfaces:** `App` owns `selection: Selection` (starts `{ kind: 'new', projectId: null }`), `projects`, `rows` (loaded with `listProjects` and `listRevisions`; a failed load shows an alert with "Load again" and keeps the last good data), and `exportableId: number | null` (the revision of the last finished run). Layout: `Sidebar` on the left, the workspace on the right, filling the window. Workspace by selection: `new` → `ConsentGate` around `NewEvaluation`; `project` → `ProjectOverview`; `revision` → `RevisionWorkspace` (tab from the selection, default `report`; `exportable = exportableId === id`); `settings` → `Settings`. On `onFinished` reload, then select `{ kind: 'revision', id, tab: 'report' }` and set `exportableId`. After a revision is deleted select its project (or `new` when Unfiled); after a project is deleted select `new`; after a clone select the clone. A selection that points at something no longer in the data falls back to `new`.

- [ ] **Step 1: Write the failing tests** in `App.test.tsx` (mock `services/projects`, `services/evaluation`, `services/settings`):
  - `the_app_starts_on_new_evaluation_with_the_sidebar_beside_it`
  - `finishing_an_evaluation_lands_on_the_new_revision_report_selected_in_the_sidebar`
  - `the_export_panel_is_offered_on_the_revision_just_evaluated_and_not_on_others`
  - `an_unfiled_revision_can_be_moved_into_a_project_and_the_tree_updates`
  - `deleting_the_open_revision_selects_its_project`
  - `deleting_the_open_project_selects_new_evaluation`
  - `cloning_selects_the_copy`
  - `a_stale_selection_falls_back_to_new_evaluation`
  - `new_evaluation_is_behind_the_consent_gate`
  - `a_failed_load_shows_load_again_and_keeps_the_last_data`
  - `settings_opens_from_the_sidebar`
  - `the_project_overview_is_not_shown_until_the_list_is_loaded` (from the review of TASK-103: before the first load the overview would say "0 revisions" and "No revisions yet." for a project that has some)
  - `choosing_compare_with_in_the_header_moves_the_focus_to_the_compare_picker` (from the review of TASK-102: the shell owns the focus on navigation)
  - `new_evaluation_from_another_project_preselects_that_project` (from the review of TASK-105: `NewEvaluation` reads `initialProjectId` only when it mounts, so the shell must key it by the project, or the selector keeps the old one)
- [ ] **Step 2:** Run `pnpm exec vitest run tests/app/App.test.tsx`; Expected: FAIL.
- [ ] **Step 3:** Implement; then remove the old pages and tests.
- [ ] **Step 4:** Run `pnpm test`, `cargo test --manifest-path src-tauri/Cargo.toml`, `pnpm lint`, clippy, `pnpm tsc --noEmit`; Expected: all pass, with no reference left to the removed files (`rg "ProjectDetail|ProjectPicker|pages/Home|pages/Projects" src tests`).
- [ ] **Step 5:** PR flow. In the PR, list what was not verified: the shell in a real window, with real data and dozens of revisions, and a real evaluation landing on its revision.

---

## Self-review

**Spec coverage.** Unfiled and move: Tasks 2 to 4, 6. Rename revision: 4, 6. Save-to selector, landing on the revision: 5, 10, 11. Sidebar with search, collapse, Unfiled, row menus: 9. Project actions in a menu and an overview: 8, 9. Revision actions in header and row menu: 6, 7, 9. Compare-with picker: 7. Clone without chats: 3 (test). Setting removal and "always store": 5. The Chat tab keeps today's chat (stages 2 and 3 are outside this plan). Docked chat, streaming, several chats, reply, regenerate and summaries: not here, by design.

**Types.** `RevisionRow` (Rust and TS) has the same six fields. `Selection` is defined once in `lib/selection.ts` and used by Sidebar and App. `project_id: Option<i64>` / `number | null` is used for every project argument. `revision_id` on `RunReport` is read by `NewEvaluation` and produced in Task 5.

**Calls I made, for the owner to check.** Moving into a project with the same content is refused. Two Unfiled revisions cannot be compared. Export is offered only on the revision of the last finished run, because the exporter reads the last evaluation held in memory. `list_revisions` returns every revision's summary at once so search works across collapsed projects (no payloads, so it stays small with hundreds of rows). The first task also commits the design and this plan.

**Unverified.** The rebuild in migration 008 is only as safe as the test in Task 2 makes it; it has not been run against a real user database. Nothing here has been run in a real window.
