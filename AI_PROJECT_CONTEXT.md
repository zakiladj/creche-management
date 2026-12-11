# AI Project Context — Creche Manager

> A condensed summary of `CLAUDE.md` (permanent rules), `PROJECT_STATUS.md`
> (current-state snapshot), and `DEVELOPMENT_LOG.md` (chronological log).
> This file does not replace any of them — for full detail, read the
> source it summarizes. Not automatically kept in sync; re-derive it from
> the three source files if it goes stale. **Last re-derived: 2026-10-12**
> (refreshed after Phase 17 — Secure Automatic Backup & Restore
> shipped. This refresh replaces the previous one, derived after
> Phase 16.5 shipped on 2026-10-11). Two later, same-day fixes are not
> re-derived into the prose below — see `PROJECT_STATUS.md` for full
> detail: "Restore Intermittent Failure: Root Cause Analysis & Fix"
> (connection-lock scoping + a `picking`/stale-request guard — real
> improvements, but not the actual cause) and, confirmed afterward,
> "Restore Lifecycle Bug: Confirmed Root Cause & Fix" — a background
> status reload in `BackupSettingsCard` was silently unmounting
> `RestoreBackupDialog` mid-verification; fixed, and proven with this
> project's first frontend test (`vitest`/`@testing-library/react`,
> see `CLAUDE.md` rules 188-190).
> **Phase 18 (2026-10-17) — Expense Management / Gestion des charges** is
> the latest completed phase: 19 migrations (0019 adds charge columns and
> `status`/`is_active` to the existing ledger and categories), 994 Rust
> tests + 7 frontend tests. A charge is an EXPENSE/OTHER
> `financial_transactions` row — no second ledger; Résultat net =
> Revenus − Charges (rule 107, negative allowed); cancellation not
> deletion (cancelled rows excluded from every total); categories
> soft-deactivated; invoices are files under `documents/expenses/<id>/`
> (already inside the backup scope); `FINANCE` permission reused; all
> mutations audited. See `CLAUDE.md` rules 191-198. Manual smoke test
> still pending.
> **Phase 19 (2026-10-17) — Cash Register / Gestion de la caisse** is now
> the latest completed phase: 20 migrations (0020 = `cash_sessions`,
> `cash_movements`, triggers), 1030 Rust tests + 12 frontend tests. Cash
> balance is liquidity, separate from Résultat net; theoretical balance =
> fund + active cash in − active cash out (SQLite, 2-decimal rounding);
> one OPEN session (partial unique index); closed sessions are immutable
> (snapshot + triggers) and never reopened; only `CASH` payments/charges
> affect the register, linked idempotently (unique transaction id), and
> unattached when no session is open; manual movements audited, never
> deleted. Charges now carry an optional payment method. See `CLAUDE.md`
> rules 199-207. Manual smoke tests (Phases 18 and 19) still pending;
> next: smoke test, Windows rebuild.
> **Regression fix (2026-11-07)**: a cash payment taken while assigning or
> renewing a subscription never reached the Caisse (hard-coded NULL
> payment method + the assign command never resynced the register). Fixed:
> the assign dialog has a "Mode de paiement" (default Espèces), the command
> resyncs idempotently; 1039 Rust tests, no migration. Rule 208: every
> payment/charge entry point must record a method and call the resync.
> Older assignment/renewal payments (NULL method) were deliberately not
> repaired.

## CHECKPOINT 2026-11-07 — read this first (pre-compaction technical memory)

> Written before automatic context compaction. Documentation only: no code,
> database, dependency, configuration or Git change was made to produce it.
> Labels: **VERIFIED** / **OWNER-REPORTED** / **UNVERIFIED**. The longer
> prose further down this file was last fully re-derived on 2026-10-12 and
> predates Phases 18 and 19; where they differ, this checkpoint and the
> newest sections of `PROJECT_STATUS.md` win.

**LAST COMPLETED STEP**: Cash Register regression fix — payments taken at
assignment / renewal now reach the open Caisse (code + tests done, 2026-11-07).

**CURRENT UNFINISHED STEP**: none in code. Nothing is half-written. What is
outstanding is *verification by the owner* (manual acceptance tests, no GUI
session was ever available to the assistant) and *owner decisions*
(historical data, listed below).

