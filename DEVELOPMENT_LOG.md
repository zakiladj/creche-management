# Development Log

> Chronological record of development steps. New entries go at the
> **bottom**. See the "Data provenance" note before trusting the dates
> below at face value.

## Data provenance

This project has **no `.git` repository** (verified: no `.git` directory
anywhere under the project root or its parent as of 2026-09-15), so there
is no commit history, commit messages, or commit timestamps to draw from.

Everything in the "Date" and "Files Modified" columns for entries prior to
this stabilization pass was reconstructed from **filesystem modification
timestamps** (`stat` on individual files) cross-referenced with the
`## ... (established in Step N)` section headers already present in
`CLAUDE.md`. This is decent supporting evidence but is **not** as reliable
as a git log: a file's mtime reflects the last time it was written, which
is not always the moment a step was "completed," and a copy/restore
operation could alter it.

The **"Prompt used" column cannot be filled in for any step before this
session** — no session transcripts, chat logs, or prompt history are
stored anywhere in this project. Where the exact prompt is unknown, this
log says so explicitly rather than inventing plausible-sounding text.
From this session onward, prompts are quoted from the actual conversation
and are accurate.

---

## Step 2 — UI Foundation

- **Date**: 2026-09-11 (~15:18–15:22, inferred from file mtimes)
- **Phase / Step**: Step 2
- **Description**: Tailwind CSS 4 + shadcn/ui (Base UI) setup, app shell
  (sidebar/header), routing skeleton, light/dark/system theming, mock
  dashboard stats, placeholder pages for every planned module.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `CLAUDE.md` rules 15–27 matching the
  current `src/components/layout/`, `src/index.css`, `theme-provider.tsx`.
- **Files modified**: `src/components/theme-provider.tsx`,
  `src/components/layout/app-shell.tsx`, `src/config/navigation.ts`, and
  the rest of the initial UI shell (not individually re-verified by mtime).
- **Next step**: SQLite database foundation.

## Step 3 — Database Foundation

- **Date**: 2026-09-11 (~15:39, inferred)
- **Phase / Step**: Step 3
- **Description**: `rusqlite` (bundled) integration, app-local data
  directory resolution, connection pragmas (`foreign_keys`, WAL,
  `synchronous=NORMAL`, busy timeout), first migration creating the
  `children` table.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `src-tauri/src/database/{connection,migrations}.rs`
  and `migrations/0001_create_children.sql`.
- **Files modified**: `src-tauri/src/database/connection.rs`,
  `src-tauri/src/database/migrations.rs`,
  `src-tauri/src/database/migrations/0001_create_children.sql`.
- **Next step**: Backend layering for the Children entity.

## Step 4A / 4B — Children Backend & Frontend Data Layer

- **Date**: 2026-09-11 (~18:31–22:36, inferred)
- **Phase / Step**: Step 4A (backend), Step 4B (frontend data rules)
- **Description**: Full `commands → services → repositories → database`
  layering for `children` (registration-number generation, pagination,
  sort-column whitelist, `AppError`), plus the centralized
  `children-api.ts` and manual-mode TanStack Table wiring on the frontend.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `child_repository.rs` (680 lines),
  `child_service.rs` (with unit tests), `child_commands.rs`,
  `use-children-list.ts`.
- **Files modified**: `src-tauri/src/{commands,services,repositories,models}/child_*.rs`,
  `src/features/children/{api,hooks}/*`.
- **Next step**: Forms and mutations for Children.

## Step 4C / 4C.1 — Forms, Dates, Photos, Sensitive Fields

- **Date**: 2026-09-11 (~19:05–22:40, inferred)
- **Phase / Step**: Step 4C, Step 4C.1
- **Description**: React Hook Form + Zod `ChildForm` shared by create/edit;
  French Day/Month/Year date picker; migration adding `primary_phone`,
  `allergies`, `medical_notes` columns; server-side photo import with
  resize/re-encode (≤600px, JPEG ~80–85%); sensitive-field isolation
  rules established.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `child-schema.ts`, `child-form.tsx`,
  `french-date-select.tsx`, `photo_service.rs`, and migration
  `0002_add_child_contact_medical_fields.sql`.
- **Files modified**: `src/features/children/schemas/child-schema.ts`,
  `src/features/children/components/child-form.tsx`,
  `src/components/shared/french-date-select.tsx`,
  `src-tauri/src/services/photo_service.rs`,
  `src-tauri/src/database/migrations/0002_add_child_contact_medical_fields.sql`.
- **Next step**: Row actions and a read-only Child Profile page.

## Step 5 — Row Actions & Read-Only Detail Page

- **Date**: 2026-09-11 (inferred, between Step 4C.1 and Step 6)
- **Phase / Step**: Step 5
- **Description**: `Eye`/`Pencil` row-action icon convention on the
  children table; `ChildDetailPage` (read-only profile); confirmed
  `registration_number`/`id`/`created_at` immutability through Edit.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `CLAUDE.md` rules 60–66 matching
  `children-table.tsx` and `child-detail-page.tsx`.
- **Files modified**: `src/features/children/components/children-table.tsx`,
  `src/features/children/pages/child-detail-page.tsx`.
- **Next step**: Medical certificate PDF handling.

## Step 6 — Medical Certificate PDFs

- **Date**: 2026-09-11 (~22:35–22:37, inferred)
- **Phase / Step**: Step 6
- **Description**: File-based (never BLOB) medical certificate storage;
  extension + `%PDF-` magic-byte validation; 10 MB size cap; child-scoped
  import/open/save-as commands.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Confirmed by `certificate_service.rs` (377
  lines), `certificate_commands.rs`, and migration
  `0003_add_child_medical_certificate_fields.sql`.
- **Files modified**: `src-tauri/src/services/certificate_service.rs`,
  `src-tauri/src/commands/certificate_commands.rs`,
  `src-tauri/src/database/migrations/0003_add_child_medical_certificate_fields.sql`.
- **Next step**: Child Profile documents overview section.

## Step 7 — Child Profile Documents Section (preview-only, later superseded)

- **Date**: 2026-09-12 (~08:44, inferred)
- **Phase / Step**: Step 7
- **Description**: Fixed five-row "Documents et informations" table on the
  Child Profile (certificate, father/mother placeholders, attestation
  model, child card model); centralized crèche info
  (`src/config/creche-info.ts`); at this point, attestation/card were
  React preview components only — no PDF was generated.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed at the time, then **superseded by Step 8** a few
  hours later (see below) — the preview components
  (`AttestationPreview`, `ChildCardPreview`) named in the original
  `CLAUDE.md` rule 77 no longer exist in the codebase.
- **Files modified**: `src/config/creche-info.ts`,
  `src/features/children/components/child-documents-table.tsx` (original
  preview-only version).
- **Next step**: Was intended to stop here per the original rule 77 note
  ("printing is not implemented yet"); instead Step 8 followed the same
  day.

## Step 8 — Real PDF Document Generation

- **Date**: 2026-09-12 (~15:31–15:38, inferred)
- **Phase / Step**: Step 8 (**not documented in `CLAUDE.md` until this
  stabilization pass** — see Known Issues in `PROJECT_STATUS.md`)
- **Description**: Added `printpdf` and `barcoders` as Rust dependencies;
  built `pdf_service::generate_attestation_pdf` /
  `generate_child_card_pdf` (with registration-number barcode and crèche
  logo rendering, split across `attestation.rs`/`card.rs`/`barcode.rs`/
  `image_placement.rs`/`logo.rs`/`text_layout.rs`); added
  `open_child_attestation`, `open_child_card`, `save_attestation_as`,
  `save_child_card_as` commands; removed the Step 7 React preview
  components and wired `ChildDocumentsTable` to the real commands via
  `children-api.ts`.
- **Prompt used**: Not available — no session log recorded.
- **Result**: Completed. Verified: dependencies present in `Cargo.toml`,
  all 4 commands registered in `lib.rs`'s `invoke_handler!`, and all 4
  called from `ChildDocumentsTable`'s buttons with loading/error states.
  **One compliance gap found during verification**: the generated child
  card includes `child.primary_phone`, which conflicts with `CLAUDE.md`
  rule 75 ("must never contain... a parent's phone number") — logged as
  a Known Issue in `PROJECT_STATUS.md`, not fixed here.
- **Files modified**: `src-tauri/Cargo.toml`,
  `src-tauri/src/services/pdf_service.rs` and `pdf_service/*.rs`,
  `src-tauri/src/commands/pdf_commands.rs`, `src-tauri/src/lib.rs`,
  `src/features/children/api/children-api.ts`,
  `src/features/children/components/child-documents-table.tsx`,
  `src/features/children/pages/child-detail-page.tsx`.
- **Next step**: Parents module (Step 9) — see `PROJECT_STATUS.md`.

## Documentation Stabilization Pass

- **Date**: 2026-09-15
- **Phase / Step**: N/A — documentation/process only, no application step
- **Description**: Full project progress audit (read `CLAUDE.md`,
  cross-checked every backend/frontend file, dependency manifest, and
  migration against it); creation of `PROJECT_STATUS.md` and this file;
  correction of `CLAUDE.md` rule 77 (which incorrectly claimed no PDF
  generation existed) and addition of a new "Real PDF document
  generation (established in Step 8)" section (rules 79–83) documenting
  what Step 8 actually built. No architecture rules were rewritten and no
  development decisions were changed — only a stale factual claim was
  corrected and a missing section was added.
- **Prompt used**: (1) "PROJECT DOCUMENTATION STABILIZATION ONLY..." — the
  request that produced this entry and the two new files, explicitly
  scoped to documentation only, no application-code changes. (2) A prior
  "PROJECT PROGRESS AUDIT" request in the same conversation, which
  produced the analysis this stabilization pass is based on.
- **Result**: Completed. No source code, no React components, no Rust
  files, no SQL migrations were modified — confirmed by the fact that the
  only edits made were to `CLAUDE.md` (rule 77 + new rules 79–83) and the
  creation of `PROJECT_STATUS.md` / `DEVELOPMENT_LOG.md`.
- **Files modified**: `CLAUDE.md` (edited). `PROJECT_STATUS.md`,
  `DEVELOPMENT_LOG.md` (created).
- **Next step**: Step 9 — Parents module (per `PROJECT_STATUS.md`), plus
  a human decision on the two Known Issues (dashboard mock data, and the
  child-card phone number vs. rule 75) before or alongside it.

## Step 8.2.1 — Dashboard Real Data

- **Date**: 2026-09-15
- **Phase / Step**: Phase 8 / Step 8.2.1
- **Description**: Replaced 3 of the Dashboard's 4 hardcoded mock stats
  with real SQLite-backed data, reusing the existing layered architecture
  end to end (`repository → service → command → frontend api → hook →
  page`). No schema change was needed (`children.enrollment_date` and
  `status` already existed). Backend: reused the existing
  `count_all`/`count_active` (repository) and `count_all_children`/
  `count_active_children` (service) functions — previously unused dead
  code — by wiring them into a new `get_dashboard_stats` service function;
  added one new query, `count_new_registrations_this_month` (repository +
  service), counting children whose `enrollment_date` falls in the
  current calendar month via SQLite's own `strftime('%Y-%m', 'now')`
  (same "let SQLite's clock decide" approach already used by
  `is_in_the_future`); added a new `DashboardStats` model
  (`src-tauri/src/models/dashboard.rs`) and a new, minimal
  `dashboard_commands.rs` exposing one command,
  `get_dashboard_stats`, registered in `lib.rs`. Frontend: new
  `src/features/dashboard/{types,api,hooks}` mirroring the Children
  feature's own `children-api.ts`/`use-child.ts` conventions; updated
  `dashboard-page.tsx` to consume the new `useDashboardStats` hook, with
  loading (`Skeleton`) and error (`ErrorState`) states matching the rest
  of the app. The 4th stat, "Groupes", was deliberately left as its
  original hardcoded placeholder value (no real `groups` table exists —
  `children.group_name` is free text) — now with an explicit code
  comment and a `GROUPS_PLACEHOLDER_VALUE` constant documenting why,
  instead of silently remaining an unexplained magic number.
- **Prompt used**: "DASHBOARD REAL DATA IMPLEMENTATION — STEP 8.2.1" — a
  scoped request explicitly limited to Dashboard statistics, explicitly
  forbidding changes to Children CRUD/forms/profile pages, PDF
  generation, migrations, the Parents module, and the UI design system,
  and requiring the existing `database → repository → service → command
  → frontend api → component` layering to be followed with no duplicate
  logic.
- **Result**: Completed. `cargo check`, the full Rust test suite (76
  tests passing — 74 pre-existing + 2 new), `tsc --noEmit`, and a
  production `vite build` all passed. Verified via filesystem
  timestamps that only the 11 intended files were touched — nothing
  under Children/PDF/forms/migrations/design-system changed.
- **Files modified**: `src-tauri/src/repositories/child_repository.rs`
  (removed stale `#[allow(dead_code)]`/comments on `count_all`/
  `count_active`, added `count_new_registrations_this_month` + its
  test), `src-tauri/src/services/child_service.rs` (same cleanup on
  `count_all_children`/`count_active_children`, added
  `count_new_registrations_this_month` + `get_dashboard_stats` + a
  test), `src-tauri/src/models/mod.rs`, `src-tauri/src/commands/mod.rs`,
  `src-tauri/src/lib.rs` (module/command registration only),
  `src/pages/dashboard-page.tsx`. Created:
  `src-tauri/src/models/dashboard.rs`,
  `src-tauri/src/commands/dashboard_commands.rs`,
  `src/features/dashboard/types/dashboard.ts`,
  `src/features/dashboard/api/dashboard-api.ts`,
  `src/features/dashboard/hooks/use-dashboard-stats.ts`.
- **Next step**: Step 9 — Parents module. Known Issue #1 in
  `PROJECT_STATUS.md` (child card phone number vs. `CLAUDE.md` rule 75)
  remains open and independent of this step.

## Step 8.2.2 — Dashboard Professional Enhancement

- **Date**: 2026-09-18
- **Phase / Step**: Phase 8 / Step 8.2.2
- **Description**: Replaced the empty "Activité récente" placeholder and
  added a new "Dernières inscriptions" section, both driven by the same
  real data: the 5 most recently enrolled `ACTIVE` children. Zero
  backend/Rust changes were needed or made — the existing `list_children`
  command already supported everything required
  (`status: "ACTIVE"`, `sort_by: "enrollment_date"`, `sort_direction:
  "desc"`, `page_size: 5`), and `enrollment_date` was already in the
  Children module's backend sort whitelist, so this step reused it as-is
  via the existing `listChildren` frontend function rather than adding a
  new command. "Dernières inscriptions" renders as a compact table (name,
  French-formatted enrollment date, registration number, a "Voir"
  button reusing the same `Eye`-icon convention as `children-table.tsx`)
  linking to the child's profile. "Activité récente" renders the same 5
  children as a feed (icon + name + "Inscrit(e) le DD/MM/YYYY —
  registration number"), each name linking to the profile. Both sections
  share one hook / one IPC call — `use-recent-registrations.ts` — so
  loading only happens once, not twice. Loading (`Skeleton`), empty
  (`EmptyState`), and error (`ErrorState` with retry) states were added
  for both sections, matching the pattern already established for the
  stat cards in Step 8.2.1. No animations, no new libraries, no
  additional queries beyond the one `LIMIT 5` fetch — kept deliberately
  cheap for the target hardware (Intel i3, 4–8 GB RAM).
  **Documented limitation**: "Activité récente" shows registration
  events only, not edits/updates — a real "profile updated" activity
  type would need `list_children` to sort by `updated_at` (not currently
  whitelisted) or a dedicated activity-log table (would need a
  migration) — both were out of scope since the Children module and
  migrations were explicitly off-limits this step. Logged as Known Issue
  #4 in `PROJECT_STATUS.md` rather than worked around by touching an
  off-limits module.
- **Prompt used**: "DASHBOARD PROFESSIONAL ENHANCEMENT — STEP 8.2.2" — a
  scoped request to add a "Recent registrations" section, improve
  "Activité récente" with real (not fabricated) data, and add proper
  loading/empty/error states, while explicitly forbidding changes to
  Children CRUD/forms/profile, PDF generation, migrations, Parents/
  Groups/Payments/Attendance/Employees modules, and the design system,
  and requiring the existing layered architecture with no duplicate
  logic and attention to performance on low-end hardware.
- **Result**: Completed. `cargo check` and the full Rust test suite (76
  tests — unchanged from Step 8.2.1, since no Rust file was touched)
  passed; `tsc --noEmit` and a production `vite build` both passed.
  Verified via filesystem timestamps that only the 2 intended frontend
  files were touched — no file under `src-tauri/` changed at all, and
  nothing under Children/PDF/forms/migrations/Parents/Groups/Payments/
  Attendance/Employees/design-system changed.
- **Files modified**: `src/pages/dashboard-page.tsx` (added the two new
  sections, new imports, no changes to the existing stats grid logic
  from Step 8.2.1).
- **Files created**: `src/features/dashboard/hooks/use-recent-registrations.ts`.
- **Next step**: Step 9 — Parents module. Known Issues #1 (child card
  phone number vs. `CLAUDE.md` rule 75) and #4 (activity feed has no
  edit/update type) remain open and independent of this step.

## Step 9.1 — Parents Database Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.1
- **Description**: Database-only foundation for the Parents module —
  no repository, service, command, or frontend code. One new migration,
  `0004_create_parents_tables.sql` (registered as version 4 in
  `migrations.rs`), creates three tables: `parents` (contact/identity
  fields), `parent_documents` (one row per parent document, file-path
  only — never a BLOB, matching the existing photo/certificate
  convention), and `child_parents` (the child↔parent link table,
  replacing the `id_pere`/`id_maman`-on-`children` approach the request
  described). Both join tables use `ON DELETE CASCADE` foreign keys to
  `parents`/`children`; `child_parents` has `UNIQUE(child_id, parent_id,
  relation)`; indexes were added on `last_name` and every foreign-key
  column, mirroring the `children` table's own indexing pattern
  (`idx_children_last_name`, etc). No `AUTOINCREMENT` and no `DATETIME`
  column type were used, despite being requested that way — both were
  intentional deviations to match this project's actual existing
  convention (`INTEGER PRIMARY KEY` alone, `TEXT` timestamps per rule
  32), consistent with the request's own instruction to "follow the same
  quality and architecture used in the existing Children module."
  `relation` was left as unconstrained `TEXT` rather than a `CHECK`
  enum like `children.gender`/`children.status`, since the request
  called "Father"/"Mother"/"Guardian" *examples* rather than a closed
  list — a `CHECK` constraint is expensive to change later (SQLite
  requires a table rebuild), so this was deliberately left open for a
  future service layer to validate instead.
  **One real conflict was surfaced and resolved before implementing**:
  the request's field names (`nom`, `prenom`, `adresse`) are French,
  which directly contradicts `CLAUDE.md` rule 5 (marked permanent:
  English-only internal identifiers) and the existing `children` table's
  own `first_name`/`last_name` convention. Asked the user directly
  rather than guessing on a hard-to-reverse schema decision; they chose
  English (`first_name`, `last_name`, `address`, `secondary_phone`).
  Models were deliberately **not** created: checking the actual Children
  module's own history (`DEVELOPMENT_LOG.md`'s Step 3 vs. Step 4A
  entries) confirms `models/child.rs` was introduced together with the
  repository/service layer, not during the database-only step — the
  same precedent was followed here.
- **Prompt used**: "PHASE 9.1 — PARENTS DATABASE FOUNDATION" — a
  database-foundation-only request specifying the exact fields for
  `parents`, `parent_documents`, and `child_parents`, explicitly
  forbidding any repository/service/command/frontend code and any
  change to Children/Dashboard/PDF/existing migrations, and asking for
  the planned changes to be explained before implementing.
- **Result**: Completed. `cargo check` — clean. `cargo test` — 81 passed,
  0 failed (76 pre-existing + 5 new: schema creation, a check that
  inserting a child after migration 4 still works exactly as before,
  both join tables' foreign-key enforcement, and the `child_parents`
  duplicate-relation rejection). `npx tsc --noEmit` — clean (expected:
  no frontend file was touched). `npx vite build` — succeeded, producing
  byte-identical output to Step 8.2.2's build, confirming zero frontend
  drift. Verified via filesystem timestamps (`find -newer
  dashboard-page.tsx`) that only `migrations.rs` and the new `0004_*.sql`
  file changed — nothing under Children/Dashboard/PDF/forms or any
  existing migration was touched.
- **Files created**:
  `src-tauri/src/database/migrations/0004_create_parents_tables.sql`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (registered
  migration 4 in the `MIGRATIONS` array; added 5 tests).
- **Next step**: Step 9.2 — Parents backend layering (models +
  repository + service + commands), per `PROJECT_STATUS.md`. Frontend
  (Step 9.3-equivalent) comes after that. Stopped here as instructed —
  no repository, service, command, or frontend code was started.

## Step 9.2 — Parents Models Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.2
- **Description**: Three plain Rust structs, one per Step 9.1 table,
  mirroring `models/child.rs`'s exact conventions field-for-field: `Parent`
  (`src-tauri/src/models/parent.rs`), `ParentDocument`
  (`parent_document.rs`), `ChildParent` (`child_parent.rs`). Same derive
  set (`Debug, Clone, Serialize, Deserialize`), same `i64` for ids/foreign
  keys, same `Option<String>` for nullable columns, same `String` with an
  "RFC3339 UTC timestamp" doc comment for `created_at`/`updated_at`. A
  deliberate departure from `Child`'s pattern: `ChildParent.relation`
  stays a plain `String` rather than becoming a `Gender`/`ChildStatus`
  -style Rust enum with `ToSql`/`FromSql` impls, because the Step 9.1
  migration already decided (and documented, in `0004_create_parents_tables.sql`)
  not to constrain `relation` at the database level — the model follows
  that same decision instead of introducing a stricter Rust-side type the
  schema doesn't back up. All three structs carry `#[allow(dead_code)]`
  with a comment explaining nothing constructs them yet, the same pattern
  already used for `count_all_children`/`count_active_children` before
  Step 8.2.1 wired those up — keeps `cargo check` warning-free without
  building unused repository/service code ahead of schedule.
  `src-tauri/src/models/mod.rs` gained three `pub(crate) mod` lines
  (`child_parent`, `parent`, `parent_document`); `child.rs`, `dashboard.rs`,
  and `PagedResult` are byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.2 — PARENTS MODELS FOUNDATION" — a
  models-only request specifying the exact fields for `Parent`/
  `ParentDocument`/`ChildParent`, explicitly forbidding any repository/
  service/command/frontend code and any change to Children/Dashboard/
  PDF/existing migrations/frontend/UI components, and asking for the
  existing model organization and conventions to be analyzed before
  implementing.
- **Result**: Completed. `cargo check` — clean, no warnings (the
  `#[allow(dead_code)]` markers did their job). `cargo test` — 81 passed,
  0 failed, identical count to Step 9.1 (plain data structs have nothing
  to unit-test, the same reason `models/dashboard.rs` has no tests of its
  own). `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  producing byte-identical output to Step 9.1's build, confirming zero
  frontend drift. Verified via filesystem timestamps (`find -newer
  migrations.rs`) that only the 3 new model files and `models/mod.rs`
  changed — nothing under Children/Dashboard/PDF/forms, any migration, or
  the frontend was touched.
- **Files created**: `src-tauri/src/models/parent.rs`,
  `src-tauri/src/models/parent_document.rs`,
  `src-tauri/src/models/child_parent.rs`.
- **Files modified**: `src-tauri/src/models/mod.rs` (3 new `pub(crate)
  mod` registrations only).
- **Next step**: Step 9.3 — Parents repository + service + commands,
  following the `commands → services → repositories → database` layering
  already established for `children` (rule 35). Stopped here as
  instructed — no repository, service, command, or frontend code was
  started. Known Issues #1 (child card phone number vs. `CLAUDE.md` rule
  75) and #4 (activity feed has no edit/update type) remain open and
  independent of this step.

## Step 9.3.1 — Parent Repository Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.3.1
- **Description**: `src-tauri/src/repositories/parent_repository.rs`,
  built against the `parents` table only (per the request's explicit
  scope — `parent_documents`/`child_parents` repositories are still to
  come). Mirrors `child_repository.rs` field-for-field and idiom-for
  -idiom: same `SELECT_COLUMNS` constant, same private row-mapper
  function shape, same `NewX`/`UpdatedX`/`XListFilter` struct naming
  (`NewParent`, `UpdatedParent`, `ParentListFilter`), same
  `ALLOWED_SORT_COLUMNS` whitelist pattern (`resolve_sort_column`),
  `find_by_id`/`update_child`'s `Option<T>`-returns-`None`-on-unknown-id
  convention, and `list_children`'s exact pagination/search-with-escaped
  -LIKE/`(Vec<T>, i64 total)` shape for the new `list_parents`. Five
  functions total: `create_parent`, `get_parent_by_id`, `update_parent`,
  `delete_parent`, `list_parents`.
  **Two deliberate, documented departures, both explained inline**: (1)
  `delete_parent` is a genuine hard `DELETE`, unlike every Children-module
  entity (rule 38: archived, never hard deleted) — because `parents` (as
  designed in Step 9.1) has no `status`/lifecycle column to archive into,
  and this step explicitly asked for a delete function; relies on the
  `ON DELETE CASCADE` foreign keys already set up in migration 0004
  (`parent_documents.parent_id`, `child_parents.parent_id`) rather than
  manually pre-deleting dependent rows — "respect existing constraints,
  don't bypass foreign keys" is satisfied by letting SQLite's own FK
  enforcement do that work. Flagged as new Known Issue #5 in
  `PROJECT_STATUS.md` since it's a real, if justified, inconsistency with
  a permanent rule. (2) `escape_like` (the `LIKE`-pattern-escaping helper)
  is duplicated rather than shared with `child_repository.rs`, because
  that function is private there and `child_repository.rs` was explicitly
  off-limits to modify this step — noted inline as a small, intentional
  duplication a future cleanup could hoist into a shared module.
  `resolve_sort_direction` was *not* duplicated: `child_repository`'s
  version is already `pub(crate)` and entity-agnostic (parses "asc"/"desc"
  strings, nothing children-specific), so a future service layer can
  import and reuse it directly instead. The whole file carries a
  module-level `#![allow(dead_code)]` (with an explanatory doc comment)
  since nothing outside its own tests calls it yet — same situation
  `count_all_children`/`count_active_children` were in before Step 8.2.1.
  `repositories/mod.rs` gained one `pub(crate) mod parent_repository;`
  line; `child_repository.rs` is byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.3.1 — PARENT REPOSITORY FOUNDATION" — a
  repository-only request for the `parents` table specifically (not
  `parent_documents`/`child_parents`), listing 5 required functions
  (`create_parent`, `get_parent_by_id`, `list_parents`, `update_parent`,
  `delete_parent`), explicitly forbidding any service/command/API/
  frontend code and any change to Children repository/service/commands/
  CRUD/forms/profile, Dashboard, PDF generation, or existing migrations,
  and asking for the existing repository organization and conventions to
  be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean after adding
  `#![allow(dead_code)]` (without it: 13 expected "never used" warnings,
  one per new item, since nothing outside tests calls this file yet).
  `cargo test` — 93 passed, 0 failed (81 pre-existing + 12 new: insert/
  fetch/update/delete happy paths, unknown-id handling for get/update/
  delete, pagination, search, the sort whitelist, and a dedicated test
  confirming `delete_parent` correctly cascades to both
  `parent_documents` and `child_parents` via their `ON DELETE CASCADE`
  foreign keys). `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  byte-identical output to Step 9.2's build, confirming zero frontend
  drift. Verified via filesystem timestamps (`find -newer
  models/mod.rs`) that only `parent_repository.rs` (new) and
  `repositories/mod.rs` (registration only) changed — nothing under
  Children/Dashboard/PDF/forms, any migration, any model file, or the
  frontend was touched.
- **Files created**: `src-tauri/src/repositories/parent_repository.rs`.
- **Files modified**: `src-tauri/src/repositories/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: Step 9.3.2 — Parent service + commands, built on this
  repository, plus the still-pending `parent_documents`/`child_parents`
  repositories (this step's scope was `parents` only). Stopped here as
  instructed — no service, command, or frontend code was started. Known
  Issues #1 (child card phone number vs. rule 75), #4 (activity feed has
  no edit/update type), and the new #5 (`delete_parent` hard-deletes,
  unlike Children) remain open and independent of this step, though #5 is
  worth a deliberate decision before a command exposes it to the UI.

## Step 9.3.2 — Parent Documents Repository Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.3.2
- **Numbering correction**: the previous entry's "Next step" guessed
  "Step 9.3.2" would be parent service + commands — that guess is
  superseded. The user's actual Step 9.3.2 request was this one instead
  (the `parent_documents` repository). Parent service + commands is still
  upcoming, just not under that number; `PROJECT_STATUS.md` has been
  updated to stop pre-numbering steps the user hasn't assigned yet.
- **Description**: `src-tauri/src/repositories/parent_document_repository.rs`,
  built against the `parent_documents` table only (per the request's
  explicit scope — `child_parents` repository is still to come). Mirrors
  `parent_repository.rs`/`child_repository.rs` idiom-for-idiom: same
  `SELECT_COLUMNS` constant, same private row-mapper shape, a
  `NewParentDocument` struct following the `NewParent`/`NewChild` naming
  pattern, `Option<T>`-returns-`None`-on-unknown-id convention for
  `get_document_by_id` (matching `get_parent_by_id`/`find_by_id`). Four
  functions total: `create_parent_document`, `get_document_by_id`,
  `get_parent_documents`, `delete_parent_document`.
  **Two deliberate, documented choices, both explained inline**: (1)
  `get_parent_documents` is intentionally *not* paginated, unlike
  `list_children`/`list_parents` — a single parent's document count is
  inherently small, so `LIMIT`/`OFFSET` would be complexity nothing
  needs yet ("keep functions simple" from this step's own instructions).
  (2) `delete_parent_document` only removes the database row — it never
  touches the file at `file_path` on disk. That's deliberate layering,
  not an oversight: file lifecycle (like `certificate_service.rs`
  already does for medical certificates) belongs in a future
  `parent_document_service`, never in a repository, which this project's
  `commands → services → repositories → database` rule (35) restricts to
  SQL only. Unlike Step 9.3.1's `delete_parent`, this delete does **not**
  create a rule-38 tension worth flagging: a document isn't a "future
  entity with a lifecycle" the way a parent or child is — it's an
  attachment, so no new Known Issue was added for it.
  One implementation snag surfaced and fixed during `cargo check`:
  `get_parent_documents`'s original one-expression return (`statement
  .query_map(...)?.collect(...)`) failed to borrow-check (E0597 — the
  prepared `Statement` doesn't outlive the returned `MappedRows`
  iterator's temporary in that shape) even though `list_children`/
  `list_parents` use an apparently similar pattern; the fix was binding
  the collected `Vec` to a local variable before returning it, which
  `list_children`/`list_parents` already do (they return a tuple built
  from a named `items` variable, not a bare tail expression) — so this
  wasn't actually a new pattern, just a closer, correct copy of the
  existing one.
  `repositories/mod.rs` gained one `pub(crate) mod
  parent_document_repository;` line; `parent_repository.rs` (explicitly
  off-limits this step) and `child_repository.rs` are both byte-for-byte
  unchanged.
- **Prompt used**: "PHASE 9.3.2 — PARENT DOCUMENTS REPOSITORY FOUNDATION"
  — a repository-only request for the `parent_documents` table
  specifically, listing 4 required functions
  (`create_parent_document`, `get_parent_documents`,
  `get_document_by_id`, `delete_parent_document`), explicitly forbidding
  any service/command/API/frontend code and any change to Children
  repository/service/commands/CRUD, the existing `parent_repository.rs`,
  Dashboard, PDF generation, or existing migrations, and asking for the
  existing repository organization and conventions (both
  `parent_repository.rs` and `child_repository.rs`) to be analyzed
  before implementing.
- **Result**: Completed. `cargo check` — one E0597 borrow-checker error
  hit and fixed during implementation (see above), clean afterward.
  `cargo test` — 101 passed, 0 failed (93 pre-existing + 8 new: insert/
  fetch happy paths, unknown-id handling for `get_document_by_id`, a
  test confirming `get_parent_documents` returns only the requested
  parent's documents and not another parent's, an empty-list case,
  delete removing the correct row without disturbing a sibling document,
  and unknown-id handling for delete). `npx tsc --noEmit` — clean.
  `npx vite build` — succeeded, byte-identical output to Step 9.3.1's
  build, confirming zero frontend drift. Verified via filesystem
  timestamps (`find -newer parent_repository.rs`) that only the new file
  and `repositories/mod.rs` changed — `parent_repository.rs` itself has
  a strictly older timestamp than everything touched this step, directly
  confirming it was not modified; nothing under Children/Dashboard/PDF/
  forms, any migration, or the frontend was touched either.
- **Files created**:
  `src-tauri/src/repositories/parent_document_repository.rs`.
- **Files modified**: `src-tauri/src/repositories/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: `child_parent_repository.rs` (the one remaining
  Parents-module repository), then service + commands for the entities
  that now have repositories. Stopped here as instructed — no service,
  command, or frontend code was started. Known Issues #1, #4, and #5
  (see `PROJECT_STATUS.md`) remain open and independent of this step.

## Step 9.3.3 — Child-Parent Relationship Repository Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.3.3
- **Description**: `src-tauri/src/repositories/child_parent_repository.rs`,
  built against the `child_parents` table only — **this completes
  repository coverage for all three Parents-module tables**
  (`parents`, `parent_documents`, `child_parents`). Mirrors
  `parent_repository.rs`/`parent_document_repository.rs` idiom-for-idiom:
  same `SELECT_COLUMNS` constant, same private row-mapper shape, a
  `NewChildParent` struct following the `NewParent`/`NewParentDocument`
  naming pattern, unpaginated list functions (same reasoning as
  `get_parent_documents`: a child's parent count, or a parent's child
  count, is inherently small). Four functions total:
  `add_parent_to_child`, `get_child_parents`, `get_parent_children`,
  `remove_parent_from_child`.
  **Two things worth noting, both explained inline**: (1)
  `add_parent_to_child` never bypasses the `UNIQUE(child_id, parent_id,
  relation)` constraint from migration 0004 — no `INSERT OR IGNORE`/`OR
  REPLACE`, a duplicate triple surfaces as a plain `rusqlite::Error`,
  same as any other constraint violation elsewhere in this codebase, for
  a future service to translate into a friendly message. A dedicated test
  confirms the second identical insert is rejected. (2)
  `remove_parent_from_child` takes the `child_parents` row's own `id`
  (not a `child_id`/`parent_id` pair) — the design choice was between
  that and taking the two foreign keys directly; deleting by primary key
  was chosen to match `delete_parent`/`delete_parent_document`'s existing
  convention exactly, and is practical because `get_child_parents`/
  `get_parent_children` already return each link's `id` for a caller to
  use. The request's explicit safety requirement ("only remove the
  relationship record; do not delete Child, Parent, Parent documents")
  is inherently satisfied by construction, not just by care: this table's
  foreign keys only cascade *into* it (from a deleted `children`/
  `parents` row), never *out* of it, so a plain single-table `DELETE`
  here cannot structurally reach those other tables — verified directly
  with a test that creates a child, a parent, and a parent document,
  removes the link between them, and asserts all three still exist.
  `repositories/mod.rs` gained one `pub(crate) mod
  child_parent_repository;` line; `parent_repository.rs` and
  `parent_document_repository.rs` (both explicitly off-limits this step)
  are byte-for-byte unchanged, confirmed by both having strictly older
  timestamps than everything touched here.
- **Prompt used**: "PHASE 9.3.3 — CHILD PARENT RELATIONSHIP REPOSITORY
  FOUNDATION" — a repository-only request for the `child_parents` table
  specifically, listing 4 required functions (`add_parent_to_child`,
  `get_child_parents`, `get_parent_children`, `remove_parent_from_child`),
  explicitly forbidding any service/command/API/frontend code and any
  change to Children repository/service/commands/CRUD/forms/profile, the
  existing `parent_repository.rs`/`parent_document_repository.rs`,
  Dashboard, PDF generation, or existing migrations, explicitly requiring
  the `UNIQUE`/foreign-key constraints not be bypassed, and asking for
  the existing repository organization and conventions (all three
  existing repository files) to be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean on the first attempt (no
  borrow-checker surprise this time, having already learned the
  bind-before-return shape from Step 9.3.2). `cargo test` — 110 passed, 0
  failed (101 pre-existing + 9 new: insert happy path, duplicate-relation
  rejection, child-scoped and parent-scoped list isolation (each only
  returns that entity's own links) plus their empty-list cases, remove
  happy path and unknown-id handling, and the dedicated
  never-deletes-child-parent-or-documents safety test). `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, byte-identical output
  to Step 9.3.2's build, confirming zero frontend drift. Verified via
  filesystem timestamps (`find -newer parent_document_repository.rs`)
  that only the new file and `repositories/mod.rs` changed — both other
  Parents-module repositories, Children, Dashboard, PDF, forms, any
  migration, and the frontend were all untouched.
- **Files created**:
  `src-tauri/src/repositories/child_parent_repository.rs`.
- **Files modified**: `src-tauri/src/repositories/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: Repository coverage for the Parents module is now
  complete. Next up: `parent_service.rs`/`parent_document_service.rs`/
  `child_parent_service.rs` + their `*_commands.rs` files, built on the
  three repositories that now exist, following the `commands → services
  → repositories → database` layering (rule 35). Stopped here as
  instructed — no service, command, or frontend code was started. Known
  Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain open and
  independent of this step.

## Step 9.4.1 — Parent Service Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.4.1
- **Description**: `src-tauri/src/services/parent_service.rs`, built on
  top of `parent_repository.rs` (Step 9.3.1). Mirrors `child_service.rs`
  idiom-for-idiom: `CreateParentInput`/`UpdateParentInput`/
  `ListParentsInput` (`Deserialize`) input structs, a
  `ValidatedParentFields` struct + `validate_parent_fields` function
  mirroring `ValidatedChildFields`/`validate_common_fields`,
  `AppError::NotFound` for an unknown id (`get_parent_by_id`,
  `update_parent`), `AppError::Validation` for bad input, the same
  page/page-size/sort-whitelist defaulting shape in `list_parents` as
  `child_service::list_children`. Five functions total: `create_parent`,
  `get_parent_by_id`, `update_parent`, `delete_parent`, `list_parents`.
  **Validation choices, explained rather than assumed**: `phone` (now
  required, unlike `children.primary_phone` which is optional) and
  `secondary_phone` (optional) both reuse the *exact* character-set/length
  rules `child_service::validate_phone` already established — same
  `MAX_PHONE_LENGTH = 30`, same allowed characters. `email`/`address`/
  `profession` get the same free-text-with-a-length-cap treatment already
  used for `allergies`/`medical_notes` (`MAX_EMAIL_LENGTH = 254`,
  `MAX_ADDRESS_LENGTH = 500`, `MAX_PROFESSION_LENGTH = 200`) —
  deliberately **no** email-format regex or similar was invented, since
  no such validation pattern exists anywhere in this codebase yet to
  reuse, and this step's instructions were explicit about applying
  *existing* patterns only, not inventing new categories of validation.
  `delete_parent` adds no new delete behavior of its own: it is a thin
  translation of `parent_repository::delete_parent`'s existing `bool`
  result into this project's `AppError::NotFound` convention, the same
  translation `get_parent_by_id`/`update_parent` already do — the
  repository's hard-delete behavior (and its Step 9.3.1 rule-38
  departure) is unchanged.
  **Reuse vs. duplication, both deliberate and documented inline**: four
  small validation helpers (`require_non_empty`, `normalize_optional`,
  `validate_max_length`, `validate_phone`) are duplicated from
  `child_service.rs` rather than imported, because they are private
  there and `child_service.rs` was explicitly off-limits to modify this
  step — the same tradeoff already made for `escape_like` in the
  repository layer (Step 9.3.1). `resolve_sort_direction`, by contrast,
  *is* reused directly via `crate::repositories::child_repository::resolve_sort_direction`
  (already `pub(crate)` and entity-agnostic — parent_repository.rs
  deliberately never defined its own copy, exactly anticipating this).
  The whole file carries a module-level `#![allow(dead_code)]` (with an
  explanatory doc comment) since nothing outside its own tests calls it
  yet — same situation every repository was in before its own next
  layer existed. `services/mod.rs` gained one `pub(crate) mod
  parent_service;` line; `child_service.rs` and all three
  Parents-module repositories are byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.4.1 — PARENT SERVICE FOUNDATION" — a
  service-only request for the Parent entity specifically (not
  `ParentDocument`/`ChildParent`), listing 5 required functions
  (`create_parent`, `get_parent_by_id`, `list_parents`, `update_parent`,
  `delete_parent`), explicitly forbidding any command/API/frontend code
  and any change to Children service/repository, all three
  Parents-module repositories, Children CRUD/profile pages, Dashboard,
  PDF generation, or existing commands, explicitly saying not to add new
  delete behavior beyond what the repository already does, and asking
  for the existing service organization and conventions
  (`child_service.rs` specifically) to be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean after adding
  `#![allow(dead_code)]` (without it: 22 expected "never used" warnings,
  since nothing outside tests calls this file yet). `cargo test` — 129
  passed, 0 failed (110 pre-existing + 19 new: valid creation, each
  required-field rejection, phone/secondary-phone character-set and
  length rejection, email length rejection, all optional fields round
  -tripping correctly, unknown-id handling for get/update/delete, `
  update_parent` preserving `created_at`, pagination defaults,
  page-size/sort-field/sort-direction rejection, and search matching by
  name). `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  byte-identical output to Step 9.3.3's build, confirming zero frontend
  drift. Verified via filesystem timestamps that only
  `services/parent_service.rs` (new) and `services/mod.rs` (registration
  only) changed this step — `repositories/mod.rs` appeared in a naive
  `find -newer` pass but its exact mtime (18:25:42) predates this step's
  earliest edit (18:33:34) by 8 minutes, confirming it is a leftover
  from Step 9.3.3's own registration edit, not a change made here; all
  three repository files, `child_service.rs`, Children, Dashboard, PDF,
  forms, any migration, and the frontend were untouched.
- **Files created**: `src-tauri/src/services/parent_service.rs`.
- **Files modified**: `src-tauri/src/services/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: `parent_document_service.rs` and
  `child_parent_service.rs` (the two remaining Parents-module services),
  then `parent_commands.rs`/equivalents to expose all three over Tauri's
  IPC boundary. Stopped here as instructed — no Parent Document Service,
  Child Parent Service, command, or frontend code was started. Known
  Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain open and
  independent of this step.

## Step 9.4.2 — Parent Document Service Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.4.2
- **Description**: `src-tauri/src/services/parent_document_service.rs`,
  built on top of `parent_document_repository.rs` (Step 9.3.2). Mirrors
  `parent_service.rs`'s style: a `CreateParentDocumentInput`
  (`Deserialize`) input struct, `AppError::Validation` for bad input,
  duplicated (not imported) `require_non_empty`/`validate_max_length`
  helpers — private in both `parent_service.rs` and `child_service.rs`,
  both off-limits to modify this step, so this is the same documented
  tradeoff repeated a third time (after `escape_like` in the repository
  layer, then again when `parent_service.rs` first duplicated these two
  from `child_service.rs`). Four functions total:
  `create_parent_document`, `get_parent_documents`, `get_document_by_id`,
  `delete_parent_document`.
  **Validation choices, explained rather than assumed**: `document_type`
  and `file_path` both get the same required-field-plus-length-cap
  treatment as `parent_service.rs`'s free-text fields
  (`MAX_DOCUMENT_TYPE_LENGTH = 100`, `MAX_FILE_PATH_LENGTH = 500`) — no
  path-shape or traversal validation was added for `file_path`, since
  this function's spec takes it as an already-resolved value (not a
  frontend-picked *source* path needing that kind of check, the way
  `certificate_service.rs` handles an actual file copy — that concern is
  explicitly deferred, per this step's own "file deletion behavior will
  be decided later" framing extended by analogy to creation too).
  `parent_id` is not pre-checked for existence: an unknown one is
  rejected by the `parent_documents.parent_id` foreign key at the
  database level and surfaces as `AppError::Database`, the same way a
  duplicate `registration_number` is handled in
  `child_service::create_child` — no new referential-integrity-checking
  pattern was invented for this step.
  **One deliberate, spec-driven difference from `parent_service.rs`,
  called out explicitly rather than silently made consistent**: this
  step's instructions say `get_document_by_id` should return
  "ParentDocument **or None**" — different wording from the previous
  step's `get_parent_by_id` spec ("Parent according to project
  convention," with no "or None"), which was built as
  `AppError::NotFound`-raising. Read literally, that's a real difference
  in the two functions' intended contracts, not an oversight, so
  `get_document_by_id` here returns `Result<Option<ParentDocument>,
  AppError>` directly (`Ok(None)` for an unknown id), while
  `delete_parent_document` still uses the NotFound-translating
  convention (nothing in its spec suggested otherwise, and it mirrors
  `parent_service::delete_parent` exactly). One implementation detail
  worth noting: two tests originally used `assert_eq!(..., None)`, which
  would have needed `PartialEq` on `ParentDocument` — rather than add
  that derive to a model this step wasn't asked to touch, both tests were
  rewritten as `assert!(...is_none())`, keeping `models/parent_document.rs`
  completely untouched.
  `services/mod.rs` gained one `pub(crate) mod
  parent_document_service;` line; `parent_service.rs`, `child_service.rs`,
  and all three repositories are byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.4.2 — PARENT DOCUMENT SERVICE FOUNDATION" —
  a service-only request for the `ParentDocument` entity specifically
  (not `ChildParent`), listing 4 required functions
  (`create_parent_document`, `get_parent_documents`,
  `get_document_by_id`, `delete_parent_document`), explicitly forbidding
  any command/API/frontend code and any change to Parent service, all
  three repositories, Children service/repository/CRUD/profile pages,
  Dashboard, PDF generation, or existing commands, explicitly saying not
  to add file-system deletion logic, and asking for the existing service
  organization (`parent_service.rs` and `child_service.rs` specifically)
  to be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean on the first attempt (the
  `#![allow(dead_code)]` module doc comment was included from the start,
  having learned from Step 9.4.1 that a new, not-yet-wired-up
  service/repository file always needs one). `cargo test` — 140 passed,
  0 failed (129 pre-existing + 11 new: valid creation, empty/over-length
  rejection for both `document_type` and `file_path`, parent-scoped list
  isolation plus its empty case, unknown-id handling for
  `get_document_by_id` returning `None` (not an error), fetching the
  inserted row back, delete removing the row, and unknown-id handling for
  delete raising `NotFound`). `npx tsc --noEmit` — clean. `npx vite
  build` — succeeded, byte-identical output to Step 9.4.1's build,
  confirming zero frontend drift. Verified via exact filesystem
  timestamps (not just a naive `find -newer`, which produced misleading
  noise in Step 9.4.1's report) that `parent_service.rs`,
  `child_service.rs`, and all three repository files kept their
  pre-existing mtimes, strictly older than this step's two edits;
  Children, Dashboard, PDF, forms, any migration, and the frontend were
  untouched.
- **Files created**: `src-tauri/src/services/parent_document_service.rs`.
- **Files modified**: `src-tauri/src/services/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: `child_parent_service.rs` (the one remaining
  Parents-module service), then `parent_commands.rs`/equivalents to
  expose all three over Tauri's IPC boundary. Stopped here as
  instructed — no Child Parent Service, command, or frontend code was
  started. Known Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain
  open and independent of this step.

## Step 9.4.3 — Child-Parent Relationship Service Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.4.3
- **Description**: `src-tauri/src/services/child_parent_service.rs`,
  built on top of `child_parent_repository.rs` (Step 9.3.3) — **this
  completes service coverage for all three Parents-module entities**
  (`Parent`, `ParentDocument`, `ChildParent`). Mirrors
  `parent_document_service.rs`'s style exactly: an `AddParentToChildInput`
  (`Deserialize`) input struct, duplicated (not imported)
  `require_non_empty`/`validate_max_length` helpers — private in all
  three sibling files, all off-limits to modify this step, so this is
  the fourth repetition of that same documented tradeoff. Four functions
  total: `add_parent_to_child`, `get_child_parents`,
  `get_parent_children`, `remove_parent_from_child`.
  **Validation and reuse choices, explained rather than assumed**:
  `relation` gets the same required-field-plus-length-cap treatment as
  `document_type` in `parent_document_service.rs`
  (`MAX_RELATION_LENGTH = 50`), deliberately not a closed enum — this
  directly follows through on `child_parent_repository.rs`'s own Step
  9.3.3 doc comment, which already decided "Father"/"Mother"/"Guardian"
  were examples, not a closed list, precisely so a future layer like
  this one wouldn't lock it down without a real spec for the full set.
  Neither `child_id` nor `parent_id` is pre-checked for existence, and
  the `UNIQUE(child_id, parent_id, relation)` constraint is left to
  surface as `AppError::Database` via the ordinary `?` conversion — the
  exact same unchecked-foreign-key precedent `parent_document_service.rs`
  established for `parent_id` one step earlier, applied here to two
  foreign keys instead of one. `remove_parent_from_child` uses the
  NotFound-translating convention (`parent_service::delete_parent`/
  `parent_document_service::delete_parent_document`'s pattern) since
  nothing in its spec suggested the `get_document_by_id`-style "or None"
  alternative. Per the request's explicit safety requirement ("never
  delete Child, Parent, or Parent documents — only remove the
  child_parents record"), a dedicated test creates a child, a parent, and
  links them, removes the link, and asserts both the child and the
  parent still exist — the same structural guarantee already verified
  one layer down in `child_parent_repository.rs`'s own test, checked
  again here at the service boundary.
  `services/mod.rs` gained one `pub(crate) mod child_parent_service;`
  line; `parent_service.rs`, `parent_document_service.rs`,
  `child_service.rs`, and all three repositories are byte-for-byte
  unchanged.
- **Prompt used**: "PHASE 9.4.3 — CHILD PARENT RELATIONSHIP SERVICE
  FOUNDATION" — a service-only request for child-parent relationships
  specifically, listing 4 required functions (`add_parent_to_child`,
  `get_child_parents`, `get_parent_children`,
  `remove_parent_from_child`), explicitly forbidding any command/API/
  frontend/UI code and any change to Parent service, Parent Document
  service, all three repositories, Children service/repository/commands/
  CRUD/profile pages, Dashboard, PDF generation, or existing commands,
  and asking for the existing service organization
  (`parent_service.rs`/`parent_document_service.rs`/`child_service.rs`
  plus `child_parent_repository.rs`) to be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean on the first attempt.
  `cargo test` — 151 passed, 0 failed (140 pre-existing + 11 new: valid
  link creation, empty/over-length `relation` rejection, duplicate
  -triple rejection, child-scoped and parent-scoped list isolation plus
  their empty-list cases, remove happy path and unknown-id handling, and
  the dedicated never-deletes-child-or-parent safety test). `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, byte-identical output
  to Step 9.4.2's build, confirming zero frontend drift. Verified via
  exact filesystem timestamps (not a naive `find -newer`, learning from
  Step 9.4.1's misleading first pass) that `parent_service.rs`,
  `parent_document_service.rs`, `child_service.rs`, and all three
  repository files kept their pre-existing mtimes, strictly older than
  this step's two edits; Children, Dashboard, PDF, forms, any migration,
  and the frontend were untouched.
- **Files created**: `src-tauri/src/services/child_parent_service.rs`.
- **Files modified**: `src-tauri/src/services/mod.rs` (1 new
  `pub(crate) mod` registration only).
- **Next step**: **Service coverage for the Parents module is now
  complete.** Next up: `parent_commands.rs` (and the equivalents for
  `ParentDocument`/`ChildParent`) to expose all three services over
  Tauri's IPC boundary, following `child_commands.rs`'s pattern, then
  registration in `lib.rs`. Stopped here as instructed — no command or
  frontend/UI code was started. Known Issues #1, #4, and #5 (see
  `PROJECT_STATUS.md`) remain open and independent of this step.

## Step 9.5.1 — Parent Commands Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.5.1
- **Description**: `src-tauri/src/commands/parent_commands.rs`, built on
  top of `parent_service.rs` (Step 9.4.1) — the `Parent` entity is now
  reachable from the frontend over Tauri's IPC boundary, the first time
  any Parents-module entity has crossed it. Mirrors `child_commands.rs`
  exactly: each command locks the connection, delegates straight to one
  `parent_service` function, and returns its `Result<T, AppError>`
  unchanged — no SQL, no repository calls, no business logic in this
  file, matching rule 35's layering precisely. Five commands total:
  `create_parent_command`, `get_parent_by_id_command`,
  `list_parents_command`, `update_parent_command`,
  `delete_parent_command`.
  **Two choices worth explaining rather than assuming**: (1) this file
  reuses `child_commands::lock_connection` directly instead of
  duplicating it — unlike every other small helper duplicated across
  this phase (`escape_like`, `require_non_empty`, etc.), `lock_connection`
  is `pub(crate)` specifically *because* its own doc comment says so
  ("so `photo_commands`/`certificate_commands` ... can reuse it instead
  of duplicating it"), and every other command module already does
  exactly this (`photo_`, `certificate_`, `pdf_`, `dashboard_commands.rs`)
  — so this is following the established pattern, not creating a new
  one, and does not modify `child_commands.rs` in any way. (2) all 5
  function names carry an explicit `_command` suffix
  (`create_parent_command`, not `create_parent`) — a real difference from
  `child_commands.rs`'s plain names, but this step's own spec named
  every function that way explicitly (`## 1. create_parent_command`,
  etc.), so it was followed literally rather than silently normalized to
  match the older file's naming. This means the Tauri command name a
  future frontend will `invoke()` is `create_parent_command`, not
  `create_parent`. `create_parent_command`/`get_parent_by_id_command`
  take `&Connection` (not `&mut`) since `parent_service::create_parent`
  needs no transaction, unlike `child_service::create_child` — copied the
  actual required signature rather than blindly mirroring `child_commands
  ::create_child`'s `mut`.
  `commands/mod.rs` gained one `pub(crate) mod parent_commands;` line
  (alphabetically between `dashboard_commands` and `pdf_commands`);
  `lib.rs`'s `invoke_handler!` gained the 5 new commands right after
  `commands::dashboard_commands::get_dashboard_stats`.
  `child_commands.rs` and every Parents-module service/repository are
  byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.5.1 — PARENT COMMANDS FOUNDATION" — a
  commands-only request for the Parent entity specifically, listing 5
  required commands by exact name
  (`create_parent_command`/`get_parent_by_id_command`/
  `list_parents_command`/`update_parent_command`/
  `delete_parent_command`), explicitly forbidding any frontend API/hook/
  component/page/UI code and any change to Children commands/service,
  all three Parents-module services, Parent repositories, Children CRUD/
  profile pages, Dashboard, or PDF generation, explicitly saying not to
  add new deletion behavior, and asking for `child_commands.rs` and the
  existing command-registration pattern to be analyzed before
  implementing.
- **Result**: Completed. `cargo check` — clean, and (unlike every
  repository/service file before it) with **no** `#![allow(dead_code)]`
  needed: registering the 5 commands in `lib.rs`'s `invoke_handler!` is
  what makes Rust consider them "used." `cargo test` — 151 passed, 0
  failed, identical count to Step 9.4.3 — commands have no dedicated
  tests of their own in this codebase's convention (neither does
  `child_commands.rs`); their logic is exercised by the service/
  repository tests beneath them. `npx tsc --noEmit` — clean. `npx vite
  build` — succeeded, byte-identical output to Step 9.4.3's build,
  confirming zero frontend drift. Verified via exact filesystem
  timestamps (learning from Step 9.4.1/9.4.3's experience that a naive
  `find -newer` against a stale reference produces false positives on
  files edited seconds after the reference by the *previous* step) that
  `parent_service.rs`, `parent_document_service.rs`,
  `child_parent_service.rs`, `child_service.rs`, `child_commands.rs`,
  every other command file, and all three repositories kept their
  pre-existing mtimes, strictly older than this step's three edits
  (`commands/mod.rs`, `commands/parent_commands.rs`, `lib.rs`, all at
  23:01); Children, Dashboard, PDF, forms, any migration, and the
  frontend were untouched.
- **Files created**: `src-tauri/src/commands/parent_commands.rs`.
- **Files modified**: `src-tauri/src/commands/mod.rs` (1 new
  `pub(crate) mod` registration), `src-tauri/src/lib.rs` (5 new entries
  in `invoke_handler!`).
- **Next step**: `parent_document_commands.rs` and
  `child_parent_commands.rs` (the two remaining Parents-module command
  files), then the frontend (`src/features/parents/**`) once all backend
  commands exist. Stopped here as instructed — no Parent Document
  Commands, Child Parent Commands, or frontend code was started. Known
  Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain open and
  independent of this step.

## Step 9.5.2 — Parent Document Commands Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.5.2
- **Description**: `src-tauri/src/commands/parent_document_commands.rs`,
  built on top of `parent_document_service.rs` (Step 9.4.2) — the
  `ParentDocument` entity is now reachable from the frontend over
  Tauri's IPC boundary. Mirrors `parent_commands.rs`'s shape exactly:
  each command locks the connection (reusing
  `child_commands::lock_connection`, not duplicating it — same
  established pattern `parent_commands.rs` already used) and delegates
  straight to one `parent_document_service` function. Four commands
  total: `create_parent_document_command`,
  `get_parent_documents_command`, `get_parent_document_by_id_command`,
  `delete_parent_document_command`.
  **One thing carried through deliberately, not re-decided**:
  `get_parent_document_by_id_command` returns
  `Result<Option<ParentDocument>, AppError>`, a direct pass-through of
  `parent_document_service::get_document_by_id`'s own contract — that
  service function was built in Step 9.4.2 specifically *not* to raise
  `NotFound` (its own spec said "or None," unlike the sibling
  `get_parent_by_id`), so this command simply inherits that behavior
  rather than introducing a fresh translation decision at the command
  layer. `delete_parent_document_command` touches no filesystem
  whatsoever, exactly as instructed — it is a single `lock_connection` +
  service call, and the service beneath it already only removes the
  database row.
  `commands/mod.rs` gained one `pub(crate) mod
  parent_document_commands;` line (alphabetically between
  `parent_commands` and `pdf_commands`); `lib.rs`'s `invoke_handler!`
  gained the 4 new commands right after the 5 `parent_commands.rs`
  entries. `parent_commands.rs`, `child_commands.rs`, every other
  existing command file, all three Parents-module services, and
  `child_service.rs` are byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.5.2 — PARENT DOCUMENT COMMANDS FOUNDATION" —
  a commands-only request for parent documents specifically, listing 4
  required commands by exact name
  (`create_parent_document_command`/`get_parent_documents_command`/
  `get_parent_document_by_id_command`/`delete_parent_document_command`),
  explicitly forbidding any frontend API/hook/component/page/UI code
  and any change to Parent commands, all three Parents-module services,
  both Parent repositories, Children commands/service/CRUD/profile
  pages, Dashboard, or PDF generation, explicitly saying not to delete
  files from the filesystem, and asking for `parent_commands.rs`/
  `child_commands.rs`/`ParentDocumentService` to be analyzed before
  implementing.
- **Result**: Completed. `cargo check` — clean, no `#![allow(dead_code)]`
  needed (same as `parent_commands.rs`: registering in `lib.rs` makes
  them "used"). `cargo test` — 151 passed, 0 failed, identical count to
  Step 9.5.1 — commands have no dedicated tests of their own in this
  codebase's convention. `npx tsc --noEmit` — clean. `npx vite build` —
  succeeded, byte-identical output to Step 9.5.1's build, confirming
  zero frontend drift. Verified scope with an absolute timestamp cutoff
  (`find -newermt "2026-09-18 23:01:26"`, the exact second after Step
  9.5.1's last code edit) rather than a relative `-newer <file>` check,
  since `lib.rs` — a natural reference candidate — was itself edited
  again in this step and could no longer serve as its own "before"
  baseline; confirmed only `commands/mod.rs`,
  `commands/parent_document_commands.rs`, and `lib.rs` changed as code,
  alongside the two documentation files. Children, Dashboard, PDF,
  Parent Commands, all three services, and all three repositories were
  untouched.
- **Files created**:
  `src-tauri/src/commands/parent_document_commands.rs`.
- **Files modified**: `src-tauri/src/commands/mod.rs` (1 new
  `pub(crate) mod` registration), `src-tauri/src/lib.rs` (4 new entries
  in `invoke_handler!`).
- **Next step**: `child_parent_commands.rs` (the one remaining
  Parents-module command file), then the frontend
  (`src/features/parents/**`) once all backend commands exist. Stopped
  here as instructed — no Child Parent Commands or frontend/UI code was
  started. Known Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain
  open and independent of this step.

## Step 9.5.3 — Child-Parent Relationship Commands Foundation

- **Date**: 2026-09-18
- **Phase / Step**: Phase 9 / Step 9.5.3
- **Description**: `src-tauri/src/commands/child_parent_commands.rs`,
  built on top of `child_parent_service.rs` (Step 9.4.3) — **this
  completes command coverage for all three Parents-module entities**
  (`Parent`, `ParentDocument`, `ChildParent`), and with it, **the entire
  Parents-module backend** (database → models → repositories → services
  → commands) is now complete. Mirrors `parent_commands.rs`/
  `parent_document_commands.rs`'s shape exactly: each command locks the
  connection (reusing `child_commands::lock_connection`, the same
  established pattern all three Parents-module command files now share)
  and delegates straight to one `child_parent_service` function. Four
  commands total: `add_parent_to_child_command`,
  `get_child_parents_command`, `get_parent_children_command`,
  `remove_parent_from_child_command`.
  `remove_parent_from_child_command` adds nothing beyond the thin
  `lock_connection` + service call — the guarantee that it structurally
  cannot delete the child, the parent, or the parent's documents was
  already established at the repository layer (Step 9.3.3, with its own
  test) and re-verified at the service layer (Step 9.4.3, with its own
  test); there is no new code path in this command that could break that
  guarantee, so it wasn't re-tested a third time here — consistent with
  this codebase's pattern of commands having no dedicated tests of their
  own, since they add no logic beyond what's already covered one layer
  down.
  `commands/mod.rs` gained one `pub(crate) mod child_parent_commands;`
  line (alphabetically between `child_commands` and `dashboard_commands`);
  `lib.rs`'s `invoke_handler!` gained the 4 new commands right after the
  4 `parent_document_commands.rs` entries. `parent_commands.rs`,
  `parent_document_commands.rs`, `child_commands.rs`, every other
  existing command file, all three Parents-module services, and
  `child_service.rs` are byte-for-byte unchanged.
- **Prompt used**: "PHASE 9.5.3 — CHILD PARENT RELATIONSHIP COMMANDS
  FOUNDATION" — a commands-only request for child-parent relationships
  specifically, listing 4 required commands by exact name
  (`add_parent_to_child_command`/`get_child_parents_command`/
  `get_parent_children_command`/`remove_parent_from_child_command`),
  explicitly forbidding any frontend/API/UI code and any change to
  Parent commands, Parent Document commands, all three Parents-module
  services, Parent repositories, Children commands/service/CRUD/profile
  pages, Dashboard, or PDF generation, and asking for
  `parent_commands.rs`/`parent_document_commands.rs`/`child_commands.rs`/
  `ChildParentService` to be analyzed before implementing.
- **Result**: Completed. `cargo check` — clean, no `#![allow(dead_code)]`
  needed (same as its two siblings). `cargo test` — 151 passed, 0
  failed, identical count to Step 9.5.2. `npx tsc --noEmit` — clean.
  `npx vite build` — succeeded, byte-identical output to Step 9.5.2's
  build, confirming zero frontend drift. Verified scope with an absolute
  timestamp cutoff (`find -newermt "2026-09-18 23:37:22"`, the exact
  second after Step 9.5.2's last code edit, `parent_document_commands.rs`)
  rather than a relative `-newer <file>` check, since `lib.rs` — the
  natural reference candidate — was itself edited again in this step;
  confirmed only `commands/mod.rs`, `commands/child_parent_commands.rs`,
  and `lib.rs` changed as code, alongside the two documentation files.
  Children, Dashboard, PDF, Parent Commands, Parent Document Commands,
  all three services, and all three repositories were untouched.
- **Files created**: `src-tauri/src/commands/child_parent_commands.rs`.
- **Files modified**: `src-tauri/src/commands/mod.rs` (1 new
  `pub(crate) mod` registration), `src-tauri/src/lib.rs` (4 new entries
  in `invoke_handler!`).
- **Next step**: **The entire Parents-module backend is now complete.**
  Next up: the frontend — `src/features/parents/**` (api/types/hooks/
  components/pages), following the exact phased approach already used
  for Children (a centralized `parents-api.ts` first, then forms/pages
  built on top). Stopped here as instructed — no frontend/API/UI code
  was started. Known Issues #1, #4, and #5 (see `PROJECT_STATUS.md`)
  remain open and independent of this step.

## Step 9.6.1 — Parents Frontend API Foundation

- **Date**: 2026-09-19
- **Phase / Step**: Phase 9 / Step 9.6.1
- **Description**: The first frontend code for the Parents module —
  `src/features/parents/types/parent.ts` and
  `src/features/parents/api/parents-api.ts`, built on top of the 5
  `Parent` commands from Step 9.5.1. Mirrors `types/child.ts`/
  `children-api.ts` field-for-field and idiom-for-idiom: the same
  snake_case-field-names-on-purpose convention (no
  `#[serde(rename_all)]` on the Rust side, so JSON keeps Rust's own
  names), the same `PagedResult<T>`/`*ApiError`/`Create*Input`/
  `Update*Input` naming, and the same thin-`invoke()`-wrapper shape for
  every API function (`createParent`, `getParentById`, `listParents`,
  `updateParent`, `deleteParent` — no business logic, no React, nothing
  beyond one `invoke()` call each).
  **One thing verified rather than assumed**: `get_parent_by_id_command`
  takes a Rust parameter named `parent_id` (multi-word, snake_case);
  Tauri auto-converts a JS `invoke()` call's camelCase argument keys to
  match, and this project already relies on that (`children-api.ts`'s
  `importChildPhoto` calls `import_child_photo`'s `child_id`/
  `source_path` params as `{ childId, sourcePath }`) — confirmed by
  reading `photo_commands.rs`'s actual signature before writing
  `getParentById`, rather than guessing the argument key name would
  work. `updateParent`/`deleteParent`, whose Rust commands take a
  single-word `id: i64`, need no such conversion.
  **One deliberate non-reuse, explained rather than silently
  duplicated**: `SortDirection` (`"asc" | "desc"`) is redefined locally
  in `types/parent.ts` as a 1-line type alias, rather than imported from
  `@/features/children/types/child`, even though the two are identical
  and importing would have been technically possible. `features/parents`
  stays self-contained the same way `features/children` already is,
  consistent with rule 42's `src/features/<feature>/{api,...}` shape
  implying each feature owns its own types rather than reaching into a
  sibling feature for something this small.
  No hook, component, page, route, or sidebar entry was created — the
  Parents module remains completely unreachable from the running app;
  this step only lays the typed IPC groundwork a future hook will sit on
  top of.
- **Prompt used**: "PHASE 9.6.1 — PARENTS FRONTEND API FOUNDATION" — a
  frontend API/types-only request for the `Parent` entity specifically,
  listing 5 required functions (`createParent`, `getParentById`,
  `listParents`, `updateParent`, `deleteParent`) each mapped to one of
  the 5 existing `*_command` Tauri commands, explicitly forbidding any
  page/component/form/route/sidebar/UI code and any change to existing
  pages, Dashboard, the Children feature, existing hooks/UI components/
  the design system, or any backend/database file, and asking for the
  Children feature's existing structure and conventions to be analyzed
  before implementing.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.5.3, confirming zero backend impact (expected: no
  Rust file was touched). `npx tsc --noEmit` — clean. `npx vite build`
  — succeeded, byte-identical bundle size to Step 9.5.3's build (2478
  modules, same output sizes) — confirms the new files are inert dead
  code from the bundler's perspective, correctly unreferenced by
  anything yet, since no hook/component/page was created to import
  them. Verified via `find src -newer dashboard-page.tsx` that only the
  2 new files under `src/features/parents/` were touched — nothing under
  `src/features/children/`, `src/pages/`, `src/components/`, or any
  other existing frontend file changed.
- **Files created**: `src/features/parents/types/parent.ts`,
  `src/features/parents/api/parents-api.ts`.
- **Files modified**: none.
- **Next step**: A `use-parents-list.ts`/`use-parent.ts`-style hook pair
  (mirroring `use-children-list.ts`/`use-child.ts`), then frontend
  API/types modules for `ParentDocument`/`ChildParent`, then components/
  forms/pages/routes/sidebar entry for the Parents module — the same
  phased build order already used for Children. Stopped here as
  instructed — no hook, page, component, or UI code was started. Known
  Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain open and
  independent of this step.

## Step 9.6.2 — Parents Frontend Hooks Foundation

- **Date**: 2026-09-19
- **Phase / Step**: Phase 9 / Step 9.6.2
- **Description**: `src/features/parents/hooks/` with 5 hooks, built on
  `parents-api.ts` (Step 9.6.1). First confirmed this project has no
  React Query (or any data-fetching library) anywhere — every existing
  hook (`use-children-list.ts`, `use-child.ts`, `use-dashboard-stats.ts`,
  `use-recent-registrations.ts`) is hand-rolled with `useState`/
  `useEffect`/`useRef` and a race-safe `requestId` guard — so all 5 new
  hooks follow that exact shape rather than introducing a library or
  pattern this project doesn't use.
  `useParents` mirrors `useChildrenList` field-for-field. `useParent`
  mirrors `useChild`'s race-safe/`NotFound`-aware pattern, plus one
  genuinely new piece this step's own spec asked for and no Children
  hook has a precedent for: `useParent(id: number | null)` skips the
  fetch entirely when `id` is `null` ("enabled only when id exists") —
  designed as a minimal extension of the existing race-safe pattern (a
  null-guard at the top of the effect), not a new state-management
  paradigm.
  `useCreateParent`/`useUpdateParent`/`useDeleteParent` are a genuinely
  new shape for this project: **Children has no mutation-hook precedent
  at all** — its forms call `children-api.ts` directly with local
  `submitting` state (rule 53), never through a hook. Since this step
  explicitly required mutation hooks, they were designed fresh but
  conservatively, choosing the smallest shape that satisfies "mutation
  pattern, success handling, error handling" without inventing UI
  behavior: each exposes `{ <action>, loading, error, success }`, where
  `<action>` is an async function performing the API call, `success`
  flips to `true` only after it resolves, and the caught error is both
  captured in `error` *and* re-thrown, so a calling component can
  `await`/`catch` it directly (e.g. to decide whether to stay on a form)
  while the hook's own state stays available for display. None of the
  three contains navigation, a toast call, or any other UI logic —
  that stays the future form/page's responsibility, keeping the hooks
  reusable as instructed.
  Every one of the 5 hooks duplicates a small local `toErrorMessage`
  function rather than importing a shared one from a new `lib/` file —
  this is not a shortcut but a direct repeat of this same project's own
  precedent: `use-dashboard-stats.ts` and `use-recent-registrations.ts`
  (Steps 8.2.1/8.2.2) each already made the identical choice for the
  identical reason, and this step's own instructions named only
  `src/features/parents/hooks/` as the structure to create, not a new
  `lib/` directory.
  `useChildPhotoPreview`-style "never surface an error" handling
  was considered and rejected for `useParent`: unlike a photo preview,
  a failed parent fetch is not something a page should silently paper
  over, so `useParent` surfaces `error`/`notFound` explicitly instead,
  matching `useChild`'s convention, not `useChildPhotoPreview`'s.
- **Prompt used**: "PHASE 9.6.2 — PARENTS FRONTEND HOOKS FOUNDATION" —
  a hooks-only request naming 5 required hooks
  (`useParents`/`useParent`/`useCreateParent`/`useUpdateParent`/
  `useDeleteParent`) each built on one or more `parents-api.ts`
  functions, with named required features per hook (pagination/search/
  sort/loading/error for the list hook; enabled-when-id-exists/loading/
  error for the single-fetch hook; mutation pattern/success/error
  handling for the three mutation hooks), explicitly forbidding any
  page/component/form/UI/route/sidebar code and any change to existing
  pages, Dashboard, the Children feature (including its hooks), existing
  API files, the design system, or any backend/database file, and asking
  for the Children hooks structure and this project's state-management
  pattern to be analyzed before implementing.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.1, confirming zero backend impact. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded; JS bundle size and
  module count (2478) exactly unchanged from Step 9.6.1's build,
  confirming the new hooks are correctly unreferenced dead code (nothing
  imports them yet); a ~30-byte CSS size difference between builds was
  investigated and is noise (gzip size identical; no hook file contains
  any CSS/className content). Verified via `find src -newer
  parents-api.ts` that only the 5 new hook files were touched — nothing
  under `src/features/children/`, `src/pages/`, `src/components/`, or
  Step 9.6.1's own `types`/`api` files changed.
- **Files created**: `src/features/parents/hooks/use-parents.ts`,
  `use-parent.ts`, `use-create-parent.ts`, `use-update-parent.ts`,
  `use-delete-parent.ts`.
- **Files modified**: none.
- **Next step**: Frontend API/hook modules for `ParentDocument`/
  `ChildParent` (following the pattern just established), then
  components/forms/pages/routes/sidebar entry for the Parents module —
  the same phased build order already used for Children. Stopped here
  as instructed — no page, component, form, or UI/route code was
  started. Known Issues #1, #4, and #5 (see `PROJECT_STATUS.md`) remain
  open and independent of this step.

## Step 9.6.3 — Parents Page UI Foundation

- **Date**: 2026-09-19
- **Phase / Step**: Phase 9 / Step 9.6.3
- **Description**: The first real, visible Parents UI — `ParentsPage`
  (`src/features/parents/pages/parents-page.tsx`) plus three supporting
  components (`ParentsTable`/`ParentsTableSkeleton`, `ParentsToolbar`,
  `ParentsPagination`), wired into `App.tsx` at the already-existing
  `/parents` route. Read `ChildrenPage`/`ChildrenTable`/
  `ChildrenToolbar`/`ChildrenPagination` in full before writing anything,
  then mirrored the structure field-for-field: debounced search →
  `useMemo`'d query params → `useParents` → four render branches (error
  with retry / initial-load skeleton / empty state (two variants: no
  results vs. no parents at all) / table+pagination with a dimmed
  in-flight-refetch overlay). Table columns: Prénom, Nom, Téléphone,
  Email, Profession, Actions — exactly the 6 requested; `email`/
  `profession` fall back to "—" when `null`, matching how `group_name`
  is already handled in `ChildrenTable`. Sortable headers (Prénom, Nom,
  Téléphone) reuse the exact same inline `SortableHeader` button pattern,
  limited to the 3 fields `parent_repository.rs`'s
  `ALLOWED_SORT_COLUMNS` whitelist actually supports.
  **The one UI decision this step's own constraints forced, not a design
  choice made freely**: row actions ("Voir"/"Modifier") are rendered but
  `disabled`, each wrapped in a `Tooltip` reading "Fiche parent à venir"/
  "Modification à venir" — because no `/parents/:id` profile or edit
  route exists yet, and this step explicitly forbade creating one. This
  reuses the exact disabled-button-plus-tooltip pattern
  `ChildDocumentsTable` already established for its father/mother
  placeholder rows (rule 74), rather than inventing a new one. For the
  identical reason, the page header carries no "Ajouter un parent"
  button (unlike `ChildrenPage`'s "Ajouter un enfant") — there is no
  create-parent route to link to yet, and a button with nowhere to go
  would be worse than omitting it.
  Two pieces are duplicated rather than imported from the Children
  feature, continuing the same self-containment reasoning from Step
  9.6.1 (`SortDirection`): `ParentsPagination` (from `ChildrenPagination`,
  which has zero children-specific logic) and
  `hooks/use-debounced-value.ts` (an 8-line generic timer hook). Neither
  Children file was modified — both were read, then their logic
  re-created locally under `features/parents`.
  `App.tsx` received the minimal change this step's own objective
  required: one new import, one explicit `<Route path="/parents"
  element={<ParentsPage />} />` placed the same way `/children` is
  already carved out ahead of the generic `navItems` placeholder loop,
  and that loop's filter gained one more excluded path
  (`item.to !== "/parents"`). No other route was added — `/parents`
  already existed in `navItems` and was rendering `PlaceholderPage`;
  this only changes what renders there, which is precisely what the
  step asked for ("replace the Parents placeholder page").
- **Prompt used**: "PHASE 9.6.3 — PARENTS PAGE UI FOUNDATION" — a
  UI-only request to replace the `/parents` `PlaceholderPage` with a
  real list page, specifying required sections (header, search using
  `useParents`, a table with 6 named columns, loading/error/empty
  states, pagination reusing the Children pattern), explicitly
  forbidding any add/edit form, parent profile page, documents UI,
  child-parent linking UI, new routes beyond what already exists, or any
  change to backend code, Children pages, Dashboard, PDF generation, or
  the design system, and asking for the Children page/table/pagination/
  search implementation to be read in full before building anything.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.2, confirming zero backend impact. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded; module count rose
  from 2478 to 2485 and the JS bundle grew by ~6.5 kB — the expected,
  correct change this time, since this is the first step where the
  Parents feature's code is actually imported and bundled rather than
  sitting as inert dead code. Verified via `find src -newer
  use-delete-parent.ts` that only `App.tsx` and the 5 new files under
  `src/features/parents/` changed; a follow-up check confirmed
  `App.tsx`'s only differences are the 3 lines described above. Spot
  -checked `children-page.tsx`, `dashboard-page.tsx`, and
  `ui/table.tsx` timestamps directly to confirm none were touched.
- **Files created**: `src/features/parents/pages/parents-page.tsx`,
  `src/features/parents/components/parents-table.tsx`,
  `src/features/parents/components/parents-toolbar.tsx`,
  `src/features/parents/components/parents-pagination.tsx`,
  `src/features/parents/hooks/use-debounced-value.ts`.
- **Files modified**: `src/App.tsx` (1 new import, 1 new `<Route>`, 1
  filter condition — see Description).
- **Next step**: A `/parents/:id` read-only profile page and a
  `/parents/new` + `/parents/:id/edit` shared `ParentForm`, mirroring
  Children's own Step 4C (form) → Step 5 (row actions/detail page) build
  order — that's what turns today's disabled "Voir"/"Modifier" buttons
  into real navigation. Frontend API/hooks for `ParentDocument`/
  `ChildParent` remain a separate, still-untouched gap. Stopped here as
  instructed — no add/edit form, profile page, documents UI, or
  child-parent linking UI was started. Known Issues #1, #4, and #5 (see
  `PROJECT_STATUS.md`) remain open and independent of this step.

## Step 9.6.4 — Add Parent Form Foundation

- **Date**: 2026-09-19
- **Phase / Step**: Phase 9 / Step 9.6.4
- **Description**: The first working mutation UI for the Parents module
  — a parent can now actually be created from the running app, not just
  listed. Read `ChildForm`, `child-schema.ts`, and `NewChildPage` in
  full first, then confirmed there is no `Dialog`/modal usage anywhere
  in `src/features` or `src/pages` (grepped for it) before choosing
  between the two patterns the request offered — the established,
  actually-used pattern for "add a new entity" in this app is a
  **dedicated page** (`/children/new`), never a modal, so `/parents/new`
  follows that exactly rather than introducing the first modal-based
  create flow this project would have seen.
  Three new files: `schemas/parent-schema.ts` (Zod — required
  `first_name`/`last_name`/`phone`, optional `secondary_phone`/`email`/
  `address`/`profession`, phone fields reusing the *exact* character
  -set regex `parent_service::validate_phone` already enforces
  server-side, so the frontend rule and the backend rule can never
  silently drift apart), `components/parent-form.tsx` (React Hook Form
  + Zod, same `register`/`Controller`-free shape as `ChildForm` minus
  everything that doesn't apply to a parent — no photo, no date pickers,
  no medical section — built to accept `defaultValues` from day one so
  a future Edit page can reuse it unmodified, per rule 50), and
  `pages/new-parent-page.tsx` (mirrors `NewChildPage`'s structure:
  `useCreateParent()` — never `parents-api.ts` directly — a
  `sonner` toast for both success and the `AppError::Validation`-aware
  failure path, then `navigate("/parents")` so `useParents` re-fetches
  for real, exactly matching rule 54's "never splice into local state by
  hand"). `ParentsPage` gained the "+ Ajouter un parent" header button
  the Step 9.6.3 log entry explicitly flagged as deliberately missing at
  the time, now that there's finally a route for it to point to.
  **One explicit non-decision, called out rather than silently
  resolved**: no email-format validation was added anywhere (schema or
  otherwise) — `parent_service.rs` has none either (a documented Step
  9.4.1 choice, made because no such pattern exists anywhere in this
  codebase), so the frontend doesn't invent a stricter rule the backend
  doesn't enforce, keeping the two layers honest about what's actually
  validated.
  **One thing NOT built, because it wasn't needed**: unlike
  `child-form-mapper.ts`, no `parent-form-mapper.ts` was created —
  `ParentFormValues` and `CreateParentInput` are already field-for-field
  identical (no dates, no photo, no certificate to transform), so
  `handleSubmit` passes the form's values straight to `createParent()`.
  `App.tsx` gained one more import and one more explicit `<Route
  path="/parents/new">`, placed the same way `/children/new` sits right
  after `/children`; the `navItems` placeholder-filter needed no new
  exclusion, since `/parents/new` (like `/children/new`) was never a
  top-level nav item to begin with.
- **Prompt used**: "PHASE 9.6.4 — ADD PARENT FORM FOUNDATION" — a
  feature-scoped request to add the first working "create a parent" UI,
  specifying required/optional fields, explicitly requiring the use of
  `useCreateParent()` (never calling the API directly), asking for a
  choice between "Modal OR Dedicated page" based on whichever pattern is
  already used in the app, explicitly forbidding a Parent profile page,
  Parent edit page, documents UI, or child-parent linking UI, any new
  validation library, and any change to the database/migrations/Rust
  backend/Children module/Dashboard/PDF generation/design system, and
  asking for the Children forms/inputs/buttons/validation approach to be
  analyzed before implementing.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.3, confirming zero backend impact. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded; module count rose
  from 2485 to 2489 and the JS bundle grew by ~5.7 kB — expected, since
  the new form/page are now actually reachable and bundled. Verified
  scope with exact per-file timestamps (not a single relative `-newer`
  check, which would have conflated this step with Step 9.6.3 since
  `parents-page.tsx` was edited in both): Step 9.6.3's five files all
  sit at 12:23–12:24, this step's three new files plus its two edits
  all sit at 12:59–13:00, and `children-page.tsx`/`child-form.tsx` both
  retain their original 2026-09-11 timestamps, confirming the Children
  feature was never touched.
- **Files created**: `src/features/parents/schemas/parent-schema.ts`,
  `src/features/parents/components/parent-form.tsx`,
  `src/features/parents/pages/new-parent-page.tsx`.
- **Files modified**: `src/features/parents/pages/parents-page.tsx`
  (added the "+ Ajouter un parent" header button and its `Link`/`Plus`
  imports — no change to the list/search/sort/pagination logic below
  it), `src/App.tsx` (1 new import, 1 new `<Route path="/parents/new">`).
- **Next step**: An Edit page (`useParent` + `useUpdateParent`, reusing
  `ParentForm` via its already-present `defaultValues` prop) and a
  read-only `/parents/:id` profile page, mirroring Children's Step 4C→5
  order — together these turn `ParentsTable`'s disabled "Voir"/
  "Modifier" buttons into real navigation. Frontend API/hooks/UI for
  `ParentDocument`/`ChildParent` remain a separate, still-untouched gap.
  Stopped here as instructed — no Edit page, Parent Profile page,
  documents UI, or child-parent linking UI was started. Known Issues
  #1, #4, and #5 (see `PROJECT_STATUS.md`) remain open and independent
  of this step.

## Step 9.6.5 — Parent Detail Page Foundation

- **Date**: 2026-09-20
- **Phase / Step**: Phase 9 / Step 9.6.5
- **Description**: The first read-only Parent profile — `ParentsTable`'s
  "Voir" button now navigates to a real `/parents/:id` route rendering
  `ParentDetailPage`. Read `ChildDetailPage` in full before writing
  anything, then mirrored its structure exactly: a back button, a
  `DetailPageSkeleton` for the loading branch, and `notFound`/`error`/
  loaded branches driven by `useParent` (Step 9.6.2) — same order, same
  `EmptyState`/`ErrorState` usage, same "retour" button repeated inside
  the not-found branch.
  Two new files, matching this step's explicit file scope:
  `pages/parent-detail-page.tsx` (loading/error/not-found orchestration,
  the avatar+name header, and the placeholder "Documents" card) and
  `components/parent-detail-card.tsx` (the 7 requested fields: Prénom,
  Nom, Téléphone, Téléphone secondaire, Email, Profession, Adresse).
  This is a deliberate structural difference from `ChildDetailPage`,
  which inlines every section directly in the page with no equivalent
  extracted component — followed anyway because this step named the
  file explicitly, not because Children does it that way. The `DetailField`
  helper is duplicated into `parent-detail-card.tsx` rather than
  imported (private/unexported in `child-detail-page.tsx`, and the
  Children feature stayed off-limits).
  **The "Documents" section is a placeholder only, exactly as
  instructed**: a fixed `Card` containing one `EmptyState`, not backed
  by any fetch, any new API module, or any invented data.
  `ParentDocument` already has full backend coverage (repository Step
  9.3.2, service Step 9.4.2, commands Step 9.5.2) but zero frontend API
  or hooks — building either was explicitly out of scope here, so the
  section honestly says "not available yet" rather than rendering an
  empty list that looks like real (but coincidentally zero) data.
  **No photo/avatar hook** exists for parents, unlike
  `ChildDetailPage`'s `useChildPhotoPreview` — `models::parent::Parent`
  has no `photo_path` field at all (confirmed by re-checking
  `types/parent.ts`), so the header's `Avatar` always renders the
  generic `User` icon fallback; this isn't a placeholder awaiting a
  future photo feature, it reflects that Parents were never designed to
  have one.
  `ParentsTable`'s `ParentRowActions` changed exactly one button: "Voir"
  is now a real `Button` + `Link` to `/parents/${parent.id}`, matching
  `ChildRowActions`'s exact pattern (no more `Tooltip`/`disabled` wrapper
  for that one). "Modifier" is byte-for-byte unchanged — still disabled
  with a tooltip, since no edit route exists yet.
  `App.tsx` gained one import and one `<Route path="/parents/:id"
  element={<ParentDetailPage />} />`, placed directly after
  `/parents/new` — the same relative position `/children/:id` holds
  after `/children/new`.
- **Prompt used**: A direct, structured task description ("Implement
  Step 9.6.5: Parent Detail Page Foundation") specifying the two files
  to create, the route to add, the `ParentsTable` "Voir" change, the 7
  fields to display, an explicit placeholder-only Documents section
  (no upload, no backend change), the constraint to leave
  `src-tauri/`/Children/Dashboard/PDF/migrations untouched, and an
  instruction to inspect `ChildDetailPage` before writing anything.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.4, confirming zero backend impact. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded; module count rose
  from 2489 to 2492 and the JS bundle grew by ~3.6 kB — expected, since
  the new page/card are now reachable. Verified scope with exact
  per-file timestamps: this step's 4 changed files all sit in a
  16:25–16:26 window today, while `new-parent-page.tsx` (Step 9.6.4)
  and `child-detail-page.tsx`/`children-table.tsx` (Children, from
  September 11–12) all retain their prior timestamps untouched.
- **Files created**: `src/features/parents/pages/parent-detail-page.tsx`,
  `src/features/parents/components/parent-detail-card.tsx`.
- **Files modified**: `src/features/parents/components/parents-table.tsx`
  ("Voir" button enabled; "Modifier" unchanged), `src/App.tsx` (1 new
  import, 1 new `<Route path="/parents/:id">`).
- **Next step**: An Edit page (`useParent` + `useUpdateParent`, reusing
  `ParentForm` via its already-present `defaultValues` prop) — the last
  piece needed to turn `ParentsTable`'s remaining disabled "Modifier"
  button into real navigation. Frontend API/hooks/UI for
  `ParentDocument`/`ChildParent` remain a separate, still-untouched gap
  (the "Documents" placeholder is exactly where that work will land).
  Stopped here as instructed — no Edit page, document upload, or
  child-parent linking UI was started. Known Issues #1, #4, and #5 (see
  `PROJECT_STATUS.md`) remain open and independent of this step.

## Step 9.6.6 — Parent Documents Upload During Parent Creation

- **Date**: 2026-09-20
- **Phase / Step**: Phase 9 / Step 9.6.6
- **Numbering note**: the request that produced this entry labeled
  itself "Step 9.6.5," but that number was already used earlier the same
  day for the Parent Detail Page. Recorded as **Step 9.6.6** instead —
  same handling as the earlier Step 9.4.2 numbering correction.
- **Description**: The `ParentDocument` frontend foundation, plus a
  working "Documents" section in the New Parent flow. Read
  `NewChildPage`, `ChildForm`, and `ChildCertificateField` in full
  before writing anything. New files:
  `types/parent-document.ts` (`ParentDocument`,
  `CreateParentDocumentInput`, and a narrow `ParentDocumentType =
  "identity" | "authorization"` union used only at this flow's two call
  sites — the database column itself stays open `TEXT`, so this isn't a
  claim the backend enforces a closed set), `api/parent-documents-api.ts`
  (`createParentDocument`, `getParentDocuments`, `getParentDocumentById`,
  `deleteParentDocument`, and `selectParentDocumentFile` — a PDF-filtered
  native file picker, mirroring `selectPdfFile`'s certificate-style
  filter rather than `selectPhotoFile`'s broader image filter, since a
  single administrative document per entity is the closer existing
  analogue), and two hooks: `useCreateParentDocument` (mutation, same
  `{ action, loading, error, success }` shape as `useCreateParent`) and
  `useParentDocuments` (list fetch, same nullable-id-aware race-safe
  shape as `useParent`).
  `ParentForm` gained a "Documents" card with two picker fields ("Pièce
  d'identité", "Autorisation"), each using a small `ParentDocumentField`
  component defined locally inside `parent-form.tsx` (not split into its
  own file, since this step's scope named only `parent-form.tsx` and the
  field is only ever used twice) — visually identical to
  `ChildCertificateField`'s empty/selected states, minus the "Ouvrir"
  action (there is never an already-saved document to open during
  creation). Neither document is required to submit, matching
  `ChildForm`'s own photo/certificate being optional attachments, not
  mandatory fields — read literally, the task's title said "required
  parent documents," but the flow description ("upload *selected*
  documents") and every existing Children analogue treat entity-level
  file attachments as optional-at-submit, so that reading was preferred
  over inventing a new hard-blocking-file pattern with no precedent.
  `NewParentPage` now creates the parent first, then uploads whichever
  of the two documents were selected as an independent second step per
  document (one failing shows a `toast.warning` and never blocks the
  other or rolls back the already-created parent) — this is a
  line-for-line mirror of `NewChildPage`'s photo/certificate-after
  -creation pattern.
  **A real limitation, disclosed rather than hidden**: this step
  explicitly forbade touching `src-tauri/` repositories/services/
  commands, and `parent_document_service::create_parent_document` (as
  built in Steps 9.3.2/9.4.2) has no file-copy step — it stores
  `file_path` verbatim, unlike `certificate_service.rs`'s `fs::copy`
  into app-managed storage. With the backend frozen this step, the only
  honest option was to send the native picker's raw absolute path as
  `file_path`, meaning today a saved parent document points at the
  *original* file's location on the user's disk, not a copy the app
  owns — if that original is later moved, renamed, or deleted, the
  reference silently breaks. This is not a bug introduced by guessing
  wrong; it is the one behavior the current, unmodifiable backend
  contract actually supports. Logged as new Known Issue #6 in
  `PROJECT_STATUS.md`, with the real fix identified (add `fs::copy`
  logic to `parent_document_service.rs`, a future step) rather than
  worked around by quietly editing a file this step said not to touch.
  `useParentDocuments` was built per this step's explicit file list but
  is not consumed anywhere yet — `ParentDetailPage`'s "Documents"
  section (Step 9.6.5) stays a static placeholder, since wiring it up
  would have meant touching the Parent profile page, explicitly
  forbidden here.
- **Prompt used**: "Implement Step 9.6.5: Parent Documents Upload During
  Parent Creation" (self-labeled 9.6.5, recorded as 9.6.6 — see the
  numbering note above) — a request to extend the New Parent flow with
  two document uploads (identity, authorization), specifying the exact
  new files to create (API module, two hooks), the `ParentForm` section
  to add, the create-then-upload flow using `parentId` from the create
  response, no new validation libraries, and explicitly forbidding any
  change to `src-tauri/`, migrations, repositories, services, commands,
  the Children module, Dashboard, or PDF generation, plus an instruction
  to inspect the existing Child document upload implementation and file
  -picker conventions before writing anything.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.5, confirming zero backend impact (expected: no
  Rust file was touched, and none needed to be). `npx tsc --noEmit` —
  clean. `npx vite build` — succeeded; module count rose from 2492 to
  2494 and the JS bundle grew by ~2.7 kB — expected, since the new
  API/hook/form code is now reachable. Verified scope with exact
  timestamps: `App.tsx`, `parent-detail-page.tsx`, and
  `parents-table.tsx` all retained their Step 9.6.5 timestamps
  unchanged (confirming no route/detail-page/table edit happened this
  step), and `new-child-page.tsx`/`child-certificate-field.tsx`/
  `children-api.ts` were spot-checked directly and retained their
  original September 11–12 timestamps.
- **Files created**: `src/features/parents/types/parent-document.ts`,
  `src/features/parents/api/parent-documents-api.ts`,
  `src/features/parents/hooks/use-create-parent-document.ts`,
  `src/features/parents/hooks/use-parent-documents.ts`.
- **Files modified**: `src/features/parents/components/parent-form.tsx`
  (added the "Documents" card, the local `ParentDocumentField`
  component, and the two extra `onSubmit` parameters),
  `src/features/parents/pages/new-parent-page.tsx` (create-then-upload
  flow using `useCreateParentDocument`).
- **Next step**: Known Issue #6 (add real file-copy logic to
  `parent_document_service.rs`, mirroring `certificate_service.rs`) is
  worth prioritizing before this feature is relied on for real records.
  Otherwise, an Edit page (`useParent` + `useUpdateParent`) remains the
  next Children-parity gap, and wiring `useParentDocuments` into
  `ParentDetailPage`'s placeholder is a small, self-contained follow-up.
  Stopped here as instructed — no Parent Profile change, no Parent
  Edit, and no child-parent linking UI was started. Known Issues #1,
  #4, #5, and the new #6 (see `PROJECT_STATUS.md`) remain open and
  independent of this step.

## Step 9.6.7 — Parent Detail Page Documents Display

- **Date**: 2026-09-20
- **Phase / Step**: Phase 9 / Step 9.6.7
- **Description**: `ParentDetailPage`'s "Documents" section stopped
  being a static placeholder — it now shows the real upload status of
  the two documents the New Parent flow (Step 9.6.6) can attach. Read
  `child-detail-page.tsx` and `child-documents-table.tsx` again before
  touching anything. Added one local, unexported `ParentDocumentRow`
  component inside `parent-detail-page.tsx` (not a new file — this
  step's scope was "update Parent Detail Page," and the row is only
  ever used twice in the one page), reusing `StatusBadge` exactly the
  way `ChildDocumentsTable` does ("Disponible"/green when a document of
  that type exists, "Non ajouté"/neutral otherwise — rule 78) and the
  same fixed-two-row-regardless-of-data convention as
  `ChildDocumentsTable`'s five fixed rows (rule 73). Documents come from
  `useParentDocuments(parentId)` (built, but unused, in Step 9.6.6) —
  never `invoke()` directly, per this step's own instruction — matched
  against `document_type === "identity"`/`"authorization"` via a plain
  `.find()` on the returned list.
  **A second deliberate, disclosed departure from rule 70, sharing the
  same root cause as Known Issue #6**: this step asked to "reuse the
  existing file opening/viewing pattern... support PDF, Images," but
  there is no `open_parent_document_command` in the (frozen) backend,
  and adding one was explicitly forbidden (`src-tauri/src/commands/`
  was off-limits). The existing pattern for every other "open a file"
  action in this app (`open_child_medical_certificate`,
  `open_child_attestation`, etc.) is a Rust-side call into
  `tauri-plugin-opener`; since that same plugin already ships a
  frontend-callable `openPath()` (confirmed by reading
  `node_modules/@tauri-apps/plugin-opener/dist-js/index.d.ts` before
  writing anything, rather than assuming), and `ParentDocument.file_path`
  is already exposed to the frontend as-is (a fact already established,
  not newly introduced, by Step 9.6.6), calling `openPath()` directly
  from a new `openParentDocument(filePath)` in `parent-documents-api.ts`
  was the only way to make "Voir" functional without touching backend
  code. This automatically satisfies "support PDF, Images" too: the
  OS's own default-viewer mechanism is format-agnostic, so no in-app
  PDF/image renderer was needed or built. Logged as new Known Issue #7,
  explicitly tied to #6 as sharing one root cause and one eventual fix
  (a real `document_id`-scoped command, added once a backend-focused
  step is in scope) — not silently normalized as if this were the
  intended long-term shape.
  `ParentsTable`'s "Voir" button needed no change this step — it was
  already a real `Link` to `/parents/${parent.id}` as of Step 9.6.5;
  verified this directly (`grep` for "Voir"/`disabled`/`Link to` in
  `parents-table.tsx`) before assuming any edit was needed there.
- **Prompt used**: "Implement Step 9.6.7: Parent Detail Page Documents
  Display" — a request to show the two uploaded documents on the Parent
  Profile page with "Voir" buttons that open them, using the existing
  `useParentDocuments` hook (never `invoke()` directly), reusing the
  existing file-opening pattern with PDF/image support, confirming
  `ParentsTable`'s "Voir" already navigates to `/parents/:id`, and
  explicitly forbidding any change to `src-tauri/`, the database,
  repositories, services, commands, the Children module, Dashboard, or
  PDF generation, plus an instruction to inspect
  `child-detail-page.tsx`/existing Child document-display components
  before writing anything.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests passing,
  identical to Step 9.6.6, confirming zero backend impact. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded; module count rose
  from 2494 to 2496 (the `plugin-opener` JS module, already a
  dependency, being pulled into the bundle for the first time on the
  frontend side) and the bundle grew by ~2 kB. Verified scope with
  exact timestamps: `App.tsx` and `parents-table.tsx` both retained
  their Step 9.6.5 timestamps unchanged (confirming the "Voir" button
  genuinely needed no edit), and `child-detail-page.tsx`/
  `child-documents-table.tsx` were spot-checked directly and retained
  their original September 12 timestamps.
- **Files created**: none.
- **Files modified**: `src/features/parents/api/parent-documents-api.ts`
  (added `openParentDocument`), `src/features/parents/pages/parent-detail-page.tsx`
  (real "Documents" section replacing the Step 9.6.5 placeholder).
- **Next step**: A dedicated backend-focused step to resolve Known
  Issues #6 and #7 together — real file-copy logic plus a
  `document_id`-scoped `open_parent_document_command` in
  `parent_document_service.rs`/`parent_document_commands.rs`, mirroring
  `certificate_service.rs`/`open_child_medical_certificate` exactly —
  is worth prioritizing before this feature is relied on for real
  records. Otherwise, an Edit page (`useParent` + `useUpdateParent`)
  remains the next Children-parity gap. Stopped here as instructed — no
  Edit page, no document deletion/replacement UI, and no child-parent
  linking UI was started. Known Issues #1, #4, #5, #6, and the new #7
  (see `PROJECT_STATUS.md`) remain open and independent of this step.

## Step 9.6.7 (correction) — "No document" label wording

- **Date**: 2026-09-21
- **Phase / Step**: Phase 9 / Step 9.6.7 — a correction to the step
  above, not a new step. The same request ("PHASE 9.6.7 — PARENT
  DETAIL PAGE DOCUMENTS DISPLAY") was sent again one day later, this
  time specifying the empty-state text explicitly: `"Aucun document
  ajouté"`. Before changing anything, every other requirement in the
  new request was checked line-by-line against the already-shipped
  page (`ParentDetailCard`'s 7 fields, `useParentDocuments(parentId)`,
  the two named buttons, `ParentsTable`'s "Voir" link) and confirmed
  already correct — so this entry records a one-line fix, not a
  re-implementation, and no new step number was invented for it.
- **Description**: `ParentDocumentRow`'s "no document" branch showed
  `<StatusBadge status="neutral" label="Non ajouté" />` — the same
  generic wording `ChildDocumentsTable` uses for its own "not added"
  states (rule 78). The new request's literal wording
  ("Aucun document ajouté") is more specific, so the label was changed
  to match exactly. The `StatusBadge` component, its `neutral` variant,
  and the surrounding row/button structure were all left untouched —
  only the string passed as `label` changed.
- **Prompt used**: "PHASE 9.6.7 — PARENT DETAIL PAGE DOCUMENTS
  DISPLAY" (re-sent, same title and step number as the prior day's
  request), this time stating explicitly: `If document does not
  exist: Display: "Aucun document ajouté"`.
- **Result**: Completed. `cargo check`/`cargo test` — 151 tests
  passing, identical count, confirming zero backend impact (expected:
  no Rust file was touched or needed to be). `npx tsc --noEmit` —
  clean. `npx vite build` — succeeded, same module count (2496) and
  near-identical bundle size as the prior build (a one-word label
  change). Verified via exact file timestamps that only
  `parent-detail-page.tsx` changed this pass —
  `parent-documents-api.ts` (edited the prior day, at 17:57) was
  confirmed untouched (this pass's only edit was at 22:08).
  `ParentsTable`'s "Voir" link was re-verified (via `grep`) to still be
  a real, enabled link to `/parents/:id`, requiring no change.
- **Files created**: none.
- **Files modified**: `src/features/parents/pages/parent-detail-page.tsx`
  (one label string).
- **Next step**: Unchanged from the prior entry — a backend-focused
  step to resolve Known Issues #6/#7 together, then a Parent Edit page.
  Stopped here as instructed — no Edit page, document management UI,
  child-parent linking, or Payments work was started.

## Step 9.6.7 (re-verification) — "Display Parent PDF Documents" re-sent

- **Date**: 2026-09-21
- **Phase / Step**: Phase 9 / Step 9.6.7 — a re-verification pass, not a
  new step. The same request arrived again under the title "PHASE
  9.6.7 — DISPLAY PARENT PDF DOCUMENTS IN PARENT INFORMATION PAGE,"
  this time itemizing the exact required layout (personal info section,
  a "Documents du parent" section with "Pièce d'identité"/
  "Autorisation" rows, file name, a "Voir PDF" button, "Aucun document
  ajouté" when absent), the required `Page → Component → Hook → API →
  Command` architecture, and an explicit list of files/modules not to
  touch (`src-tauri/`, database, migrations, repositories, services,
  commands, Children, Dashboard, PDF generation).
- **Description**: Before writing any code, `parent-detail-page.tsx`,
  `parent-documents-api.ts`, and `use-parent-documents.ts` were read in
  full and checked line-by-line against every item in the new request.
  All of it was already shipped by the original Step 9.6.7 pass and its
  next-day label correction: the "Documents du parent" card, the two
  fixed rows via a local `ParentDocumentRow` component, file name
  display (`fileNameFromPath`), the "Voir PDF" button calling
  `openParentDocument` (which wraps `@tauri-apps/plugin-opener`'s
  `openPath` — OS-default-viewer, so PDF and images both work with no
  in-app renderer), the "Aucun document ajouté" empty state, and the
  `Page → useParentDocuments → parent-documents-api.ts → command`
  architecture with zero direct `invoke()` calls in components. **No
  code changes were made** — re-implementing already-correct code would
  have violated this request's own "do not repeat completed work"
  instruction.
  Two things in this file's *documentation* of that step were stale,
  and were corrected here: the "Status" section and the "Parent detail
  page documents display" bullet both described the button as "Voir la
  pièce d'identité"/"Voir l'autorisation" (two distinct labels), but the
  shipped `parent-detail-page.tsx` uses a single literal "Voir PDF"
  label on both rows — the wording actually specified by the request
  that produced the label-correction pass the day before. Fixed to
  match the code, not the other way around.
- **Prompt used**: "PHASE 9.6.7 — DISPLAY PARENT PDF DOCUMENTS IN
  PARENT INFORMATION PAGE," re-sent with the full itemized spec above,
  explicitly instructing to read `CLAUDE.md`/`PROJECT_STATUS.md`/
  `DEVELOPMENT_LOG.md`/`AI_PROJECT_CONTEXT.md` first, not to repeat
  completed work, and to inspect the existing Parent/Child detail pages
  and file-opening patterns before coding.
- **Result**: Completed (verification only). `cargo check` — clean.
  `cargo test` — 151 tests passing, identical count to the prior
  Step 9.6.7 entries, confirming zero backend impact (expected: no Rust
  file was touched). `npx tsc --noEmit` — clean. `npx vite build` —
  succeeded, same module count (2496) as the prior Step 9.6.7 build,
  confirming no frontend code changed either.
- **Files created**: none.
- **Files modified**: `PROJECT_STATUS.md` (two stale button-label
  descriptions corrected to "Voir PDF"; "Last verified against source"
  header updated). This file (adding this entry).
- **Next step**: Unchanged — a backend-focused step to resolve Known
  Issues #6/#7 (real file-copy logic + a `document_id`-scoped
  `open_parent_document_command`), then a Parent Edit page. Stopped
  here as instructed — no Edit page, document management UI,
  child-parent linking, or Payments work was started.

## Step 9.6.8 — Parent Document Storage and PDF Opening Fix

- **Date**: 2026-09-21
- **Phase / Step**: Phase 9 / Step 9.6.8.
- **Root cause**: reported symptom was clicking "Voir PDF" on
  `ParentDetailPage` showing "Impossible d'ouvrir le document." Traced
  to two compounding causes, both already flagged as Known Issues #6/#7:
  (1) `parent_document_service::create_parent_document` (Steps
  9.3.2/9.4.2) never copied the picked file anywhere — it stored
  whatever `file_path` string the frontend sent verbatim, meaning a
  saved row pointed at the *original* file on the user's disk, not a
  copy the app owned; if that original was moved/renamed/deleted (or
  was a picker-internal/temporary path that never persisted in the
  first place), the reference silently broke with no error at save
  time; (2) `parent-documents-api.ts`'s `openParentDocument` (Step
  9.6.7) called `@tauri-apps/plugin-opener`'s frontend `openPath()`
  directly on that same possibly-broken path — bypassing the backend
  command layer entirely — so a broken reference surfaced only as the
  generic French fallback toast, with no server-side existence check or
  clean `AppError`.
- **Description**: `certificate_service.rs`/`certificate_commands.rs`
  (the child medical-certificate flow) were read in full first, since
  this fix mirrors that pattern exactly, plus `parent_document_service.rs`,
  `parent_document_commands.rs`, and the parent documents frontend flow
  (`parent-documents-api.ts`, `new-parent-page.tsx`,
  `parent-detail-page.tsx`).
  **Backend**: `parent_document_service::create_parent_document` gained
  a `documents_root: &Path` parameter. `CreateParentDocumentInput.file_path`
  was renamed to `source_path` (matching
  `certificate_service::import_child_medical_certificate`'s own
  `source_path` naming) to make explicit that this is a *source* the
  function itself decides where to copy, never the final stored value.
  The function now: validates `document_type`/`source_path` (unchanged
  length/non-empty checks), confirms the source file exists on disk
  (`AppError::Validation` if not), `fs::create_dir_all`s
  `<documents_root>/documents/parents/<parent_id>/`, `fs::copy`s the
  file to `<document_type>.<original extension>` (two new private
  helpers: `sanitize_document_type_for_filename` — defends against
  path-unsafe characters even though today's only two callers,
  "identity"/"authorization", never trigger it, since `document_type`
  is unconstrained `TEXT` at the database level; `source_extension` —
  extension-preserving rather than PDF-only, so a future image upload
  keeps its own extension), and stores a path *relative* to
  `documents_root` in `parent_documents.file_path` — never an absolute
  path, mirroring `certificate_service::relative_certificate_path`
  (rule 68) exactly. A new `resolve_parent_document_path` function
  mirrors `resolve_child_certificate_path`: given a `document_id`, it
  looks up the row, joins its `file_path` onto `documents_root`, and
  confirms the result exists on disk before returning it (a clean
  `AppError::NotFound` — "the document file could not be found" — if
  not, satisfying this step's "missing files show a clear error"
  requirement). A new `open_parent_document_command` in
  `parent_document_commands.rs` (mirrors `open_child_medical_certificate`
  exactly: resolves `documents_root` via the existing, already-shared
  `child_commands::resolve_app_local_data_dir`, calls
  `resolve_parent_document_path`, then `tauri-plugin-opener`'s
  server-side `OpenerExt::open_path`) is registered in `lib.rs` right
  after `delete_parent_document_command`. `create_parent_document_command`
  gained an `app: AppHandle` parameter to resolve `documents_root` the
  same way `import_child_medical_certificate` does.
  **A deliberate, disclosed compatibility property, not a migration**:
  `resolve_parent_document_path`'s `documents_root.join(&document.file_path)`
  relies on `PathBuf::join`'s own documented behavior — when the
  argument is itself absolute, `join` returns that argument unchanged,
  discarding the base. Every document row saved *before* this step has
  an absolute `file_path` (the original bug); every row saved *after*
  has a relative one. Both resolve correctly through the exact same
  line of code with no `if is_absolute` branch, no backfill script, and
  no schema change — the database schema itself was untouched this
  step, as instructed ("unless absolutely required," and it wasn't).
  Covered by a dedicated test,
  `resolve_parent_document_path_returns_the_absolute_path_unchanged_for_a_legacy_absolute_file_path`.
  **Frontend**: `types/parent-document.ts`'s `CreateParentDocumentInput.file_path`
  renamed to `source_path` to match; both call sites in
  `new-parent-page.tsx` (identity/authorization uploads) updated to send
  `source_path` instead of `file_path` — no other change to that file's
  create-then-upload flow or its per-document error handling.
  `parent-documents-api.ts`'s `openParentDocument` signature changed
  from `(filePath: string)` to `(documentId: number)` and now calls
  `invoke("open_parent_document_command", { documentId })` instead of
  the frontend `openPath()` plugin directly — that import was removed
  from the file entirely, since nothing there calls it anymore.
  `parent-detail-page.tsx`'s `handleOpenDocument` now passes `document.id`
  instead of `document.file_path`. The user-visible flow is byte-for
  -byte the same as before this step (Create Parent → upload → Parent
  Detail → "Voir PDF" opens the file) — only the mechanism underneath
  changed, as required.
  `selectParentDocumentFile` was left untouched (still PDF-only via its
  existing picker filter) — this step's brief was "keep existing
  frontend behavior" and fix storage/opening, not broaden what file
  types the create flow accepts; "support PDF, support images" was read
  (consistent with Step 9.6.7's own reading of the same phrase) as the
  OS-default-viewer opening mechanism already being format-agnostic,
  which it is, both before and after this step.
- **Prompt used**: "PHASE 9.6.8 — FIX PARENT DOCUMENT STORAGE AND PDF
  OPENING" — reported the "Impossible d'ouvrir le document" symptom,
  named the suspected root cause (uncopied original file path),
  instructed to inspect `certificate_service.rs` and the existing
  parent document backend/frontend before coding, required copying the
  file into app-managed storage with a stable stored path, forbade
  touching Children/Dashboard/unrelated PDF generation/the database
  schema (unless absolutely required — it wasn't), and asked for the
  fix to be documented as resolving Known Issues #6/#7.
- **Result**: Completed. `cargo check` — clean. `cargo test` — 157
  passing (151 + 6 new: valid-copy, distinct-files-per-document-type,
  missing-source-file, and three `resolve_parent_document_path` cases
  including the legacy-absolute-path compatibility test). `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, 2495 modules (one
  fewer than the prior build: `@tauri-apps/plugin-opener`'s frontend
  `openPath` is no longer imported by `parent-documents-api.ts`).
  Verified scope: a file-modification-time scan against the previous
  build's completion confirmed only the 7 files listed below changed —
  no file under `src-tauri/src/commands/child_commands.rs`,
  `src-tauri/src/services/child_service.rs`,
  `src-tauri/src/services/certificate_service.rs`,
  `src-tauri/src/services/photo_service.rs`,
  `src-tauri/src/services/pdf_service/`, `dashboard_commands.rs`,
  `dashboard_service.rs`/`models/dashboard.rs`, any file under
  `src-tauri/src/database/migrations/`, or any `src/features/children/`/
  `src/features/dashboard/` file was touched.
- **Files created**: none.
- **Files modified**: `src-tauri/src/services/parent_document_service.rs`
  (`create_parent_document` signature/body, new `resolve_parent_document_path`
  + two private helpers, all tests updated/added),
  `src-tauri/src/commands/parent_document_commands.rs`
  (`create_parent_document_command` gained `app: AppHandle`, new
  `open_parent_document_command`), `src-tauri/src/lib.rs` (registered
  the new command), `src/features/parents/types/parent-document.ts`
  (`file_path` → `source_path`),
  `src/features/parents/api/parent-documents-api.ts` (`openParentDocument`
  now command-based, `openPath` import removed),
  `src/features/parents/pages/new-parent-page.tsx` (both upload call
  sites send `source_path`), `src/features/parents/pages/parent-detail-page.tsx`
  (`handleOpenDocument` passes `document.id`). `PROJECT_STATUS.md`
  updated: Known Issues #6/#7 moved to a new "Resolved by Step 9.6.8"
  section, Current Step/Status, the Step 9.6.7 Completed Features
  bullet, and Next Recommended Step all updated to match. This file
  (adding this entry).
- **Next step**: Only Known Issues #1 (child card phone number vs. rule
  75), #4 (activity feed has no edit/update type), and #5 (`delete_parent`
  is a hard delete) remain open, all independent, longer-term decisions.
  The clearest next functional gap is a Parent Edit page (`useParent` +
  `useUpdateParent`, reusing `ParentForm`'s existing `defaultValues`
  prop), followed by `ChildParent` frontend (API, hooks, UI) to resolve
  the "À compléter" placeholders in `ChildDocumentsTable`. Stopped here
  as instructed — no Edit page, document management UI, child-parent
  linking, or Payments work was started.

## Step 9.7.1 — Create Parent From Child Context With Auto Link

- **Date**: 2026-09-23
- **Phase / Step**: Phase 9 / Step 9.7.1 — the first frontend built on
  top of the `ChildParent` backend layer (`child_parent_repository.rs`/
  `_service.rs`/`_commands.rs`, complete since Steps 9.3.3/9.4.3/9.5.3
  but with zero frontend until now, as flagged in both
  `PROJECT_STATUS.md`'s "Next Recommended Step" and
  `AI_PROJECT_CONTEXT.md`'s remaining-gaps list).
- **Description**: Goal was to let a father or mother be created
  directly from the Child Profile and automatically linked to that
  child — not a general "link any existing parent" UI, and explicitly
  reusing `ParentForm`/`useCreateParent`/the existing create flow rather
  than duplicating parent-creation logic. `child_parent_commands.rs`
  (`add_parent_to_child_command`, `get_child_parents_command`, plus the
  two unused-so-far `get_parent_children_command`/
  `remove_parent_from_child_command`) and `child-documents-table.tsx`/
  `parent-form.tsx`/`new-parent-page.tsx` were read in full first.
  **New frontend module** (`src/features/parents/`, alongside
  `parent_document_*`'s existing frontend — same reasoning: this is
  Parents-module domain even though its first consumer is the Children
  feature): `types/child-parent.ts` (`ChildParent`,
  `AddParentToChildInput`, a narrow `ParentRelation = "Father" | "Mother"`
  union scoped to this flow's own call sites only — `ChildParent.relation`
  itself stays plain `string`, matching the database's unconstrained
  `TEXT` column and `models/child_parent.rs`'s own decision not to lock
  it into a Rust enum); `api/child-parents-api.ts` (wraps the full
  command surface — `addParentToChild`, `getChildParents`,
  `getParentChildren`, `removeParentFromChild` — even though only the
  first two are consumed this step, matching
  `parent-documents-api.ts`'s own precedent of wrapping the whole
  surface before every command has a caller); `hooks/use-add-parent-to-child.ts`
  (mutation hook, byte-for-byte the same shape as
  `useCreateParentDocument`: local `loading`/`error`/`success`, error
  re-thrown for the caller to also catch); `hooks/use-child-parents.ts`
  (race-safe list-fetch hook, same shape as `useParentDocuments`,
  `null`-childId-skips-the-fetch convention included).
  **`child-documents-table.tsx`** (Children feature): gained two new
  required props, `childParents: ChildParent[]` and
  `childParentsLoading: boolean` — this component still never calls
  `invoke()` or any API module itself, it only renders what it's given,
  same as every other prop already there. This is the first
  cross-feature import in the codebase (`import type { ChildParent }
  from "@/features/parents/types/child-parent"` — type-only), justified
  the same way `parent_document_*` living under `parents/` already
  reasons about ownership: one feature owns a relationship's read/write
  API, another is free to consume it. The father/mother rows' old
  permanently-disabled "Voir" + "Module parent à venir" `Tooltip` (the
  original Step 7/rule-74 placeholder, dating from before the Parents
  module existed at all) is gone entirely — replaced by two new local
  components, `ParentRelationStatus` (badge: "Disponible"/green when a
  link of that relation exists, "À compléter"/warning otherwise, a
  `Skeleton` while `childParentsLoading`) and `ParentRelationAction`
  (linked: a real "Voir" — `Eye` icon, rule 61 — to
  `/parents/${link.parent_id}`, reusing Step 9.6.5's existing detail
  page unchanged; not linked: a real "Ajouter le père"/"Ajouter la
  mère" button — `Plus` icon, `variant="default"`, matching
  `ParentsPage`/`ChildrenPage`'s own "Ajouter" button convention — to
  `/parents/new?childId=<id>&relation=Father|Mother`).
  **`child-detail-page.tsx`**: one new `useChildParents(childId)` call,
  its `childParents`/`loading` passed straight through to
  `ChildDocumentsTable`'s two new props. No other change to this page.
  **`new-parent-page.tsx`**: reads `childId`/`relation` via
  `useSearchParams` (react-router). When both are present and valid
  (`childId` parses as a number): the `PageHeader` title/subtitle and
  the back button's label adapt ("Ajouter le père"/"Ajouter la mère",
  "Ce parent sera automatiquement lié à l'enfant en tant que
  père/mère.", "Retour à la fiche de l'enfant") via two small
  `Record<string, string>` lookup tables — kept local to this file
  since nothing else needs them. After `createParent` succeeds (and
  after the identical, already-existing optional document-upload step),
  a new step calls `useAddParentToChild` with `{ child_id: childId,
  parent_id: parent.id, relation }` — placed after the document uploads
  so linking failure never blocks or reverts a successful upload, and
  wrapped the same non-blocking way those uploads already are (a
  `console.error` + `toast.warning`, never rolling back the already
  -created parent). Finally, navigation goes to `/children/${childId}`
  instead of `/parents` — `ChildDetailPage` remounts and its own
  `useChildParents` re-fetches, so the new link appears without any
  hand-patched local state (same rule-54 convention `NewChildPage`/
  `NewParentPage` already follow for their own entities). Reached
  *without* `childId`/`relation` (the ordinary "Ajouter un parent" entry
  point from `ParentsPage`), every one of these branches is a no-op —
  this step made no change to that flow's behavior at all, verified by
  re-reading the diff against Step 9.6.8's version line by line.
- **Prompt used**: "PHASE 9.7.1 — CREATE PARENT FROM CHILD CONTEXT WITH
  AUTO LINK" — specified the exact user flow (an "Ajouter le
  père"/"Ajouter la mère" button on Child Detail when that relation
  isn't linked yet, navigating to parent creation with `childId`/
  `relation`, auto-calling `addParentToChild` after creation, returning
  to Child Detail), explicitly said the backend already exists and not
  to recreate it, required reusing `ParentForm`/`useCreateParent`/the
  existing create flow without duplicating logic, and forbade touching
  database/migrations/repositories/services/commands/Dashboard/PDF —
  frontend-only unless "absolutely required" (it wasn't).
- **Result**: Completed. `cargo check` — clean. `cargo test` — 157
  passing, identical to Step 9.6.8, confirming zero backend impact (no
  `.rs` file was touched — verified both by re-reading every edit made
  this step and by a file-modification-time scan: every changed
  `src-tauri/src/*.rs` file predates this step's edit window). `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, 2498 modules (up
  from 2495 the prior build — the 4 new frontend files becoming
  reachable). A modification-time scan (`stat` on each touched file)
  confirmed all 7 changed files fall inside one ~2.5-minute window this
  session, with no `src-tauri/` file inside that window at all.
- **Files created**: `src/features/parents/types/child-parent.ts`,
  `src/features/parents/api/child-parents-api.ts`,
  `src/features/parents/hooks/use-add-parent-to-child.ts`,
  `src/features/parents/hooks/use-child-parents.ts`.
- **Files modified**: `src/features/parents/pages/new-parent-page.tsx`
  (query-param-aware title/subtitle/back button, auto-link step,
  context-aware navigation), `src/features/children/components/child-documents-table.tsx`
  (`ChildParent`-driven father/mother rows replacing the old disabled
  tooltip, two new props, two new local sub-components), `src/features/children/pages/child-detail-page.tsx`
  (`useChildParents` call, two new props passed to
  `ChildDocumentsTable`). `PROJECT_STATUS.md` updated: Current
  Phase/Step/Status, a new Completed Features bullet, and Next
  Recommended Step all updated to match. This file (adding this entry).
- **Next step**: The remaining `ChildParent` linking gaps are: linking
  an *already-existing* parent to a child (this step only covers
  creating a brand-new one), a way to remove a link
  (`removeParentFromChild` is wrapped in `child-parents-api.ts` but has
  no UI button anywhere), and showing the linked parent's name inline
  on the row instead of only behind "Voir" (would need either a
  denormalized name on `ChildParent` or a per-row `getParentById` call
  — a real design decision, not made this step). A Parent Edit page
  remains the other standing gap. Stopped here as instructed — no Edit
  page, link-removal UI, existing-parent-linking UI, or Payments work
  was started.

## Step 9.7.2 — Associate Existing Parent With Child

- **Date**: 2026-09-23
- **Phase / Step**: Phase 9 / Step 9.7.2 — closes the "no linking an
  *existing* parent" gap that Step 9.7.1's own "Next step" section
  explicitly named as still open.
- **Description**: Goal was a second path alongside Step 9.7.1's
  "create a new father/mother": pick one of the parents already in the
  database and link that instead, without ever creating a duplicate
  `Parent` row or touching the existing one. `add-parent-to-child`'s
  Step 9.7.1 files (`child-parents-api.ts`, `use-add-parent-to-child.ts`,
  `use-child-parents.ts`, `new-parent-page.tsx`), `parents-page.tsx`/
  `parents-table.tsx`/`parents-toolbar.tsx`/`parents-pagination.tsx`
  (the existing list/search/pagination pattern to reuse), and
  `src/components/ui/dialog.tsx` (unused anywhere in the app until this
  step) were all read in full first.
  **`parent-selector.tsx`** (new, `src/features/parents/components/`):
  `ParentSelector`, a self-contained "pick an existing Parent"
  component. Search (`ParentsToolbar`, reused with zero changes) +
  pagination (`ParentsPagination`, reused with zero changes) around
  `useParents` (reused with zero changes) — sorted by `last_name`/`asc`,
  no sort-column UI exposed (a selector doesn't need one). A new table
  (this component's own JSX — not `ParentsTable`, since the required
  column order, "Nom, Prénom, Téléphone, Email, Profession, Action", and
  the action itself both differ from `ParentsTable`'s "Prénom, Nom, ...,
  Voir/Modifier"; only the *data fetching* is reused, never duplicated).
  Each row's "Associer" button calls `useAddParentToChild` (Step 9.7.1,
  imported unchanged) with `{ child_id: childId, parent_id: parent.id,
  relation }` — this is the *only* write this component performs: no
  `createParent`/`updateParent` call exists anywhere in this file, so a
  `Parent` record can structurally never be duplicated or modified by
  this flow, only linked. A single `associatingId` state tracks which
  row is in flight (disabling every "Associer" button while one request
  is pending, showing a spinner on that specific row) — same pattern
  `ChildDocumentsTable`'s `pendingAction` already uses for its own
  document actions. Loading state: a handful of `Skeleton` bars (not
  `ParentsTableSkeleton`, since its header labels are in the other
  column order). Empty state: `EmptyState`, "Aucun résultat" when a
  search is active vs. "Aucun parent enregistré... créez d'abord un
  parent" otherwise — matching `ParentsPage`'s own branching exactly.
  Association failure shows a `toast.error` (the backend's `Validation`
  message when there is one — e.g. a duplicate-relation `UNIQUE`
  constraint surfaces as `AppError::Database` today, per Step 9.4.3's
  own documented precedent, so it falls back to the generic French
  message — no new error-translation pattern was invented here) without
  closing the selector, so the user can immediately try a different
  parent.
  **`add-parent-dialog.tsx`** (new, `src/features/parents/components/`):
  `AddParentDialog`, the new "Ajouter le père"/"Ajouter la mère" entry
  point, replacing Step 9.7.1's plain `Link`-to-`NewParentPage` button.
  Built on this app's existing `Dialog`/`DialogTrigger`/`DialogContent`/
  `DialogHeader`/`DialogTitle`/`DialogDescription`/`DialogFooter`
  primitives (`src/components/ui/dialog.tsx`, shadcn-generated on Base
  UI per rule 16 — already present in the codebase but with zero
  consumers before this step). A small two-mode state machine, reset to
  "choice" every time the dialog closes: **"choice"** shows two buttons
  — "Créer un nouveau père"/"Créer une nouvelle mère" (a `Link` to
  `/parents/new?childId=<id>&relation=Father|Mother`, i.e. Step 9.7.1's
  flow, completely unchanged) and "Associer un père existant"/"Associer
  une mère existante" (switches this same dialog to **"select"**, which
  renders `ParentSelector` plus a "Retour" button back to "choice").
  French wording is looked up from a small `RELATION_TEXT` record keyed
  by `"Father"`/`"Mother"` rather than built by string concatenation —
  necessary since French grammar differs by gender ("un nouveau
  père" vs. "une nouvelle mère", "un père existant" vs. "une mère
  existante"), which a single `{relationLabel}` placeholder could not
  produce correctly for both.
  **`child-documents-table.tsx`**: `ParentRelationAction`'s unlinked
  branch no longer renders a `Link`-based "Ajouter" button directly —
  it renders `<AddParentDialog childId={...} relation={...}
  triggerAriaLabel={...} onAssociated={onChildParentsChanged} />`
  instead (this file's first *value* cross-feature import from the
  Parents feature — Step 9.7.1 had already established a *type-only*
  cross-feature import for `ChildParent`, so this extends rather than
  introduces the pattern, on the same "one feature owns the
  relationship's API, another consumes it" reasoning). `ChildDocumentsTable`
  gained one new required prop, `onChildParentsChanged: () => void` —
  the `Plus` icon import (previously used by the now-removed inline
  "Ajouter" button) was removed as unused; `AddParentDialog` renders its
  own `Plus` icon on its trigger instead.
  **`child-detail-page.tsx`**: destructures `reload` from its existing
  `useChildParents(childId)` call (renamed locally to
  `reloadChildParents`) and passes it straight through as
  `onChildParentsChanged` — so a successful "Associer" click re-fetches
  the child's `child_parents` links and the row updates immediately,
  with no navigation and no full-page remount (unlike the "create new"
  path, which necessarily leaves and re-enters this page).
- **Prompt used**: "PHASE 9.7.2 — ASSOCIATE EXISTING PARENT WITH CHILD"
  — specified the exact two-choice user flow from Child Detail
  ("Créer un nouveau père/mère" vs. "Associer un père/mère existant(e)"),
  the existing-parent selection table's exact columns (Nom, Prénom,
  Téléphone, Email, Profession, Action) and its "Associer" action,
  required reusing the Parent list API/`useParents`/the child-parent
  API/`useAddParentToChild` without duplicating any API logic, named a
  reusable `ParentSelector` component with search/display/associate
  -button/loading/empty-state features, explicitly forbade creating or
  duplicating a `Parent` record (relation-only), and forbade touching
  database/migrations/repositories/services/commands/Dashboard/PDF —
  frontend-only unless "absolutely required" (it wasn't).
- **Result**: Completed. `cargo check` — clean. `cargo test` — 157
  passing, identical to Step 9.7.1, confirming zero backend impact (no
  `.rs` file was touched — verified both by re-reading every edit made
  this step and by a file-modification-time scan: no `src-tauri/src/*.rs`
  file falls inside this step's edit window). `npx tsc --noEmit` —
  clean on the first pass. `npx vite build` — succeeded, 2521 modules
  (up from 2498 the prior build — the new `Dialog` primitive and the
  two new components becoming reachable for the first time). A
  `stat`-based modification-time scan confirmed all 4 changed frontend
  files fall inside one ~1-minute window this session.
- **Files created**: `src/features/parents/components/parent-selector.tsx`,
  `src/features/parents/components/add-parent-dialog.tsx`.
- **Files modified**: `src/features/children/components/child-documents-table.tsx`
  (`ParentRelationAction`'s unlinked branch now renders `AddParentDialog`,
  new `onChildParentsChanged` prop, unused `Plus` import removed),
  `src/features/children/pages/child-detail-page.tsx` (`reload` from
  `useChildParents` passed through as `onChildParentsChanged`).
  `PROJECT_STATUS.md` updated: Current Phase/Step/Status, a new
  Completed Features bullet, and Next Recommended Step all updated to
  match. This file (adding this entry).
- **Next step**: The remaining `ChildParent` linking gap is removing a
  link — `removeParentFromChild` has been wrapped in
  `child-parents-api.ts` since Step 9.7.1 but still has no UI button
  anywhere (presumably a small "Retirer" action next to the existing
  "Voir" once a link exists). Showing the linked parent's name inline
  on the row (instead of only behind "Voir") remains a real design
  decision, not made this step. A Parent Edit page remains the other
  standing gap. Stopped here as instructed — no Edit page, link-removal
  UI, or Payments work was started.

## Step 9.7.3 — Parent Relationship Management

- **Date**: 2026-09-24
- **Phase / Step**: Phase 9 / Step 9.7.3 — closes the "removing a link"
  gap Step 9.7.2's own "Next step" section explicitly named as still
  open, plus adds a "replace" action neither 9.7.1 nor 9.7.2 covered.
- **Description**: Goal was full relationship management from the Child
  Profile once a father/mother is linked: dissociate (remove the link,
  keep the parent), and replace (link a different parent, remove the
  old link) — both explicitly required to touch only `child_parents`,
  never the `Parent`/`Child`/`ParentDocument` records. Before writing
  anything, re-read `child_parent_commands.rs`/`child_parent_service.rs`
  to confirm `remove_parent_from_child_command` and
  `add_parent_to_child_command` already existed and needed no changes
  (they did — both complete and unmodified since Steps 9.4.3/9.5.3),
  and re-read `child-parents-api.ts`, `parent-selector.tsx`,
  `add-parent-dialog.tsx`, `child-documents-table.tsx` in full.
  **New hook**: `src/features/parents/hooks/use-remove-parent-from-child.ts`
  (`useRemoveParentFromChild`) — byte-for-byte the same shape as
  `useAddParentToChild` (Step 9.7.1), wrapping the *existing*
  `removeParentFromChild` from `child-parents-api.ts` (wrapped there
  since Step 9.7.1's full-command-surface convention, but never
  consumed by anything until now).
  **New component, `dissociate-parent-dialog.tsx`**
  (`DissociateParentDialog`): a confirmation step — reusing the same
  `Dialog`/`DialogContent`/`DialogHeader`/`DialogTitle`/
  `DialogDescription`/`DialogFooter`/`DialogTrigger` primitives
  `AddParentDialog` already introduced in Step 9.7.2 — in front of
  `useRemoveParentFromChild(link.id)`. Confirmation text is generic
  ("ce père"/"cette mère" via a small `DISSOCIATE_TEXT` record, not the
  parent's actual name) deliberately: fetching a name here would mean a
  new per-row `getParentById` call, and the existing "Voir" button
  already lets an unsure user see exactly who they're about to
  dissociate. Trigger button uses `variant="destructive"` (red) — the
  first genuine "remove" action in this app, so the first real
  application of rule 62's reserved destructive color (every prior
  "remove"-adjacent thing, like children's `archive_child`, has no
  frontend button yet).
  **New component, `replace-parent-dialog.tsx`** (`ReplaceParentDialog`):
  opens `ParentSelector` *directly*, with no "create new" choice first
  — this step's own spec described the flow as "Click button → Open
  ParentSelector component" for replace, unlike `AddParentDialog`'s
  two-choice flow for a brand-new relation. Passes `ParentSelector` a
  new optional prop, `excludeParentId={currentLink.parent_id}`, so the
  parent already holding that relation can't be picked as their own
  replacement (would otherwise fail against the `UNIQUE(child_id,
  parent_id, relation)` constraint with a generic, unhelpful error).
  **Sequencing is the one subtle design decision this step made**: when
  the user picks a replacement, `ParentSelector`'s own
  `useAddParentToChild` creates the *new* `child_parents` row first;
  only once that succeeds does `ReplaceParentDialog`'s
  `handleAssociated` call `useRemoveParentFromChild` to remove the
  *old* row. Create-then-remove (not remove-then-create) means a
  failure on the removal half — surfaced as a non-blocking
  `toast.warning`, "Le nouveau parent a été associé, mais l'ancien lien
  n'a pas pu être retiré" — can never leave the child with zero
  fathers/mothers; at worst, briefly, two. This mirrors the same
  "a later step failing never rolls back an already-successful earlier
  step" convention already established by `NewParentPage`'s document
  uploads (Step 9.6.6) and Step 9.7.1's auto-link.
  **`parent-selector.tsx`**: gained the `excludeParentId?: number`
  prop above — a `useMemo`'d `visibleItems` filters `data.items`
  client-side before rendering/counting results; documented inline as
  a deliberate cosmetic tradeoff (the one page containing the excluded
  parent may show one row fewer than `page_size`) preferred over a
  backend `exclude_parent_id` query parameter, since this step's brief
  said not to touch the backend unless required, and it wasn't.
  **`child-documents-table.tsx`**: `ParentRelationAction`'s linked
  branch now renders three buttons — the existing "Voir", plus the two
  new dialogs — inside a `flex flex-wrap justify-end gap-2` row (same
  wrapping convention the certificate/attestation/card rows' multi
  -button cells already use). The prop previously named `onAssociated`
  was renamed to `onChanged` (it now fires after an association, a
  replace, *or* a dissociation, not just the one case it was named
  for), and two new explicit aria-label props were added
  (`replaceAriaLabel`, `dissociateAriaLabel`) — built per-row at the
  call site like `addAriaLabel`/`viewAriaLabel` already were, since
  French grammar differs by gender ("le père" vs. "la mère") in a way
  a single generic template can't produce correctly for both rows.
- **Prompt used**: "PHASE 9.7.3 — PARENT RELATIONSHIP MANAGEMENT" —
  specified three actions (Dissocier, Remplacer le père, Remplacer la
  mère) with their exact flows and button labels, the hard business
  rule that these operations must only ever modify `child_parents` and
  never delete a `Parent`/`Child`/`ParentDocument`, required reusing
  `ParentSelector`/`AddParentDialog`/`useParents`/`useChildParents`/
  `useAddParentToChild` and creating only missing hooks/components,
  explicitly asked to first verify `remove_parent_from_child_command`/
  `add_parent_to_child_command` already existed and reuse them, and
  forbade touching database/migrations/repositories/services/commands/
  Dashboard/PDF unless absolutely required (it wasn't).
- **Result**: Completed. `cargo check` — clean. `cargo test` — 157
  passing, identical to Step 9.7.2, confirming zero backend impact (no
  `.rs` file was touched — verified both by re-reading every edit made
  this step and by a file-modification-time scan: no `src-tauri/src/*.rs`
  file falls inside this step's edit window). `npx tsc --noEmit` —
  clean on the first pass. `npx vite build` — succeeded, 2524 modules
  (up from 2521 the prior build — the new hook and two new components
  becoming reachable). A `stat`-based modification-time scan confirmed
  all 5 changed files fall inside one ~1.5-minute window this session.
- **Files created**: `src/features/parents/hooks/use-remove-parent-from-child.ts`,
  `src/features/parents/components/dissociate-parent-dialog.tsx`,
  `src/features/parents/components/replace-parent-dialog.tsx`.
- **Files modified**: `src/features/parents/components/parent-selector.tsx`
  (new optional `excludeParentId` prop + client-side filtering),
  `src/features/children/components/child-documents-table.tsx`
  (`ParentRelationAction`'s linked branch renders "Voir" +
  `ReplaceParentDialog` + `DissociateParentDialog`; `onAssociated` →
  `onChanged`; two new aria-label props). `PROJECT_STATUS.md` updated:
  Current Phase/Step/Status, a new Completed Features bullet, and Next
  Recommended Step all updated to match. This file (adding this entry).
- **Relationship safety**: both new actions call only the pre-existing
  `remove_parent_from_child_command`/`add_parent_to_child_command`.
  Neither deletes/modifies a `Parent` row, a `Child` row, or a
  `ParentDocument` row — `useRemoveParentFromChild` deletes exactly one
  `child_parents` row by its own primary key
  (`child_parent_repository::remove_parent_from_child`'s own doc
  comment and Step 9.3.3's dedicated backend test already prove this
  table's foreign keys only cascade *into* it, never out of it, so
  deleting one of its rows is structurally incapable of touching
  anything else). `useAddParentToChild` only ever inserts a
  `child_parents` row (Step 9.7.1). No code path in either new
  component calls `deleteParent`, `updateParent`, `createParent`, or
  any `parent-documents-api.ts`/`children-api.ts` function.
- **Next step**: `ChildParent` linking UI is now functionally complete
  for the Child Profile's own needs (create, associate, replace,
  dissociate). Remaining polish, lower priority: showing the linked
  parent's name inline on the row instead of only behind "Voir" (needs
  either a denormalized name on `ChildParent` or a per-row
  `getParentById` call — still a real design decision, not made this
  step); a `ParentDetailPage`-side view of which children a parent is
  linked to (`getParentChildren` has been wrapped since Step 9.7.1 but
  still has no consumer). A Parent Edit page remains the other standing
  gap. Stopped here as instructed — no Payments, Attendance,
  Notifications, or other module work was started.

## Step 9.8 — Parent Edit Page

- **Date**: 2026-09-24
- **Phase / Step**: Phase 9 / Step 9.8 — closes the "Parent Edit page
  remains the other standing gap" item Step 9.7.3's own "Next step"
  section named explicitly.
- **Description**: Goal was to let a parent's own information be
  edited, following `EditChildPage`'s established pattern exactly and
  reusing `ParentForm`/`useParent`/`useUpdateParent` without duplicating
  any form logic. `edit-child-page.tsx` and `child-form-mapper.ts` were
  re-read in full first, then `use-parent.ts` and `use-update-parent.ts`
  — both already existed, complete, built in earlier Parents-module
  steps (foundational work ahead of any consumer, the same "hook before
  its first caller" pattern this project has followed since
  `parent_repository.rs` predated `parent_service.rs`) but never
  actually called by anything until this step.
  **New file, `parent-form-mapper.ts`** (`src/features/parents/lib/`):
  `toParentFormValues` (a loaded `Parent` → the form's
  `Partial<ParentFormValues>`, `null` → `""` for the four optional
  fields) and `toParentMutationInput` (validated form values → the
  shape both `create_parent`/`update_parent` expect, `""` → `undefined`
  via a `blankToUndefined` helper) — a direct structural mirror of
  `child-form-mapper.ts`'s `toChildFormValues`/`toChildMutationInput`,
  including reusing the "one mapper serves both create and update"
  trick since `CreateParentInput`/`UpdateParentInput` are structurally
  identical (already documented as such in `types/parent.ts`).
  **New file, `edit-parent-page.tsx`** (`EditParentPage`,
  `src/features/parents/pages/`): same shape as `EditChildPage` —
  loading/not-found/error/loaded branches driven by `useParent(parentId)`,
  a local `submitting` boolean (not the hook's own `loading`) guarding
  against double-submit per rule 53, exactly because the compound
  update-then-attach-documents operation needs to stay "in flight" for
  longer than the single `updateParent` call the hook's `loading` would
  track. `ParentForm` is rendered **unchanged**, passed
  `defaultValues={toParentFormValues(parent)}` — same `defaultValues`
  prop the component was deliberately built with in Step 9.6.4/9.6.5,
  never forked into a second "edit" variant (rule 50). On submit: `updateParent(parentId,
  toParentMutationInput(values))` first (required, blocking); if it
  succeeds, any picked identity/authorization document is attached
  afterward via the already-existing `useCreateParentDocument`, each
  independently, non-blocking on failure (`toast.warning`, the base
  update is never undone) — the exact pattern `EditChildPage` already
  uses for a replacement photo/certificate. On success: `toast.success`
  + `navigate(`/parents/${parentId}`)` (Parent Detail, which remounts
  and re-fetches via its own `useParent` — rule 54, never a hand
  -patched local update), matching this step's specified user flow
  ("Save → Return to Parent Detail page") exactly. On failure: the
  backend's `Validation` message when there is one, a generic French
  fallback otherwise — same convention as every other mutation in this
  app.
  **Editable fields are exactly the 7 named in this step's spec**
  (`first_name`/`last_name`/`phone`/`secondary_phone`/`email`/
  `address`/`profession`). `id`/`created_at`/`updated_at` are never
  rendered as inputs — `update_parent_command` (unchanged since Step
  9.5.1) has no parameter for any of them, so there is no code path
  through which this page could send a different value, the same
  guarantee `EditChildPage` already relies on for
  `registration_number`. Child-parent relationships are completely out
  of this page's scope, as instructed — nothing in `edit-parent-page.tsx`
  reads or writes `child_parents`; that stays exclusively on the Child
  Profile (`ReplaceParentDialog`/`DissociateParentDialog`, Step 9.7.3).
  **`App.tsx`**: one new import, one new `<Route path="/parents/:id/edit"
  element={<EditParentPage />} />`, placed directly after
  `/parents/:id` — the same relative position `/children/:id/edit`
  holds after `/children/:id`.
  **`parents-table.tsx`**: `ParentRowActions`'s "Modifier" button
  changed from a permanently-disabled `Button` wrapped in a `Tooltip`
  ("Modification à venir", present since Step 9.6.5) to a real `Link`
  to `/parents/${parent.id}/edit` — matching `ChildRowActions`'s
  `Eye`/`Pencil` icon convention (rule 61) exactly, the same change
  already made to "Voir" back in Step 9.6.5. The now-unused `Tooltip`/
  `TooltipContent`/`TooltipTrigger` import was removed from this file.
- **Prompt used**: "PHASE 9.8 — PARENT EDIT PAGE" — specified the exact
  user flow (Parents list → "Modifier" → `/parents/:id/edit` → edit
  form → Save → return to Parent Detail), the 7 editable fields and the
  3 fields (plus child relationships) that must stay uneditable,
  required reusing `ParentForm`/`useParent`/`useUpdateParent` without
  duplicating form logic, required following `EditChildPage`'s pattern,
  and forbade touching database/migrations/repositories/services/
  commands/the Children module/Dashboard/PDF.
- **Result**: Completed. `cargo check` — clean. `cargo test` — 157
  passing, identical to Step 9.7.3, confirming zero backend impact (no
  `.rs` file was touched — verified both by re-reading every edit made
  this step and by a file-modification-time scan). `npx tsc --noEmit`
  — clean on the first pass. `npx vite build` — succeeded, 2527 modules
  (up from 2524 the prior build — `EditParentPage`/`parent-form-mapper.ts`
  becoming reachable). A `stat`-based modification-time scan confirmed
  all 4 changed files fall inside one ~45-second window this session,
  and confirmed separately that no file under `src/features/children/`
  falls inside that same window (the Children module was genuinely
  untouched, not just unintentionally spared).
- **Files created**: `src/features/parents/lib/parent-form-mapper.ts`,
  `src/features/parents/pages/edit-parent-page.tsx`.
- **Files modified**: `src/App.tsx` (1 new import, 1 new
  `<Route path="/parents/:id/edit">`),
  `src/features/parents/components/parents-table.tsx` ("Modifier"
  button enabled as a real link; unused `Tooltip` import removed).
  `PROJECT_STATUS.md` updated: Current Phase/Step/Status, a new
  Completed Features bullet, and Next Recommended Step all updated to
  match. This file (adding this entry).
- **Next step**: The Parents module has reached feature parity with
  Children for every CRUD-level operation now (`delete_parent` remains
  the one deliberate, documented exception — Known Issue #5, unrelated
  to Edit). Remaining gaps are lower-priority polish: showing the
  linked parent's name inline on the Child Profile row instead of only
  behind "Voir", and a `ParentDetailPage`-side view of which children a
  parent is linked to (`getParentChildren` wrapped since Step 9.7.1,
  still no consumer). Stopped here as instructed — no child-relationship
  editing on this page, no Payments/Attendance/Notifications work, no
  other module work was started.

## Phase 10.1 — Employee Management Foundation

- **Date**: 2026-09-24
- **Phase / Step**: Phase 10 / Step 10.1 — the first module of a new
  phase, opened by an explicit business requirement: "the daycare needs
  employee management before creating classes/groups... employees will
  later be assigned as responsible teachers for classes."
- **Description**: Goal was a full CRUD foundation for a new `Employee`
  entity — first_name/last_name/phone/email/address/employee_type —
  following the exact same `database → models → repositories → services
  → commands → frontend API → hooks → pages` layering every prior
  entity in this project uses, no layer skipped, and explicitly
  forbidding any change to Children/Parents/Dashboard/PDF. Before
  writing anything, `parent_repository.rs`/`parent_service.rs`/
  `parent_commands.rs`/`models/parent.rs`/`models/child.rs` (for the
  `Gender`/`ChildStatus` enum pattern), `migrations.rs`, and the full
  `src/features/parents/` tree were re-read in full, since this step
  mirrors that module's shape almost line-for-line.
  **Database**: `migrations/0005_create_employees.sql` creates
  `employees` (id, first_name, last_name, phone NOT NULL, email,
  address, employee_type NOT NULL, created_at, updated_at) — no status/
  lifecycle column, the same deliberate schema decision already made
  for `parents` in migration 0004 (this phase only needs a hard
  `delete_employee`, not an archived state). Indexed on `last_name` and
  `employee_type` (the latter specifically for "teachers can be
  filtered easily"). **One real design decision**: `employee_type` got
  a `CHECK (employee_type IN ('TEACHER', 'RECEPTION', 'AIDE',
  'CLEANING', 'DIRECTOR', 'OTHER'))` constraint at the database level —
  unlike `child_parents.relation`/`parent_documents.document_type`
  (deliberately left open `TEXT`, since those were only ever given as
  *examples*), this requirement named an *exact* list with `OTHER` as
  an explicit catch-all, the same shape `children.gender`/
  `children.status` already use, so it was treated as a closed,
  bounded set, not an open one. Registered as migration 5 in
  `migrations.rs`, with new tests: `migration_5_creates_the_expected_schema`,
  `migration_5_does_not_disturb_existing_parents_rows`,
  `invalid_employee_type_is_rejected`,
  `every_documented_employee_type_is_accepted`.
  **Model**: `models/employee.rs` — `Employee` struct plus
  `EmployeeType`, a proper Rust enum (`Teacher`/`Reception`/`Aide`/
  `Cleaning`/`Director`/`Other`) with `ToSql`/`FromSql` and a
  `parse()`/`as_str()` pair, mirroring `Gender`/`ChildStatus` in
  `models/child.rs` exactly — the database-level decision above and the
  Rust-level one are the same decision made twice, consistently.
  **Repository** (`employee_repository.rs`): `create_employee`,
  `get_employee_by_id`, `update_employee`, `delete_employee`,
  `list_employees` (the 5 functions this step's own spec named
  explicitly), plus `resolve_sort_column` — mirrors
  `parent_repository.rs`'s exact shape (`NewEmployee`/`UpdatedEmployee`/
  `EmployeeListFilter`, same `SELECT_COLUMNS`/row-mapper/`escape_like`
  pattern, same sort-column whitelist convention, rule 40). One
  addition beyond `ParentListFilter`: `EmployeeListFilter.employee_type:
  Option<EmployeeType>`, AND-combined with the search condition in
  `list_employees`'s `WHERE` clause — this directly implements "ensure
  teachers can be filtered easily" at the data layer, ready for a
  future Class module to call. `delete_employee` is a hard delete
  (`employees` has no status column, mirroring `delete_parent`'s
  already-documented rule-38 tension) but — unlike `delete_parent` —
  has zero cascade implications to reason about: no other table
  references `employees.id` yet in this phase (no employee documents,
  no class assignments), so it's a plain leaf-row removal with no
  `ON DELETE CASCADE` to verify. 12 tests.
  **Service** (`employee_service.rs`): `CreateEmployeeInput`/
  `UpdateEmployeeInput`/`ListEmployeesInput`, `validate_employee_fields`
  (required `first_name`/`last_name`/`phone`/`employee_type`, phone
  character-set/length via a duplicated `validate_phone` — same
  documented tradeoff `parent_service.rs` already made from
  `child_service.rs`, now made a third time from `parent_service.rs`
  itself — and a `parse_employee_type` that turns
  `EmployeeType::parse`'s plain `String` error into
  `AppError::Validation`, the same translation `child_service.rs`
  already applies to `Gender::parse`/`ChildStatus::parse`), and
  `list_employees` (defaults, page-size cap, sort-column/direction
  whitelist checks — reusing `child_repository::resolve_sort_direction`
  directly, same as `parent_service.rs` does, not duplicating it — plus
  parsing an optional `employee_type` filter string). No email-format
  regex invented (same "no precedent anywhere in this codebase"
  reasoning `parent_service.rs` already documented). 24 tests.
  **Commands** (`employee_commands.rs`): `create_employee_command`,
  `get_employee_by_id_command`, `list_employees_command`,
  `update_employee_command`, `delete_employee_command` — thin
  `lock_connection` + service-call wrappers, reusing
  `child_commands::lock_connection` directly (already `pub(crate)` for
  exactly this purpose, the established pattern every command module
  follows). Registered in `lib.rs`'s `invoke_handler!`, directly after
  the `child_parent_commands` block.
  **Frontend**: a complete new `src/features/employees/` tree mirroring
  `src/features/parents/` entity-for-entity. `types/employee.ts`
  (`Employee`, `EmployeeType` union, `PagedResult<T>`/`SortDirection`
  kept self-contained per this project's established per-feature
  convention, `CreateEmployeeInput`/`UpdateEmployeeInput`/
  `EmployeesListParams`/`EmployeeApiError`). `api/employees-api.ts`
  wraps all 5 commands — the exact `createEmployee`/`getEmployeeById`/
  `listEmployees`/`updateEmployee`/`deleteEmployee` names this step's
  spec listed. Hooks: `useEmployees`/`useEmployee`/`useCreateEmployee`/
  `useUpdateEmployee`/`useDeleteEmployee` — the exact 5 this step's spec
  listed, each a direct structural mirror of its Parents-feature
  counterpart (`useDeleteEmployee` built with no consumer yet, same
  "hook before its first caller" precedent `useDeleteParent` itself
  already set). `hooks/use-debounced-value.ts` duplicated again (now a
  fourth copy across Children/Parents/Employees — deliberate, same
  self-contained-feature reasoning each prior copy documented).
  Components: `EmployeesToolbar`/`EmployeesPagination` (search-only,
  no status filter — `employees` has none, same as `parents`),
  `EmployeesTable`/`EmployeesTableSkeleton` (columns Nom/Prénom/
  Téléphone/Email/Type/Actions, exactly this step's spec, "Voir"/
  "Modifier" both real `Link`s from the start — unlike the Parents
  module's own multi-step phased rollout across Steps 9.6.3–9.8, this
  foundation ships full list-page CRUD UI in one step since nothing
  forced a staged rollout here), `EmployeeForm` (mirrors `ParentForm`
  minus its "Documents" card — employees have no document entity in
  this phase — plus a required `employee_type` `Select` using
  `Controller` and an explicit `SelectValue` label-formatting function,
  matching `ChildForm`'s `gender`/`status` `Select` pattern exactly,
  rule 52), `EmployeeDetailCard` (mirrors `ParentDetailCard`). Pages:
  `EmployeesPage` (list + "Ajouter un employé", exact wording from this
  step's spec), `NewEmployeePage`, `EmployeeDetailPage` ("Voir"),
  `EditEmployeePage` ("Modifier") — the latter three mirroring
  `NewParentPage`/`ParentDetailPage`/`EditParentPage` respectively.
  `lib/employee-format.ts` (`EMPLOYEE_TYPE_LABELS`, rule 45/52 — visible
  labels French, internal values English: "Enseignant(e)"/
  "Réceptionniste"/"Aide"/"Femme de ménage"/"Directeur/Directrice"/
  "Autre"). This step's own spec informally listed the selector options
  as "Teacher/Reception/Aide/Femme de ménage/Director/Other" — read as
  a rough description of the *set*, not literal UI copy, since
  CLAUDE.md rule 4 requires all visible text to be French with no
  documented exception, and two of those six items were already French
  in the spec itself. `lib/employee-form-mapper.ts`
  (`toEmployeeFormValues`/`toEmployeeMutationInput`, mirroring
  `parent-form-mapper.ts`). `App.tsx`: 4 new routes (`/employees`,
  `/employees/new`, `/employees/:id`, `/employees/:id/edit`) and
  `/employees` removed from the placeholder-routing filter — it was
  already a `navItems` entry pointing at `PlaceholderPage` since Step
  2, the same way `/parents` was carved out from that same filter
  before it.
- **Prompt used**: "PHASE 10.1 — EMPLOYEE MANAGEMENT FOUNDATION" —
  named the business driver (classes will need a responsible teacher),
  the 6 employee types (Teacher/Reception/Aide/Cleaning staff/Director/
  Other) with an explicit "must remain compatible with future
  expansion, do not hard-code only Teacher," the full layer list to
  create (model/repository with 5 named functions/service/commands),
  the business rule that delete must never accidentally delete related
  data and must not touch children/parents/documents/dashboard/PDF, the
  full frontend structure (types/api/hooks/components/pages) with named
  API functions and named hooks, the list page's exact columns/actions/
  "Ajouter un employé" button, the form's exact fields and type
  selector, the future requirement that employee type must be
  available and teachers filterable, and an explicit "strictly do not
  implement: Classes, Attendance, Payments, Scheduling."
- **Result**: Completed. `cargo check` — clean, both before and after a
  second confirmation run. `cargo test` — 197 passing (157 + 40 new: 12
  repository, 24 service, 4 migration), zero failures. `npx tsc
  --noEmit` — clean on the first pass despite the large amount of new
  code. `npx vite build` — succeeded, 2545 modules (up from 2527 the
  prior build). Scope verified two ways: a `find -newermt` scan against
  a set of explicitly-named protected files (all Children commands/
  services/repositories, `dashboard_commands.rs`, `pdf_service.rs`,
  `parent_commands.rs`, `parent_repository.rs`, `parent_service.rs`,
  every file under `src/features/children/`, `src/features/parents/`,
  `src/pages/`) returned empty, and a full `find` over `src/`+
  `src-tauri/src/` for anything touched in this step's edit window
  returned *exactly* the 25 new Employee files plus the 7 expected
  minimal registration edits (`mod.rs` × 4, `migrations.rs`, `lib.rs`,
  `App.tsx`) — nothing else.
- **Files created** (25): `src-tauri/src/database/migrations/0005_create_employees.sql`,
  `src-tauri/src/models/employee.rs`,
  `src-tauri/src/repositories/employee_repository.rs`,
  `src-tauri/src/services/employee_service.rs`,
  `src-tauri/src/commands/employee_commands.rs`,
  `src/features/employees/types/employee.ts`,
  `src/features/employees/api/employees-api.ts`,
  `src/features/employees/hooks/{use-employees,use-employee,use-create-employee,use-update-employee,use-delete-employee,use-debounced-value}.ts`,
  `src/features/employees/components/{employees-toolbar,employees-table,employees-pagination,employee-form,employee-detail-card}.tsx`,
  `src/features/employees/pages/{employees-page,new-employee-page,employee-detail-page,edit-employee-page}.tsx`,
  `src/features/employees/schemas/employee-schema.ts`,
  `src/features/employees/lib/{employee-format,employee-form-mapper}.ts`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  5 registered + 4 new tests), `src-tauri/src/models/mod.rs`,
  `src-tauri/src/repositories/mod.rs`, `src-tauri/src/services/mod.rs`,
  `src-tauri/src/commands/mod.rs` (each: 1 new `pub(crate) mod` line),
  `src-tauri/src/lib.rs` (5 new command registrations), `src/App.tsx`
  (4 new routes, 1 filter-list update). `PROJECT_STATUS.md` updated:
  Current Phase/Step/Status, a new Completed Features bullet, Protected
  Working Modules, and Next Recommended Step all updated to match. This
  file (adding this entry).
- **Backend implementation summary**: `Employee` model with a closed
  `EmployeeType` enum (6 variants incl. `Other`), full
  repository/service/command layering matching this project's
  established one-directional `commands → services → repositories →
  database` architecture exactly, `employee_type`-filterable
  `list_employees` for the stated future Class-module need, hard
  `delete_employee` with no cascade risk (no dependent tables exist
  yet).
- **Frontend implementation summary**: full `src/features/employees/`
  feature slice (types/api/hooks/components/pages), 4 new routes, list
  page with working search/sort/pagination and real Voir/Modifier
  actions, create/edit sharing one `EmployeeForm`, no direct `invoke()`
  outside `employees-api.ts` anywhere in the feature.
- **Employee types supported**: `TEACHER` ("Enseignant(e)"), `RECEPTION`
  ("Réceptionniste"), `AIDE` ("Aide"), `CLEANING` ("Femme de ménage"),
  `DIRECTOR` ("Directeur/Directrice"), `OTHER` ("Autre") — internal
  values English (rule 45), enforced by both a database `CHECK`
  constraint and Rust-level parsing, extensible only via a new
  migration (the same tradeoff already accepted for `ChildStatus`).
- **Next step**: The clear next phase is wiring `Employee` into a real
  Class/Groups module (the explicit reason this phase was requested) —
  a `groups`/`classes` table with a `responsible_teacher_id` foreign
  key, filtered via the `employee_type` support already built here.
  Smaller gaps: no "Supprimer" button (`useDeleteEmployee` exists,
  unconsumed), no employee documents. Stopped here as instructed — no
  Classes, Attendance, Payments, or Scheduling work was started.

## Phase 10.1.1 — Employee Profile Enhancement

- **Date**: 2026-09-24
- **Phase / Step**: Phase 10 / Step 10.1.1 — upgrades the `Employee`
  entity Phase 10.1 built, does not create a new one.
- **Description**: Goal was to extend `Employee` with the
  administrative/HR fields a professional employee-profile design
  needs (`barcode_code`, `image`/photo, `secondary_phone`, `salary`,
  `status`, `level`, `identity_document`, `diploma`, `hire_date`)
  while keeping every Phase 10.1 field and behavior intact, adding a
  lifecycle `status` (`ACTIVE`/`INACTIVE`) that must never be
  implemented as a hard delete, and following this project's existing
  file-handling conventions rather than inventing a new storage
  system. Before writing anything, `parent_repository.rs`/
  `parent_service.rs` (already re-read once for Phase 10.1, re-checked
  again here), `child_service.rs`'s `parse_iso_date`/status-defaulting
  pattern, `photo_service.rs`, `certificate_service.rs`, and
  `child-form.tsx`/`child-photo-field.tsx`/`child-certificate-field.tsx`
  were all read in full — this step mirrors their shapes closely rather
  than inventing new ones.
  **Migration 0006** (`add_employee_profile_fields.sql`): eleven
  `ALTER TABLE employees ADD COLUMN` statements, every one nullable or
  backed by a constant `DEFAULT` — purely additive, no existing row
  ever rewritten or discarded. Two design decisions worth recording:
  (1) `barcode_code` needed a `CREATE UNIQUE INDEX` *after* the
  `ADD COLUMN` rather than an inline `UNIQUE` constraint, since SQLite's
  `ALTER TABLE ADD COLUMN` does not permit `UNIQUE`/`PRIMARY KEY` on the
  new column — verified this restriction empirically (all 24 migration
  tests passing, including the new duplicate-barcode/multiple-NULL
  -barcode tests) rather than assuming; (2) "reversible if the project
  convention supports it" was read honestly: `migrations.rs` has been
  forward-only since migration 1 (no down/rollback mechanism exists
  anywhere in this codebase), so the closest available equivalent —
  every new column purely additive and nullable, so an eventual
  "undo" would itself be a plain forward migration
  (`DROP COLUMN`, supported by modern SQLite) rather than a
  destructive rewrite — was documented in the migration's own header
  instead of inventing a rollback mechanism this project doesn't have.
  `employee_type`'s existing `CHECK` constraint (migration 0005) is
  completely untouched: this step's own instructions listed
  "RECEPTIONIST" where migration 0005 actually stored `RECEPTION`, but
  also said "do not remove existing values" — renaming an
  already-shipped enum value *is* removing the old one, so `RECEPTION`
  was kept exactly as-is and the mismatch is recorded here rather than
  silently "fixed."
  **`models/employee.rs`**: `Employee` gained 11 new fields;
  `EmployeeStatus` (`Active`/`Inactive`) was added as a proper Rust
  enum with `ToSql`/`FromSql`, mirroring `EmployeeType`'s own shape
  (a closed, bounded, business-named set) rather than the free-`TEXT`
  `child_parents.relation` convention.
  **`employee_repository.rs`**: `SELECT_COLUMNS`/`map_row_to_employee`/
  `NewEmployee`/`UpdatedEmployee` all extended; `EmployeeListFilter`
  gained `status: Option<EmployeeStatus>`, AND-combinable with the
  existing `employee_type` filter — this is the literal "all active
  teachers" query (`employee_type = TEACHER AND status = ACTIVE`) this
  phase's future requirement named as its worked example, now covered
  by a dedicated test (`list_employees_filters_active_teachers_together`).
  Three new setters — `update_photo_path`, `update_identity_document`,
  `update_diploma_document` — mirror `child_repository::update_photo_path`/
  `update_medical_certificate` exactly: file-backed fields stay
  deliberately outside `NewEmployee`/`UpdatedEmployee`, set only after
  an actual file has been copied to disk, the same split
  `child_repository.rs` already uses.
  **`employee_service.rs`**: `CreateEmployeeInput`/`UpdateEmployeeInput`
  gained the same 8 new optional fields (`status` optional-defaulting
  -to-`ACTIVE` on create, required on update — the exact asymmetry
  `CreateChildInput.status`/`UpdateChildInput.status` already has, for
  the same reason: an existing row's status is never ambiguous). New
  validation: `validate_salary` (finite, non-negative — no
  currency/precision policy invented, since none exists anywhere in
  this codebase to reuse), `parse_iso_date`/`is_leap_year` duplicated
  from `child_service.rs` for `hire_date` (format only, deliberately no
  "not in the future" check — unlike `date_of_birth`, a hire date can
  legitimately be set in advance).
  **File handling — two new parallel services, not modifications to
  existing ones**: `employee_photo_service.rs` and
  `employee_document_service.rs` mirror `photo_service.rs`/
  `certificate_service.rs` respectively, but as entirely new files —
  both originals are Children-scoped throughout (`child_repository`,
  hardcoded "children" media/documents subfolders) and this step's own
  protected-modules list forbids touching the Children module, so
  duplicating their private decode/validate helpers (the same
  documented tradeoff this project has made repeatedly — `escape_like`,
  `validate_phone`, etc.) was the only option, not a preference.
  `employee_document_service.rs` does avoid duplicating its PDF
  -copy/validate logic *twice* for `identity_document` and `diploma` —
  one private `import_document` helper is parameterized by destination
  file name and a repository-setter function pointer, called by two
  thin public wrappers. One genuine reuse, not a duplicate: the
  *existing*, already-generic `read_image_preview` command
  (`photo_commands.rs`) is called directly by the employee photo
  picker for its preview step — it only ever touches a source path,
  never a `child_id`, so it needed no new command at all. 6 new
  commands registered in `lib.rs`: `import_employee_photo_command`,
  `get_employee_photo_preview_command`,
  `import_employee_identity_document_command`,
  `import_employee_diploma_command`,
  `open_employee_identity_document_command`,
  `open_employee_diploma_command`.
  **Frontend**: `EmployeeForm` gained an `EmployeePhotoField` (new,
  mirrors `ChildPhotoField`) and two `EmployeeDocumentField` instances
  (new, one generic component parameterized by label/description,
  mirrors `ChildCertificateField` — including its "Ouvrir" action,
  since unlike `ParentDocumentField` (create-only), `EmployeeForm` is
  reused for Edit too, where an already-saved document can exist), a
  required `status` `Select` (`Controller` + explicit `SelectValue`
  formatter, rule 52), and `level`/`salary`/`hire_date`/`barcode_code`
  inputs — `hire_date` reuses the *shared* `FrenchDateSelect`
  (`src/components/shared/`, not Children-feature-owned, so this is
  genuine reuse, not a duplicate, consistent with rule 55). `salary`
  stays a plain string field in the Zod schema/form (like every other
  input here) rather than fighting React Hook Form's `valueAsNumber`
  typing; `toEmployeeMutationInput` converts it to a number for the
  backend. `EmployeesTable` gained a "Statut" column
  (`EmployeeStatusBadge`, new, mirrors `ChildStatusBadge`'s
  variant-mapping shape exactly: `ACTIVE` → success/green, `INACTIVE`
  → warning/amber). `EmployeesToolbar` gained type + status `Select`
  filters, mirroring `ChildrenToolbar`'s "ALL"-sentinel pattern
  (rule 52) applied twice — this is the literal UI for the phase's own
  "show only active teachers when needed" example. `EmployeeDetailPage`
  now has four sections: Informations personnelles (`EmployeeDetailCard`,
  trimmed down to personal fields only), Informations professionnelles
  (type/status/level), Documents (`DocumentRow`, mirrors
  `ParentDocumentRow` in `ParentDetailPage`), Informations d'embauche
  (hire date/salary/barcode). `NewEmployeePage`/`EditEmployeePage` both
  extended `onSubmit` to `(values, photoSourcePath,
  identityDocumentSourcePath, diplomaSourcePath)`; each of the three
  optional files is attached independently after the base create/update
  succeeds, non-blocking on failure (`toast.warning`) — the exact
  create-then-attach pattern `NewParentPage`/`EditChildPage` already
  established. No new routes were needed in `App.tsx` — Phase 10.1
  already registered all four `/employees` routes.
- **Prompt used**: "PHASE 10.1.1 — EMPLOYEE PROFILE ENHANCEMENT" —
  listed the 9 new fields by name, explicitly said to upgrade the
  existing module rather than create a new one, specified the `status`
  lifecycle (`ACTIVE`/`INACTIVE`, never a hard delete for "removing" an
  employee), listed the 6 existing employee types with "do not remove
  existing values," the exact form field groupings (Personal/
  Professional/Documents), the detail page's 4 sections, the list's new
  columns/filters with the "active teachers" example, the explicit
  future requirement to keep `employee_type`+`status` easily
  queryable together, an instruction to reuse existing file-handling
  conventions rather than build a new storage system, and forbade
  touching Children/Parents/Parent documents/Dashboard/PDF/Attendance/
  Payments/Classes.
- **Result**: Completed. `cargo check` — clean (one `unused variable`
  warning surfaced mid-implementation and was fixed by dropping an
  unused `conn` parameter from a private helper, not worked around).
  `cargo test` — 232 passing (197 + 35 new: 12 repository, 24 service,
  11 across the two new photo/document services — 4 + 7 — and 5 new
  migration tests, though the exact per-file split isn't load-bearing,
  only the aggregate: confirmed 232 both before and after the
  documentation pass). `npx tsc --noEmit` — clean on the first pass
  despite the large amount of new/changed code. `npx vite build` —
  succeeded, 2549 modules (up from 2545 the prior build). Scope
  verified via a full `find -newermt` scan over `src/`+`src-tauri/src/`
  for this step's edit window: exactly 25 Employee-specific files
  (new or updated) plus 4 expected minimal registration edits
  (`commands/mod.rs`, `services/mod.rs`, `database/migrations.rs`,
  `lib.rs`) — 29 files total, nothing else; no file under
  `src/features/children/`, `src/features/parents/`,
  `src/features/dashboard/`, `src/pages/dashboard-page.tsx`, or any
  `pdf_*`/`certificate_*`/`photo_*` (the *original*, Children-scoped
  ones) file falls inside that window.
- **Files created**: `src-tauri/src/database/migrations/0006_add_employee_profile_fields.sql`,
  `src-tauri/src/services/employee_photo_service.rs`,
  `src-tauri/src/services/employee_document_service.rs`,
  `src-tauri/src/commands/employee_photo_commands.rs`,
  `src-tauri/src/commands/employee_document_commands.rs`,
  `src/features/employees/components/{employee-photo-field,employee-document-field,employee-status-badge}.tsx`,
  `src/features/employees/hooks/use-employee-photo-preview.ts`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  6 registered), `src-tauri/src/models/employee.rs` (11 new fields +
  `EmployeeStatus`), `src-tauri/src/repositories/employee_repository.rs`
  (full field/filter extension + 3 new setters), `src-tauri/src/services/employee_service.rs`
  (full field/validation extension), `src-tauri/src/commands/mod.rs`/
  `src-tauri/src/services/mod.rs` (2 new `pub(crate) mod` lines each),
  `src-tauri/src/lib.rs` (6 new command registrations),
  `src/features/employees/{types/employee.ts,api/employees-api.ts,
  schemas/employee-schema.ts,lib/employee-format.ts,lib/employee-form-mapper.ts,
  components/employee-form.tsx,components/employee-detail-card.tsx,
  components/employees-table.tsx,components/employees-toolbar.tsx,
  pages/new-employee-page.tsx,pages/edit-employee-page.tsx,
  pages/employee-detail-page.tsx,pages/employees-page.tsx}`.
  `PROJECT_STATUS.md` updated: Current Phase/Step/Status, a new
  Completed Features bullet, and Next Recommended Step all updated to
  match. This file (adding this entry).
- **Database changes**: migration 0006 — 11 new nullable/defaulted
  columns on `employees`, plus `idx_employees_barcode_code` (unique)
  and (already present since migration 0005) `idx_employees_employee_type`/
  `idx_employees_last_name`. No existing table altered besides
  `employees`; no existing row's data touched, only backfilled with
  safe defaults (`status = 'ACTIVE'`, everything else `NULL`).
- **Backend changes summary**: `EmployeeStatus` enum; full CRUD field
  coverage for all 9 new fields across repository/service/model; two
  new file-handling services (photo, documents) with 6 new commands;
  `list_employees` now supports combined `employee_type`+`status`
  filtering.
- **Frontend changes summary**: photo + 2-document upload UI in
  `EmployeeForm`; status/level/salary/hire_date/barcode inputs; a
  Statut column and type/status filters on the list; a 4-section
  Employee Detail page; both Create and Edit pages updated to the new
  4-argument submit/attach flow.
- **New employee fields**: `secondary_phone`, `photo_path` (stored;
  exposed to the frontend only via base64 preview commands, never the
  raw path), `barcode_code` (unique), `salary`, `status`
  (`ACTIVE`/`INACTIVE`), `level`, `identity_document_path`/`_name`,
  `diploma_path`/`_name`, `hire_date`.
- **Next step**: Wire `Employee` into a real Class/Groups module — the
  explicit reason both Phase 10.1 and 10.1.1 were requested — using the
  `employee_type = TEACHER AND status = ACTIVE` filter now fully built
  and tested. Smaller gaps: no "Supprimer"/deactivate-button UI yet
  (`useDeleteEmployee` exists, unconsumed; `status = INACTIVE` via the
  Edit form is the only lifecycle transition with a UI today), no
  document replace/remove UI beyond picking a new file in the form.
  Stopped here as instructed — no Classes, Groups, teacher assignment,
  Attendance, or Payments work was started.

## Context Preservation Checkpoint Before Compact

- **Date**: 2026-09-24
- **Purpose**: A documentation-only checkpoint, taken immediately
  before a context-window compaction, so the project's exact state is
  fully recoverable without re-deriving it from source. No application
  logic, database schema, backend code, or frontend code was touched —
  `PROJECT_STATUS.md`, `DEVELOPMENT_LOG.md` (this entry), and
  `AI_PROJECT_CONTEXT.md` are the only files this checkpoint modifies.
  No migration was run.

### Current completed phase

**Phase 10.1.1 — Employee Profile Enhancement — COMPLETED.** This
closes out everything built so far: Phase 9 (Parents module, full
CRUD end to end, Steps 9.1–9.8) and Phase 10 (Employee module, Phases
10.1–10.1.1, full CRUD + professional profile end to end), on top of
the already-complete Phases 2–8 (UI shell, SQLite foundation, Children
CRUD, medical certificates, real PDF generation, Dashboard). See
`PROJECT_STATUS.md`'s new "Current Completed Phase" section for the
itemized module checklist.

### Current architecture

Backend: `commands/ → services/ → repositories/ → database/`, one
-directional, no layer skipped, identical shape reused for every
entity (`Child`, `Parent`, `ParentDocument`, `ChildParent`,
`Employee`). Frontend: `src/features/<feature>/{types,api,hooks,
components,pages,schemas,lib}`, no direct `invoke()` outside an
`api/` module, no React Query (hand-rolled race-safe hooks
throughout). SQLite in the OS app-local data directory, versioned
migrations only (0001–0006 applied), WAL mode, foreign keys on. Files
(photos, PDFs) stored on disk with only a path in SQLite, never a
BLOB. Entity dependency order as it stands today:

```
Children
    |
Parents
    |
Child-Parent Relationship
    |
Employees
    |
Next:
Classes / Groups
```

### Important business decisions (cumulative, still in effect)

- **Parents module**: a parent can be created directly from Child
  context (auto-linked on creation) or an already-existing parent can
  be associated with a child instead — both paths converge on the same
  `child_parents` link, never a duplicated `Parent` row. Father/Mother
  relations are managed as separate, independent link rows (a parent
  can hold more than one relation to the same child, e.g. both
  "Guardian" and "Mother"). A linked relation can be replaced (create
  new link, then remove old) or dissociated (remove the link only —
  the `Parent` record is never deleted by this action).
  `child_parents.relation`/`parent_documents.document_type` are
  deliberately free `TEXT`, not closed enums.
- **`delete_parent` is a genuine hard delete** — `parents` has no
  status/lifecycle column, a deliberate departure from rule 38
  (children are archived, never hard-deleted). No frontend button
  calls it.
- **Parent documents are file-based, app-managed storage** (relative
  path + original name, mirroring `medical_certificate_path`), fixed
  after Known Issues #6/#7 in Step 9.6.8 — never the raw picked path,
  never opened by a raw path from the frontend.
- **Employee module**: `EmployeeType` is a closed, bounded enum
  (`TEACHER`, `RECEPTION`, `AIDE`, `CLEANING`, `DIRECTOR`, `OTHER`) —
  unlike `child_parents.relation`, this business requirement named an
  exact list, so it gets a Rust enum + a database `CHECK` constraint,
  the same shape as `Gender`/`ChildStatus`. The internal stored value
  is `RECEPTION` (not `RECEPTIONIST`) — a later request's own spelling
  was read as referring to this existing value, not a new/renamed one,
  since "do not remove existing values" forbids a silent rename.
- **Employee status is a lifecycle, not a delete.** `status =
  'ACTIVE'`/`'INACTIVE'` (DB `CHECK` + `EmployeeStatus` Rust enum) is
  the supported way to "remove" an employee from active use — the row,
  and every file attached to it, always remains in the database.
  `delete_employee`/`delete_employee_command` still exist as a genuine
  hard delete (mirroring `delete_parent`) but no frontend UI calls
  them for this purpose. `EmployeeType`/`EmployeeStatus` both follow
  the same `Gender`/`ChildStatus` convention: a closed set named
  explicitly by the business gets a Rust enum + DB `CHECK`; open-ended
  examples (like `child_parents.relation`) stay free `TEXT`.
- **Only `ACTIVE` employees with `employee_type = 'TEACHER'` should be
  selectable for a future Classes/Groups module.** This is already
  fully implemented and tested today: `list_employees_command`/
  `listEmployees` accept `employee_type`+`status` together
  (AND-combined in `employee_repository::list_employees`), and
  `EmployeesToolbar`'s two filters let a user do exactly this in the
  UI right now. Nothing further is needed on the Employee side before
  a Class module consumes this filter.
- **Files are never stored as BLOBs anywhere in this project** — only
  a path is recorded in SQLite, and the Rust backend owns the actual
  copy (photos: absolute path, resized/re-encoded JPEG; single
  documents like certificates/identity documents/diplomas: relative
  path + original name, PDF-signature-validated). Small generic
  validation/file-handling helpers are deliberately duplicated rather
  than shared whenever the original lives in an off-limits/protected
  module (e.g. `photo_service.rs`/`certificate_service.rs` were
  mirrored into `employee_photo_service.rs`/`employee_document_service.rs`
  rather than modified, since they are Children-scoped and protected).

### Remaining roadmap (priority order)

1. **Phase 10.2 — Class/Group Management Foundation** (explicitly the
   next step — see `AI_PROJECT_CONTEXT.md`). Needs: a `classes`/`groups`
   table (replacing `children.group_name`'s current free-text
   placeholder) with a `responsible_teacher_id` foreign key into
   `employees`, filtered via the already-built `employee_type =
   TEACHER AND status = ACTIVE` capability.
2. Parent Module polish: showing a linked parent's name inline on the
   Child Profile row instead of only behind "Voir"; a
   `ParentDetailPage`-side view of which children a parent is linked
   to (`getParentChildren` wrapped since Step 9.7.1, still unconsumed).
3. Employee Module polish: no "Supprimer"/deactivate-button UI yet
   beyond the Edit form's `status` field; no document replace/remove
   UI beyond picking a new file.
4. Longer-standing, lower-priority Known Issues (see
   `PROJECT_STATUS.md`'s own "Known Issues" section for full detail):
   #1 child card PDF prints a parent's phone number (contradicts rule
   75); #2 Dashboard "Groupes" is a hardcoded placeholder (resolves
   naturally once Phase 10.2 ships); #3 no `.git` repository exists;
   #4 "Activité récente" has no edit/update activity type; #5
   `delete_parent`/`delete_employee` remain genuine hard deletes with
   no frontend button.
5. Not started at all: Attendance, Payments, Scheduling — explicitly
   out of scope for every phase so far.

This checkpoint modifies documentation only. Stopped here as
instructed — no code, schema, or migration changes were made.

## Phase 10.2 — Class / Group Management Foundation

- **Date**: 2026-09-25
- **Phase / Step**: Phase 10 / Step 10.2 — the first entity that
  *depends on* `Employee` (Phase 10.1's own stated reason for
  existing: "employees will later be assigned as responsible teachers
  for classes"), without modifying the Employees module at all.
- **Description**: Goal was a full CRUD foundation for a new `Class`
  entity — name, level, capacity, responsible teacher, description,
  school year — following the exact same `database → models →
  repositories → services → commands → frontend API → hooks →
  components → pages` layering every prior entity uses, with two real
  pieces of business logic: (1) the responsible teacher must be an
  active teacher, and (2) available capacity is calculated dynamically,
  never stored. Before writing anything, `employee_repository.rs`/
  `employee_service.rs`/`employee_commands.rs` and the full
  `src/features/employees/` tree were re-read in full, since this step
  mirrors that module's shape almost line-for-line; `child_parent_service.rs`
  was also re-checked for its "a database FK can't express *which*
  referenced row is valid" precedent, since `validate_teacher` needed
  exactly that pattern.
  **Migration 0007** (`create_classes_table.sql`): `classes` (id,
  `teacher_id INTEGER NOT NULL REFERENCES employees (id)`, name, level,
  capacity, description, school_year, created_by, updated_by,
  created_at, updated_at). **Two real design decisions**: (1) no `ON
  DELETE` clause on the `teacher_id` foreign key — SQLite's default
  "NO ACTION" behavior means deleting an employee who is still a
  class's responsible teacher is rejected at the database level,
  verified by a dedicated test
  (`deleting_a_referenced_teacher_is_rejected`) rather than assumed;
  (2) `level` stays free `TEXT` with no `CHECK` constraint — the
  request's own "Petite section"/"Moyenne section"/"Grande
  section"/"TAHDIRI" were introduced as *examples*, the same wording
  already used for `child_parents.relation` (which also stayed open),
  unlike `employee_type`/`status` (given as closed, exhaustive lists,
  and given real `CHECK` constraints). `created_by`/`updated_by` were
  added exactly as the request listed them, but as nullable `TEXT`
  placeholders that are never populated: this project has no user/auth
  system (no login, no users table, single-operator desktop app), so
  there is no real value to write there today — inventing one (e.g.
  hardcoding `"system"`) was deliberately avoided. 7 new migration
  tests.
  **`models/class.rs`**: `Class` (mirrors the table exactly) and
  `ClassWithStats` — `#[serde(flatten)]` over `Class` plus
  `children_count`/`available_places`, never persisted.
  **`class_repository.rs`**: `create_class`, `get_class_by_id`,
  `update_class`, `delete_class`, `list_classes` (the exact 5 functions
  this step's own spec named), plus `resolve_sort_column` — mirrors
  `employee_repository.rs`'s shape exactly (`NewClass`/`UpdatedClass`/
  `ClassListFilter`, same `SELECT_COLUMNS`/row-mapper/`escape_like`
  pattern). `delete_class` is a hard delete (`classes` has no status
  column, same decision already made for `parents`/`employees`) with
  zero cascade risk (nothing references `classes.id` yet). 12 tests,
  including one confirming `delete_class` never deletes the referenced
  teacher.
  **`class_service.rs`**: `CreateClassInput`/`UpdateClassInput` (both
  identical in shape — unlike `Employee`, `classes` has no field that's
  optional-on-create-but-required-on-update), `validate_class_fields`
  (required `name`/`level`/`school_year`, length caps, capacity clamped
  to `[1, 200]`), and the one new piece of business logic this phase
  introduced: `validate_teacher(conn, teacher_id)` — looks up the
  employee via `employee_repository::get_employee_by_id` (a genuine
  cross-entity read, consuming the Employees module's already-
  `pub(crate)` API rather than modifying it — the same pattern
  `employee_service.rs` itself already uses for
  `child_repository::resolve_sort_direction`) and rejects with
  `AppError::Validation` unless `employee_type == Teacher && status ==
  Active`. Called on **both** create and update — re-checking on
  update matters, since a teacher could have gone `INACTIVE` between a
  class's creation and a later edit; covered by a dedicated test
  (`update_rejects_reassigning_to_an_inactive_teacher`).
  **Capacity, never stored**: `count_children_in_class(_class_id: i64)
  -> i64` is a plain function (no `Connection` parameter used — there
  is nothing in the schema to query) that **always returns `0`**, with
  a doc comment marking it as the one seam a future phase will change
  to a real `COUNT` query once a child↔class assignment mechanism
  exists. `to_class_with_stats` wraps every `Class` returned by
  `create_class`/`get_class_by_id`/`update_class`/`list_classes` into a
  `ClassWithStats`, computing `available_places = (capacity -
  children_count).max(0)` — the `.max(0)` guards against a hypothetical
  future where `capacity` is lowered below an already-assigned count.
  24 service tests.
  **`class_commands.rs`**: `create_class_command`,
  `get_class_by_id_command`, `list_classes_command`,
  `update_class_command`, `delete_class_command` — thin
  `lock_connection` + service-call wrappers, reusing
  `child_commands::lock_connection` directly (the established shared
  pattern every command module follows). Registered in `lib.rs`,
  directly after the `employee_document_commands` block.
  **Frontend**: a complete new `src/features/classes/` tree mirroring
  `src/features/employees/` entity-for-entity — `types/class.ts`
  (`Class`, `ClassWithStats extends Class`, `CreateClassInput`/
  `UpdateClassInput` identical shapes), `api/classes-api.ts` wrapping
  all 5 commands, `useClasses`/`useClass`/`useCreateClass`/
  `useUpdateClass`/`useDeleteClass` (the last built with no consumer
  yet, same "hook before its first caller" precedent `useDeleteEmployee`
  itself already set). Two *new* hooks bridge to the Employees
  feature's own API directly rather than duplicating IPC logic:
  `useActiveTeachers` (`employee_type: "TEACHER", status: "ACTIVE"` —
  the exact filter this phase's dropdown needs) and `useTeachersLookup`
  (same query *without* the `status` filter — needed because a class's
  `teacher_id` must still resolve to a display name even if that
  teacher has since gone `INACTIVE`; used by `ClassesTable`'s
  "Enseignant(e) responsable" column and `ClassDetailPage`). Both are a
  deliberate, precedented cross-feature import — the same reasoning
  `ChildParent`'s `AddParentDialog` already established when the
  Children feature started consuming the Parents feature's API
  directly, rather than a new pattern invented here.
  `ClassesTable` gained columns Nom/Niveau/Enseignant(e) responsable/
  Capacité/Enfants/Places disponibles/Actions (exactly this step's own
  spec), "Voir"/"Modifier" both real `Link`s from the start (no phased
  rollout — nothing forced one here, same as `EmployeesTable`).
  `ClassForm`: `name`/`level`/`school_year` as plain `Input`s
  (deliberately **not** a `Select` for `level` — it's free `TEXT` on
  the backend, and using a rigid dropdown would misrepresent it as a
  closed enum the backend doesn't actually enforce), `capacity` as a
  number input, `teacher_id` as a `Select` populated **only** from
  `useActiveTeachers` — this is the literal UI implementation of "only
  active teachers can be assigned," with the backend's
  `validate_teacher` as the authoritative check behind it (rule 49).
  `school_year` defaults to the existing centralized
  `CURRENT_SCHOOL_YEAR` constant (`src/config/creche-info.ts`, rule
  76 — never retyped inline). `ClassDetailPage`: two sections exactly
  as specified — Informations de la classe (`ClassDetailCard`: name,
  level, teacher name linking to their existing `/employees/:id`
  profile, capacity, description) and Statistiques (children count,
  available places/capacity) — **no child-assignment UI**, per this
  phase's own explicit exclusion. `/groups` (a placeholder `navItems`
  entry, labeled "Groupes", since Step 2) is now the real route prefix
  for this feature — reused as-is (not renamed to `/classes`, matching
  the label already shown in the sidebar) the same way `/employees`/
  `/parents` were carved out of their own pre-existing entries; every
  internal `navigate()`/`Link` in `src/features/classes/` was written
  against `/groups`, not the feature-folder name.
  **A disclosed, known limitation, not fixed this step**: if a class's
  assigned teacher later becomes `INACTIVE` (or has their
  `employee_type` changed away from `TEACHER`), `ClassForm`'s dropdown
  on Edit no longer includes them as a selectable option — the field
  then shows no matching selection even though the form still holds
  their id, and re-submitting without touching it would be rejected by
  `validate_teacher`. Documented directly in `class-form.tsx`'s own
  doc comment; the real fix (showing the currently-assigned teacher
  even when ineligible, alongside a "replace them" prompt) is real UI
  work this phase's scope didn't ask for.
- **Prompt used**: "PHASE 10.2 — CLASS / GROUP MANAGEMENT FOUNDATION"
  — specified the 6 class fields (name/level/capacity/responsible
  teacher/description/school year), the exact migration column list
  (including `created_by`/`updated_by`), the teacher-selection business
  rule (`employee_type = TEACHER AND status = ACTIVE`), the capacity
  rule ("do NOT store place_disponible permanently... calculate
  dynamically... the structure must allow future child assignment"),
  the 5 named repository functions, the full frontend structure
  (types/api/hooks/components/pages/schemas/lib), the list page's exact
  columns/actions/"Ajouter une classe" button, the form's exact fields
  with level examples, the detail page's exact two sections
  ("do not add child assignment yet"), and an explicit "strictly do not
  implement: assign children to classes, Attendance, Payments,
  Scheduling, Notifications" plus a verification requirement that
  Employee/Parent/Children modules stay unchanged.
- **Result**: Completed. `cargo check` — clean. `cargo test` — 273
  passing (232 + 41 new: 12 repository, 24 service, 5 migration), zero
  failures. `npx tsc --noEmit` — clean on the first pass despite the
  large amount of new code. `npx vite build` — succeeded, 2569 modules
  (up from 2549 the prior build). Scope verified via a full
  `find -newermt` scan over `src/`+`src-tauri/src/` for this step's
  edit window: every changed file is either a new `src/features/classes/`/
  `src-tauri/src/*class*` file or one of the 6 expected minimal
  registration edits (`mod.rs` × 4, `migrations.rs`, `lib.rs`,
  `App.tsx`) — a separate, explicit scan of
  `src/features/{children,parents,employees}/` for the same window
  returned empty, confirming those three modules were genuinely
  untouched, not just incidentally spared.
- **Files created**: `src-tauri/src/database/migrations/0007_create_classes_table.sql`,
  `src-tauri/src/models/class.rs`,
  `src-tauri/src/repositories/class_repository.rs`,
  `src-tauri/src/services/class_service.rs`,
  `src-tauri/src/commands/class_commands.rs`,
  `src/features/classes/types/class.ts`,
  `src/features/classes/api/classes-api.ts`,
  `src/features/classes/hooks/{use-classes,use-class,use-create-class,
  use-update-class,use-delete-class,use-active-teachers,use-teachers-lookup,
  use-debounced-value}.ts`,
  `src/features/classes/components/{classes-toolbar,classes-table,
  classes-pagination,class-form,class-detail-card}.tsx`,
  `src/features/classes/pages/{classes-page,new-class-page,
  class-detail-page,edit-class-page}.tsx`,
  `src/features/classes/schemas/class-schema.ts`,
  `src/features/classes/lib/class-form-mapper.ts`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  7 registered + 5 new tests), `src-tauri/src/models/mod.rs`,
  `src-tauri/src/repositories/mod.rs`, `src-tauri/src/services/mod.rs`,
  `src-tauri/src/commands/mod.rs` (each: 1 new `pub(crate) mod` line),
  `src-tauri/src/lib.rs` (5 new command registrations), `src/App.tsx`
  (4 new `/groups` routes, 1 filter-list update). `PROJECT_STATUS.md`
  updated: Current Completed Phase checkpoint, Current Phase/Step/
  Status, a new Completed Features bullet, and Next Recommended Step
  all updated to match. This file (adding this entry).
- **Database changes**: migration 0007 — new `classes` table (10
  columns, 1 required FK into `employees`), plus
  `idx_classes_teacher_id`/`idx_classes_school_year`. No existing table
  modified; `employees`/`parents`/`children` completely untouched.
- **Backend implementation summary**: `Class`/`ClassWithStats` models,
  full repository/service/command layering matching this project's
  established `commands → services → repositories → database`
  architecture, `validate_teacher` business rule, dynamic (never
  stored) capacity computation with one clearly-marked seam for future
  child-assignment work.
- **Frontend implementation summary**: full `src/features/classes/`
  feature slice, 4 new `/groups` routes, list page with working
  search/sort/pagination and real Voir/Modifier actions, create/edit
  sharing one `ClassForm` with an active-teachers-only dropdown, a
  2-section read-only detail page, no direct `invoke()` outside
  `classes-api.ts` anywhere in the feature.
- **Teacher selection logic**: `ClassForm`'s "Enseignant(e)
  responsable" `Select` is populated exclusively from
  `useActiveTeachers()` (`listEmployees({ employee_type: "TEACHER",
  status: "ACTIVE" })`) — ineligible employees are never offered as
  options. The backend's `class_service::validate_teacher` is the
  authoritative enforcement (rule 49): it re-fetches the employee by id
  and rejects with `AppError::Validation` unless both conditions hold,
  on every create *and* update.
- **Capacity calculation logic**: `available_places = (capacity -
  children_count).max(0)`, computed in `class_service::to_class_with_stats`
  on every read, never written to the database. `children_count` comes
  from `count_children_in_class`, a single-purpose function that
  returns `0` today (no assignment mechanism exists) and is the one
  documented seam a future phase will upgrade to a real query.
- **Next step**: Assign children to classes — the deliberate gap this
  phase left open by design, with `count_children_in_class` as the
  exact seam to fill in (most likely via a new `children.class_id`
  column, replacing `group_name`'s current free-text placeholder, a
  decision not made this step). Smaller gaps: the `ClassForm`
  teacher-dropdown limitation when an assigned teacher later goes
  `INACTIVE`; no "Supprimer" button for either `Class` or `Employee`.
  Stopped here as instructed — no child assignment, Attendance,
  Payments, Scheduling, or Notifications work was started.

## Phase 10.3 — Child Class Assignment Management

- **Date**: 2026-09-25
- **Phase / Step**: Phase 10 / Step 10.3 — closes the gap Phase 10.2
  explicitly left open by design: connecting `Children` and `Classes`
  so "every child in the daycare should belong to a class" becomes
  real, and filling in `class_service::count_children_in_class`'s own
  documented seam (previously a hardcoded `0`).
- **Description**: Goal was a child ↔ class assignment mechanism —
  analyze the existing `children`/`classes` schemas, choose the correct
  relationship design, add repository/service functions to assign,
  remove, list, and count children per class, enforce "cannot assign to
  a full class" as a real business rule, and wire it into both
  `ChildForm` (a "Classe" dropdown) and dedicated Child/Class Detail
  page UI. Before writing anything, `child_repository.rs`/
  `child_service.rs`, `class_repository.rs`/`class_service.rs`, and the
  Parents module's `ReplaceParentDialog`/`ParentSelector`/
  `DissociateParentDialog` (the precedent for "pick from a list"/
  "confirm removal" dialogs) were re-read in full.
- **Relationship design decision**: a child belongs to *at most one*
  class at a time; a class holds many children — a plain many-to-one,
  so a single nullable `children.class_id` foreign key is correct, not
  a join table (a join table would exist only to enforce "one class per
  child," which a nullable FK column already guarantees for free — the
  same reasoning that correctly made `child_parents` a real join table
  for its own genuinely many-to-many relationship does not apply here).
  Verified empirically via a standalone `sqlite3` CLI test (`/tmp`
  scratch script, cleaned up after) that `ALTER TABLE children ADD
  COLUMN class_id INTEGER REFERENCES classes (id) ON DELETE SET NULL`
  plus `PRAGMA foreign_keys = ON` correctly nulls a child's `class_id`
  when its class is deleted, before committing to the migration.
- **Result**: Completed. `cargo check --tests` — clean, zero warnings
  or errors (an earlier `cargo check` without `--tests` had missed 10
  compile errors in test-only `NewChild`/`UpdateChildInput`/
  `CreateChildInput` literals across 8 files — `child_service.rs`,
  `child_parent_repository.rs`, `parent_repository.rs`,
  `certificate_service.rs`, `child_parent_service.rs`, `pdf_service.rs`
  (×2 sites), `photo_service.rs` — all fixed by adding `class_id: None`
  to each; a reminder that `cargo check` alone does not compile
  `#[cfg(test)]` code). `cargo test` — 298 passing (273 + 25 new: 8
  repository tests for `assign_child_to_class`/`remove_child_from_class`/
  `list_children_by_class`/`count_children_in_class`, 17 service tests
  covering `validate_class_has_room`, the same 4 functions at the
  service layer, and the capacity-rejection paths in `create_child`/
  `update_child`), zero failures. `npx tsc --noEmit` — clean. `npx vite
  build` — succeeded, 2576 modules. Scope verified via a
  file-modification-time scan: zero files under `src/features/parents/`,
  `src/features/employees/`, or the pre-existing core of
  `src/features/classes/` (`class_repository.rs`, `class_commands.rs`,
  `models/class.rs`, `ClassForm`, `classes-table.tsx`, etc.) fall inside
  this step's edit window — the only Classes-side changes are the
  anticipated `class_service.rs` seam completion plus two new/updated
  files (`use-class-children.ts`, `class-detail-page.tsx`).
- **Files created**: `src-tauri/src/database/migrations/0008_add_children_class_id.sql`,
  `src/features/children/hooks/{use-classes-for-selection,
  use-assign-child-to-class,use-remove-child-from-class}.ts`,
  `src/features/children/components/{class-selector,
  assign-class-dialog,remove-class-dialog}.tsx`,
  `src/features/classes/hooks/use-class-children.ts`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  8 registered + 4 new tests), `src-tauri/src/models/child.rs`
  (`class_id` field), `src-tauri/src/repositories/child_repository.rs`
  (`SELECT_COLUMNS`/`map_row_to_child`/`NewChild`/`UpdatedChild`/
  `insert_child`/`update_child` extended, 4 new functions + 8 new
  tests), `src-tauri/src/services/child_service.rs`
  (`CreateChildInput`/`UpdateChildInput` extended,
  `validate_class_has_room`, capacity checks wired into `create_child`/
  `update_child`, 3 new service functions + 17 new tests),
  `src-tauri/src/services/class_service.rs` (the Phase 10.2 seam:
  `count_children_in_class`/`to_class_with_stats` now call the real
  repository query instead of returning `0`), `src-tauri/src/commands/child_commands.rs`
  (3 new commands), `src-tauri/src/lib.rs` (3 new command
  registrations), plus 6 other files' test-only `NewChild` literals
  fixed for the new field (`child_parent_repository.rs`,
  `parent_repository.rs`, `certificate_service.rs`,
  `child_parent_service.rs`, `pdf_service.rs`, `photo_service.rs`) —
  each a single added `class_id: None,` line, no logic change.
  Frontend: `src/features/children/types/child.ts`,
  `api/children-api.ts`, `schemas/child-schema.ts`,
  `lib/child-form-mapper.ts`, `components/child-form.tsx` (new "Classe"
  field), `pages/child-detail-page.tsx` (new "Classe" card),
  `src/features/classes/pages/class-detail-page.tsx` (new "Enfants de
  la classe" section). `PROJECT_STATUS.md` updated: Current Completed
  Phase checkpoint, Current Phase/Step, a new Status paragraph, a new
  Completed Features bullet, a new Protected Working Modules entry, and
  Next Recommended Step all updated to match. This file (adding this
  entry).
- **Database changes**: migration 0008 — `ALTER TABLE children ADD
  COLUMN class_id INTEGER REFERENCES classes (id) ON DELETE SET NULL`
  plus `idx_children_class_id`. No existing column modified, no
  existing row rewritten; `children.group_name` (the free-text legacy
  field) is untouched and not auto-migrated into `class_id` — a data
  decision this phase deliberately did not make unilaterally.
- **Backend implementation summary**: `child_repository.rs` gained
  `assign_child_to_class`/`remove_child_from_class`/
  `list_children_by_class`/`count_children_in_class` — all four touch
  the `children` table, so all four live here (not in
  `class_repository.rs`), consumed cross-module by `class_service.rs`,
  mirroring `class_service::validate_teacher`'s own precedented
  cross-read of `employee_repository`. `child_service.rs` gained
  `validate_class_has_room` and wired it into `create_child`
  (unconditional whenever `class_id` is set — a brand-new child has no
  prior assignment, so any `class_id` is by definition a genuine new
  one) and `update_child` (the existing child is fetched first,
  specifically to compare `existing.class_id` against `input.class_id`
  — capacity is only re-checked on a genuine transition to a different
  class; staying in the same class, including an already-full one, or
  clearing to no class, both skip the check). 3 new commands in
  `child_commands.rs` (`assign_child_to_class`, `remove_child_from_class`,
  `list_children_by_class`), thin `lock_connection` + service-call
  wrappers following the file's existing pattern exactly;
  `create_child`/`get_child`/`list_children`/`update_child`/
  `archive_child` untouched.
- **Frontend implementation summary**: `ChildForm` gained a "Classe"
  `Select` populated via a new `useClassesForSelection` hook
  (cross-imports `listClasses` from the Classes feature's own API,
  same precedent `useActiveTeachers`/`useTeachersLookup` already
  established) and the *existing* `useTeachersLookup` (imported
  directly, not duplicated) for teacher names. `ChildDetailPage` gained
  a "Classe" card (current class + teacher + available places, or
  "Aucune classe affectée") with `AssignClassDialog` → `ClassSelector`
  (mirroring `ReplaceParentDialog`/`ParentSelector`'s "straight to
  selection" shape) and `RemoveClassDialog` (mirroring
  `DissociateParentDialog`'s confirmation shape); both mutations
  re-fetch via `useChild`'s `reload()` afterward (rule 54) rather than
  patching the child locally. `ClassDetailPage` gained an "Enfants de
  la classe" roster via a new `useClassChildren` hook (cross-imports
  `listChildrenByClass` from the Children feature's own API — the same
  cross-import pattern in the opposite direction). `ClassesPage`'s
  "Enfants"/"Places disponibles" columns needed **no frontend change at
  all** — they already read `ClassWithStats`, and now show real numbers
  automatically once the backend seam was filled in.
- **Class capacity validation logic**: `validate_class_has_room(conn,
  class_id)` fetches the class, counts its current children via
  `child_repository::count_children_in_class`, and rejects with
  `AppError::Validation` (e.g. "class 'TAHDIRI 1' is full (20/20)") if
  `current_count >= class.capacity` — the exact 20/20 rejection example
  from this step's own spec. Enforced authoritatively on the backend
  (rule 49); the frontend's `ChildForm` dropdown disables a full class's
  option as a courtesy (except the child's own current class, so an
  otherwise-unrelated edit on a child already in a full class never
  gets silently blocked) and `ClassSelector`'s "Assigner" button is
  likewise disabled for a full class.
- **User flow**: From `ChildDetailPage`, "Assigner une classe" opens a
  dialog listing every class with live available-places counts; picking
  one (or being blocked if full) calls `assign_child_to_class` and the
  page re-fetches. "Changer de classe"/"Retirer de la classe" work the
  same way. From `ChildForm` (create or edit), the "Classe" dropdown
  lets the class be set/changed/cleared as part of the normal save
  flow, with the same backend capacity rule enforced either way. From
  `ClassDetailPage`, every assigned child is listed with a "Voir" link
  back to their own profile.
- **Tests results**: `cargo test` 298/298 passing (0 failures); `npx
  tsc --noEmit` clean; `npx vite build` succeeded (2576 modules).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, and the pre-existing core of
  `src/features/classes/` (everything except the anticipated
  `class_service.rs` seam and the two new/updated files noted above)
  — confirmed via file-modification-time scan, not merely assumed.
- **Next step**: Attendance, Payments, Scheduling, or Notifications —
  the next major module, per `CLAUDE.md`'s own roadmap; none of their
  groundwork exists yet. Smaller gaps: no warning/block when a class's
  assigned teacher goes `INACTIVE` after children are already assigned
  to that class (`validate_teacher` only re-runs when the class itself
  is edited); `children.group_name` remains un-migrated into
  `class_id`. Stopped here as instructed — no Attendance, Payments,
  Scheduling, or Notifications work was started.

## Phase 10.3.1 — Child Form Class Selector Fix

- **Date**: 2026-09-25
- **Phase / Step**: Phase 10 / Step 10.3.1 — a bug-fix pass over Phase
  10.3, triggered by a user report: after creating a class in the
  Classes module, `Children → Ajouter un enfant`'s "Classe" field
  showed no classes at all.
- **Description**: Goal was purely diagnostic-then-surgical — trace the
  full data flow (Classes DB → `class_repository` → `class_service` →
  Tauri commands → `classes-api.ts` → `useClassesForSelection` →
  `ClassSelector`/`ChildForm`), find exactly where the data was lost,
  and fix only that, without touching the database schema, the Classes
  module's core CRUD, or the Parents/Employees/Dashboard/PDF modules.
- **Investigation** (in the order specified):
  1. **`list_classes_command` returns existing classes**: re-read
     `class_repository::list_classes` and `class_service::list_classes`
     in full. Both are already covered by passing tests
     (`list_classes_paginates_correctly`,
     `list_classes_applies_defaults_and_returns_paged_result`, etc.) —
     confirmed correct, not the source of the bug, and left completely
     untouched.
  2. **The frontend calls the correct command**: `classes-api.ts`'s
     `listClasses` calls `invoke("list_classes_command", { input:
     params })` — matches the Rust command's signature exactly (same
     pattern `useClasses`/`ClassesPage` already uses successfully).
     Confirmed correct, untouched.
  3. **`useClassesForSelection` receives data — this is where it broke**:
     the hook calls `listClasses({ page: 1, page_size: MAX_CLASSES, ...
     })` with `MAX_CLASSES = 200`. `class_service::list_classes`'s own
     validation:
     ```rust
     const MAX_PAGE_SIZE: u32 = 100;
     ...
     if page_size > MAX_PAGE_SIZE {
         return Err(AppError::Validation(format!(
             "page_size must not exceed {MAX_PAGE_SIZE}"
         )));
     }
     ```
     rejects any `page_size` above `100` — so *every single call* this
     hook ever made failed backend validation before a single row was
     read, leaving `classes` permanently `[]` and `error` set to the
     (never surfaced verbatim in `ChildForm`'s generic message) string
     `"page_size must not exceed 100"`. This is the root cause: not a
     missing class, not a broken query, not a rendering bug — a
     frontend constant one hook picked (`200`) that exceeds a limit the
     backend has always enforced (`100`), which `useActiveTeachers`/
     `useTeachersLookup` (this hook's own stated precedent) had
     correctly matched (`100`) but this one didn't.
  4. **`ClassSelector` renders received data**: confirmed correct —
     it consumes the same `useClassesForSelection` hook, so it had the
     exact same bug (silently) on the Child Detail page's "Assigner une
     classe" dialog; fixing the hook fixes both call sites at once.
  5. **`ChildForm` correctly imports and uses `ClassSelector`**: not
     applicable — `ChildForm` never used `ClassSelector` (that
     component is only used by `AssignClassDialog` on
     `ChildDetailPage`); `ChildForm` builds its own inline `Select`
     directly from `useClassesForSelection`'s `classes` array. Both
     paths were traced and both had the identical root cause.
- **Result**: Completed. Root cause confirmed to be a single miscalibrated
  constant, fixed in one hook. `cargo check`/`cargo test` — unchanged,
  298 passing, 0 failures (no Rust file was touched, so nothing could
  regress). `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  2576 modules (same count as Phase 10.3 — no new file added). Scope
  verified via `find src src-tauri/src -mmin -10`, which returned
  exactly the 2 files listed below — nothing else was modified.
- **Files created**: none.
- **Files modified**:
  `src/features/children/hooks/use-classes-for-selection.ts`
  (`MAX_CLASSES` lowered from `200` to `100`, with a doc comment
  explaining why, referencing the backend's own `MAX_PAGE_SIZE`),
  `src/features/children/components/child-form.tsx` (the "Classe"
  `Select` is now disabled and its placeholder/helper text reads
  exactly "Aucune classe disponible" when zero classes exist, replacing
  the previous "Aucune classe créée pour le moment." and the
  previously-always-enabled-looking empty trigger). `PROJECT_STATUS.md`
  updated: Current Completed Phase checkpoint, a new Status paragraph,
  a new Completed Features bullet, a new Protected Working Modules
  entry, and Next Recommended Step. This file (adding this entry).
- **Root cause**: `useClassesForSelection`'s `MAX_CLASSES` constant
  (`200`) exceeded `class_service::list_classes`'s own `MAX_PAGE_SIZE`
  validation cap (`100`) — every request was rejected with
  `AppError::Validation`, silently leaving the "Classe" dropdown (and
  `ClassSelector`) permanently empty regardless of how many classes
  actually existed in the database. Not a database, repository,
  service, command, or API-shape bug — a single frontend constant
  picked without checking the backend's own limit.
- **Fix implemented**: lowered `MAX_CLASSES` to `100`
  (`use-classes-for-selection.ts`), matching the value
  `useActiveTeachers`/`useTeachersLookup` already use for the same
  "fetch every row in one page" pattern. Also tightened the empty-state
  UX per this step's explicit requirement: `child-form.tsx`'s "Classe"
  `Select` is disabled and reads exactly "Aucune classe disponible"
  when `classes.length === 0` (previously enabled with vaguer text),
  so the field visibly communicates unavailability instead of looking
  like a broken/empty control.
- **User flow after fix**: `Classes` → create a class → `Children` →
  "Ajouter un enfant" → the "Classe" dropdown now lists it (name,
  teacher, available/capacity places) → selecting it and saving sends
  `class_id` to `create_child` → the new child's detail page shows the
  assigned class and teacher, exactly as Phase 10.3 always intended.
- **Tests results**: `cargo test` 298/298 passing (unchanged — no
  backend file touched); `npx tsc --noEmit` clean; `npx vite build`
  succeeded (2576 modules, unchanged).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/dashboard/`, the PDF system
  (`pdf_service.rs`, `pdf_commands.rs`, `src/features/**pdf**`), every
  `src-tauri/` file, and every pre-existing Classes-module file — all
  confirmed untouched via `find -mmin -10`, which returned exactly the
  2 files listed above.
- **Next step**: unchanged from Phase 10.3 — Attendance, Payments,
  Scheduling, or Notifications is the next major module; no groundwork
  for any of them exists yet. Stopped here as instructed.

## Phase 10.4 — Subscription Management Foundation

- **Date**: 2026-09-26
- **Phase / Step**: Phase 10 / Step 10.4 — a brand-new, independent
  module (unlike Phase 10.3, this one depends on no prior entity except
  `children`, which it only ever reads by id, never modifies).
- **Description**: Goal was to let the daycare manage subscription
  plans (reusable templates, e.g. "Abonnement Mensuel Standard") and
  assign them to children (concrete, dated assignments, e.g. "Ahmed is
  subscribed to Mensuel Standard from 01/09/2026 to 30/09/2026") —
  explicitly two separate concepts, never merged. Full CRUD for plans;
  assign-only for child subscriptions, with `end_date` always computed
  automatically (`start_date + duration_days`), never entered by hand.
  Before writing anything, `class_repository.rs`/`class_service.rs`/
  `class_commands.rs` and the full `src/features/classes/` tree were
  re-read in full (the closest existing precedent: a full-CRUD entity
  with its own list/detail/edit pages and a dependent child-relationship
  concept), plus `employee_service.rs`'s `status`-defaulting convention
  and `child_service.rs`'s `parse_iso_date` duplicate.
- **Relationship design decision**: `subscription_plans` and
  `child_subscriptions` are two separate tables, not one — a plan is a
  reusable template consumed by many children over time, a child
  subscription is one concrete assignment for one date range. This
  mirrors the spec's own explicit instruction ("Do not mix these two
  concepts") and is structurally different from Phase 10.3's
  `children.class_id` (a one-to-one-at-a-time nullable FK): here a
  child can genuinely have *many* `child_subscriptions` rows over time
  (real history — renewals, past periods), so a join-style table was
  the only correct design, the same reasoning that already justified
  `child_parents` as a real table rather than a column.
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings or errors (commands consumed every newly-added function
  immediately, so no `#[allow(dead_code)]` needed at any layer).
  `cargo test` — 367 passing (298 + 69 new: 10 migration, 30
  repository, 37 service), zero failures. `npx tsc --noEmit` — clean.
  `npx vite build` — succeeded, 2601 modules (up from 2576). Scope
  verified via `find ... -newermt "2026-09-26"` (today's date) across
  every protected area named in this step's spec: zero files under
  `src/features/parents/`, `src/features/employees/`,
  `src/features/dashboard/`, the PDF system, or the core Class
  -assignment files (`class_repository.rs`, `class_commands.rs`,
  `child_repository.rs`, `child_service.rs`, `child_commands.rs`) were
  touched.
- **Files created**: `src-tauri/src/database/migrations/0009_create_subscriptions_tables.sql`,
  `src-tauri/src/models/{subscription_plan,child_subscription}.rs`,
  `src-tauri/src/repositories/{subscription_plan,child_subscription}_repository.rs`,
  `src-tauri/src/services/{subscription_plan,child_subscription}_service.rs`,
  `src-tauri/src/commands/{subscription_plan,child_subscription}_commands.rs`,
  `src/features/subscriptions/types/subscription.ts`,
  `src/features/subscriptions/api/subscriptions-api.ts`,
  `src/features/subscriptions/hooks/{use-debounced-value,
  use-subscription-plans,use-subscription-plan,
  use-create-subscription-plan,use-update-subscription-plan,
  use-delete-subscription-plan,use-assign-subscription-to-child,
  use-current-child-subscription,use-subscription-plans-for-selection,
  use-subscription-plans-lookup}.ts`,
  `src/features/subscriptions/components/{subscription-plans-toolbar,
  subscription-plans-table,subscription-plans-pagination,
  subscription-plan-form,subscription-plan-detail-card,
  delete-subscription-plan-dialog,assign-subscription-dialog}.tsx`,
  `src/features/subscriptions/pages/{subscription-plans-page,
  new-subscription-plan-page,subscription-plan-detail-page,
  edit-subscription-plan-page}.tsx`,
  `src/features/subscriptions/schemas/subscription-plan-schema.ts`,
  `src/features/subscriptions/lib/{subscription-format,
  subscription-plan-form-mapper}.ts`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  9 registered + 10 new tests), `src-tauri/src/models/mod.rs`,
  `src-tauri/src/repositories/mod.rs`, `src-tauri/src/services/mod.rs`,
  `src-tauri/src/commands/mod.rs` (each: 2 new `pub(crate) mod` lines),
  `src-tauri/src/lib.rs` (8 new command registrations),
  `src/config/navigation.ts` (1 new nav entry, `Repeat` icon),
  `src/App.tsx` (4 new `/subscriptions` routes, 1 filter-list update),
  `src/features/children/pages/child-detail-page.tsx` (new "Abonnement"
  section). `PROJECT_STATUS.md` updated: Current Completed Phase
  checkpoint, Current Phase/Step, a new Status paragraph, a new
  Completed Features bullet, a new Protected Working Modules entry, and
  Next Recommended Step all updated to match. This file (adding this
  entry).
- **Database changes**: migration 0009 — two new tables,
  `subscription_plans` (10 columns + 2 indexes) and
  `child_subscriptions` (10 columns + 2 indexes, one FK into `children`
  with `ON DELETE CASCADE`, one FK into `subscription_plans` with no
  `ON DELETE` clause). No existing table's schema changed in any way;
  `children`/`parents` completely untouched.
- **Backend implementation summary**: `subscription_plan_repository.rs`/
  `_service.rs`/`_commands.rs` mirror `class_repository.rs`/
  `_service.rs`/`_commands.rs` line-for-line in shape — full CRUD, a
  search+sort+paginate `list_subscription_plans`, and (unlike Classes)
  a real hard `delete_subscription_plan_command` wired all the way to
  a working UI button. `child_subscription_repository.rs`/`_service.rs`/
  `_commands.rs` own `assign_subscription_to_child` (validates the
  child exists — `AppError::NotFound`, the resource being acted on,
  same treatment `assign_child_to_class` gives an unknown `child_id` —
  and the plan exists — `AppError::Validation`, input data being
  validated, same treatment `validate_class_has_room` gives an unknown
  `class_id`), `get_current_child_subscription`, and
  `list_child_subscriptions`. No capacity check exists for subscriptions
  (unlike classes) — a plan has no seat limit, so nothing analogous to
  `validate_class_has_room` was needed.
- **Frontend implementation summary**: full `src/features/subscriptions/`
  feature slice mirroring `src/features/classes/`, a new `/subscriptions`
  route (`Repeat` icon — no pre-existing placeholder slot matched this
  concept, unlike Employees/Classes reusing Step 2's own routes), list
  page with real search/sort/paginate and "Voir"/"Modifier"/**"Supprimer"**
  row actions (the first working delete button in this app — every
  prior module's `useDeleteX` hook existed with no consumer until now),
  create/edit sharing one `SubscriptionPlanForm`, a read-only detail
  page. `ChildDetailPage` gained an "Abonnement" section (current
  subscription via `useCurrentChildSubscription` + a new
  `useSubscriptionPlansLookup` cross-feature hook for the plan's title,
  mirroring `useTeachersLookup`'s "no status filter, for display" shape)
  and `AssignSubscriptionDialog` (plan `Select` + `FrenchDateSelect`,
  with a client-side `end_date` *preview* computed the same day-add way
  SQLite does — display only; the persisted value always comes back
  from the backend's own response).
- **Subscription calculation logic**: `end_date` is never sent by the
  frontend — `AssignSubscriptionInput` has no field for it at all. The
  backend fetches the referenced plan's `duration_days`, then calls
  `child_subscription_repository::compute_end_date(conn, start_date,
  duration_days)`, which asks SQLite itself to compute `date(start_date,
  '+' || duration_days || ' days')` — correctly handling month-length
  and leap-year boundaries for free (verified by a dedicated repository
  test: `2026-12-20` + 15 days → `2027-01-04`). No date/time crate was
  added, matching this project's existing `strftime`-based convention.
- **User flow**: `Abonnements` → "Ajouter un abonnement" → fill
  title/type/duration/price/fees/description → save → appears in the
  list. From a child's profile → "Ajouter un abonnement" → pick a plan
  and a start date → the end date is shown computed automatically →
  Save → the Child Profile's "Abonnement" section now shows the plan
  name, dates, price, and status. Editing/deleting a plan works from
  its own "Voir"/"Modifier"/"Supprimer" row actions in the Abonnements
  list; deleting a plan that a child is subscribed to is rejected.
- **Tests results**: `cargo test` 367/367 passing (0 failures); `npx
  tsc --noEmit` clean; `npx vite build` succeeded (2601 modules).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/dashboard/`, the PDF system,
  and the core Class-assignment logic (`class_repository.rs`,
  `class_commands.rs`, `child_repository.rs`, `child_service.rs`,
  `child_commands.rs`) — confirmed via a file-modification-time scan
  keyed to today's date, not merely assumed.
- **Next step**: Attendance, Payments, Scheduling, or Notifications —
  the next major module; `child_subscriptions.amount_paid` already
  exists (nullable, no UI input yet) as an obvious first hook for a
  future Payments module. Smaller gaps: no "Cancelled" action anywhere
  in the UI; no full subscription-history view on the Child Profile
  (only "the current one" is shown); no "subscribers of this plan" list
  on the plan's own detail page. Stopped here as instructed — no
  Payments, Attendance, Scheduling, or Notifications work was started.

## Phase 10.4.1 — Child Subscription Management

- **Date**: 2026-09-26
- **Phase / Step**: Phase 10 / Step 10.4.1 — a frontend-only extension
  of Phase 10.4, surfacing three capabilities its own backend had
  already been built to support but shipped with no UI for: a
  discount/total breakdown, a renewal action, and a full subscription
  history.
- **Description**: Goal was to add real child-subscription management
  inside the Child Detail page's existing "Abonnement" section: an
  "Ajouter un abonnement" flow that shows the plan's price/fees/duration
  automatically, accepts a "Remise" (discount), and computes/saves a
  "Total"/"Total final"; a "Renouveler" action that appears when a
  subscription is expired or nearing expiry, creating a brand-new
  record without ever touching the previous one; and a "Historique
  abonnement" table listing every subscription a child has ever had.
  Before writing anything, Phase 10.4's own `assign-subscription-dialog.tsx`,
  `child_subscription_service.rs`, and `AssignSubscriptionInput`'s
  existing (but previously unused) `amount_paid` field were re-read in
  full — the backend groundwork for this exact step had already been
  laid down and needed no changes.
- **Design decision — where "Total final" lives**: `Total = plan.price
  + plan.registration_fee + plan.books_fee` is *never* stored — it's
  recomputed live from the selected plan's *current* fields every time
  the assign/renew dialog opens, the same "don't store what can be
  computed" treatment already given to a child's age (rule 47) and a
  class's `available_places`. `Total final = Total - Remise`, by
  contrast, *is* persisted — as `amount_paid`, a column
  `child_subscriptions` already had (Phase 10.4 deliberately left it
  nullable, documented as "waiting for a future Payments module").
  The reason `Total final` can't follow the same "just recompute it"
  rule `Total` does: a plan's price/fees can be edited later via
  `update_subscription_plan`, and a past subscription's history must
  keep reflecting what the child actually agreed to pay *at the time*,
  not whatever the plan happens to cost today — the same reasoning
  `registration_number` is generated once and never recomputed.
- **Result**: Completed. **Zero backend files touched** — `cargo
  check`/`cargo check --tests`/`cargo test` all confirm this (367
  passing, unchanged from Phase 10.4, nothing to regress). `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, 2604 modules (up
  from 2601 — the 3 new frontend files). Scope verified via `find src
  src-tauri/src -mmin -15` (isolating this step's edits from
  earlier-today's Phase 10.4 work): exactly 6 files touched, all listed
  below, none of them backend, none under `src/features/parents/`,
  `src/features/employees/`, or `src/features/classes/`.
- **Files created**:
  `src/features/subscriptions/components/renew-subscription-dialog.tsx`,
  `src/features/subscriptions/hooks/use-child-subscriptions.ts`,
  `src/features/children/components/child-subscription-section.tsx`.
- **Files modified**:
  `src/features/subscriptions/components/assign-subscription-dialog.tsx`
  (fee breakdown, "Remise" input, Total/Total final, new
  `defaultSubscriptionId`/`defaultStartDate`/`triggerVariant`/
  `dialogTitle`/`dialogDescription` props for reuse by the renewal
  dialog), `src/features/subscriptions/lib/subscription-format.ts`
  (`addDaysToIsoDate` — extracted from the assign dialog's own
  previously-private `previewEndDate`, now shared — and
  `isSubscriptionNearExpiry`), `src/features/children/pages/child-detail-page.tsx`
  (the inline "Abonnement" `Card` replaced by `<ChildSubscriptionSection>`,
  removing now-unused imports/state). `PROJECT_STATUS.md` updated:
  Current Completed Phase checkpoint, Current Phase/Step, a new Status
  paragraph, a new Completed Features bullet, a new Protected Working
  Modules entry, and Next Recommended Step. This file (adding this
  entry).
- **Components created**: `ChildSubscriptionSection` (the "Abonnement"
  section itself — current subscription summary, action buttons, and
  the history table); `RenewSubscriptionDialog` (thin wrapper around
  `AssignSubscriptionDialog` with renewal-specific defaults/labels).
  `AssignSubscriptionDialog` itself was extended, not replaced.
- **Hooks used**: `useCurrentChildSubscription`,
  `useSubscriptionPlansLookup`, and `useAssignSubscriptionToChild` (all
  pre-existing, from Phase 10.4) plus the one new hook,
  `useChildSubscriptions` (wraps the pre-existing, previously
  -unconsumed `list_child_subscriptions_command`). No direct `invoke()`
  anywhere in any component — `Page/Component → Hook → API → Command`
  held throughout.
- **User flow**: Child Detail → "Abonnement" section → if no active
  subscription, "Aucun abonnement actif" + "Ajouter un abonnement" →
  pick a plan and a start date → price/fees/duration/end date appear
  automatically → optionally enter a "Remise" → "Total"/"Total final"
  update live → Save → the section now shows the new subscription and
  "Historique abonnement" gains a row. If the current subscription is
  expired or within 7 days of its end date, a "Renouveler" button also
  appears, pre-filled with the same plan and a start date the day after
  the old one's end date — confirming (or adjusting) and saving creates
  a second, independent history row.
- **Renewal logic**: `RenewSubscriptionDialog` is not a new backend
  operation — it calls the exact same `assign_subscription_to_child`
  command `AssignSubscriptionDialog` does, just pre-filled
  (`defaultSubscriptionId` = the expiring subscription's own plan,
  `defaultStartDate` = `addDaysToIsoDate(expiringSubscription.end_date,
  1)`). Because that command only ever `INSERT`s a new
  `child_subscriptions` row (no `UPDATE`/`DELETE` code path exists at
  all in `child_subscription_service.rs`/`_repository.rs`), a renewal
  is *structurally* incapable of overwriting or deleting the
  subscription it renews — the same class of guarantee already
  verified for `remove_parent_from_child` in Step 9.3.3, just even
  stronger here since the "can't touch other rows" property comes from
  there being no mutation function to call in the first place, not from
  a delete-by-primary-key restriction. The "expired or near expiry"
  trigger (`isSubscriptionExpired`/`isSubscriptionNearExpiry`, a new
  7-day window) is purely a *display* decision (whether to show the
  button) — the backend does not care whether a subscription is
  "expired" when accepting a new assignment; it only ever validates
  that the child and plan exist, per Phase 10.4.
- **Tests results**: `cargo test` 367/367 passing (unchanged, 0
  failures — no backend file touched); `npx tsc --noEmit` clean; `npx
  vite build` succeeded (2604 modules).
- **Protected modules untouched**: every `src-tauri/` file (zero
  touched at all this step), `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/` — confirmed via
  `find src src-tauri/src -mmin -15`, which returned exactly the 6
  files listed above (3 new, 3 modified), all within
  `src/features/subscriptions/` or `src/features/children/`.
- **Next step**: unchanged from Phase 10.4 — Attendance, Payments,
  Scheduling, or Notifications is the next major module; Payments now
  has real `amount_paid` data across every new subscription to build on.
  Smaller gaps: no "Cancelled" UI action; no "subscribers of this plan"
  list on `SubscriptionPlanDetailPage`. Stopped here as instructed — no
  Payments, Attendance, Scheduling, or Notifications work was started.

## Context Preservation Checkpoint Before Compact (2)

- **Date**: 2026-09-26
- **Purpose**: A second documentation-only checkpoint, taken
  immediately before a context-window compaction, so the project's
  exact state is fully recoverable without re-deriving it from source
  — same purpose as the first checkpoint (above, 2026-09-24, taken
  after Phase 10.1.1). No application logic, database schema, backend
  code, or frontend code was touched this pass. Verified this by
  re-running the full check suite immediately before writing anything:
  `cargo check --tests` clean (zero warnings), `cargo test` 367/367
  passing, `npx tsc --noEmit` clean, `npx vite build` succeeded (2604
  modules) — identical results to Phase 10.4.1's own final report,
  confirming nothing drifted between that phase's completion and this
  checkpoint. `PROJECT_STATUS.md`, `DEVELOPMENT_LOG.md` (this entry),
  and `AI_PROJECT_CONTEXT.md` are the only files this checkpoint
  modifies. No migration was run.

### Current completed phase

**Phase 10.4.1 — Child Subscription Management — COMPLETED.** This
closes out everything built since the first checkpoint: Phase 10.2
(Class/Group Management Foundation), Phase 10.3 (Child Class Assignment
Management), Phase 10.3.1 (a bug fix to that same feature), Phase 10.4
(Subscription Management Foundation), and Phase 10.4.1 (Child
Subscription Management — discount/total breakdown, renewal, full
history) — on top of the already-complete Phases 2–9 and 10.1–10.1.1
this file's first checkpoint already recorded. See `PROJECT_STATUS.md`'s
"Current Completed Phase" section for the itemized module checklist.

### Current architecture

Unchanged in shape since the first checkpoint, now with three more
entities/relationships reusing it end to end: backend
`commands/ → services/ → repositories/ → database/`, one-directional,
no layer skipped (`Child`, `Parent`, `ParentDocument`, `ChildParent`,
`Employee`, `Class`, `SubscriptionPlan`, `ChildSubscription` all follow
the identical shape). Frontend: `src/features/<feature>/{types,api,
hooks,components,pages,schemas,lib}`, no direct `invoke()` outside an
`api/` module, no React Query (hand-rolled race-safe hooks throughout).
SQLite in the OS app-local data directory, versioned migrations only
(0001–0009 applied), WAL mode, foreign keys on. Files (photos, PDFs)
stored on disk with only a path in SQLite, never a BLOB. Entity
dependency order as it stands today:

```
Children
    |
Parents
    |
Child-Parent Relationship
    |
Employees
    |
Classes / Groups
    |
Child <-> Class Assignment
    |
Subscription Plans
    |
Child <-> Subscription Assignment
    |
Next:
Attendance, Payments, Scheduling, Notifications
```

### Important architecture decisions — Subscription Management (new since the first checkpoint)

- **`SubscriptionPlan` and `ChildSubscription` are two separate
  entities/tables, never merged.** A plan (`subscription_plans`) is a
  reusable *template* — e.g. "Abonnement Mensuel Standard" — created
  once and offered to any number of children over time. A child
  subscription (`child_subscriptions`) is one *concrete assignment* of
  a specific child to a specific plan for one specific date range —
  e.g. "Ahmed is subscribed to Mensuel Standard from 01/09/2026 to
  30/09/2026." Editing a plan's price/fees later never rewrites any
  child's already-recorded `child_subscriptions` row.
- **A child subscription is assigned, not configured** — the only
  business rule Phase 10.4 introduced is date math
  (`end_date = start_date + subscription_plan.duration_days`, computed
  server-side via SQLite's own `date()` function, never accepted as
  frontend input, the same "backend-generated, never hand-entered"
  treatment already given `registration_number`). There is no capacity
  limit on a plan (unlike `classes.capacity`) — any number of children
  may be assigned to the same plan concurrently.
- **A child can have many `child_subscriptions` rows over time — real
  history, not a single current-value column.** This is structurally
  different from `children.class_id` (Phase 10.3's one-to-one-at-a-time
  nullable FK): a child's class assignment has no need for history, but
  subscriptions explicitly do (renewals, past periods), so a proper
  join-style table was the only correct design here — the same
  reasoning that already justified `child_parents` as a real table
  rather than a column. "The child's current subscription" is resolved
  as *the most recently started row* (`ORDER BY start_date DESC, id
  DESC LIMIT 1`), never a stored flag.
- **Subscription history must be preserved — a renewal always creates
  a brand-new `child_subscriptions` row, never overwrites or deletes
  the one it renews.** `RenewSubscriptionDialog` (Phase 10.4.1) is
  structurally incapable of touching the previous row: it calls the
  exact same `assign_subscription_to_child` command a fresh assignment
  does (no separate "renew" backend operation exists), which only ever
  `INSERT`s — there is no `UPDATE`/`DELETE` code path for
  `child_subscriptions` anywhere in this codebase today. This
  guarantee is therefore structural (no mutation function to call),
  not merely a convention — the strongest version of the same class of
  guarantee already verified for `remove_parent_from_child` in Step
  9.3.3.
- **"Expired"/"near expiry" are purely derived, never stored.** The
  `child_subscriptions.status` column only ever holds `ACTIVE` or
  `CANCELLED` (an explicit admin action). Whether a subscription's date
  range has already elapsed, or is closing in within a 7-day window
  (`isSubscriptionExpired`/`isSubscriptionNearExpiry` in
  `subscription-format.ts`), is computed fresh on every render by
  comparing `end_date` to today — the same "never store what can be
  computed" rule (rule 47) already applied to a child's age.
- **`Total` (a plan's own price + fees) is never stored; `Total final`
  (after a discount) is.** `Total = price + registration_fee +
  books_fee`, recomputed live from the plan's *current* fields every
  time the assign/renew dialog opens — a pure preview. `Total final =
  Total − Remise` is persisted as `child_subscriptions.amount_paid` (a
  column that existed since Phase 10.4 but stayed `NULL` until Phase
  10.4.1 gave it a real input): a plan's price can change later via
  `update_subscription_plan`, and a past subscription's history must
  keep reflecting what was actually agreed *at assignment time*, not
  whatever the plan happens to cost today.

### Remaining roadmap (priority order)

1. **Subscription monitoring page + filters/statistics** — genuinely
   not started. Everything shipped so far is scoped to *one child at a
   time* (the Child Profile's own "Abonnement" section); there is no
   daycare-wide view of expiring subscriptions, counts by plan/type, or
   revenue-style totals from `amount_paid`. Would need a new backend
   query (a cross-child `list_child_subscriptions` with optional
   filters, mirroring `EmployeeListFilter`'s AND-combined shape) and
   likely a new page/route or Dashboard widget.
2. Smaller Subscriptions polish: no "Cancelled" UI action yet (the
   enum/column exist, unused); no "subscribers of this plan" list on
   `SubscriptionPlanDetailPage`; the 7-day near-expiry window is a
   reasonable default, not a spec'd number.
3. **Payments** — later than the monitoring/statistics page, per this
   checkpoint's own explicit ordering. `child_subscriptions.amount_paid`
   is real, populated data as of Phase 10.4.1 and is the natural
   "amount owed" reference point a future Payments module would build
   on — but no `payments` table, installment tracking, or receipt UI
   exists yet.
4. **Attendance, Scheduling, Notifications** — not started at all,
   same as the first checkpoint recorded; no groundwork exists for any
   of them.
5. Longer-standing, lower-priority Known Issues (see
   `PROJECT_STATUS.md`'s own "Known Issues" section for full detail):
   #1 child card PDF prints a parent's phone number (contradicts rule
   75); #3 no `.git` repository exists; #4 "Activité récente" has no
   edit/update activity type; #5 `delete_parent`/`delete_employee`
   remain genuine hard deletes with no frontend button. (Former #2,
   Dashboard "Groupes" placeholder, resolved once Phase 10.2 shipped.)
6. Smaller, lower-priority polish carried over unchanged from the first
   checkpoint: Parent Module (linked parent's name inline on the Child
   Profile row; a `ParentDetailPage`-side view of linked children);
   Employee Module (no "Supprimer"/deactivate button beyond the Edit
   form's `status` field; no document replace/remove UI); Class Module
   (no "Supprimer" button; the `ClassForm` teacher-dropdown limitation
   when an assigned teacher later goes `INACTIVE`).

This checkpoint modifies documentation only. Stopped here as
instructed — no code, schema, or migration changes were made.

## Phase 10.4.2 — Subscription Detail & Payment Receipt Generation

- **Date**: 2026-09-26
- **Phase / Step**: Phase 10 / Step 10.4.2 — improves the Child
  Subscription section's current-subscription card with two of its
  three named actions still missing real behavior ("Voir détail",
  "Imprimer reçu"; "Renouveler" already shipped in Phase 10.4.1).
- **Description**: Goal was a read-only subscription detail view (Child
  Information, Subscription Information, Financial Information) and a
  professional payment receipt PDF (crèche header, receipt/client/
  subscription info, a financial table, a summary, a signature area,
  and an auto-generated-document footer), openable/printable/savable
  through the existing PDF architecture — explicitly not a second one.
  Before writing anything, `pdf_service.rs`/`attestation.rs`/`card.rs`/
  `text_layout.rs`/`image_placement.rs`/`logo.rs` and
  `child-subscription-section.tsx`/`subscription-format.ts` were
  re-read in full: the existing PDF module's exact
  header/title/body-layout shape and its `CRECHE_INFO`/logo/Open-via
  -OS-viewer/Save-As-dialog conventions were the templates to extend,
  not replace.
- **Database check (before writing anything)**: confirmed every field
  both new features need already exists on `subscription_plans`
  (`price`/`registration_fee`/`books_fee`/`duration_days`/`description`/
  `subscription_type`) and `child_subscriptions`
  (`start_date`/`end_date`/`amount_paid`/`status`) — no migration, no
  new column, exactly as instructed ("prefer existing fields... do not
  add columns unless absolutely necessary"). The one real gap was
  *derived* data (subtotal, discount, remaining days, a receipt
  reference number), all computable from what already exists.
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings (the two new commands consumed every newly-added
  function immediately). `cargo test` — 371 passing (367 + 4 new PDF
  -generation tests), zero failures. `npx tsc --noEmit` — clean. `npx
  vite build` — succeeded, 2605 modules (up from 2604 — one new
  `.tsx` file). Scope verified two ways: `find src src-tauri/src -mmin
  -90` (this step's own edit window) returned exactly 9 files; a
  second, targeted scan of every pre-existing `pdf_service/` submodule
  file (`attestation.rs`/`card.rs`/`barcode.rs`/`logo.rs`/
  `text_layout.rs`/`image_placement.rs`) against this step's start time
  confirmed **zero** of them were touched — only new functions were
  appended to `pdf_service.rs`/`pdf_commands.rs`/`lib.rs`, and one
  brand-new sibling file (`receipt.rs`) was added alongside them.
- **Files created**: `src-tauri/src/services/pdf_service/receipt.rs`,
  `src/features/subscriptions/components/subscription-detail-dialog.tsx`.
- **Files modified**: `src-tauri/src/services/pdf_service.rs` (new `mod
  receipt;`, new imports, `RECEIPT_FILE_PREFIX` constant,
  `subscription_status_label_fr` helper, `generate_child_subscription_receipt_pdf`,
  4 new tests — every existing function/test left byte-for-byte
  unchanged), `src-tauri/src/commands/pdf_commands.rs` (2 new commands,
  `open_child_subscription_receipt`/`save_child_subscription_receipt_as`),
  `src-tauri/src/lib.rs` (2 new command registrations),
  `src/features/subscriptions/api/subscriptions-api.ts` (2 new
  functions wrapping those commands),
  `src/features/subscriptions/lib/subscription-format.ts`
  (`remainingDays`, `childSubscriptionStatusLabel` — extracted from
  `ChildSubscriptionSection`'s own private `statusLabel` — and
  `computeSubscriptionFinancials` + its `SubscriptionFinancials` type),
  `src/features/children/components/child-subscription-section.tsx`
  (new "Voir détail"/"Imprimer reçu"/"Télécharger" buttons on the
  current-subscription card, wired to `SubscriptionDetailDialog` and
  the two new receipt commands; now accepts `child`/`classes`/
  `childParents` props instead of a bare `childId`, reusing data
  `ChildDetailPage` already loads rather than re-fetching),
  `src/features/children/pages/child-detail-page.tsx` (passes the 3
  new props through). `PROJECT_STATUS.md` updated: Current Completed
  Phase checkpoint, Current Phase/Step, a new Status paragraph, a new
  Completed Features bullet, a new Protected Working Modules entry, and
  Next Recommended Step (including a new "Crèche Settings module" item
  the receipt's header structure now anticipates). This file (adding
  this entry).
- **Database changes**: none. No migration, no new column, no new
  table — every figure the detail view/receipt display was already on
  `subscription_plans`/`child_subscriptions` after Phase 10.4.1.
- **Backend implementation summary**: `pdf_service/receipt.rs` mirrors
  `attestation.rs`'s centered-header/title/left-aligned-body shape,
  extended with a client-information block, a manually-laid-out
  financial table (label/qty/unit-price/total columns, right-aligned
  numbers via the existing `text_layout::estimate_text_width_mm`), a
  summary block, and a two-column signature area (`Op::DrawRectangle`
  thin fills as horizontal rules, the same primitive `card.rs` already
  uses for its own filled rectangles). `generate_child_subscription_receipt_pdf`
  (new, in the existing `pdf_service.rs`) assembles a `ReceiptData` by
  reading `child_subscription_repository`/`subscription_plan_repository`/
  `child_repository`/`class_repository`/`child_parent_repository`/
  `parent_repository` directly (repositories, not services — the same
  convention the file's own pre-existing `load_child` helper already
  uses for read-only PDF generation), computes
  subtotal/discount/final/remaining amounts with the exact same formula
  `subscription-format.ts::computeSubscriptionFinancials` uses
  (necessarily duplicated across the Rust/TS boundary — PDF generation
  cannot import a `.ts` module, the same tradeoff already accepted for
  `CrecheInfo`), and hands it to `receipt::build_receipt_page`. Two new
  commands mirror `open_child_attestation`/`save_attestation_as`
  exactly in shape.
- **Frontend implementation summary**: `SubscriptionDetailDialog` (new)
  renders three sections from data already available on the Child
  Detail page (`child`, `classes`, `childParents` — no new fetch except
  a lazily-triggered `useParent` for the first linked parent's name/
  phone) plus the current `ChildSubscription`/`SubscriptionPlan` pair;
  its Financial Information section is a direct render of
  `computeSubscriptionFinancials`'s output, never recomputed ad hoc.
  `ChildSubscriptionSection` gained "Voir détail" (opens the dialog),
  "Imprimer reçu" (`openChildSubscriptionReceipt`), and "Télécharger"
  (`saveChildSubscriptionReceiptAs`) buttons on the current-subscription
  card, guarded by a `pendingReceiptAction` flag (one receipt action in
  flight at a time), mirroring `ChildDocumentsTable`'s own
  `runAction`/`pendingAction` pattern for its attestation/card/
  certificate buttons — no dedicated hook was introduced for these
  fire-and-forget "open/save a generated document" actions, the same
  established precedent `openChildAttestation`/`saveAttestationAs`
  already use when called directly from a component.
- **PDF generation logic**: the receipt is regenerated from the
  subscription's *current* database state on every Open/Save (never
  cached), exactly like the attestation/card. Its financial lines split
  into two categories: `Sous-total` (= `plan.price +
  plan.registration_fee + plan.books_fee`) is always computed from the
  plan's *current* fields — a disclosed, documented approximation if
  the plan's price has changed since this subscription was assigned;
  `Remise`/`Total facturé`/`Montant payé`/`Reste à payer` all derive
  from `child_subscriptions.amount_paid`, the one number that *is*
  historically locked in, printing "—" (never a fabricated figure) for
  the handful of pre-Phase-10.4.1 rows that predate that column being
  populated. The receipt reference number
  (`REC-{child_subscription_id:06}`) is derived directly from the
  already-unique, already-immutable `child_subscriptions.id` primary
  key — no new sequence, table, or column needed to make it unique.
- **User flow**: Child Detail → "Abonnement" section → current
  subscription's "Voir détail" opens a dialog with the child's info,
  the subscription's own info (including "Jours restants"), and the
  full financial breakdown. "Imprimer reçu" (on the card or inside the
  dialog) regenerates and opens the receipt PDF in the OS's default
  viewer, where the user can print it like any other document in this
  app; "Télécharger" regenerates it and opens a native Save As dialog
  to keep a copy anywhere.
- **Tests results**: `cargo test` 371/371 passing (0 failures); `npx
  tsc --noEmit` clean; `npx vite build` succeeded (2605 modules).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`, the Dashboard,
  and every pre-existing PDF submodule file — confirmed via a
  file-modification-time scan scoped to this step's own edit window,
  which returned exactly the 9 files listed above.
- **Next step**: unchanged in ordering from the last checkpoint —
  Subscription monitoring/filters/statistics, then a Crèche Settings
  module (now with an even clearer motivating example: the receipt's
  hardcoded header), then Payments, then Attendance/Scheduling/
  Notifications. Stopped here as instructed — no Crèche Settings, no
  Payments module, no Attendance, no Notifications work was started.

## Context Preservation Checkpoint Before Compact (3)

- **Date**: 2026-09-26
- **Purpose**: A third documentation-only checkpoint, taken immediately
  before a context-window compaction — same purpose as the first
  (2026-09-24, after Phase 10.1.1) and second (2026-09-26, after Phase
  10.4.1) checkpoints. No application logic, database schema, backend
  code, or frontend code was touched this pass. Verified this by
  re-running the full check suite immediately before writing anything:
  `cargo check --tests` clean (zero warnings), `cargo test` 371/371
  passing, `npx tsc --noEmit` clean, `npx vite build` succeeded (2605
  modules) — identical to Phase 10.4.2's own final numbers, confirming
  nothing drifted since. Also spot-checked the filesystem directly
  against what the docs claim: 9 migrations on disk
  (`0001`–`0009_create_subscriptions_tables.sql`), `src/features/`
  containing exactly `children`/`parents`/`employees`/`classes`/
  `subscriptions`/`dashboard`, and `pdf_service/` containing exactly
  `attestation.rs`/`barcode.rs`/`card.rs`/`image_placement.rs`/
  `logo.rs`/`receipt.rs`/`text_layout.rs` — all matching
  `PROJECT_STATUS.md`/`AI_PROJECT_CONTEXT.md` exactly.
  `PROJECT_STATUS.md`, `DEVELOPMENT_LOG.md` (this entry), and
  `AI_PROJECT_CONTEXT.md` are the only files this checkpoint modifies.
  No migration was run.

### 1. Completed modules (verified against source, not assumed)

✅ Children — full CRUD, photo, medical certificate, real PDF
generation, Dashboard integration, class assignment, subscription
section.
✅ Parents — full CRUD including Edit, parent documents, PDF opening.
✅ Parent Documents — file-based, app-managed storage, never a BLOB.
✅ Child-Parent Relationships — create-from-context/associate-existing/
replace/dissociate, all operating on `child_parents` only.
✅ Employees — full CRUD, professional profile (photo/contact/type/
status/level/salary/hire date/barcode/identity document/diploma).
✅ Employee Profile Enhancement — Phase 10.1.1's migration 0006
additions, folded into the same entity above.
✅ Class / Group Management — full CRUD, `validate_teacher` business
rule, dynamic capacity statistics, Class Detail roster.
✅ Child Class Assignment — `children.class_id`, assign/change/remove,
capacity enforced, the Phase 10.3.1 dropdown bug fixed.
✅ Subscription Plans Foundation — full CRUD including a genuine hard
delete (blocked while in use), the reusable template entity.
✅ Child Subscription Management — assign/renew/history, discount/Total
final breakdown persisted as `amount_paid`.
✅ Subscription Detail & Payment Receipt Generation — "Voir détail"
view, professional receipt PDF, Open/Print (via the OS viewer)/Save.

Every one of these is independently verified in `PROJECT_STATUS.md`'s
own "Completed Features"/"Protected Working Modules" sections (each
phase's own file-modification-time scan is recorded there), not merely
asserted here.

### 2. Current project state

**Current working phase**: none — Phase 10.4.2 is the most recently
completed work, and no new phase has been started since. **Completed
functionality**: everything in section 1 above, full-stack, tested.
**Existing user flows** (all real, not mocked):
- Enroll a child, attach a photo/medical certificate, generate its
  attestation/card PDFs.
- Link a parent to a child (create-new or associate-existing), manage
  that relationship (replace/dissociate), edit the parent's own record.
- Manage employees (full profile, photo, documents, `ACTIVE`/`INACTIVE`
  lifecycle).
- Manage classes (create/edit/view, responsible teacher restricted to
  active teachers, dynamic capacity stats, roster on the Class Detail
  page).
- Assign/change/remove a child's class from the Child Profile, with
  capacity enforced.
- Manage subscription plans (create/edit/view/delete — delete blocked
  while any child is subscribed).
- From a Child Profile's "Abonnement" section: assign a subscription
  (plan + start date + optional discount, end date computed
  automatically), renew an expired/near-expiry one (new row, old
  history untouched), view full history, view one subscription's full
  detail, and print/save a professional payment receipt PDF.

**Remaining unfinished tasks**: see section 6 below (Remaining
Roadmap) — nothing is "in progress," everything listed there is simply
not yet started.

### 3. Business decisions (cumulative, still in effect)

- **Subscription plans are reusable templates; child subscriptions are
  separate, concrete, dated records linked to a child** — never
  merged. A plan is edited/deleted independently of any child; a child
  subscription is one row referencing a plan for one date range.
- **A child can have many `child_subscriptions` rows over time — this
  is deliberate, real history**, not a limitation: unlike
  `children.class_id` (one-to-one-at-a-time), subscriptions need
  renewal/past-period history, so a proper table was used instead of a
  column, the same reasoning already applied to `child_parents`.
- **Renewal always creates a new `child_subscriptions` row and never
  overwrites the one it renews.** This is structural, not a
  convention: the only write path (`assign_subscription_to_child`)
  contains no `UPDATE`/`DELETE` logic for this table at all — a
  renewal is mechanically incapable of touching prior history.
- **Subscription history must always be preserved** — confirmed by the
  above, and by the receipt/detail view's own honesty rule: a
  subscription's `amount_paid` (its "Total final") is read as
  originally recorded, never recomputed from a plan's possibly-changed
  current price; only the plan-derived `Sous-total`/price/fees lines
  are (disclosed as a known approximation for older rows).
- **PDF receipts (and every generated document) must read crèche
  identity from one centralized source, so a future Crèche Settings
  module can update every document automatically.** `CRECHE_INFO`
  (duplicated once in `.ts`, once in `.rs` — a language-boundary
  necessity, not a design flaw) is that source today; replacing its
  values (or the source itself, once Settings exists) requires no
  change to `attestation.rs`/`card.rs`/`receipt.rs` themselves.
- **Modules must remain separated and maintainable.** Every phase adds
  new files (a new repository/service/command trio, a new
  `src/features/<name>/` slice) rather than reworking a previously
  -shipped module's own files — verified, not just intended, via a
  file-modification-time scan at the end of every phase in this
  project's history.
- **`delete_parent`/`delete_employee` remain genuine hard deletes**
  with no frontend button; `delete_subscription_plan` is also a hard
  delete but *does* have a working button, blocked by the database
  while any child is subscribed to that plan.
- **Employee/Class/Subscription-Plan enums with a business-named
  closed list get a Rust enum + database `CHECK`** (`EmployeeType`,
  `EmployeeStatus`, `SubscriptionType`, `SubscriptionPlanStatus`,
  `ChildSubscriptionStatus`); open-ended "examples only" fields
  (`child_parents.relation`, `classes.level`) stay free `TEXT`.
- **Files are never stored as BLOBs anywhere in this project** — only
  a path in SQLite, the Rust backend owns the actual copy on disk.

### 4. Current architecture

```
Database (SQLite, versioned migrations 0001-0009, WAL, FK on)
    |
Models (shared domain types + enum ToSql/FromSql impls)
    |
Repositories (the only place SQL is written)
    |
Services (business validation/rules, orchestrate repositories)
    |
Commands (the Tauri IPC boundary — never contain SQL)
    |
API (src/features/<name>/api/*.ts — the only place invoke() is called)
    |
Hooks (hand-rolled, race-safe useState/useEffect/useRef — no React Query)
    |
Components (render props/hook state; may cross-import another
    feature's hook/API directly for validation or display, never its
    internals)
    |
Pages (compose components, own routing/navigation)
```

Confirmed still true, checked directly against source at this
checkpoint:
- **No direct `invoke()` inside any component** — every IPC call goes
  through a feature's own `api/*.ts` module.
- **Existing modules remain protected** — every phase's own
  file-modification-time scan (recorded in `PROJECT_STATUS.md`'s
  "Protected Working Modules" section) shows zero changes to
  previously-shipped modules beyond the minimal required registration
  edits, phase after phase, with no exception so far.
- **Hooks/services are reused whenever possible, not duplicated** —
  e.g. `useTeachersLookup`/`useSubscriptionPlansLookup`/`useParent`
  consumed across feature boundaries; `child_repository`/
  `subscription_plan_repository` read directly by
  `child_subscription_service`/`pdf_service` for validation/document
  generation. Only small, generic *leaf* helpers (`escape_like`,
  `require_non_empty`, `parse_iso_date`, `toErrorMessage`,
  `use-debounced-value.ts`) are deliberately duplicated, and only when
  the original lives in a file that is off-limits to modify for that
  step — always documented inline as a deliberate tradeoff, never an
  oversight.

### 5. Database state

Existing tables and what they hold today (all verified against the
actual migration files on disk, 0001–0009):
- **`children`** — the root entity; gained `class_id` (migration 0008,
  nullable FK into `classes`, `ON DELETE SET NULL`) on top of its
  original Phase 1–3 columns.
- **`parents`** / **`parent_documents`** / **`child_parents`**
  (migration 0004) — parent records, their file-based documents, and
  the many-to-many link table between children and parents.
- **`employees`** (migration 0005, extended by migration 0006) — full
  professional profile, `status` lifecycle.
- **`classes`** (migration 0007) — `teacher_id` FK into `employees`, no
  `ON DELETE` clause (blocks deleting an in-use teacher).
- **`subscription_plans`** / **`child_subscriptions`** (migration
  0009) — the reusable-template/concrete-assignment pair; the latter's
  `child_id` FK cascades on delete, its `subscription_id` FK does not
  (blocks deleting an in-use plan).

Relationships, as they stand today:

```
Child
    |
    ├── Parent relationship (child_parents, many-to-many)
    ├── Class assignment (children.class_id, one-to-one-at-a-time,
    |       nullable FK, no history needed)
    └── Subscription history (child_subscriptions, one-to-many,
            real history — renewals/past periods all kept)
```

No table was added, removed, or altered at this checkpoint — this
section is a restatement of Phase 10.4.2's already-shipped schema, not
a new change.

### 6. Remaining roadmap (priority order)

1. **Crèche Settings module** — replace the hardcoded `CRECHE_INFO`
   (`.ts`+`.rs`) with a real, editable entity; every generated document
   already reads from this one source, so this is the only change
   needed for all of them to pick it up.
2. **Subscription monitoring page** — a daycare-wide view (e.g. every
   subscription expiring soon across all children), not yet started;
   everything shipped so far is scoped to one child at a time.
3. **Subscription filters** — cross-child filtering (by plan, by
   status, by expiry window) backing the monitoring page above; would
   need a new cross-child repository/service query (today's
   `list_child_subscriptions_command` only takes one `child_id`).
4. **Subscription statistics dashboard** — counts by plan/type,
   revenue-style totals from `amount_paid`, likely a Dashboard widget
   or a `/subscriptions` sub-page.
5. **Payments module** — `child_subscriptions.amount_paid` and the
   receipt's own "Reste à payer" line are already structured for this;
   no `payments` table or installment/reconciliation UI exists yet.
6. **Attendance module** — not started, no groundwork exists.
7. **Notifications module** — not started, no groundwork exists.

Smaller, lower-priority polish (no "Supprimer" for Classes/Employees,
no "Cancelled" UI action for subscriptions, the 7-day near-expiry
window being a hardcoded default, Known Issues #1/#3/#4/#5) is listed
in full in `PROJECT_STATUS.md`'s own "Next Recommended Step"/"Known
Issues" sections — not repeated here.

### 7. Documentation consistency verification

Checked `CLAUDE.md` (permanent rules — unchanged, not modified by any
phase so far), `PROJECT_STATUS.md`, and `AI_PROJECT_CONTEXT.md` against
the current filesystem: migration count (9), feature folder list (6:
`children`/`parents`/`employees`/`classes`/`subscriptions`/`dashboard`),
and the `pdf_service/` submodule list (7 files including the new
`receipt.rs`) all match exactly what the three documents claim. No
inconsistency found.

This checkpoint modifies documentation only. Stopped here as
instructed — no code, schema, or migration changes were made.

## Phase 10.5 — Crèche Settings Module

- **Date**: 2026-09-27
- **Phase / Step**: Phase 10 / Step 10.5 — a brand-new, independent
  module, but one with a real integration point: the payment receipt
  PDF (Phase 10.4.2), whose own header structure was explicitly built
  in anticipation of exactly this step.
- **Description**: Goal was to replace the hardcoded `CRECHE_INFO`
  constant (duplicated once in `.ts`, once in `.rs`) with a real,
  editable "Crèche Settings" entity — name, logo, address, phone,
  secondary phone, email, registration number, director name,
  description — viewable and editable from a new `/settings/creche`
  page, with the payment receipt PDF reading from it dynamically.
  Before writing anything, `employee_photo_service.rs`/
  `employee_photo_commands.rs` (the file-upload pattern to mirror),
  `subscription_plan_repository.rs`/`_service.rs` (the closest existing
  precedent for a small, mostly-optional-fields entity), and
  `pdf_service.rs`/`pdf_service/receipt.rs` (the integration point)
  were re-read in full.
- **Database check (before writing anything)**: confirmed no existing
  table could serve this purpose — `creche_settings` is a genuinely new
  concept, not an extension of any entity already on disk. A migration
  was therefore required, but deliberately minimal: one table, one
  required column (`name`), everything else nullable.
- **Singleton design decision**: "only one active settings record is
  needed" is enforced twice, not once. Every insert this project ever
  performs writes the literal `id = 1` (`creche_settings_repository::SETTINGS_ID`)
  — the table's own `PRIMARY KEY` then makes a second row structurally
  impossible, the strongest guarantee available without a trigger
  (which SQLite's `CHECK` constraints cannot express: "at most one
  row" is not a per-row condition). The service layer never even
  attempts a second insert — `save_creche_settings` always checks
  `get_creche_settings` first and decides insert-vs-update itself, the
  one genuine departure from every other entity's create/update-struct
  split in this project (a crèche's own identity has no meaningful
  "new vs. existing" distinction — it is always simply "the current
  values").
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings (every new function was consumed by a command or test
  immediately). `cargo test` — 397 passing (371 + 26 new: 5 migration,
  7 repository, 11 service, 3 pdf_service), zero failures. `npx tsc
  --noEmit` — clean. `npx vite build` — succeeded, 2615 modules (up
  from 2605). Scope verified via `find src src-tauri/src -mmin -60`:
  exactly the files listed below, none of them under
  `src/features/children/`, `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/subscriptions/`, or any pre-existing PDF submodule
  (confirmed via a separate, targeted timestamp check on
  `attestation.rs`/`card.rs`/`barcode.rs`/`logo.rs`/`text_layout.rs`/
  `image_placement.rs` specifically).
- **Files created**: `src-tauri/src/database/migrations/0010_create_creche_settings.sql`,
  `src-tauri/src/models/creche_settings.rs`,
  `src-tauri/src/repositories/creche_settings_repository.rs`,
  `src-tauri/src/services/creche_settings_service.rs`,
  `src-tauri/src/commands/creche_settings_commands.rs`,
  `src/features/settings/types/creche-settings.ts`,
  `src/features/settings/api/creche-settings-api.ts`,
  `src/features/settings/schemas/creche-settings-schema.ts`,
  `src/features/settings/lib/creche-settings-form-mapper.ts`,
  `src/features/settings/hooks/{use-creche-settings,
  use-save-creche-settings,use-creche-logo-preview}.ts`,
  `src/features/settings/components/{creche-logo-field,
  creche-settings-form,creche-settings-detail-card}.tsx`,
  `src/features/settings/pages/creche-settings-page.tsx`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  10 registered + 5 new tests), `src-tauri/src/models/mod.rs`,
  `src-tauri/src/repositories/mod.rs`, `src-tauri/src/services/mod.rs`,
  `src-tauri/src/commands/mod.rs` (each: 1 new `pub(crate) mod` line),
  `src-tauri/src/lib.rs` (4 new command registrations),
  `src-tauri/src/services/pdf_service.rs` (additive only —
  `resolve_creche_header`/`load_creche_settings_logo` helpers, the
  receipt generation function updated to call them, 3 new tests; every
  existing function/test left byte-for-byte unchanged),
  `src-tauri/src/services/pdf_service/receipt.rs` (`ReceiptData` gained
  4 new fields — `creche_name`/`creche_address`/`creche_contact_line`/
  `creche_director_name` — replacing its own direct `CRECHE_INFO`
  reads; a new "Responsable : X" header line when a director name is
  present), `src/config/navigation.ts` (the existing "Paramètres" entry
  retargeted from the generic `/settings` placeholder to
  `/settings/creche`), `src/App.tsx` (1 new route, 1 filter-list
  update). `PROJECT_STATUS.md` updated: Current Completed Phase
  checkpoint, Current Phase/Step, a new Status paragraph, a new
  Completed Features bullet, a new Protected Working Modules entry, and
  Next Recommended Step. This file (adding this entry).
- **Database changes**: migration 0010 — one new table,
  `creche_settings` (12 columns, no indexes needed — a single row has
  nothing to search/sort). No existing table's schema changed in any
  way; `children`/`parents`/`employees`/`classes`/`subscription_plans`/
  `child_subscriptions` completely untouched.
- **Backend implementation**: `creche_settings_repository.rs` mirrors
  `subscription_plan_repository.rs`'s `SELECT_COLUMNS`/row-mapper shape
  with `get`/`insert`/`update`/`update_logo_path` (no `list`, no
  `delete` — a singleton needs neither). `creche_settings_service.rs`
  owns validation (duplicated `require_non_empty`/`normalize_optional`/
  `validate_max_length`/`validate_phone` helpers, the same repeated
  tradeoff this project always makes) plus `save_creche_settings`
  (insert-or-update) and logo handling
  (`import_creche_logo`/`get_creche_logo_preview`, duplicating
  `employee_photo_service.rs`'s decode/resize/encode helpers — an
  800px cap rather than a profile photo's 600px, since a logo is
  reused at a fixed size across every generated document's header;
  stored at the fixed, id-free `media/creche/logo.jpg`, no per-entity
  subfolder needed). A logo can only be attached to an *already-saved*
  settings row, the same "attach a file to an already-existing record"
  precedent `import_employee_photo` established. `creche_settings_commands.rs`
  holds all four commands (get/save/import-logo/get-logo-preview) in
  one file, per this phase's own explicit file list (unlike Employees,
  which split photo commands into their own file).
- **Frontend implementation**: a complete new `src/features/settings/`
  feature slice. `CrecheSettingsPage` (`/settings/creche`) is a single
  page with a "view → Modifier → edit form → Enregistrer → view" flow
  — no list/new/detail/edit page quartet, since a singleton has nothing
  to list, create anew, or look up by id; before anything has ever been
  saved, an `EmptyState` with a "Configurer" action replaces the
  read-only card. `CrecheLogoField` mirrors `EmployeePhotoField`
  exactly; `CrecheSettingsForm` mirrors `EmployeeForm`'s/
  `SubscriptionPlanForm`'s shape (React Hook Form + Zod, one shared
  form for both the first save and every edit). The logo is attached
  only after the general information save succeeds, non-blocking on
  failure — the exact `EditEmployeePage` pattern.
- **PDF integration changes**: `generate_child_subscription_receipt_pdf`
  now calls `resolve_creche_header` (name/address/contact-line/director
  name, each field falling back independently to its own `CRECHE_INFO`
  default when the settings row doesn't exist or that field was left
  blank) and `load_creche_settings_logo` (the administrator's uploaded
  logo, falling back to the bundled resource logo via the existing
  `logo::load_logo` when none has been uploaded or it fails to decode).
  `receipt::build_receipt_page` no longer imports `CRECHE_INFO` at
  all — every crèche-identity value it renders now comes from
  `ReceiptData`, resolved once, upstream, in `pdf_service.rs`.
  `attestation.rs`/`card.rs` are completely unaffected: they still read
  `CRECHE_INFO` directly, exactly as before, per this phase's own
  explicit scope ("Only: Settings module, Receipt PDF integration").
- **User flow**: `/settings/creche` → "Aucune information enregistrée"
  (first visit) → "Configurer" → fill in the name (required) and
  whatever else is known, optionally pick a logo → "Enregistrer" → the
  page shows the saved information read-only, with a "Modifier" button
  to edit again. From a child's subscription → "Imprimer reçu" → the
  generated PDF's header now shows the configured name/logo/address/
  contact info/director name instead of the old hardcoded defaults.
- **Tests results**: `cargo test` 397/397 passing (0 failures); `npx
  tsc --noEmit` clean; `npx vite build` succeeded (2615 modules).
- **Protected modules untouched**: `src/features/children/`,
  `src/features/parents/`, `src/features/employees/`,
  `src/features/classes/`, `src/features/subscriptions/`, and every
  pre-existing PDF submodule file (`attestation.rs`/`card.rs`/
  `barcode.rs`/`logo.rs`/`text_layout.rs`/`image_placement.rs`) —
  confirmed via a file-modification-time scan, not merely assumed.
- **Next step**: Attendance, Payments, Scheduling, or Notifications —
  the next major module; a Subscription monitoring/filters/statistics
  page also remains genuinely not started. Smaller gaps: no "remove
  logo" action beyond picking a replacement; the `/settings` nav entry
  points directly at `/settings/creche` since it is the only sub-page
  today (would need a real hub if more Settings sub-sections are ever
  added). Stopped here as instructed — no Payments, Attendance,
  Notifications, or Subscription monitoring work was started.

## Phase 10.6 — Subscription Monitoring & Management List

- **Date**: 2026-09-27
- **Phase / Step**: Phase 10 / Step 10.6 — closes the "Subscription
  monitoring page" gap every prior Subscriptions-related phase (10.4,
  10.4.1, 10.4.2, 10.5) explicitly left open in its own "Next step"
  notes.
- **Description**: Goal was a centralized administration page listing
  every child's subscription in one place — until now, a subscription
  could only ever be viewed/managed from that one child's own Detail
  page. Before writing anything,
  `child_subscription_repository.rs`/`_service.rs`/`_commands.rs`,
  `subscription_plan_repository.rs`'s `SubscriptionPlanListFilter`
  pattern (the closest existing AND-combined-filters precedent),
  `subscription-format.ts`, `subscription-detail-dialog.tsx`, and
  `renew-subscription-dialog.tsx` (the two dialogs this phase's spec
  said to reuse, not rebuild) were re-read in full, along with
  `App.tsx`/`navigation.ts` to confirm the exact existing route wiring.
- **Route collision found and resolved before any code was written**:
  the spec's own literal route, `/subscriptions`, was already occupied
  by the Subscription Plans list (`SubscriptionPlansPage`, Phase 10.4)
  — a real, working, tested page, not a placeholder. Given the spec's
  own user flow ("Abonnements → Subscription List → Select subscription
  → Actions") clearly intends the "Abonnements" nav entry to lead to
  the new monitoring page, the Subscription Plans list (and its `/new`,
  `/:id`, `/:id/edit` children) was moved, byte-for-byte unchanged
  internally, to `/subscriptions/plans/*`. The `navItems` "Abonnements"
  entry in `navigation.ts` needed no change — it already pointed at
  `/subscriptions`, exactly where the new page now lives. A "Gérer les
  formules d'abonnement" button on the new monitoring page, and a
  "Retour aux abonnements" back link on the (renamed) "Formules
  d'abonnement" plans page, keep both reachable.
- **Status threshold reconciled, not forked**: the spec named an exact
  5-day "🟠 Expire bientôt" window, while the existing
  `NEAR_EXPIRY_DAYS` constant (`subscription-format.ts`, governing the
  Child Detail page's own "Renouveler" visibility) was a previously
  -undocumented default of 7 days. Rather than introduce a second,
  differently-defined threshold for this new page, `NEAR_EXPIRY_DAYS`
  itself was updated to 5 — the single shared constant now governs both
  the Child Detail page's "Renouveler" visibility and this new page's
  status badge/statistics/"Renouveler" visibility, so the two can never
  disagree. The same 5-day window is, of necessity, duplicated once
  more on the Rust side (`SubscriptionOverviewStatusFilter::sql_condition`
  in `child_subscription_repository.rs`) so the monitoring list's own
  status filter can run server-side (rule 44) — documented at both
  definitions as the same class of Rust/TS boundary duplication this
  project already accepted for `pdf_service.rs`'s own
  `subscription_status_label_fr`.
- **Result**: Completed. `cargo check` — clean, zero warnings. `cargo
  test` — 411 passing (397 + 14 new: 9 repository, 5 service), zero
  failures. `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  2625 modules (up from 2615). Scope verified via a
  file-modification-time scan (`find . -newermt "<session start>" -type
  f`, excluding `node_modules`/`target`/`dist`): exactly the files
  listed below, none of them under `src/features/children/`,
  `src/features/parents/`, `src/features/employees/`,
  `src/features/classes/`, `src/features/settings/`, or any
  pre-existing PDF submodule.
- **Files created**:
  `src/features/subscriptions/pages/subscriptions-page.tsx`,
  `src/features/subscriptions/components/{subscriptions-table,
  subscription-status-badge,subscription-filters,
  subscription-statistics,subscription-row-detail-dialog}.tsx`,
  `src/features/subscriptions/hooks/{use-child-subscriptions-overview,
  use-child-subscriptions-overview-statistics,use-child-subscription,
  use-row-photo-previews}.ts`.
- **Files modified**: `src-tauri/src/models/child_subscription.rs`
  (additive — 2 new read-projection structs,
  `ChildSubscriptionOverviewRow`/`ChildSubscriptionOverviewStatistics`),
  `src-tauri/src/repositories/child_subscription_repository.rs`
  (additive — `list_child_subscriptions_overview`,
  `get_child_subscriptions_overview_statistics`, a new
  `SubscriptionOverviewStatusFilter`/`ChildSubscriptionOverviewFilter`,
  9 new tests; every existing function/test left byte-for-byte
  unchanged), `src-tauri/src/services/child_subscription_service.rs`
  (additive — matching service functions +
  `ListChildSubscriptionsOverviewInput`, 5 new tests),
  `src-tauri/src/commands/child_subscription_commands.rs` (3 new
  commands: `get_child_subscription_by_id_command`,
  `list_child_subscriptions_overview_command`,
  `get_child_subscriptions_overview_statistics_command`),
  `src-tauri/src/lib.rs` (3 new command registrations),
  `src/features/subscriptions/types/subscription.ts` (4 new
  types/interfaces), `src/features/subscriptions/api/subscriptions-api.ts`
  (3 new functions), `src/features/subscriptions/lib/subscription-format.ts`
  (`NEAR_EXPIRY_DAYS` changed from 7 to 5, doc comment updated — see
  above), `src/features/subscriptions/components/subscription-plans-table.tsx`
  (2 links repointed to `/subscriptions/plans/...`),
  `src/features/subscriptions/pages/subscription-plans-page.tsx` (route
  restructuring: title renamed "Formules d'abonnement", a new "Retour
  aux abonnements" back link, its own links repointed to
  `/subscriptions/plans/...`), `src/features/subscriptions/pages/
  {new-subscription-plan-page,edit-subscription-plan-page,
  subscription-plan-detail-page}.tsx` (`navigate(...)` calls repointed
  to `/subscriptions/plans/...`), `src/App.tsx` (route restructuring:
  `/subscriptions` now renders `SubscriptionsPage`; the former plan
  routes moved under `/subscriptions/plans`). `PROJECT_STATUS.md`
  updated: Current Completed Phase checkpoint, Completed Features
  bullet, architecture diagram, Current Phase/Step, a new Status
  paragraph, Protected Working Modules entries (including the route
  map), and Next Recommended Step. This file (adding this entry).
- **Database changes**: none. No migration was added — no new table,
  no altered table. The entire feature is a read-only join over
  `children`/`child_subscriptions`/`subscription_plans`/`classes`, all
  already existing; `children`/`parents`/`employees`/`classes`/
  `subscription_plans`/`child_subscriptions` completely untouched.
- **Backend implementation**: `list_child_subscriptions_overview`
  returns one row per child — always that child's *current*
  subscription, via a correlated subquery (`cs.id = (SELECT ... ORDER
  BY start_date DESC, id DESC LIMIT 1)`), the exact same "current"
  definition `get_current_child_subscription` already uses, resolved
  for every child at once instead of one at a time. Search (first/last
  name), class (`class_id`), 3-tier status, and start/end date-range
  filters are all AND-combined and paginated
  (`ChildSubscriptionOverviewFilter`, mirroring
  `SubscriptionPlanListFilter`'s exact shape) — no sort whitelist was
  added, since this phase's spec never asked for sortable columns; the
  list is always ordered soonest-to-expire first
  (`cs.end_date ASC`). `get_child_subscriptions_overview_statistics`
  runs the same base join with one `COALESCE(SUM(CASE …))` query,
  deliberately never affected by the list's own filters — an admin
  always sees true system-wide totals. A third, minimal addition,
  `get_child_subscription_by_id_command`, finally exposes the
  already-existing (Phase 10.4.2) `get_child_subscription_by_id`
  service function to the frontend — used internally by receipt
  generation since that phase, it had simply never had a command of its
  own before. All three backend additions are purely additive; nothing
  pre-existing was modified beyond registration lines.
- **Frontend implementation**: Page → Components → Hooks → API →
  Commands throughout, no direct `invoke()` in any component.
  `SubscriptionsPage` composes `SubscriptionStatistics` (4 `StatCard`s,
  reusing the shared component, rule 26), `SubscriptionFilters`
  (search, class `Select`, status `Select`, two `FrenchDateSelect`
  pairs for the start/end date ranges — rule 55, no native `<input
  type="date">` introduced), and `SubscriptionsTable`
  (Photo/Nom/Prénom/Classe/Type/Date début/Date fin/Statut/Actions,
  exactly this phase's own column list). "Voir détail" opens
  `SubscriptionRowDetailDialog`, a lazy-loading container (fetches
  `Child`/`ChildParent[]`/the exact `ChildSubscription` row via
  `useChild`/`useChildParents`/the new `useChildSubscription`) wrapped
  around the **unmodified** `SubscriptionDetailDialog`. "Imprimer reçu"
  calls the **unmodified** `openChildSubscriptionReceipt` directly — no
  extra fetch needed, the row already carries `child_subscription_id`.
  "Renouveler" (rendered only when
  `subscriptionOverviewStatus(row.end_date) !== "ACTIVE"`) is its own
  small per-row component, `RenewSubscriptionRowAction`, mounted only
  for qualifying rows — it lazily loads the full `ChildSubscription`
  via `useChildSubscription` and renders the **unmodified**
  `RenewSubscriptionDialog`. The Photo column reuses the existing
  **child-scoped** `getChildPhotoPreview` (rule 66) once per row
  currently on screen (`useRowPhotoPreviews`, bounded by `page_size`,
  never more) — no new bulk/generic photo command was added.
- **Status calculation logic**: a single function,
  `subscriptionOverviewStatus(endDate)` (`subscription-status-badge.tsx`),
  is the one place this phase's 3-tier rule is expressed on the
  frontend — built entirely on the pre-existing
  `isSubscriptionExpired`/`isSubscriptionNearExpiry` primitives, never
  a fourth, independently-computed rule. It backs both
  `SubscriptionStatusBadge` (🟢 Actif / 🟠 Expire bientôt / 🔴 Expiré,
  via the shared `StatusBadge` component) and the "Renouveler"
  visibility check, so the two can never disagree. Status is never
  stored anywhere — computed fresh on every render/query, exactly rule
  47. The equivalent SQL-side classification
  (`SubscriptionOverviewStatusFilter` in the Rust repository) is the
  one necessary duplicate, needed only so the status *filter* can run
  server-side; both are cross-referenced in their own doc comments.
- **Filters and statistics**: search/class/status/date-range filters
  combine with pagination entirely server-side (rule 44) — the page
  never fetches everything and filters client-side. The 4 statistics
  cards are computed from the exact same "current subscription per
  child" dataset as the list (just unfiltered), so with every filter
  cleared the list's own row count always matches the statistics'
  "Total abonnements" card.
- **User flow**: "Abonnements" (nav) → Subscription Monitoring list →
  search/filter/paginate → a row's "Voir détail" opens the read-only
  detail dialog (with its own "Imprimer reçu"/"Télécharger"), or
  "Imprimer reçu" directly from the row, or (only when expired/near
  -expiry) "Renouveler" opens the pre-filled renewal dialog — on
  success the list and statistics both reload. "Gérer les formules
  d'abonnement" leads to the relocated Subscription Plans CRUD at
  `/subscriptions/plans`.
- **Test results**: `cargo test` 411/411 passing (0 failures); `npx tsc
  --noEmit` clean; `npx vite build` succeeded (2625 modules). The
  running desktop app itself was **not** interactively exercised in a
  window during this phase (this environment has no display attached,
  the same constraint every prior phase in this log has operated
  under) — verification here rests on the automated test suite plus a
  careful reading of every reused component's existing prop contract,
  not a live click-through.
- **Protected modules untouched**: `src/features/children/`,
  `src/features/parents/`, `src/features/employees/`,
  `src/features/classes/`, `src/features/settings/`, and every
  pre-existing PDF submodule file (`attestation.rs`/`card.rs`/
  `barcode.rs`/`logo.rs`/`text_layout.rs`/`image_placement.rs`/
  `receipt.rs`) — confirmed via a file-modification-time scan, not
  merely assumed. The existing "Subscription calculation logic"
  (`compute_end_date`, `assign_subscription_to_child`,
  `computeSubscriptionFinancials`) was read but never modified — only
  read from, for the new overview query's own status classification.
- **Next step**: Attendance, Payments, Scheduling, or Notifications —
  the next major module, per `CLAUDE.md`'s own "future features" list.
  Smaller gaps left deliberately unaddressed this phase: no counts-by
  -plan/type or revenue-style totals on the monitoring page (the spec
  named exact columns/filters/statistics and nothing about money
  aggregation); no "Cancelled" option in the status filter (nothing in
  the UI sets a subscription to `CANCELLED` yet, so it would never
  match); no sortable columns on the monitoring table (not requested,
  and the list already has a sensible default order). Stopped here as
  instructed — no Payments, Attendance, Notifications, or Reports work
  was started.

## Phase 10.7 — Financial Transactions & Subscription Payment Tracking

- **Date**: 2026-09-27
- **Phase / Step**: Phase 10 / Step 10.7 — closes the "Payments module"
  gap every prior Subscriptions-related phase (10.4.1, 10.4.2, 10.6)
  explicitly left open, and the exact seam Phase 10.4.2's own
  `computeSubscriptionFinancials`/receipt-PDF comments named
  ("no partial-payment tracking exists yet — a future Payments
  module's territory").
- **Description**: Goal was a financial transaction system linked to
  child subscriptions: registering a payment must, in one atomic
  operation, update the subscription's own payment status and create
  an accounting transaction record — never a duplicate entry, never one
  without the other. Before writing anything,
  `child_subscription_repository.rs`/`_service.rs` (the entity gaining
  new columns), `subscription_plan_repository.rs` (the closest
  AND-combined-filters precedent), `pdf_service.rs`'s receipt
  generation and `subscription-format.ts`'s `computeSubscriptionFinancials`
  (both explicitly named as the eventual consumers of real payment
  data), and `creche_settings_repository.rs` (the closest "hardcoded
  singleton/seeded id relied on by code" precedent) were re-read in
  full.
- **Naming collision found and resolved before any code was written**:
  the spec's own worked examples (`amount_paid: 5000`, "Parent pays
  5000 DA") assume a fresh concept to repurpose, but
  `child_subscriptions.amount_paid` already exists (Phase 10.4.1) and
  already means something specific and load-bearing: the
  historically-locked "Total final" (post-discount) amount agreed at
  assignment time — read by `computeSubscriptionFinancials`, the
  payment receipt PDF, and every existing test. Renaming or repurposing
  it to mean "cash received so far" would have silently broken all
  three (a subscription's discount math is keyed off it) and violated
  this phase's own "STRICTLY DO NOT MODIFY: Subscription calculation
  logic." Resolution: `amount_paid` keeps its exact existing meaning,
  untouched; three **new** columns
  (`paid_amount`/`remaining_amount`/`payment_status`) track real
  payment progress on top of it. This is the single most consequential
  design decision this phase made — see `PROJECT_STATUS.md`'s own
  Status entry for the same account.
- **Backfill decision**: migration 0011 marks every pre-existing
  subscription with a known final amount as `paid_amount = 0,
  payment_status = 'UNPAID'` — never `PAID`, even though the old
  (pre-this-phase) receipt/detail views always displayed as if the full
  amount had been received. Reasoning: no `financial_transactions` row
  exists proving any cash was actually logged for those rows under the
  new ledger, and an accounting system should never assert a payment
  happened without a transaction record backing it. This is a
  deliberate, disclosed behavior change for any installation with real
  pre-existing subscriptions — flagged here explicitly since it was a
  judgment call, not a spec-mandated instruction. An administrator with
  genuinely-already-received historical payments would re-enter them
  through the same "Enregistrer un paiement" flow this phase ships.
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings. `cargo test` — 446 passing (411 + 35 new: 8 migration,
  10 repository, 17 service), zero failures. `npx tsc --noEmit` —
  clean. `npx vite build` — succeeded, 2639 modules (up from 2625).
  Scope verified via a file-modification-time scan: exactly the files
  listed below, none of them under `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, or any pre-existing PDF submodule other
  than `pdf_service.rs` itself.
- **Files created**:
  `src-tauri/src/database/migrations/0011_create_financial_transactions.sql`,
  `src-tauri/src/models/{financial_transaction,financial_category}.rs`,
  `src-tauri/src/repositories/financial_transaction_repository.rs`,
  `src-tauri/src/services/financial_transaction_service.rs`,
  `src-tauri/src/commands/financial_transaction_commands.rs`,
  `src/features/finance/types/finance.ts`,
  `src/features/finance/api/finance-api.ts`,
  `src/features/finance/lib/finance-format.ts`,
  `src/features/finance/hooks/{use-financial-transactions,
  use-financial-categories,use-financial-statistics,
  use-register-subscription-payment}.ts`,
  `src/features/finance/components/{child-payment-section,
  complete-payment-dialog,payment-status-badge,financial-statistics,
  financial-transactions-filters,financial-transactions-table,
  financial-transactions-pagination}.tsx`,
  `src/features/finance/pages/financial-transactions-page.tsx`.
- **Files modified**: `src-tauri/src/database/migrations.rs` (migration
  11 registered), `src-tauri/src/models/{mod.rs,child_subscription.rs}`
  (2 new module lines; `ChildSubscription` gained 3 new fields +
  `PaymentStatus` enum, additive), `src-tauri/src/repositories/{mod.rs,
  child_subscription_repository.rs}` (1 new module line;
  `SELECT_COLUMNS`/row-mapper extended with the 3 new columns,
  `create_child_subscription`'s `INSERT` now also initializes them from
  the existing `amount_paid` parameter — no existing function's
  validation/discount logic changed), `src-tauri/src/services/mod.rs`,
  `src-tauri/src/commands/mod.rs`, `src-tauri/src/lib.rs` (4 new command
  registrations), `src-tauri/src/services/pdf_service.rs` (the receipt's
  "Montant payé"/"Reste à payer" now read `paid_amount`/
  `remaining_amount` instead of the old placeholder — `subtotal`/
  `discount`/`final_amount` unchanged), `src/features/subscriptions/types/subscription.ts`
  (3 new fields + `PaymentStatus` type on `ChildSubscription`),
  `src/features/subscriptions/lib/subscription-format.ts`
  (`computeSubscriptionFinancials`'s `amountPaid`/`remainingAmount` now
  read `subscription.paid_amount`/`remaining_amount` — `subtotal`/
  `discount`/`finalAmount` unchanged), `src/features/children/pages/child-detail-page.tsx`
  (1 new import + 1 new section mounted, `ChildPaymentSection`),
  `src/config/navigation.ts` ("Paiements" retargeted from `/payments`
  to `/finance/transactions`), `src/App.tsx` (1 new route, 1
  filter-list update). `PROJECT_STATUS.md` updated: Current Completed
  Phase checkpoint, Completed Features bullets, architecture diagram,
  Current Phase/Step, a new Status paragraph, Protected Working Modules
  entries (including the route retarget), and Next Recommended Step.
  This file (adding this entry).
- **Database changes**: migration 0011 — two new tables
  (`financial_categories`, seeded with 7 default rows;
  `financial_transactions`, 3 indexes) and three new nullable columns
  on `child_subscriptions` (`paid_amount`/`remaining_amount`/
  `payment_status`), backfilled for every existing row with a known
  final amount (see the backfill decision above). No existing table's
  existing column changed in any way;
  `children`/`parents`/`employees`/`classes`/`subscription_plans`
  completely untouched.
- **Backend implementation**: `financial_transaction_repository.rs`
  mirrors `subscription_plan_repository.rs`'s `SELECT_COLUMNS`/
  row-mapper/`XListFilter` shape, plus one new kind of operation this
  project has never had before: `record_subscription_payment` runs an
  `UPDATE child_subscriptions` and an `INSERT INTO
  financial_transactions` inside one `rusqlite::Transaction` (`conn:
  &mut Connection`, the same `conn.transaction()` pattern
  `child_repository::insert_child` already established for its own
  registration-number generation) — either both commit or neither
  does. `CHILD_SUBSCRIPTION_CATEGORY_ID: i64 = 1` hardcodes the
  seeded "Abonnement enfant" category, the same "fixed id, guaranteed
  by seed order" convention `creche_settings_repository::SETTINGS_ID`
  already established. `list_financial_transactions` joins
  `financial_categories` (for the category name) and, only for
  `source_type = CHILD_SUBSCRIPTION` rows, `child_subscriptions` →
  `children` (for the source child's name) — a read-only enrichment,
  never touching either joined table.
  `get_financial_statistics` computes Daily/rolling-7-day/current
  -calendar-month Revenue/Expense/Balance in one `COALESCE(SUM(CASE …))`
  query. `financial_transaction_service::register_subscription_payment`
  owns the one real business rule: validates `amount` (positive,
  finite, never exceeding what remains — computed from
  `child_subscriptions.amount_paid - paid_amount`), validates
  `entry_date`, computes the new `payment_status` (`PAID` once nothing
  remains, `PARTIAL` otherwise) and an auto-generated note, then
  delegates the atomic write. `AppError::NotFound` for an unknown
  subscription id; `AppError::Validation` for an unknown/missing final
  amount or an invalid amount.
- **Payment logic**: a payment can be registered against the *exact
  same* subscription any number of times (first partial, later
  completing) — each call is independent, reading the subscription's
  *current* progress fresh before validating, so two payments in
  sequence (5000 then 7000 against a 12000 total) correctly reach
  `PAID`/`remaining = 0` without either call needing to know about the
  other's existence beyond what is already persisted. Overpayment is
  rejected (`amount` may never exceed the remaining balance) —
  deliberately stricter than the spec's own worked examples state, but
  a sane accounting-system guardrail no worked example contradicted.
- **Financial transaction logic**: every transaction created this phase
  is automatic (`source_type = CHILD_SUBSCRIPTION`, `type = REVENUE`,
  `category_id` = the seeded "Abonnement enfant" row, `notes` =
  "Paiement complet"/"Paiement partiel de l'abonnement enfant" depending
  on whether the payment brought the balance to zero) — there is no
  manual "add transaction" form this phase, exactly matching the
  spec's own Financial Transactions page description ("Display: all
  revenues and expenses" — a list, not an entry form).
  `EMPLOYEE_PAYMENT`/`OTHER` exist in the schema/enum for a future
  phase to produce, unused as a producer today.
- **Frontend implementation**: Page → Components → Hooks → API →
  Commands throughout, no direct `invoke()` in any component.
  `ChildPaymentSection` (new, mounted as a sibling to
  `ChildSubscriptionSection` on the Child Profile) reuses the
  *existing* `useCurrentChildSubscription` hook rather than duplicating
  "which subscription is current." `CompletePaymentDialog` is the one
  shared dialog for both a first partial payment and a later completing
  one — "Remaining amount" read-only, "Amount paid" defaulting to the
  full remaining balance but editable down, "Payment date"
  (`FrenchDateSelect`, rule 55), "Payment method" (`Select`, the 4
  options this phase's spec named). `FinancialTransactionsPage`
  (`/finance/transactions`) composes `FinancialStatistics` (3 period
  cards), `FinancialTransactionsFilters` (type/category `Select`s + two
  `FrenchDateSelect` pairs), and `FinancialTransactionsTable`
  (Date/Type/Catégorie/Montant/Source/Notes, exactly this phase's own
  column list) — read-only, no row actions.
- **User flow**: Child Profile → "Paiement" section → "Enregistrer un
  paiement" (first payment) or "Compléter le paiement" (a balance
  already exists) → enter the amount/date/method → Enregistrer → the
  subscription's own Total/Payé/Restant/Statut refresh immediately, and
  a new row appears in `/finance/transactions`. "Paiements" (nav) →
  Financial Transactions list → filter by date range/type/category to
  review the ledger; statistics cards update on every load.
- **Statistics**: Daily = `entry_date = date('now')`; Weekly = a rolling
  7-day window (`entry_date >= date('now', '-6 days')`), deliberately
  not a calendar week to avoid any locale-dependent "start of week"
  definition this project has never needed before; Monthly = the
  current calendar month (`strftime('%Y-%m', entry_date) =
  strftime('%Y-%m', 'now')`). Each period reports Revenue/Expenses/
  Balance, verified in both the repository test suite (with real
  inserted rows dated "today" via the same connection's own
  `date('now')`) and the service layer (via a registered payment).
- **Test results**: `cargo test` 446/446 passing (0 failures); `npx tsc
  --noEmit` clean; `npx vite build` succeeded (2639 modules). All 4
  requested test scenarios verified: (1) full payment in one call →
  `PAID`, transaction created, verified in
  `a_single_full_payment_marks_the_subscription_paid_immediately`; (2)
  partial payment → `PARTIAL`, correct remaining amount, transaction
  created, verified in `registers_a_partial_payment`; (3) completing
  the remaining balance in a second call → `PAID`, a *second* distinct
  transaction row created (not an update to the first), verified in
  `completing_the_remaining_balance_marks_the_subscription_paid` and
  `record_subscription_payment_can_be_called_twice_to_complete_a_payment`;
  (4) financial statistics verified in
  `get_financial_statistics_reflects_a_registered_payment`/
  `get_financial_statistics_reflects_todays_transactions`. The running
  desktop app itself was **not** interactively exercised in a window
  during this phase (this environment has no display attached, the
  same constraint every prior phase in this log has operated under).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, and every pre-existing PDF submodule other
  than `pdf_service.rs` itself (`attestation.rs`/`card.rs`/`barcode.rs`/
  `logo.rs`/`text_layout.rs`/`image_placement.rs`/`receipt.rs` all
  untouched) — confirmed via a file-modification-time scan, not merely
  assumed. `src/features/children/` had exactly one file touched
  (`child-detail-page.tsx`, one new section mounted). The existing
  "Subscription calculation logic" (`compute_end_date`,
  `assign_subscription_to_child`, the discount/subtotal/final-amount
  math in `computeSubscriptionFinancials` and the receipt PDF) was
  read but its own computations were never changed — only the
  previously-placeholder `amountPaid`/`remainingAmount` outputs were
  pointed at the new real data, exactly as Phase 10.4.2's own comments
  anticipated this phase would do.
- **Next step**: Attendance, Scheduling, or Notifications — the next
  major module, per `CLAUDE.md`'s own "future features" list; Payments
  is no longer on that list. Smaller gaps left deliberately
  unaddressed this phase: no manual "add transaction" form (read-only
  list only, per the spec's own description); no category management
  UI; no employee-payment-producing flow yet (`EMPLOYEE_PAYMENT` exists
  in the schema only); no sortable columns on the Financial
  Transactions table (not requested). Stopped here as instructed — no
  Attendance, Notifications, or Reports work was started.

## Phase 10.7.1 — Subscription Payment Flow Improvement

- **Date**: 2026-09-28
- **Phase / Step**: Phase 10 / Step 10.7.1 — a refinement of Phase
  10.7, not a new module: closes the exact gap that phase's own scope
  left open ("Ajouter un abonnement" never collected a payment at
  signup time, only afterward via the separate "Paiement" section).
- **Description**: Goal was to let a user pay for a subscription at
  the moment they create it — pre-filled with the full total by
  default, editable down for an installment — instead of always having
  to open a second dialog afterward, while never duplicating any of
  Phase 10.7's own payment/transaction logic. Before writing anything,
  `child_subscription_service.rs` and `financial_transaction_service.rs`
  were both re-read in full, per this phase's own explicit instruction.
  That reading confirmed `register_subscription_payment` already owned
  every rule needed (validate amount, compute new payment progress,
  atomically update `child_subscriptions` and insert
  `financial_transactions`) — the only piece missing was a call site
  reachable from subscription *creation*, not only from "Compléter le
  paiement".
- **Design decision — reuse via a new service-to-service call, not a
  repository read**: this project's established cross-module pattern
  (`class_service::validate_teacher` reading `employee_repository`,
  `child_subscription_service` reading `child_repository`/
  `subscription_plan_repository`) was always "a service reads another
  module's repository directly." Here, the thing being reused
  (`register_subscription_payment`) is a full validated *operation*,
  not a bare read — re-deriving its validation in
  `child_subscription_service.rs` would have been exactly the
  "duplicated payment logic" this phase's spec explicitly forbade.
  `child_subscription_service.rs` now calls
  `financial_transaction_service::register_subscription_payment`
  directly after inserting the new row. This introduces no circular
  dependency (`financial_transaction_service.rs` imports nothing from
  `child_subscription_service.rs`), and is the correct, minimal way to
  honor "reuse existing logic, do not duplicate" when the reusable unit
  is service-layer, not repository-layer.
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings. `cargo test` — 452 passing (446 + 6 new), zero
  failures. `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  2639 modules (unchanged from Phase 10.7 — no new files). Scope
  verified via a file-modification-time scan: exactly 8 files touched,
  none of them under `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, `src/features/finance/`, or any Rust
  `financial_*`/PDF file.
- **Files created**: none.
- **Files modified**:
  `src-tauri/src/services/child_subscription_service.rs`
  (`AssignSubscriptionInput` gained `paid_now: Option<f64>`;
  `assign_subscription_to_child`'s signature changed from `&Connection`
  to `&mut Connection`; after inserting the new row, it now calls
  `financial_transaction_service::register_subscription_payment` when
  `paid_now > 0`; 6 new tests + 1 existing test's `conn` binding made
  `mut`),
  `src-tauri/src/commands/child_subscription_commands.rs`
  (`assign_subscription_to_child_command` now locks the connection as
  `mut`), `src/features/subscriptions/types/subscription.ts`
  (`AssignSubscriptionInput` gained `paid_now?: number`),
  `src/features/subscriptions/components/assign-subscription-dialog.tsx`
  (new "Montant payé" field, live "Reste à payer"/`PaymentStatusBadge`
  preview, `paid_now` sent on save — `RenewSubscriptionDialog` inherits
  this unchanged, same shared component),
  `src/features/subscriptions/components/subscription-detail-dialog.tsx`
  (new "Statut de paiement" row + conditional "Compléter le paiement"
  button via the *existing*, unmodified `CompletePaymentDialog`; new
  `onPaid` prop), `src/features/subscriptions/components/subscription-row-detail-dialog.tsx`
  (wires the new `onPaid` prop to `useChildSubscription`'s new
  `reload`), `src/features/subscriptions/hooks/use-child-subscription.ts`
  (gained a `reload()` — this hook's first, mirroring every other data
  hook in this project), `src/features/children/components/child-subscription-section.tsx`
  (wires `onPaid={handleChanged}`, its own already-existing reload
  callback). `PROJECT_STATUS.md` updated: Current Completed Phase
  checkpoint, Completed Features bullet, Current Phase/Step, a new
  Status paragraph, a new Protected Working Modules entry, and Next
  Recommended Step. This file (adding this entry).
- **Database changes**: none. No migration — every column this phase
  reads from/writes to (`paid_amount`/`remaining_amount`/
  `payment_status`, `financial_transactions`) already existed as of
  migration 0011 (Phase 10.7).
- **Payment workflow changes**: "Ajouter un abonnement"'s "Montant
  payé" field is pre-filled with the computed "Total à payer" the
  instant a plan is selected or the discount changes (tracked via a
  `paidAmountOverride: string | null` that stays `null`, and therefore
  keeps auto-syncing, until the user's first edit) — satisfying "pay
  in full by default, editable only for installments" without a
  `useEffect`-driven sync. The Save button is disabled whenever the
  entered amount is negative, non-numeric, or exceeds "Total à payer"
  (a client-side courtesy check, rule 49 — the backend's own check in
  `register_subscription_payment` remains authoritative and is reached
  identically either way).
- **Subscription status logic**: unchanged from Phase 10.7 — `PAID`
  once `remaining_amount` reaches `0`, `PARTIAL` otherwise, computed by
  the same `register_subscription_payment` regardless of whether it
  runs during assignment or later via "Compléter le paiement". A
  client-side-only `previewPaymentStatus` helper in
  `assign-subscription-dialog.tsx` mirrors this 3-tier shape purely for
  the live preview badge — never sent as input, never the value
  actually persisted (that always comes back from the backend's own
  response, rule 54).
- **Financial transaction integration**: exactly one
  `financial_transactions` row is created per payment action, whether
  that action is "Ajouter un abonnement" with `paid_now > 0` or a later
  "Compléter le paiement" — both paths terminate in the same
  `record_subscription_payment` atomic write, so a subscription paid in
  two installments (one at signup, one completing later) produces
  exactly two transaction rows, never a duplicate for the same money.
  Verified directly:
  `completing_a_subscription_assigned_with_a_partial_payment_creates_a_second_transaction`
  asserts a transaction count of exactly 2 after both calls.
- **User flow**: Child Detail → "Abonnement" → "Ajouter un abonnement"
  → choose plan/dates/discount → "Montant payé" defaults to the full
  total (adjust down only for an installment) → Enregistrer →
  subscription created **and** paid in one action, no second dialog
  needed for a full payment. For an installment: the same flow now,
  then later "Voir détail" → "Compléter le paiement" (shown only while
  `remaining_amount > 0`) → enter the remaining amount → Enregistrer →
  `PAID`.
- **Test results**: `cargo test` 452/452 passing (0 failures); `npx tsc
  --noEmit` clean; `npx vite build` succeeded (2639 modules). All 4
  requested test scenarios verified directly: Test 1 (full payment at
  creation) →
  `assigning_with_paid_now_equal_to_total_marks_the_subscription_paid_and_creates_a_transaction`;
  Test 2 (partial payment at creation) →
  `assigning_with_a_partial_paid_now_marks_the_subscription_partial_and_creates_a_transaction`;
  Test 3 (completing that payment) →
  `completing_a_subscription_assigned_with_a_partial_payment_creates_a_second_transaction`;
  Test 4 (overpayment rejected) →
  `assigning_with_paid_now_exceeding_the_total_is_rejected`. Two
  additional edge cases: `assigning_with_a_zero_paid_now_behaves_like_no_payment`
  and `assigning_without_paid_now_leaves_the_subscription_unpaid_with_no_transaction`
  (backward-compatibility regression guard — a caller that never sends
  `paid_now` behaves exactly as it did before this phase). The running
  desktop app itself was **not** interactively exercised in a window
  during this phase (this environment has no display attached, the
  same constraint every prior phase in this log has operated under).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, `src/features/finance/`, and every Rust
  `financial_transaction_*`/`financial_category*`/PDF submodule file —
  confirmed via a file-modification-time scan, not merely assumed. The
  existing "Subscription plan logic" (`subscription_plan_repository.rs`/
  `_service.rs`, `compute_end_date`, the discount/subtotal math) was
  read but never modified — only the one deliberately-scoped-in
  concept, "how much of the total is paid right now," was added
  alongside it. Stopped here as instructed — no Attendance,
  Notifications, or Reports work was started.

## Phase 10.7.2 — Subscription Payment History

- **Date**: 2026-09-28
- **Phase / Step**: Phase 10 / Step 10.7.2 — a visibility addition on
  top of Phase 10.7/10.7.1, not a new module: the payment *summary*
  (Total/Payé/Restant/Statut) already existed; this phase shows the
  individual payments that produced it.
- **Description**: Goal was a "Historique des paiements" section inside
  the Child Profile's subscription area, listing every payment ever
  registered against the current subscription — date, amount, method,
  source, and (if available) who registered it — using the *existing*
  `financial_transactions` ledger as the sole source of truth, never a
  second payment table. Before writing anything,
  `financial_transaction_repository.rs`, `financial_transaction_service.rs`,
  and `child_subscription_service.rs` were all re-read in full, per
  this phase's own explicit "review existing, reuse existing queries"
  instruction.
- **What the existing `list_financial_transactions` query already
  covered vs. what was missing**: it already joined in the category
  name and (for `source_type = CHILD_SUBSCRIPTION` rows) the source
  child's name, and already supported `transaction_type`/`category_id`/
  date-range filters — everything a payment-history row needs except
  (a) a way to scope the list down to *one specific subscription*
  (`source_id`), (b) a `payment_method` filter (this phase's own
  explicit ask), and (c) the `created_by` column, which was already
  selected for the plain `FinancialTransaction` struct but never
  projected into the list row. All three are small, additive
  extensions of the one existing query — never a reason to write a
  second, near-duplicate one.
- **Result**: Completed. `cargo check`/`cargo check --tests` — clean,
  zero warnings. `cargo test` — 455 passing (452 + 3 new), zero
  failures. `npx tsc --noEmit` — clean. `npx vite build` — succeeded,
  2642 modules (up from 2639 — 3 new frontend files: 2 components, 1
  hook). Scope verified via a file-modification-time scan: exactly 7
  files touched, 3 of them Rust (all additive extensions of Phase
  10.7's own 3 files — no new backend file, no new command, no new
  migration).
- **Files created**:
  `src/features/subscriptions/hooks/use-subscription-payment-history.ts`,
  `src/features/subscriptions/components/{payment-history-card,
  payment-history-table}.tsx` — exactly the file list this phase's own
  spec named.
- **Files modified**:
  `src-tauri/src/models/financial_transaction.rs`
  (`FinancialTransactionRow` gained `created_by: Option<String>`),
  `src-tauri/src/repositories/financial_transaction_repository.rs`
  (`FinancialTransactionListFilter` gained `source_type`/`source_id`/
  `payment_method`; the list SQL gained 3 more optional `WHERE`
  conditions and `ft.created_by` in its `SELECT`; a `default_filter()`
  test helper added so every existing test literal didn't need
  hand-editing; 2 new tests), `src-tauri/src/services/financial_transaction_service.rs`
  (`ListFinancialTransactionsInput` gained the same 3 fields, parsed
  and passed through; a new `parse_source_type` helper; 1 new test
  covering the "old and new subscription" scoping scenario),
  `src/features/finance/types/finance.ts` (`FinancialTransactionRow`
  gained `created_by`; `FinancialTransactionsListParams` gained
  `source_type`/`source_id`/`payment_method`),
  `src/features/children/pages/child-detail-page.tsx` (1 new import +
  `<PaymentHistoryCard child={child} />` mounted directly below
  `ChildPaymentSection`). `PROJECT_STATUS.md` updated: Current
  Completed Phase checkpoint, Completed Features bullet, Current
  Phase/Step, a new Status paragraph, a new Protected Working Modules
  entry, and Next Recommended Step. This file (adding this entry).
- **Database changes**: none. No migration — every column/table this
  phase reads (`financial_transactions`, including its already
  -existing `payment_method`/`created_by` columns) already existed as
  of migration 0011 (Phase 10.7).
- **Payment history logic**: one row per `financial_transactions` entry
  whose `source_type = CHILD_SUBSCRIPTION` and `source_id` equals the
  subscription currently displayed — resolved via the *existing*
  `useCurrentChildSubscription` hook (the same one
  `ChildSubscriptionSection`/`ChildPaymentSection` already call
  independently), never a prop threaded down from a parent that would
  have needed its own change. "Type" (this phase's own UI mock column)
  is rendered directly from each transaction's own `notes` field —
  already meaningful text ("Paiement complet"/"Paiement partiel de
  l'abonnement enfant", set once by `register_subscription_payment` in
  Phase 10.7) — rather than inventing a new stored "payment type"
  concept the backend has never tracked.
- **Backend implementation**: `FinancialTransactionListFilter`'s 3 new
  fields are AND-combined with every existing filter, exactly the same
  pattern `category_id`/`transaction_type`/date-range already used —
  `source_id` alone is what makes "this subscription's payments only"
  possible; `source_type` is included alongside it defensively (so a
  `source_id` collision with a hypothetical future
  `EMPLOYEE_PAYMENT`/`OTHER` row sharing the same numeric id can never
  leak in). No new validation logic was written in the service beyond
  parsing the new optional strings — `parse_source_type` mirrors
  `parse_transaction_type`/`parse_payment_method` exactly.
- **Frontend implementation**: Page → Component → Hook → API → Command
  throughout, no direct `invoke()` in any component.
  `useSubscriptionPaymentHistory` (placed in
  `src/features/subscriptions/hooks/`, per this phase's own explicit
  instruction, even though it calls the Finance feature's API — the
  same established cross-feature-hook precedent
  `useTeachersLookup`/`useSubscriptionPlansLookup` already set) fetches
  up to 100 payments for one subscription id, with optional
  `paymentMethod`/`dateFrom`/`dateTo` filters. `PaymentHistoryCard`
  owns the filter UI: 4 date-preset buttons (Tous/Aujourd'hui/Cette
  semaine/Ce mois — the "Cette semaine"/"Ce mois" windows computed
  identically to `FinancialStatistics`'s own Daily/Weekly/Monthly
  cards, never a second, differently-defined window) and a
  payment-method `Select`, both applied server-side. `PaymentHistoryTable`
  renders the Date/Montant/Méthode/Type rows and, on row click, a
  detail dialog (Date/Amount/Method/Category/Related child/Related
  subscription/Notes/registered-by) built entirely from fields already
  present on the already-fetched row — no second fetch for the detail
  view.
- **User flow**: Child Detail → "Abonnement" → (below "Paiement")
  "Historique des paiements" → every payment for the current
  subscription, most recent activity visible at a glance → optionally
  narrow by date preset or payment method → click a row → full payment
  detail in a dialog → Fermer.
- **Test results**: `cargo test` 455/455 passing (0 failures); `npx tsc
  --noEmit` clean; `npx vite build` succeeded (2642 modules). All 3
  requested test scenarios verified directly: Test 1 (full payment) and
  Test 2 (two-installment partial payment) are covered by
  `list_financial_transactions_filters_by_source_type_and_source_id`
  (asserts both payment rows appear, in the right amounts); Test 3
  (multiple subscriptions, only the selected one's payments returned)
  is covered twice — once at the repository layer
  (`list_financial_transactions_filters_by_source_type_and_source_id`,
  which also creates a second, decoy subscription+payment) and once at
  the service layer
  (`list_financial_transactions_scoped_to_one_subscription_ignores_the_childs_other_subscription`,
  an old and a new subscription for the same child, asserting the
  returned history contains only the new one's 2 payments). The running
  desktop app itself was **not** interactively exercised in a window
  during this phase (this environment has no display attached, the
  same constraint every prior phase in this log has operated under).
- **Protected modules untouched**: `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, and every Rust PDF submodule file —
  confirmed via a file-modification-time scan, not merely assumed. The
  existing "Subscription calculation logic" (`compute_end_date`, the
  discount/subtotal math, `computeSubscriptionFinancials`) and the
  atomic `record_subscription_payment` write path were read but never
  modified — this phase only ever *reads* `financial_transactions`
  through an extended (not duplicated) version of the same query
  already reading it. A known, accepted limitation (not a bug fixed or
  introduced this phase): registering a payment via `ChildPaymentSection`/
  `SubscriptionDetailDialog` does not live-refresh an already-rendered
  `PaymentHistoryCard` on the same page load — the same
  per-component-independent-fetch pattern already existed between
  `ChildSubscriptionSection` and `ChildPaymentSection` since Phase
  10.7, and this phase did not introduce a new cross-component
  refresh mechanism to address it, since none has ever existed in this
  codebase and it was outside this phase's own stated scope. Stopped
  here as instructed — no Attendance, Notifications, or Reports work
  was started.

## Context Preservation Checkpoint Before Compact (4)

- **Date**: 2026-09-29
- **Current phase**: Phase 10.7.2 (Subscription Payment History,
  2026-09-28) remains the most recently completed work. No new feature
  phase started since. Immediately before this checkpoint, a
  **read-only Project Health Audit** was performed (requested in
  Arabic: "Senior Rust + Tauri + React Architect... Project Health
  Audit... لا تغير أي كود" — "do not change any code") covering 9
  categories: Rust compilation status, TypeScript errors, dead code,
  unused dependencies, database migration integrity, architecture
  violations, duplicate business logic, UI consistency, and
  performance risk on the target hardware (Windows 10/11, Intel i3 4th
  gen, 4 GB RAM, mechanical HDD). The audit report itself was delivered
  directly to the user in the conversation (bilingual Arabic/English,
  with Critical/Medium/Low severity buckets and a recommended fix
  order) and was **not** saved as a separate file — section 8 below is
  the durable record of its findings, written so they survive this
  compaction.
- **Purpose of this checkpoint**: documentation-only, taken immediately
  before a context-window compaction — the fourth of its kind (after
  2026-09-24 post-Phase-10.1.1, 2026-09-26 post-Phase-10.4.1, and
  2026-09-26 post-Phase-10.4.2). No application logic, database schema,
  backend code, or frontend code was touched by this checkpoint or by
  the audit that preceded it. Verified this by re-running the full
  check suite immediately before writing anything: `cargo check --tests`
  clean, `cargo clippy --all-targets` (1 trivial style warning in test
  code only — `pages.iter()` vs `pages.values()` in a PDF test
  assertion, zero functional impact), `cargo test` 455/455 passing,
  `npx tsc --noEmit` clean, `npx vite build` succeeded (2642 modules,
  one ~1MB/285KB-gzip JS bundle) — identical to Phase 10.7.2's own
  final numbers, confirming nothing drifted since. Also spot-checked
  the filesystem directly against what the docs claim: 11 migrations
  on disk (`0001`–`0011_create_financial_transactions.sql`), matching
  `migrations.rs`'s own registration list exactly (no gaps, no
  orphaned files).
  `PROJECT_STATUS.md`, `DEVELOPMENT_LOG.md` (this entry), and
  `AI_PROJECT_CONTEXT.md` are the only files this checkpoint modifies.
  No migration was run.

### 1. Completed modules (verified against source, not assumed)

✅ Children — full CRUD, photo, medical certificate, real PDF
generation, Dashboard integration, class assignment, subscription
section, payment section, payment history.
✅ Parents — full CRUD including Edit, parent documents, PDF opening.
✅ Parent Documents — file-based, app-managed storage, never a BLOB.
✅ Child-Parent Relationships — create-from-context/associate-existing/
replace/dissociate, all operating on `child_parents` only.
✅ Employees — full CRUD, professional profile (photo/contact/type/
status/level/salary/hire date/barcode/identity document/diploma).
✅ Employee Profile Enhancement — Phase 10.1.1's migration 0006
additions, folded into the same entity above.
✅ Class / Group Management — full CRUD, `validate_teacher` business
rule, dynamic capacity statistics, Class Detail roster.
✅ Child Class Assignment — `children.class_id`, assign/change/remove,
capacity enforced, the Phase 10.3.1 dropdown bug fixed.
✅ Subscription Plans Foundation — full CRUD including a genuine hard
delete (blocked while in use), the reusable template entity — now
living at `/subscriptions/plans` (moved by Phase 10.6).
✅ Child Subscription Management — assign/renew/history, discount/Total
final breakdown persisted as `amount_paid`.
✅ Subscription Detail & Payment Receipt Generation — "Voir détail"
view, professional receipt PDF, Open/Print (via the OS viewer)/Save,
now also showing real payment-progress data (Phase 10.7).
✅ Crèche Settings — a genuine singleton entity (`/settings/creche`),
name/logo/address/phone/email/registration number/director
name/description, feeding every generated document's header
dynamically (falls back to the old hardcoded `CRECHE_INFO` defaults
when unconfigured).
✅ Subscription Monitoring — `/subscriptions` (the new home for the
"Abonnements" nav entry): every child's *current* subscription in one
searchable/filterable/paginated table, 4 statistics cards, reusing
every existing detail/receipt/renewal action unchanged.
✅ Financial Transactions & Subscription Payment Tracking —
`financial_transactions` ledger + seeded `financial_categories`;
`child_subscriptions.paid_amount`/`remaining_amount`/`payment_status`
tracked atomically alongside it; `/finance/transactions` (the new home
for the "Paiements" nav entry) lists every transaction with
Daily/Weekly/Monthly statistics.
✅ Subscription Payment Flow Improvement — paying at
assignment/renewal time itself ("Montant payé" in "Ajouter un
abonnement", defaulting to the full total), not only afterward.
✅ Subscription Payment History — "Historique des paiements" on the
Child Profile, every payment ever made against the current
subscription, date-range/payment-method filters, a row-click detail
view — reads the existing ledger, no new table.

Every one of these is independently verified in `PROJECT_STATUS.md`'s
own "Completed Features"/"Protected Working Modules" sections (each
phase's own file-modification-time scan is recorded there), not merely
asserted here.

### 2. Current project state

**Current working phase**: none — Phase 10.7.2 is the most recently
completed work, and no new phase has been started since (the
2026-09-29 Health Audit was explicitly read-only, not a phase).
**Completed functionality**: everything in section 1 above, full-stack,
tested. **Existing user flows** (all real, not mocked), extending the
list from the prior checkpoint:
- Everything already listed in Checkpoint (3) below (child
  enrollment/documents/PDFs, parent linking, employee/class management,
  child↔class assignment, subscription plan CRUD, assign/renew a
  subscription with detail view and receipt PDF) — all still true,
  unchanged.
- Configure the crèche's own identity and logo once, from
  `/settings/creche` — every generated document (attestation, card,
  receipt) picks it up automatically.
- Browse every child's current subscription at once from
  `/subscriptions`, with search/class/status/date-range filters and
  statistics cards.
- Pay for a subscription in full or by installment **at the moment of
  assignment**, or complete a remaining balance later from "Voir
  détail" — either path atomically updates the subscription's own
  payment status and logs a `financial_transactions` row, never a
  duplicate.
- Review the full payment history of any child's current subscription
  (dates, amounts, methods, a click-through detail view), and review
  the crèche-wide transaction ledger from `/finance/transactions` with
  Daily/Weekly/Monthly statistics.

**Remaining unfinished tasks**: see section 6 below (Remaining
Roadmap) — nothing is "in progress," everything listed there is simply
not yet started.

### 3. Business decisions (cumulative, still in effect)

Everything listed in Checkpoint (3)'s own section 3 (further down this
file) remains true and is not repeated here. **New since that
checkpoint (Phases 10.5–10.7.2):**

- **A singleton entity (`creche_settings`) enforces "at most one row"
  structurally, not just by convention**: every insert writes the
  literal `id = 1` (`SETTINGS_ID`), making the table's own `PRIMARY
  KEY` the actual guarantee, backed by a service-level
  "does a row already exist?" check. One `save_creche_settings`
  function handles both first-save and every subsequent edit —
  deliberately not the usual create/update-struct split every other
  entity in this project uses, since a crèche's own identity has no
  real "new vs. existing" distinction.
- **The Subscription Monitoring page's route (`/subscriptions`)
  collided with the pre-existing Subscription Plans list.** Resolved
  by moving plan-template CRUD to `/subscriptions/plans` — the
  monitoring page (a cross-child, read-only view) was judged the more
  natural owner of the shorter, nav-linked route.
- **`child_subscriptions.amount_paid` was deliberately never renamed**,
  even though Phase 10.7's own new payment-tracking vocabulary
  ("Montant payé") sounds similar. It keeps its exact Phase-10.4.1
  meaning — the historically-locked final agreed total after discount
  — while three **new**, separate columns
  (`paid_amount`/`remaining_amount`/`payment_status`) track how much
  of that total has actually been *received*, advanced only by the
  atomic `record_subscription_payment` write path. This was judged the
  only way to add real payment tracking without touching the protected
  discount/`computeSubscriptionFinancials`/receipt-PDF calculation
  logic.
- **Every pre-existing subscription was backfilled as `UNPAID`** when
  the payment-tracking columns were introduced (migration 0011) —
  never assumed already paid, since no `financial_transactions` row
  exists proving cash was actually received under the new ledger. A
  disclosed, deliberate judgment call, not a spec-mandated instruction.
- **Registering a payment is one atomic operation, reused everywhere
  a payment can happen** (at assignment/renewal time, or later via
  "Compléter le paiement"): `financial_transaction_service::register_subscription_payment`
  runs the `child_subscriptions` `UPDATE` and the `financial_transactions`
  `INSERT` inside one `rusqlite::Transaction`. Phase 10.7.1 established
  a new, deliberate precedent — a service calling *another* service's
  function directly (not just its repository) — justified because the
  thing being reused is a full validated operation, not a bare data
  read; this avoided duplicating the overpayment guard and status
  logic a second time.
- **A payment's "Type" column (payment history) reuses each
  transaction's own auto-generated `notes` field** (e.g. "Paiement
  complet"/"Paiement partiel de l'abonnement enfant") rather than
  inventing a new stored "payment type" concept the backend has never
  tracked — the data the UI needed already existed under a different
  name.
- **A known, accepted UI limitation, not fixed on purpose**: paying via
  one section of the Child Profile does not live-refresh another
  already-rendered section on the same page load (e.g. `PaymentHistoryCard`
  vs. `ChildPaymentSection`) — this project has never had a
  cross-component refresh mechanism, and introducing one was judged
  out of scope for the phases that could have triggered it.

### 4. Current architecture

Unchanged in shape from Checkpoint (3)'s own section 4 (further down
this file) — same `Database → Models → Repositories → Services →
Commands → API → Hooks → Components → Pages` layering, same "no direct
`invoke()` inside any component" guarantee (re-verified this
checkpoint via the Health Audit: zero real violations found across the
whole `src/` tree), same "existing modules stay protected, verified by
file-modification-time scan every phase" discipline (11 phases deep
now, no exception yet). One addition worth naming explicitly: **Phase
10.7.1 established that a service may also call another *service's*
function directly** (not just another repository), when what's being
reused is a full business operation rather than a plain read — see
section 3 above.

### 5. Database state

11 migrations applied (`0001`–`0011`), up from 9 at the prior
checkpoint. New since then:
- **`creche_settings`** (migration 0010) — the singleton entity, see
  section 3 above.
- **`financial_categories`** (migration 0011) — a small, seeded lookup
  table (7 default rows: 3 revenue, 4 expense); "Abonnement enfant"
  (id 1) is relied on by name in Rust code as the category every
  automatic subscription payment is filed under.
- **`financial_transactions`** (migration 0011) — the accounting
  ledger: `type`/`category_id`/`amount`/`entry_date`/`source_type`/
  `source_id`/`payment_method`/`notes`, `source_id` deliberately
  without a foreign key since `source_type` can point into more than
  one table.
- **`child_subscriptions`** gained 3 purely additive, nullable columns
  (migration 0011): `paid_amount`/`remaining_amount`/`payment_status`
  — see section 3 above for why `amount_paid` itself was untouched.

No table was renamed, dropped, or had an existing column's meaning
changed at any point across Phases 10.5–10.7.2, or by this checkpoint.

### 6. Remaining roadmap (priority order)

**Payments is complete as of Phase 10.7/10.7.1/10.7.2** — it is
**removed** from the roadmap this checkpoint carried at the prior
checkpoint (item 5 there). Current state:

1. **No major module is queued.** The next Claude Code session must
   **ask the user** which of Attendance, Scheduling, Notifications, or
   Reports to start (if any) — `CLAUDE.md` rule 14 forbids starting a
   future phase without an explicit request, and nothing in this
   project's history has ever named a priority order among these four.
   No groundwork (table, entity, route) exists for any of them yet.
2. **Alternative near-term option**: act on one or more findings from
   the 2026-09-29 Project Health Audit (section 8 below) instead of a
   new module — the audit's own recommended fix order, cheapest/safest
   first: (a) enable `PRAGMA foreign_keys = ON` in
   `run_pending_migrations_for_tests`, (b) remove the two unused
   dependencies, (c) resolve the three orphaned delete hooks
   (implement or delete), (d) route-based code splitting, (e) reduce
   the `toErrorMessage` duplication. **None of this has been started —
   the audit was read-only by explicit instruction.**
3. Every smaller, lower-priority polish item already on record before
   this checkpoint (no "Supprimer" for Classes/Employees — see (2)
   above, now doubly confirmed by the audit; no "Cancelled" UI action
   for subscriptions; the History table's past rows have no "Voir
   détail"/"Imprimer reçu"; Known Issues #1/#3/#4/#5 in
   `PROJECT_STATUS.md`) remains open and is not repeated here in full —
   see `PROJECT_STATUS.md`'s own "Known Issues"/"Next Recommended Step"
   sections, both updated at this same checkpoint.

### 7. Documentation consistency verification

Checked `CLAUDE.md` (permanent rules — unchanged, not modified by any
phase or checkpoint so far), `PROJECT_STATUS.md`, and
`AI_PROJECT_CONTEXT.md` against the current filesystem: migration count
(11), feature folder list (8: `children`/`parents`/`employees`/
`classes`/`subscriptions`/`settings`/`finance`/`dashboard`), and the
`pdf_service/` submodule list (unchanged since Phase 8, still 7 files)
all now match exactly what the three documents claim —
`AI_PROJECT_CONTEXT.md` required a full refresh at this checkpoint (it
was last re-derived right after Phase 10.4.2 and had grown stale
across 6 shipped phases since). No other inconsistency found.

### 8. Project Health Audit findings — 2026-09-29 (read-only; the
durable record of a report delivered in-conversation)

Full methodology: `cargo check --tests`, `cargo clippy --all-targets`,
`npx tsc --noEmit` (with `strict`/`noUnusedLocals`/`noUnusedParameters`
already on), targeted `grep`-based cross-reference scans for dead
code/unused dependencies/architecture violations, manual inspection of
migration files vs. `migrations.rs`, and a manual review of button
variant/icon usage across every feature's table components.

**Critical: none.** Zero compilation errors, zero unsafe `.unwrap()`/
`.expect()`/`panic!()` in any production (non-test) command/service/
repository code path, zero `invoke()` calls outside `api/` modules
(8 apparent grep hits were all doc-comments restating the rule, not
real violations), zero raw SQL outside `repositories/` beyond two
tiny, pre-existing, documented `SELECT date('now')` exceptions
(`pdf_service::today_iso_date`, `child_service::is_in_the_future`) and
one test-only helper.

**Medium (4):**
1. Single ~1MB JS bundle, no route-based code splitting — real cost on
   the i3/4GB/HDD target hardware.
2. 23 of 25 test modules run without `PRAGMA foreign_keys = ON` by
   default (`run_pending_migrations_for_tests` never calls
   `configure_connection`) — production unaffected, test-suite blind
   spot only.
3. Three orphaned delete hooks confirmed with zero frontend callers:
   `useDeleteParent`, `useDeleteEmployee`, `useDeleteClass`.
4. N+1-shaped IPC pattern in `useRowPhotoPreviews` (Subscription
   Monitoring page) — up to 100 individual photo-preview calls per
   page load, real latency risk specifically on mechanical HDD.

**Low (4):**
1. Two unused dependencies: `@tauri-apps/plugin-opener` (npm),
   `serde_json` (Cargo.toml).
2. `toErrorMessage` duplicated 49 times (an already-established,
   documented project convention, just quantified at scale).
3. `#[allow(dead_code)]` applied at the whole-file level in 17 Rust
   files rather than per-item — currently hides no *actual* dead code
   (manually verified function-by-function), but could mask real dead
   code appearing later without another manual audit.
4. The two documented `SELECT date('now')` exceptions to "SQL only in
   repositories" (see Critical section above) — intentional and minor,
   but worth a formal one-line mention in `CLAUDE.md` if this pattern
   is ever extended further.

**Positive findings worth preserving** (things confirmed *healthy*,
not just "not broken"): Voir/Modifier/Supprimer button variants are
100% consistent across every feature table checked; icon conventions
(`Eye`/`Pencil`) are 100% consistent; all 11 migrations are correctly
registered with no gaps/orphans; the `[profile.release]` Cargo settings
(`lto=true`, `codegen-units=1`, `opt-level=3`, `panic="abort"`,
`strip=true`) are already optimal for the target hardware; WAL mode +
`synchronous=NORMAL` is the right choice for an HDD-based single-user
desktop app.

**Full severity-ranked report with recommended fix order was given
directly to the user in the conversation this checkpoint follows —
this section is its durable summary, not a substitute for re-running
the audit if a future session needs the exact command-by-command
methodology again.**

This checkpoint modifies documentation only. Stopped here as
instructed — no code, schema, or migration changes were made, and no
audit finding above was acted upon.

## Phase 11 — Smart Attendance System

- **Date**: 2026-09-29
- **Phase / Step**: Phase 11 — a new, independent module (the first
  since the 2026-09-29 Health Audit/checkpoint). Daily manual
  attendance per class, plus a Barcode Scanner mode reusing each
  child's existing `registration_number`.
- **Process followed**: per the user's own explicit instruction, no
  code was written until a full integration plan (database design,
  backend/frontend file lists, existing-files-touched, risk analysis)
  was produced, reviewed, and approved via the `ExitPlanMode` gate.
  Three points flagged as open in the plan were then resolved via
  `AskUserQuestion` before implementation began (see "Business
  decisions" below) — plan file kept at
  `/Users/laouedjzakaria/.claude/plans/abundant-gathering-pie.md`.
- **Database**: one new migration, `0012_create_attendance_records.sql`
  — `attendance_records` (`id`, `child_id` FK, `class_id` FK nullable,
  `date`, `status` CHECK'd to `PRESENT`/`ABSENT`/`LATE`/`EXCUSED`,
  `method` CHECK'd to `MANUAL`/`BARCODE`, `check_in_time`, `notes`,
  `created_by`/`updated_by` — always `NULL` today, no auth system yet
  — `created_at`/`updated_at`), plus `UNIQUE(child_id, date)` (the
  actual mechanism behind "one record per child per day," not just an
  application check), and indexes on `date`/`class_id`. No existing
  migration edited; no existing table's schema changed.
- **Business decisions confirmed via `AskUserQuestion`** (all three
  had a stated recommendation in the plan; the middle one below did
  **not** match the recommended option):
  1. Barcode lookup lives as one new function on `child_repository.rs`
     (`find_by_registration_number`) rather than querying `children`
     directly from `attendance_repository.rs` — chosen because a
     single additive, read-only function is a smaller, more auditable
     touch to a protected module than a cross-table query living
     outside its owning repository.
  2. A class roster for attendance excludes **both** `ARCHIVED` and
     `INACTIVE` children — the user explicitly widened this beyond the
     plan's own recommended "`ARCHIVED` only," reasoning that an
     inactive child is not currently attending either.
  3. Re-scanning an already-present child's barcode the same day
     returns the existing record, **not** an error — keeps a
     rapid-fire morning scan line moving without a scary error screen
     for "already marked present."
  4. `check_in_time` is always server-computed (`now_rfc3339`, backed
     by SQLite's own clock via `strftime`), never accepted as create
     input — set automatically for `PRESENT`/`LATE`, left `None` for
     `ABSENT`/`EXCUSED`. `update_attendance` *does* accept an explicit
     `check_in_time` (an admin correction), unlike `create_attendance`.
  5. `class_id` is captured on the attendance record itself at
     create/scan time, never re-derived later from the child's
     *current* `children.class_id` — same "historically locked in"
     reasoning already established for `child_subscriptions.amount_paid`,
     needed so a child moved to a new class mid-year doesn't have past
     attendance silently reattributed.
- **Barcode scanning confirmed to need zero new dependencies**: before
  writing anything, `services/pdf_service/barcode.rs` was read in
  full — `barcoders` (already a dependency, used for the printed child
  card) only *encodes* a value into bars; it has no decode/scan
  capability. A standard USB/Bluetooth barcode scanner is HID hardware
  that "types" the scanned value plus Enter into whatever input has
  focus. `BarcodeScannerMode` is therefore a plain frontend
  keyboard-emulation-capture technique: a focused/re-focused input
  buffering fast keystrokes, submitted on Enter or, as a fallback for a
  scanner model that doesn't send Enter, after a ~300ms idle pause with
  a non-trivial buffer.
- **Backend files created**: `models/attendance.rs`
  (`AttendanceRecord`, `AttendanceStatus`/`AttendanceMethod` enums with
  `ToSql`/`FromSql`, `ChildAttendanceRow` — a read-projection struct,
  same precedent as `FinancialTransactionRow`: only ever *existing*
  records, never a synthetic "not yet marked" row),
  `repositories/attendance_repository.rs` (`create_attendance_record`,
  `update_attendance_record`, `get_attendance_by_id`,
  `get_attendance_for_child_and_date` — the one query behind both
  duplicate-prevention and the barcode "already scanned today" check,
  `get_attendance_row_by_id`, `list_attendance` paginated with a
  class/date-range/status/method filter, `list_attendance_history_for_child`
  unpaginated), `services/attendance_service.rs` (duplicated
  validation helpers per this project's own established convention —
  `parse_iso_date`, `normalize_optional`, `is_in_the_future`,
  `today_iso_date`, plus a new `now_rfc3339`; the 5 public functions
  `create_attendance`/`update_attendance`/`list_attendance`/
  `get_child_attendance_history`/`scan_child_barcode`),
  `commands/attendance_commands.rs` (exactly the 5 commands the plan
  named — no 6th command; an earlier draft added a
  `list_children_for_attendance_command` that was removed again once
  it became clear the approved plan intended the roster fetch to reuse
  the *existing* `list_children_by_class` command from the frontend
  instead — see "Course correction" below).
- **Files modified**: `child_repository.rs` (+1 additive function,
  `find_by_registration_number`, zero existing lines changed),
  `database/migrations.rs` (+1 `Migration` entry), `lib.rs` (+5
  `invoke_handler!` lines), `{models,repositories,services,commands}/mod.rs`
  (+1 module registration line each). No file inside
  `parents`/`employees`/`classes`/`subscriptions`/`finance` (backend or
  frontend) was opened for editing; `children` was touched only via
  the one additive function above.
- **Course correction during implementation**: the service layer
  initially included a `list_children_for_attendance` function
  (server-side ARCHIVED/INACTIVE filtering) exposed via a 6th command,
  deviating from the plan's explicit "exactly the 5 requested"
  commands and its own stated frontend design ("a thin new
  `listChildrenForAttendance` wrapper in `attendance-api.ts` that calls
  the *existing* children command surface"). Caught before shipping;
  the extra command and its now-unused service function/tests were
  removed, and the frontend's `use-class-roster.ts` hook instead calls
  the existing `listChildrenByClass` (Children feature's own API,
  cross-feature import, same precedent `useClassesForSelection`
  already established) and filters `ACTIVE` client-side — a small,
  bounded, non-paginated roster, the same precedent `ClassDetailPage`
  already set.
- **Frontend**: new `src/features/attendance/` slice — `types/`,
  `api/`, `lib/` (French labels, date/time formatting), `hooks/`
  (list/history/create/update/scan mutations, plus duplicated
  `use-classes-for-selection`/`use-debounced-value`/
  `use-row-photo-previews`, and a new `use-class-roster`),
  `components/` (`AttendanceStatusBadge` reusing the shared
  `StatusBadge`; `AttendanceRosterTable` for the Manual page;
  `AttendanceTable` for the History ledger; `MarkAttendanceDialog`
  — plain controlled state, no RHF/Zod needed, same precedent
  `CompletePaymentDialog` already set for a dialog this small;
  `BarcodeScannerMode`; `ChildAttendanceHistoryDialog`, the one
  consumer of `get_child_attendance_history`, opened via a
  "Historique" row action from both tables), `pages/`
  (`AttendancePage` at `/attendance` — Manual roster + Scanner mode
  toggle; `AttendanceHistoryPage` at `/attendance/history` — full
  filterable ledger, mirrors `FinancialTransactionsPage`'s exact
  shape). No `schemas/attendance-schema.ts` file was created — not
  needed given the plain-state dialog choice above. `App.tsx` gained
  the two new routes; `navigation.ts` needed **zero changes** — its
  `/attendance` placeholder (added long before this phase) already
  pointed at the right route, the same "carved out of its own
  placeholder" pattern Employees/Settings/Subscriptions/Finance
  already used.
- **Result**: Completed. `cargo check` — clean, zero warnings. `cargo
  test` — **492/492 passing** (455 before this phase + 37 new: 2 on
  `find_by_registration_number`, 8 on migration 0012, 9 on
  `attendance_repository`, 1 on `get_attendance_row_by_id`, 17 on
  `attendance_service`). `npx tsc --noEmit` — clean. `npm run build`
  — succeeded (2662 modules, single ~1023KB/289KB-gzip JS bundle — the
  same known/disclosed bundle-size finding from the 2026-09-29 Health
  Audit, not a regression; route-based code splitting remains
  out-of-scope future work). Scope verified via a file-modification-
  time scan (`find src src-tauri/src -type f -mmin -360`): every
  touched file matches the approved plan's own file lists exactly.
- **Explicitly not built this phase** (per the plan's own "future
  ready" section, and the user's own "STRICTLY DO NOT" instruction):
  attendance statistics, monthly reports, parent notifications,
  late-arrival analysis, dashboard cards. All are natural follow-on
  work once this ledger has real data.
- **Manual smoke test**: not possible in this sandboxed, display-less
  environment — disclosed rather than claimed, same as every prior
  phase's own documented limitation.
- **Next recommended step**: no further feature work is queued or
  assumed for Attendance. The next session should ask the user before
  starting Scheduling, Notifications, Reports, or acting on any
  pre-existing Health Audit finding (`PROJECT_STATUS.md`'s own
  "Pending decisions" list) — `CLAUDE.md` rule 14 still applies.

## Health Audit Cleanup — 2026-09-30

- **Date**: 2026-09-30
- **Feature name**: not a feature — a maintenance pass resolving 3 of
  the 2026-09-29 Project Health Audit's disclosed-but-unfixed findings.
- **Objective**: reduce accumulated cleanup debt flagged by the audit
  (test-suite/production pragma parity, unused dependencies, orphaned
  dead code) without touching any working business logic or protected
  module.
- **How the task arrived**: the user's message was a generic feature
  -implementation template (Senior Architect persona, "APPROVED
  BUSINESS DECISIONS," etc.) with every placeholder — feature name,
  objective, business rules — left empty. Per the template's own
  escalation policy ("only ask for clarification when... the
  requirement cannot reasonably be inferred"), this qualified: rather
  than guess a feature to build, the user was asked to pick from the
  live candidates already recorded in `PROJECT_STATUS.md`'s "Next
  recommended step" (Health Audit cleanup, or one of
  Scheduling/Notifications/Reports). They chose **Health Audit
  cleanup**.
- **Implementation summary**:
  1. **Known Issue #7 (test FK pragma parity)** — re-verified the
     finding by reading `run_pending_migrations_for_tests` directly:
     confirmed it only ran migrations, never called
     `connection::configure_connection`. Added that call, in the same
     order `init` uses (configure, then migrate). `journal_mode = WAL`
     is a documented no-op on `:memory:` connections, so applying the
     full pragma set unconditionally is safe.
  2. **Known Issue #9 (2 unused dependencies)** — re-verified both with
     a fresh `grep -rn` across `src/` and `src-tauri/src/` before
     touching anything: zero usages of `serde_json` anywhere in Rust
     source, zero imports of `@tauri-apps/plugin-opener` anywhere in
     the frontend (file-opening genuinely goes through the Rust
     `tauri-plugin-opener` crate only). Removed both declarations
     (`Cargo.toml`, `package.json`) and ran `npm install` to sync
     `package-lock.json`/`node_modules` (confirmed: "removed 1
     package," zero other changes).
  3. **Known Issue #8 (3 orphaned delete hooks)** — re-verified zero
     callers for `useDeleteParent`/`useDeleteEmployee`/`useDeleteClass`
     (both by filename and by exported function name, across the whole
     `src/` tree). Read all three hook files in full: each wraps a
     real, permanent hard-delete backend command with no undo/archive
     path, explicitly built ahead of any UI caller ("hook before its
     first caller" — a convention this project had used since at least
     Phase 9). Because these hooks front genuine, irreversible data
     -loss operations, this was treated as a data-loss-risk decision
     (per the template's own escalation criteria), not a routine
     implementation choice — the user was asked via `AskUserQuestion`
     whether to (a) delete the unused hooks, (b) wire up real
     "Supprimer" buttons across 3 modules, or (c) leave the finding
     untouched. Chose **(a)**: the 3 hook files were deleted; their
     backing backend commands (`delete_parent_command`/
     `delete_employee_command`/`delete_class_command`) were left
     completely untouched/dormant. A stale doc-comment cross-reference
     to `useDeleteClass` in `use-delete-subscription-plan.ts` (the one
     delete hook that *does* have a real caller) was also fixed for
     accuracy.
  4. **Known Issues #6 (bundle code splitting) and #10 (`toErrorMessage`
     duplication) deliberately left untouched** — both were explicitly
     called out in the original audit as larger, more deliberate
     undertakings "deserving their own explicit go-ahead," not bundled
     into a routine cleanup pass. Not attempted.
- **Files created**: none.
- **Files deleted**: `src/features/parents/hooks/use-delete-parent.ts`,
  `src/features/employees/hooks/use-delete-employee.ts`,
  `src/features/classes/hooks/use-delete-class.ts`.
- **Files modified**: `src-tauri/src/database/mod.rs`
  (`run_pending_migrations_for_tests` now calls `configure_connection`),
  `src-tauri/Cargo.toml` (removed `serde_json`), `package.json`
  (removed `@tauri-apps/plugin-opener`), `package-lock.json`/
  `src-tauri/Cargo.lock` (regenerated by `npm install`/`cargo check`),
  `src/features/subscriptions/hooks/use-delete-subscription-plan.ts`
  (doc-comment fix only, no behavior change).
- **Decisions made**:
  - Resolve the delete-hooks finding by deletion, not by adding new
    destructive UI — confirmed with the user rather than assumed,
    given real, undoable hard-delete commands were involved.
  - Backend hard-delete commands for Parents/Employees/Classes are
    left in place and callable (still exist, still tested at the Rust
    layer) even though nothing in the frontend calls them anymore —
    removing a working, tested backend command was judged a larger,
    separate decision than removing an unused frontend wrapper, and
    was not part of what the user asked to clean up.
  - A new permanent rule was added (`CLAUDE.md` rule 85): no more
    hooks (or other units) built speculatively ahead of a real caller
    — this reverses the earlier "hook before its first caller"
    convention that produced this exact cleanup item.
- **Tests results**: `cargo check` — clean, zero warnings. `cargo
  test` — **492/492 passing**, re-run specifically to confirm enabling
  `foreign_keys = ON` by default in every test didn't surface any
  previously-hidden FK violation (none did — every repository/service
  test that exercises FK-dependent behavior was already passing under
  the explicit-opt-in pragma some test modules used). `npx tsc
  --noEmit` — clean. `npm run build` — succeeds, same ~1MB/289KB-gzip
  bundle as before (expected — no code-splitting work was in scope).
  Scope verified via a file-modification-time scan
  (`find . -type f ... -mmin -60`): exactly the files listed above,
  plus the 3 deletions. No protected module's business logic was
  touched.
- **Next recommended step**: the two deliberately-deferred, larger
  Health Audit items (route-based code splitting; `toErrorMessage`
  deduplication) remain available if the user wants to tackle either
  next; otherwise the standing "which major module comes next"
  question (Scheduling, Notifications, or Reports) is still open.
  `CLAUDE.md` rule 14 applies either way — ask before assuming.

## Phase 11.1 — Subscription Day Type + Smart Attendance Check-In/Check-Out Integration

- **Date**: 2026-10-04
- **Phase**: Phase 11.1 — extends Phase 11 (Smart Attendance System)
  and the Subscription Plans module (Phase 10.4); neither was
  rebuilt or redesigned.
- **Objective**: Subscription Plans must explicitly state whether they
  are a half-day or full-day schedule; barcode attendance must use
  that schedule to automatically record a check-out (not just a
  check-in) on the same attendance row, using thresholds of 12:00
  (HALF_DAY) and 16:00 (FULL_DAY) local time.
- **Business decisions (all pre-approved, applied exactly, none
  re-litigated)**:
  1. Day type belongs to the Subscription Plan, never to `children`
     directly, never duplicated onto `child_subscriptions` or
     `attendance_records`.
  2. A child's attendance day type resolves Child → Active Child
     Subscription → Subscription Plan → `day_type` — **never** Child
     → Payment. Payment/paid-amount state is never consulted.
  3. "Active" for attendance means the subscription whose date range
     covers the **attendance date**, not the child's most recently
     started subscription — a new, dedicated repository function was
     required because the existing `get_current_child_subscription`
     explicitly documents resolving a *different* notion of "current"
     (confirmed by reading its own doc comment before writing anything
     — see "Investigation" below).
  4. Changing plans over time never rewrites or deletes a prior
     `child_subscriptions` row; each attendance day keeps resolving
     against whichever plan was actually active that day.
  5. One child + one date stays exactly one `attendance_records` row;
     `check_out_time` lives on that same row, never a second one.
  6. A barcode scan is fully idempotent in every state (before
     threshold, at/after threshold, after checkout) and never
     fabricates a day type when no active subscription exists.
- **Investigation before writing any code** (per the mandated
  "inspect actual source before modifying" step): read
  `subscription_plans`'/`child_subscriptions`' migration (0009) and
  confirmed `subscription_type` is a billing-period enum
  (MONTHLY/QUARTERLY/BIANNUAL/ANNUAL/OTHER) with no overlap in meaning
  with "half-day/full-day" — so a new field was required, never a
  repurposed one, exactly as the brief anticipated. Read
  `get_current_child_subscription`'s own doc comment in
  `child_subscription_repository.rs` and confirmed, in its own words,
  that it explicitly disclaims being "the one whose date range
  contains today" — proving it was the wrong function to reuse for
  this phase's "active subscription for the attendance date"
  requirement, and that a new function was the correct, non-duplicative
  choice. Read `attendance_repository.rs`/`attendance_service.rs` in
  full (both written in Phase 11, same session history) to confirm the
  exact current shape of `check_in_time`'s handling before adding
  `check_out_time` alongside it.
- **Database**: one new migration, `0013_add_subscription_day_type_and_attendance_checkout.sql`.
  `subscription_plans.day_type TEXT NOT NULL DEFAULT 'FULL_DAY' CHECK
  (day_type IN ('HALF_DAY','FULL_DAY'))` — the `DEFAULT` clause lets
  SQLite backfill every pre-existing plan in the same `ALTER TABLE`,
  no separate `UPDATE` needed. FULL_DAY, not HALF_DAY, was chosen as
  the default: a plan that is actually full-time but defaults to
  HALF_DAY risks the attendance system checking a still-present child
  out at noon — a worse failure mode in a childcare context than a
  full-time-default child simply staying "checked in" longer than a
  real HALF_DAY plan would allow. No financial/business data depends
  on this value, so it did not need to be escalated as a destructive
  -migration question. `attendance_records.check_out_time TEXT`
  (nullable, no default — mirrors `check_in_time`). Neither migration
  0009 nor 0012 was edited.
- **No new index added**: `find_active_subscription_for_date`'s query
  (`child_id = ? AND status = 'ACTIVE' AND start_date <= ? AND
  end_date >= ?`) is already narrowed to one child's own history by
  the existing `idx_child_subscriptions_child_id` index before the
  remaining filters run in memory — that history is bounded (never
  large per child), so a composite index would be unjustified
  over-engineering. Documented inline on the function itself.
- **Backend files created**: none — every change extends an existing
  file.
- **Backend files modified**:
  - `database/migrations/0013_add_subscription_day_type_and_attendance_checkout.sql`
    (new file), `database/migrations.rs` (+1 registration, +6 tests:
    schema/backfill/CHECK-constraint coverage).
  - `models/subscription_plan.rs` (+`DayType` enum with
    `ToSql`/`FromSql`, +`SubscriptionPlan.day_type` field).
  - `repositories/subscription_plan_repository.rs` (`day_type` threaded
    through `SELECT_COLUMNS`/mapper/`NewSubscriptionPlan`/
    `UpdatedSubscriptionPlan`/INSERT/UPDATE; +2 persistence tests).
  - `services/subscription_plan_service.rs` (`day_type: String`
    required on both `CreateSubscriptionPlanInput`/
    `UpdateSubscriptionPlanInput`, `parse_day_type` helper threaded
    through `validate_subscription_plan_fields`; +5 tests).
  - `repositories/child_subscription_repository.rs` (+1 new function,
    `find_active_subscription_for_date`; +3 tests covering date-range
    resolution, CANCELLED exclusion, and historical-correctness after
    a plan change).
  - `models/attendance.rs` (+`AttendanceRecord.check_out_time`,
    +`ChildAttendanceRow.check_out_time`, +new `BarcodeScanOutcome`
    enum and `BarcodeScanResult` wrapper struct; also fixed one stale
    doc-comment reference to a function removed in the 2026-09-30
    cleanup, since this edit was already touching that exact comment
    block).
  - `repositories/attendance_repository.rs` (`check_out_time` appended
    to `SELECT_COLUMNS` and both duplicated raw column lists in
    `get_attendance_row_by_id`/`list_attendance`; +1 new function,
    `record_check_out` — deliberately separate from
    `update_attendance_record` so a checkout write can never
    accidentally overwrite `status`/`check_in_time`/`notes`; +3 tests).
  - `services/attendance_service.rs` — the core of this phase:
    +`current_local_minutes_since_midnight` (local-time, integer
    -minutes comparison, never a human-formatted-string comparison, no
    new date/time dependency), +`checkout_threshold_minutes`,
    +`is_past_checkout_threshold` (pure, directly unit-testable),
    +`resolve_day_type_for_attendance` (the Child → Active Subscription
    → Plan → day_type chain), +`decide_barcode_scan` (a pure state
    -machine decision function — a deliberate design choice so the
    4-state check-in/check-out logic is fully unit-testable without
    depending on the real wall clock at test-run time), and
    `scan_child_barcode` rewritten as a thin orchestrator around that
    decision function; return type changed from `ChildAttendanceRow`
    to the new `BarcodeScanResult`. +26 tests (9 pure decision-function
    tests, 6 integration tests, 11 unchanged pre-existing tests
    updated only for the new `.row.`/`.outcome` access pattern).
  - `commands/attendance_commands.rs` (`scan_child_barcode_command`
    return type updated to `BarcodeScanResult`).
  - `repositories/child_subscription_repository.rs`,
    `repositories/financial_transaction_repository.rs`,
    `services/child_subscription_service.rs`,
    `services/financial_transaction_service.rs`,
    `services/pdf_service.rs` — each had exactly one mechanical,
    required change: `day_type: DayType::FullDay` added to a
    pre-existing `NewSubscriptionPlan` test-fixture literal (now a
    required field). Zero business logic touched in any of these
    five files — confirmed via a file-modification-time scan and by
    direct review of every diff.
- **Frontend files modified**:
  - `features/subscriptions/types/subscription.ts` (+`DayType` type,
    +`SubscriptionPlan.day_type`, +on both Create/Update inputs).
  - `features/subscriptions/lib/subscription-format.ts`
    (+`DAY_TYPE_LABELS`).
  - `features/subscriptions/schemas/subscription-plan-schema.ts`
    (+`day_type` Zod enum, required).
  - `features/subscriptions/components/subscription-plan-form.tsx`
    (+"Type de journée *" Select, same Controller/RHF pattern as the
    existing "Type abonnement" field).
  - `features/subscriptions/lib/subscription-plan-form-mapper.ts`
    (`day_type` threaded both directions).
  - `features/subscriptions/components/subscription-plans-table.tsx`,
    `subscription-plan-detail-card.tsx` (+"Journée"/"Type de journée"
    column/field).
  - `features/attendance/types/attendance.ts`
    (+`ChildAttendanceRow.check_out_time`, +`BarcodeScanOutcome`,
    +`BarcodeScanResult`).
  - `features/attendance/api/attendance-api.ts`,
    `hooks/use-scan-child-barcode.ts` (return type updated to
    `BarcodeScanResult`).
  - `features/attendance/lib/attendance-format.ts`
    (+`BARCODE_OUTCOME_LABELS`, the 4 exact French confirmation
    strings).
  - `features/attendance/components/barcode-scanner-mode.tsx` (now
    reads `result.row`/`result.outcome` and renders the right one of
    the 4 confirmation states; the error panel now shows the hook's
    own kind-aware error message — including the new "no active
    subscription" validation message — instead of one hardcoded
    generic string as before).
  - No Manual Attendance frontend file was touched — that workflow is
    unchanged, per the phase's own scope control.
- **Tests added**: 6 migration tests, 2 + 5 subscription-plan
  repository/service tests, 3 child-subscription-repository tests, 3
  attendance-repository tests, 9 pure decision-function tests + 6
  integration tests in attendance-service — roughly 32 new tests in
  total (exact count: full suite went from 492 to 524).
- **Full verification results**: `cargo check` clean. `cargo clippy
  --all-targets` clean except 1 pre-existing, unrelated style warning
  in `pdf_service.rs` test code (already documented in the 2026-09-29
  checkpoint, not touched by this phase). `cargo test`: **523/524
  passing** — the 1 failure
  (`financial_transaction_service::tests::get_financial_statistics_reflects_a_registered_payment`)
  is pre-existing and unrelated: it hardcodes a payment `entry_date`
  of `"2026-09-05"` and asserts it falls in SQLite's real-clock "this
  month," which broke only because the sandbox's real date advanced
  into October during this project's lifetime — confirmed by checking
  that this phase's only touch to that file was the mechanical
  `day_type` fixture fix above, with zero change to the statistics
  logic itself. `npx tsc --noEmit` clean. `npm run build` succeeds
  (same pre-existing ~1MB/289KB-gzip bundle-size finding, unchanged).
- **Deviations from the plan**: none of substance. The spec's
  preferred names (`day_type`, `HALF_DAY`/`FULL_DAY`,
  `find_active_subscription_for_date`-shaped resolution) were used
  exactly as suggested. One addition beyond the letter of the spec:
  `BarcodeScanResult`/`BarcodeScanOutcome` were introduced (not
  explicitly named in the brief) so the frontend could distinguish the
  4 required Scanner UI states without inferring them from a
  before/after field diff — a minimal, justified, additive design
  choice within the spirit of "keep the scanning workflow fast and
  unambiguous."
- **Next recommended step**: no further feature work is queued. The
  pre-existing, unrelated `get_financial_statistics_reflects_a_registered_payment`
  test fragility (hardcoded date vs. real wall-clock "this month") is
  worth a deliberate fix in a future Finance-scoped session — flagged,
  not fixed here, since it falls outside this phase's scope and
  touches a protected module. Otherwise the standing "Scheduling /
  Notifications / Reports / deferred Health Audit items" menu from the
  prior checkpoint remains open — ask before assuming (`CLAUDE.md`
  rule 14).

## Phase 11.2 — Post-Phase-11.1 Stabilization & Final Validation

- **Date**: 2026-10-04
- **Phase**: Phase 11.2 — a narrow stabilization pass, not a feature.
  No module rebuilt, redesigned, or behaviorally changed.
- **Original failure**: `cargo test` reported 1 failure out of 524 —
  `services::financial_transaction_service::tests::get_financial_statistics_reflects_a_registered_payment`,
  with `assert_eq!(stats.this_month.revenue, 12000.0)` failing (actual:
  `0.0`).
- **Root cause** (confirmed by direct source inspection before
  touching anything, per the mandated restoration step): the test's
  shared `valid_input()` helper hardcodes `entry_date:
  "2026-09-05".to_string()`. The production query it exercises,
  `financial_transaction_repository::get_financial_statistics`,
  computes `this_month` as `strftime('%Y-%m', entry_date) =
  strftime('%Y-%m', 'now')` — SQLite's own real clock, not a value
  derived from the test. Once the real/sandbox date advanced past
  September 2026 (confirmed: today's date is 2026-10-04), a payment
  dated "2026-09-05" fell in a *previous* month and the assertion
  correctly started failing — a test fragility, not a production
  defect. Also confirmed by inspection: 15+ other tests in this same
  file call `valid_input()` for reasons entirely unrelated to
  calendar dates (payment amount validation, status transitions,
  error-path checks) — none of them assert anything about "this
  month"/"this week"/"today", so the shared helper's default date did
  not need to change; only the one test that actually depends on
  real-clock semantics needed fixing.
- **Fix applied**: in the failing test only, compute `today` via
  `conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap()`
  and override `input.entry_date` with it before calling
  `register_subscription_payment` — the same
  "derive the date from SQLite's own clock inside the test" pattern
  already used by a sibling repository-level test,
  `financial_transaction_repository::tests::get_financial_statistics_reflects_todays_transactions`,
  so this is not a new testing convention, just applying an
  already-established one at the one place it was missing. The shared
  `valid_input()` helper's own default `entry_date` was left
  unchanged — every other test using it is unaffected. The assertion
  itself (`stats.this_month.revenue == 12000.0`) was not weakened,
  skipped, or ignored; it still proves a payment registered this month
  is reflected in this month's revenue, now regardless of which month
  "this month" actually is.
- **Files modified**: exactly one —
  `src-tauri/src/services/financial_transaction_service.rs` (one test
  function, 4 lines added, 0 lines of production code touched).
- **Production logic confirmed untouched**: `register_subscription_payment`,
  `get_financial_statistics`,
  `financial_transaction_repository::get_financial_statistics`, every
  Subscription/Attendance function from Phases 10.4–11.1, and every
  migration — none were opened for editing. No migration was created.
  File-modification-time scan confirmed exactly one file changed this
  phase.
- **Verification results**: isolated run of the fixed test — pass.
  `cargo check` — clean. `cargo clippy --all-targets` — clean except
  the same 1 pre-existing, unrelated style warning in
  `pdf_service.rs` test code (left untouched, as instructed — it did
  not disappear as a side effect of this fix, so no violation of
  "don't fix it unless it disappears naturally" occurred). `cargo
  test` — **524/524 passing** (up from 523/524). `npx tsc --noEmit` —
  clean. `npm run build` — succeeds (same pre-existing ~1MB/289KB-gzip
  bundle-size note, unchanged, unrelated).
- **Next recommended step**: no feature work is queued. The project
  is fully green across backend and frontend verification with no
  known test fragility remaining. The standing menu is unchanged from
  Phase 11.1's own closing note: Scheduling, Notifications, Reports, or
  a deferred Health Audit item (route-based code splitting,
  `toErrorMessage` deduplication) — `CLAUDE.md` rule 14 applies, ask
  before assuming.

## Phase 12.1 — Attendance Reports & Analytics Foundation

- **Date**: 2026-10-05
- **Objective**: turn the existing Attendance data (Phase 11/11.1)
  into management information — daily/class/child/period reports —
  without altering a single attendance record. Read-only analytics
  only; no PDF/Excel export, no Dashboard integration, no charts
  beyond stat cards/tables this phase.
- **Investigation before writing any code** (per the mandated
  "inspect actual source before modifying" step): re-read
  `attendance_repository.rs` (641 lines)/`attendance_service.rs`
  (1046 lines) in full — both already own the complete check-in/
  check-out mutation surface built across Phase 11/11.1. Confirmed
  `child_subscription_repository::find_active_subscription_for_date`
  (Phase 11.1) resolves one child at a time by design — calling it
  once per report row would be exactly the N+1 pattern this phase's
  own spec forbids, so day-type resolution for many rows at once
  needed a different, batched technique (see below). Confirmed
  `child_subscription_repository::OVERVIEW_BASE_QUERY` (Phase 10.6)
  already uses a correlated subquery to resolve "this child's own
  current thing, for every child in one query" — the same technique
  this phase reused for "this attendance row's own date-correct
  subscription, for every row in one query," not a new pattern
  invented here. Confirmed existing indexes
  (`idx_attendance_records_date`/`idx_attendance_records_class_id`,
  migration 0012; `idx_child_subscriptions_child_id`, migration 0009)
  already cover every report query's access pattern — no new index,
  no new migration was needed, confirmed before writing any SQL.
- **Architecture choice**: a dedicated `attendance_report_repository.rs`/
  `attendance_report_service.rs`/`attendance_report_commands.rs` triad,
  not an extension of the existing `attendance_*` files — justified by
  their current size (640+/1040+ lines already) and by the clean
  separation between mutation (Phase 11/11.1's own check-in/check-out
  state machine) and read-only analytics (this phase): neither set of
  files calls into the other. New read-only DTOs
  (`AttendanceSummary`/`AttendanceReportRow`/`ClassAttendanceSummary`/
  `ChildAttendanceSummary`/`PeriodAttendanceOverview`/breakdown rows)
  in a new `models/attendance_report.rs`, deliberately not reusing
  `ChildAttendanceRow` (a mutation-adjacent type from Phase 11) even
  though the shape overlaps — this phase's own spec explicitly asked
  for read-report DTOs to stay separate from mutation DTOs.
- **SQL/aggregation approach**: every count/sum/group-by runs in
  SQLite (`COUNT`, `SUM(CASE WHEN ...)`, `GROUP BY`), never a full
  table fetched into Rust/React to count client-side. Historical
  `day_type` resolution for many attendance rows at once uses one
  correlated subquery (`DAY_TYPE_SUBQUERY`) evaluated per row by
  SQLite itself inside a single query/single IPC call — not one Rust
  -level or IPC round trip per row. Average check-in/check-out time
  (Child report only, per this phase's own "implement only where
  requested" guidance) converts each RFC3339 UTC timestamp to local
  seconds-since-midnight (`strftime(..., 'localtime')`, the same
  local-time convention Phase 11.1's own checkout thresholds already
  established), lets SQL's `AVG` skip `NULL`s automatically, and
  formats the single resulting average back to `"HH:MM"` in Rust —
  never an average of formatted strings.
- **Attendance rate decided after inspecting existing semantics**:
  `(present + late) / total`, because `attendance_service::check_in_time_for_status`
  (Phase 11) already groups `PRESENT`/`LATE` together as "a check-in
  moment happened" versus `ABSENT`/`EXCUSED` as "it did not" — the
  existing code's own grouping was treated as the deciding evidence,
  not a fresh invention. Computed once
  (`attendance_report_repository::compute_attendance_rate`), `0.0`
  when `total == 0`, never duplicated on the frontend.
- **Files created** (backend): `models/attendance_report.rs`,
  `repositories/attendance_report_repository.rs`,
  `services/attendance_report_service.rs`,
  `commands/attendance_report_commands.rs`.
- **Files created** (frontend): `src/features/reports/` — `types/report.ts`;
  `api/reports-api.ts`; `lib/report-format.ts`; hooks
  (`use-attendance-summary`, `use-attendance-report-list`,
  `use-class-attendance-summary`, `use-child-attendance-summary`,
  `use-period-attendance-overview`, `use-child-search`, plus
  duplicated `use-classes-for-selection`/`use-debounced-value`/
  `use-row-photo-previews`); components
  (`attendance-summary-cards`, `attendance-report-table` +
  `-pagination`, `child-search-select`, and the four view components
  `daily-report-view`/`class-report-view`/`child-report-view`/
  `period-report-view`); `pages/reports-page.tsx`.
- **Files modified**: `models/mod.rs`, `repositories/mod.rs`,
  `services/mod.rs`, `commands/mod.rs`, `lib.rs` (5 new
  `invoke_handler!` registrations) — each a one-line-per-module
  registration, same as every prior phase. `src/config/navigation.ts`
  (+1 "Rapports" entry — no existing placeholder was found, confirmed
  by inspection before adding one, unlike most prior phases).
  `src/App.tsx` (+1 `/reports` route).
- **Migrations/indexes**: none. Confirmed sufficient before writing
  any SQL (see "Investigation" above) — this phase's own spec required
  proving a migration necessary before adding one; it was not.
- **Tests added**: 27 (15 repository — summary counts, date-range
  inclusivity, class/child filters, pagination, day-type resolution
  historical-correctness, null check-out handling, class/day-type
  breakdowns, sort-whitelist rejection; 12 service — filter validation,
  invalid-date-range rejection, unknown class/child rejection, current
  -roster/current-class resolution, period breakdown wiring, empty
  -range zero-summary).
- **Verification results**: `cargo check` — clean. `cargo clippy
  --all-targets` — clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code (unchanged, not touched).
  `cargo test` — **551/551 passing** (524 before this phase + 27 new).
  `npx tsc --noEmit` — clean. `npm run build` — succeeds (bundle grew
  proportionally with the new feature, ~1023KB→~1051KB — the same
  pre-existing "no code-splitting" warning category, not a new
  warning). File-modification-time scan confirmed only the files
  listed above were touched — zero Attendance/Subscription/Finance/
  Children/Parents/Employees/Classes business logic was opened for
  editing.
- **Deviations from the original plan**: none of substance. One
  addition beyond the letter of the spec: a `ChildSearchSelect`
  component (search-as-you-type over the existing `listChildren`
  command) was built for the Child report's own child picker — the
  spec said "allow selection/search of a child" without prescribing a
  mechanism, and no existing reusable "pick a child" component existed
  to call into, so a small, self-contained one was added rather than
  inventing a heavier dependency.
- **Next recommended step**: no further feature work is queued. A
  natural next Phase 12 sub-phase is PDF export for these same four
  reports (explicitly deferred this phase) or Dashboard integration
  (also explicitly deferred) — ask the user before assuming either,
  or before starting a different major module (Scheduling/
  Notifications) or a deferred Health Audit item.

## Context Preservation Checkpoint Before Compact (5)

- **Date**: 2026-10-05
- **Trigger**: a documentation/context-preservation-only checkpoint
  requested ahead of an automatic context compaction. No application
  code was read for the purpose of changing it, and none was changed
  — `CLAUDE.md`/`PROJECT_STATUS.md`/`DEVELOPMENT_LOG.md`/
  `AI_PROJECT_CONTEXT.md` were the only files touched this entry.
- **What was verified**: re-read all four memory files end-to-end and
  confirmed they fully preserve, through this point: Phase 11 (Smart
  Attendance System), Phase 11.1 (Subscription Day Type + Smart
  Check-In/Check-Out), Phase 11.2 (Stabilization — the Finance test
  -fragility fix), and Phase 12.1 (Attendance Reports & Analytics
  Foundation). Confirmed the current green baseline is accurately
  stated everywhere as **551/551 tests passing**, `cargo clippy
  --all-targets` clean except the one long-documented, unrelated
  `pdf_service.rs` test-code warning, `npx tsc --noEmit` clean, `npm
  run build` succeeding. Confirmed the `/reports` route, its 4-view
  architecture, and its read-only guarantee are documented in all four
  files, not just one.
- **Correction made**: `CLAUDE.md` rule 6 (performance target) said
  "mechanical HDD" with no capacity; the user supplied the missing
  detail ("500 GB") this entry, so rule 6 now reads "500 GB mechanical
  HDD" — the target hardware itself has not changed, this is a
  completeness fix to an already-correct rule, not a new constraint.
  No other staleness or inconsistency was found across the four files
  for Phases 11 through 12.1.
- **New planning information recorded (not implemented)**: the user
  confirmed **Phase 12.2 — Subscription & Payment Reports** as the
  agreed next phase, and supplied its full required filter list
  (date presets: Aujourd'hui/Hier/Date exacte sélectionnée/Semaine en
  cours/Semaine précédente/Semaine sélectionnée/Mois en cours/Mois
  précédent/Mois sélectionné/Période personnalisée; plus Classe,
  Formule d'abonnement, Type de journée, Statut de paiement, Méthode
  de paiement, and an optional child filter) and its binding
  constraints: read-only, computed from each `financial_transactions`
  row's own `entry_date` (never an unrelated date), must never
  double-count a payment within one summary, and that both charts and
  financial expense/profit/balance analytics are explicitly deferred
  to a later Phase 12.3 — Phase 12.2 covers subscription/payment
  reporting only. Recorded in full in `PROJECT_STATUS.md`'s new
  "Planned — Phase 12.2" section, explicitly labeled as **not yet
  started** — no repository/service/command file for it exists on
  disk as of this entry, and this checkpoint created none.
- **Files touched this entry**: `CLAUDE.md` (rule 6 only),
  `PROJECT_STATUS.md` (new "Planned — Phase 12.2" section, "Next
  recommended step" updated), `DEVELOPMENT_LOG.md` (this entry),
  `AI_PROJECT_CONTEXT.md` (refreshed to reference the Phase 12.2 plan
  — see its own "Last re-derived" header). No `src/` or `src-tauri/src/`
  file was opened for editing.
- **Next recommended step**: implement Phase 12.2 — Subscription &
  Payment Reports per the specification now recorded in
  `PROJECT_STATUS.md`'s "Planned — Phase 12.2" section, once the user
  explicitly asks to begin it — `CLAUDE.md` rule 14 still applies;
  recording a plan is not the same as authorization to start building
  it.

## Phase 12.2 — Subscription & Payment Reports

- **Date**: 2026-10-05
- **Phase / Step**: Phase 12.2
- **Description**: extends the Phase 12.1 Reports module (`/reports`)
  with two new read-only report sections — **Abonnements** and
  **Paiements** — over the existing `child_subscriptions`/
  `financial_transactions` data, explicitly authorized by the user
  after the prior checkpoint recorded it as a plan only.
- **Prompt used**: the user's full "PHASE 12.2 — Subscription &
  Payment Reports" specification (2026-10-05): mandatory context
  restoration from source code first; a critical domain rule to never
  merge Subscription status/Payment status/Financial transaction
  type/Subscription Plan day_type; extend the existing Reports module
  rather than create a second one; the exhaustive 10-preset date-filter
  list plus Classe/Formule d'abonnement/Type de journée/Statut de
  paiement/Mode de paiement/Enfant business filters, all combinable
  and database-side; an explicit payment-accounting rule to inspect
  how expected price/paid amount/repeated/partial payments work before
  implementing totals and never double-count; class resolution
  guidance (use the most historically correct data available, document
  the limitation otherwise); day type resolved strictly via Child
  Subscription → Subscription Plan → day_type; payment reports scoped
  by transaction/entry date, never subscription start/end date; no
  charts, no new chart library (deferred to Phase 12.3); prefer zero
  new migrations/indexes; 24 required test scenarios; a strict
  regression-protection list; a mandatory 4-file documentation update;
  and a required 22-section final report.
- **Architecture decision**: one shared backend triad
  (`models/subscription_payment_report.rs`,
  `repositories/subscription_payment_report_repository.rs`,
  `services/subscription_payment_report_service.rs`,
  `commands/subscription_payment_report_commands.rs`) covering both
  reports — chosen over two separate triads after checking existing
  file sizes (`financial_transaction_repository.rs` 815 lines,
  `financial_transaction_service.rs` 643 lines) and the substantial
  filter-building logic genuinely shared between the two reports,
  mirroring Phase 12.1's own single `attendance_report_*` triad
  covering 4 distinct views.
- **Key design: two deliberately separate aggregate kinds.**
  Subscription-level totals (`SubscriptionReportSummary`:
  `total_expected_amount`/`total_paid_amount`/`total_remaining_amount`,
  `paid_count`/`partial_count`/`unpaid_count`) are a **current-state
  snapshot** of `child_subscriptions`, never bound to the selected
  period. Transaction-level totals (`PaymentReportSummary`'s
  `transaction_count`/`total_collected`, and every `PaymentReportRow`)
  are genuinely **period-bound**, scoped by
  `financial_transactions.entry_date`, each row counted exactly once.
  `PaymentReportSummary` combines both halves: the subscription-level
  half uses the request's business filters but never its date range;
  the transaction-level half uses the same business filters plus the
  date range and payment method. Proven correct by a dedicated test,
  `multiple_partial_payments_for_the_same_subscription_are_not_double_counted`
  (1 subscription counted once at the subscription level; its 2
  separate payments counted twice at the transaction level).
- **Safe-join design**: `financial_transactions` joins to
  `child_subscriptions` as
  `JOIN child_subscriptions cs ON cs.id = ft.source_id AND
  ft.source_type = 'CHILD_SUBSCRIPTION'` — the source-type condition
  lives inside the `JOIN ... ON` itself, not a separate `WHERE`, so a
  transaction of any other source type can never spuriously join to
  an unrelated `child_subscriptions` row sharing the same `source_id`.
  Proven by `list_payment_report_only_includes_child_subscription_transactions`
  (a raw-SQL-inserted `OTHER`-source-type transaction is confirmed
  excluded).
- **Class resolution limitation, disclosed not hidden**: inspection of
  `models/child_subscription.rs` confirmed `child_subscriptions` has
  **no `class_id` column at all** (unlike `attendance_records`, which
  has one per migration 0012) — there is no historical class snapshot
  for subscriptions/payments. Both new reports' class filter/display
  therefore always use the child's **current** `children.class_id`,
  documented in the model file's own top-of-file doc comment and
  carried into `CLAUDE.md` rule 103.
- **Day type resolution**: strictly via `child_subscriptions.subscription_id`
  → `subscription_plans.day_type`, joined directly in
  `SUBSCRIPTION_BASE_QUERY`/`PAYMENT_BASE_QUERY` — never read from
  `children`, never inferred from attendance.
- **Shared period-preset resolver**: new
  `src/features/reports/lib/period-presets.ts`
  (`resolvePeriodPreset`), covering all 10 required presets with a
  Monday→Sunday week convention, returning `null` when a required
  accompanying value is missing. Deliberately kept separate from
  Phase 12.1's own `report-format.ts` preset logic — Attendance
  reports were not touched to make room for this.
- **Database impact**: zero new tables, zero new migration, zero new
  index. Existing `idx_child_subscriptions_child_id`/
  `idx_child_subscriptions_subscription_id` (migration 0009) and
  `idx_financial_transactions_entry_date`/`idx_financial_transactions_source`
  (migration 0011) were inspected and confirmed sufficient for this
  project's realistic data volume — documented in the repository
  file's own comments.
- **Frontend**: `reports-page.tsx` restructured from a flat 4-button
  attendance-only toggle into a two-level structure — an outer
  Présence/Abonnements/Paiements section toggle, with the entire
  original Phase 12.1 attendance toggle nested unchanged under
  Présence. New `SubscriptionReportView`/`PaymentReportView`
  components (filter bar + summary cards + paginated table), reusing
  `PaymentStatusBadge` (finance feature), `DAY_TYPE_LABELS`/
  `PAYMENT_METHOD_LABELS`, `ChildSearchSelect` and
  `AttendanceReportPagination` (both already in the `reports` feature
  folder from Phase 12.1) — no UI primitive duplicated that already
  existed and fit.
- **Bug fixed during implementation**: a JSDoc comment in
  `reports-page.tsx` used Markdown-style `**Abonnements**/**Paiements**`,
  whose `*` + `*` + `/` sequence is a literal TypeScript block-comment
  terminator (`*/`), prematurely closing the comment and producing a
  cascade of ~30 `tsc` syntax errors. Fixed by rewording to
  "**Abonnements** and **Paiements**" (inserting a word so no `**` is
  immediately followed by `/`). Lesson: any JSDoc using `**bold**` for
  two terms separated only by `/` risks this; insert a separator word.
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code (unchanged). `cargo
  test` — **578/578 passing** (551 before this phase + 27 new: 16
  repository, 11 service). `npx tsc --noEmit` clean. `npm run build`
  succeeds (same pre-existing bundle-size advisory category, not a
  new warning). File-modification-time scan confirmed only the new
  `subscription_payment_report_*` backend/frontend files, the 4
  `mod.rs`/`lib.rs` registration lines, and `reports-page.tsx` were
  touched — zero Attendance/Subscription/Finance/Children/Parents/
  Employees/Classes business logic was opened for editing.
- **Deviations from the original plan**: none of substance. A small,
  reusable `useSubscriptionPlansForSelection` hook (mirroring
  `useClassesForSelection`'s exact pattern) was added for the plan
  filter dropdown — the spec required a plan filter without
  prescribing the hook shape, and no existing "list plans for a
  dropdown" hook existed in the `reports` feature to reuse.
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase.
- **Next recommended step**: Phase 12.3 (charts + financial
  expense/profit/balance analytics over the same Reports module),
  explicitly deferred by both 12.1 and 12.2 — not yet agreed or
  started. `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 12.3 — Financial Analytics + Lightweight Charts

- **Date**: 2026-10-06
- **Phase / Step**: Phase 12.3
- **Description**: extends the Reports module (`/reports`) with a
  fourth section, **Finances** — a period-bound revenue/expense
  summary, a financial trend chart, two revenue-composition charts,
  and a paginated detail table, built entirely on the existing
  `financial_transactions` ledger (zero new tables, zero migration).
- **Prompt used**: the user's full "PHASE 12.3 — Financial Analytics +
  Lightweight Charts" specification (2026-10-06): mandatory context
  restoration from source code first (financial_transaction
  model/repository/service, Phase 12.1/12.2 report architecture,
  current npm dependencies/bundle size, existing indexes); a primary
  business objective (recettes/dépenses/solde, trend over time,
  breakdowns by class/plan/day type/payment method); read-only;
  extend the existing Reports module (no second analytics app);
  inspect the actual transaction model for sign/amount conventions
  before computing totals; reuse Phase 12.2's period selector; support
  class/plan/day type/payment method/child filters only where
  semantically valid; 1–3 lightweight charts maximum, no 3D, no
  animation, no per-point IPC calls, SQLite-side aggregation only;
  choose a chart library only if none exists, document bundle impact;
  prefer zero new migrations/indexes; 26 required test scenarios; a
  strict regression-protection list; a mandatory 4-file documentation
  update; and a required 24-section final report.
- **Accounting rule, confirmed by reading the model first**:
  `financial_transactions.amount` is always stored positive (`CHECK
  (amount > 0)`, migration 0011); `type` (`REVENUE`/`EXPENSE`) is the
  only sign-like dimension. `net_balance = total_revenue -
  total_expenses` is therefore the one correct formula — never negate
  an expense amount before summing (that would double-count the sign).
- **Scope decision, explicitly deviating from Phase 12.2's own join
  shape**: this report's `LEFT JOIN`s into `child_subscriptions`/
  `children`/`subscription_plans`/`classes` (never an inner join,
  unlike Phase 12.2's `PAYMENT_BASE_QUERY`) — because this report must
  include **every** transaction (an `EMPLOYEE_PAYMENT`/`OTHER` expense
  too), not only `CHILD_SUBSCRIPTION`-sourced ones. A class/plan/
  day_type/child filter still only ever matches a
  `CHILD_SUBSCRIPTION`-sourced row, structurally — every other source
  type joins to `NULL` on those columns, naturally excluded the moment
  such a filter is active, with no special-casing in application code.
- **Architecture**: one new backend triad
  (`models/financial_report.rs`, `repositories/financial_report_repository.rs`,
  `services/financial_report_service.rs`,
  `commands/financial_report_commands.rs`), mirroring Phase 12.1/12.2's
  own "read-only analytics stay in separate files from the
  mutation-owning module" pattern — `financial_transaction_repository.rs`/
  `_service.rs`/`_commands.rs` were not touched.
- **Trend chart aggregation**: `get_financial_trend` picks the bucket
  size from the requested range's span (≤31 days → daily, ≤112 days →
  weekly, otherwise → monthly — `financial_report_service::choose_trend_granularity`),
  then fills every bucket in range with a real, zero-safe row via a
  `WITH RECURSIVE` date/week/month series generated inside SQLite,
  `LEFT JOIN`ed against one pre-filtered `matched` CTE — one query per
  chart, zero N+1, zero per-point IPC calls. Weeks use the project's
  own Monday→Sunday convention (the same day-of-week arithmetic
  `period-presets.ts::weekRangeContaining` already uses in JS, mirrored
  here in SQL); months use SQLite's own `'start of month'` modifier.
- **Chart library decision**: inspected `package.json` first — no
  chart library existed. Chose `chart.js` + `react-chartjs-2` (2 new
  production dependencies) over Recharts/visx: canvas-based rendering
  repaints more cheaply than an SVG-DOM alternative on the target
  i3/4GB/mechanical-HDD hardware, and only the controllers/elements
  this report's line+bar charts actually use are registered
  (`chart-setup.ts`'s own `Chart.register(...)`, never
  `...registerables`). Animation disabled project-wide
  (`BASE_CHART_OPTIONS.animation = false`). `npm audit` flagged 11
  pre-existing advisories, all confirmed to live entirely in the
  `shadcn` CLI devDependency tree (`ts-morph`/`fast-glob`/`braces`/
  etc.) — neither new dependency introduces any of them (`chart.js`
  has exactly one dependency of its own, `@kurkle/color`;
  `react-chartjs-2` has none).
- **Charts implemented (3, the maximum allowed)**: "Évolution
  financière" (line, Recettes/Dépenses), "Répartition des recettes par
  mode de paiement" and "Recettes par classe" (both a horizontal bar
  chart, revenue-only, sharing one generic `RevenueCompositionChart`
  component rather than two near-duplicate chart definitions).
- **Database impact**: zero new tables, zero new migration, zero new
  index. Existing `idx_financial_transactions_entry_date`/
  `idx_financial_transactions_type`/`idx_financial_transactions_source`/
  `idx_financial_transactions_category_id` (migration 0011) inspected
  and confirmed sufficient.
- **Files created**: `src-tauri/src/models/financial_report.rs`,
  `repositories/financial_report_repository.rs`,
  `services/financial_report_service.rs`,
  `commands/financial_report_commands.rs`; frontend
  `src/features/reports/{types,api}/financial-report*.ts(x)`,
  `lib/chart-setup.ts`, `lib/financial-report-format.ts`, 5 hooks
  (`use-financial-report-summary`, `use-financial-report-list`,
  `use-financial-trend`, `use-revenue-by-payment-method`,
  `use-revenue-by-class`), and 5 components
  (`financial-report-summary-cards`, `financial-report-table`,
  `financial-trend-chart`, `revenue-composition-chart`,
  `financial-report-view`).
- **Files modified**: the 4 `mod.rs` registration files, `lib.rs` (5
  `invoke_handler!` lines), `reports-page.tsx` (new "Finances" section
  toggle, Présence/Abonnements/Paiements untouched), `package.json`/
  `package-lock.json` (the 2 new dependencies).
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code (unchanged). `cargo
  test` — **610/610 passing** (578 before this phase + 32 new: 18
  repository, 14 service). `npx tsc --noEmit` clean. `npm run build`
  succeeds — raw JS 1,076.14 kB → 1,263.61 kB, gzip 297.15 kB → 361.02
  kB (the chart library's own cost; same pre-existing "no
  code-splitting" warning category, not a new warning). File
  -modification-time scan confirmed only the new `financial_report_*`
  backend/frontend files, the 5 registration lines, `reports-page.tsx`,
  and `package.json`/`package-lock.json` were touched — zero
  Attendance/Subscription/Finance-mutation/Children/Parents/Employees/
  Classes/Phase-12.1/Phase-12.2 file was opened for editing.
- **Deviations from the original plan**: none of substance. A
  `category_id` filter exists on the backend/API (the spec listed
  "transaction type/category if already present") but was not given a
  frontend selector, to keep the filter bar from growing past 7
  controls on a 1366×768 viewport — a deliberate, documented UI-density
  tradeoff, not a missing capability; the existing
  `/finance/transactions` page already offers a category filter.
- **Known limitations**: no category filter UI in the Finances report
  (see above). Composition charts are revenue-only (an expense has no
  meaningful "collection method"/"class" in this project's domain).
  Forecasting, budgeting, and category-level profit/balance analytics
  remain out of scope, per this phase's own explicit boundary.
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase.
- **Next recommended step**: no further Reports sub-phase is queued.
  The standing menu remains: a deferred Health Audit item (route-based
  code splitting, `toErrorMessage` deduplication) or a different major
  module (Scheduling/Notifications) — `CLAUDE.md` rule 14 still
  applies, ask before assuming.

## Phase 13.1 — Weekly Class Scheduling Foundation

- **Date**: 2026-10-06
- **Phase / Step**: Phase 13.1
- **Description**: a new, independent **Planning** module (`/planning`)
  — a lightweight weekly activity scheduler for classes (class,
  activity, date, start/end time, a mandatory responsible employee, an
  optional note), built on one new table (`schedule_entries`,
  migration 0014). No existing table or module's business logic was
  touched.
- **Prompt used**: the user's full "PHASE 13.1 — Weekly Class
  Scheduling Foundation" specification (2026-10-06): mandatory context
  restoration from source code first (Classes/Employees/Attendance/
  Reports/navigation/existing form-dialog patterns/time handling/index
  conventions); a hard performance requirement prohibiting heavy
  calendar/drag-and-drop/timeline frameworks unless an equivalent
  lightweight dependency already existed; scope limited to create/
  edit/delete/view-selected-week/class-filter/employee-filter/basic
  -conflict-detection, explicitly excluding a recurring-schedule
  engine, drag-and-drop, monthly/yearly calendars, notifications, and
  attendance automation; store actual dates, not recurring weekdays;
  Monday→Sunday as the one canonical week convention; one forward
  -only migration; strict `commands → services → repositories →
  database` layering; a specific conflict rule (overlap on the same
  date AND same class or same employee, adjacent slots allowed) with
  two named French-facing error messages; 24 required test scenarios;
  a strict regression-protection list; a mandatory 4-file
  documentation update; and a required 21-section final report.
- **Context restoration findings** (confirmed by direct inspection,
  not assumed): no existing table/model anywhere in this project
  stores a user-entered time-of-day value — `attendance_records.check_in_time`/
  `check_out_time` are RFC3339 timestamps recorded automatically, not
  picked by a user. This phase is therefore the first to need a
  validated `HH:MM` parser (`schedule_entry_service::parse_time_hhmm`,
  cloning `parse_iso_date`'s own hand-rolled validation style) and the
  first time-of-day picker component (`FrenchTimeSelect`, cloning
  `FrenchDateSelect`'s own "N plain `<Select>`s, no calendar/clock
  -widget dependency" architecture).
- **Business decision, reasoned from the spec's own wording (not
  assumed)**: `employee_id` was made mandatory (`NOT NULL`), not
  nullable — the Primary Business Objective section lists "classe /
  activité / date / heure de début / heure de fin / responsable" with
  no "optional" qualifier, contrasting with the one field that *is*
  explicitly called "optional note." Confirmed consistent with the
  required test scenarios (#15/#16, which only make sense if an
  employee is always assigned).
- **Business decision**: the responsible employee is **not**
  restricted to `employee_type = TEACHER` (unlike `classes.teacher_id`)
  — any currently-`ACTIVE` employee may be assigned, per the spec's
  own "do not introduce employee role assumptions unless existing
  domain supports them" instruction for the employee filter.
- **Conflict detection design**: one repository query
  (`find_conflicting_entries`) finds every existing entry overlapping
  a candidate `[start_time, end_time)` on the same `schedule_date`
  where either `class_id` or `employee_id` matches; the service layer
  (`check_for_conflicts`) inspects which dimension(s) matched to
  return one of two specific, consistently-worded
  `AppError::Validation` messages (`CLASS_CONFLICT_MESSAGE`/
  `EMPLOYEE_CONFLICT_MESSAGE`, English internally per rule 5), which
  the frontend (`toScheduleErrorMessage`) maps to the exact French
  text this phase's own spec named ("Conflit d'horaire pour cette
  classe." / "Cet employé est déjà affecté à une autre activité sur ce
  créneau."). The standard half-open-interval overlap test
  (`existing.start < new.end AND existing.end > new.start`) allows
  adjacent slots by construction — proven by dedicated tests at both
  the repository and service layers, for both the same-class and
  same-employee dimensions.
- **Database**: migration 0014 — `schedule_entries` (`class_id`/
  `employee_id` both `NOT NULL` FKs, no `ON DELETE` clause, same
  choice `classes.teacher_id` already made), 3 new indexes
  (`idx_schedule_entries_date`/`_class_id`/`_employee_id`), each
  justified by a specific query this module runs. No existing
  migration edited.
- **Backend architecture**: one new triad
  (`models/schedule_entry.rs`, `repositories/schedule_entry_repository.rs`,
  `services/schedule_entry_service.rs`,
  `commands/schedule_entry_commands.rs`), 4 commands — a dedicated
  "get one entry" command was deliberately omitted (smallest clean
  API; the Edit dialog reuses the already-loaded weekly-list row, so
  it would have had no caller).
- **Frontend**: new `src/features/scheduling/` slice (types/api/
  schemas/lib/hooks/components/pages). `ScheduleEntryFormDialog` uses
  React Hook Form + Zod (rule 48), the same `Controller`-wired
  `Select`/`FrenchDateSelect` pattern `ClassForm` already established,
  packaged in a `Dialog` the way `MarkAttendanceDialog` already does
  for a smaller form. `WeeklyScheduleGrid` is a plain responsive CSS
  grid (`grid-cols-1` → `sm:grid-cols-2` → `lg:grid-cols-7`) — no new
  dependency, no calendar/timeline library. `navigation.ts` gained one
  new "Planning" → `/planning` entry (confirmed no pre-existing
  placeholder for it before adding one, unlike several earlier
  phases' own "carved out of an existing placeholder" precedent).
- **Files created**: `src-tauri/src/database/migrations/0014_create_schedule_entries.sql`,
  `models/schedule_entry.rs`, `repositories/schedule_entry_repository.rs`,
  `services/schedule_entry_service.rs`,
  `commands/schedule_entry_commands.rs`; frontend
  `src/features/scheduling/{types,api,schemas,lib}/schedule*.ts`, 6
  hooks, 7 components (including `french-time-select.tsx`,
  `weekly-schedule-grid.tsx`, `week-navigator.tsx`), and
  `pages/planning-page.tsx`.
- **Files modified**: the 4 `mod.rs` registration files,
  `database/migrations.rs` (+1 entry), `lib.rs` (+4
  `invoke_handler!` lines), `src/config/navigation.ts` (+1 entry),
  `src/App.tsx` (+1 route, +1 filter-exclusion entry).
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code (unchanged). `cargo
  test` — **644/644 passing** (610 before this phase + 34 new: 13
  repository, 21 service — covering all 24 required scenarios,
  several doubled across both layers). `npx tsc --noEmit` clean. `npm
  run build` succeeds (bundle grew proportionally with the new feature
  code only — zero new dependency was added this phase). File
  -modification-time scan confirmed only the new scheduling
  backend/frontend files, the 4 `mod.rs`/`migrations.rs`/`lib.rs`
  registrations, and `navigation.ts`/`App.tsx` were touched — zero
  Children/Parents/Employees/Classes/Subscriptions/Finance/Attendance/
  Reports/Charts file was opened for editing.
- **Deviations from the original plan**: none of substance.
- **Known limitations**: no historical name snapshot — a class/
  employee rename later changes a past schedule entry's displayed
  name too (same disclosed limitation Phase 12.2 already accepted for
  `child_subscriptions`). No recurring-schedule engine, no drag-and
  -drop, no monthly/yearly calendar, no notifications, no attendance
  automation from the schedule — all explicitly out of scope this
  phase.
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase.
- **Next recommended step**: no further Scheduling sub-phase is
  queued. The standing menu remains: a deferred Health Audit item
  (route-based code splitting, `toErrorMessage` deduplication) or a
  different major module (Notifications) — `CLAUDE.md` rule 14 still
  applies, ask before assuming.

## Phase 13.1 Follow-up — Planning Week Convention Changed to Sunday→Saturday

- **Date**: 2026-10-06
- **Phase / Step**: Phase 13.1 follow-up (targeted change, same phase)
- **Description**: changed Planning's week convention from
  Monday→Sunday to Sunday→Saturday, at the user's explicit request —
  a Planning-specific scheduling-calendar behavior change, deliberately
  not applied to Reports.
- **Prompt used**: "Change the Planning week convention from
  Monday→Sunday to Sunday→Saturday... Reports currently use
  Monday→Sunday according to prior project rules. Do not silently
  change Reports in this task. This task is Planning-specific unless
  source inspection proves a shared helper is used and must be split
  safely." — plus a list of exact weekday-display-order and
  navigation requirements, a test-coverage list, and a mandatory
  4-file documentation update (since this is a permanent scheduling
  rule).
- **Context restoration finding**: confirmed by direct inspection that
  `src/features/scheduling/lib/schedule-format.ts` was already a
  from-scratch duplicate of `reports/lib/period-presets.ts` (not a
  shared import — documented in its own top-of-file comment since
  Phase 13.1's original implementation), and that the backend
  (`schedule_entry_repository.rs`/`_service.rs`) has no day-of-week
  concept at all — it only ever filters a generic `[date_from,
  date_to]` range supplied by the frontend. This meant the entire
  change could be made inside the Planning feature folder alone, with
  zero risk to Reports and zero backend logic change.
- **Change**: `schedule-format.ts::weekRangeContaining` rewritten from
  a Monday-start formula (remapping `getDay()`'s `0` for Sunday to `6`)
  to a Sunday-start formula (`getDay()` already returns `0` for
  Sunday, i.e. already "days since Sunday" with no remapping needed).
  `WEEKDAY_LABELS_FR` reordered from `["Lundi", ..., "Dimanche"]` to
  `["Dimanche", "Lundi", ..., "Samedi"]` to match. `shiftWeek`/
  `datesInRange` needed no change — both are already day-of-week
  -agnostic (`shiftWeek` just adds/subtracts 7 days; `datesInRange`
  just walks `date_from` to `date_to` inclusive), so they automatically
  produce a correct Sunday→Saturday sequence once `weekRangeContaining`
  returns one. Doc comments in `week-navigator.tsx` and
  `weekly-schedule-grid.tsx` (the only two consumers) updated to match.
- **Verification of the pure week-arithmetic functions**: this project
  has no frontend test runner (confirmed: no `vitest`/`jest` dependency
  in `package.json`, no existing `*.test.ts`/`*.spec.ts` file anywhere
  in `src/`) and adding one was explicitly out of scope ("do not add
  dependencies"). Verified instead by running the exact same algorithm
  (copied verbatim from the real file) in a throwaway Node script
  against concrete anchor dates:
  ```
  Wed 2026-10-07 -> { date_from: '2026-10-04', date_to: '2026-10-10' }
  Sun 2026-10-04 -> { date_from: '2026-10-04', date_to: '2026-10-10' }
  Sat 2026-10-10 -> { date_from: '2026-10-04', date_to: '2026-10-10' }
  previous -> { date_from: '2026-09-27', date_to: '2026-10-03' }
  next -> { date_from: '2026-10-11', date_to: '2026-10-17' }
  datesInRange(current) -> 7 dates, 2026-10-04 .. 2026-10-10
  ```
  This proves: the week starts on Sunday and ends on Saturday;
  anchoring on the Sunday itself, the Saturday itself, or any mid-week
  day all resolve to the identical week (both boundary days are
  included in "the current week"); Previous/Next navigation shifts by
  exactly 7 days and lands on the correct adjacent Sunday→Saturday
  range; the range always enumerates exactly 7 dates. No permanent
  test file was added for this — the script was discarded after use;
  this log entry is the durable record of what was checked and how.
- **Backend test additions** (the one layer that *is* covered by
  `cargo test`): `schedule_entry_repository.rs` gained 2 new tests —
  `list_schedule_entries_includes_both_the_sunday_and_saturday_boundaries`
  (both boundary days of an explicit Sunday→Saturday range are
  returned) and
  `list_schedule_entries_previous_and_next_week_navigation_lands_on_adjacent_ranges`
  (simulates the ±7-day shift at the data layer: previous/current/next
  week ranges each return only their own entry, nothing bleeding
  across a boundary). The existing
  `list_schedule_entries_only_returns_the_selected_week` test was
  renamed to `list_schedule_entries_only_returns_the_selected_sunday_to_saturday_week`
  and its date window changed to a real Sunday→Saturday range (it was
  previously a Monday→Sunday example window — convention-agnostic
  behavior, but misleadingly labeled once Planning's own convention
  changed). No business-logic change to the repository itself — it
  was already, and remains, agnostic to which weekday a range starts
  on; these tests exercise the exact shape of range Planning now sends.
- **Files modified**: `src/features/scheduling/lib/schedule-format.ts`,
  `src/features/scheduling/components/week-navigator.tsx`,
  `src/features/scheduling/components/weekly-schedule-grid.tsx`,
  `src-tauri/src/repositories/schedule_entry_repository.rs` (tests
  only). No other file touched — confirmed by a file-modification
  -time scan immediately before documentation.
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code. `cargo test` —
  **646/646 passing** (644 before this change + 2 new). `npx tsc
  --noEmit` clean. `npm run build` succeeds (bundle size essentially
  unchanged — a label-text/formula change only, no new code of any
  real size).
- **Regression check**: Reports (`reports/lib/period-presets.ts`,
  `CLAUDE.md` rule 105) was read but not modified — confirmed still
  Monday→Sunday, unaffected. Attendance, Finance, Payments were not
  touched at all (they never shared this helper to begin with).
  Conflict detection and the Classe/Employé filters are backend-side
  and date-range-shape-agnostic — unaffected by which weekday a range
  starts on.
- **Known limitations**: unchanged from the original Phase 13.1 entry
  — see that entry above. The one new, disclosed limitation this
  change itself introduces: the Sunday→Saturday boundary arithmetic
  has no automated regression test (see the verification note above);
  a future change to `schedule-format.ts` should be re-verified the
  same way (or a frontend test runner should be introduced as its own
  explicit, separate decision) rather than assumed safe by inspection
  alone.
- **Next recommended step**: unchanged — no further Scheduling
  sub-phase is queued.

## Phase 14.1 — In-App Notifications Foundation

- **Date**: 2026-10-06
- **Phase / Step**: Phase 14.1
- **Description**: a new, independent **Notifications** module
  (`/notifications`) — a lightweight in-app notification center with
  read/unread state, severity, dismissal, a header bell with a live
  unread-count badge, and an explicit-refresh generator producing two
  of the suggested three initial alert types (subscription expiring/
  expired; outstanding payment). One new table (`notifications`,
  migration 0015). No existing table's schema or business logic
  touched.
- **Prompt used**: the user's full "PHASE 14.1 — In-App Notifications
  Foundation" specification (2026-10-06): mandatory context
  restoration from source code first (navigation/app shell/Classes/
  Children/Employees/Subscriptions/Payments/Finance/Attendance/
  Reports/Planning/date helpers/status badges/migrations/indexes);
  verify the actual current baseline rather than assuming stale
  counts; a persistent, SQLite-backed notification model distinguishing
  definition/instance/read-state, explicitly never duplicating rows on
  refresh; a hard performance requirement prohibiting background
  polling, websockets, cloud push, and any resident worker loop —
  refresh only at controlled moments (page open, manual action); a
  typed notification-type and severity model; a minimal initial
  producer set (subscription expiring/expired, optionally payment);
  explicit exclusion of Planning reminders and attendance anomaly
  detection this phase; 20 required test scenarios; a strict
  regression-protection list; a mandatory 4-file documentation update;
  and a required 25-section final report.
- **Baseline verification**: ran `cargo test` before touching
  anything, per the prompt's own explicit "verify the current actual
  baseline rather than assuming stale test counts" instruction —
  confirmed **646/646 passing** (the count left by the prior
  session's Planning week-convention follow-up), not the `644/644`
  the phase brief's own "current verified baseline" section
  mentioned — the brief's number was already one step stale, caught
  before writing any code.
- **Context restoration findings** (confirmed by direct inspection,
  not assumed): zero notification-related table, model, component, or
  route existed anywhere in the codebase. The canonical "near expiry"
  window is `NEAR_EXPIRY_DAYS = 5`, already established by
  `subscription-format.ts`/duplicated into
  `child_subscription_repository::SubscriptionOverviewStatusFilter::ExpiringSoon`'s
  own SQL — reused exactly, not reinvented, for the new generator.
  `child_subscriptions.remaining_amount`/`payment_status` are stored
  columns kept in sync by Phase 10.7's own
  `record_subscription_payment` — reused directly, no second payment
  formula. No "relative time" (`"il y a 2 heures"`) helper existed in
  the frontend anywhere — built fresh for this phase
  (`notification-format.ts::formatRelativeTimeFr`).
- **Data model**: `notifications` — `notification_type`
  (`SUBSCRIPTION`/`PAYMENT`/`ATTENDANCE`/`PLANNING`/`SYSTEM`, a closed
  enum even though only 2 of the 5 produce alerts yet — so a future
  producer never needs a schema change just to add a category that
  was always a known one), `severity` (`INFO`/`WARNING`/`CRITICAL`),
  `title`/`message` (generated in French at creation time — the same
  precedent `financial_transactions.notes`'s own auto-generated French
  text already set, since rule 4's "all visible text is French"
  applies to generated display content, not only JSX), `entity_type`/
  `entity_id` (polymorphic, `CHILD` only today, no FK — same reasoning
  `financial_transactions.source_id` already established),
  `unique_key` (`UNIQUE` index — the idempotency mechanism), `is_read`/
  `read_at` and `dismissed_at` (two independent, durable states).
- **Idempotency design**: every producer's `unique_key` is
  entity-scoped (`"subscription_expiring:<child_subscription_id>"`,
  never date-scoped) — a deliberate choice over the phase brief's own
  illustrative `"...:<date>"` example, since a date-scoped key would
  create one near-identical row per day a condition persists, which
  is notification spam, not idempotency. `insert_notification_if_absent`
  uses `INSERT ... ON CONFLICT(unique_key) DO NOTHING`, a database
  -level guarantee rather than an application-level "check then
  insert" race. `refresh_notifications` additionally auto-dismisses
  any existing, non-dismissed alert whose entity no longer appears in
  its producer's current candidate set (renewed, paid, or no longer
  in the expiry window) — proven by a dedicated test
  (`refresh_auto_dismisses_a_resolved_payment_alert`).
- **"Still relevant" subtlety resolved by inspection**: an "already
  expired" subscription alert could not simply mean "any `ACTIVE`-
  status row with a past `end_date`" — a renewed child's *old*,
  superseded subscription row keeps that exact shape forever (rule:
  "a renewal always inserts a new row, never overwrites the old
  one"). Scoped every producer to the child's **current** subscription
  only, via the same "most recently started" resolution
  `child_subscription_repository::get_current_child_subscription`
  already uses — batched across all children in one query via a
  correlated subquery (`CURRENT_SUBSCRIPTION_BASE_QUERY`), never one
  IPC/query per child. Proven by a dedicated test
  (`find_subscriptions_expired_only_matches_the_current_subscription`).
- **Backend architecture**: one new triad
  (`models/notification.rs`, `repositories/notification_repository.rs`,
  `services/notification_service.rs`,
  `commands/notification_commands.rs`), 6 commands. The generator's
  own candidate queries (reading `children`/`child_subscriptions`)
  live inside the repository file, the same "a repository may read
  another module's tables for its own derived, read-only concern"
  precedent `subscription_payment_report_repository.rs`/
  `attendance_report_repository.rs` already established.
- **Frontend**: new `src/features/notifications/` slice. A small,
  dependency-free `window` `CustomEvent` signal
  (`lib/notification-events.ts`) keeps the header bell's unread badge
  in sync with actions taken on the Notifications page — the badge
  lives in the persistent app shell while the actions that change its
  count happen on a page, and this project has no global state
  library (rule: "No React Query or any data-fetching library"); a
  plain browser event was the lightest mechanism that needed no new
  dependency. `app-header.tsx` gained a `NotificationBell` (Bell icon
  + count `Badge`, linking to `/notifications`). `navigation.ts`/
  `App.tsx` gained one new entry/route each.
- **Files created**: `src-tauri/src/database/migrations/0015_create_notifications.sql`,
  `models/notification.rs`, `repositories/notification_repository.rs`,
  `services/notification_service.rs`,
  `commands/notification_commands.rs`; frontend
  `src/features/notifications/{types,api,lib}/notification*.ts`, 6
  hooks, 5 components, `pages/notifications-page.tsx`.
- **Files modified**: the 4 `mod.rs` registration files,
  `database/migrations.rs` (+1 entry), `lib.rs` (+6
  `invoke_handler!` lines), `src/config/navigation.ts` (+1 entry),
  `src/App.tsx` (+1 route, +1 filter-exclusion entry),
  `src/components/layout/app-header.tsx` (+1 `NotificationBell`).
- **Bugs fixed during implementation**: two repository test
  assertions assumed `list_notifications`'s own newest-first sort
  order would place the *first*-inserted row at index 0 — it
  actually places the *most recently inserted* row there
  (`created_at DESC, id DESC`); fixed by correcting each assertion's
  expected index, not the sort order itself (the sort order was
  correct per spec). Four service-layer generator tests initially
  asserted `refresh_notifications.created == 1` for a subscription
  that was *also*, correctly, unpaid — triggering a second, entirely
  legitimate payment-overdue alert the test hadn't isolated against;
  fixed by removing the unrelated `amount_paid` from those four test
  fixtures rather than weakening the assertion.
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code. `cargo test` —
  **674/674 passing** (646 before this phase + 28 new: 18 repository,
  10 service). `npx tsc --noEmit` clean. `npm run build` succeeds —
  raw JS 1,281.50 kB → 1,293.13 kB (+11.63 kB, zero new dependencies).
  File-modification-time scan confirmed only the new
  `notification_*`/`features/notifications/` files, the 4 `mod.rs`/
  `migrations.rs`/`lib.rs` registrations, and `navigation.ts`/
  `App.tsx`/`app-header.tsx` were touched — zero Children/Parents/
  Employees/Classes/Subscriptions/Finance/Attendance/Reports/Charts/
  Planning/receipt-generation file was opened for editing.
- **Deviations from the original plan**: implemented 2 of the
  suggested 3 initial producers as outright alerts plus auto
  -resolution logic beyond the letter of "foundation only" — judged
  as correctness/hygiene (never leaving a stale alert forever), not
  "complex domain-specific alert rules" or "escalation," both of
  which remain genuinely unimplemented. Payment overdue (producer #3)
  was implemented, not skipped, since the brief's own "only if
  current payment semantics are sufficiently clear and cheap to
  query" condition was confirmed true by inspection.
- **Known limitations**: no Windows toast/system-tray notifications
  (explicitly out of scope). No Planning reminders, no attendance
  anomaly detection, no parent-facing notifications, no escalation
  engine. The header badge's live update is a same-tab `CustomEvent`,
  not a true cross-window push — a disclosed boundary, acceptable for
  a single-window desktop app.
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase.
- **Next recommended step**: no further Notifications sub-phase is
  queued. The standing menu remains: Planning reminders (a natural
  Phase 14.2, explicitly deferred by this phase's own scope boundary),
  a deferred Health Audit item (route-based code splitting,
  `toErrorMessage` deduplication), or Windows desktop push
  notifications as a later, separate phase — `CLAUDE.md` rule 14
  still applies, ask before assuming.

## Phase 14.2 — Planning Reminders

- **Date**: 2026-10-07
- **Phase / Step**: Phase 14.2
- **Description**: extends the Phase 14.1 Notifications foundation
  with three Planning reminder producers — today's activities,
  activities starting within 30 minutes, tomorrow's activities — all
  generated only inside the existing `refresh_notifications` flow.
  Zero new table, zero migration, zero new command: the `PLANNING`
  `notification_type` already existed in migration 0015, unused until
  now.
- **Prompt used**: the user's full "PHASE 14.2 — Planning Reminders"
  specification (2026-10-07): mandatory context restoration from
  source code (Planning/schedule_entries, the full notification
  triad, refresh_notifications, the unique_key strategy, date/time
  helpers, current migration count); verify the baseline rather than
  trust the brief's own stated numbers; a minimal 3-reminder-kind
  scope (today/starting-soon/tomorrow) with an explicit "do not add
  more complex rules this phase" boundary; a named, configurable
  30-minute starting-soon threshold; idempotent entity+date-scoped
  unique keys; mandatory stale-reminder cleanup on delete/move/no
  -longer-qualifying; an explicit "no background polling — starting
  soon only means 'at the moment refresh ran'" design directive to
  document, not solve, as a limitation; reuse the existing `PLANNING`
  notification_type with no schema change unless proven necessary; a
  careful instruction to inspect before extending `entity_type` to a
  `SCHEDULE_ENTRY` value, with an explicit generic-or-`/planning`
  fallback if unsafe; 18 required test scenarios; a strict
  regression-protection list; a mandatory 4-file documentation update;
  and a required 20-section final report.
- **Baseline verification**: ran `cargo test` before touching
  anything — confirmed **674/674 passing**, 15 migrations
  (`0001`–`0015`), matching the brief's own stated baseline exactly
  this time (no staleness found, unlike the previous phase's
  checkpoint).
- **Context restoration finding, decided without asking**:
  `notifications.entity_type`'s `CHECK` constraint (migration 0015)
  only allows `'CHILD'` — there is no `SCHEDULE_ENTRY` value, and
  SQLite cannot widen a `CHECK` constraint without a table rebuild
  (a migration). Per the brief's own explicit fallback ("otherwise:
  keep entity metadata generic, or navigate to `/planning`"), Planning
  reminders carry `entity_type`/`entity_id` as `NULL` and the
  frontend's click-through resolves the target by `notification_type`
  instead — zero schema change, exactly the "prove it is genuinely
  necessary first" instruction satisfied by finding it was not.
- **Idempotency design, deliberately different from the Phase 14.1
  subscription producers**: a Planning `unique_key` embeds **both**
  the `schedule_entry_id` and the resolved date
  (`"planning_today:<id>:<date>"`, etc.), not just the id — because a
  Planning reminder's relevance is itself date-relative (today's
  reminder is only "today" for one day), unlike a subscription's
  ongoing expiry/payment condition. This was proven, not just
  asserted: a dedicated test creates a reminder, lets a day notionally
  "pass" (by moving the underlying entry to a distant date, which has
  the same practical effect as the clock advancing), and confirms the
  stale key is retired on the next refresh with no special-cased
  "did a day pass?" branch anywhere in the code — the date-in-key
  design handles it for free.
- **Stale cleanup**: a new, generalized `resolve_stale_planning`
  compares full `unique_key` strings against the producer's current
  candidate set (reusing the *existing*
  `notification_repository::list_non_dismissed_unique_keys`/
  `dismiss_notifications_by_ids` functions unchanged — zero repository
  signature changes needed for cleanup) — a deliberately different,
  simpler shape than the existing `resolve_stale` (which parses a
  bare trailing id), since a Planning key cannot be parsed back to a
  single id cleanly. The existing `resolve_stale` and its three
  subscription-producer call sites were not touched.
- **Starting-soon query design**: `find_schedule_entries_starting_soon`
  converts each row's zero-padded `HH:MM` `start_time` to minutes
  -since-midnight entirely in SQL (`CAST(substr(...))`), compared via
  `BETWEEN` against `[current_local_minutes, current_local_minutes +
  PLANNING_SOON_THRESHOLD_MINUTES]` — both bounds computed once in
  Rust and passed as plain parameters (no SQL parameter-index reuse
  relied upon), avoiding any ambiguity. `current_local_minutes` itself
  is duplicated from `attendance_service.rs::current_local_minutes_since_midnight`
  (private there, that file off-limits to modify this phase) — same
  "host machine's own local time" reasoning Phase 11.1 already
  established for barcode checkout thresholds.
- **Backend architecture**: extended the existing
  `notification_repository.rs` (+2 batched candidate query functions,
  reusing `idx_schedule_entries_date`) and `notification_service.rs`
  (+3 producer functions, +1 stale-resolution helper, +1 named
  threshold constant) — no second reminder module, per the brief's
  own explicit instruction. `refresh_notifications` now also computes
  `today`/`tomorrow`/`current_local_minutes` once and passes them to
  all three new producers.
- **Frontend**: one targeted change —
  `notification-card.tsx::resolveNavigationTarget` now resolves a
  `PLANNING` notification's click-through target by
  `notification_type` (`/planning`) when `entity_type`/`entity_id` are
  absent, instead of only ever checking `entity_type === "CHILD"`.
  Every other part of the Notifications UI (filters, severity badges,
  list, pagination) already handled `PLANNING`/`INFO`/`WARNING`
  generically since Phase 14.1 shipped all five `notification_type`
  values and all three severities up front — confirmed by inspection,
  not assumed, before deciding no further frontend change was needed.
- **Files created**: none — this phase extended existing files only,
  no new file.
- **Files modified**: `src-tauri/src/repositories/notification_repository.rs`,
  `src-tauri/src/services/notification_service.rs`,
  `src/features/notifications/components/notification-card.tsx`.
- **Result**: Completed and verified. `cargo check` clean. `cargo
  clippy --all-targets` clean except the same 1 pre-existing,
  unrelated warning in `pdf_service.rs` test code. `cargo test` —
  **694/694 passing** (674 before this phase + 20 new: 5 repository,
  15 service). `npx tsc --noEmit` clean. `npm run build` succeeds —
  bundle grew by ~0.09 kB (one component's worth of logic; zero new
  dependency). File-modification-time scan confirmed only the 3 files
  listed above were touched — zero Planning create/edit/delete/
  conflict-detection, Children/Parents/Employees/Classes/
  Subscriptions/Payments/Finance/Attendance/Reports/Charts/receipt
  -generation file was opened for editing; no migration file created
  or edited, migration count stayed at 15.
- **Deviations from the original plan**: none of substance.
- **Known limitations**: "starting soon" freshness is bounded by the
  last `refresh_notifications` call, by design — documented, not
  solved (no polling was added, per the brief's own explicit
  prohibition). Click-through for a Planning reminder always opens
  `/planning`'s *current* week, never the specific date the reminder
  was about — a disclosed, deliberately simple choice over adding
  query-param routing state for what is, at most, a one-day-out-of
  -seven edge case (a "tomorrow" reminder generated when today is
  Saturday).
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase.
- **Next recommended step**: no further Notifications sub-phase is
  queued. The standing menu remains: attendance anomaly alerts,
  Windows desktop (toast/system-tray) notifications, or a deferred
  Health Audit item — `CLAUDE.md` rule 14 still applies, ask before
  assuming.

## Phase 15.1 — Performance Optimization & Route-Based Code Splitting

- **Date**: 2026-10-07
- **Phase / Step**: Phase 15.1
- **Description**: a frontend-loading-only optimization pass —
  `/reports`, `/planning`, `/notifications`, and
  `/finance/transactions` are now lazy-loaded via `React.lazy()` +
  `Suspense` instead of statically imported in `App.tsx`, so their
  code (and, for Reports, `chart.js`/`react-chartjs-2`) only loads
  when the user actually opens one of those routes. No business
  logic, schema, migration, route, or backend file changed.
- **Prompt used**: the user's full "PHASE 15.1 — Performance
  Optimization & Route-Based Code Splitting" specification
  (2026-10-07): mandatory context restoration from source code first
  (App.tsx, router/navigation config, package.json, current build
  output); measure before modifying; a strict "frontend loading
  optimization only" boundary explicitly forbidding any business
  -logic/schema/route/architecture change; route-based splitting via
  `React.lazy`/`Suspense` or the existing router's own lazy mechanism
  if already used, no new routing library; lazy-load a deliberately
  small, meaningful set of heavy/infrequent routes (Reports/Chart.js
  named as the top priority) rather than splitting every route into
  a micro-chunk, with the target mechanical-HDD hardware's file-read
  cost as the explicit reason to stay conservative; a lightweight
  Suspense fallback reusing an existing loading pattern; error safety
  for a failed lazy-chunk load if practical, without a new framework;
  zero new dependencies; measure again after, and judge success by
  "less JavaScript required at startup," not raw total byte count; a
  mandatory 4-file documentation update; and a required 18-section
  final report explicitly prohibiting unmeasured speed claims.
- **Baseline measurement (before any change)**: `npm run build` — one
  JS bundle, `index-BuLTKfyh.js`, `1,293.22 kB` raw / `367.53 kB`
  gzip. Inspected `App.tsx` directly: all 28 page components were
  plain static imports with zero code splitting anywhere in the
  project; `react-router` v8's data-router `Route.lazy` API was not
  in use (the app uses the classic `<BrowserRouter><Routes><Route>`
  JSX tree), so introducing it would have meant migrating to
  `createBrowserRouter`/route objects — an architecture change this
  phase's own "do not rewrite feature architecture" boundary
  excludes. Plain `React.lazy()` + `<Suspense>` works unchanged with
  the existing JSX route tree and needed no migration — confirmed by
  inspection before choosing it, not assumed.
- **Route-selection reasoning**: chose the 4 single-route feature
  pages that are each either genuinely heavy (`ReportsPage`, which
  transitively pulls in `chart.js`/`react-chartjs-2` — by far the
  largest dependency in this project, per Phase 12.3's own recorded
  +187 kB/+64 kB addition) or clearly secondary to the core daily
  workflow (`PlanningPage`, `NotificationsPage`,
  `FinancialTransactionsPage`). Deliberately left
  Children/Parents/Employees/Classes/Subscriptions/Attendance as
  plain static imports — these are the core, most-frequently-opened
  daily-operation pages, several with multiple New/Edit/Detail
  sibling routes that would fragment badly if split individually,
  and splitting the pages a daycare administrator opens in nearly
  every session would trade a one-time Suspense flicker for little
  real startup benefit. `CrecheSettingsPage` (tiny, rarely opened)
  was also left eager — not worth its own chunk.
- **Implementation**: `App.tsx`'s 4 target page imports replaced with
  `const X = lazy(() => import("...").then((m) => ({ default: m.X })))`
  (each feature page is a named export, never a default export, so
  the `.then()` remap was required — confirmed by inspection, not
  assumed, avoiding a runtime "Element type is invalid" failure). A
  new `LazyRoute` helper component wraps each lazy route's own
  `element` (never the `<Route>` itself — React Router's `<Routes>`
  only recognizes direct `<Route>` children, so wrapping the `<Route>`
  in `<Suspense>` would have broken route matching; this was caught
  by reasoning through React Router's own children-introspection
  behavior before writing the code, not discovered via a runtime
  error) in a minimal new `RouteErrorBoundary` (a ~20-line class
  component — React still has no functional-component equivalent for
  `componentDidCatch`) and a minimal new `RouteLoadingFallback`
  (reuses the existing `Skeleton` primitive, French "Chargement..."
  text) — both small, purpose-built, reused by every lazy route
  rather than duplicated per call site.
- **Post-optimization measurement**: `npm run build` —
  main/startup `index-Brp0UPAH.js` `1,021.93 kB` raw / `290.42 kB`
  gzip, `reports-page-D8of0R82.js` `237.41 kB` / `73.54 kB` gzip,
  `planning-page-gooSklKA.js` `18.06 kB` / `5.11 kB` gzip,
  `notifications-page-Cc4dOFR8.js` `9.32 kB` / `3.06 kB` gzip,
  `financial-transactions-page-BusPsqbS.js` `9.20 kB` / `2.94 kB`
  gzip, and one `receipt-CW2hS8Jn.js` `0.68 kB` / `0.30 kB` gzip chunk
  Rollup extracted on its own. **Startup JS reduced by ~271.29 kB raw
  (≈21%) / ~77.11 kB gzip (≈21%)**; summing every chunk's raw size
  (`1,021.93 + 237.41 + 18.06 + 9.32 + 9.20 + 0.68 = 1,296.60 kB`)
  against the original single `1,293.22 kB` bundle shows only
  `+3.38 kB` (≈0.26%) of total chunk-boundary overhead — confirming no
  meaningful code duplication occurred.
- **Investigated the unexpected `receipt` chunk rather than assuming
  it was a problem**: inspected its actual contents (a single
  `lucide-react` icon module, the `Receipt` icon) and confirmed by
  `grep` that no file in `src/` is named "receipt" and no dynamic
  `import()` beyond the 4 just added exists anywhere in the
  frontend — this is Rollup's own automatic deduplication of one
  module reachable from two different chunks, extracted into its own
  tiny shared chunk instead of being duplicated in both, exactly the
  *opposite* of the "did a shared dependency get duplicated"
  regression this phase's own risk checklist asked to rule out. Left
  untouched; forcing it back into a specific chunk would reintroduce
  the duplication it already correctly avoided.
- **Performance risk check** (this phase's own explicit pre-completion
  checklist): chunk count did not become excessive (4 meaningful
  feature chunks + 1 trivial dedup byproduct, not dozens); Chart.js
  is confirmed excluded from the startup path (the `-271 kB` main
  -bundle delta is consistent with the reports chunk now carrying it
  exclusively); no shared dependency was accidentally duplicated (the
  opposite was observed and explained above); core app-shell
  components (`AppShell`/`AppHeader`/`AppSidebar`/`ThemeProvider`)
  remain plain static imports, unchanged; the 5-file total is a
  reasonable, bounded increase in file count for the measured startup
  reduction on the target mechanical-HDD hardware.
- **Files created**: `src/components/route-loading-fallback.tsx`,
  `src/components/route-error-boundary.tsx`.
- **Files modified**: `src/App.tsx` only.
- **Result**: Completed and verified. `cargo check` clean (zero Rust
  file touched). `cargo clippy --all-targets` clean except the same 1
  pre-existing, unrelated warning in `pdf_service.rs` test code.
  `cargo test` — **694/694 passing**, unchanged (no backend test could
  legitimately be added for a frontend-only import change, per this
  phase's own explicit instruction not to pad the suite). `npx tsc
  --noEmit` clean. `npm run build` succeeds — see the before/after
  measurements above. File-modification-time scan confirmed only the
  3 files above were touched — zero Children/Parents/Employees/
  Classes/Subscriptions/Payments/Finance/Attendance/Reports/Charts/
  Planning/Notifications business-logic file was opened for editing,
  `package.json` gained no new dependency, and no `src-tauri/` file
  changed at all.
- **Deviations from the original plan**: none of substance. Added one
  small new component (`RouteErrorBoundary`) not explicitly named in
  the brief's own "files to modify" framing, judged a reasonable,
  minimal inclusion directly serving the brief's own "ensure lazy
  route failures do not produce a blank screen" instruction rather
  than scope creep.
- **Known limitations**: actual client-side startup time on real
  i3/4GB/mechanical-HDD hardware was not measured — these are
  build-output byte counts, not measured milliseconds; no claim of a
  specific percentage startup-time improvement is made, only the
  measured bundle/chunk byte reduction (per this phase's own explicit
  "do not claim unmeasured speed gains" instruction). The first visit
  to a lazy route in a session pays a brief, one-time local chunk
  -read cost that did not exist before; every subsequent visit in the
  same session is unaffected.
- **Manual/GUI smoke test**: not possible in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase. A real-device low-end-hardware checklist is
  recorded in this phase's own final report for whoever can run it.
- **Next recommended step**: no further performance sub-phase is
  queued. The standing menu remains: attendance anomaly alerts,
  Windows desktop notifications, or the deferred Health Audit items
  (`toErrorMessage` deduplication, explicitly out of scope this
  phase) — `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 15.2 — Attendance Anomaly Alerts

- **Date**: 2026-10-07
- **Phase / Step**: Phase 15.2
- **Description**: extended the existing Notifications foundation
  with three new, deterministic, rule-based producers that read
  `attendance_records` and generate alerts for children with repeated
  absences, repeated lateness, or repeated unexcused absences. No
  business logic in Attendance itself changed; Notifications only
  reads `attendance_records`, never writes to it.
- **Prompt used**: the user's full "PHASE 15.2 — Attendance Anomaly
  Alerts" specification (2026-10-07): mandatory context restoration
  from source code first (attendance models/repository/service,
  notification repository/service/commands, unique-key strategy,
  entity-type semantics, current indexes); a strict "Notifications
  READ Attendance, never mutate it" design principle; exactly 3 alert
  types (frequent absence, frequent lateness, repeated unexcused
  absence) with named-constant thresholds/lookback windows (preferred
  initial values: 3/7, 3/30, 2/7); reuse of the existing `ATTENDANCE`
  notification type, `CHILD` entity relation, and `unique_key`/stale
  -resolution machinery — no new table, no migration, no new
  dependency, no new frontend page; batched SQLite aggregation only
  (no N+1, no per-child query); 24 required test scenarios; a strict
  regression-protection list covering every other module; a mandatory
  4-file documentation update; and a required 21-section final report.
- **Source-code verification before writing any code**: inspected
  `models/attendance.rs` and confirmed `AttendanceStatus` is exactly
  `{PRESENT, ABSENT, LATE, EXCUSED}` with `ABSENT` as the only
  unexcused-absence value and `EXCUSED` as a separate, justified
  -absence value — exactly matching the brief's own assumption, so no
  business-ambiguity stop-and-ask was needed. Inspected migration
  0015's `notifications.entity_type` `CHECK` constraint (`CHILD` only,
  already satisfied) and `notification_type` `CHECK` constraint
  (`ATTENDANCE` already present, unused until now). Inspected
  `notification-card.tsx`'s `resolveNavigationTarget` and confirmed it
  already navigates to `/children/:id` for any notification with
  `entity_type = CHILD` — and `notification-format.ts`/
  `notification-filters.tsx` already had an `ATTENDANCE` label/filter
  entry from Phase 14.1's original closed-enum design. Net result: the
  **entire frontend already supported this feature with zero changes**
  — confirmed, not assumed, by reading the actual components before
  deciding no frontend file needed to change.
- **SQL aggregation approach**: one new shared repository function,
  `notification_repository::find_children_with_frequent_attendance_status(conn,
  status, lookback_days, threshold)` — a single batched `GROUP BY
  ar.child_id, c.first_name, c.last_name HAVING COUNT(*) >= ?` query,
  reused by all three producers with their own named constants/status
  value. Filters to `c.status = 'ACTIVE'` (archived children never
  trigger an alert, the same "current-state" scoping the subscription
  candidate queries already use) and the existing
  `idx_attendance_records_date` index (migration 0012) backs the
  date-range filter — no new index, no new migration; inspected the
  current indexes first and concluded none was needed for this data
  volume, the same scale reasoning every other generator query in this
  file already documents.
- **Rolling window inclusivity**: both bounds inclusive —
  `date(ar.date) >= date('now', '-{lookback_days} days') AND
  date(ar.date) <= date('now')` — the same both-bounds-inclusive
  convention `NEAR_EXPIRY_DAYS`/`PLANNING_SOON_THRESHOLD_MINUTES`
  already established for a forward-looking window, here applied
  backward: a 7-day lookback covers today plus the 7 preceding
  calendar days (8 distinct days total).
- **Idempotency**: every `unique_key` is child-id-only
  (`attendance_absence:<child_id>`, `attendance_late:<child_id>`,
  `attendance_unexcused:<child_id>`) — deliberately the same id-only
  shape the subscription producers use (not Planning's date-embedded
  shape, since an attendance anomaly's relevance is a rolling count,
  not tied to a specific calendar day). This meant the existing
  `resolve_stale` helper could be reused completely unchanged — no new
  stale-resolution function was needed for this phase at all.
- **Deliberate rule overlap, documented rather than "fixed"**: the
  frequent-absence rule (≥3/7 days) and the unexcused-absence rule
  (≥2/7 days) read the exact same underlying `ABSENT` count — a child
  who reaches 3 absences will almost always trigger both alerts at
  once. Recognized during design as intentional, additive behavior
  (the same precedent Planning's today/soon reminders already
  established at `sync_planning_soon`'s own doc comment), not a
  duplicate-alert bug — documented inline in `notification_service.rs`
  and in `CLAUDE.md` rule 138 rather than silently "deduplicating" two
  independently-useful signals.
- **Files modified** (only 2 — confirmed via an mtime scan of the
  whole `src/`/`src-tauri/src/` tree immediately after implementation,
  matching exactly these 2 paths and no others):
  - `src-tauri/src/repositories/notification_repository.rs` — added
    `AttendanceAlertCandidate`, its row-mapper, and
    `find_children_with_frequent_attendance_status`, plus 6 new
    repository tests.
  - `src-tauri/src/services/notification_service.rs` — added the 6
    named threshold/lookback constants, 3 new prefix constants, 3 new
    producer functions (`sync_attendance_frequent_absence`/
    `_frequent_lateness`/`_repeated_unexcused_absence`, each calling
    the shared repository query then the existing `resolve_stale`),
    wired all 3 into `refresh_notifications`, plus 18 new service
    tests.
- **Tests added**: 24 (6 repository-level: threshold met/not met,
  lookback-window exclusion, status-specificity, archived-child
  exclusion, multi-child batching; 18 service-level: one alert per rule
  type, the deliberate-overlap boundary case, lookback-window exclusion
  for lateness, `EXCUSED`-never-counts, idempotent repeated refresh,
  multiple distinct alert types for one child, separate alerts for
  separate children, 3 stale-auto-dismiss tests — one per rule,
  `ATTENDANCE` type-filter correctness, `CHILD` entity/click-through
  correctness, a combined regression test confirming subscription
  /payment/Planning alerts still fire alongside the new producers, an
  `attendance_records` before/after diff proving zero mutation, and an
  empty-dataset safety test).
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated `pdf_service.rs`
  warning present before this phase. `cargo test` — **718/718 passing**
  (694 before this phase + 24 new, zero regressions). `npx tsc
  --noEmit` clean. `npm run build` succeeds with **byte-identical**
  chunk output to Phase 15.1's own recorded measurements
  (`index-Brp0UPAH.js` 1,021.93 kB, `reports-page-D8of0R82.js`
  237.41 kB, etc.) — direct proof that zero frontend file needed to
  change for this phase. An mtime scan confirmed only the 2 files
  listed above were touched — zero Children/Parents/Employees/Classes
  /Subscriptions/Payments/Finance/Attendance-core/Reports/Charts
  /Planning/existing-Notifications-producer file was opened for
  editing, `package.json`/`Cargo.toml` gained no new dependency, and
  no migration file was added or edited.
- **Known limitations**: thresholds/lookback windows (3/7, 3/30, 2/7)
  are fixed Rust constants, not user-configurable via Settings —
  changing them requires a code change and rebuild, the same
  limitation `NEAR_EXPIRY_DAYS` (the 5-day subscription window) already
  has. No manual/GUI smoke test was performed in this sandboxed,
  display-less environment — disclosed rather than claimed, same as
  every prior phase; a real-device checklist is recorded in this
  phase's own final report.
- **Next recommended step**: no further Notifications sub-phase is
  queued. The standing menu remains: Windows desktop (toast/system
  -tray) notifications, or the one remaining deferred Health Audit item
  (`toErrorMessage` deduplication) — `CLAUDE.md` rule 14 still applies,
  ask before assuming.

## Phase 16.1 — Users, Authentication & Role-Based Access Control

- **Date**: 2026-10-08
- **Phase / Step**: Phase 16.1
- **Description**: introduced local user accounts, login/logout, First
  Admin Setup, and two roles (`ADMIN`/`ASSISTANT`) with a customizable
  per-module VIEW/MANAGE permission matrix for Assistants. Wraps every
  existing command across every prior module with a backend
  authorization check; no business logic, schema behavior, or
  calculation from any prior phase changed.
- **Prompt used**: the user's full "PHASE 16.1 — Users, Authentication
  & Role-Based Access Control" specification (2026-10-08): mandatory
  context restoration from source code first (App.tsx, command
  registration, every existing module); cross-platform requirement
  (dev on macOS, deploy to Windows); exactly two roles, Admin always
  full access never gated by a matrix; Assistant customizable
  VIEW/MANAGE per module with named defaults; MANAGE implies VIEW,
  enforced both ends; First Admin Setup only when zero users exist,
  backend-protected against re-initialization; generic login failure
  message; Argon2id password hashing, backend-only; last-active-Admin
  protection; a single lightweight session design (explicitly asked to
  choose and document); backend authorization as the real security
  boundary (UI hiding is not security) via centralized helpers;
  Reports needing source-domain permission in addition to Reports
  VIEW; Dashboard/Notifications must not leak restricted data; a
  User Management UI, Admin-only; 60 required test scenarios; a
  mandatory 4-file documentation update; and a required 33-section
  final report.
- **Source-code verification before writing any code**: inspected
  `error.rs` (added `Unauthenticated`/`Forbidden` kinds, alongside the
  existing `Validation`/`NotFound`/`Database`), `lib.rs`'s
  `invoke_handler!`/`app.manage` pattern, `child_commands.rs`'s
  `lock_connection` convention (reused unchanged), and every command
  file across all ~20 existing modules (~90 commands total) to build
  an exact per-command (module, VIEW-or-MANAGE) authorization mapping
  before touching any of them — inspected actual command semantics
  (read vs. mutation), never classified by name alone.
- **Database**: one new migration, `0016_create_users_and_permissions.sql`
  — `users` (unique `username` index, soft `is_active` disable, never
  a hard delete) and `user_permissions` (`UNIQUE(user_id, module)`,
  `ON DELETE CASCADE` — the one FK in this project that cascades,
  since an orphaned permission row would be meaningless dead data, not
  historical record worth preserving). **Migration count: 15 → 16.**
  Migrations 0001–0015 untouched.
- **Password hashing decision**: Argon2id via the `argon2` crate
  (`0.5.3`) plus `rand_core` with its `getrandom` feature explicitly
  enabled (needed to resolve `OsRng` — `argon2`'s own feature set
  doesn't enable it by default; discovered via a first failed `cargo
  check`, fixed by adding `rand_core` as a direct dependency with that
  feature, letting Cargo's feature unification propagate it). Pure
  Rust, no OS-specific binding — confirmed cross-platform-safe for the
  macOS-dev/Windows-deploy requirement. A fresh `SaltString::generate(&mut
  OsRng)` per hash; verification via `PasswordHash::new` +
  `Argon2::default().verify_password`, treating a malformed stored
  hash as "does not match" rather than panicking.
- **Session architecture decision, documented in `auth.rs`'s own
  module doc comment**: a single, process-wide, in-memory `Mutex<Option<i64>>`
  (`AuthState`) holding only the logged-in user's id — no token, no
  persistence, lost on restart (by design). Deliberately **no richer
  permission cache**: every `require_view`/`require_manage` call
  re-reads `role`/`is_active`/the one relevant permission row fresh
  from SQLite (1–2 cheap indexed lookups, the same cost class as the
  `lock_connection` every command already pays). Rejected a
  session-revision-counter design as unnecessary sophistication for
  this app's actual access pattern (one login per running process) —
  the chosen design has zero staleness window by construction, not by
  invalidation logic, and was proven by a dedicated test
  (`a_permission_change_takes_effect_on_the_very_next_check_with_no_stale_cache`).
- **Permission model**: `Module` is a closed 11-value Rust enum
  (mirrored 1:1 in `src/features/auth/types/auth.ts`), deliberately
  excluding `USERS` — user management is never a customizable
  permission row, only `auth::require_admin`. `ModulePermission {
  module, can_view, can_manage }`; `models/permission.rs::with_every_module`
  normalizes any stored/returned matrix to always report all 11
  modules (sparse rows filled with `false`/`false`), so the frontend
  matrix UI never has to patch gaps itself.
- **Default Assistant profile**: one canonical function,
  `default_assistant_permissions()` — Enfants/Parents/Présences
  VIEW+MANAGE, Abonnements/Rapports/Classes/Planning VIEW-only,
  Finance/Employés/Paramètres none, Notifications VIEW+MANAGE. The
  Create User UI's own pre-fill step calls
  `get_default_assistant_permissions_command`, which returns this
  exact same value — never duplicated as a second list in the
  frontend, matching the brief's own "single default permissions
  source" requirement literally.
- **Backend authorization strategy**: one canonical policy engine,
  `src-tauri/src/auth.rs` — `require_authenticated`/`require_admin`/
  `require_view`/`require_manage`, each taking a plain `&AuthState`
  (not `tauri::State<AuthState>` directly, so the core logic stays
  trivially unit-testable with `AuthState::new()`, no mock Tauri app
  needed — deref coercion resolves `&auth` from a command's own
  `State<'_, AuthState>` parameter automatically, the same pattern
  already used for `&MutexGuard<Connection>` → `&Connection`
  elsewhere). Every one of the ~90 existing commands across every
  module gained an `auth: State<'_, AuthState>` parameter plus exactly
  one authorization call, placed immediately after `lock_connection`
  (reusing the same already-locked connection, never a second lock).
  Verified complete via a script checking every `#[tauri::command]`
  function's full signature for the presence of `AuthState` — only
  `is_initialized_command` is exempt, by design (it must run before
  any session can exist).
- **Reports/Notifications domain-permission layering**: Attendance/
  Subscription/Financial report commands each additionally require
  their own source domain's `VIEW` (`require_attendance_report_access`/
  `require_subscription_report_access`/`require_financial_report_access`
  helper functions, one per report command file) — the Payment Report
  specifically gated on `FINANCE` `VIEW` (it surfaces collected cash,
  the same sensitivity tier as the Financial Report), not merely
  `SUBSCRIPTIONS`. Notifications gained a new, additive
  `excluded_types: Vec<NotificationType>` field on the existing
  `NotificationListFilter` (safe by `Default`, zero pre-existing call
  site broke) and a new sibling `count_unread_notifications_excluding`
  repository function (the original `count_unread_notifications` left
  completely untouched) — `notification_service::excluded_notification_types_for`
  maps `PAYMENT`→`FINANCE`, `SUBSCRIPTION`→`SUBSCRIPTIONS`,
  `ATTENDANCE`/`PLANNING`→their own module, always empty for an Admin.
- **Files created** (backend): `database/migrations/0016_create_users_and_permissions.sql`,
  `auth.rs`, `models/user.rs`, `models/permission.rs`,
  `repositories/user_repository.rs`,
  `repositories/user_permission_repository.rs`,
  `services/auth_service.rs`, `services/user_service.rs`,
  `commands/auth_commands.rs`, `commands/user_commands.rs`.
- **Files created** (frontend): the entire `src/features/auth/` and
  `src/features/users/` feature trees (types/api/lib/context/hooks/
  components/pages for both).
- **Files modified** (backend): every one of the ~20 existing command
  files (added the `auth` parameter + one check per command),
  `error.rs` (2 new `AppError` kinds), `lib.rs` (registered `AuthState`
  + 12 new commands), `database/migrations.rs` (1 new entry),
  `models/mod.rs`/`repositories/mod.rs`/`services/mod.rs`/
  `commands/mod.rs` (registrations), `repositories/notification_repository.rs`
  + `services/notification_service.rs` (the additive permission
  -filtering change above).
- **Files modified** (frontend): `App.tsx` (AuthProvider + bootstrap
  gate + `RouteGuard`/`RequireAdmin` on every existing route + new
  `/users` route), `config/navigation.ts` (permission metadata per
  nav item + new "Utilisateurs" entry), `AppSidebar`/`AppHeader`
  (filtered navigation, real user name/role, logout), `DashboardPage`
  (gated on Children VIEW), `ReportsPage` (gated per-section on the
  matching source domain), and the manage-action entry points across
  Children/Parents/Employees/Classes/Subscriptions/Attendance/Finance/
  Notifications (list "Ajouter" buttons, table "Modifier"/"Supprimer"/
  "Renouveler" row actions, the payment-registration trigger, the
  attendance mark/scanner-mode toggle, and the notification mark
  -read/dismiss/refresh actions) — each hidden, not merely disabled,
  without the matching `can_manage` (or `can_view` for the
  Notifications bell itself).
- **Tests added**: 60 (covering First Admin Setup, login success/
  failure/inactive-user/unknown-username, Argon2id hash-not-plaintext,
  logout, Admin full-access/no-permission-rows-needed/create-Admin/
  create-Assistant/edit-permissions/reset-password/disable-another
  -user, last-active-Admin protection — one active vs. two active vs.
  down-to-the-last-one, every one of the 11 default Assistant module
  permissions individually, VIEW/MANAGE add/remove/add-forces-view/
  remove-cascades-to-manage, the invalid-state-never-persists case,
  two-Assistants-diverge, the shared `require_view`/`require_manage`
  mechanism itself — tested once, thoroughly, at the policy-engine
  level rather than re-duplicated per command/module since every
  protected command delegates to the exact same two functions —,
  Notifications permission-based content filtering (Admin sees all,
  Assistant without Finance VIEW never sees PAYMENT alerts, badge
  count matches), and the "permission change takes effect on the next
  check with no stale session" guarantee).
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated `pdf_service.rs`
  warning present before this phase. `cargo test` —
  **778/778 passing** (718 before this phase + 60 new, zero
  regressions — including a pre-existing, unrelated, time-of-day
  -dependent flaky test in `notification_service.rs` discovered and
  fixed during this phase's own full-suite verification, see below).
  `npx tsc --noEmit` clean. `npm run build` succeeds — main bundle grew
  by the expected amount for new feature code (no new npm dependency),
  all 4 lazy chunks (`reports`/`planning`/`notifications`/
  `finance-transactions`) unaffected.
- **Incidental fix, unrelated to this phase's own scope but discovered
  during full-suite verification**: `multiple_activities_generate_their_own_reminders_in_one_batched_refresh`
  (Phase 14.2) hardcoded fixed clock times (09:00/11:00/14:00) and
  asserted a total `created` count from a full `refresh_notifications`
  call, which also runs the real-time "starting soon" producer — at
  whatever wall-clock time the suite happens to run, one of those
  fixed times can coincidentally fall inside the real "soon" window,
  adding a legitimate 4th notification the original assertion never
  accounted for. Fixed by asserting on the "today"-titled reminders
  specifically rather than the total count — a minimal, test-only
  determinism fix (no production code touched), consistent with
  `CLAUDE.md` rule 93's own "never let a time-sensitive test depend on
  the real clock's current value" principle.
- **Known limitations**: no 2FA/OTP, no Windows-account/Active
  Directory integration (explicit non-goals), no audit log beyond
  `created_at`/`updated_at` timestamps, no password-reset-by-email (an
  Admin resets directly instead), a handful of secondary MANAGE
  actions on detail pages (e.g. "Assigner une classe" on the Child
  Profile) were not individually hidden on the frontend this phase —
  the backend's own `require_manage` still blocks them unconditionally
  regardless, so this is a UX polish gap, not a security gap. No
  manual/GUI smoke test was performed in this sandboxed, display-less
  environment — disclosed rather than claimed; a real-device checklist
  is recorded in this phase's own final report.
- **Next recommended step**: no further auth sub-phase is queued. The
  standing menu remains: Windows desktop (toast/system-tray)
  notifications, the one remaining deferred Health Audit item
  (`toErrorMessage` deduplication), extending Scheduling, extending
  Reports, Settings-configurable attendance-anomaly thresholds, or
  hiding the remaining secondary detail-page MANAGE actions noted
  above — `CLAUDE.md` rule 14 still applies, ask before assuming.

## Continuity Checkpoint (2026-10-08)

- **Type**: documentation-only verification, no code/schema change.
- **Trigger**: a pre-auto-compaction request to confirm all four
  project memory files accurately reflect the completed state and to
  record the next planned (not yet started) phase.
- **Verified against live source**: `cargo test` re-run —
  **778/778 passing**; migration folder re-counted — **16 files,
  0001–0016**. Both matched what `PROJECT_STATUS.md`/
  `AI_PROJECT_CONTEXT.md` already stated; no drift found.
- **Checked for staleness/contradictions across all 4 files**: none
  found. `CLAUDE.md` rules 141–152 (roles, default Assistant
  permissions, MANAGE-implies-VIEW, Admin-only user management,
  last-active-Admin protection, Argon2id, session design, backend
  -authoritative authorization, Reports/Notifications domain-permission
  layering) remained accurate and consistent with `PROJECT_STATUS.md`'s
  own Phase 16.1 section and `AI_PROJECT_CONTEXT.md`'s architecture
  bullets.
- **Correction made**: none of the four files previously named a
  specific next phase beyond a generic standing menu.
  `PROJECT_STATUS.md` and `AI_PROJECT_CONTEXT.md` were updated (not
  this log, which stays append-only) to record **Phase 16.2 — Audit
  Log & User Activity Tracking** as the next *planned* phase —
  explicitly flagged in both as not yet started and not implemented
  (no audit-log table/model/repository/service/command/UI exists in
  the current source). `CLAUDE.md` rule 14 still governs: it does not
  begin until explicitly requested.
- **Result**: all four files confirmed consistent with the live
  source and with each other as of this checkpoint. No application
  code, schema, or migration was modified.

## Phase 16.2 — Audit Log & User Activity Tracking

- **Date**: 2026-10-08
- **Phase / Step**: Phase 16.2
- **Description**: a centralized audit history recording WHO performed
  WHAT important operation, WHEN, on WHICH module/record — never a
  scattered `created_by` column per table. Wraps every audited
  command with a backend-authoritative actor resolution; no existing
  business logic, schema behavior, or calculation from any prior
  phase changed.
- **Prompt used**: the user's full "PHASE 16.2 — Audit Log & User
  Activity Tracking" specification (2026-10-08): mandatory context
  restoration from the actual Phase 16.1 implementation first
  (`auth.rs`, `AuthState`, user service/repository, all mutation
  flows across every module); audit identity must come only from the
  authenticated backend session, never a frontend-supplied value; one
  centralized `audit_logs` table (migration 0017) with user-identity
  snapshot fields surviving later username changes/deactivation; a
  closed 23-action/10-module enum pair; write-after-success only;
  near-atomic (documented limitation, no architecture-wide transaction
  refactor); a centralized `record_event` helper, never duplicated raw
  `INSERT`s; human-readable entity labels, short optional `details`,
  never full object dumps or secrets; explicit per-module "what must/
  must not be audited" lists, with special care for idempotent
  barcode scans and one-payment-one-entry; Admin-only access, append
  -only, never in the Assistant permission matrix; a DB-side filtered/
  paginated Admin-only "Historique des activités" page; 50 numbered
  test scenarios; a mandatory 4-file documentation update; and a
  required 38-section final report.
- **Source-code verification before writing any code**: re-inspected
  `auth.rs`'s `CurrentUser`/`require_view`/`require_manage`/
  `require_admin` (confirmed each already returns the exact identity
  needed, with zero changes required to the authorization layer
  itself); confirmed `employees`/`parents` genuinely hard-delete (no
  activate/deactivate command exists for either — status changes go
  through the generic `update` instead); confirmed
  `assign_subscription_to_child` is the *only* service function for
  both first-assignment and renewal (no separate `renew_subscription`
  entry point); confirmed `BarcodeScanOutcome`'s 4 variants
  (`CheckedIn`/`AlreadyCheckedIn`/`CheckedOut`/`AlreadyCheckedOut`,
  Phase 11.1) before deciding which to audit; confirmed
  `ChildAttendanceRow` already carries joined child names (no extra
  lookup needed for attendance labels) while `ChildSubscription`/
  `ScheduleEntry`/`ChildParent` do not (a few small, cheap, pre
  -existing lookups were used instead, documented per call site).
- **Database**: one new migration, `0017_create_audit_logs.sql` —
  `audit_logs` (`user_id` FK to `users`, no `ON DELETE` clause since
  there is no user-delete path at all; `username_snapshot`/
  `full_name_snapshot`; `action`/`module` `CHECK`-constrained closed
  enums; `entity_type`/`entity_id`/`entity_label`/`details` all
  nullable; `created_at`), plus 4 single-column indexes
  (`created_at`/`user_id`/`module`/`action` — no composite index, ties
  within one `created_at` second resolve via the table's own rowid).
  **Migration count: 16 → 17.** Migrations 0001–0016 untouched.
- **Identity resolution**: `audit_service::record_event(conn, current:
  &CurrentUser, action, module, entity_type, entity_id, entity_label,
  details)` — the one centralized helper every auditable command
  calls, taking the exact `CurrentUser` its own authorization check
  already produced (or, for the 5 `user_commands.rs` mutations, whose
  own `user_service` functions already call `require_admin`
  internally, a second, cheap, redundant `require_admin` call made
  purely to obtain that handle — judged simpler and lower-risk than
  threading a new return value through `user_service.rs`'s existing,
  already-tested function signatures). Internally re-reads the actor's
  *current* `username`/`full_name` from `users` at the exact moment of
  the call and freezes it as the snapshot — proven by a dedicated test
  that changes a user's username after an audit entry exists and
  confirms the old entry still shows the old username.
- **Action/module enums**: exactly the 23 actions and 10 modules the
  phase's own brief suggested, no additions. Generic `CREATE`/
  `UPDATE`/`DELETE`/`ACTIVATE`/`DEACTIVATE` reused across Children/
  Parents/Employees/Classes/Subscription Plans (disambiguated by
  `module`, per the brief's own "if generic plus module/entity is
  cleaner, use that" guidance) rather than inventing a near-duplicate
  action per module.
- **Audit integration points** (~33 commands wired, one line of
  `record_event` each, placed immediately after the existing business
  service call succeeds):
  - **Children** (`child_commands.rs`): create/update/archive/assign
    -to-class/remove-from-class.
  - **Parents** (`parent_commands.rs`/`child_parent_commands.rs`):
    create/update/delete (label fetched *before* the hard delete,
    since nothing remains to read afterward), parent-child link
    add (two cheap lookups build a combined child+parent label)/
    remove (a minimal, id-only entry — no single-row lookup exists
    for one `child_parents` row, a deliberately accepted
    lower-fidelity case).
  - **Employees** (`employee_commands.rs`): create/update/delete
    (same pre-delete label fetch as Parents).
  - **Classes** (`class_commands.rs`): create/update/delete (same
    pattern).
  - **Subscriptions** (`subscription_plan_commands.rs`/
    `child_subscription_commands.rs`): plan create/update/delete;
    child-subscription assignment — audited as `SubscriptionCreated`
    vs. `SubscriptionRenewed` by counting the child's total
    subscriptions *after* the new one was created (exactly 1 ->
    created, more -> renewed), extracted as its own pure, directly
    -unit-tested function (`audit_action_for_subscription_count`)
    separate from the database-touching command.
  - **Finance** (`financial_transaction_commands.rs`): payment
    registration — exactly **one** `PaymentRegistered` entry per
    business action, never two, even though the underlying operation
    atomically touches both a `child_subscriptions` row and a
    `financial_transactions` row.
  - **Attendance** (`attendance_commands.rs`): manual create/update;
    barcode scan — only `CheckedIn`/`CheckedOut` outcomes are audited,
    via a pure, directly-unit-tested `audit_action_for_barcode_outcome`
    function; the two idempotent outcomes
    (`AlreadyCheckedIn`/`AlreadyCheckedOut`) produce zero audit rows,
    so a rapid re-scan never creates misleading duplicate history. The
    barcode state machine's own decision logic was not touched at all
    — this only inspects the *result* after it already happened.
  - **Planning** (`schedule_entry_commands.rs`): create/update/delete.
    One small, purely additive, read-only service function
    (`schedule_entry_service::get_schedule_entry`) was added — no
    existing function changed — to fetch the activity name/date
    *before* a delete removes the row, mirroring the Parents/
    Employees/Classes pre-delete pattern.
  - **Users** (`user_commands.rs`): create (role captured in `details`,
    one action for both roles)/update profile/activate/deactivate
    /reset password (never logs old/new password or hash, only who
    reset whose)/update permissions (a concise "Module: Aucun accès →
    Lecture"-style diff, computed by comparing the before/after
    matrices and reporting only modules that actually changed — never
    a full serialized permission object; built and unit-tested as its
    own pure `summarize_permission_changes` function).
  - **Settings** (`creche_settings_commands.rs`): save.
- **Atomicity decision, documented as a known limitation rather than
  solved**: the audit `INSERT` is a separate, non-transactional
  statement from the business mutation it describes — most existing
  commands/services in this project already execute as a single
  auto-committing statement with no explicit `conn.transaction()` to
  join, and wrapping every one of the ~33 audited commands in a new
  shared transaction boundary was judged exactly the "architecture
  -wide transaction refactor" this phase's own brief said not to risk.
  `record_event` still returns `Err` (never swallowed) if the audit
  insert itself fails, so the command surfaces a clean failure rather
  than silently pretending nothing went wrong — the one, documented,
  accepted gap is that in that rare failure case the business change
  persists without its audit entry.
- **Filters/pagination/search**: `list_audit_logs` — user/module/
  action/date-range (`date(created_at) >= date(?)`/`<= date(?)`, both
  bounds inclusive)/free-text search (`username_snapshot`/
  `full_name_snapshot`/`entity_label` via `LIKE`) — entirely DB-side
  (rule 44), default page size 50, capped at 100, `created_at DESC,
  id DESC` newest-first with a deterministic secondary order.
- **Admin-only / append-only**: no `AUDIT_LOG` entry in the
  customizable `Module` permission enum at all — `list_audit_logs`
  calls `auth::require_admin` directly as its own first step. No
  `update`/`delete` audit function exists anywhere in
  `audit_repository.rs`.
- **Files created** (backend):
  `database/migrations/0017_create_audit_logs.sql`, `models/audit.rs`,
  `repositories/audit_repository.rs`, `services/audit_service.rs`,
  `commands/audit_commands.rs`.
- **Files created** (frontend): the entire `src/features/audit/`
  feature tree (types/api/lib/hooks/components/pages).
- **Files modified** (backend): `child_commands.rs`,
  `parent_commands.rs`, `child_parent_commands.rs`,
  `employee_commands.rs`, `class_commands.rs`,
  `subscription_plan_commands.rs`, `child_subscription_commands.rs`,
  `financial_transaction_commands.rs`, `attendance_commands.rs`,
  `schedule_entry_commands.rs` (+1 new additive service function),
  `user_commands.rs`, `creche_settings_commands.rs`,
  `database/migrations.rs`, `lib.rs`, the 4 `mod.rs` registration
  files.
- **Files modified** (frontend): `App.tsx` (new `/activity-history`
  route, `<RequireAdmin>`-wrapped), `config/navigation.ts` (new
  "Historique des activités" nav item, `adminOnly`).
- **Tests added**: 48 (17 audit-foundation: insert/snapshot/list/
  filter-by-user/module/action/date-range-inclusive/search/pagination/
  newest-first/admin-only/unauthenticated-rejected/unknown-module
  -rejected/page-size-rejected; 4 pure barcode-outcome-decision unit
  tests; 2 pure subscription-count-decision unit tests; 4 pure
  permission-diff-summary unit tests; 21 per-module integration tests
  covering Children/Parents/Employees/Classes/Subscriptions/Finance/
  Attendance/Planning/Users/Settings audit coverage, a failed-mutation
  -produces-no-audit-record test, an idempotent-rescan-produces-no
  -duplicate test, a one-payment-one-entry test, an append-only
  -by-construction test, and an entity-id-is-optional test).
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated `pdf_service.rs`
  warning present before this phase. `cargo test` — **826/826
  passing** (778 before this phase + 48 new, zero regressions). `npx
  tsc --noEmit` clean. `npm run build` succeeds — main bundle grew by
  the expected amount for new feature code (no new npm dependency; the
  4 existing lazy chunks unaffected).
- **Dependencies**: zero new Rust dependencies, zero new npm
  dependencies — built entirely on existing `rusqlite`/SQLite/Tauri
  capabilities, exactly as required.
- **Known limitations**: not fully atomic with the business mutation
  it describes (documented above, a deliberate tradeoff); login/
  logout events are not audited this phase (explicitly optional per
  the brief, deferred to avoid scope creep — `LOGIN_SUCCESS` was not
  in the requested action set); a few secondary mutations (employee
  photo/document import, creche logo import) are not audited, judged
  non-"important" for a first version; the `child_parents`
  "remove link" audit entry is id-only (no human-readable label) since
  no single-row lookup exists for that table today. No manual/GUI
  smoke test was performed in this sandboxed, display-less environment
  — disclosed rather than claimed; a real-device checklist is recorded
  in this phase's own final report.
- **Next recommended step**: no further audit sub-phase is queued.
  The standing menu remains: Windows desktop (toast/system-tray)
  notifications, the one remaining deferred Health Audit item
  (`toErrorMessage` deduplication), extending Scheduling, extending
  Reports, Settings-configurable attendance-anomaly thresholds, or
  hiding the remaining secondary detail-page MANAGE actions Phase
  16.1 left backend-only-protected — `CLAUDE.md` rule 14 still
  applies, ask before assuming.

## Phase 16.3 — Professional Child-Specific Attestation d'Inscription

- **Date**: 2026-10-11
- **Phase / Step**: Phase 16.3
- **Description**: redesigns the existing "Attestation d'inscription"
  PDF generated from each child's own Profile page into a more
  professional administrative document, with richer, strictly
  child-specific data (class/school year, every linked parent with a
  relation label, real crèche settings) — no new certificate page, no
  child selector, no new PDF library, no schema change.
- **Prompt used**: the user's full "PHASE 16.3 — Professional
  Child-Specific Attestation d'Inscription" specification
  (2026-10-11): redesign only the existing attestation inside the
  child detail page, never add a new page/selector/modal; the current
  `child_id` from the child's own route is the sole, authoritative
  identity driving generation, re-fetched fresh every time — never a
  cached/global child object and never trusting frontend-supplied
  identity data as source of truth; strict child isolation (Child A's
  data must never appear in Child B's PDF); preserve the
  administrative purpose/tone of the old document (crèche
  header/title/formal wording/legal phrase/place-date/signature area)
  but redesign the visual layout to be more professional (navy/dark
  blue + neutral gray + black, thin dividers, balanced margins, no
  childish ornamentation); include class/school year/registration
  number/parents-with-relation-labels/crèche settings when available,
  never fabricate missing data; graceful handling of 0/1/many parents
  without assuming exactly one father and one mother; no child photo;
  respect existing `CHILDREN` permission gating; do not create noisy
  audit events for previews; reuse the existing `printpdf`-based PDF
  subsystem and settings/logo-resolution helpers; prefer zero schema
  change; a child-specific, Windows-safe Save-As filename; 35 required
  test scenarios with emphasis on child isolation; a mandatory 4-file
  documentation update; and a required 38-section final report.
- **Source-code verification before writing any code**: read
  `attestation.rs` in full (confirmed it read `CRECHE_INFO`/
  `CURRENT_SCHOOL_YEAR` directly, with no parent/class/registration
  -number content at all); read `pdf_service.rs`'s existing
  `resolve_creche_header`/`load_creche_settings_logo` helpers and
  confirmed `receipt.rs` already used them correctly while
  `attestation.rs`/`card.rs` did not (receipt.rs's own doc comment
  said so explicitly); read `creche_settings.rs` (confirmed no `city`
  field exists); read `receipt.rs` in full as the DTO/layout template
  to mirror; read `child_parent_repository.rs`/`parent_repository.rs`
  (confirmed `get_child_parents` already returns every linked parent,
  while the receipt's own resolution only ever takes the first one via
  `.next()` — not reusable as-is for a multi-parent requirement); read
  `models/class.rs` (confirmed `school_year: String` is per-class,
  free text, a genuinely child-specific value distinct from the
  hardcoded placeholder); read `pdf_commands.rs` in full (confirmed
  `open_child_attestation`/`save_attestation_as` already resolve
  everything from `child_id` alone, already call
  `auth::require_view(&auth, &conn, Module::Children)`, and — contrary
  to this phase's own "possible Windows bug" caution — the shared
  `open_generated_document` helper already uses the cross-platform
  `tauri-plugin-opener`, so no OS-specific fix was needed there);
  confirmed no `AuditAction`/`AuditModule` value exists for a PDF
  action, so extending the Audit Log for this phase would have meant
  expanding its closed enums — decided against, per the phase's own
  explicit caution.
- **Data resolution** (`pdf_service::generate_attestation_pdf`): now
  fetches, per `child_id`, the child row, its *current* class (if
  `class_id` is set), every linked parent (resolved via
  `child_parent_repository::get_child_parents` + one
  `parent_repository::get_parent_by_id` per link, dangling links
  silently skipped rather than fabricated), and `creche_settings` —
  then calls the new pure `attestation::resolve_attestation_data` to
  build one `AttestationData` DTO, mirroring `receipt.rs`'s own
  "already-resolved DTO, rendered by a layout module that performs no
  I/O" split.
- **School year resolution**: the child's current class's own
  `school_year` column when a class is assigned; the existing
  `CURRENT_SCHOOL_YEAR` constant otherwise (documented as this phase's
  own resolution strategy, since no canonical per-child alternative
  exists without a class).
- **Parent/guardian resolution**: every linked parent, not just the
  first — `attestation::relation_label_fr` maps the two relation
  values the current UI creates ("Father"/"Mother") to "Père"/"Mère",
  and a third known legacy value ("Guardian") to "Tuteur/Tutrice
  légal(e)"; any other free-text relation prints as-is rather than
  being guessed at or dropped.
- **Crèche identity migration**: `attestation.rs` now calls the same
  `resolve_creche_header`/`load_creche_settings_logo` helpers
  `receipt.rs` already used, instead of reading `CRECHE_INFO`
  directly — logo preference order: administrator-uploaded settings
  logo, then the bundled resource logo, same as the receipt.
  `card.rs` was deliberately left untouched (out of scope — "do not
  alter Carte enfant").
- **Disclosed gap**: `creche_settings` has no dedicated "city" column
  (only a combined `address` string), so the "Fait à [Ville]" line
  still resolves to the hardcoded `CRECHE_INFO.city` — every other
  header field already prefers the real setting; flagged as a future
  Settings-phase candidate, not faked by parsing the address string.
- **Visual redesign** (`attestation.rs`'s `build_attestation_page`,
  rewritten): navy accent color for the crèche name/title, a navy
  divider rule under the header, a thin neutral-gray divider under
  the title/reference line, 11pt body text, a centered bold child-name
  highlight, an optional "Responsable(s) légal(aux)" block only when
  parents exist, and a signature/stamp area pinned near the bottom
  ("La Direction" / "Signature et cachet de la crèche") — no photo, no
  cartoon styling.
- **New shared helper**: `text_layout::wrap_text_to_width` — greedy
  word wrap to a given mm width, never splitting a single word, used
  by two new local render helpers (`render_wrapped_left`/
  `render_wrapped_centered`) so long names/addresses/the crèche's own
  identity text wrap instead of clipping or overlapping the signature
  area. A small `ParagraphStyle` struct (font/size/line-height) was
  introduced purely to keep these two helpers under clippy's
  `too_many_arguments` threshold.
- **Filename**: `save_attestation_as` now suggests
  `Attestation_Inscription_<NomEnfant>_<RegistrationNumber>.pdf`, built
  via a new `pdf_commands::sanitize_file_name_component` helper
  (replaces the Windows-forbidden characters `< > : " / \ | ? *` and
  control characters with `_`, collapses whitespace, keeps accented
  French characters). `open_child_attestation`'s internal, fixed,
  per-child-directory-scoped file name is unchanged — only the
  user-facing Save-As suggested name changed. "Voir PDF"/"Télécharger"
  button labels, icons, and click handlers in
  `child-documents-table.tsx` are unchanged.
- **Authorization**: unchanged — both commands still call
  `auth::require_view(&auth, &conn, Module::Children)` as their first
  step, identical to every other PDF command; not modified this
  phase, since source inspection found no bug in it.
- **Audit Log**: deliberately not extended — no action/module value
  exists for a PDF event, and this phase's own brief cautioned against
  unnecessary Audit Log expansion and against auditing a repeatable
  preview action; documented as an explicit non-goal.
- **Files modified** (backend only — no frontend file was touched):
  `services/pdf_service/attestation.rs` (full rewrite: new
  `AttestationData`/`ParentInfo` structs, `resolve_attestation_data`,
  `relation_label_fr`, rewritten `build_attestation_page`),
  `services/pdf_service/text_layout.rs` (+`wrap_text_to_width`),
  `services/pdf_service.rs` (`generate_attestation_pdf` now resolves
  class/parents/settings and calls the new DTO builder; +2 model
  imports), `commands/pdf_commands.rs`
  (+`sanitize_file_name_component`, `save_attestation_as`'s suggested
  file name updated). `card.rs`/`receipt.rs`/`barcode.rs`/
  `image_placement.rs`/`logo.rs` untouched. No migration added — still
  17. No `mod.rs`/`lib.rs`/`Cargo.toml` change — no new module, no new
  dependency.
- **Tests added**: 28 (854 total, up from 826) — 5 in `text_layout.rs`
  (wrap-keeps-short-text-on-one-line, wraps-long-text-into-several
  -width-respecting-lines, never-splits-a-single-word,
  empty-input-returns-one-empty-line, preserves-accented-characters);
  13 in `attestation.rs` (relation-label mapping x2, DTO-builder
  identity/missing-place-of-birth/blank-place-of-birth-treated-as
  -missing/class-school-year-used/placeholder-school-year-fallback
  /zero-parents/two-parents-father-and-mother/dangling-parent-link
  -skipped/blank-phone-treated-as-missing/two-children-fully-isolated,
  plus 2 `build_attestation_page` no-panic smoke tests — minimal data
  and long-names-plus-two-parents); 6 integration tests in
  `pdf_service.rs` (no-class-no-parents, class-plus-two-parents,
  creche-settings-configured, two-children-generate-into-fully
  -separate-files, accented-French-names); 4 in `pdf_commands.rs`
  (`sanitize_file_name_component`: keeps-accents,
  replaces-forbidden-characters, collapses-whitespace,
  different-children-produce-different-output). Command-level
  authorization was not re-tested with a new unit test: the codebase
  has no precedent for unit-testing a Tauri command's `State`-bound
  auth call directly anywhere (verified by inspection — authorization
  itself is tested once, in `auth.rs`), and both attestation commands
  were confirmed, by direct reading, to call the exact same
  already-tested `auth::require_view` pattern as every other PDF
  command, unmodified.
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated
  `pdf_service.rs:482` `for_kv_map` warning present before this phase
  (confirmed by direct reading of the untouched card-PDF test it lives
  in) — one phase-caused warning (`render_wrapped_left`/
  `render_wrapped_centered`'s `too_many_arguments`) was found and
  fixed via the `ParagraphStyle` struct before this report was
  written, per this phase's own "no phase-caused warning is
  acceptable" instruction. `cargo test` — **854/854 passing** (826
  before this phase + 28 new, zero regressions, confirmed by a second
  full run after the clippy fix). `npx tsc --noEmit` clean. `npm run
  build` succeeds (same pre-existing large-main-chunk warning as every
  prior report; this phase touched no frontend file, so the bundle's
  chunk shape is unchanged).
- **Dependencies**: zero new Rust dependencies, zero new npm
  dependencies — still `printpdf` only, no second PDF/date-time
  library.
- **Known limitations**: the `creche_settings` "city" gap above;
  `receipt.rs`'s own older "first linked parent only" shortcut was
  left as-is (out of scope, not this phase's file to redesign);
  `card.rs` still reads `CRECHE_INFO`/the bundled-only logo directly
  (out of scope — "do not alter Carte enfant"); no manual/GUI smoke
  test was performed in this sandboxed, display-less environment —
  disclosed rather than claimed; a real-device checklist is recorded
  in this phase's own final report.
- **Next recommended step**: no further attestation sub-phase is
  queued. Standing menu: migrate `card.rs` onto
  `resolve_creche_header`/`load_creche_settings_logo` (the same
  migration this phase gave `attestation.rs`), add a dedicated `city`
  column to `creche_settings`, Windows desktop notifications, the
  remaining `toErrorMessage` deduplication Health Audit item,
  extending Scheduling/Reports, Settings-configurable
  attendance-anomaly thresholds, or Backup & Restore (Phase 17 — not
  started) — `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 16.4 — First Subscription vs. Renewal Fee Rule

- **Date**: 2026-10-11
- **Phase / Step**: Phase 16.4
- **Objective**: distinguish a child's very first subscription ever
  (charges "Frais d'inscription" + "Frais de livres" + "Frais
  d'abonnement") from any later renewal (charges "Frais d'abonnement"
  only), without changing the existing subscription UI, workflow,
  template, or any unrelated business logic. Before this phase, every
  subscription — including renewals — silently included the plan's
  registration/books fee in both the "Ajouter un abonnement"/
  "Renouveler" dialog's computed total and the printed receipt's
  "Sous-total," because neither surface had ever distinguished first
  -vs-renewal at all.
- **Prompt used**: the user's full "PHASE 16.4 — First Subscription vs.
  Renewal Fee Rule" specification (2026-10-11): backend-authoritative
  classification from the child's own subscription history (never a
  frontend checkbox, never a new user step); a `CANCELLED`/expired
  historical row still counts as real prior history unless the model
  proves otherwise; a plan change or a gap in time never resets "first"
  status; zero schema change preferred (no `is_first_subscription`/
  `is_renewal` column); reuse the existing fee source (plan's
  `registration_fee`/`books_fee`), never a duplicate pricing
  mechanism; preserve the exact existing subscription/receipt UI,
  workflow, and template; preserve existing payment/finance/audit/
  authorization behavior unchanged; 31 required test scenarios; a
  mandatory 4-file documentation update; and a required 31-section
  final report.
- **Source-code verification before writing any code**: read
  `models/child_subscription.rs` (confirmed `ChildSubscriptionStatus`
  is only `ACTIVE`/`CANCELLED` — no separate "voided/never-effective"
  state, so a `CANCELLED` row is a genuinely-created, genuinely
  -assigned subscription, never something to treat as "didn't really
  happen"); read `child_subscription_service.rs`'s
  `assign_subscription_to_child` (confirmed it is the *only* entry
  point for both first-assignment and renewal — already noted by
  Phase 16.2's own audit work — and that `AssignSubscriptionInput` has
  no `amount_paid` breakdown by component, only one opaque frontend
  -computed final total, so there was no existing fee-composition
  tracking to extend); read `assign-subscription-dialog.tsx` and
  `renew-subscription-dialog.tsx` (confirmed `RenewSubscriptionDialog`
  is a thin wrapper reusing the exact same `AssignSubscriptionDialog`,
  and that its `planTotal()` unconditionally added
  registration_fee+books_fee for *both* first assignment and renewal —
  the actual bug); read `child-subscription-section.tsx` (confirmed
  "Ajouter un abonnement" is *always* rendered regardless of whether
  the child has subscription history — a child with real history but
  no *current* subscription would still see "Ajouter," proving the
  button label can never be the classification signal); read
  `pdf_service.rs`'s `generate_child_subscription_receipt_pdf` and
  `receipt.rs` (confirmed the receipt's subtotal always pulled
  `plan.registration_fee`/`plan.books_fee` unconditionally, and that
  `receipt.rs`'s own `if let Some(...)` lines already omit a `None`
  fee cleanly — meaning the fix needed zero template changes); read
  `computeSubscriptionFinancials`/`subscription-detail-dialog.tsx`/
  `subscription-row-detail-dialog.tsx`/`subscriptions-table.tsx`
  (confirmed the "Voir détail" financial breakdown has the exact same
  bug for an already-created subscription, and mapped which of its two
  call sites has the child's full history already in hand — avoiding a
  redundant fetch — versus which one (the cross-child Subscription
  Monitoring row dialog) does not); confirmed via an exhaustive
  project-wide grep for `registration_fee`/`books_fee` that no other
  production code path (Reports, Notifications, Attendance) re-derives
  a fee-based subtotal — every other hit was either the plan's own
  CRUD form/schema (out of scope) or an unrelated test fixture.
- **Classification rule (the one centralized helper)**:
  `child_subscription_repository::is_first_subscription_for_child(conn, child_id, child_subscription_id)`
  — `true` iff no *other* row for the same `child_id` has a smaller
  `id`. `id` is a reliable, stable proxy for "created earlier" here
  (this table's only write path always inserts in real chronological
  order, no bulk-import/backdating feature exists) — and, critically,
  this makes the fact *timeless*: once computed `false` for a row it
  can never later become `true`, even after the child gets more
  subscriptions, since a later insert always receives a strictly
  larger `id`. This is what lets a receipt regenerated long after the
  fact (rule 80: always on-demand, never cached) keep showing the same
  classification forever, with zero stored flag. A simpler "total
  `child_subscriptions` row count for this child" rule (which the
  existing, unrelated `audit_action_for_subscription_count` helper
  already uses, for a *different*, narrower, real-time-only purpose)
  was deliberately **not** reused for this: it would retroactively
  misclassify an old, genuinely-first subscription as a renewal once a
  later one exists, the first time its receipt was ever reopened —
  exactly the kind of historical-immutability bug this phase was
  explicitly told to avoid.
- **Fee resolution (pure, directly-tested)**: `pdf_service::resolve_applicable_fees(is_first_subscription, registration_fee, books_fee)`
  — passes both through unchanged for a first subscription, returns
  `(None, None)` for a renewal. Extracted as its own small function
  (no database/connection/PDF rendering) — the same "pure decision
  function" shape `audit_action_for_subscription_count` already
  established — called from `generate_child_subscription_receipt_pdf`
  immediately after re-deriving the classification.
- **Receipt impact**: `registration_fee`/`books_fee` on the `ReceiptData`
  DTO are now `None` for a renewal, and `subtotal` is computed from
  whichever fees actually apply — `receipt.rs`'s existing conditional
  `if let Some(...)` lines mean the "Frais d'inscription"/"Frais de
  livres" rows simply don't print at all for a renewal, with **zero
  changes to `receipt.rs` itself**.
- **New backend command**: `get_subscription_classification_command(child_subscription_id)`
  → `child_subscription_service::classify_existing_subscription` →
  `FIRST_SUBSCRIPTION`/`RENEWAL`, gated by the same
  `auth::require_view(&auth, &conn, Module::Subscriptions)` every
  other subscription read command already uses. Registered in
  `lib.rs`'s `invoke_handler!`.
- **Frontend changes (calculation-only, zero layout/workflow change)**:
  - `AssignSubscriptionDialog` gained one new required prop,
    `hasPreviousSubscription: boolean`; `planTotal()` now excludes
    registration/books fee when `true`. Same fields, same grid, same
    labels, same buttons — only the computed "Total"/"Total à
    payer"/"Montant payé" numbers changed for a renewal.
  - `RenewSubscriptionDialog` always passes
    `hasPreviousSubscription` — renewing an `expiringSubscription` that
    already exists is itself proof of prior history, so no fetch is
    needed there.
  - `ChildSubscriptionSection`'s own direct "Ajouter un abonnement"
    usage passes `history.length > 0` — `history` is already the
    child's complete, backend-returned, unpaginated subscription list
    fetched by that component, so this is a pure display computation
    over already-fetched, backend-sourced data, never a second,
    independent source of truth. The same component also now computes
    `isFirstSubscriptionInHistory(history, currentSubscription.id)`
    (gated on `!historyLoading` to avoid a load-order race) and passes
    it to `SubscriptionDetailDialog`.
  - `computeSubscriptionFinancials` (`subscription-format.ts`) gained
    a required third parameter, `isFirstSubscription: boolean` —
    `subtotal` now excludes registration/books fee when `false`.
    Mirrors `resolve_applicable_fees` on the Rust side exactly.
  - `SubscriptionDetailDialog` gained a new `isFirstSubscription:
    boolean | null` prop (`null` while the caller's own classification
    is still resolving — `financials` stays `null` during that window,
    reusing the component's existing "—" fallback rather than
    flashing a wrong number). The "Frais d'inscription"/"Frais de
    livres" detail cells keep showing the *plan's own* fee definition
    unconditionally (informational, unrelated to this rule) — only
    "Sous-total"/"Remise" and anything derived from them changed.
  - `SubscriptionRowDetailDialog` (the Subscription Monitoring page's
    "Voir détail," which has no access to the child's full history)
    fetches classification via a new hook,
    `useSubscriptionClassification` (mirrors `useChildSubscription`'s
    own "skip while unknown, one lazy fetch per id" shape) — one extra
    fetch per *opened dialog*, never per table row, so this is not an
    N+1 pattern.
  - New files: `hooks/use-subscription-classification.ts`. New
    exports: `getSubscriptionClassification` (`subscriptions-api.ts`),
    `isFirstSubscriptionInHistory` (`subscription-format.ts`),
    `SubscriptionCreationKind` type (`types/subscription.ts`).
- **Backend cannot be bypassed by the frontend**: `AssignSubscriptionInput`
  has no `is_first_subscription`/`is_renewal`/`isRenewal` field at
  all, by construction — there is no parameter through which a caller
  could supply or override this classification. The frontend's own
  `hasPreviousSubscription`/`isFirstSubscription` values only ever
  drive a *preview*/*display* computation; the receipt's actual fee
  lines are independently, authoritatively re-derived server-side from
  real `child_subscriptions` state every time, regardless of what the
  frontend believed.
- **Historical immutability**: no `UPDATE` touches
  `child_subscriptions.amount_paid`/`paid_amount`/`remaining_amount`
  for any existing row, and no migration/backfill was added. A
  receipt is always regenerated fresh on demand (rule 80), never
  cached — so correctly classifying an old row the next time it is
  opened is not "modifying an old receipt"; nothing was ever stored to
  modify in the first place.
- **Authorization/Audit unchanged**: the new command reuses the exact
  existing permission-check pattern; zero existing auth call site
  edited. `assign_subscription_to_child_command`'s own audit wiring
  (`audit_action_for_subscription_count`, Phase 16.2) is untouched —
  it answers a different, narrower, real-time-only question (used only
  for the audit label immediately after an insert) and was
  deliberately *not* reused for this phase's own classification need
  (see "Classification rule" above for why reusing it would have been
  a historical-correctness bug).
- **Files modified** (backend): `models/child_subscription.rs`
  (+`SubscriptionCreationKind`), `repositories/child_subscription_repository.rs`
  (+`is_first_subscription_for_child`), `services/child_subscription_service.rs`
  (+`classify_existing_subscription`), `commands/child_subscription_commands.rs`
  (+`get_subscription_classification_command`), `lib.rs` (+1
  `invoke_handler!` line), `services/pdf_service.rs`
  (+`resolve_applicable_fees`, `generate_child_subscription_receipt_pdf`
  now classification-aware). `receipt.rs`/`card.rs`/`attestation.rs`/
  `financial_transaction_service.rs`/`financial_transaction_repository.rs`
  untouched. No migration added — still 17.
- **Files modified** (frontend): `types/subscription.ts`
  (+`SubscriptionCreationKind`), `api/subscriptions-api.ts`
  (+`getSubscriptionClassification`), `lib/subscription-format.ts`
  (+`isFirstSubscriptionInHistory`, `computeSubscriptionFinancials`
  signature change), `components/assign-subscription-dialog.tsx`
  (+`hasPreviousSubscription` prop, `planTotal` signature change),
  `components/renew-subscription-dialog.tsx` (passes
  `hasPreviousSubscription`), `components/subscription-detail-dialog.tsx`
  (+`isFirstSubscription` prop), `components/subscription-row-detail-dialog.tsx`
  (fetches classification via the new hook),
  `features/children/components/child-subscription-section.tsx`
  (computes and threads both booleans through). New file:
  `hooks/use-subscription-classification.ts`.
- **Tests added**: 19 (873 total, up from 854) — 9 repository tests
  for `is_first_subscription_for_child` (a child's only subscription
  is first; a second is a renewal; a cancelled first still makes the
  next one a renewal; an expired first still makes the next one a
  renewal; a plan change is still a renewal; a gap in time is still a
  renewal; many historical subscriptions all stay correctly ordered;
  two different children's histories never mix); 4
  `classify_existing_subscription` service tests (first/renewal/
  unknown-id-fails-cleanly/two-children-isolation); 3 pure
  `resolve_applicable_fees` unit tests (first passes both through;
  renewal drops both; a plan with no fees defined either way); 5
  `pdf_service.rs` receipt-generation integration tests (first
  -subscription receipt generates cleanly; renewal receipt generates
  cleanly; renewal-after-plan-change still excludes fees; a different
  child with no history still gets first-subscription fees). Existing
  payment/finance/partial-payment/payment-status/authorization/audit
  behavior was verified unchanged by confirming every one of their
  own pre-existing, untouched tests still passes (zero regressions)
  rather than by writing new duplicate tests for already-covered
  behavior.
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated
  `pdf_service.rs:526` `for_kv_map` warning present before this phase
  (confirmed by direct reading of the untouched card-PDF test it lives
  in — this phase introduced zero new clippy warnings). `cargo test` —
  **873/873 passing** (854 before this phase + 19 new, zero
  regressions). `npx tsc --noEmit` clean. `npm run build` succeeds
  (same pre-existing large-main-chunk warning as every prior report;
  main bundle grew by the expected small amount for new feature code,
  no new lazy-chunk boundary crossed).
- **Dependencies**: zero new Rust dependencies, zero new npm
  dependencies.
- **Known limitations**: `SubscriptionDetailDialog`'s financial
  figures briefly show "—" while its own classification fetch/
  derivation is still resolving, reusing the component's existing
  fallback rather than ever flashing a wrong number; no manual/GUI
  smoke test was performed in this sandboxed, display-less environment
  — disclosed rather than claimed; a real-device checklist is recorded
  in this phase's own final report.
- **Next recommended step**: no further subscription-fee sub-phase is
  queued. Standing menu: migrate `card.rs` onto
  `resolve_creche_header`/`load_creche_settings_logo` (Phase 16.3's
  own deferred item), add a dedicated `city` column to
  `creche_settings`, Windows desktop notifications, the remaining
  `toErrorMessage` deduplication Health Audit item, extending
  Scheduling/Reports, Settings-configurable attendance-anomaly
  thresholds, or Backup & Restore (Phase 17 — not started) —
  `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 16.5 — Subscription Financial Consistency & Receipt Verification

- **Date**: 2026-10-11
- **Phase / Step**: Phase 16.5
- **Objective**: a stabilization/audit phase, not a redesign — verify
  that Phase 16.4's first-vs-renewal fee rule is applied identically
  everywhere a subscription financial total is calculated or
  displayed (creation preview, renewal preview, both "Voir détail"
  dialogs, Subscription Monitoring, discount, partial payment,
  remaining amount, payment status, receipt generation, finance
  transaction amount), correcting any inconsistency found — and only
  if found.
- **Prompt used**: the user's full "PHASE 16.5 — Subscription
  Financial Consistency & Receipt Verification" specification
  (2026-10-11): mandatory context restoration from actual source, not
  documentation alone; search every use of `registration_fee`/
  `books_fee`/`total`/`amount_paid`/`remaining_amount`/`discount`/
  `planTotal`/`computeSubscriptionFinancials`/receipt fee rows; reuse
  the centralized Phase 16.4 classification helper, never a second
  implementation; verify (not redesign) discount/partial-payment/
  remaining-amount/payment-status formulas against the correct
  classification-aware base; verify row-relative historical
  classification (never "does the child currently have more than one
  subscription"); verify finance transaction amounts and no
  duplicate transactions; verify no N+1 classification query; zero
  schema change expected; 26 required test scenarios; a mandatory
  4-file documentation update; and a required 28-section final
  report. Explicit directive: "FIX ONLY IF NECESSARY."
- **Source-code verification before writing any code**: ran an
  exhaustive project-wide grep for every real (non-test-fixture) use
  of `registration_fee`/`books_fee` across both `src-tauri/src` and
  `src` — found exactly two real fee-composition calculation sites in
  the entire codebase (`pdf_service::resolve_applicable_fees` for the
  receipt; `AssignSubscriptionDialog::planTotal`/
  `computeSubscriptionFinancials` for the frontend preview/detail
  views), both already classification-aware since Phase 16.4; every
  other hit was the Subscription Plan's own CRUD form/schema/detail
  card (editing the plan's *definition*, never a specific child's
  applicability) or a test fixture. Re-read
  `financial_transaction_service.rs::register_subscription_payment`
  and `financial_transaction_repository.rs::get_subscription_payment_snapshot`
  in full — confirmed neither ever reads `registration_fee`/
  `books_fee`: both advance `paid_amount`/`remaining_amount`/
  `payment_status` purely arithmetically from whatever `amount_paid`
  was recorded at creation time, meaning Phase 16.4's single upstream
  fix was structurally sufficient for the entire downstream payment
  pipeline. Re-read `complete-payment-dialog.tsx` — confirmed it takes
  `remainingAmount` as a prop (sourced from the already-correct
  `child_subscriptions.remaining_amount`) and never recomputes a
  total itself. Re-read `assign-subscription-dialog.tsx`,
  `subscription-detail-dialog.tsx`, `subscription-row-detail-dialog.tsx`,
  and `child-subscription-section.tsx` in full (not from memory, per
  this phase's own "do not trust documentation alone" instruction,
  even though this session had just written them in Phase 16.4) — all
  four confirmed already fully consistent and correctly wired. Re-read
  `subscriptions-table.tsx` — confirmed the Subscription Monitoring
  table itself never calls `useSubscriptionClassification`; only
  `SubscriptionRowDetailDialog` does, lazily, once per *opened*
  dialog, never per table row (no N+1).
- **Audit outcome: zero consistency defects found.** Phase 16.4 had
  already correctly fixed every real calculation site the first time;
  this phase's job became proving that positively with new tests
  rather than fixing anything. **No business-logic file was modified
  this phase** — `pdf_service.rs`/`child_subscription_service.rs` only
  gained new test functions, nothing else changed in either file (or
  any other `.rs`/`.ts`/`.tsx` file).
- **New tests added** (6, all in already-existing files, no new file
  created): 4 pure tests in `pdf_service.rs`
  (`first_subscription_base_total_includes_all_three_fees`,
  `renewal_base_total_is_subscription_fee_only`,
  `first_subscription_discount_is_computed_from_the_full_base_total`,
  `renewal_discount_is_computed_from_the_subscription_fee_only_base_total`
  — concrete-number proofs mirroring the receipt's exact
  `subtotal`/`discount` arithmetic: first subscription 8000+2000+1500
  = 11500 base, 1000 discount off a 10500 final amount; renewal 8000
  base only, 500 discount off a 7500 final amount); 2 end-to-end
  integration tests in `child_subscription_service.rs`
  (`first_subscription_and_its_renewal_each_track_partial_payment_against_their_own_correct_total`,
  `first_subscription_and_its_renewal_each_reach_paid_status_against_their_own_correct_total`
  — each creates a first subscription *and* its renewal for the same
  child using a plan with real fees, asserts both classifications
  simultaneously via `is_first_subscription_for_child`, and confirms
  `paid_amount`/`remaining_amount`/`payment_status`/transaction-count
  are each correctly independent and never cross-contaminate between
  the two rows).
- **Deliberately not added**: a new frontend/TypeScript test runner —
  this project has never had one (`package.json` has no `test`
  script, confirmed by direct inspection), so frontend calculation
  correctness continues to be verified by direct source reading plus
  the Rust-side tests of the mirrored formula, the same convention
  every prior phase's necessarily-duplicated Rust/TS display logic
  (e.g. `isSubscriptionExpired`) has always relied on. Adding one now
  would have been a new dependency this phase's own brief explicitly
  prohibited.
- **Files modified**: `src-tauri/src/services/pdf_service.rs` (+4
  tests only), `src-tauri/src/services/child_subscription_service.rs`
  (+2 tests only, +1 small test-only helper
  `create_test_plan_with_fees`). No other file touched — confirmed by
  the production frontend build producing the exact same output
  bundle file hashes as Phase 16.4's own build.
- **Files created**: none.
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated
  `pdf_service.rs:526` `for_kv_map` warning present before this phase
  — zero phase-caused warnings. `cargo test` — **879/879 passing**
  (873 before this phase + 6 new, zero regressions). `npx tsc
  --noEmit` clean. `npm run build` succeeds, producing byte-identical
  chunk hashes to the prior phase's build (proof no frontend file
  changed).
- **Dependencies**: zero new Rust dependencies, zero new npm
  dependencies.
- **Known limitations**: unchanged from Phase 16.4 — `SubscriptionDetailDialog`'s
  financial figures briefly show "—" while classification is still
  resolving (existing fallback, never a wrong number); no manual/GUI
  smoke test was performed in this sandboxed, display-less
  environment — disclosed rather than claimed.
- **Next recommended step**: no further subscription-consistency
  sub-phase is queued — the audit found nothing left to fix. Standing
  menu: migrate `card.rs` onto `resolve_creche_header`/
  `load_creche_settings_logo`, add a dedicated `city` column to
  `creche_settings`, Windows desktop notifications, the remaining
  `toErrorMessage` deduplication Health Audit item, extending
  Scheduling/Reports, Settings-configurable attendance-anomaly
  thresholds, or Backup & Restore (Phase 17 — not started) —
  `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 17 — Secure Automatic Backup & Restore

- **Date**: 2026-10-12
- **Phase / Step**: Phase 17
- **Objective**: a production-quality, offline-first automatic and
  manual Backup & Restore system — weekly automatic backups (one
  complete local copy, one independently-verified copy on a
  user-selected external USB drive), Windows/macOS support, covering
  SQLite plus every persistent application-managed file, safe
  restoration, and never deleting a backup without an explicitly
  approved retention policy — all within the existing Settings area,
  with zero redesign of the current UI/UX, business logic, or
  low-end-hardware performance.
- **Prompt used**: the user's full "PHASE 17 — Secure Automatic
  Backup & Restore" specification (2026-10-12): weekly interval, two
  independently-tracked destinations (local + USB), startup catch-up
  plus a lightweight while-open periodic check, no OS-level
  background service, SQLite's own online backup API (never a raw
  file copy), a portable versioned archive format with a manifest/
  checksums/path-traversal protection, no encryption required but
  the limitation must be disclosed if deferred, a twice-confirmed
  manual restore with a recoverable safety snapshot and no
  replacement of an active database, no automatic deletion of any
  successful archive ever, RBAC-restricted restoration, 38 required
  test scenarios, and a mandatory 4-file documentation update plus a
  26-section final report. Explicit directive: never claim Windows/
  macOS hardware verification without actually testing.
- **Source-code verification before writing any code**: read
  `database/mod.rs`/`connection.rs` (confirmed the exact
  `database/creche.sqlite` path and the single long-lived
  `Mutex<Connection>` `DbState`); read `photo_service.rs`/
  `certificate_service.rs`/`parent_document_service.rs`/
  `employee_document_service.rs`/`employee_photo_service.rs`/
  `creche_settings_service.rs` in full to determine the *actual*,
  authoritative persistent-storage layout (`media/children/<id>/`,
  `media/employees/<id>/`, `media/creche/`, `documents/children/<id>/`
  — excluding its own `generated/` subfolder — `documents/parents/<id>/`,
  `documents/employees/<id>/`) rather than assuming a hardcoded
  directory list; read `models/permission.rs`/`auth.rs` (confirmed
  `Module::Settings` already exists and `auth::require_admin` is a
  separate, matrix-independent hard gate, the same one Audit Log/
  User Management already use); read `models/audit.rs` (confirmed
  the `audit_logs` table's `action`/`module` columns are
  `CHECK`-constrained in migration 0017 — extending them would need
  a second migration touching an already-shipped table's constraint,
  judged unnecessary risk for this phase when the existing generic
  `CREATE`/`UPDATE` + `SETTINGS` module already fit cleanly); checked
  this sandboxed environment's actual network access (`cargo add
  --dry-run`) before committing to any new Rust dependency, and
  confirmed `libc`/`windows-sys`/`sha2`/`serde_json` were already
  present as *transitive* dependencies (so promoting them to direct,
  narrowly `cfg`-gated ones adds no new compiled weight) before
  deciding which ones were safe/cheap to add; confirmed
  `rusqlite::Connection::backup` (the `backup` Cargo feature) exists
  and its exact signature by reading the crate's own extracted
  source directly, rather than guessing; confirmed the `zip` crate's
  actual feature flags (`deflate` vs. the misleadingly-named
  `deflate-flate2`, which does *not* by itself pull in a usable
  codec) by reading its `Cargo.toml` directly after an initial wrong
  guess failed to compile.
- **Backend architecture**: a new `services/backup_service/` module
  tree (mirroring the existing `pdf_service/` split-into-focused
  -files precedent) — `snapshot.rs` (SQLite Online Backup API +
  integrity verification), `manifest.rs` (the versioned manifest
  struct), `archive.rs` (zip build/read/verify/safe-extract, SHA-256
  streaming hash, the `.part`-then-rename atomic-write pattern), and
  `destination.rs` (local/USB destination validation, the USB
  identity-token marker, free-disk-space lookup) — orchestrated by
  `services/backup_service.rs` itself. New
  `repositories/backup_repository.rs` (the `backup_settings`
  singleton + `backup_runs` history), `models/backup.rs`, and
  `commands/backup_commands.rs` (6 new commands).
- **Testability refactor made mid-phase**: the USB-copy logic was
  originally written taking `&tauri::State<DbState>` directly (to
  read/write the identity token inline), which would have made it
  completely untestable without a Tauri runtime harness this project
  has never used in any prior phase. Refactored into a pure,
  State-free `copy_archive_to_usb_destination` (takes the
  already-known identity token as a plain parameter, returns whether
  a new one needs to be persisted) plus a thin, State-aware
  `try_copy_archive_to_usb` wrapper that supplies/persists it — this
  is what made the disconnected-USB/identity-mismatch/collision/
  success test scenarios possible at all, and is a reusable pattern
  for any future State-touching logic that needs the same treatment.
- **A real bug was caught by this refactor's own new tests before
  shipping**: the USB destination's own backups subdirectory name
  was computed via `"backups/local".rsplit('/').next()`, intended to
  mean "backups" but actually evaluating to `"local"` (the *last*
  segment of a reverse split, not the first) — a genuine production
  bug that would have silently written USB copies into the wrong
  subfolder. Caught by
  `copy_archive_to_usb_destination_refuses_to_overwrite_an_existing_archive_of_the_same_name`
  failing for the "wrong reason" (the collision file landed in a
  directory the function never actually wrote to); fixed by
  replacing the clever-but-wrong derivation with a plain, explicit
  `USB_BACKUPS_SUBDIR` constant.
- **A second correctness pass was needed on message language**: this
  phase's own first draft used French strings inside several
  `AppError::Validation`/`AppError::Database` messages (e.g. "une
  sauvegarde est déjà en cours," "espace insuffisant sur la clé
  USB") — a genuine deviation from this project's own established
  convention (confirmed by grepping existing services:
  `child_service.rs`'s own validation messages are English, e.g.
  "class not found," "page must be at least 1" — rule 5's "internal
  code language: English only" applies to these message strings too,
  not just identifiers). All such strings were rewritten in English
  to match; French strings remain correct and expected only in
  user-facing *audit* `entity_label`/`details` text (rule 157's own
  precedent, e.g. "Finance: Aucun accès → Lecture"), which this
  phase's own audit calls ("Sauvegarde locale créée avec succès," …)
  correctly still use.
- **Weekly scheduler**: a native `std::thread::spawn` loop, started
  once from `lib.rs`'s `.setup()` hook after `database::init`
  succeeds — checks `backup_repository::is_backup_due` (computed
  entirely via SQLite's own `julianday('now')` arithmetic, the same
  "let SQLite do date math" convention `compute_end_date` already
  established) immediately once, then every hour thereafter via
  `std::thread::sleep`. No `tokio`/async runtime dependency was
  added; no OS-level service or scheduled task was installed, per
  the phase's own explicit instruction. Both the scheduler and the
  manual "Créer une sauvegarde maintenant" command call the exact
  same `backup_service::create_backup` engine, parameterized only by
  `BackupRunKind::Scheduled`/`Manual`.
- **Restore activation protocol**: `recover_or_activate_pending_restore`
  runs once at the very start of `lib.rs`'s `.setup()` hook, *before*
  `database::init` ever opens a connection — the only moment this
  application considers it safe to replace `database/`/`media/`/
  `documents/` wholesale. Handles three states idempotently: no
  marker (normal startup, no-op); marker present with live
  directories still in place (perform the swap: rename each live
  directory to a `.pre-restore` sibling, never auto-deleted, then
  rename the staged directories into the now-empty live names);
  marker present with a `.pre-restore` sibling but a *missing* live
  directory (a previous activation attempt was interrupted by a
  crash partway through — roll back by renaming the sibling back).
- **Crash recovery for backups themselves** (distinct from restore
  activation): `backup_repository::mark_interrupted_runs` sweeps any
  `backup_runs` row still showing `local_status = 'RUNNING'` on the
  very next startup and marks it `INTERRUPTED` — a backup that was
  itself mid-run when the application crashed or was force-closed
  can never finish on its own and must never be left looking
  "in progress" forever.
- **Audit**: backup creation and restore staging reuse the existing,
  unmodified `AuditAction::Create`/`AuditAction::Update` +
  `AuditModule::Settings` (entity types `"BACKUP"`/`"BACKUP_RESTORE"`)
  — no new audit action/module was added, since extending the
  closed, `CHECK`-constrained enum would have required a new
  migration touching the already-shipped `audit_logs` table, judged
  unnecessary risk when the existing generic actions already fit.
  Only the archive's own file name is ever recorded in `details` —
  never file contents, never a full path.
- **UI**: a new "Sauvegarde et restauration" `BackupSettingsCard`
  added to the *existing* `/settings/creche` page (no new route, no
  new nav item) — auto-backup toggle, local/USB destination pickers
  (native folder dialog, `directory: true`), last-success timestamps,
  next-due date (with an overdue indicator), available disk space,
  latest-run status badges, a bounded recent-history list, "Créer
  une sauvegarde maintenant," and "Restaurer une sauvegarde." Restore
  is its own `RestoreBackupDialog`, a strictly linear 4-step flow
  (pick+verify → review → explicit "this replaces all data" warning
  → stage → a separate final "Redémarrer maintenant" click) — no
  single click ever triggers anything destructive.
- **Files created** (backend):
  `database/migrations/0018_create_backup_tables.sql`,
  `models/backup.rs`, `repositories/backup_repository.rs`,
  `services/backup_service.rs`,
  `services/backup_service/{snapshot,manifest,archive,destination}.rs`,
  `commands/backup_commands.rs`.
- **Files created** (frontend): the entire `src/features/backup/`
  feature tree (`types/backup.ts`, `api/backup-api.ts`,
  `lib/backup-format.ts`, 5 hooks, `components/backup-settings-card.tsx`,
  `components/restore-backup-dialog.tsx`).
- **Files modified** (backend): `database/mod.rs`/`migrations.rs`
  (+`migration_count`), `models/mod.rs`, `repositories/mod.rs`,
  `services/mod.rs`, `commands/mod.rs` (registration lines only),
  `lib.rs` (startup restore-recovery call, `BackupRunningState`
  management, the scheduler thread, 6 new `invoke_handler!` lines),
  `Cargo.toml` (+`zip`, `sha2`, `serde_json`, `rusqlite`'s `backup`
  feature, target-gated `libc`/`windows-sys`).
- **Files modified** (frontend):
  `features/settings/pages/creche-settings-page.tsx` (+`BackupSettingsCard`,
  no other change to the existing crèche-identity form/view).
- **Tests added**: 61 new across `backup_repository.rs` (singleton
  settings, due-date calculation via `julianday`, run lifecycle,
  interrupted-run sweep, local/USB leg independence),
  `backup_service/snapshot.rs` (standalone snapshot creation, row
  capture, WAL-mode source, integrity-check rejection of a
  non-database file), `backup_service/archive.rs` (hashing,
  recursive file walk, archive build/no-overwrite, verify
  -ok/not-a-zip/tampered-hash-mismatch/missing-manifest-entry,
  path-traversal rejection, safe extraction, `classify_io_error`'s
  `StorageFull` mapping), `backup_service/destination.rs` (write
  -probe validation including a Unix-only read-only-directory
  variant, identity token generation/round-trip/mismatch detection,
  free-disk-space lookup), and `backup_service.rs` itself (backup
  -status aggregation, the running-guard's own concurrency
  prevention, archive file-name collision-safety, the full USB-copy
  pure-logic surface — success/fresh-token/existing-token/
  disconnected/identity-mismatch/name-collision — schema
  -incompatibility rejection/acceptance, and all three pending
  -restore-activation states: no-op, activate, and crash rollback).
- **Deliberately not simulated**: a genuine `ENOSPC`/disk-full
  condition (not portably reproducible in an automated test without
  actually filling a disk) — covered instead at the deterministic
  `classify_io_error` mapping level, which is the one place that
  decision is made; true removable-USB-hardware detection (no real
  USB device was available in this environment — the USB leg's own
  logic was fully exercised using a real temporary directory standing
  in for "the drive"); and the Windows-specific disk-space branch
  (never compiled on this non-Windows development machine at all —
  see Known Limitations).
- **Verification**: `cargo check` clean. `cargo clippy --all-targets`
  clean except the same 1 pre-existing, unrelated
  `pdf_service.rs:526` `for_kv_map` warning every prior phase has
  already noted — one phase-caused warning (a `match`-for-single
  -pattern lint in a new test) was found and fixed before this report
  was written. `cargo test` — **940/940 passing** (879 before this
  phase + 61 new, zero regressions).
  `cargo fmt --check` reports pre-existing formatting differences
  across the large majority of this project's `.rs` files (confirmed
  via `auth.rs`, untouched this phase, already failing it) — this
  project has never enforced rustfmt; not a phase-caused regression,
  and reformatting ~90 unrelated files was judged far outside this
  phase's scope. `npx tsc --noEmit` clean. `npm run build` succeeds.
  `npm audit` reports 12 pre-existing vulnerabilities, all in
  dev-tooling (`shadcn`/`ts-morph`) — zero new npm dependencies this
  phase.
- **Dependencies**: new direct Rust dependencies `zip`, `sha2`,
  `serde_json` (re-added — removed as unused in the 2026-09-30 Health
  Audit, now genuinely needed for the manifest), plus `libc`
  (`cfg(unix)` only) and `windows-sys` (`cfg(windows)` only) for the
  disk-space display feature — all five were already present as
  *transitive* dependencies before this phase, so none adds new
  compiled weight to either platform's binary. `rusqlite` gained its
  `backup` Cargo feature (no new crate, a feature flag on an existing
  one). Zero new npm dependencies.
- **Known limitations**: the Windows disk-space branch
  (`GetDiskFreeSpaceExW`) has never been compiled or tested on an
  actual Windows machine in this sandboxed, macOS-only development
  environment — disclosed, not hidden; nothing safety-critical
  depends on it (every real write is already protected by the
  atomic-rename pattern and reactive `StorageFull` handling
  regardless). No real USB hardware was available to test true
  removable-media detection. No encryption was added (explicitly
  permitted to defer) — backup archives remain readable to anyone
  who can access the file. No manual/GUI smoke test was performed in
  this sandboxed, display-less environment — disclosed rather than
  claimed; a real-device checklist is recorded in this phase's own
  final report.
- **Next recommended step**: no further backup/restore sub-phase is
  queued. Standing menu: migrate `card.rs` onto the real-settings/
  logo helpers, add a dedicated `city` column to `creche_settings`,
  Windows desktop notifications, the remaining `toErrorMessage`
  deduplication Health Audit item, extending Scheduling/Reports,
  Settings-configurable attendance-anomaly thresholds, or a future,
  separately-approved backup retention/encryption policy —
  `CLAUDE.md` rule 14 still applies, ask before assuming.

## Phase 17 follow-up — "Sauvegardes" sidebar navigation fix (2026-10-12)

A strictly limited UI navigation correction requested explicitly as
"not a new phase": the pre-existing "Sauvegardes" sidebar item landed
on `/backups`, an unused route only ever rendering the generic
`PlaceholderPage` — the real, fully working Backup & Restore interface
(Phase 17) was reachable only via "Paramètres." Fixed by repointing
the nav item at the same `/settings/creche` route "Paramètres" already
uses, so both now open the exact same page and the exact same
`BackupSettingsCard`/`RestoreBackupDialog` components, unchanged.

- **Files modified** (2 total, both frontend, nothing under
  `src-tauri/`):
  - `src/config/navigation.ts` — "Sauvegardes" `NavItem.to` changed
    from `/backups` to `/settings/creche`; added `module: "SETTINGS"`
    to match "Paramètres"'s own existing gate (sidebar-visibility
    only — `RouteGuard` and every backend command's `auth::require_*`
    check already enforced the real authorization).
  - `src/components/layout/app-sidebar.tsx` — nav-list React `key`
    changed from `item.to` to `item.label` (on both the `<Link>` and
    the collapsed-mode `<Tooltip>`), made necessary because two items
    now legitimately share one `to` value; `label` is unique across
    every entry.
- **App.tsx required no change**: its placeholder-route
  auto-generation filter already excluded `/settings/creche`, so the
  orphaned `/backups` placeholder route is automatically no longer
  linked from anywhere once the nav item's `to` changed — no new
  route, no duplicate backup interface.
- **Backup engine, scheduler, manual backup, USB replication, archive
  verification, restore activation, migrations, storage paths, and
  the two backup React components' own internal logic/design**: all
  untouched.
- **Disclosed side effect**: `AppSidebar`'s highlight check
  (`pathname === item.to`) means "Sauvegardes" and "Paramètres" both
  show active while on `/settings/creche` — accepted as a minor,
  cosmetic consequence of the smallest-possible-change approach rather
  than adding route-level logic to tell the two entry points apart.
- **Verification**: `npx tsc --noEmit` — clean. `npm run build` —
  clean (pre-existing >500kB chunk-size notice only, unrelated to this
  change). Full `cargo test` re-run to confirm the existing backend
  baseline is unaffected (expected and confirmed unaffected, since no
  `src-tauri/` file was touched). No new automated frontend test was
  added — this project has no frontend test runner (`package.json`
  has no `test` script, no `vitest`/`jest`/testing-library dependency)
  — introducing one for a single nav-config value would be
  disproportionate to this fix's own scope; disclosed rather than
  silently skipped.
- Not committed; no push. Stopped immediately after this correction,
  per explicit instruction.

## Dashboard "Groupes" Count Fix (2026-10-12)

A small, targeted bug fix, explicitly not a new phase: the Dashboard's
"Groupes" stat card showed a hardcoded `GROUPS_PLACEHOLDER_VALUE = 6`
constant instead of the real number of rows in `classes` — a real
table that has existed since Phase 10.2, simply never wired up to this
card in any phase since. The user reported the mismatch directly (3
real groups on their machine, Dashboard showing 6).

- **Files modified** (5 total):
  - `src-tauri/src/repositories/class_repository.rs` — added
    `count_classes(conn) -> rusqlite::Result<i64>` (`SELECT COUNT(*)
    FROM classes`, no filter — `classes` has no archived/status
    column, a class is hard-deleted not archived, so an unfiltered
    count is already correct) + 3 new tests.
  - `src-tauri/src/services/child_service.rs` — added a `count_classes`
    wrapper (same shape as the existing children-counting wrappers),
    called from `get_dashboard_stats`, which now also returns
    `groups_count` + 4 new tests + 1 updated existing assertion.
  - `src-tauri/src/models/dashboard.rs` — added `groups_count: i64` to
    `DashboardStats`; rewrote its doc comment (previously explained
    why the field deliberately didn't exist).
  - `src/features/dashboard/types/dashboard.ts` — added `groups_count:
    number`.
  - `src/pages/dashboard-page.tsx` — removed the
    `GROUPS_PLACEHOLDER_VALUE` constant; "Groupes" `StatCard` now
    renders `stats.groups_count`. No layout/design/other-stat change.
- **Reused rather than duplicated**: the counting approach mirrors the
  project's existing `count_all_children`/`count_active_children`
  wrapper pattern exactly, and the cross-module repository read
  (`child_service` reading `class_repository` directly) mirrors the
  precedent `class_service.rs` already set reading `child_repository`.
  No second "count classes" query was written anywhere.
- **Refresh on return to Dashboard required no code change** —
  `useDashboardStats` already re-fetches on every mount, uncached.
- **Permission scope deliberately unchanged**: still gated on
  `Module::Children` `VIEW` only, the same gate that already showed
  this card (as a fake number) to every such user regardless of their
  `Classes` permission — real data now flows through that same
  existing gate rather than adding a second permission check for one
  plain count. Disclosed as a deliberate choice, not an oversight.
- **Verification**: `npx tsc --noEmit` — clean. `npm run build` —
  clean. `cargo test` — **947/947 passing** (940 existing + 7 new: 3 in
  `class_repository.rs`, 4 in `child_service.rs`). No Classes/Groups
  CRUD logic, migration, or unrelated module (Subscriptions,
  Attendance, Finance, Backup & Restore) was touched.
- Not committed; no push. Stopped immediately after this correction,
  per explicit instruction.

## Backup & Restore Baseline Audit (2026-10-12)

Test-first audit triggered by a user report: on a Windows installer
build, "Choisir et vérifier" in "Restaurer une sauvegarde" closes the
native file picker but the dialog stays on the same step, no error,
no progress — "do not assume the feature is broken on every platform."

- **Audit method**: traced the complete pick → verify → stage →
  restart-activation call chain in source
  (`restore-backup-dialog.tsx`/`backup-api.ts`/`backup_commands.rs`/
  `backup_service.rs`/`archive.rs`), then read the actual installed
  `tauri-plugin-dialog` 2.7.3 and `tauri-plugin-fs` 2.5.2 Rust crate
  source directly (not documentation) to settle whether the `open`
  dialog command's return shape could differ by platform. Finding:
  `OpenResponse`/`FilePath` are both `#[serde(untagged)]` and the
  non-multiple/non-directory code path (`dialog_builder.blocking_pick_file()`)
  is identical, compiled-the-same, cross-platform Rust — a single file
  pick always resolves to a plain string (or `null` on cancel) with no
  platform-dependent shape. Also confirmed: `archivePath` → Rust
  `archive_path` camelCase mapping is correct; the `dialog:default`
  capability is baked in identically for every target OS; `tauri-plugin-fs`
  isn't even registered as an app plugin (so the dialog command's own
  internal fs-scope call is a harmless no-op); and neither
  `verify_backup_archive`/`archive::verify_archive` nor `stage_restore`
  has an `.unwrap()`/`panic!` reachable from untrusted input — every
  failure path returns a clean `AppError` the frontend's existing
  `catch`/`toast.error` already surfaces.
- **No code-level defect found** in this application's own source for
  the reported symptom. A plausible but **unconfirmed** non-code
  hypothesis: native Windows file dialogs (via `rfd`, underneath
  `tauri-plugin-dialog`) are a known category of COM-threading
  -sensitive API; if the async command's IPC promise never settles at
  all (neither resolves nor rejects) on a specific worker thread, the
  frontend would show exactly this symptom, since there is no loading
  indicator tied to the file-picker step itself. This would be an
  upstream Tauri/`rfd` platform behavior, not a bug in this codebase —
  and it cannot be confirmed or ruled out without reproducing on an
  actual Windows machine, which this macOS sandbox cannot do.
- **Testing performed** (isolated temp fixtures only — never real user
  data): all 61 pre-existing backup/restore Rust tests pass. Added 2
  new end-to-end integration tests to `backup_service.rs`'s test
  module, closing a real pre-existing gap — `stage_restore` itself
  (what `stage_restore_command` actually calls) had zero direct test
  before this audit, only its two inner pieces tested separately with
  hand-built fixtures:
  - `end_to_end_pick_verify_stage_and_activate_restores_sqlite_media_and_documents`
    — a real SQLite file + media + document fixture, built into a real
    archive, run through `verify_backup_archive` → `stage_restore` →
    `recover_or_activate_pending_restore`; confirms live data is
    untouched immediately after staging and only swapped after
    activation, with the pre-restore copy preserved, never deleted.
  - `stage_restore_rejects_an_archive_with_a_tampered_hash_and_never_touches_live_data`
    — confirms a tampered archive is rejected outright with zero
    effect on the live database or marker file.
- **Verification**: `cargo test` — **949/949 passing** (947 + 2 new).
  `npx tsc --noEmit` — clean. `npm run build` — clean. This project
  still has no frontend test runner (unchanged, previously disclosed),
  so the TypeScript side was verified by type-checking, build, and
  manual source review only.
- **Not verified, disclosed rather than assumed**: actual native
  Windows file-picker/WebView2 behavior — requires a real Windows
  machine.
- **Final decision: PARTIAL.** Everything testable in this macOS
  environment passes; no reproducible source-code defect was found;
  the specific reported Windows symptom could not be conclusively
  confirmed or ruled out. **No production code was modified** — only
  2 new regression tests were added. The existing Windows installer
  does not need to be rebuilt on the strength of this audit (nothing
  in the current code was found wrong); a recurrence needs to be
  reproduced and diagnosed on an actual Windows machine.
- Not committed; no push.

## Restore Intermittent Failure: Root Cause Analysis & Fix (2026-10-12)

Follow-up to the audit above: the user reproduced the "Choisir et
vérifier" hang on **macOS as well as Windows**, ruling out the prior
"Windows-only native dialog" hypothesis — this is a real, reproducible
(on this macOS development machine), cross-platform code issue, not a
platform quirk. Two genuine defects found by direct source
inspection, both fixed.

- **Backend — `src-tauri/src/commands/backup_commands.rs`,
  `verify_backup_archive_command`**: the shared `Mutex<Connection>`
  guard was held for the auth check *and* for the entire
  `verify_backup_archive` call that follows it — a call that hashes
  every file in the archive (34 in the user's report) and never
  touches the connection at all. Every sibling backup command
  (`create_backup_command`, `stage_restore_command`) already scopes
  its guard tightly before slow work; this one didn't. While held,
  every other command needing that same connection (the hourly backup
  -scheduler thread, any other page's data fetch) blocks for however
  long verification takes — long enough, for a large or slow-disk
  archive, to look exactly like "the app becomes unresponsive." Fixed
  by wrapping the auth check in its own block so the guard drops
  before `verify_backup_archive` runs. No change to what gets
  verified or how.
- **Frontend — `src/features/backup/components/restore-backup-dialog.tsx`**:
  the "Choisir et vérifier" button was only disabled by `verifying`,
  which only becomes true *after* the native file picker already
  resolves — for the entire time the OS dialog is open (however long
  the user takes), the button stayed clickable, so a second click
  during that window could fire a second, concurrent native dialog
  request. Concurrent native-dialog invocations are a known source of
  platform-level instability, and a plausible explanation for
  "intermittent," "gets worse over a session," "restart fixes it
  temporarily" (each stuck attempt could tie up one of the
  application's limited async worker threads; a restart resets all of
  them). Fixed by adding a `picking` busy flag covering the *entire*
  pick-then-verify sequence (set the instant the button is clicked,
  released in `finally` regardless of outcome) plus a stale-request-id
  guard — the same pattern `useDashboardStats` already uses — so a
  late-resolving pick/verify from an abandoned attempt can never
  corrupt a dialog the user has since closed and reopened. Also
  removed `verifying` from the "Annuler" button's own `disabled`
  condition, so the user can always close the dialog rather than ever
  being trapped waiting on a native call.
- **Explicitly not claimed**: this fix stops our own UI from ever
  issuing a second concurrent native dialog request, and guarantees
  the dialog is never inescapable. It cannot abort an
  already-in-flight native OS dialog call (Tauri exposes no such API),
  so a *single*, non-duplicated dialog call hanging for a reason
  outside this codebase remains an unconfirmed, disclosed possibility
  — not papered over with an arbitrary timeout, which was deliberately
  not added per this investigation's own instruction.
- **Regression tests added** (`src-tauri/src/services/backup_service.rs`):
  `verify_backup_archive_is_safe_to_call_repeatedly_on_the_same_archive`
  (5 sequential calls, archive bytes unchanged throughout);
  `verify_backup_archive_tolerates_many_concurrent_calls_on_the_same_archive`
  (8 threads verifying the same archive simultaneously, no
  panic/deadlock, every result `ok`); `verify_backup_archive_recovers_cleanly_after_a_failed_attempt_on_a_different_file`
  (a failed verify on a bad file never affects a later, valid verify
  on a different one). No automated frontend test exists for the
  React-side fix — no frontend test runner in this project (unchanged,
  previously disclosed) — verified by `npx tsc --noEmit`, `npm run
  build`, and manual trace of every exit path (success, cancel, error,
  close-while-pending).
- **Verification**: `cargo test` — **952/952 passing** (949 + 3 new).
  `npx tsc --noEmit` — clean. `npm run build` — clean. Backup creation,
  the scheduler, USB copy, archive verification/checksum logic, and
  both restore confirmation stages are unchanged in behavior — only
  *when* the connection lock releases and *when* the UI allows a new
  request changed.
- **Final decision: PARTIALLY FIXED.** Two real, demonstrable defects
  were found and corrected on macOS; both are plausible contributors
  to the reported symptom. Whether they fully explain every past
  occurrence, versus a possible residual native-dialog-level cause
  outside this codebase, cannot be proven without reproducing a hang
  live with a debugger attached — not achievable in this investigation.
- **Deployment**: the Windows executable needs rebuilding
  (`cargo tauri build`) to pick up this fix — nothing about the
  already-installed Windows binary was touched by this change.
  Remaining Windows validation (repeating the exact repro, including
  deliberate rapid double-clicks, on the real machine) was not
  possible from this macOS-only environment.
- Not committed; no push.

## Restore Lifecycle Bug: Confirmed Root Cause & Fix (2026-10-12)

The user reproduced the exact same Restore failure *after* the
previous entry's two fixes shipped — stronger evidence than static
review, so that diagnosis was reopened rather than defended. This
time the real root cause was found, fixed, and proven with a real
regression test — the "Do not claim the issue is fixed merely because
tests pass" instruction this investigation opened with turned out to
matter literally: 952 Rust tests and a clean build had already passed
after the previous (insufficient) fix.

- **Root cause, confirmed by direct trace**:
  `src/features/backup/components/backup-settings-card.tsx`,
  `BackupSettingsCard`'s early-return was `if (loading || !status)`.
  `loading` is `true` for *every* background `reload()`, not only the
  true initial load — and the component's own
  `window.addEventListener("focus", ...)` listener (added in Phase 17
  to pick up a scheduler-completed backup while the page is open)
  calls `reload()` on **every native dialog close**, since the
  webview regains OS focus the instant any native picker dismisses.
  That early-return branch never renders `<RestoreBackupDialog>` —
  so every time it fired mid-pick, the dialog **unmounted**,
  discarding whatever the user had just selected and was mid-way
  through verifying. Once the background status refetch resolved
  (fast — a local SQLite read), a **brand-new**
  `RestoreBackupDialog` instance remounted at its initial "pick" step
  (`restoreDialogOpen` itself lives in the parent and survives the
  remount). The original pick/verify promise then resolved and tried
  to update state on the now-unmounted old instance — React silently
  no-ops that, matching "no error, dialog just back at the picker"
  exactly. The two previous fixes (connection-lock scoping in
  `verify_backup_archive_command`, the `picking`/stale-request-id
  guard inside `RestoreBackupDialog` itself) both assumed the dialog's
  own component instance survives the whole pick-verify sequence; it
  does not, so neither could have fixed this — they remain valid,
  independent improvements, just not the fix for this bug.
- **Fix**: `backup-settings-card.tsx` — changed the gate to
  `if (!status)`, and removed `loading` from the hook destructuring
  (no longer read). A background reload — whether from the window-
  focus listener, the "Actualiser" button, or any post-mutation
  reload — now updates `status` in place without ever unmounting the
  already-rendered card or any of its children.
- **This project's first frontend test, ever**:
  `src/features/backup/components/backup-settings-card.test.tsx`.
  Added minimal test infrastructure for it — `vitest`, `jsdom`,
  `@testing-library/react`, `@testing-library/jest-dom` as
  devDependencies; `vitest.config.ts` (kept deliberately separate
  from `vite.config.ts`, the one Tauri actually builds with, so the
  production build config can never be affected); `src/test/setup.ts`;
  a `"test": "vitest run --config vitest.config.ts"` script. The test
  renders `BackupSettingsCard`, opens Restore, clicks "Choisir et
  vérifier" with the native picker call left genuinely pending, fires
  `window`'s `"focus"` event (also leaving the triggered background
  `getBackupStatus` reload genuinely pending — resolving it on the
  same microtask tick as the trigger was tried first and did **not**
  reproduce the bug, since React's automatic batching then never
  actually commits the intermediate "loading" render; a real,
  separately-resolved pending promise was required to match the real
  app's own slower IPC round trip), then resolves the picker and the
  verification, and asserts the verification result is shown.
  **Verified empirically, not just asserted**: temporarily reverted
  the `backup-settings-card.tsx` fix and re-ran this exact test — it
  failed, showing the picker step instead of the result, confirming
  the test actually catches the real bug; restored the fix and
  re-ran — it passed.
- **`npm audit`** reports 12 pre-existing advisories, all inside
  already-present, unrelated dev tooling (`shadcn`'s own dependency
  tree via `ts-morph`/`fast-glob`/`braces`, `@modelcontextprotocol/sdk`)
  — none in `vitest`/`jsdom`/`@testing-library/*`. Not addressed here;
  out of scope for a Restore-only fix.
- **Verification**: `cargo test` — 952/952 passing, unchanged (no
  Rust file touched this round). `npx tsc --noEmit` — clean. `npm run
  build` — clean, identical chunk sizes to before (test files are
  never part of the production bundle). `npx vitest run` — 1/1
  passing.
- **Unchanged, confirmed by inspection and by the existing/unchanged
  Rust test count**: backup creation, the scheduler, USB copy,
  archive/manifest/SHA-256 verification, and both restore confirmation
  stages. No migration, no backend file, and no unrelated module
  (subscriptions, finance, children, parents, employees, attendance)
  was touched.
- **Cross-platform status**: this was a pure React/JavaScript
  lifecycle bug with no platform-specific code involved at all — the
  fix applies identically on macOS and Windows. Real native-dialog/
  WebView2 runtime behavior on an actual Windows machine remains
  **NOT VERIFIED** from this macOS-only environment; only the
  underlying lifecycle bug (now proven and fixed with a real test)
  was in scope here.
- **Deployment**: the Windows executable needs rebuilding
  (`cargo tauri build`) to pick up this fix.
- Not committed; no push.


## Phase 18 — Expense Management / Gestion des charges (2026-10-17)

Objective: a professional charges module integrated into Finance and
the financial reports, without a second ledger. The request's baseline
(Phase 16.4, 873 tests, 17 migrations, "Phase 16.5") was stale; the
real state was Phase 17 done, 952 tests, 18 migrations, so this is
Phase 18 / migration 0019 (the request itself said to use the real
state and report the difference).

- **Key finding**: `financial_transactions` already supports
  `type='EXPENSE'` with `source_type='OTHER'` and `financial_categories`
  already carries EXPENSE categories; the reports already sum both
  sides (`net_balance = revenue − expenses`, rule 107). What was
  missing was only a way to create/manage such rows. So: no `expenses`
  table, no new formula; add the missing columns and a CRUD layer.
  Money stays `REAL` like the ledger (the request's "exact integer"
  suggestion was not adopted — it would have made one feature
  inconsistent with its own table). No separate business reference:
  the row id is formatted `CHG-000042` for display only (the ledger has
  never had references).
- **Schema (0019)**: see PROJECT_STATUS.md. Editing 0001–0018: none.
  `ALTER TABLE ... ADD COLUMN` only; the unique category index is the
  real duplicate guard.
- **Cancellation**: `status` column; every aggregate/list over the
  ledger got an unconditional `status = 'ACTIVE'` condition
  (`financial_report_repository::build_non_date_conditions`,
  `list_financial_transactions`, `get_financial_statistics`); the
  expense commands can only touch the `EXPENSE`/`OTHER` scope, so a
  subscription payment can never be cancelled or given an invoice
  (tested).
- **Attachments**: certificate-service pattern; generated on-disk
  names; stored path re-validated against
  `documents/expenses/<id>/<file>` on every read (tampered paths,
  absolute paths, `..`, other expense ids, other document roots, a
  Windows path — all refused in tests); copy → row → delete-old on
  replace, row-then-file on remove; display name keeps accents, never
  reaches the filesystem; stored path never serialized.
- **Reports**: relabelled to Revenus / Charges / Résultat net; new
  "Charges par catégorie" table; no PDF/export existed so none added.
- **Auth/Audit**: reused `FINANCE`; audit via existing generic actions
  with `AuditModule::Finance`; audit schema untouched.
- **Process notes**: first compile of every backend layer passed; the
  report-level tests (periods, negative/zero/positive net, cancelled
  exclusion, breakdown) all passed first run. A pre-existing flaky
  snapshot test scaffold failed under the larger suite (3/3) — traced
  to a temp-dir name that two parallel tests could share, fixed with an
  atomic counter, 5/5 after. A first cut of the error-message map
  matched a generic "category" needle before the duplicate-name one;
  reordered before it shipped.
- **Verification**: cargo check clean; clippy 1 pre-existing warning
  (`pdf_service.rs`); cargo test 994/994 (952 + 42); tsc clean; vitest
  7/7 (+5); build clean (main chunk 1,075 KB → 903 KB as Rollup moved
  the shared Select into its own chunk).
- **Not verified**: no GUI session — manual smoke checklist not run;
  native pickers / OS viewer unexercised; Windows untested.
- Not committed; no push. Stopped after the final report, per the
  request.


## Phase 19 — Cash Register Management / Gestion de la caisse (2026-10-17)

Objective: a professional caisse (open → movements → close) inside
Finance, without a second ledger, treating cash movement and financial
impact as different things. Baseline matched (Phase 18, 19 migrations,
994 Rust + 7 frontend tests).

- **Cash vs financial impact**: a cash movement only *references* a
  ledger row. Opening fund, deposits, withdrawals, manual movements and
  the closing difference never touch Revenus / Charges / Résultat net
  (tests assert the ledger row count and report totals are unchanged).
  Bank-transfer / card / unspecified payments never move the cash.
- **Prerequisite gap**: charges had no payment method, so "cash expense"
  was unidentifiable; added an optional method to the Phase 18 charge
  form/service/repo (existing rows stay NULL = not cash).
- **Schema (0020)**: two tables, a partial unique index for one OPEN
  session, a UNIQUE `financial_transaction_id` as the duplicate guard,
  CHECKs tying direction to type and requiring a source transaction only
  for automatic types, and three triggers freezing a CLOSED session and
  its movements. Tested: populated 19→20 upgrade, second startup,
  FK-clean, full rollback when the migration fails midway, constraint
  behaviour.
- **Automatic linking**: `sync_transaction_cash_effect`, idempotent,
  called after payment creation and charge create/edit/cancel; failures
  are logged and never fail the already-committed payment/charge (the
  row then shows as unassigned). No open session → not attached
  (reported); unassigned detection ignores rows older than the first
  session ever opened.
- **Closure semantics**: figures recomputed inside the closing
  transaction; stored as a snapshot; closed theoretical balance read from
  the snapshot. **Historical protection**: movements of a closed session
  are never altered by later edits/cancellations of their source (the
  cash really moved then); proven both at service level and by direct SQL
  attempts being rejected by the triggers.
- **Audit**: inside `cash_service`, same transaction as the mutation
  (rolled back together if either fails; test confirms a rejected open
  leaves no audit row). Generic actions, entities CASH_SESSION /
  CASH_MOVEMENT; audit CHECK untouched.
- **Decisions**: money stays `REAL` rounded to 2 decimals for balances
  (0.1 + 0.2 reads 0.3); manual movement reason is required; only manual
  movements can be cancelled by hand; ADJUSTMENT is split into IN/OUT so
  direction always comes from the type; the exit/logout warning was not
  attempted (no clean lifecycle hook) and is a documented future item.
- **Process notes**: all backend layers compiled and the 31 first-written
  cash tests passed first run; one compile warning (`mut`) fixed.
- **Verification**: cargo check clean; clippy 1 pre-existing warning;
  cargo test 1030/1030 (994 + 36); tsc clean; vitest 12/12 (+5); build
  clean (cash page is its own 24 KB lazy chunk).
- **Not verified**: no GUI session — manual checklist not run; native
  behaviour and Windows untested. Not committed; no push.


## Cash Register regression fix — payments at assignment / renewal (2026-11-07)

Report: Caisse n°8 (fund 3 000 DA, manual in 5 000, cash charge 2 500)
showed `Paiements espèces = 0` although child subscription payments
(7 000 / 9 000 DA) were saved; renewals behaved the same. An older
unassigned charge (CHG-000023) was correctly left alone.

- **Investigation**: compared the working paths (charges; "Compléter le
  paiement") with the failing one. The assign / renew dialog sends
  `paid_now`, and `assign_subscription_to_child` registered that payment
  through `register_subscription_payment` with a **hard-coded
  `payment_method: None`** (its own doc comment said the dialog had no
  method field). A NULL-method ledger row is never CASH, so it is never
  eligible (rule 201). Independently, `assign_subscription_to_child_command`
  never called the cash resync, unlike the other mutation commands. The
  renewal dialog is the same component and command.
- **Fix**: optional `payment_method` on the assign input (validated before
  insert so a bad value cannot leave an orphan subscription), forwarded to
  the existing payment registration; idempotent
  `sync_subscription_payments_cash_effect` called by the command after
  commit; dialog "Mode de paiement" (default Espèces) shown when a payment
  amount > 0. No migration; no pricing, payment, expense, manual-movement,
  opening/closing or report change.
- **Tests (+9, 1030 → 1039)**: 7 000 and 9 000 DA initial cash payments
  (balance 10 000 / 12 000, one movement, attached to the active register,
  responsible user kept, revenue unchanged); renewal (18 000 after
  7 000 + 8 000 on a 3 000 fund); bank / card / other / unspecified never
  move the register; no open register → reported unassigned, closed session
  untouched, no retroactive attachment; repeated resync and a later
  "Compléter" payment → exactly one movement each; invalid method rejected
  with no orphan subscription; JSON backward compatibility; closing balances
  and stays stable; restart persistence on a file database. Per rule 190,
  verified the tests are real: with the hard-coded `None` restored, 6 of
  them fail; with the fix, all pass.
- **Honest limits**: the command glue (one `sync` call) and the dialog are
  not unit-testable without a running Tauri app, so they are covered by
  testing the exact functions the command calls, in its order, plus type
  checking; the manual acceptance test is pending. The earlier Phase 19
  claim that the sync was "called after payment creation" was true only for
  some paths — corrected here and in rule 208.
- **Historical data**: payments registered at assignment / renewal before
  this fix carry no payment method and never reached a Caisse. Not
  repaired (no data was touched); the read-only query to list them is in
  PROJECT_STATUS.md. Repairing them, or the closed sessions they would
  belong to, needs an explicit decision.
- **Verification**: cargo check clean; clippy 1 pre-existing warning;
  cargo test 1039/1039; tsc clean; vitest 12/12; build clean.
- No git repository exists in this project (git commands fail), so no
  commit and no working-tree report. Stopped after the fix and report, as
  instructed.


## CHECKPOINT 2026-11-07 — pre-compaction state preservation (documentation only)

Purpose: preserve the state before automatic context compaction. This
entry writes nothing but documentation; it does not fix, refactor or
continue anything. Earlier entries are untouched.

**Chronology covered by the session (each has its own full entry above)**
1. 2026-10-12 — Sidebar "Sauvegardes" now opens the Settings backup section (nav `to` change; sidebar React key switched to `label`). tsc/build clean, Rust unaffected.
2. 2026-10-12 — Dashboard "Groupes" shows the real `classes` count (`DashboardStats.groups_count`); Rust 940 → 947.
3. 2026-10-12 — Backup & Restore baseline audit: no code defect found; 2 end-to-end tests added (949).
4. 2026-10-12 — Restore intermittent failure, attempt 1: connection lock released before archive verification; `picking` + stale-request guard; 3 tests (952). Later shown not to be the actual root cause.
5. 2026-10-12 — Restore lifecycle bug, real root cause: `BackupSettingsCard` gated its render on `loading || !status`, so every window-focus reload unmounted `RestoreBackupDialog`. Fixed (`!status`); first frontend test infrastructure (vitest) added and verified to fail without the fix (CLAUDE.md 188-190).
6. 2026-10-17 — Phase 18 Expense Management (migration 0019, 994 Rust, 7 vitest). A pre-existing flaky backup test scaffold (temp-dir collision) fixed with a counter.
7. 2026-10-17 — Phase 19 Cash Register (migration 0020, 1030 Rust, 12 vitest). Charges gained an optional payment method.
8. 2026-11-07 — Cash regression: payments taken at assignment/renewal never reached the Caisse (hard-coded NULL method + no resync in the assign command). Fixed; 1039 Rust; 6 of 9 new tests proven to fail without the fix.

**Exact stopping point**
- Last completed phase: Phase 19 plus its regression fix (code-complete).
- Last completed step: the cash regression fix and its documentation.
- Last source files completed: `child_subscription_service.rs`, `cash_repository.rs`, `cash_service.rs`, `child_subscription_commands.rs`, `assign-subscription-dialog.tsx`, `subscription.ts`.
- Last test executed: `cargo test --lib cash_service` → 41 passed (after the full suite's 1039 passed).
- Unfinished code: none. Generated-but-unsaved or partial code: none.
- Integrated but not manually verified: the assign dialog's new field and the command's resync call.
- Next action: wait for the owner's acceptance; no new phase.

**Evidence recorded here is exact**: Rust 1039/1039 (last full run), vitest 12/12, tsc clean, build clean, clippy 1 pre-existing warning. Not executed: all manual/GUI tests, all Windows tests, command-level tests.

**State of the working tree**: no git repository exists; nothing was committed or pushed at any point in the session. This checkpoint changed only `CLAUDE.md`, `AI_PROJECT_CONTEXT.md`, `DEVELOPMENT_LOG.md`, `PROJECT_STATUS.md`.

---

## 2026-11-07 — Premium Executive Dashboard (dashboard only)

**Scope**: upgraded the existing "Tableau de bord" in place. No migration, no change to financial/cash/auth/backup logic, sidebar, header or global CSS. No commit/push (no git repository exists).

**Backend (read-only)**: `models/dashboard_overview.rs`, `repositories/dashboard_overview_repository.rs`, `services/dashboard_overview_service.rs`, `commands/dashboard_overview_commands.rs` (+ module registration, 7 handlers in `lib.rs`). Seven commands, each behind its own `auth::require_*`. Today's local date is resolved once from SQLite and injected, so figures are deterministic in tests. Existing services reused for money, cash, subscriptions and backup state (rule 214). `get_dashboard_stats` (old command) is left registered and untouched but no longer called by the frontend.

**Frontend**: `features/dashboard/{api,hooks,components,lib,styles,types}`; `pages/dashboard-page.tsx` rewritten. Six KPIs, three SVG charts, financial summary, alerts, quick actions (filtered by the user's real permissions, existing routes only), recent registrations, recent activity (admin), upcoming birthdays. Each widget loads independently (`useDashboardWidget`) with loading / error / restricted states. Removed the now-unused `dashboard-api.ts`, `use-dashboard-stats.ts`, `use-recent-registrations.ts`, `types/dashboard.ts` (rule 85).

**Tests**: +15 Rust (`dashboard_overview_service::tests`: counts, empty DB, zero-filled trend incl. year boundary, leap-day/year-end birthdays, Monday–Sunday week incl. a Sunday today, closed vs unrecorded days, groups on ACTIVE children, finance excludes cancelled/other months and may be negative, alert permission gating, backup missing/stale, read-only guarantee). +13 vitest (`dashboard-format.test.ts`, `dashboard-page.test.tsx`). Mutation check: forcing the attendance widget's `enabled` to `true` made the "never calls a restricted endpoint" test fail; restored.

**Gate**: `cargo test` 1054 passed (1039 + 15); `vitest` 25 passed; `tsc --noEmit` clean; `npm run build` clean (startup chunk 933.50 kB, chart.js not in it); `cargo clippy --all-targets` 2 warnings, both pre-existing (not in dashboard files); `npm audit` 19 advisories (1 critical) — I changed no dependency; not addressed. `cargo fmt --check` reports diffs already in untouched files (e.g. `auth.rs`), and the new files follow the surrounding long-line style, so they were not reformatted. `tauri build` was **not run**.

**Not verified (honest limits)**: no GUI was launched; no screenshot was taken or reviewed; IMAGE B was not available, so the design follows the written requirements only; animations, hover states and reduced-motion behaviour were written but never observed; 1920×1080 / 1600×900 / 1366×768 / 1280×720 layouts were not viewed (grid breakpoints: 2 columns, `xl` 3, `2xl` 6 KPIs); no performance measurement on target hardware; Windows untested; command-level (Tauri State) auth wiring is covered only through the service tests, as for every other command.

**Disclosed caveats**: occupancy counts ACTIVE children only (Groupes page counts all assigned); "expired subscriptions" reuses the overview definition (each child's most recent subscription, any child status), so it can include children who left long ago; alert "attendance not recorded" only appears on weekdays with prior attendance history; currency is the existing "DA" formatter (no currency setting exists); no incomplete-registration / missing-document alert because no such rule exists.