**EXACT NEXT STEP TO EXECUTE**: wait for the owner's acceptance of the cash
regression fix (acceptance test in `PROJECT_STATUS.md` section "Cash
Register regression fix"). Do **not** start any new phase, repair
historical rows, or touch closed Caisse sessions until the owner explicitly
asks (CLAUDE.md rules 14, 175, 203, 209).

**REMAINING DEVELOPMENT PHASES**: none are queued. The owner has not
requested a Phase 20. Candidate items (all need an explicit request) are
listed under "Open decisions / known issues" in this checkpoint.

### Identity and stack (VERIFIED from CLAUDE.md and the source tree)
Creche Manager / "Gestion Crèche": offline-first desktop app for a childcare
centre. Tauri 2 + Rust backend, React + TypeScript + Vite frontend, SQLite
(`rusqlite`, bundled), Tailwind 4 + shadcn/ui on Base UI, Lucide icons,
React Router, React Hook Form + Zod, Chart.js (reports only), `printpdf`
(PDFs), Argon2id (passwords), `zip` + `sha2` (backups), `vitest` +
Testing Library (dev-only). UI French; code English. Target: Windows 10/11,
Intel i3 / 4 GB / HDD / 1366×768; development on macOS. No git repository.

### Architecture (VERIFIED)
`commands/` (thin, auth + lock) → `services/` (rules, validation, audit) →
`repositories/` (all SQL) → SQLite; frontend `src/features/<feature>/{api,
components,hooks,lib,pages,schemas,types}`, Tauri calls only in `api/`.
Money is `REAL`/`f64` everywhere; dates ISO text; timestamps RFC3339 UTC.
Backend `AppError` messages are English; the UI maps known ones to French.

### Modules and state (VERIFIED unless marked)
Children, Parents, Employees, Classes/Groups, Subscriptions (plans, first
vs. renewal fee rule), Finance (payments ledger), Attendance (+barcode),
Reports (attendance / subscription / payment / financial, Chart.js),
Planning, Notifications, Users + RBAC (ADMIN/ASSISTANT, per-module
view/manage), Audit log, PDFs (attestation, card, receipt), Settings,
Backup & Restore (Phase 17), Expenses (Phase 18), Cash register (Phase 19).
All phases up to 19 are implemented; the later ones (18, 19, regression
fix) have only automated tests — **manual verification pending**.

### Database (VERIFIED): 20 migrations
Key relationships: `financial_transactions` is the single ledger
(`type` REVENUE/EXPENSE, `source_type` CHILD_SUBSCRIPTION/EMPLOYEE_PAYMENT/
OTHER, `payment_method`, `status` ACTIVE/CANCELLED since 0019, charge
columns label/supplier/invoice*). A **charge** = EXPENSE/OTHER row.
`financial_categories` (+`is_active`). `child_subscriptions` carries
`amount_paid` (total due), `paid_amount`, `remaining_amount`,
`payment_status`. `cash_sessions` (OPEN→CLOSED, partial unique index = one
open session, triggers freeze closed sessions) and `cash_movements`
(UNIQUE `financial_transaction_id`, direction derived from type).
`backup_settings`/`backup_runs` (0018). `audit_logs` (append-only).

### Business rules to protect (VERIFIED, full text in CLAUDE.md)
- Résultat net = Revenus − Charges (rule 107/192), never clamped; cash
  balance is a separate dimension (199-207).
- Only `CASH` + ACTIVE ledger rows move the Caisse; unspecified method is
  never cash; theoretical balance = fund + active in − active out (SQLite,
  2-decimal rounding); one open session; closed sessions immutable and
  never reopened; movements never deleted; closing difference never a
  ledger row.
- Rule 208: every payment/charge entry point must record a method and call
  the idempotent cash resync.
- First-subscription vs renewal fee rule (168-178); charges/subscriptions
  cancelled, never deleted; historical rows never rewritten.

### Files that matter most for the current work (VERIFIED)
- Assign/renew payment path: `features/subscriptions/components/assign-subscription-dialog.tsx` → `commands/child_subscription_commands.rs::assign_subscription_to_child_command` → `services/child_subscription_service.rs::assign_subscription_to_child` → `services/financial_transaction_service.rs::register_subscription_payment` → `repositories/financial_transaction_repository.rs::record_subscription_payment`.
- Cash: `services/cash_service.rs` (open/close/manual/cancel, `sync_transaction_cash_effect`, `sync_subscription_payments_cash_effect`, audit inside the transaction), `repositories/cash_repository.rs` (aggregate `SESSION_SELECT`, unassigned query), `commands/cash_commands.rs`, `migrations/0020_cash_register.sql`.
- Charges: `services/expense_service.rs`, `expense_attachment_service.rs`, `repositories/expense_repository.rs`, `commands/expense_commands.rs`, `migrations/0019_expense_management.sql`.

### What happened since the last full re-derivation (chronological, VERIFIED)
2026-10-12: sidebar "Sauvegardes" fix; Dashboard "Groupes" real count;
Backup/Restore audit (no defect); Restore lock-scoping + `picking` guard
(real, not the root cause); Restore lifecycle root cause fixed
(`BackupSettingsCard` unmounting the dialog on a background reload) and the
first frontend tests added. 2026-10-17: Phase 18 expenses; Phase 19 cash
register. 2026-11-07: cash payments at assignment/renewal fix. Counts:
Rust 947 → 949 → 952 → 994 → 1030 → 1039; vitest 1 → 7 → 12.

### Known issues / unresolved (see PROJECT_STATUS checkpoint for the full list)
Historical NULL-method assignment/renewal payments not repaired (owner
decision); unassigned cash rows not attachable; no quit-with-open-Caisse
warning; UNVERIFIED `"BANKTRANSFER"` vs `"BANK_TRANSFER"` serialization
mismatch in some ledger/report JSON; command glue untested; 1 old clippy
warning; Windows never exercised.

### Verified vs reported vs assumed
VERIFIED: everything stated above about code, migrations and test counts.
OWNER-REPORTED: the Caisse n°8 screenshot figures (fund 3 000, manual +5 000,
cash charge 2 500, payments 0, CHG-000023 unassigned) and that the payments
"were saved". ASSUMED/UNKNOWN: whether any historical NULL-method payment
was actually cash; real-app behaviour of the new dialog field.

## Application Purpose

A desktop **daycare (crèche) management system**: children, parents,
parent-child relationships, employees, classes/groups, child ↔ class
assignment, subscription plans (including a required half-day/
full-day "Type de journée"), child subscriptions (assignment, renewal,
history, detail, receipt), crèche settings, subscription monitoring,
financial transactions / subscription payment tracking (including
payment history), attendance (manual + barcode check-in/check-out),
attendance reports/analytics (daily, class, child, period/monthly
overview — read-only), subscription/payment reports (read-only, with
a 10-preset period selector shared by both), financial analytics
with lightweight charts (read-only, revenue/expense/balance over time,
revenue composition by payment method/class), a weekly class
scheduling foundation (classe/activité/horaire/responsable, with
backend conflict detection), and an in-app notifications foundation
(read/unread, severity, dismissal, idempotent refresh-triggered
generation for subscription-expiring/expired/payment-overdue alerts,
Planning reminders for today/starting-soon/tomorrow activities, and
attendance anomaly alerts — frequent absence, frequent lateness,
repeated unexcused absence, all deterministic rule-based counting, not
predictive AI), users/authentication/role-based access control
(local accounts, Argon2id-hashed passwords, ADMIN/ASSISTANT roles, a
customizable per-module VIEW/MANAGE permission matrix for Assistants,
backend-enforced on every command across every module), and an audit
log / user activity tracking system (centralized `audit_logs` history
— who performed what important operation, when, on which module and
record, backend-authoritative actor resolution, append-only,
Admin-only "Historique des activités" page) are all complete. The
child-specific "Attestation d'inscription" PDF (Phase 16.3) is a
professional, single-page administrative document — class/school
year, every linked parent with a relation label, real crèche settings
(name/address/phone/email/director/logo), registration number as the
reference, long-content-aware wrapping, a child-specific Windows-safe
Save-As filename — generated fresh per `child_id` with no cached/
global child state anywhere in the pipeline. Still planned,
unscheduled: Windows desktop push notifications, PDF/Excel export,
Dashboard integration, a recurring-schedule engine, migrating `card.rs`
onto the same real-settings/logo helpers `attestation.rs`/`receipt.rs`
now both use, and a dedicated `city` column on `creche_settings`. A
child's very first subscription ever (Phase 16.4) includes "Frais
d'inscription" + "Frais de livres" + "Frais d'abonnement"; any later
subscription for that same child ("renewal") includes "Frais
d'abonnement" only — determined purely backend-side from the child's
own subscription history (never a frontend checkbox, never a new user
step), with zero schema change and zero change to the existing
subscription/receipt UI or workflow — Phase 16.5 then audited every
subscription financial calculation path (creation/renewal preview,
both detail dialogs, discount, partial payment, remaining amount,
payment status, receipt, finance transactions) and confirmed this
rule is already applied identically everywhere, with no code fix
needed. Phase 17 added a production-quality Backup & Restore system:
weekly automatic backups (one local copy, one independently
-verified copy on an optional external USB destination), SQLite's
own Online Backup API (never a raw file copy), a portable versioned
`.zip` archive with a manifest/checksums/path-traversal protection,
and a twice-confirmed manual restore that only ever activates at the
next application startup — all inside the existing Settings page, no
new route, no UI redesign. Current backend test count: see
`PROJECT_STATUS.md`'s own Phase 17 section for the exact number —
fully green, no known test fragility.
Built to run well on modest, offline hardware (Windows 10/11, Intel
i3 4th gen, 4 GB RAM, 500 GB mechanical HDD, 1366×768) — not just on
the development machine. The app must work with no internet
connection for normal daily operation.

## Current Architecture

- **Desktop shell**: Tauri 2. No Electron.
- **Frontend**: React + TypeScript + Vite, Tailwind CSS 4, shadcn/ui
  components built on Base UI primitives, Lucide icons only, React
  Router (v7+ API), React Hook Form + Zod for every form. **No React
  Query or any data-fetching library** — every hook is hand-rolled with
  `useState`/`useEffect`/`useRef` plus a race-safe `requestId` guard.
  **Charts** (Phase 12.3, Financial Analytics only): `chart.js` +
  `react-chartjs-2` — the project's one and only chart library, canvas
  -based, animation disabled, only its line/bar controllers registered.
  **Code splitting** (Phase 15.1): `/reports`, `/planning`,
  `/notifications`, `/finance/transactions` are lazy-loaded via
  `React.lazy()` + `Suspense` (`App.tsx`'s `LazyRoute` helper) — every
  other route (Children/Parents/Employees/Classes/Subscriptions/
  Attendance, the core daily workflow) stays a plain static import.
  Chart.js now loads only when `/reports` is opened, not at startup.
  **Auth/RBAC** (Phase 16.1): a new `auth` feature (session
  context/provider gating the whole app into loading/First-Admin
  -Setup/Login/ready states, `RouteGuard`/`RequireAdmin`, a
  `usePermission(module)` hook) and a new `users` feature
  (Admin-only User Management page). Every existing route is wrapped
  in `RouteGuard module="..."`; navigation (`AppSidebar`) filters by
  the same permission; manage-only buttons across every feature are
  hidden (not merely disabled) without the matching `can_manage` — all
  of this is UX only, the backend re-checks independently regardless.
  **Audit Log** (Phase 16.2): a new `audit` feature — a DB-side
  filtered/paginated, Admin-only "Historique des activités" page
  (`/activity-history`, wrapped in `<RequireAdmin>`, nav item
  `adminOnly`) showing who did what, when, on which module/record.
  Reuses the `users` feature's `listUsers` for the "User" filter
  dropdown rather than a new command.
- **Backend**: Rust, SQLite via `rusqlite` (bundled, no ORM). Strict
  one-directional layering: `commands/` → `services/` → `repositories/`
  → `database/`. Commands are the IPC boundary and never contain SQL;
  services own all business validation; repositories are the only place
  SQL is written; models are the shared domain types. Every entity
  built so far (`Child`, `Parent`, `ParentDocument`, `ChildParent`,
  `Employee`, `Class`, `SubscriptionPlan`, `ChildSubscription`,
  `CrecheSettings`, `FinancialTransaction`, `FinancialCategory`,
  `User`, `UserPermissions`, `AuditLog`) reuses this exact shape.
  **Authorization** (Phase 16.1): one canonical policy engine,
  `src-tauri/src/auth.rs`
  (`require_authenticated`/`require_admin`/`require_view`/`require_manage`),
  called by every protected command right after `lock_connection`.
  Session is a single, process-wide, in-memory user id
  (`auth::AuthState`) — no token, lost on restart by design; every
  check re-reads role/is_active/permissions fresh from SQLite (cheap
  indexed lookups), so there is no cache to go stale. **Audit
  tracking** (Phase 16.2): one centralized `audit_service::record_event`
  helper, called by every auditable command immediately *after* its
  own business service call already succeeded, taking the exact
  `CurrentUser` the command's own authorization check already
  produced — identity (`username`/`full_name`) is snapshotted at the
  moment of the call, never trusted from the frontend, never lost to
  a later username change or deactivation. Append-only; Admin-only;
  not fully atomic with the business mutation it describes (a
  documented, accepted limitation — see `PROJECT_STATUS.md`'s own
  Phase 16.2 section). **New precedent as of Phase 10.7.1**: a service may
  also call *another service's* function directly (not just a
  repository) when the thing being reused is a full, already-validated
  business operation — `child_subscription_service::assign_subscription_to_child`
  calls `financial_transaction_service::register_subscription_payment`
  this way, to avoid duplicating the payment/overpayment logic a
  second time.
- **Database**: lives in the OS app-local data directory (never inside
  the repo), evolved only via versioned migrations (never hand-edited,
  forward-only — no down/rollback mechanism exists), WAL mode, foreign
  keys always on (for the real connection — see Known Issues for a
  test-suite-only gap). **17 migrations applied (0001–0017)** —
  unchanged by Phase 16.3, which deliberately needed zero schema
  change.
- **Files** (photos, certificates, parent/employee documents, the
  crèche logo): stored on disk with only a path recorded in SQLite —
  never a BLOB. Photos/logo: absolute path, resized/re-encoded to JPEG
  server-side. Single PDF documents (medical certificate, parent
  identity/authorization, employee identity document/diploma): relative
  path + original file name, validated by extension **and** `%PDF-`
  signature.
- **Language split**: all visible UI text is French; all internal code
  (files, identifiers, comments) is English only.
- **No `.git` repository exists for this project** — there is no commit
  history at all. Progress is tracked entirely by hand in
  `PROJECT_STATUS.md` (current snapshot) and `DEVELOPMENT_LOG.md`
  (append-only chronological record), both updated after every step.
- **Release build already tuned for the target hardware**: `[profile.release]`
  in `Cargo.toml` sets `lto = true`, `codegen-units = 1`, `opt-level =
  3`, `panic = "abort"`, `strip = true` — confirmed still optimal by
  the 2026-09-29 Health Audit. The one open performance gap on the
  frontend side: `npx vite build` currently produces a single ~1MB
  (285KB gzip) JS bundle with no route-based code splitting — see
  Known Issues.

### Current modules

- **Children** — full CRUD, photo, medical certificate, real PDF
  generation (attestation + child card), Dashboard integration, class
  assignment, subscription section, payment section, payment history
  (see below).
- **Parents** — full CRUD (including Edit), parent documents (identity/
  authorization PDFs, app-managed storage), PDF opening via a
  document-scoped command.
- **Parent Documents** — the file-based document sub-entity of Parents
  (see above); never a SQLite BLOB.
- **Child-Parent Relationships** — link a child to a parent/guardian:
  create a new parent from Child context (auto-linked), associate an
  already-existing parent, replace a linked relation, or dissociate one
  (removes only the link, never the `Parent` row).
- **Employees** — full CRUD, professional profile (photo, contact,
  type, status, level, salary, hire date, barcode, identity document,
  diploma), all built end to end (Phases 10.1–10.1.1).
- **Classes / Groups** — full CRUD (name, level, capacity, description,
  school year), responsible teacher restricted to `employee_type =
  TEACHER AND status = ACTIVE`, dynamic (never stored)
  `children_count`/`available_places` statistics, Class Detail page
  with an "Enfants de la classe" roster (Phase 10.2).
- **Child ↔ Class Assignment** — `children.class_id` (nullable FK,
  `ON DELETE SET NULL`), assign/change/remove from the Child Profile,
  capacity enforced on both create and update (Phase 10.3, with a real
  bug in the "Classe" dropdown fixed in Phase 10.3.1 — see Known
  Issues).
- **Subscription Plans** — full CRUD including a genuine hard delete
  (title, type, duration, price, registration fee, books fee,
  description, status), the reusable *template* every child
  subscription points to (Phase 10.4). Now lives at
  `/subscriptions/plans` (moved by Phase 10.6 to free up `/subscriptions`
  for the new monitoring page — see below).
- **Child Subscriptions** — assign a child to a plan for a date range
  (`end_date` always computed server-side), a discount/"Total à payer"
  breakdown persisted as `amount_paid` (the historically-locked final
  agreed total — **never renamed**, see Business Logic Decisions), a
  "Renouveler" action that always inserts a brand-new row (never
  overwrites), and a full per-child history table, all surfaced in the
  Child Profile's "Abonnement" section (Phase 10.4, extended in Phase
  10.4.1). A read-only "Voir détail" view and a professional,
  printable/savable "Reçu de paiement" PDF round out the
  current-subscription card's actions (Phase 10.4.2), now also showing
  real payment-progress data (Phase 10.7) and a conditional "Compléter
  le paiement" button (Phase 10.7.1).
- **Crèche Settings** (Phase 10.5) — a genuine singleton entity
  (`/settings/creche`): name, logo, address, phone, secondary phone,
  email, registration number, director name, description. Every
  generated document (attestation, card, receipt) reads its header
  from this source dynamically, falling back to the old hardcoded
  `CRECHE_INFO` constant field-by-field whenever unconfigured.
- **Subscription Monitoring** (Phase 10.6) — `/subscriptions` (the
  "Abonnements" nav entry's new home): every child's *current*
  subscription in one searchable (child name)/filterable (class,
  3-tier expiry status, start/end date range)/paginated table, 4
  global statistics cards, "Voir détail"/"Imprimer reçu"/"Renouveler"
  row actions all reusing the existing dialogs/commands unchanged —
  nothing was rebuilt.
- **Financial Transactions & Subscription Payment Tracking** (Phase
  10.7) — a new accounting ledger (`financial_transactions` + seeded
  `financial_categories`, 7 defaults) plus real payment-progress
  tracking directly on `child_subscriptions`
  (`paid_amount`/`remaining_amount`/`payment_status`, three new,
  purely additive columns). Registering a payment atomically updates
  both, inside one `rusqlite::Transaction`. A "Paiement" section on
  the Child Profile (`ChildPaymentSection`) and `/finance/transactions`
  (the "Paiements" nav entry's new home, with date-range/type/category
  filters and Daily/Weekly/Monthly statistics) surface it.
- **Subscription Payment Flow Improvement** (Phase 10.7.1) — closed the
  gap where a payment could only ever be registered *after* creating a
  subscription: "Ajouter un abonnement" now has its own "Montant payé"
  field (pre-filled with the full total, editable down for an
  installment), registering that initial payment atomically on save by
  calling Phase 10.7's own `register_subscription_payment` directly —
  never a duplicated payment code path. "Voir détail" also gained a
  payment-status row and the same conditional "Compléter le paiement"
  button.
- **Subscription Payment History** (Phase 10.7.2) — a new "Historique
  des paiements" section on the Child Profile (`PaymentHistoryCard`,
  sibling to `ChildPaymentSection`), listing every payment ever
  registered against the *current* subscription (date/amount/method/
  type, date-range presets, a payment-method filter, a row-click detail
  view) — reads the existing `financial_transactions` ledger through
  the existing `list_financial_transactions` query (extended with two
  additive filter fields), **no new table**.
- **Smart Attendance System** (Phase 11) — a new, independent module:
  `attendance_records` (`UNIQUE(child_id, date)`, `class_id` captured
  at record time — never re-derived later). Two entry modes at
  `/attendance`: Manual (pick a class + date, mark each active roster
  child Présent/Absent/Retard/Justifié with optional notes) and
  Barcode Scanner (reuses `children.registration_number` as the scan
  identifier — zero new dependency, a standard USB/Bluetooth scanner
  emulates a keyboard). `/attendance/history` is a full filterable
  ledger mirroring the Financial Transactions page. Roster membership
  excludes both `ARCHIVED` and `INACTIVE` children; a repeat same-day
  scan returns the existing record rather than erroring.
- **Subscription Day Type + Smart Attendance Check-In/Check-Out**
  (Phase 11.1) — extends both Subscription Plans and Attendance, no
  module rebuilt. `subscription_plans.day_type` (`HALF_DAY`/
  `FULL_DAY`, required field, "Type de journée") lives on the
  **plan**, never on `children`/`child_subscriptions`/
  `attendance_records`. Barcode scanning now runs a full check-in/
  check-out state machine on the *same* attendance row: first scan
  checks in; a repeat scan before the active subscription's plan's
  checkout threshold (**12:00 HALF_DAY / 16:00 FULL_DAY**, local time)
  is an idempotent no-op; a scan at/after the threshold sets
  `check_out_time`; a scan after checkout is an idempotent no-op that
  never overwrites it. **Active-subscription resolution rule**: the
  subscription whose date range covers the *attendance date*
  (`find_active_subscription_for_date`), deliberately not the
  pre-existing `get_current_child_subscription` (which resolves "most
  recently started," a different, incompatible notion of "current" —
  using it for attendance would silently misattribute a child's
  schedule after any plan change). **Historical-subscription
  behavior**: changing plans never rewrites/deletes a prior
  `child_subscriptions` row; each attendance day keeps resolving
  against whichever plan was actually active that day, forever. Day
  type is never fabricated — a child with no `ACTIVE` subscription
  covering today gets a clean `AppError::Validation`, never a guess.
  Manual Attendance is unchanged.
- **Attendance Reports & Analytics** (Phase 12.1) — a new, read-only
  `/reports` ("Rapports") page over the existing Attendance data: four
  views (Daily, Class, Child, Period/Monthly) behind a mode toggle.
  **Report architecture**: a dedicated `attendance_report_repository.rs`/
  `attendance_report_service.rs`/`attendance_report_commands.rs` triad
  (not an extension of the mutation-owning `attendance_*` files),
  returning new read-only DTOs (`AttendanceSummary`/
  `AttendanceReportRow`/`ClassAttendanceSummary`/
  `ChildAttendanceSummary`/`PeriodAttendanceOverview`) — none of them
  reused from Phase 11's own mutation-adjacent `ChildAttendanceRow`.
  **Canonical attendance-rate rule**: `(present + late) / total` as a
  percentage, computed once in
  `attendance_report_repository::compute_attendance_rate`, `0` when
  `total` is `0` — never recomputed on the frontend. Historical
  `day_type`/`class_id` are resolved per-row via a batched correlated
  subquery (never one IPC call per row, never
  `get_current_child_subscription`). Zero new tables, zero migration —
  every number is aggregated live from `attendance_records`.
- **Subscription & Payment Reports** (Phase 12.2) — extends the same
  `/reports` page with two more sections (Abonnements/Paiements, under
  a new outer Présence/Abonnements/Paiements toggle — Présence itself
  unchanged). **Report architecture**: one shared
  `subscription_payment_report_repository.rs`/`_service.rs`/
  `_commands.rs` triad covering both reports (`SubscriptionReportSummary`/
  `SubscriptionReportRow`/`PaymentReportSummary`/`PaymentReportRow`).
  **Two deliberately separate aggregate kinds**: subscription-level
  totals are a *current-state snapshot* of `child_subscriptions`
  (never date-bound); transaction-level totals
  (`total_collected`/`transaction_count`) are genuinely *period-bound*
  via `financial_transactions.entry_date`, each row counted exactly
  once — proven by a dedicated test that two partial payments on one
  subscription count once at the subscription level, twice at the
  transaction level. **Safe join**: `ft.source_type =
  'CHILD_SUBSCRIPTION'` lives inside the `JOIN ... ON` clause itself,
  never a separate `WHERE`. **Class resolution limitation**:
  `child_subscriptions` has no stored historical class (unlike
  `attendance_records`) — both reports' class filter/display always
  use the child's *current* `children.class_id`, disclosed in
  `CLAUDE.md` rule 103. **Shared period-preset resolver**:
  `src/features/reports/lib/period-presets.ts` (all 10 presets,
  Monday→Sunday weeks) — kept separate from Phase 12.1's own simpler
  preset logic. Zero new tables, zero migration, zero new index.
- **Financial Analytics + Lightweight Charts** (Phase 12.3) — a fifth
  `/reports` section, **Finances**, over the existing
  `financial_transactions` ledger. **Report architecture**: a new
  `financial_report_repository.rs`/`_service.rs`/`_commands.rs` triad
  (`FinancialReportSummary`/`FinancialReportRow`/`FinancialTrendResult`/
  `PaymentMethodRevenueBucket`/`ClassRevenueBucket`). **Scope
  difference from Phase 12.2's Payment Report, on purpose**: every
  join into `child_subscriptions`/`children`/`subscription_plans`/
  `classes` is a `LEFT JOIN` (never an inner join) — this report must
  include every transaction (`REVENUE`/`EXPENSE`, every `source_type`),
  not only `CHILD_SUBSCRIPTION`-sourced ones; a class/plan/day_type/
  child filter still only ever matches a subscription-linked row,
  structurally (every other source type joins to `NULL` on those
  columns). **Accounting rule**: `amount` is always stored positive
  (`CHECK (amount > 0)`), so `net_balance = total_revenue -
  total_expenses` is the one correct formula, computed once backend
  -side. **Trend chart**: bucket size (daily/weekly/monthly) is chosen
  from the requested range's span (≤31/≤112/otherwise days), every
  bucket zero-filled via a `WITH RECURSIVE` date/week/month series
  generated inside SQLite — one query per chart, zero per-point IPC
  calls. **Charts**: `chart.js` + `react-chartjs-2` (this project's
  first chart library, chosen for canvas-based rendering's lower
  repaint cost on the target hardware over an SVG-DOM alternative;
  only the line/bar controllers it uses are registered, animation
  disabled project-wide) — "Évolution financière" (line) plus two
  "Répartition des recettes" bar charts (by payment method, by class),
  the maximum of 3 charts this phase allowed. Zero new tables, zero
  migration, zero new index.
- **Weekly Class Scheduling Foundation** (Phase 13.1) — a new,
  independent **Planning** module (`/planning`): a lightweight weekly
  activity scheduler, one new table (`schedule_entries`, migration
  0014). **Data model**: real ISO calendar dates (never a recurring
  weekday, same convention as `attendance_records.date`); zero-padded
  24-hour `HH:MM` text times (this project's first user-entered
  time-of-day value — `FrenchTimeSelect` clones `FrenchDateSelect`'s
  own architecture); `employee_id` mandatory and `ACTIVE`-checked but
  **not** restricted to `employee_type = TEACHER` (unlike
  `classes.teacher_id`). **Conflict rule**: two entries conflict when
  their time ranges overlap on the same date and share either the
  same `class_id` or the same `employee_id` (standard half-open
  -interval test — adjacent slots explicitly allowed), enforced
  backend-side only, with two specific French-facing error messages.
  New `schedule_entry_repository.rs`/`_service.rs`/`_commands.rs`
  triad, 4 commands (no dedicated "get one entry" command — the Edit
  dialog reuses the already-loaded weekly-list row). The weekly grid
  is a plain responsive CSS grid — no calendar/timeline/drag-and-drop
  library, no new dependency. Zero new migration beyond the one table,
  zero pagination on the weekly list (one week is always small).
  **Week convention**: Sunday→Saturday (`CLAUDE.md` rule 118) —
  deliberately different from Reports' own Monday→Sunday convention
  (rule 105); `schedule-format.ts` was already a from-scratch
  duplicate of `reports/lib/period-presets.ts`, so the two
  conventions live in separate files and never drift into each other.
- **In-App Notifications Foundation** (Phase 14.1) — a new,
  independent **Notifications** module (`/notifications`), one new
  table (`notifications`, migration 0015). **Data model**:
  `notification_type` (closed 5-value enum, 2 producers active),
  `severity` (INFO/WARNING/CRITICAL), French `title`/`message`
  generated at creation time, `entity_type`/`entity_id` (polymorphic,
  `CHILD` only, no FK — safe click-through navigation), `unique_key`
  (`UNIQUE` index — idempotency), `is_read`/`read_at` and
  `dismissed_at` (independent, durable states — dismiss never
  deletes). **Idempotency**: `INSERT ... ON CONFLICT(unique_key) DO
  NOTHING`, entity-scoped keys (never date-scoped), plus
  auto-dismissal of stale alerts on refresh. **Producers** (2 of 3
  suggested): subscription expiring soon (`NEAR_EXPIRY_DAYS = 5`,
  reused from `child_subscription_repository::SubscriptionOverviewStatusFilter`),
  subscription expired, and outstanding payment (reusing
  `child_subscriptions.payment_status`/`remaining_amount` directly) —
  all three scoped to a child's **current** subscription only
  (correlated subquery, no N+1), never an old superseded row.
  **Refresh**: explicit-trigger only (page load, "Actualiser" button)
  — never a timer. **Badge sync**: a dependency-free `window`
  `CustomEvent` (`lib/notification-events.ts`) keeps the header
  bell's unread count live across the mutation hooks and the page,
  with no state-management library and no polling.
- **Planning Reminders** (Phase 14.2) — extends the same Notifications
  foundation with 3 more producers, still inside
  `refresh_notifications`: "Activité aujourd'hui" (`INFO`, one per
  today's activity), "Activité dans N minutes" (`WARNING`, today's
  activities within `PLANNING_SOON_THRESHOLD_MINUTES = 30` of
  `start_time`, both bounds inclusive), "Activité prévue demain"
  (`INFO`, one per tomorrow's activity) — zero new table/migration,
  the `PLANNING` `notification_type` already existed, unused, since
  migration 0015. **Idempotency, deliberately different from the
  subscription producers**: a Planning `unique_key` embeds *both* the
  `schedule_entry_id` and the resolved date
  (`"planning_today:<id>:<date>"`), since a Planning reminder's
  relevance is itself date-relative — this is what retires yesterday's
  "today" reminder automatically on day rollover, with no special
  -cased "did a day pass?" branch. **Stale cleanup**: a new,
  generalized `resolve_stale_planning` (compares full `unique_key`
  strings, reusing the existing `list_non_dismissed_unique_keys`/
  `dismiss_notifications_by_ids` repository functions unchanged)
  retires a reminder whose entry was deleted, moved, or no longer
  qualifies. **Click-through**: `entity_type`/`entity_id` stay `NULL`
  for Planning reminders (the `CHECK` constraint only allows `'CHILD'`,
  and `schedule_entries` has no detail route to link to) —
  `notification-card.tsx` resolves `/planning` by `notification_type`
  instead. **Documented limitation**: no background polling, so
  "starting soon" is only ever as fresh as the last refresh.
- **Attendance Anomaly Alerts** (Phase 15.2) — extends the same
  Notifications foundation with 3 more producers, still inside
  `refresh_notifications`, reusing the already-existing `ATTENDANCE`
  `notification_type` (unused since migration 0015) and `CHILD`
  entity relation — zero new table/migration, zero frontend file
  touched (the Notifications page/filters/card already supported
  `ATTENDANCE` generically). **Deterministic rule-based counting, not
  predictive AI**: one shared batched query,
  `find_children_with_frequent_attendance_status(status, lookback_days,
  threshold)`, backs all three rules. "Absences fréquentes" (`WARNING`,
  ≥3 `ABSENT` in 7 days), "Retards fréquents" (`WARNING`, ≥3 `LATE` in
  30 days), "Absences non justifiées répétées" (`CRITICAL`, ≥2 `ABSENT`
  in 7 days — `EXCUSED` is a separate, justified-absence status, never
  counted). The first and third rules deliberately read the same
  underlying `ABSENT` count at two thresholds — additive, not a
  duplicate-alert bug, the same precedent Planning's today/soon
  reminders set. **Idempotency**: child-id-only `unique_key`s
  (`"attendance_absence:<child_id>"`, etc.) — the same shape the
  subscription producers use, so the existing `resolve_stale` helper
  needed zero changes. **Click-through**: `entity_type = CHILD`,
  `entity_id = <child_id>` — opens the existing child-profile route.
- **Users, Authentication & Role-Based Access Control** (Phase 16.1)
  — two new tables (`users`, `user_permissions`, migration 0016), a
  new `src-tauri/src/auth.rs` policy engine, and a backend
  authorization check wired into every existing command across every
  module. `ADMIN` always full access, never gated by a matrix;
  `ASSISTANT` access fully decided by per-module VIEW/MANAGE rows
  (MANAGE implies VIEW, enforced service-side). Argon2id password
  hashing only. A single in-memory session (no token, no persistence,
  no cache to go stale — every check re-reads SQLite fresh). Reports
  additionally gate on their own source domain's VIEW; Notifications
  filter their own content the same way (`PAYMENT`→`FINANCE`,
  `SUBSCRIPTION`→`SUBSCRIPTIONS`, etc.), pushed into SQL, not filtered
  in Rust/React after the fact. Frontend gained a new `auth` feature
  (session/login/First-Admin-Setup/route guards) and a new `users`
  feature (Admin-only management UI) — every existing route is now
  wrapped in `RouteGuard`, and every manage-only button across every
  prior feature is now permission-gated.

### Entity dependency order (current → next)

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
Subscription Monitoring (read-only cross-child view, no new table)
    |
Financial Transactions & Payment Tracking / History
    |
Crèche Settings (independent — feeds every generated document's header)
    |
Attendance (Manual + Barcode Scanner)
    |
Attendance Reports & Analytics (read-only, no new table)
    |
Subscription & Payment Reports (read-only, no new table)
    |
Financial Analytics + Lightweight Charts (read-only, no new table)
    |
Weekly Class Scheduling Foundation (new table, independent of attendance)
    |
In-App Notifications Foundation (new table, reads Subscriptions/Payments only)
    |
Planning Reminders (no new table, reads Planning only)
    |
Attendance Anomaly Alerts (no new table, reads Attendance only)
    |
Users, Authentication & RBAC (2 new tables, wraps every existing command)
    |
Audit Log & User Activity Tracking (1 new table, wraps ~33 mutating commands)
    |
Next:
Windows desktop push notifications, PDF/Excel export,
Dashboard integration, a recurring-schedule engine
```

## Completed Phases

- **Phase 2** — UI shell, navigation, light/dark/system theming, design
  tokens, placeholder pages for every module.
- **Phase 3** — SQLite foundation (connection, pragmas, migrations).
- **Phase 4 (4A–4C.1)** — Full Children CRUD: backend layering, a
  frontend data layer with server-side pagination/search/sort, a shared
  `ChildForm` for create and edit, photo upload (resized/re-encoded
  server-side), sensitive fields (`allergies`/`medical_notes`) isolated
  into their own section.
- **Phase 5** — Row actions (`Eye`/`Pencil` convention), read-only Child
  Profile page.
- **Phase 6** — Medical certificate PDF upload/open/save (file-based,
  validated by extension **and** `%PDF-` signature, 10 MB cap).
- **Phase 7** — Child Profile "Documents et informations" section (fixed
  five-row overview) — later superseded.
- **Phase 8** — Real PDF generation (attestation + child card, via
  `printpdf`/`barcoders`, no headless browser), replacing Step 7's
  static preview. Dashboard wired to real data (stat cards, "Dernières
  inscriptions", "Activité récente").
- **Phase 9 (complete)** — Parents module: database (migration 0004)
  through create/view/document upload/document display/child-linking
  (create-new, associate-existing, replace, dissociate)/Edit — full
  CRUD end to end, feature parity with Children for every CRUD-level
  operation except delete semantics (see Business Logic Decisions).
- **Phase 10.1 (complete)** — Employee Management Foundation: database
  (migration 0005), full frontend for the `Employee` entity.
- **Phase 10.1.1 (complete)** — Employee Profile Enhancement: migration
  0006, purely additive (photo, secondary phone, salary, status, level,
  identity document, diploma, hire date, barcode).
- **Phase 10.2 (complete)** — Class / Group Management Foundation:
  migration 0007 creates `classes`, `validate_teacher` business rule,
  dynamic capacity statistics, `/groups` route.
- **Phase 10.3 (complete)** — Child Class Assignment Management:
  migration 0008 adds `children.class_id`, assign/remove/list/count
  functions, `validate_class_has_room`.
- **Phase 10.3.1 (complete)** — Child Form Class Selector Fix: a real
  bug (a `page_size` above the backend's own `MAX_PAGE_SIZE` cap
  silently emptied the "Classe" dropdown), not a new feature.
- **Phase 10.4 (complete)** — Subscription Management Foundation:
  migration 0009 creates `subscription_plans`/`child_subscriptions`,
  deliberately never merged. Full plan CRUD including a genuine hard
  delete; assign-only child subscriptions, `end_date` always computed
  server-side.
- **Phase 10.4.1 (complete)** — Child Subscription Management: a
  frontend-only extension — discount/"Total final" breakdown, a
  "Renouveler" action (structurally incapable of overwriting history,
  no `UPDATE`/`DELETE` path exists for `child_subscriptions`), full
  "Historique abonnement" table.
- **Phase 10.4.2 (complete)** — Subscription Detail & Payment Receipt
  Generation: a read-only `SubscriptionDetailDialog` and a professional
  "Reçu de paiement" PDF (`pdf_service/receipt.rs`, added alongside,
  never modifying, the existing attestation/card code). No database
  change.
- **Phase 10.5 (complete)** — Crèche Settings Module: migration 0010
  creates `creche_settings` (a genuine singleton — every insert writes
  literal `id = 1`, the `PRIMARY KEY` itself the guarantee). A new
  `src/features/settings/` slice, `/settings/creche`. The receipt PDF's
  header now reads from it dynamically, with a field-by-field fallback
  to the old `CRECHE_INFO` defaults.
- **Phase 10.6 (complete)** — Subscription Monitoring & Management
  List: no migration — a read-only cross-child join over already
  -existing tables (`list_child_subscriptions_overview`). New
  `/subscriptions` page; the pre-existing Subscription Plans list moved
  to `/subscriptions/plans` to free up the route. The 5-day "near
  expiry" threshold this phase specified replaced the previous
  undocumented 7-day default (`NEAR_EXPIRY_DAYS` in
  `subscription-format.ts`) — one shared constant, not a forked rule.
- **Phase 10.7 (complete)** — Financial Transactions & Subscription
  Payment Tracking: migration 0011 creates `financial_transactions` +
  seeded `financial_categories`, plus 3 additive columns on
  `child_subscriptions` (`paid_amount`/`remaining_amount`/
  `payment_status`). `amount_paid` deliberately **not** renamed (see
  Business Logic Decisions). New "Paiement" section on the Child
  Profile, new `/finance/transactions` page.
- **Phase 10.7.1 (complete)** — Subscription Payment Flow Improvement:
  "Ajouter un abonnement" gained its own "Montant payé" field, paying
  at assignment/renewal time by calling Phase 10.7's own
  `register_subscription_payment` directly (new service-to-service
  call precedent). Zero new files.
- **Phase 10.7.2 (complete)** — Subscription Payment History: a new
  "Historique des paiements" section, reading the existing ledger
  through the existing list query extended with `source_type`/
  `source_id`/`payment_method` filters. Zero new backend files, zero
  new migration.
- **2026-09-29 — Project Health Audit (read-only, not a phase)**: a
  9-category audit (compilation, TS errors, dead code, unused deps,
  migration integrity, architecture violations, duplicate logic, UI
  consistency, performance on target hardware) delivered directly to
  the user in-conversation. **Zero Critical findings.** 4 Medium
  (single JS bundle/no code splitting; test suite runs without FK
  enforcement by default; 3 orphaned delete hooks; N+1 photo-preview
  IPC pattern), 4 Low (2 unused dependencies; `toErrorMessage`
  duplicated 49×; blanket-file `#[allow(dead_code)]`; 2 documented SQL
  -outside-repositories exceptions). No code was changed. Full findings
  preserved in `DEVELOPMENT_LOG.md`'s "Context Preservation Checkpoint
  Before Compact (4)" entry, section 8.
- **Phase 11 (complete)** — Smart Attendance System: migration 0012
  creates `attendance_records` (`UNIQUE(child_id, date)`, `class_id`
  captured at record time). New `models/repositories/services/commands
  /attendance_*` files, 5 commands. One additive function on
  `child_repository.rs` (`find_by_registration_number`) — the plan's
  own single flagged touch to a protected module, confirmed via
  `AskUserQuestion`. New `src/features/attendance/` slice, `/attendance`
  (Manual + Barcode Scanner) and `/attendance/history`. `cargo test`
  492/492. Full detail in `DEVELOPMENT_LOG.md`'s "Phase 11" entry.
- **Health Audit Cleanup (complete, 2026-09-30)** — not a phase, a
  maintenance pass. Resolved 3 of the audit's disclosed findings: test
  connections now enable `foreign_keys = ON` (and the rest of
  `configure_connection`'s pragmas) before migrations run
  (`CLAUDE.md` rule 84); removed 2 unused dependencies
  (`@tauri-apps/plugin-opener`, `serde_json`); deleted the 3 orphaned
  delete hooks rather than wiring up new "Supprimer" buttons — an
  explicit user decision confirmed via `AskUserQuestion` (real,
  undoable hard-delete commands were involved; backend commands left
  dormant/untouched). New rule 85 added: no more speculative hooks
  ahead of a real caller. The 2 larger findings (code splitting,
  `toErrorMessage` dedup) were deliberately left untouched.
  `cargo test` 492/492. Full detail in `DEVELOPMENT_LOG.md`'s "Health
  Audit Cleanup — 2026-09-30" entry.
- **Phase 11.1 (complete, 2026-10-04)** — Subscription Day Type +
  Smart Attendance Check-In/Check-Out Integration: migration 0013
  adds `subscription_plans.day_type` (backfilled FULL_DAY) and
  `attendance_records.check_out_time`. New
  `find_active_subscription_for_date` repository function (date-range
  resolution, distinct from `get_current_child_subscription`). Barcode
  scanning rewritten as a 4-state check-in/check-out machine
  (`decide_barcode_scan`, pure and unit-tested) with thresholds 12:00/
  16:00 local time. New `BarcodeScanResult`/`BarcodeScanOutcome` types.
  `cargo test` 523/524 (1 pre-existing, unrelated failure — a
  hardcoded-date Finance test broken by real time passing, not by this
  phase; see Known Issues). Full detail in `DEVELOPMENT_LOG.md`'s
  "Phase 11.1" entry.
- **Phase 11.2 (complete, 2026-10-04)** — Post-Phase-11.1
  Stabilization & Final Validation: a narrow, test-only fix for the
  one Finance test fragility flagged above. Root cause: the test
  hardcoded `entry_date: "2026-09-05"` while the production query it
  exercises matches `strftime('%Y-%m', entry_date) = strftime('%Y-%m',
  'now')` — SQLite's real clock. Fix: the test now computes `today`
  via `SELECT date('now')` inside the test itself (mirroring an
  already-existing sibling repository-level test's own pattern) and
  uses that instead of the fixed string. Exactly one file touched
  (`financial_transaction_service.rs`, one test function); zero
  production code, zero migrations. `cargo test` now **524/524
  passing**. Full detail in `DEVELOPMENT_LOG.md`'s "Phase 11.2" entry.
- **Phase 12.1 (complete, 2026-10-05)** — Attendance Reports &
  Analytics Foundation: a new, read-only `/reports` page — Daily,
  Class, Child, and Period/Monthly attendance reports, built entirely
  on the existing `attendance_records` table (zero new tables, zero
  migration). New `attendance_report_repository.rs`/
  `attendance_report_service.rs`/`attendance_report_commands.rs`
  (deliberately separate from the mutation-owning `attendance_*`
  files). Canonical attendance rate: `(present + late) / total`.
  Historical `day_type`/`class_id` resolved via a batched correlated
  subquery, never per-row IPC calls. `cargo test` **551/551 passing**
  (524 before this phase + 27 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 12.1" entry.
- **Phase 12.2 (complete, 2026-10-05)** — Subscription & Payment
  Reports: extends `/reports` with Abonnements/Paiements sections,
  built entirely on existing `child_subscriptions`/
  `financial_transactions` data (zero new tables, zero migration,
  zero new index). New `subscription_payment_report_repository.rs`/
  `_service.rs`/`_commands.rs` triad. Subscription-level totals are a
  current-state snapshot; transaction-level totals are genuinely
  period-bound via `entry_date`, each transaction counted exactly
  once. Safe `JOIN ... ON ft.source_type = 'CHILD_SUBSCRIPTION'`
  prevents cross-source-type join corruption. Class filter/display
  uses the child's current class (disclosed limitation —
  `child_subscriptions` has no historical class column). New shared
  `period-presets.ts` (10 presets). `cargo test` **578/578 passing**
  (551 before this phase + 27 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 12.2" entry.
- **Phase 12.3 (complete, 2026-10-06)** — Financial Analytics +
  Lightweight Charts: extends `/reports` with a **Finances** section
  — Recettes/Dépenses/Solde net summary cards, a financial trend chart
  (auto-bucketed daily/weekly/monthly from the period's span,
  zero-filled via a `WITH RECURSIVE` series), two revenue-composition
  bar charts (by payment method, by class), and a paginated detail
  table — built entirely on the existing `financial_transactions`
  ledger (zero new tables, zero migration, zero new index). New
  `financial_report_repository.rs`/`_service.rs`/`_commands.rs` triad,
  using `LEFT JOIN`s (not Phase 12.2's inner join) so every
  `source_type` is included, not only subscription-linked rows.
  `net_balance = total_revenue - total_expenses` (amounts are always
  stored positive). First chart library in this project: `chart.js` +
  `react-chartjs-2`, chosen for canvas-based rendering's lower repaint
  cost on the target i3/4GB/mechanical-HDD hardware. `cargo test`
  **610/610 passing** (578 before this phase + 32 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 12.3" entry.
- **Phase 13.1 (complete, 2026-10-06)** — Weekly Class Scheduling
  Foundation: a new **Planning** module (`/planning`) — class/
  activity/date/start-end-time/responsible-employee/optional-note
  entries, one new table (`schedule_entries`, migration 0014). Real
  ISO dates (never recurring weekdays); zero-padded `HH:MM` text
  times (this project's first user-entered time-of-day value); a
  mandatory, `ACTIVE`-checked, role-unrestricted responsible employee.
  Backend-only conflict detection (same date, overlapping time, same
  class or same employee — adjacent slots allowed), two French-facing
  error messages. New `schedule_entry_repository.rs`/`_service.rs`/
  `_commands.rs` triad, 4 commands. No calendar/timeline/drag-and-drop
  dependency — a plain responsive CSS grid. **Week convention
  corrected the same day**: Planning's weekly view uses
  **Sunday→Saturday**, not Monday→Sunday — a deliberate, Planning
  -only divergence from Reports' own Monday→Sunday convention
  (`CLAUDE.md` rule 118; Reports, `period-presets.ts`, untouched).
  `cargo test` **646/646 passing** (610 before this phase + 34 at
  initial ship + 2 more for the week-convention fix). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 13.1" and "Phase 13.1 Follow-up"
  entries.
- **Phase 14.1 (complete, 2026-10-06)** — In-App Notifications
  Foundation: a new **Notifications** module (`/notifications`), one
  new table (`notifications`, migration 0015). Closed `notification_type`
  (SUBSCRIPTION/PAYMENT/ATTENDANCE/PLANNING/SYSTEM)/`severity`
  (INFO/WARNING/CRITICAL) enums; French `title`/`message` generated at
  creation time; `entity_type`/`entity_id` (`CHILD` only, no FK) for
  safe click-through; `unique_key` (`UNIQUE` index) is the idempotency
  mechanism — `INSERT ... ON CONFLICT DO NOTHING`, entity-scoped keys,
  never date-scoped. `refresh_notifications` (explicit trigger only,
  never a timer) runs 2 producers — subscription expiring
  (`NEAR_EXPIRY_DAYS = 5`, reused)/expired, and outstanding payment
  (reusing `payment_status`/`remaining_amount` directly) — both scoped
  to a child's *current* subscription only, and auto-dismisses stale
  alerts whose condition no longer holds. Header bell + unread badge
  synced via a dependency-free `window` `CustomEvent`, not polling.
  `cargo test` **674/674 passing** (646 before this phase + 28 new).
  Full detail in `DEVELOPMENT_LOG.md`'s "Phase 14.1" entry.
- **Phase 14.2 (complete, 2026-10-07)** — Planning Reminders: extends
  the same Notifications foundation with 3 more producers (today/
  starting-soon/tomorrow activities), still only inside
  `refresh_notifications`. Zero new table, zero migration — the
  `PLANNING` `notification_type` already existed, unused, since
  migration 0015. `PLANNING_SOON_THRESHOLD_MINUTES = 30` (named
  constant, both bounds inclusive). Planning `unique_key`s embed both
  the `schedule_entry_id` *and* the resolved date (deliberately
  different from the subscription producers' id-only keys), so a day
  rollover retires a stale "today" reminder automatically, with no
  special-cased logic. A new, generalized `resolve_stale_planning`
  (full `unique_key` string comparison) handles deleted/moved/
  no-longer-qualifying entries the same way. `entity_type`/`entity_id`
  stay `NULL` for Planning reminders (the `CHECK` constraint only
  allows `CHILD`) — click-through resolves `/planning` by
  `notification_type` instead. Documented limitation: no polling, so
  "starting soon" is only as fresh as the last refresh. `cargo test`
  **694/694 passing** (674 before this phase + 20 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 14.2" entry.
- **Phase 15.1 (complete, 2026-10-07)** — Performance Optimization &
  Route-Based Code Splitting: `/reports`/`/planning`/`/notifications`/
  `/finance/transactions` lazy-loaded via `React.lazy()` + `Suspense`
  (`App.tsx`'s own `LazyRoute` helper, wrapping a new minimal
  `RouteErrorBoundary` + `RouteLoadingFallback`) — Children/Parents/
  Employees/Classes/Subscriptions/Attendance stay eager (the core
  daily workflow). Startup JS dropped ~271 kB raw / ~77 kB gzip
  (≈21%); `chart.js`/`react-chartjs-2` no longer ship in the initial
  bundle, only in the `/reports` chunk. Zero new dependency, zero
  backend change, zero schema change — `cargo test` stayed
  **694/694** (no legitimate backend test exists for a frontend import
  change). Full detail in `DEVELOPMENT_LOG.md`'s "Phase 15.1" entry.
- **Phase 15.2 (complete, 2026-10-07)** — Attendance Anomaly Alerts:
  extends the same Notifications foundation with 3 more producers
  (frequent absence ≥3/7d, frequent lateness ≥3/30d, repeated unexcused
  absence ≥2/7d), still only inside `refresh_notifications`. Zero new
  table, zero migration, zero new dependency, **zero frontend file
  touched** — the `ATTENDANCE` `notification_type`/`CHILD` entity
  relation already existed, unused, since migration 0015, and the
  Notifications page/filters/card already handled them generically.
  Deterministic rule-based counting (not predictive AI): one shared
  batched `GROUP BY`/`HAVING` query,
  `find_children_with_frequent_attendance_status`, backs all three
  rules. Child-id-only `unique_key`s (the subscription producers'
  shape, not Planning's date-embedded one) meant the existing
  `resolve_stale` helper needed zero changes for stale-alert cleanup.
  `cargo test` **718/718 passing** (694 before this phase + 24 new).
  Full detail in `DEVELOPMENT_LOG.md`'s "Phase 15.2" entry.
- **Phase 16.1 (complete, 2026-10-08)** — Users, Authentication &
  Role-Based Access Control: 2 new tables (`users`/`user_permissions`,
  migration 0016), a new `src-tauri/src/auth.rs` policy engine
  (`require_authenticated`/`require_admin`/`require_view`/
  `require_manage`), and a backend authorization check added to every
  one of the ~90 existing commands across every module. `ADMIN` always
  full access, never gated by a matrix; `ASSISTANT` access fully
  decided by a per-module VIEW/MANAGE `user_permissions` matrix
  (MANAGE implies VIEW, enforced service-side, never trusted from the
  frontend). Argon2id password hashing (fresh `OsRng` salt per hash),
  backend-only. A single, process-wide, in-memory session (no token,
  no persistence, no permission cache — every check re-reads SQLite
  fresh, so a permission change or deactivation takes effect
  immediately). Last-active-Admin protection. Reports additionally
  gate on their own source domain's VIEW (Payment Report → `FINANCE`
  VIEW specifically); Notifications filter their own content the same
  way, in SQL. New frontend `auth`/`users` features; every existing
  route wrapped in `RouteGuard`; every manage-only button across every
  prior feature now permission-gated. `cargo test` **778/778 passing**
  (718 before this phase + 60 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 16.1" entry.
- **Phase 16.2 (complete, 2026-10-08)** — Audit Log & User Activity
  Tracking: 1 new table (`audit_logs`, migration 0017,
  `username_snapshot`/`full_name_snapshot` so history survives a later
  username change or deactivation), one centralized
  `audit_service::record_event` helper wired into ~33 existing
  mutating commands across Children/Parents/Employees/Classes/
  Subscriptions/Finance/Attendance/Planning/Users/Settings — never a
  scattered `created_by` column per table. Actor identity always comes
  from the already-authenticated `auth::CurrentUser`, never the
  frontend. Append-only (no update/delete audit function exists),
  Admin-only (no `AUDIT_LOG` permission-matrix entry at all), written
  only *after* the business mutation already succeeded. Idempotent
  barcode re-scans and a single payment action each produce exactly
  the right number of entries (zero extra, never duplicated) — both
  proven by dedicated pure-function unit tests
  (`audit_action_for_barcode_outcome`/
  `audit_action_for_subscription_count`). New Admin-only "Historique
  des activités" page (`/activity-history`) with DB-side user/module/
  action/date-range/search filtering and pagination. Not fully atomic
  with the business mutation it describes — a documented, accepted
  limitation, not solved this phase. `cargo test` **826/826 passing**
  (778 before this phase + 48 new). Full detail in
  `DEVELOPMENT_LOG.md`'s "Phase 16.2" entry.
- **Phase 16.3 (complete, 2026-10-11)** — Professional Child-Specific
  Attestation d'Inscription: redesigned the existing attestation PDF
  in place (no new page/selector/modal). Data now resolved per
  `child_id` on every generation: the child's *current* class (name +
  that class's own `school_year`, falling back to the
  `CURRENT_SCHOOL_YEAR` placeholder only when no class is assigned),
  every linked parent/guardian with a French relation label (never
  assuming exactly one father and one mother), the child's
  `registration_number` as the administrative reference, and real
  `creche_settings` via the same `resolve_creche_header`/
  `load_creche_settings_logo` helpers `receipt.rs` already used
  (`attestation.rs` used to read the hardcoded `CRECHE_INFO` directly;
  `card.rs` was deliberately left unmigrated, out of scope). Visual
  redesign: navy accent + neutral gray + black, thin dividers,
  balanced margins, a reserved signature/stamp area, no photo. New
  `text_layout::wrap_text_to_width` shared helper handles long names/
  addresses without clipping or overlapping the signature area. A new
  `pdf_commands::sanitize_file_name_component` helper makes the
  Save-As suggested file name
  (`Attestation_Inscription_<NomEnfant>_<RegistrationNumber>.pdf`)
  Windows-safe while keeping accented French characters. Zero schema
  change (still 17 migrations), zero new dependency, authorization and
  "Voir PDF"/"Télécharger" button behavior unchanged, Audit Log
  deliberately not extended (no PDF action/module exists in its closed
  enums, and this phase's own brief cautioned against expanding it or
  auditing a repeatable preview). `cargo test` **854/854 passing** (826
  before this phase + 28 new). Full detail in `DEVELOPMENT_LOG.md`'s
  "Phase 16.3" entry.
- **Phase 16.4 (complete, 2026-10-11)** — First Subscription vs.
  Renewal Fee Rule: a child's very first subscription ever includes
  "Frais d'inscription" + "Frais de livres" + "Frais d'abonnement"; any
  later subscription for that same child includes "Frais d'abonnement"
  only. Classification is purely backend-derived
  (`child_subscription_repository::is_first_subscription_for_child` —
  true iff no other row for the same child has a smaller `id`, a
  stable proxy for creation order since the only write path always
  inserts chronologically) — never a stored column, never trusted from
  the frontend (`AssignSubscriptionInput` has no such field at all). A
  `CANCELLED`/expired/plan-changed/gapped prior subscription all still
  count as real history; none reset "first" status. Enforced where it
  actually matters — `pdf_service::generate_child_subscription_receipt_pdf`
  re-derives it fresh every time and zeroes
  `registration_fee`/`books_fee` for a renewal
  (`resolve_applicable_fees`), which `receipt.rs`'s existing
  conditional lines already omit with **zero template changes**. The
  same classification now also drives `AssignSubscriptionDialog`'s/
  `computeSubscriptionFinancials`'s computed totals — same UI, same
  fields, same buttons, only the numbers correct themselves. Zero
  schema change (still 17 migrations), zero new dependency,
  authorization/audit unchanged. `cargo test` **873/873 passing** (854
  before this phase + 19 new). Full detail in `DEVELOPMENT_LOG.md`'s
  "Phase 16.4" entry.
- **Phase 16.5 (complete, 2026-10-11)** — Subscription Financial
  Consistency & Receipt Verification: a stabilization/audit phase, not
  a redesign. Exhaustively re-verified every subscription financial
  calculation path (creation/renewal preview, both "Voir détail"
  dialogs, Subscription Monitoring, discount, partial payment,
  remaining amount, payment status, receipt, finance transactions)
  against Phase 16.4's first-vs-renewal rule. **Outcome: zero
  consistency defects found** — confirmed the payment-progress
  pipeline (`register_subscription_payment`/
  `get_subscription_payment_snapshot`) never re-derives a total from
  `registration_fee`/`books_fee` at all, so Phase 16.4's single
  upstream fix (the dialog's "Total à payer") was structurally
  sufficient for every downstream figure; confirmed historical
  classification stays row-relative (a first subscription stays
  `FIRST_SUBSCRIPTION` forever, even once later renewals exist);
  confirmed no N+1 classification query exists. **No business-logic
  file was modified** — only 6 new tests were added (4 in
  `pdf_service.rs` proving the base-total/discount arithmetic with
  concrete numbers, 2 end-to-end tests in
  `child_subscription_service.rs` spanning a first subscription and
  its renewal for the same child). Zero schema change (still 17
  migrations), zero new dependency, zero UI/template change — the
  production build produced byte-identical bundle hashes to Phase
  16.4's own build. `cargo test` **879/879 passing** (873 before this
  phase + 6 new). Full detail in `DEVELOPMENT_LOG.md`'s "Phase 16.5"
  entry.
- **Phase 17 (complete, 2026-10-12)** — Secure Automatic Backup &
  Restore: weekly automatic backups (local + an independently
  -verified optional USB copy), a new "Sauvegarde et restauration"
  section on the existing `/settings/creche` page (no new route, no
  redesign). SQLite snapshots always go through the Online Backup
  API (`rusqlite`'s `backup` feature), never a raw file copy — safe
  against WAL mode and concurrent activity. One new migration
  (`0018_create_backup_tables.sql` — `backup_settings` singleton +
  `backup_runs` history, **migration count 17 → 18**). Backs up
  `database/creche.sqlite` plus every file under `media/`/`documents/`
  (excluding each child's own regenerable `generated/` PDFs) — the
  exact directory list read from the real storage-service source,
  never assumed. Archive format: portable `.zip` + `manifest.json`
  (version/app-version/schema-migration-count/per-file SHA-256),
  relative forward-slash paths only, path-traversal-safe extraction.
  Restore is a twice-confirmed, 4-step flow (verify → review → stage
  → a separate final restart) — the live `database`/`media`/
  `documents` are only ever replaced at the *next* application
  startup, before any connection is open, with the previous versions
  renamed aside (never auto-deleted) for crash-safe recovery. No
  backup/archive is ever auto-deleted or overwritten. Restoring is
  hard `ADMIN`-only regardless of the Settings permission matrix.
  Weekly scheduling runs on a plain native thread (startup catch-up +
  hourly while-open check) — no OS service installed. A real
  production bug (a wrong USB-subdirectory-name computation) was
  caught and fixed by one of this phase's own new tests before
  shipping. New dependencies: `zip`, `sha2`, re-added `serde_json`,
  plus `libc`/`windows-sys` (narrowly `cfg`-gated, both already
  transitive — zero new compiled weight) — all justified, zero new
  npm dependencies. Disclosed limitations: the Windows disk-space
  branch was never compiled/tested on an actual Windows machine; no
  real USB hardware was available to test true removable-media
  detection; no encryption was added (explicitly permitted to defer).
  `cargo test` **940/940 passing** (879 before this phase + 61 new).
  Full detail in `DEVELOPMENT_LOG.md`'s "Phase 17" entry.

## Current Next Step

**No phase is currently in progress.** Phase 17 is the most recently
*shipped* work, and the project is fully green (940/940 tests, clean
`tsc`/`build`) with no known test fragility. No phase is
agreed as "next" yet — `CLAUDE.md` rule 14 ("do not start future
phases unless explicitly requested") still governs when to begin any
of the live options below; none should be started without the user
asking again.

Live options for what comes next:

1. **Windows desktop (toast/system-tray) notifications** — explicitly
   deferred by Phase 14.1's own scope boundary.
2. **The one remaining deferred Health Audit item**: reducing the
   `toErrorMessage` duplication (49+ copies — deliberately deferred by
   the 2026-09-30 cleanup pass, flagged as deserving its own explicit
   go-ahead rather than being bundled into a routine pass).
3. **Extend Scheduling**: a recurring-schedule engine, drag-and-drop,
   or a monthly/yearly calendar view — all explicitly deferred by that
   phase's own disclosed scope boundary.
4. **Extend existing Reports**: PDF export or Excel export for any of
   the seven report views, or Dashboard integration — all explicitly
   deferred so far.
5. **Settings-configurable attendance-anomaly thresholds**: the 3/7,
   3/30, 2/7 thresholds Phase 15.2 shipped are fixed Rust constants
   today — making them editable via Settings is a possible,
   not-yet-requested follow-up.
6. **Hide the remaining secondary MANAGE actions** Phase 16.1 left
   backend-only-protected on the frontend (e.g. "Assigner une classe"
   on the Child Profile) — a UX polish pass, not a security gap.
7. **Audit login/logout events, or widen audit coverage** to the
   handful of secondary mutations Phase 16.2 left unaudited (employee
   photo/document import, creche logo import) — both explicitly
   deferred by that phase's own scope boundary, not forgotten.
8. **Migrate `card.rs` onto `resolve_creche_header`/
   `load_creche_settings_logo`** — the same real-settings migration
   Phase 16.3 gave `attestation.rs`, deliberately left out of that
   phase's own scope ("do not alter Carte enfant").
9. **Add a dedicated `city` column to `creche_settings`** — Phase
   16.3's own disclosed gap: the attestation's "Fait à [Ville]" line
   still falls back to the hardcoded `CRECHE_INFO.city` because no
   stored alternative exists today.
10. **A future, separately-approved backup retention/encryption
    policy** — Phase 17 deliberately never auto-deletes any archive
    and deliberately added no encryption (both explicitly permitted
    to defer); verifying the Windows disk-space branch and true USB
    -hardware detection on a real Windows machine/real USB drive are
    also still outstanding, disclosed verification gaps from that
    same phase.

Smaller, lower-priority polish items (Classes/Employees/Parents have
no "Supprimer" button by deliberate 2026-09-30 decision — their unused
hooks were deleted rather than wired up, see Known Issue #8; no
"Cancelled" UI action for subscriptions; no "Voir détail"/"Imprimer
reçu" on the History table's past rows; the 5-day near-expiry window
could become a Settings field instead of a constant; etc.) are listed
in full in `PROJECT_STATUS.md`'s own "Next Recommended Step" section —
this file only summarizes the major-module ordering.

## Important Business Logic Decisions

- **A parent can be created from Child context.** From the Child
  Profile, "Ajouter le père"/"Ajouter la mère" opens a choice: create a
  brand-new parent (auto-linked to the child on creation) or associate
  an already-existing one. Both paths insert exactly one `child_parents`
  row and never duplicate a `Parent`.
- **An existing parent can be associated with a child** via
  `ParentSelector` (search + paginated table), without creating or
  modifying the `Parent` record.
- **Father/Mother relations are managed separately**, as independent
  `child_parents` link rows — replaceable or dissociable without ever
  touching the `Parent` record or their documents.
  `child_parents.relation`/`parent_documents.document_type` are
  deliberately free `TEXT`, not closed enums.
- **`delete_parent`/`delete_employee` are both genuine hard deletes** —
  a documented departure from rule 38 (Children are archived, never
  hard-deleted). No frontend UI calls either delete command today (nor
  `useDeleteClass` — see Known Issues). `subscription_plans` also
  supports a genuine hard delete, *blocked* at the database level
  whenever any child has ever subscribed to that plan.
- **Employee types are a closed, bounded set**: `TEACHER`, `RECEPTION`,
  `AIDE`, `CLEANING`, `DIRECTOR`, `OTHER` — enforced by both a Rust enum
  and a database `CHECK` constraint.
- **Employee status (`ACTIVE`/`INACTIVE`) is a lifecycle, not a
  delete.**
- **Only `ACTIVE` employees with `employee_type = 'TEACHER'` are
  selectable as a class's responsible teacher** —
  `class_service::validate_teacher` is the authoritative check.
- **A class's capacity is never stored as a running count** —
  computed on every read. A child belongs to *at most one* class at a
  time (`children.class_id`, nullable, `ON DELETE SET NULL`).
- **`SubscriptionPlan` and `ChildSubscription` are two separate
  entities, never merged.** A plan is a reusable template; a child
  subscription is one concrete, dated assignment with real history.
  "The current subscription" is always the most recently *started*
  row, never a stored flag.
- **A subscription's `end_date` is always computed server-side.**
  Never accepted as frontend input.
- **Subscription history is never overwritten. A renewal always
  inserts a new `child_subscriptions` row** — structural, not
  conventional: no `UPDATE`/`DELETE` code path exists for this table
  at all (aside from the one narrow, orthogonal `UPDATE` Phase 10.7
  added — see below).
- **A subscription's "expired"/"near expiry" state is purely derived,
  never stored.** `child_subscriptions.status` only ever holds `ACTIVE`
  or `CANCELLED`. The near-expiry window is `NEAR_EXPIRY_DAYS = 5`
  (`subscription-format.ts`), a single shared constant used by both
  the Child Detail page's "Renouveler" visibility and the Subscription
  Monitoring page's status badge — updated from an earlier
  undocumented 7-day default by Phase 10.6's own explicit spec.
- **A plan's own `Total` (price + fees) is never stored; the
  discounted final total is.** `child_subscriptions.amount_paid` holds
  that discounted total, persisted once at assignment/renewal time,
  never recomputed from the plan's possibly-since-changed current
  price.
- **`child_subscriptions.amount_paid` was deliberately never renamed**,
  even once Phase 10.7 introduced real cash-payment tracking with
  similar-sounding vocabulary ("Montant payé"). It keeps its exact
  Phase-10.4.1 meaning (the historically-locked final agreed total);
  three **new**, separate, purely additive columns
  (`paid_amount`/`remaining_amount`/`payment_status`, migration 0011)
  track how much of that total has actually been *received*. This was
  the only way found to add real payment tracking without touching the
  protected discount/`computeSubscriptionFinancials`/receipt-PDF
  calculation logic.
- **Every pre-existing subscription was backfilled as `UNPAID`**
  (migration 0011) when payment tracking was introduced — never
  assumed already paid, since no `financial_transactions` row exists
  proving cash was actually received under the new ledger. A
  disclosed, deliberate judgment call.
- **Registering a payment is one atomic operation, reused everywhere a
  payment can happen** (at assignment/renewal time, or later via
  "Compléter le paiement"):
  `financial_transaction_service::register_subscription_payment` runs
  the `child_subscriptions` `UPDATE` and the `financial_transactions`
  `INSERT` inside one `rusqlite::Transaction` — the first (and only)
  `UPDATE` this table has ever had, deliberately narrow (only the 3
  payment columns, only the exact row being paid) and orthogonal to
  the "a renewal only ever `INSERT`s" guarantee above.
- **A service may call another service's function directly** (Phase
  10.7.1's new precedent) when reusing a full validated operation, not
  just a data read — `child_subscription_service` calling
  `financial_transaction_service::register_subscription_payment` is
  the one instance of this so far.
- **A payment's "Type" (payment history) reuses each transaction's own
  auto-generated `notes` field** rather than inventing a new stored
  "payment type" concept.
- **Generated PDFs reuse one shared architecture — there is, and will
  only ever be, one PDF system in this project.** A new document type
  is added as a new sibling module inside `pdf_service/`, never a
  parallel system. Every document reads crèche identity from
  `creche_settings` now (falling back to `CRECHE_INFO`), and the same
  `logo::load_logo`/OS-default-viewer-print convention holds.
- **Modules stay separated and maintainable — a new feature is added
  as new files, not by reworking an existing module's own files.**
  Verified via a file-modification-time scan at the end of every phase
  (11 phases deep, no exception yet) — this is why "Protected Working
  Modules" claims in `PROJECT_STATUS.md` are meaningful, not just
  intentions.
- **Files are never stored as BLOBs anywhere in this project.**
- **Small generic helpers are duplicated, not shared**, whenever the
  original is private or its file is off-limits to modify for a given
  step (`escape_like`, `require_non_empty`, `normalize_optional`,
  `parse_iso_date`, `toErrorMessage`, `use-debounced-value.ts`,
  `formatDateFr`, `todayIsoDate`, etc.) — always documented inline as
  deliberate. The 2026-09-29 Health Audit quantified the largest
  instance: `toErrorMessage` alone is now duplicated 49 times.
- **Cross-feature reads/calls are a precedented, deliberate pattern** —
  a service may read another module's `pub(crate)` repository (or, as
  of Phase 10.7.1, call its service function) directly; a frontend hook
  or component may call another feature's own API/hook/component
  directly for display or reuse purposes — always consuming an
  existing public surface, never modifying the module being read from.
- **Sensitive data never leaves its dedicated section**:
  `allergies`/`medical_notes`/the medical certificate are confined to
  "Informations médicales".
- **Documentation is layered on purpose**: `CLAUDE.md` = permanent
  rules; `PROJECT_STATUS.md` = living, code-verified snapshot;
  `DEVELOPMENT_LOG.md` = append-only chronological record; this file =
  a condensed digest of all three, not a fourth source of truth.

## Known Issues

*(Numbered to match `PROJECT_STATUS.md`; see that file for full detail
and the complete, current list — it now runs to 12 items after the
2026-09-29 Health Audit and Phase 11.1.)*

1. **Child card PDF prints the parent's phone number**, contradicting
   `CLAUDE.md` rule 75. Unresolved — needs a deliberate decision.
2. ~~Dashboard "Groupes" stat was a hardcoded placeholder~~ — resolved
   once Phase 10.2 shipped a real `classes` table.
3. **No `.git` repository exists** for this project.
4. **"Activité récente" only shows registrations, not profile edits.**
5. **`delete_parent`/`delete_employee` are hard deletes**, unlike every
   Children-module entity. Backend commands still exist (untouched,
   still tested) but **as of 2026-09-30 have zero frontend caller by
   deliberate choice**, not oversight — see #8 below.
   `delete_subscription_plan` is the one entity with a real, working
   delete button (blocked while in use).
6. **(Health Audit) single ~1MB JS bundle, no route-based code
   splitting** — a real cost on the target i3/4GB/HDD hardware.
   **Still open** — deliberately deferred by the 2026-09-30 cleanup
   pass as a larger, separate undertaking.
7. ~~(Health Audit) 23 of 25 backend test modules run without `PRAGMA
   foreign_keys = ON` by default~~ — **resolved 2026-09-30**:
   `run_pending_migrations_for_tests` now applies the same pragmas
   `init` does before running migrations (`CLAUDE.md` rule 84). Full
   suite re-verified at 492/492 with FK enforcement active in every
   test.
8. ~~(Health Audit) three orphaned delete hooks
   (`useDeleteParent`/`useDeleteEmployee`/`useDeleteClass`)~~ —
   **resolved 2026-09-30 by deletion**, not by wiring up "Supprimer"
   buttons — confirmed with the user first, since these front real,
   undoable hard-delete commands (a data-loss-risk decision, not a
   routine cleanup choice). Backend commands left dormant/untouched.
   `CLAUDE.md` rule 85 added: no more speculative hooks built ahead of
   a real caller.
9. ~~(Health Audit) two unused dependencies~~ — **resolved 2026-09-30**:
   `@tauri-apps/plugin-opener` and `serde_json` both removed, after
   re-confirming zero usages of either.
10. **(Health Audit) `toErrorMessage` duplicated 49+ times** — the
    project's own established convention (see Business Logic
    Decisions), now quantified (and growing — Phase 11 added 2 more
    copies). **Still open** — deliberately deferred by the 2026-09-30
    cleanup pass as a larger, separate undertaking.
11. **(Health Audit) N+1-shaped IPC pattern in
    `useRowPhotoPreviews`** (Subscription Monitoring page, and now also
    the Attendance roster/ledger tables' own duplicated copy) —
    bounded by page size, real latency risk specifically on mechanical
    HDD. Not touched.
12. ~~`financial_transaction_service::tests::get_financial_statistics_reflects_a_registered_payment`
    was a pre-existing, time-fragile test~~ — **resolved 2026-10-04 by
    Phase 11.2**: it hardcoded a payment `entry_date` of
    `"2026-09-05"` and asserted it fell within SQLite's real-clock
    "this month," which broke once real time advanced into October.
    Fixed by deriving the test's date from `SELECT date('now')` inside
    the test itself, same pattern an existing sibling repository-level
    test already used — zero production code changed, assertion not
    weakened. `CLAUDE.md` rule 93 added: tests must derive dates from
    SQLite's own clock when the production logic they exercise does.

Resolved issues (previously listed here, no longer open): Parent
document storage/opening (Step 9.6.8), `ChildForm`'s "Classe" dropdown
(Phase 10.3.1), the 2026-09-30 Health Audit Cleanup pass's #7/#8/#9,
and — as of Phase 11.2 — #12 above. See `PROJECT_STATUS.md`'s "Health
Audit Cleanup — 2026-09-30" and "Phase 11.2" sections for full detail
on what was and wasn't acted on.

---

## Executive Dashboard — 2026-11-07

Dashboard backend = `dashboard_overview_{models,repository,service,commands}` (7 read-only commands, each permission-gated; see CLAUDE.md rules 212–215). Frontend = `src/features/dashboard/` (independent widgets via `useDashboardWidget`, SVG charts, scoped `styles/dashboard.css`) and `src/pages/dashboard-page.tsx`. Old `get_dashboard_stats` command still exists but is unused by the frontend. Unverified: all visual/animation behaviour, responsive layouts, Windows, `tauri build`.
