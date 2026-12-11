# Project Status

> This file is a snapshot, not a rulebook. Permanent architecture/process
> rules live in `CLAUDE.md`. This file records *where the project actually
> stands right now*, verified against the source code (not assumed from
> `CLAUDE.md` alone). Update it whenever a step is completed, started, or
> a known issue is found or resolved.

- **Project name**: Creche Manager
- **Last verified against source**: 2026-11-07 (pre-compaction CHECKPOINT,
  then the Cash Register regression fix; see the sections below)
- **Verification method**: full read of `CLAUDE.md`, plus direct inspection
  of `src/`, `src-tauri/src/`, `src-tauri/Cargo.toml`, `package.json`, and
  the migrations folder. No `.git` repository exists in this project
  directory, so no commit history was available as supporting evidence —
  conclusions below are based entirely on the current on-disk code.

## CHECKPOINT 2026-11-07 — state before automatic context compaction

> Documentation-only checkpoint. Nothing in the application, database,
> dependencies or configuration was changed to write it. Information is
> labelled **VERIFIED** (re-checked in this checkpoint or produced by a
> command run during the work), **OWNER-REPORTED** (from the owner's
> messages/screenshots) or **UNVERIFIED** (observed but not reproduced).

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

### Verified project facts
- **VERIFIED**: no `.git` repository exists in `creche-manager/` (`git
  rev-parse` fails). The tool environment claimed a git repo; it is wrong.
  There is therefore no branch, commit or working-tree status to report;
  "files changed by the last task" below comes from file modification
  times plus the work itself.
- **VERIFIED**: 20 migrations (`0001` … `0020_cash_register.sql`).
- **VERIFIED (last full runs, this session)**: `cargo test` 1039 passed / 0
  failed; `npx vitest run` 12 passed (3 files); `npx tsc --noEmit` clean;
  `npm run build` clean; `cargo clippy --all-targets` 1 pre-existing
  warning (`services/pdf_service.rs`, `for_kv_map`). Precision: after the
  full 1039 run, one compile-only change was made (a
  `#[allow(clippy::too_many_arguments)]` on a test helper in
  `cash_service.rs`); afterwards clippy was re-run (1 warning) and the
  `cash_service` subset re-run (41 passed). The full suite was **not**
  re-run after that attribute; the frontend checks pre-date it and are
  unaffected by it.
- **NOT EXECUTED anywhere**: every manual / GUI test; anything on Windows;
  any command-level (Tauri `State`) test.

### Task status table
| Task | Status | Notes / files | Test status | Next action |
|---|---|---|---|---|
| Cash payments at assignment / renewal reach the Caisse | IMPLEMENTED_NOT_TESTED in the real app → **MANUAL_VERIFICATION_PENDING** | `services/child_subscription_service.rs`, `repositories/cash_repository.rs`, `services/cash_service.rs`, `commands/child_subscription_commands.rs`, `features/subscriptions/components/assign-subscription-dialog.tsx`, `features/subscriptions/types/subscription.ts` | 9 new Rust tests pass; 6 shown to fail without the fix; dialog + command glue untested at runtime | Owner runs acceptance test |
| Phase 19 — Cash register (migration 0020) | COMPLETED (code + automated tests) / MANUAL_VERIFICATION_PENDING | `cash_*` files in models / repositories / services / commands; `features/finance/{pages/cash-page,components/cash-*,open-cash-dialog,close-cash-dialog,manual-cash-movement-dialog,hooks/use-cash*,lib/cash-format,api/cash-api}` | 36 Rust + 5 vitest | Owner runs the 56-step Phase 19 checklist (in the Phase 19 final report) |
| Phase 18 — Expenses / Gestion des charges (migration 0019) | COMPLETED / MANUAL_VERIFICATION_PENDING | `expense_*` backend files; `features/finance/{pages/expenses-page,components/expense-*,expenses-*}` | 42 Rust + 5 vitest | Owner runs the 53-step Phase 18 checklist |
| Restore lifecycle bug fix (BackupSettingsCard) | COMPLETED / MANUAL_VERIFICATION_PENDING | `features/backup/components/backup-settings-card.tsx` (+ test) | 1 vitest, shown to fail without fix | Owner confirms Restore on macOS, then Windows |
| Restore intermittent-failure fixes (lock scoping, `picking` guard) | COMPLETED (real improvements; not the actual root cause) | `commands/backup_commands.rs`, `restore-backup-dialog.tsx` | 3 Rust tests | none |
| Dashboard "Groupes" real count | COMPLETED | `models/dashboard.rs`, `child_service.rs`, `class_repository.rs`, `dashboard-page.tsx` | 7 Rust tests | none |
| Sidebar "Sauvegardes" → Settings backup section | COMPLETED | `config/navigation.ts`, `app-sidebar.tsx` (key = label) | tsc/build | none |
| Windows installer rebuild + Windows validation | PENDING | — | NOT VERIFIED | Owner: `cargo tauri build` on/for Windows, repeat acceptance tests |
| Repair of historical NULL-method assignment/renewal payments | NOT_STARTED — **awaiting owner decision** | query in the regression section | — | Owner decides |

### Code-state per file touched by the LAST task (state codes from the checkpoint brief)
- `child_subscription_service.rs` — F (tested) : new `payment_method` field, early validation, forwarded to payment registration.
- `cash_repository.rs` — F : `list_subscription_transaction_ids`.
- `cash_service.rs` — F : `sync_subscription_payments_cash_effect` + 9 regression tests.
- `child_subscription_commands.rs` — E (integrated, covered only through the functions it calls) : one resync call after commit.
- `assign-subscription-dialog.tsx`, `subscription.ts` — G (implemented, type-checked and built, awaiting manual verification).
- Nothing is code-generated-but-unsaved, partially generated, or saved-but-unintegrated.

### Open decisions / known issues (none of these were worked on)
1. **Historical payments**: assignment / renewal payments recorded before 2026-11-07 have `payment_method IS NULL`, never reached a Caisse, and whether any were really cash is unknowable from the data. Not repaired. Same for any closed session they would belong to.
2. **Unassigned cash rows** (e.g. CHG-000023, created with no open Caisse) can be listed but not attached later — by design, needs an explicit workflow if wanted.
3. **No warning when quitting / logging out with a Caisse open** — not attempted (no clean lifecycle hook).
4. **UNVERIFIED observation**: `PaymentMethod` derives `serde(rename_all = "UPPERCASE")`, so `BankTransfer` serializes as `"BANKTRANSFER"` in `FinancialTransaction` / report row JSON, while the TypeScript labels expect `"BANK_TRANSFER"`. If real, bank-transfer rows could show an empty method label in some tables. Not reproduced, not fixed. (Phase 18/19 DTOs avoid it by using `as_str()`.)
5. Command-level glue (payment / charge / assign → cash resync) has no automated test (needs a Tauri `State` harness this project has never had).
6. `npm audit`: 12 pre-existing advisories in dev tooling (`shadcn` tree, `@modelcontextprotocol/sdk`); untouched.
7. Older Known Issues list below (e.g. child-card phone number vs. rule 75) was **not re-verified** in this checkpoint.
8. Windows-specific code (`GetDiskFreeSpaceExW`, native dialogs, installers) has never run in this project's environment.

### Continuation plan for the next session
1. Read, in order: `CLAUDE.md` (esp. rules 14, 175, 188-190, 199-208), this checkpoint, the "Cash Register regression fix" section, `AI_PROJECT_CONTEXT.md`'s checkpoint, then the last entry of `DEVELOPMENT_LOG.md`.
2. Do **nothing else** until the owner replies. If the owner reports a problem with the acceptance test, inspect (read-only first) `assign-subscription-dialog.tsx` → `assign_subscription_to_child_command` → `child_subscription_service::assign_subscription_to_child` → `cash_service::sync_subscription_payments_cash_effect` → `cash_repository`.
3. Likely files for any follow-up: the six files listed above. Protect: expenses, manual movements, opening/closing, closed sessions (triggers), reports, pricing, historical rows.
4. Tests to run for any follow-up: `cargo test` (expect 1039+ passing), `cargo clippy --all-targets`, `npx tsc --noEmit`, `npx vitest run --config vitest.config.ts`, `npm run build`.
5. Acceptance criteria are those in the regression section's manual acceptance test.

## Cash Register regression fix — payments taken at assignment / renewal (2026-11-07)

**Defect (reproduced by code trace and by tests that fail without the
fix)**: a payment taken while registering a child or renewing a
subscription was saved but never reached the open Caisse (Caisse n°8
showed `Paiements espèces = 0`), while cash charges and "Compléter le
paiement" payments did.

**Exact root cause — two independent gaps on one path**
(`assign_subscription_to_child_command` →
`child_subscription_service::assign_subscription_to_child`):
1. The initial payment was registered with a hard-coded
   `payment_method: None` (the dialog had no method field), so its ledger
   row was never `CASH` and was never eligible for the register.
2. The command never called the cash resync that `register_subscription_payment_command`
   and the charge commands call, so even a CASH row would not have been
   linked. (My Phase 19 note that the sync was "called after payment
   creation" overstated its coverage: it was wired into only some paths.)
Renewals use the same dialog and command, so both scenarios shared the cause.

**Fix (no migration, no schema change)**
- `AssignSubscriptionInput.payment_method: Option<String>` (backward
  compatible), validated *before* the subscription row is inserted, and
  passed to the existing payment registration.
- `cash_repository::list_subscription_transaction_ids` +
  `cash_service::sync_subscription_payments_cash_effect`: idempotent
  resync of a subscription's ledger rows; called by the assign command
  after commit (failures are logged and never fail the assignment —
  the row then shows as "non affectée à une caisse", same as elsewhere).
- Frontend: `AssignSubscriptionDialog` gains a "Mode de paiement" select
  (default Espèces, the same default as "Compléter le paiement"; shown
  only when a payment amount > 0), sent as `payment_method`. No other UI
  change.

**Integrity**: one movement per payment (unique `financial_transaction_id`
plus an idempotent sync, re-run safely); attached only to the open
session; unspecified / bank / card / other never move the register; no
open session → not attached, reported as unassigned (unchanged policy);
closed sessions are never rewritten; payment amounts, dates, references
and the revenue ledger are untouched.

**Not changed**: expense workflow, manual movements, opening / closing,
reports, pricing, historical data. **Historical rows are NOT repaired**:
subscription payments registered at assignment / renewal *before* this fix
have `payment_method IS NULL`, so they are not cash and never reached any
Caisse; whether any of them were really cash cannot be known from the
data. Read-only way to list them:
`SELECT id, entry_date, amount, source_id FROM financial_transactions
WHERE source_type = 'CHILD_SUBSCRIPTION' AND payment_method IS NULL;`
Correcting them (and any closed sessions) needs an explicit decision.

**Verification**: `cargo check` clean; `cargo clippy --all-targets` — 1
pre-existing warning; `cargo test` — **1039/1039** (1030 + 9 new: initial
7 000 / 9 000 DA, renewal, non-cash and unspecified, no open register,
repeated / completed payment, invalid method, request compatibility,
closing, restart persistence); six of the new tests were shown to FAIL
with the old hard-coded `None` and pass with the fix; `npx tsc --noEmit`
clean; `npx vitest` 12/12; `npm run build` clean. **Not verified**: the
Tauri command glue itself and the dialog (need a running app — no GUI
session was available); the manual acceptance test is pending. No git
repository exists in this project, so there is no git status to report.

## Phase 19 — Cash Register Management / Gestion de la caisse (2026-10-17)

A cash-session module in the Finance area (route `/finance/cash`, nav
"Caisse", `FINANCE` permission). It tracks **cash on hand**, kept
strictly apart from Revenus / Charges / Résultat net.

- **Baseline verified**: Phase 18, 19 migrations, 994 Rust tests, 7
  frontend tests — matched the brief.
- **One discrepancy found and handled**: Phase 18 charges had no payment
  method (the column existed but was always NULL), so a "cash expense"
  could not be identified. Charges now take an optional "Mode de
  paiement" (Phase 18 form/service/repository extended, additive);
  existing charges stay unspecified = not cash.
- **Model (migration 0020, 19 → 20)**: `cash_sessions` (OPEN → CLOSED
  only; opening fund ≥ 0; closing snapshot incl. theoretical / counted /
  difference / in-out totals / closing user + time; user ids with name
  snapshots) and `cash_movements` (payment-in, charge-out, manual in/out,
  deposit, withdrawal, adjustment ±; direction derived from type and
  CHECK-enforced; amount > 0; ACTIVE | CANCELLED, never deleted; linked
  automatic movements reference `financial_transactions` through a UNIQUE
  column). A partial unique index allows one OPEN session; triggers make
  a CLOSED session and its movements immutable. No second ledger.
- **Behaviour**: open (fund, user, time, note) → live theoretical balance
  `fund + active in − active out` (SQLite aggregate, rounded to 2
  decimals) → manual movements (reason required) → close with the counted
  cash; difference = counted − theoretical, signed, never clamped, never
  becomes revenue/expense. No reopening. History: DB-side filter (status,
  date range, users), sort, pagination; per-session paginated movements
  (date, type, reference, description, in, out, user, status).
- **Ledger linkage**: cash payments and cash charges are linked to the
  open session by an idempotent sync called after payment creation and
  after charge create / edit / cancel. No open session → nothing is
  attached; the row is listed as "non affectée à une caisse" (only rows
  created since the first session ever). Open session: edits and
  cancellations of the source follow. Closed session: left untouched.
- **RBAC / audit**: `FINANCE` view / manage reused. Open, close, manual
  movement and movement cancellation are audited by `cash_service` inside
  the same transaction (generic `Create`/`Update`, entities
  `CASH_SESSION`/`CASH_MOVEMENT`); reads and rejected attempts are not.
- **Backup/restore**: the tables live in SQLite, so the existing Online
  Backup API snapshot carries them with no backup change — pinned by a
  test. No new files.
- **Frontend**: `features/finance/` gained `cash-page` and the open /
  close / manual-movement dialogs, session summary, movements table and
  history card; French error mapping; existing primitives only; no new
  dependency; no polling (reads on mount / explicit reload, a reload
  never blanks the page).
- **Verification**: `cargo check` clean; `cargo clippy --all-targets` — 1
  pre-existing warning (`pdf_service.rs`); `cargo test` — **1030/1030**
  (994 + 36 new: 32 cash service/RBAC/audit/closure/history/real-payment,
  3 migration 0020, 1 backup snapshot); `npx tsc --noEmit` clean;
  `npx vitest` — 12/12 (7 + 5 new); `npm run build` clean.
- **Not implemented / limitations**: no GUI session was available, so the
  manual smoke checklist was **not performed**. No exit/logout warning
  while a session is open (would need lifecycle plumbing; documented as
  future). Unassigned cash rows can be seen but not attached afterwards.
  Single register only; no reopening, no bank reconciliation, no
  discrepancy accounting, no hardware (all explicit non-goals).
- **Next**: run the smoke test on macOS / Windows and rebuild the Windows
  installer; then decide on an explicit correction workflow for closed
  sessions if the business needs one.

## Phase 18 — Expense Management / Gestion des charges (2026-10-17)

A complete charges module inside the existing Finance area (route
`/finance/expenses`, nav item "Charges", `FINANCE` permission). **Naming
note**: the request called this "Phase 16.5" with a baseline of 873
tests / 17 migrations; both were stale (16.5 is the Subscription
Financial Consistency phase, and the real baseline was 952 tests / 18
migrations after Phase 17), so it is Phase 18 and the migration is 0019.

- **Design decision**: no second ledger. A charge is a
  `financial_transactions` row (`type='EXPENSE'`, `source_type='OTHER'`
  — reserved for exactly this by migration 0011); categories are the
  existing `financial_categories` (EXPENSE side). Every report already
  summed that table, so Revenus / Charges / Résultat net
  (`net_balance = revenue − expenses`) needed no new formula. Money
  stays `REAL`, the ledger's existing representation (integer cents
  would have been inconsistent with the table it shares).
- **Migration 0019 (18 → 19)**, purely additive: `financial_categories.is_active`;
  `financial_transactions.status` (`ACTIVE`/`CANCELLED`, existing rows
  backfilled ACTIVE), `label`, `supplier`, `invoice_number`,
  `invoice_attachment_path`, `invoice_attachment_name`; unique index on
  category (name NOCASE, type); status indexes. Tested on a populated
  18-migration database, idempotent on second startup, FK-clean.
- **Backend**: `expense_repository.rs`, `financial_category_repository.rs`,
  `expense_service.rs`, `expense_attachment_service.rs`,
  `expense_commands.rs` (15 commands), `models/expense.rs`. Existing
  ledger list/statistics and every financial-report query now exclude
  `CANCELLED` rows (unconditional condition; no-op for all pre-existing
  data).
- **Capabilities**: category create/rename/deactivate/reactivate (never
  delete); charge create/edit/cancel (cancel never deletes; cancelled
  is immutable, listed, excluded from totals); DB-side search (label,
  supplier, invoice number, `CHG-000042` reference), category / status /
  date filters, sort whitelist, pagination, totals; invoice
  attach/replace/remove/view/save-as (PDF/JPG/PNG ≤ 10 MB, extension +
  magic bytes, generated on-disk names, re-validated stored path,
  file-then-row ordering so the DB never points at a missing file).
- **Reports**: the Finances report cards now read "Revenus" / "Charges"
  / "Résultat net" (a negative result is shown, never clamped), the
  trend legend likewise, plus a new "Charges par catégorie" table
  (SQLite `GROUP BY`; shown as non-applicable when a class / plan /
  child / payment-method / revenue-only filter can never match a
  charge). Financial reports have no PDF/export, so none was added; the
  dashboard has no financial section, so it was left alone.
- **RBAC**: `FINANCE` `VIEW` reads / opens invoices; `FINANCE` `MANAGE`
  mutates; the breakdown also needs `REPORTS` `VIEW`. **Audit**: every
  charge/category/invoice mutation (module FINANCE, entities EXPENSE /
  EXPENSE_CATEGORY, generic actions — no audit schema change); reads
  never audited.
- **Backup/restore**: invoices live under `documents/expenses/<id>/`,
  already inside the Phase 17 backup scope — pinned by a test; no
  backup code changed.
- **Frontend**: `features/finance/` gained `expenses-page`, form and
  category dialogs (React Hook Form + Zod), filters, table, hooks, API,
  French error mapping (backend messages stay English, rule 5).
  Existing UI primitives only; no dependency added.
- **Incidental fix**: a pre-existing flaky test scaffold
  (`snapshot.rs`'s temp directory name could collide across parallel
  tests) was made unique with an atomic counter; it failed 3/3 runs
  under the larger suite and passes 5/5 now. Test-only change.
- **Verification**: `cargo check` clean; `cargo clippy --all-targets` —
  1 pre-existing warning (`pdf_service.rs`, untouched); `cargo test` —
  **994/994** (952 + 42 new: 27 expense service/report/RBAC/audit, 11
  attachment, 3 migration, 1 backup-scope pin); `npx tsc --noEmit`
  clean; `npx vitest run` — 7/7 (5 new); `npm run build` clean.
- **Known limitations**: no desktop GUI session was available, so the
  manual smoke checklist was **not performed**; native file pickers and
  the OS default viewer for invoices are unexercised. Reports have no
  amount-range filter or per-supplier report. Charges cannot be
  un-cancelled (by design). No recurring charges, budgets, payroll or
  VAT (explicit non-goals). Backend validation messages are English
  internally and translated in the UI; an unmapped message falls back
  to a generic French sentence.
- **Next**: perform the smoke checklist on macOS and Windows, then
  rebuild the Windows installer.

## Restore Lifecycle Bug: Confirmed Root Cause & Fix (2026-10-12)

Follow-up to the entry below: the user reproduced the exact same
"Choisir et vérifier closes the picker, dialog stays, nothing
happens" failure *after* the previous two fixes (connection-lock
scoping, the `picking`/stale-request guard) shipped — stronger
evidence than static review, so the earlier diagnosis was re-opened
rather than assumed correct. This time the actual root cause was
found and fixed, and proven with a real, failing-then-passing
regression test (this project's first frontend test of any kind).

- **Confirmed root cause**: `src/features/backup/components/backup-settings-card.tsx`,
  `BackupSettingsCard`'s own early-return condition was
  `if (loading || !status)`. `loading` becomes `true` for *every*
  background `reload()` — not just the true initial load — including
  the one its own `window.addEventListener("focus", ...)` listener
  fires on **every native dialog close**, since the webview regains
  OS focus the instant any native picker dismisses. That early-return
  branch does not render `<RestoreBackupDialog>` at all, so each time
  it fired, the dialog **unmounted** mid-flight — discarding whatever
  the user had just picked and was in the middle of verifying — then,
  once the background status refetch resolved (fast, since it's a
  local SQLite read), **remounted a brand-new instance** at its
  initial "pick" step, since `restoreDialogOpen` itself lives in the
  parent and survives. The late-resolving pick/verify promise then
  tried to update state on the now-unmounted old instance, which
  React silently no-ops — exactly "no error, dialog back to the
  picker." The two earlier fixes operated on the (reasonable, but
  wrong) assumption that the dialog's own component instance survives
  the whole flow; it does not, so neither could have fixed this.
- **Fix**: changed the condition to `if (!status)` — a background
  reload (window-focus-triggered, or the explicit "Actualiser"
  button, or any post-mutation reload) now updates `status` in place
  without ever unmounting the already-rendered card or its children.
  `loading` was removed from this component's destructuring entirely
  (no longer needed once the gate no longer reads it).
- **Regression test** (`src/features/backup/components/backup-settings-card.test.tsx`,
  this project's **first frontend test ever**): renders
  `BackupSettingsCard`, opens Restore, clicks "Choisir et vérifier"
  (picker left genuinely pending), fires `window`'s `"focus"` event
  to simulate the native dialog closing (with the *background status
  reload* also left genuinely pending, so React actually commits the
  intermediate state the way the real IPC round trip does), then
  resolves the picker and the verification — and asserts the
  verification result is still shown. **Verified against the actual
  bug**: temporarily reverted the fix and confirmed this exact test
  fails (dialog shows the picker step again, not the result); restored
  the fix and confirmed it passes.
- **New frontend test infrastructure** (minimal, dev-only, zero
  production impact — confirmed by an unchanged `npm run build` output):
  `vitest`, `jsdom`, `@testing-library/react`, `@testing-library/jest-dom`
  added as devDependencies; `vitest.config.ts` (deliberately separate
  from `vite.config.ts`, the one Tauri actually builds with) +
  `src/test/setup.ts` + a `"test": "vitest run --config vitest.config.ts"`
  script. `npm audit` lists 12 pre-existing advisories, all in
  unrelated existing dev tooling (`shadcn`'s own dependency tree,
  `@modelcontextprotocol/sdk`) — none in `vitest`/`jsdom`/
  `@testing-library/*`.
- **Verification**: `cargo test` — 952/952 passing (unchanged; no Rust
  file touched this round). `npx tsc --noEmit` — clean. `npm run
  build` — clean, same chunk sizes as before (test files are never
  bundled). `npx vitest run` — 1/1 passing.
- **Backup creation, scheduler, USB copy, archive/checksum
  verification, and both restore confirmation stages**: unchanged.
  The two previous fixes (lock-scoping, `picking` guard) remain in
  place as legitimate, independent improvements — this fix is
  additive to them, not a replacement.
- **Deployment**: the Windows executable needs rebuilding to pick up
  this fix. Real native-dialog/WebView2 runtime behavior on Windows
  remains **NOT VERIFIED** from this macOS-only environment — only
  the React lifecycle bug itself (platform-independent, pure
  JS/React) was reproduced and fixed, with a real regression test
  behind it.

## Restore Intermittent Failure: Root Cause Analysis & Fix (2026-10-12)

Follow-up to the Baseline Audit below: the user reproduced the
"Choisir et vérifier" hang on **macOS as well as Windows**, ruling out
the earlier "Windows-only native dialog" hypothesis and confirming
this is a real, cross-platform code issue. Two genuine, demonstrable
defects were found and fixed by direct code inspection (not by
attaching a debugger to a live hang, which this environment cannot
do) — both match items explicitly named in this investigation's own
checklist.

- **Backend defect — the shared database connection was held during
  slow, unrelated file I/O.**
  `verify_backup_archive_command`
  (`src-tauri/src/commands/backup_commands.rs`) locked the shared
  `Mutex<Connection>` for its auth check and then kept that same guard
  alive for the entire duration of `verify_backup_archive` — which
  hashes every file in the archive (34 files in the user's own report)
  and never touches `conn` at all. Every other backup command already
  scopes its connection guard tightly before slow work
  (`create_backup_command`, `stage_restore_command`) — this one did
  not. While holding the lock, every other command needing the same
  connection (the hourly backup-scheduler thread's `is_backup_due`
  check, any other open page's data fetch, a second "Actualiser"
  click) would block for however long verification took — on a large
  or slow-disk archive, long enough to look exactly like "the app
  becomes unresponsive." **Fix**: wrapped the auth check in its own
  block so the guard drops before `verify_backup_archive` runs.
- **Frontend defect — no busy-state covered the native file-picker
  step, allowing duplicate concurrent dialog invocations.**
  `RestoreBackupDialog`'s "Choisir et vérifier" button was only
  disabled by `verifying` (`useRestoreBackup`'s own state), which only
  becomes `true` *after* the native file picker already resolves —
  during the entire time the OS dialog is open (seconds to minutes,
  however long the user takes), the button remained clickable. A
  second click during that window would fire a second, concurrent
  native dialog request — a well-known trigger for native-dialog-API
  instability, and a plausible explanation for "intermittent," "gets
  worse over a session," "restart fixes it temporarily" (each stuck
  attempt could tie up one of the application's limited async worker
  threads; restarting the process resets all of them). **Fix**: added
  a `picking` busy flag covering the *entire* pick-then-verify
  sequence (set the instant the button is clicked, released in a
  `finally`), plus a stale-request-id guard (the same pattern
  `useDashboardStats` already uses) so a late-resolving pick/verify
  from an abandoned attempt can never apply its result to a dialog the
  user has since closed and reopened. The "Annuler" button's own
  `disabled` condition had `verifying` removed — the user can now
  always close the dialog rather than ever being trapped waiting on a
  native call, even if some other, unconfirmed cause makes one hang.
- **What this fix does NOT claim**: it prevents our own UI from ever
  issuing a *second* concurrent native dialog request, and it ensures
  a user can never be left starting at a frozen, inescapable dialog.
  It cannot abort an already-in-flight native OS dialog call — Tauri
  provides no such API — so if a *single*, non-duplicated dialog
  invocation itself hangs for a reason outside this codebase (a
  genuine platform/WebView2/rfd-level issue), that specific scenario
  is not fixed by this change and remains an **unconfirmed, disclosed
  limitation**, not something papered over with an arbitrary timeout
  (deliberately not added, per this investigation's own instruction).
- **Regression tests added** (`backup_service.rs`): repeated
  verification of the same archive leaves it byte-for-byte unchanged;
  8 concurrent verification calls on the same archive all succeed with
  no deadlock/panic (demonstrating the service layer itself has no
  shared-mutable-state hazard, independent of the new frontend guard);
  a failed verification on one file never affects a later, valid
  verification on a different one. No automated frontend test exists
  for the React-side fix — this project still has no frontend test
  runner (previously disclosed) — verified instead by `npx tsc
  --noEmit`, `npm run build`, and manual trace of every exit path
  (success, cancel, error, close-while-pending).
- **Verification**: `cargo test` — **952/952 passing** (949 + 3 new).
  `npx tsc --noEmit` — clean. `npm run build` — clean.
- **Final decision: PARTIALLY FIXED.** Two real, demonstrable defects
  were found and corrected on macOS, both squarely within this
  codebase's control and both plausible contributors to the reported
  symptom. Whether they are the *complete* explanation for every past
  occurrence (versus a possible residual, unconfirmed native-dialog
  -level cause) cannot be proven without being able to reproduce a
  hang live and attach a debugger — not something this investigation
  could do. Backup creation, the scheduler, USB copy, archive
  verification/checksum logic, and both restore confirmation stages
  were not changed in behavior, only in *when* the connection lock is
  released and *when* the UI allows a new request.
- **Deployment**: the Windows executable needs rebuilding to pick up
  this fix (`cargo tauri build` on/for Windows, as this project
  already does for releases) — this audit only changed source, it
  never touches the already-installed Windows binary. Remaining
  Windows-specific validation: repeat the exact reported repro
  (several "Choisir et vérifier" attempts in one session, including
  deliberate rapid double-clicks) on the real Windows machine; this
  was not possible from this macOS-only environment.

## Backup & Restore Baseline Audit (2026-10-12)

A test-first, no-code-change-unless-proven audit, triggered by a user
report: on a Windows installer build, clicking "Choisir et vérifier"
in "Restaurer une sauvegarde" closes the native file picker but the
dialog stays on the same step with no error and no progress. **No
code defect was found or fixed** — see below for what was actually
checked and what remains unverifiable in this (macOS-only) environment.

- **Source-level audit** (no modification): traced the full pick →
  verify → stage → restart-activation pipeline end to end
  (`restore-backup-dialog.tsx` → `backup-api.ts` → `backup_commands.rs`
  → `backup_service.rs`/`archive.rs`). Specifically checked, by reading
  the actual installed `tauri-plugin-dialog` 2.7.3 /
  `tauri-plugin-fs` 2.5.2 crate source (not just its docs): the `open`
  command's `OpenResponse`/`FilePath` types are `#[serde(untagged)]`
  and serialize identically on every desktop target — a single-file,
  non-multiple pick always resolves to a plain string (or `null` on
  cancel) in the frontend, with **no platform-dependent shape
  difference in this plugin version**. Also checked: the `archivePath`
  → `archive_path` IPC parameter mapping is correct; the `dialog:default`
  capability (`src-tauri/capabilities/default.json`) is identical for
  every target OS (resolved at build time from the same JSON, not
  conditionally); `tauri-plugin-fs` is not even registered as an app
  plugin, so the dialog command's own `window.try_fs_scope()` call is
  a harmless no-op; and neither `verify_backup_archive`/`archive.rs`'s
  `verify_archive` nor `stage_restore` contains an `.unwrap()`/`panic!`
  reachable from untrusted input — every failure mode returns a clean
  `AppError` that the frontend's existing `catch`/`toast.error` would
  surface. **No defect was found in this application's own source.**
- **A plausible, unconfirmed, non-code hypothesis**: native file
  dialogs on Windows (via the `rfd` crate underneath
  `tauri-plugin-dialog`) are a known category of upstream
  COM-threading-sensitive APIs; if the specific worker thread Tauri's
  async command dispatch uses never resolves the IPC promise at all
  (neither success nor error), the frontend would see exactly the
  reported symptom — dialog closes, nothing happens, no message —
  because there is no loading indicator tied to the file-picker step
  itself (only to the subsequent `verify_backup_archive_command` call).
  This is **not confirmed** — it would require reproducing on an
  actual Windows machine, which this macOS sandbox cannot do — and if
  true, it is an upstream Tauri/`rfd` behavior, not a bug in this
  application's own code.
- **Phase B testing performed** (isolated temp fixtures only, never
  real user data): the existing 61 backup/restore Rust tests all
  PASS. Two new, genuinely end-to-end integration tests were added to
  `backup_service.rs`, closing a real, pre-existing gap — `stage_restore`
  itself (the function `stage_restore_command` calls) had **zero
  direct test coverage** before this audit; only its two inner pieces
  were tested separately with hand-built fixtures:
  - `end_to_end_pick_verify_stage_and_activate_restores_sqlite_media_and_documents`
    — builds a real archive from a real SQLite file + media + document
    fixtures, runs it through `verify_backup_archive` →
    `stage_restore` → `recover_or_activate_pending_restore`, and
    confirms the live data is untouched after staging and correctly
    swapped (with the pre-restore copy preserved, never deleted) only
    after activation.
  - `stage_restore_rejects_an_archive_with_a_tampered_hash_and_never_touches_live_data`
    — confirms a tampered archive is rejected outright and the live
    database/marker file are never touched.
  **947 → 949/949 Rust tests passing.**
- **What remains genuinely NOT VERIFIED**: the actual native Windows
  file-picker/WebView2 interaction (requires a real Windows machine —
  this environment is macOS-only); this project has no frontend test
  runner at all (unchanged, previously disclosed), so the TypeScript
  side of this flow was verified by `npx tsc --noEmit` + `npm run
  build` (both clean) and manual source review only, never an
  automated frontend test.
- **Final decision: PARTIAL.** Everything testable in this environment
  passes, and no reproducible source-code defect was found — but the
  one specific, reported Windows symptom could not be conclusively
  confirmed or ruled out without an actual Windows reproduction.
  **No production code was modified.** The existing Windows installer
  does not need to be rebuilt on the strength of this audit alone,
  since nothing in it was found to be wrong; if the symptom recurs, it
  needs to be reproduced and diagnosed on a real Windows machine, not
  guessed at from source alone.

## Dashboard "Groupes" Count Fix (2026-10-12)

A small, targeted bug fix, not a new phase: the Dashboard's "Groupes"
stat card displayed a hardcoded constant (`GROUPS_PLACEHOLDER_VALUE =
6` in `dashboard-page.tsx`) instead of the real number of rows in the
`classes` table that has existed since Phase 10.2 — this placeholder
had simply never been replaced in any of the phases shipped since.

- `src-tauri/src/repositories/class_repository.rs` — added
  `count_classes(conn) -> rusqlite::Result<i64>`, a plain
  `SELECT COUNT(*) FROM classes`. `classes` has no archived/status
  column (a class is hard-deleted, never archived — see
  `delete_class`'s own doc comment), so this unfiltered count is
  already the complete, correct answer; kept separate from
  `list_classes`'s own filtered/paginated count rather than reusing it,
  since dashboard has no pagination/search concern.
- `src-tauri/src/services/child_service.rs` — added a thin
  `count_classes` wrapper (same shape as the existing
  `count_all_children`/`count_active_children` wrappers) delegating to
  `class_repository::count_classes` directly — the same cross-module
  repository-read precedent `class_service.rs` already set for
  `child_repository`. `get_dashboard_stats` now also returns
  `groups_count`.
- `src-tauri/src/models/dashboard.rs` — added `groups_count: i64` to
  `DashboardStats`; updated its doc comment (previously explained why
  this field deliberately didn't exist, now describes where it comes
  from).
- `src/features/dashboard/types/dashboard.ts` — added `groups_count:
  number` to mirror the Rust struct.
- `src/pages/dashboard-page.tsx` — removed the `GROUPS_PLACEHOLDER_VALUE`
  constant and its doc comment; the "Groupes" `StatCard` now reads
  `stats.groups_count`. No other layout/design change.
- **Refresh behavior required no code change**: `useDashboardStats`
  already re-fetches on every mount with no caching, so navigating back
  to the Dashboard after adding/deleting a class shows the updated
  count automatically.
- **Permission scope, unchanged deliberately**: `get_dashboard_stats`
  stays gated on `Module::Children` `VIEW` only (unchanged) — the same
  gate that already controlled visibility of this stat card when it
  was a hardcoded number shown to every such user regardless of their
  `Classes` permission. Real data now flows through that same existing
  gate rather than introducing a second permission check for one plain
  count.
- **Tests added**: 3 in `class_repository.rs`
  (`count_classes_returns_zero_when_no_classes_exist`,
  `count_classes_returns_the_exact_number_of_rows`,
  `count_classes_decreases_after_a_delete`) + 4 in `child_service.rs`
  (`get_dashboard_stats_groups_count_is_zero_with_no_classes`,
  `..._reflects_three_existing_classes`, `..._increases_when_a_class_is_added`,
  `..._decreases_when_a_class_is_removed`), plus one updated assertion
  on the pre-existing `get_dashboard_stats_reflects_totals_active_status_and_this_month`
  test. **947/947 Rust tests passing** (940 existing + 7 new). No
  frontend test runner exists in this project (unchanged from the
  Phase 17 follow-up's own disclosure) — verified instead via
  `npx tsc --noEmit` and `npm run build`, both clean.
- No file under Children/Parents/Employees/Subscriptions/Attendance/
  Finance/Backup & Restore, no migration, and no Classes/Groups CRUD
  logic was touched.

## Phase 17 follow-up — "Sauvegardes" sidebar navigation fix (2026-10-12)

A strictly limited UI navigation correction, not a new phase: the
pre-existing "Sauvegardes" sidebar item (`src/config/navigation.ts`)
previously pointed at `/backups`, an unused route that only ever
rendered the generic `PlaceholderPage` fallback — Backup & Restore
itself was only reachable via "Paramètres." Clicking "Sauvegardes" now
opens the exact same `/settings/creche` route and the exact same
`BackupSettingsCard`/`RestoreBackupDialog` components "Paramètres"
already uses; nothing about how backups/restores work changed.

- `src/config/navigation.ts`: the "Sauvegardes" `NavItem.to` field
  changed from `/backups` to `/settings/creche`, and a `module:
  "SETTINGS"` gate was added (matching "Paramètres"'s own existing
  gating — a sidebar-visibility-only change; `RouteGuard` and every
  backend command's own `auth::require_*` check already enforced the
  real authorization regardless).
- `src/components/layout/app-sidebar.tsx`: the nav list's React `key`
  (on both the `<Link>` and its collapsed-mode `<Tooltip>` wrapper)
  changed from `item.to` to `item.label`, since two nav items
  ("Sauvegardes" and "Paramètres") now legitimately share the same
  `to` — `label` stays unique across every entry. This was a
  necessary consequence of the `to` change above, not an unrelated
  cleanup.
- **Disclosed side effect**: because `AppSidebar`'s active-highlight
  check is `pathname === item.to` (unchanged), both "Sauvegardes" and
  "Paramètres" render as simultaneously highlighted while on
  `/settings/creche`. This is a minor, cosmetic consequence of the
  smallest-possible-change approach (two labels, one destination) and
  was accepted rather than adding route-level logic to distinguish
  them, which would have been a larger change than this fix's own
  scope justified.
- No file under `src-tauri/` was touched; the full Rust suite was
  re-run to confirm the existing baseline is unaffected. No automated
  frontend regression test was added — this project has no frontend
  test runner configured (`package.json` has no `test` script, no
  `vitest`/`jest`/testing-library dependency), and introducing one
  for a single config-value change would be a disproportionate,
  out-of-scope addition. Verification instead relied on `npx tsc
  --noEmit` (passes — the `NavItem`/`Module` types already make an
  invalid `module` value a compile error) and `npm run build`
  (passes).
- Phase 17's own description above ("no new nav item") is now
  slightly stale in one narrow sense — the existing "Sauvegardes" item
  is repointed, not newly added — but remains accurate on everything
  else (no new route, no new page, no backup-engine change).

## Phase 17 — Secure Automatic Backup & Restore (2026-10-12)

A production-quality, offline-first backup/restore system: weekly
automatic backups (local + an optional external USB copy, tracked
independently), manual "Créer une sauvegarde maintenant," and an
explicit, two-step-confirmed restore — all within a new "Sauvegarde
et restauration" section on the existing `/settings/creche` page
(no new route, no new nav item).

- **Migration**: one new, `0018_create_backup_tables.sql` —
  `backup_settings` (singleton, seeded by the migration itself) and
  `backup_runs` (history, local/USB legs tracked independently).
  **Migration count: 17 → 18.** Migrations 0001–0017 untouched.
- **SQLite consistency**: every snapshot goes through SQLite's own
  Online Backup API (`rusqlite`'s `backup` Cargo feature,
  `services/backup_service/snapshot.rs`) — never a raw file copy —
  which is what makes it safe against WAL mode and a database that
  is potentially mid-transaction elsewhere. The resulting standalone
  file is then independently verified (`PRAGMA integrity_check`/
  `foreign_key_check`) before being packaged.
- **Backup scope**: `database/creche.sqlite` (via the snapshot
  above) plus every file under `media/` (child/employee photos, the
  crèche logo) and `documents/` (medical certificates, parent/
  employee documents) — excluding each child's own `documents/.../generated/`
  subfolder, which the PDF subsystem always regenerates on demand
  (rule 80) and is therefore never a persistent source of truth
  worth backing up. The exact directory list was read from the
  actual `photo_service.rs`/`certificate_service.rs`/
  `parent_document_service.rs`/`employee_document_service.rs`/
  `employee_photo_service.rs`/`creche_settings_service.rs` source,
  never assumed.
- **Archive format**: a portable `.zip` with a `manifest.json`
  (format version, app version, schema migration count, a SHA-256
  per included file) — every path inside it is relative and
  forward-slash, so a path-traversal/symlink-escape entry is refused
  outright on extraction (`zip`'s own `enclosed_name()` check).
  Written via a `.part`-then-atomic-rename pattern; never overwrites
  an existing archive.
- **Two independent destinations**: local (required to enable
  auto-backup) and an optional USB destination, each with its own
  success timestamp and status. The USB copy always originates from
  the already-verified *local* archive — never a second database
  snapshot. A disconnected/unavailable USB destination marks the
  copy `PENDING` (never `FAILED` outright) and is retried on the
  *next* backup attempt without regenerating anything. A small
  identity-token marker file written to the USB destination detects
  "a different drive is now mounted at this same path" and refuses
  to write into it.
- **Weekly scheduler**: a native OS thread, started once at
  application launch — checks once immediately (catching up on a
  backup that was due while the application was closed) and then
  every hour thereafter for as long as the application stays open.
  No OS-level background service or scheduled task was installed.
  Guarded against double-triggering by an in-memory flag plus a
  persisted `RUNNING` row that a startup sweep marks `INTERRUPTED`
  if the application crashed mid-backup on a previous run.
- **Restore**: a deliberately linear, twice-confirmed flow — verify
  (hash-check the picked archive, show the user its contents/
  problems), then stage (extract into a separate staging directory,
  write a pending-restore marker — the live `database`/`media`/
  `documents` are completely untouched at this point), then a
  separate, final "Redémarrer maintenant" click. The actual
  directory swap only ever happens at the *next* application
  startup, before any database connection is open — the previous
  live directories are renamed aside to a `.pre-restore` sibling,
  never deleted automatically, so a failed or interrupted restore
  always leaves a recoverable last-known-good state. An archive from
  a newer application version (by its own manifest schema migration
  count) is refused outright; an older one restores cleanly since
  the normal startup migration runner brings it forward.
- **Retention**: no automatic deletion of any successful archive,
  anywhere, ever — exactly as instructed. A future configurable
  retention policy is a separate, not-yet-approved decision.
- **Security/privacy**: no encryption was added this phase — backup
  archives remain readable to anyone who can access the file, a
  disclosed, deliberate limitation (the phase's own brief explicitly
  permitted deferring this). No backup content is ever uploaded
  anywhere; everything stays local/USB. Restoring is hard
  `ADMIN`-only (`auth::require_admin`), ignoring the customizable
  `Settings` permission matrix entirely — the same treatment Audit
  Log/User Management already get.
- **Audit**: backup creation and restore staging are recorded via
  the existing `AuditAction::Create`/`AuditAction::Update` +
  `AuditModule::Settings` (no new audit action/module — the existing
  closed enums already fit, and extending them would have required
  touching the `audit_logs` table's own `CHECK` constraint, judged
  unnecessary). Only the archive file name is ever recorded, never
  its contents.
- **Current test count**: **940/940 passing** (879 before this
  phase + 61 new). A real production bug — a wrong
  USB-subdirectory-name computation (`"backups/local".rsplit('/').next()`
  silently evaluated to `"local"`, not `"backups"`) — was caught and
  fixed by one of these new tests before it ever shipped.
  `cargo check`/`cargo clippy --all-targets` clean, zero
  phase-caused warnings. `npx tsc --noEmit` clean. `npm run build`
  succeeds. `cargo fmt --check` reports pre-existing formatting
  differences across ~90% of this project's `.rs` files, confirmed
  unrelated to this phase (e.g. `auth.rs`, untouched this phase,
  already fails it) — this project has never enforced rustfmt; this
  phase's own new files follow the same established hand-written
  style as the rest of the codebase. `npm audit` reports 12
  pre-existing vulnerabilities, all in dev-tooling
  (`shadcn`/`ts-morph` and their own transitive dependencies), zero
  new npm dependencies added this phase.
- **Zero new npm dependencies.** New Rust dependencies: `zip`,
  `sha2`, `serde_json` (previously removed as unused in 2026-09-30,
  now genuinely needed for the manifest), and two narrowly
  `cfg`-gated, already-transitively-present crates (`libc` on
  `cfg(unix)`, `windows-sys` on `cfg(windows)`) for the
  disk-space-display feature only.
- **Known limitations**: the Windows disk-space branch
  (`GetDiskFreeSpaceExW`) has never been compiled or tested on an
  actual Windows machine — disclosed, not hidden; nothing
  safety-critical depends on it. No real USB hardware was available
  in this development/verification environment — the USB leg was
  tested with a real temporary directory standing in for "the USB
  drive," exercising every code path except true removable-media
  detection. No manual/GUI smoke test was performed (sandboxed,
  display-less environment).
- **Next recommended step**: no further backup/restore sub-phase is
  queued. Standing menu: migrate `card.rs` onto the real-settings/
  logo helpers, add a dedicated `city` column to `creche_settings`,
  Windows desktop notifications, the remaining `toErrorMessage`
  deduplication Health Audit item, extending Scheduling/Reports,
  Settings-configurable attendance-anomaly thresholds, or a future,
  separately-approved backup retention/encryption policy.

## Phase 16.5 — Subscription Financial Consistency & Receipt Verification (2026-10-11)

A stabilization/audit phase, not a redesign: verified that Phase
16.4's first-vs-renewal fee rule is applied **identically** everywhere
a subscription financial total is calculated or displayed (creation
preview, renewal preview, both "Voir détail" dialogs, Subscription
Monitoring, discount, partial payment, remaining amount, payment
status, receipt generation, finance transaction amount). **Outcome:
the audit found zero consistency defects — Phase 16.4 had already
fixed every real calculation site.** No source file's business logic
was modified this phase; only new tests were added to make that
consistency positively, automatedly provable rather than merely
asserted.

- **Audit method**: exhaustive project-wide grep for every real (non
  -test-fixture, non-plan-CRUD) usage of `registration_fee`/
  `books_fee` in both `src-tauri/src` and `src`, plus a full re-read of
  `assign-subscription-dialog.tsx`, `subscription-detail-dialog.tsx`,
  `subscription-row-detail-dialog.tsx`, `child-subscription-section.tsx`,
  `subscription-format.ts`, `pdf_service.rs`,
  `financial_transaction_service.rs`/`_repository.rs`, and
  `complete-payment-dialog.tsx`. Confirmed: the only two real
  fee-composition calculation sites in the entire codebase are
  `pdf_service::resolve_applicable_fees` (receipt) and
  `AssignSubscriptionDialog::planTotal`/`computeSubscriptionFinancials`
  (frontend preview/detail) — both already classification-aware since
  Phase 16.4. Every other `registration_fee`/`books_fee` reference is
  either the Subscription Plan's own CRUD form/schema (editing the
  plan's *definition*, unrelated to a specific child's applicability)
  or a test fixture.
- **Payment pipeline is inherently consistent by construction**:
  `register_subscription_payment`/`get_subscription_payment_snapshot`
  never read `registration_fee`/`books_fee` at all — they advance
  `paid_amount`/`remaining_amount`/`payment_status` purely
  arithmetically from whichever `amount_paid` total was recorded at
  creation time. This means Phase 16.4's single upstream fix (the
  dialog's "Total à payer" computation) was sufficient; partial
  -payment/remaining/status tracking needed zero additional change —
  confirmed this phase by 2 new end-to-end tests that create a first
  subscription and a renewal for the *same* child and verify each
  tracks its own partial payment, remaining balance, and payment
  status against its own correct total, never cross-contaminating.
- **Discount verified against the correct base**: 2 new tests mirror
  the receipt's exact `subtotal`/`discount` arithmetic with concrete
  numbers for both a first subscription (11500 base, 1000 discount)
  and a renewal (8000 base, 500 discount) — confirming the discount is
  computed against the *applicable* total, never a fixed price+fees
  total regardless of classification.
- **Historical classification re-confirmed row-relative**: the
  existing `is_first_subscription_for_child` rule (no other row for
  the same child with a smaller `id`) was re-verified end-to-end this
  phase by creating a first subscription *and* its renewal for the
  same child and asserting both classifications simultaneously — the
  first stays `FIRST_SUBSCRIPTION` even once the renewal exists, never
  derived from "does this child currently have more than one
  subscription."
- **Monitoring/detail view confirmed no N+1**: re-verified by reading
  `subscriptions-table.tsx` — the table itself never calls
  `useSubscriptionClassification`; only `SubscriptionRowDetailDialog`
  does, and only once per *opened* detail dialog, never per row.
- **Receipt/UI/authorization/audit**: confirmed byte-for-byte
  unchanged — `receipt.rs`, every subscription dialog's JSX, `auth.rs`,
  and `audit_service.rs` were not edited this phase (zero diff). The
  production frontend bundle rebuilt to the exact same file hashes as
  Phase 16.4's own build, confirming zero frontend code changed.
- **Migration count unchanged: still 17.** No persisted
  `is_first_subscription`/`is_renewal` flag was added — this phase
  re-confirmed the derived-classification approach remains sufficient.
- **Current test count**: **879/879 passing** (873 before this phase
  + 6 new: 4 pure base-total/discount tests in `pdf_service.rs`, 2
  end-to-end partial-payment/full-payment tests spanning a first
  subscription and its renewal in `child_subscription_service.rs`).
  `cargo check`/`cargo clippy --all-targets` clean (same 1
  pre-existing, unrelated `pdf_service.rs` warning every prior phase
  has already noted — zero phase-caused warnings). `npx tsc --noEmit`
  clean. `npm run build` succeeds with the identical output bundle
  hashes as the prior phase's build.
- **Zero new dependencies. Zero files created.**
- **Performance impact**: none — no code path changed, only 6 new
  tests were added.
- **Known limitations**: unchanged from Phase 16.4 (the brief "—"
  loading window on classification-dependent financial figures, and
  no manual/GUI smoke test performed in this sandboxed, display-less
  environment).
- **Next recommended step**: no further subscription-consistency
  sub-phase is queued — the audit found nothing left to fix. Standing
  menu: migrate `card.rs` onto the real-settings/logo helpers, add a
  dedicated `city` column to `creche_settings`, Windows desktop
  notifications, the remaining `toErrorMessage` deduplication Health
  Audit item, extending Scheduling/Reports, Settings-configurable
  attendance-anomaly thresholds, or Backup & Restore (Phase 17 — not
  started).

## Phase 16.4 — First Subscription vs. Renewal Fee Rule (2026-10-11)

Distinguishes a child's very first subscription ever (charges "Frais
d'inscription" + "Frais de livres" + "Frais d'abonnement") from any
later renewal (charges "Frais d'abonnement" only) — a pure business
-rule fix, zero schema change, zero UI redesign. Before this phase,
every subscription — including renewals — silently included the
plan's registration/books fee in both the "Ajouter un abonnement"/
"Renouveler" dialog's computed total and the printed receipt's
"Sous-total."

- **Migration count unchanged: still 17.** The classification is
  always re-derived live from the existing `child_subscriptions`
  table — no `is_first_subscription`/`is_renewal` column was added.
- **Classification rule**: `child_subscription_repository::is_first_subscription_for_child(child_id, child_subscription_id)`
  — true iff no *other* row for the same child has a smaller `id`.
  `id` is a reliable proxy for creation order here, since this
  table's only write path (`assign_subscription_to_child`, shared by
  both first-assignment and renewal) always inserts in real
  chronological order. A `CANCELLED` row, an expired row, a row on a
  now-retired plan, a row after a long gap, or a row after a plan
  change — every one of these still counts as real prior history;
  none of them reset the next subscription back to "first."
- **Backend enforcement (the real authority)**: `pdf_service::generate_child_subscription_receipt_pdf`
  now re-derives this classification fresh on every generation and
  passes `None` for `registration_fee`/`books_fee` on a renewal
  (`resolve_applicable_fees`, a small pure/directly-tested function) —
  `receipt.rs`'s existing conditional `if let Some(...)` lines already
  omit a `None` fee cleanly, so the receipt's own layout/template
  needed **zero changes**. This is independent of anything the
  frontend sends: `AssignSubscriptionInput` has no
  `is_first_subscription`/`isRenewal` field at all, so there is no
  input path through which a caller could override it.
- **New read-only command**: `get_subscription_classification_command(child_subscription_id)`
  → `FIRST_SUBSCRIPTION`/`RENEWAL`, gated by the same `SUBSCRIPTIONS`
  `VIEW` permission every other subscription read command uses. Used
  only by the Subscription Monitoring page's "Voir détail" (which has
  no access to the child's full history); the Child Profile's own
  "Voir détail"/"Ajouter un abonnement"/"Renouveler" derive the same
  fact client-side from history they've already fetched in full,
  avoiding a redundant round trip.
- **Frontend impact (calculation fix only, zero layout change)**:
  `AssignSubscriptionDialog`'s `planTotal` and
  `computeSubscriptionFinancials` (`subscription-format.ts`) both now
  take a backend-resolved first/renewal boolean and exclude
  registration/books fee from the computed total for a renewal — same
  fields, same labels, same dialog structure, same buttons; only the
  computed numbers correct themselves. The "Frais d'inscription"/
  "Frais de livres" detail cells keep showing the *plan's own* fee
  definition unconditionally (informational, unrelated to this rule)
  — only "Sous-total"/"Total"/"Total à payer" and anything derived
  from them changed.
- **Historical immutability**: no `UPDATE` touches any existing
  `child_subscriptions.amount_paid`/`paid_amount`/`remaining_amount`
  row. A receipt is always regenerated on demand (rule 80), never
  cached, so correctly classifying an old row the next time its
  receipt is opened is not "modifying an old receipt" — nothing was
  ever stored to modify.
- **Authorization/Audit unchanged**: the new command reuses the exact
  existing `auth::require_view(&auth, &conn, Module::Subscriptions)`
  pattern; zero existing auth call site changed.
  `assign_subscription_to_child_command`'s own audit wiring
  (`audit_action_for_subscription_count`) is untouched — audit
  behavior for subscription creation/renewal is unaffected.
- **Current test count**: **873/873 passing** (854 before this phase
  + 19 new: 9 repository tests for `is_first_subscription_for_child`
  covering first/second/cancelled/expired/plan-change/gap/many
  -historical/two-children isolation; 4 service tests for
  `classify_existing_subscription`; 3 pure `resolve_applicable_fees`
  unit tests; 5 `pdf_service.rs` receipt-generation integration tests
  for first/renewal/plan-change/a-different-child-with-no-history).
  `cargo check`/`cargo clippy --all-targets` clean (same 1
  pre-existing, unrelated `pdf_service.rs` warning every prior phase
  has already noted). `npx tsc --noEmit` clean. `npm run build`
  succeeds (same pre-existing large-main-chunk warning; no new one).
- **Zero new dependencies.**
- **Performance impact**: one additional small, indexed
  `EXISTS(... WHERE child_id = ? AND id < ?)` lookup per receipt
  generation/classification request — negligible on the target
  i3/4GB/mechanical-HDD hardware; no polling, no N+1 (the Subscription
  Monitoring page's lazy "Voir détail" fetches this once per opened
  dialog, never per table row).
- **Known limitations**: `SubscriptionDetailDialog`'s financial
  figures show "—" for the brief window while its own classification
  fetch/derivation is still resolving (handled by the component's
  existing "—" fallback, never a wrong number flashed); no manual/GUI
  smoke test was performed in this sandboxed, display-less environment
  — disclosed rather than claimed.
- **Next recommended step**: no further subscription-fee sub-phase is
  queued. Standing menu: migrate `card.rs` onto the real-settings/logo
  helpers (Phase 16.3's own deferred item), add a dedicated `city`
  column to `creche_settings`, Windows desktop notifications, the
  remaining `toErrorMessage` deduplication Health Audit item,
  extending Scheduling/Reports, Settings-configurable
  attendance-anomaly thresholds, or Backup & Restore (Phase 17 — not
  started).

## Phase 16.3 — Professional Child-Specific Attestation d'Inscription (2026-10-11)

Redesigns the existing "Attestation d'inscription" PDF inside each
child's own Profile page ("Documents et informations" → "Voir PDF"/
"Télécharger") into a more professional administrative document — no
new page, no certificate generator, no child selector/modal. The
template is shared code; the data is always driven by the `child_id`
already known from the child's own route/command, re-fetched fresh
from SQLite on every generation.

- **Migration count unchanged: still 17.** No new table/column — this
  phase deliberately stayed within what `children`/`classes`/
  `parents`/`child_parents`/`creche_settings` already store.
- **Data now resolved per child** (previously: only the child's own
  name/date of birth/place of birth, against the hardcoded
  `CRECHE_INFO`/`CURRENT_SCHOOL_YEAR`): the child's *current* class
  (name + that class's own `school_year`, falling back to the
  `CURRENT_SCHOOL_YEAR` placeholder only when no class is assigned),
  every currently-linked parent/guardian with a French relation label
  (Père/Mère/Tuteur-Tutrice/other, never assuming exactly one father
  and one mother), the child's `registration_number` as the
  document's administrative reference (no new "decorative" reference
  number, no migration), and the crèche's real `creche_settings`
  (name/address/phone/email/director/logo) via the existing
  `resolve_creche_header`/`load_creche_settings_logo` helpers
  (previously receipt-only; `attestation.rs` now uses them too —
  `card.rs` was deliberately left unmigrated, out of scope).
- **Known, disclosed gap**: `creche_settings` has no dedicated "city"
  column, so the "Fait à [Ville], le [Date]" line still falls back to
  the hardcoded `CRECHE_INFO.city` — every other header field already
  prefers the real setting.
- **Visual redesign**: A4 portrait, white background, navy accent +
  neutral gray + black text, a navy divider under the header and a
  thin gray divider under the title, balanced margins, a reserved
  signature/stamp area ("La Direction" / "Signature et cachet de la
  crèche") near the bottom — no cartoon styling, no photo (this is an
  attestation, not an ID card).
- **Long-content handling**: new `text_layout::wrap_text_to_width`
  (greedy word wrap, never mid-word) used throughout the new layout so
  a long child/parent/crèche name or address wraps instead of clipping
  or overlapping the signature area.
- **Save-As filename**: now child-specific and Windows-safe —
  `Attestation_Inscription_<NomEnfant>_<RegistrationNumber>.pdf`, via
  a new `pdf_commands::sanitize_file_name_component` helper (strips
  `< > : " / \ | ? *` and control characters, keeps accented French
  characters). "Voir PDF"/"Télécharger" button labels/behavior
  unchanged.
- **Authorization unchanged**: both commands still call
  `auth::require_view(&auth, &conn, Module::Children)`, the same
  pattern as every other PDF command — not modified this phase.
- **Audit Log**: deliberately not extended. No `AuditAction`/
  `AuditModule` value exists for "PDF generated/opened/saved," and
  this phase's own instructions said not to expand the Audit Log
  unnecessarily or audit a repeatable "Voir PDF" preview — this
  remains an explicit, disclosed non-goal, not an oversight.
- **Current test count**: **854/854 passing** (826 before this phase
  + 28 new — `text_layout.rs` wrapping helper, `attestation.rs`'s pure
  DTO builder/relation-label mapping/child-isolation tests, 5
  integration tests in `pdf_service.rs`, 4 filename-sanitizer tests in
  `pdf_commands.rs`). `cargo check`/`cargo clippy --all-targets` clean
  (same 1 pre-existing, unrelated `pdf_service.rs` warning as every
  prior phase's report has already noted — not caused by this phase).
  `npx tsc --noEmit` clean. `npm run build` succeeds (no new large-
  chunk warning; this phase touched no frontend file at all).
- **Zero new dependencies**: still `printpdf` only for PDF generation,
  no second PDF library, no date/time crate.
- **Performance impact**: none beyond the attestation's own existing
  on-demand, no-cache, no-polling generation — one or two extra small,
  indexed SQL lookups (class by id, parent links, parent by id) per
  click, negligible on the target i3/4GB/mechanical-HDD hardware.
- **Known limitations**: the "Fait à [Ville]" city gap above; the
  receipt's own older "first linked parent only" shortcut was left
  as-is (out of scope); `card.rs` still reads `CRECHE_INFO` directly
  (out of scope, see rule 162 in `CLAUDE.md`).
- **Next recommended step**: no further attestation sub-phase is
  queued. Standing menu: migrate `card.rs` onto
  `resolve_creche_header`/`load_creche_settings_logo` (the same
  migration this phase gave `attestation.rs`), add a dedicated `city`
  column to `creche_settings`, Windows desktop notifications, the
  remaining `toErrorMessage` deduplication Health Audit item,
  extending Scheduling/Reports, Settings-configurable
  attendance-anomaly thresholds, or Backup & Restore (Phase 17 — not
  started).

## Phase 16.2 — Audit Log & User Activity Tracking (2026-10-08)

Records WHO performed WHAT important operation, WHEN, on WHICH
module/record — a centralized audit history, not a scattered
`created_by` column per table. Wraps the existing, unchanged business
logic: every audited command calls the new audit helper only *after*
its existing business service call already succeeded.

- **Migration**: one new, `0017_create_audit_logs.sql` — `audit_logs`
  (`user_id` FK to `users`, `username_snapshot`/`full_name_snapshot`,
  `action`/`module` closed enums, `entity_type`/`entity_id`/
  `entity_label`/`details` all nullable, `created_at`). 4 indexes
  (`created_at`, `user_id`, `module`, `action`). **Migration count:
  16 → 17.** Migrations 0001–0016 untouched.
- **Identity resolution**: never trusts a frontend-supplied actor.
  `audit_service::record_event` takes the `auth::CurrentUser` already
  returned by the command's own `require_view`/`require_manage`/
  `require_admin` call, and re-reads that user's *current*
  `username`/`full_name` from `users` at the moment of the call to
  freeze as a permanent snapshot — so a later username change or
  deactivation never rewrites or obscures history.
- **Actions** (23, closed enum): generic `CREATE`/`UPDATE`/`DELETE`/
  `ACTIVATE`/`DEACTIVATE` (reused across Children/Parents/Employees/
  Classes/Subscription Plans, disambiguated by `module`), plus
  specific actions where the distinction matters:
  `PAYMENT_REGISTERED`, `SUBSCRIPTION_CREATED`/`_RENEWED`/`_UPDATED`,
  `ATTENDANCE_CREATED`/`_UPDATED`/`_CHECK_IN`/`_CHECK_OUT`,
  `PLANNING_CREATED`/`_UPDATED`/`_DELETED`, `USER_CREATED`/`_UPDATED`/
  `_ACTIVATED`/`_DEACTIVATED`, `PERMISSIONS_UPDATED`, `PASSWORD_RESET`,
  `SETTINGS_UPDATED`.
- **Modules** (10, closed enum — deliberately smaller than and
  distinct from the permission `Module` matrix): CHILDREN, PARENTS,
  EMPLOYEES, CLASSES, SUBSCRIPTIONS, ATTENDANCE, FINANCE, PLANNING,
  USERS, SETTINGS. No `REPORTS`/`NOTIFICATIONS` — neither has a
  mutating action this phase audits.
- **Modules currently audited** (~33 commands wired): Children
  (create/update/archive/class assign-unassign), Parents (create/
  update/delete, parent-child link add/remove), Employees (create/
  update/delete), Classes (create/update/delete), Subscriptions
  (plan create/update/delete, child-subscription assign — audited as
  created vs. renewed depending on whether the child already had one),
  Finance (payment registration — one audit entry per payment action,
  never duplicated), Attendance (manual create/update, barcode
  check-in/check-out — idempotent re-scans create zero audit noise),
  Planning (schedule entry create/update/delete), Users (create/
  update profile/activate/deactivate/reset password/update
  permissions — permission changes get a concise "Module: before →
  after" summary, never a full serialized object), Settings (save).
- **Password/secret handling**: a `PASSWORD_RESET` entry records only
  who reset whose password — never the old password, new password, or
  hash, anywhere in any field.
- **Atomicity (documented limitation)**: the audit insert is a
  separate statement from the business mutation, not wrapped in a
  shared transaction — deliberately, to avoid an architecture-wide
  transaction refactor across every existing command. A failed audit
  insert still surfaces as a command error (never silently swallowed),
  but in the rare case it fails after the business mutation already
  committed, the business change persists without its audit entry.
- **Admin-only, both layers**: no `AUDIT_LOG` entry exists in the
  Assistant permission matrix at all; `list_audit_logs_command` calls
  `auth::require_admin` directly, and the frontend route
  (`/activity-history`, "Historique des activités") is wrapped in
  `<RequireAdmin>`, nav item `adminOnly`.
- **Append-only**: no `update`/`delete` audit command exists, and
  none should ever be added.
- **Filters/pagination**: user, module, action, date range
  (inclusive both ends), free-text search (username/full name/entity
  label) — all DB-side. Default page size 50, capped at 100,
  newest-first with a deterministic `id DESC` secondary order.
- **Current test count**: **826/826 passing** (778 before this phase
  + 48 new). `cargo check`/`cargo clippy --all-targets` clean (same 1
  pre-existing, unrelated `pdf_service.rs` warning). `npx tsc
  --noEmit` clean. `npm run build` succeeds.
- **Performance impact**: one additional small `INSERT` per audited
  mutation (never per read) plus 4 lightweight single-column indexes
  — negligible on the target i3/4GB/mechanical-HDD hardware; no
  polling, no background processing, no new dependency (Rust or npm).
- **Known limitations**: not fully atomic with the business mutation
  it describes (see above); login/logout events are deliberately not
  audited this phase (explicitly optional per the phase's own brief,
  deferred to avoid scope creep); a handful of secondary mutations
  (e.g. employee photo/document import) are not audited, judged
  non-"important" for a first version.
- **Next recommended step**: no further audit sub-phase is queued.
  Standing menu: Windows desktop notifications, the remaining
  `toErrorMessage` deduplication Health Audit item, extending
  Scheduling, extending Reports, Settings-configurable
  attendance-anomaly thresholds, or hiding the remaining secondary
  detail-page MANAGE actions Phase 16.1 left backend-only-protected.

## Phase 16.1 — Users, Authentication & Role-Based Access Control (2026-10-08)

Introduces local accounts, login/logout, and two roles (`ADMIN`/
`ASSISTANT`) with a customizable per-module VIEW/MANAGE permission
matrix for Assistants. **Fully offline, no cloud auth, no external
identity provider.** Wraps the existing, unchanged business logic —
every command in every prior module now requires an authorization
check as its first step, but no business rule, calculation, or schema
behavior from a prior phase was altered.

- **Migration**: one new, `0016_create_users_and_permissions.sql` —
  `users` (`id`/`full_name`/`username` unique/`password_hash`/`role`/
  `is_active`/timestamps) and `user_permissions` (`user_id`/`module`/
  `can_view`/`can_manage`, unique per user+module, `ON DELETE CASCADE`).
  **Migration count: 16** (0001–0016). Migrations 0001–0015 untouched.
- **Password security**: Argon2id only (`argon2` crate, fresh `OsRng`
  salt per hash), hashed/verified exclusively in Rust. Plaintext is
  never stored, logged, or returned to the frontend. Minimum length 8
  characters, no symbol/case/digit complexity requirement — security
  comes from Argon2id, not password-complexity theater.
- **Roles**: `ADMIN` (always full, unconditional access — never a
  `user_permissions` row, never partially restricted) and `ASSISTANT`
  (access entirely decided by that user's own `user_permissions`
  rows). No "change role" command exists by design — a role is fixed
  at creation, closing off an entire class of self-lockout edge cases.
- **Default Assistant profile** (one canonical source,
  `models/permission.rs::default_assistant_permissions`): Enfants
  VIEW+MANAGE, Parents VIEW+MANAGE, Présences VIEW+MANAGE, Abonnements
  VIEW-only, Finance none, Employés none, Rapports VIEW-only, Classes
  VIEW-only, Planning VIEW-only, Notifications VIEW+MANAGE, Paramètres
  none. Fully customizable afterward per Assistant — two Assistants
  can diverge arbitrarily.
- **MANAGE implies VIEW**: enforced in `user_service::normalize_permissions`
  on every permission write, never trusted from the frontend. The
  invalid state VIEW=false/MANAGE=true can never persist.
- **Session design**: a single, process-wide, in-memory slot
  (`auth::AuthState`) holding only the logged-in user's id — no token,
  never persisted, lost on app restart (by design: restart always
  returns to Login). Every authorization check re-reads role/is_active/
  permissions fresh from SQLite on every call (cheap, indexed, 1–2 row
  lookups) rather than caching — a permission change or deactivation
  takes effect on the very next command, with zero staleness window.
- **Backend authorization**: one canonical policy engine,
  `src-tauri/src/auth.rs` (`require_authenticated`/`require_admin`/
  `require_view`/`require_manage`), called by every protected command
  across every existing module (Children/Parents/Employees/Classes/
  Subscriptions/Attendance/Finance/Reports/Planning/Notifications/
  Settings) plus the new Users commands. Reports additionally require
  the matching source-domain VIEW (Payment Report → Finance VIEW, not
  merely Subscriptions). Notifications filter their own content by
  domain permission (PAYMENT→Finance, SUBSCRIPTION→Subscriptions,
  ATTENDANCE/PLANNING→their own module), pushed into the SQL `WHERE`
  clause, not filtered after the fact.
- **Frontend**: a new `auth` feature (session context/provider,
  Login page, First Admin Setup page, `RouteGuard`/`RequireAdmin`
  route protection, a `usePermission` hook) and a new `users` feature
  (Admin-only User Management page: list, create, edit profile, edit
  permissions matrix, reset password, activate/deactivate). Navigation
  filters by permission (`AppSidebar`). Manage-only actions (Ajouter/
  Modifier/Supprimer/Renouveler/Enregistrer un paiement/Marquer une
  présence/Scanner/Actualiser notifications) are hidden — not merely
  disabled — without the matching `can_manage`, across Children/
  Parents/Employees/Classes/Subscriptions/Attendance/Finance/
  Notifications. This is UX only; the backend re-checks independently
  regardless.
- **Dashboard**: its 3 stat cards and both activity cards are entirely
  children-derived — gated on `CHILDREN` VIEW, showing a neutral "no
  access" message instead for an Assistant without it. No finance data
  exists on the Dashboard today, so there was nothing else to hide.
- **Current test count**: **778/778 passing** (718 before this phase +
  60 new). `cargo check`/`cargo clippy --all-targets` clean (same 1
  pre-existing, unrelated `pdf_service.rs` warning). `npx tsc --noEmit`
  clean. `npm run build` succeeds.
- **Known limitations**: no 2FA/OTP, no Windows-account/Active
  Directory integration, no audit log beyond `created_at`/`updated_at`,
  no password-reset-by-email (Admin resets directly) — all explicitly
  out of scope per this phase's own non-goals.
- **Next recommended step**: **Superseded 2026-10-08 — Phase 16.2
  (Audit Log & User Activity Tracking) shipped**, see that section
  above.

## Phase 15.2 — Attendance Anomaly Alerts (2026-10-07)

A backend-only extension of the existing Notifications foundation:
three new, deterministic, rule-based producers read `attendance_records`
and generate alerts for children with repeated absences, repeated
lateness, or repeated unexcused absences. **Not predictive AI** — each
rule is a plain `COUNT(*) >= threshold` over a fixed rolling window,
computed in one batched SQLite `GROUP BY`/`HAVING` query per rule.
**Zero schema change, zero migration, zero new dependency, zero
frontend file touched** — the existing `ATTENDANCE` notification type,
`CHILD` entity relation, and Notifications page/filters/click-through
already supported this without modification.

- **Rules implemented** (all three reuse one shared repository
  function, `find_children_with_frequent_attendance_status`,
  parameterized by status/threshold/window — never one query per
  child):
  - **Absences fréquentes** (`WARNING`): ≥3 `ABSENT` records within a
    rolling 7-day window.
  - **Retards fréquents** (`WARNING`): ≥3 `LATE` records within a
    rolling 30-day window.
  - **Absences non justifiées répétées** (`CRITICAL`): ≥2 `ABSENT`
    records within a rolling 7-day window. `EXCUSED` is a separate,
    justified-absence status and is never counted by either absence
    rule.
- **Deliberate overlap, not a bug**: the frequent-absence and
  unexcused-absence rules read the same underlying `ABSENT` count at
  two different thresholds (3 vs. 2) over the same 7-day window — a
  child reaching 3 absences will usually trigger both alerts
  simultaneously. This is additive behavior, the same precedent
  Planning's today/soon reminders already established.
- **Idempotency**: child-id-only `unique_key`s
  (`attendance_absence:<id>`, `attendance_late:<id>`,
  `attendance_unexcused:<id>`) — the exact same shape the subscription
  producers already use, so the existing `resolve_stale` helper
  retires a stale alert with zero new stale-resolution code.
- **Rolling window semantics**: both-bounds-inclusive, computed
  entirely via SQLite's `date('now', '-{N} days')` — the same
  convention `NEAR_EXPIRY_DAYS` already established for a forward
  -looking window, here applied backward.
- **Click-through**: `entity_type = CHILD`, `entity_id = <child_id>` —
  opens the existing child-profile route, no new route.
- **Current test count**: **718/718 passing** (694 before this phase +
  24 new: 6 repository-level query tests, 18 service-level
  producer/idempotency/stale-cleanup/regression tests). `cargo check`/
  `cargo clippy --all-targets` clean (same 1 pre-existing, unrelated
  `pdf_service.rs` warning). `npx tsc --noEmit` clean. `npm run build`
  succeeds with **byte-identical** output to Phase 15.1's own
  measurements — confirming zero frontend file needed to change.
- **Known limitations**: thresholds/windows (3/7, 3/30, 2/7) are fixed
  Rust constants, not a Settings-configurable value — changing them
  requires a code change, the same limitation the 5-day subscription
  near-expiry window already has. No manual/GUI smoke test was
  performed (sandboxed, display-less environment); see this phase's
  own checklist in `DEVELOPMENT_LOG.md`.
- **Deferred items**: a 4th+ anomaly type (none requested this phase),
  Settings-configurable thresholds, parent-facing alerts, any
  disciplinary workflow — all explicitly out of scope.
- **Next recommended step**: **Superseded 2026-10-08 — Phase 16.1
  (Users, Authentication & Role-Based Access Control) shipped**, see
  that section above.

## Phase 15.1 — Performance Optimization & Route-Based Code Splitting (2026-10-07)

A frontend-only loading-performance pass: `/reports`, `/planning`,
`/notifications`, and `/finance/transactions` are now lazy-loaded via
`React.lazy()` + `Suspense`, so their code (and, for Reports,
`chart.js`/`react-chartjs-2` — by far the largest dependency in this
project) only loads when the user actually opens one of those routes,
not at application startup. **Zero business logic, database, schema,
migration, route, or backend change** — confirmed: `src-tauri/` was
not touched, `package.json` gained no new dependency, every URL and
every page's behavior is identical to before.

- **Measured before**: one JS bundle, `1,293.22 kB` raw /
  `367.53 kB` gzip, containing every page (including Chart.js)
  statically imported in `App.tsx`.
- **Measured after**: main/startup JS `1,021.93 kB` raw /
  `290.42 kB` gzip, plus 4 on-demand chunks —
  `reports-page` (`237.41 kB` / `73.54 kB` gzip, carries
  `chart.js`/`react-chartjs-2`), `planning-page` (`18.06 kB` /
  `5.11 kB` gzip), `notifications-page` (`9.32 kB` / `3.06 kB` gzip),
  `financial-transactions-page` (`9.20 kB` / `2.94 kB` gzip) — plus
  one trivial `0.68 kB` chunk Rollup extracted automatically for a
  single shared icon used by two chunks (correct deduplication, not
  fragmentation; confirmed by inspecting its actual contents).
  **Startup JS reduced by ~271 kB raw / ~77 kB gzip (≈21%)**, and
  Chart.js is now fully excluded from the code every user downloads
  and parses at launch, loading only for whoever actually opens
  Reports/Finances.
- **Routes lazy-loaded**: `/reports`, `/planning`, `/notifications`,
  `/finance/transactions` — each a single, self-contained route (no
  New/Edit/Detail siblings to fragment). **Deliberately NOT
  lazy-loaded**: Children/Parents/Employees/Classes/Subscriptions/
  Attendance (the core, frequently-opened daily workflow, several
  with multiple sibling routes that would fragment badly if split
  individually) and the small `CrecheSettingsPage` — the "smallest
  useful set," not a blanket split.
- **Chunk strategy**: 4 meaningful feature-level chunks (one per lazy
  route) plus the one trivial shared-icon byproduct above — never
  dozens of micro-chunks. Every lazy route is wrapped once in a
  shared `LazyRoute` helper (`App.tsx`) combining a minimal new
  `RouteErrorBoundary` (prevents a blank screen on a chunk-load
  failure) and a minimal new `RouteLoadingFallback` (reuses the
  existing `Skeleton` primitive, French "Chargement..." text) — both
  small, purpose-built components, not a third-party library.
- **No prefetching added**: `React.lazy()`'s own on-demand fetch is
  the only loading trigger; no custom/aggressive prefetch logic was
  introduced.
- **Current test count**: unchanged, **694/694 passing** — zero Rust
  file was touched, so zero new or removed backend test could apply.
  `cargo check`/`cargo clippy --all-targets` clean (same 1
  pre-existing, unrelated `pdf_service.rs` warning). `npx tsc
  --noEmit` clean. `npm run build` succeeds (see measurements above).
- **Known limitations**: actual client-side startup time on the
  i3/4GB/mechanical-HDD target hardware was not and could not be
  measured in this sandboxed environment — the reported numbers are
  build-output byte counts, not measured milliseconds; a real-device
  smoke test (see `DEVELOPMENT_LOG.md`'s own checklist) is recommended
  before treating this as fully validated on the actual target
  hardware. The first visit to a lazy route pays a brief, one-time
  chunk-fetch cost (a local disk read for a desktop app, not a
  network request) that did not exist before; every subsequent visit
  in the same session is unaffected (the chunk stays loaded).
- **Deferred items**: `toErrorMessage` deduplication (explicitly out
  of scope this phase), any further route-level splitting beyond the
  4 routes above, a build-time bundle visualizer/analyzer.
- **Next recommended step**: **Superseded 2026-10-07 — Phase 15.2
  (Attendance Anomaly Alerts) shipped**, see that section above.

## Phase 14.2 — Planning Reminders (2026-10-07)

Extends the Phase 14.1 Notifications foundation with three Planning
reminder producers, all generated only inside the existing
`refresh_notifications` flow — **zero new tables, zero migration, zero
schema change.** `notifications.notification_type` already allowed
`'PLANNING'` since migration 0015; this phase only adds the producer,
not the category. `schedule_entries` (Planning) is read-only from
Notifications — no Planning create/edit/delete/conflict-detection
behavior changed.

- **Capabilities**: three reminder kinds generated on every explicit
  refresh — "Activité aujourd'hui" (one per today's activity, `INFO`),
  "Activité dans N minutes" (today's activities starting within the
  configured threshold, `WARNING`), "Activité prévue demain" (one per
  tomorrow's activity, `INFO`). Each names the activity, class,
  responsible employee, and start/end time. Click-through navigates to
  `/planning` (no dedicated `schedule_entries` detail route exists to
  link a specific row to, and `entity_type`'s `CHECK` constraint only
  allows `'CHILD'` — extending it would need a new migration, not
  justified for a plain "view the week" link).
- **Starting-soon threshold**: `PLANNING_SOON_THRESHOLD_MINUTES = 30`
  (`notification_service.rs`, a named constant, never inline in SQL).
  Both window bounds inclusive: exactly 30 minutes before start is
  "soon"; already-started activities never are.
- **Idempotency**: every Planning `unique_key` embeds **both** the
  `schedule_entry_id` and the resolved date
  (`"planning_today:<id>:<date>"`/`"planning_soon:<id>:<date>"`/
  `"planning_tomorrow:<id>:<date>"`) — deliberately different from the
  subscription producers' id-only keys, because a Planning reminder's
  relevance is itself date-relative. Same `INSERT ... ON
  CONFLICT(unique_key) DO NOTHING` mechanism as Phase 14.1.
- **Stale cleanup**: a new, generalized `resolve_stale_planning`
  (compares full `unique_key` strings, not a parsed id) retires any
  non-dismissed Planning reminder no longer in its producer's current
  candidate set — covering, with no special-cased logic, three
  distinct real cases at once: the schedule entry was deleted, it
  moved to a different date/time, or a calendar day simply passed
  (yesterday's "today" key is never regenerated as part of today's own
  candidate query).
- **Documented limitation (intentional, not a bug)**: "starting soon"
  has no background polling — it is only ever as fresh as the last
  `refresh_notifications` call. An activity at 10:00 refreshed once at
  08:00 and never again will not produce a "starting soon" reminder
  before 10:00; only the next actual refresh evaluates the window
  against the clock at that moment.
- **Backend architecture**: extended the existing
  `notification_repository.rs` (2 new batched candidate queries,
  reusing the existing `idx_schedule_entries_date` index) and
  `notification_service.rs` (3 new producer functions + 1 new,
  generalized stale-resolution helper) — no second reminder module, no
  new commands (the existing `refresh_notifications_command` now also
  runs these three producers).
- **Frontend**: one small, targeted change —
  `notification-card.tsx`'s click-through now resolves a `PLANNING`
  notification's target by `notification_type` (always `/planning`)
  instead of by `entity_type`/`entity_id` (which stay `NULL` for
  Planning reminders). Every other Notifications UI (filters, severity
  badges, list, pagination) already handled `PLANNING`/`INFO`/
  `WARNING` generically since Phase 14.1 — no further frontend change
  was needed.
- **Current routes**: unchanged (`/notifications`, `/planning`).
- **Current database state**: unchanged — no new table, no migration,
  no new index. Migration count remains **15** (`0001`–`0015`).
- **Current test count**: **694/694 passing** (up from 674 — 20 new: 5
  repository, 15 service). `cargo check` clean. `cargo clippy
  --all-targets` clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code. `npx tsc --noEmit` clean.
  `npm run build` succeeds (bundle grew by ~0.09 kB — one component's
  worth of logic, zero new dependency).
- **Known limitations**: the "starting soon" freshness limitation
  above. Click-through for Planning reminders always opens the
  current week at `/planning`, never the specific date the reminder
  was about (e.g. a "tomorrow" reminder opened when today is Saturday
  lands on the current week, not next week, since `/planning` carries
  no date context yet) — a disclosed, deliberately simple choice over
  adding query-param routing state for a single edge case. No
  attendance anomaly alerts, no parent-facing notifications, no
  Windows toast/system-tray, no sound alerts — all explicitly out of
  scope this phase.
- **Deferred items**: attendance anomaly alerts, Windows desktop
  (toast/system-tray) notifications, a recurring-schedule engine,
  deferred Health Audit items.
- **Next recommended step**: **Superseded 2026-10-07 — Phase 15.1
  (Performance Optimization & Route-Based Code Splitting) shipped**
  (see that section above).

## Phase 14.1 — In-App Notifications Foundation (2026-10-06)

A new, independent **Notifications** module (`/notifications`): a
lightweight in-app notification center with a header bell + unread
badge, built on one new table (`notifications`, migration 0015). No
existing table's schema touched; notification generation only reads
`children`/`child_subscriptions`/`financial_transactions` — it never
mutates them.

- **Capabilities**: list/filter notifications (Tous/Non lus/Lus,
  Type, Niveau), mark one or all as read, dismiss (archive, never
  delete), manual + page-load refresh (`refresh_notifications`
  synchronizes alert instances against current domain conditions —
  never a background timer), a header bell with a live unread-count
  badge.
- **Data model**: `notifications` — `notification_type` (SUBSCRIPTION/
  PAYMENT/ATTENDANCE/PLANNING/SYSTEM, closed set, 2 producers active
  this phase), `severity` (INFO/WARNING/CRITICAL), `title`/`message`
  (French, generated at creation time — same precedent
  `financial_transactions.notes`'s own auto-generated French text
  already set), `entity_type`/`entity_id` (polymorphic, `CHILD` only
  today, for safe click-through navigation — no FK, same reasoning as
  `financial_transactions.source_id`), `unique_key` (the idempotency
  key, `UNIQUE` index), `is_read`/`read_at` and `dismissed_at` (two
  independent, durable states — dismissing never deletes history).
- **Idempotency**: `INSERT ... ON CONFLICT(unique_key) DO NOTHING` —
  a database-level guarantee, not an application-level race. Every
  producer's key is entity-scoped
  (`"subscription_expiring:<id>"`/`"subscription_expired:<id>"`/
  `"payment_overdue:<id>"`), never date-scoped, so repeated refreshes
  never create duplicates. `refresh_notifications` also auto-dismisses
  any existing alert whose condition no longer holds (renewed, paid,
  no longer in the expiry window) — stale alerts never linger forever.
- **Alert producers implemented (2 of the suggested 3, as scoped)**:
  subscription expiring soon (≤5 days, reusing the exact
  `NEAR_EXPIRY_DAYS`/`+N days` window `child_subscription_repository::SubscriptionOverviewStatusFilter::ExpiringSoon`
  already established), subscription already expired, and outstanding
  payment (reusing `child_subscriptions.payment_status`/
  `remaining_amount` exactly as already computed by Phase 10.7 — no
  second payment formula). All three scoped to a child's **current**
  subscription only (never an old, superseded row), via a batched
  correlated subquery (no N+1). Planning reminders and attendance
  anomaly detection are explicitly deferred, per this phase's own
  scope boundary.
- **Backend architecture**: a new `notification_repository.rs`/
  `_service.rs`/`_commands.rs` triad, 6 commands
  (`list`/`get_unread_count`/`mark_read`/`mark_all_read`/
  `dismiss`/`refresh`).
- **Frontend**: `src/features/notifications/` (full
  `types/api/lib/hooks/components/pages` slice). A new, dependency
  -free `window` `CustomEvent` signal
  (`lib/notification-events.ts`) keeps the header bell's badge in sync
  with page actions without polling and without adding a state
  -management library. `navigation.ts` gained one new "Notifications"
  → `/notifications` entry; `app-header.tsx` gained a `NotificationBell`
  (Bell icon + count badge, linking to the page).
- **Current routes**: `/notifications` (new).
- **Current database state**: 1 new table, migration 0015 — 4 new
  indexes (`idx_notifications_unique_key` UNIQUE,
  `_is_read`/`_created_at`/`_notification_type`), each backing a
  specific query this module runs.
- **Current test count**: **674/674 passing** (up from 646 — 28 new:
  18 repository, 10 service). `cargo check` clean. `cargo clippy
  --all-targets` clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code. `npx tsc --noEmit` clean.
  `npm run build` succeeds (bundle grew proportionally with the new
  feature code only — zero new dependency was added this phase).
- **Known limitations**: no Windows toast/system-tray notifications
  (explicitly out of scope this phase). No Planning reminders, no
  attendance anomaly detection, no parent-facing notifications, no
  escalation engine. The header badge updates on a same-tab custom
  event, not a true cross-process/cross-window push — acceptable for
  a single-window desktop app, disclosed as a boundary rather than a
  defect.
- **Deferred items**: Windows desktop push notifications, system
  tray, background polling/scheduled tasks, email/SMS, Planning
  reminders, attendance anomaly detection, parent notifications,
  notification escalation, user roles/permissions.
- **Next recommended step**: **Superseded 2026-10-07 — Phase 14.2
  (Planning Reminders) shipped** (see that section above).

## Phase 13.1 — Weekly Class Scheduling Foundation (2026-10-06)

A new, independent **Planning** module (`/planning`): a lightweight
weekly activity scheduler for classes, built on one new table
(`schedule_entries`, migration 0014). No existing table's schema or
business logic touched — Children/Parents/Employees/Classes/
Subscriptions/Finance/Attendance/Reports all remain exactly as they
were.

> **Update (2026-10-06, same day)**: Planning's week convention was
> changed from Monday→Sunday to **Sunday→Saturday**, at the user's
> explicit request — a Planning-specific UX/business decision, never
> applied to Reports (which keeps its own, separate Monday→Sunday
> convention, `CLAUDE.md` rule 105, untouched). Only
> `src/features/scheduling/lib/schedule-format.ts` and its two
> consuming components (`week-navigator.tsx`, `weekly-schedule-grid.tsx`)
> changed — confirmed by a file-modification-time scan. No schema
> change, no migration, no `schedule_entries` row touched; conflict
> detection and the Classe/Employé filters are unaffected. See
> `CLAUDE.md` rule 118 for the permanent rule this change introduced.

- **Capabilities**: create/edit/delete a schedule entry (class,
  activity, date, start/end time, a mandatory responsible employee,
  an optional note); a weekly grid view (**Sunday→Saturday**, the
  Planning module's own canonical week convention — see the update
  note above) with Previous/Current/Next navigation; database-side
  Classe/Employé filters; backend conflict detection. Loads exactly
  one selected week at a time, on navigation/filter changes only —
  no background polling, no timer of any kind.
- **Data model**: `schedule_entries` — `class_id`/`employee_id` both
  `NOT NULL` foreign keys (no `ON DELETE` clause, same choice
  `classes.teacher_id` already made — SQLite's own FK enforcement
  rejects deleting a still-referenced class/employee, never a silent
  orphan); `schedule_date` is a real ISO calendar date, never a
  recurring weekday; `start_time`/`end_time` are zero-padded 24-hour
  `HH:MM` text (this project's first user-entered time-of-day value);
  `note` optional; `created_by`/`updated_by` always `NULL` (no auth
  system yet, same forward-compatible convention as
  `financial_transactions`/`attendance_records`).
- **Conflict rule**: two entries conflict when their time ranges
  overlap on the same date and share either the same `class_id` or
  the same `employee_id` (standard half-open-interval overlap test —
  adjacent slots, e.g. `09:00–10:00` then `10:00–11:00`, are
  explicitly allowed, never flagged). Enforced backend-side only
  (`schedule_entry_service.rs`), with two specific French-facing
  messages ("Conflit d'horaire pour cette classe." / "Cet employé est
  déjà affecté à une autre activité sur ce créneau."). An update's
  conflict check always excludes the entry's own id.
- **Responsible employee**: mandatory, must currently be `ACTIVE`,
  but **not** restricted to `employee_type = TEACHER` (unlike a
  class's own `teacher_id`) — any active staff member may run an
  activity.
- **Backend architecture**: a new `schedule_entry_repository.rs`/
  `_service.rs`/`_commands.rs` triad, 4 commands
  (`create`/`update`/`delete`/`list_schedule_entries`). A dedicated
  "get one entry" command was deliberately not added — the Edit
  dialog reuses the row already loaded by the weekly list, so a
  second round trip had no caller.
- **Frontend**: `src/features/scheduling/` (full
  `types/api/schemas/lib/hooks/components/pages` slice). A new
  `FrenchTimeSelect` component (Heure/Minute `<Select>`s, no
  calendar/clock-widget dependency) clones `FrenchDateSelect`'s own
  architecture for this project's first time-of-day input. The weekly
  grid is a plain responsive CSS grid (`grid-cols-1` →
  `sm:grid-cols-2` → `lg:grid-cols-7`) — no FullCalendar, no
  drag-and-drop framework, no timeline library, no new dependency at
  all. `navigation.ts` gained one new "Planning" → `/planning` entry
  (no pre-existing placeholder for it, confirmed by inspection before
  adding one).
- **Current routes**: `/planning` (new).
- **Current database state**: 1 new table, migration 0014 — 3 new
  indexes (`idx_schedule_entries_date`/`_class_id`/`_employee_id`),
  each backing a specific query this module actually runs (the
  selected-week filter, the Classe filter, the Employé filter — and
  the class/employee halves of the conflict query). No pagination on
  the weekly list — one selected week's worth of entries is always a
  small, bounded dataset; this was a deliberate choice, not an
  oversight.
- **Current test count**: **646/646 passing** (610 before this phase
  + 34 new at initial ship + 2 more added for the Sunday→Saturday
  week-convention update: 15 repository, 21 service). `cargo check`
  clean. `cargo clippy --all-targets` clean except the same 1
  pre-existing, unrelated warning in `pdf_service.rs` test code. `npx
  tsc --noEmit` clean. `npm run build` succeeds (bundle grew
  proportionally with the new feature code only — no new dependency
  was added this phase). The actual Sunday-start/Saturday-end
  boundary arithmetic (`weekRangeContaining`/`shiftWeek`/
  `datesInRange`) lives in pure frontend TypeScript with no
  automated-test coverage — this project has no frontend test runner
  (confirmed: no `vitest`/`jest` dependency, no existing `*.test.ts`
  file anywhere), and adding one was explicitly out of scope ("do not
  add dependencies"). Verified instead by executing the exact same
  algorithm in a throwaway Node script against concrete anchor dates
  (a Sunday, a Saturday, and a mid-week day all correctly resolve to
  the same week; previous/next shift by exactly 7 days; the range
  enumerates exactly 7 dates) — see `DEVELOPMENT_LOG.md`'s own entry
  for the exact script and output.
- **Known limitations**: no historical name snapshot — if a class or
  employee is renamed later, a past schedule entry's displayed name
  changes with it (the same disclosed limitation Phase 12.2 already
  accepted for `child_subscriptions`' lack of a historical class
  column). No recurring-schedule engine, no drag-and-drop, no monthly/
  yearly calendar, no notifications/reminders, no attendance
  automation from the schedule, no room/resource management — all
  explicitly out of scope for this foundation phase.
- **Deferred items**: a recurring-schedule engine, complex exceptions,
  drag-and-drop, monthly/yearly calendar views, notifications/
  reminders, parent-portal exposure, payroll linkage, attendance
  automation, room/resource optimization, external calendar sync.
- **Next recommended step**: **Superseded 2026-10-06 — Phase 14.1
  (In-App Notifications Foundation) shipped** (see that section
  above).

## Phase 12.3 — Financial Analytics + Lightweight Charts (2026-10-06)

Adds a new read-only **Finances** section to the Reports module over
the existing `financial_transactions` ledger — fully additive, **zero
new tables, zero new migration, zero existing module's business logic
touched.** Payment registration, subscription assignment/renewal,
receipt generation, and every other existing feature are unaffected.

- **Report capabilities**: the `/reports` ("Rapports") page's section
  toggle now has a fourth entry, **Finances**, alongside the unchanged
  Présence/Abonnements/Paiements — still one route, no new nav entry.
  - **Core metrics**: Total des recettes, Total des dépenses, Solde
    net (`revenue - expenses`), Nombre de recettes/dépenses/transactions
    — all period-bound via `financial_transactions.entry_date`, the
    only date this report has.
  - **Scope difference from Phase 12.2's Payment Report, by design**:
    includes **every** transaction (`REVENUE` and `EXPENSE`, every
    `source_type`), not only `CHILD_SUBSCRIPTION`-sourced ones — this
    report answers "how much did the crèche collect/spend," which must
    include a manually-logged `EMPLOYEE_PAYMENT`/`OTHER` expense too.
  - **Filters**: all 10 period presets, Type de transaction (Revenu/
    Dépense/Tous), Classe (current), Formule d'abonnement, Type de
    journée, Mode de paiement, Enfant — combinable, database-side. A
    `category_id` filter exists on the backend/API but has no frontend
    selector this phase (kept the filter bar from growing past 7
    controls on a 1366×768 viewport; the existing `/finance/transactions`
    page remains the place to filter by category).
  - **Charts (3, the maximum allowed this phase)**: "Évolution
    financière" (line chart, Recettes/Dépenses over the selected
    period, auto-bucketed daily/weekly/monthly by the backend from the
    range's span — ≤31 days daily, ≤112 days weekly, otherwise
    monthly, zero-filled for gaps), "Répartition des recettes par mode
    de paiement" and "Recettes par classe" (both a horizontal bar
    chart, revenue-only, reusing one generic `RevenueCompositionChart`
    component). All three render pre-aggregated backend data only —
    zero client-side aggregation, zero per-point IPC calls.
  - **Detail table**: Date/Type/Catégorie/Montant/Mode de paiement/
    Enfant/Abonnement/Classe/Source/Note, paginated (max page size 100).
- **Chart library decision**: `chart.js` + `react-chartjs-2` (new
  production dependencies — this project's first chart library).
  Chosen over Recharts/visx for canvas-based rendering's lower repaint
  cost on the target i3/4GB/mechanical-HDD hardware; only the
  line/bar controllers/elements/scales this report actually uses are
  registered (`chart-setup.ts`, never `...registerables`); animation
  disabled project-wide (`animation: false`). Bundle impact: raw JS
  1,076.14 kB → 1,263.61 kB (+187.47 kB), gzip 297.15 kB → 361.02 kB
  (+63.87 kB) — the cost of the one new dependency category this
  project has ever added; no other library was evaluated as lighter
  while still covering both a line and a bar chart with disableable
  animation.
- **Current routes**: still only `/reports` — no new route, no new
  `navigation.ts` entry.
- **Current database state**: unchanged — no new table, no migration,
  no new index. Existing `idx_financial_transactions_entry_date`/
  `idx_financial_transactions_type`/`idx_financial_transactions_source`/
  `idx_financial_transactions_category_id` (migration 0011) confirmed
  sufficient; the trend chart's zero-filled buckets are generated via
  a `WITH RECURSIVE` date/week/month series joined against one
  pre-filtered CTE — one query per chart, no N+1.
- **Current test count**: **610/610 passing** (up from 578 — 32 new:
  18 repository, 14 service). `cargo check` clean. `cargo clippy
  --all-targets` clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code. `npx tsc --noEmit` clean.
  `npm run build` succeeds (bundle growth is the chart library itself,
  see above — not a new warning class).
- **Known limitations**: no `category_id` filter selector in the UI
  this phase (available on the backend/API, see above). Charts are
  revenue-only for the composition breakdowns (an expense has no
  meaningful "collection method"/"class" in this project's domain).
  Financial expense/profit/balance (P&L) *analytics beyond this
  report's own summary cards* (e.g. category-level profit breakdowns,
  forecasting) remain out of scope — this phase's own explicit
  boundary.
- **Deferred items**: PDF export, Excel export, Dashboard integration,
  notifications, scheduling, parent portal, forecasting/budgeting,
  route-based code splitting.
- **Next recommended step**: no further Reports sub-phase is queued.
  The standing menu remains: a deferred Health Audit item (route-based
  code splitting, `toErrorMessage` deduplication) or a different major
  module (Scheduling/Notifications) — `CLAUDE.md` rule 14 still
  applies, ask before assuming.

## Phase 12.2 — Subscription & Payment Reports (2026-10-05)

Extends the Phase 12.1 Reports module with two new read-only report
sections over existing Subscription/Payment data — fully additive,
**zero new tables, zero new migration, zero existing module's business
logic touched.** Payment registration, subscription assignment/renewal,
receipt generation, and every other existing feature are unaffected.

- **Report capabilities**: the `/reports` ("Rapports") page now has a
  top-level section toggle — **Présence** (Phase 12.1's own 4-view
  toggle, unchanged, nested one level deeper), **Abonnements**, and
  **Paiements** — still one route, no new nav entry.
  - **Rapport des abonnements**: a date-range-scoped (subscription
    *activity* overlap — `cs.start_date <= date_to AND cs.end_date >=
    date_from`, never a transaction date) view of `child_subscriptions`.
    Summary cards: total/active/expired/upcoming/cancelled,
    half-day/full-day counts, distinct children, plus
    expected/paid/remaining totals and paid/partial/unpaid counts — a
    **current-state snapshot**, independent of the selected period.
    Filters: Classe (current), Formule d'abonnement, Type de journée,
    Statut de paiement, Enfant, plus all 10 period presets.
  - **Rapport des paiements**: combines the same subscription-level
    snapshot (scoped by class/plan/day type/payment status/child, never
    by date) with a genuinely period-bound transaction aggregate
    (`financial_transactions.entry_date`, `total_collected`/
    `transaction_count`, each row counted exactly once). Adds a
    Méthode de paiement filter and a detail table of individual
    transactions.
  - **Shared period presets**: all 10 required (Aujourd'hui, Hier, Date
    précise, Cette semaine, Semaine précédente, Semaine choisie, Ce
    mois, Mois précédent, Mois choisi, **Entre deux dates** — relabeled
    from "Période personnalisée" on 2026-10-06, same `CUSTOM_RANGE`
    preset and behavior, label text only),
    Monday→Sunday weeks, implemented once in
    `src/features/reports/lib/period-presets.ts` — deliberately
    separate from Phase 12.1's own simpler attendance-only preset
    logic, so Attendance reports stay untouched.
- **Current routes**: still only `/reports` — no new route, no new
  `navigation.ts` entry (confirmed unnecessary before starting).
- **Current database state**: unchanged — no new table, no migration,
  no new index. Confirmed sufficient: `idx_child_subscriptions_child_id`/
  `idx_child_subscriptions_subscription_id` (migration 0009) and
  `idx_financial_transactions_entry_date`/`idx_financial_transactions_source`
  (migration 0011).
- **Accounting correctness**: a `financial_transactions`-to-
  `child_subscriptions` join gates `source_type = 'CHILD_SUBSCRIPTION'`
  inside the `JOIN ... ON` clause itself (never a separate `WHERE`),
  preventing a transaction of a different source type from spuriously
  joining to an unrelated subscription sharing the same `source_id`.
  Proven by a dedicated test
  (`multiple_partial_payments_for_the_same_subscription_are_not_double_counted`)
  that two separate partial payments against one subscription are
  counted once at the subscription level and twice (correctly) at the
  transaction level.
- **Current test count**: **578/578 passing** (up from 551 — 27 new: 16
  repository, 11 service). `cargo check` clean. `cargo clippy
  --all-targets` clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code. `npx tsc --noEmit` clean.
  `npm run build` succeeds (same pre-existing bundle-size advisory
  category, not a new warning).
- **Known limitations**: `child_subscriptions` has no stored historical
  class (unlike `attendance_records.class_id`) — Subscription/Payment
  report class filtering and display always use the child's **current**
  class, disclosed rather than fabricated. Charts and financial
  expense/profit/balance (P&L) analytics remain deferred to Phase 12.3,
  same as Phase 12.1's own disclosed scope boundary.
- **Deferred Phase 12 items**: charts, PDF export, Excel export,
  Dashboard integration, financial expense/profit/balance analytics,
  notifications, scheduling, parent portal.
- **Next recommended step**: **Superseded 2026-10-06 — Phase 12.3
  shipped** (see that section above), and Phase 13.1 (Weekly Class
  Scheduling Foundation) has since shipped too.

## Phase 12.1 — Attendance Reports & Analytics Foundation (2026-10-05)

Turns the existing Attendance data (Phase 11/11.1) into management
information. Fully additive and read-only: **zero new tables, zero
migration, zero existing module rewritten.** No Attendance/Subscription/
Finance/Children/Parents/Employees/Classes business logic was touched.

- **Report capabilities**: four views on one new `/reports` ("Rapports")
  page, behind a mode toggle (same pattern `AttendancePage`'s own
  Manual/Scanner toggle already established):
  1. **Rapport journalier** — one date's summary + detail list,
     filterable by class/status.
  2. **Par classe** — one class's summary + detail list over a date
     range, using each attendance record's own *historically*-stored
     `class_id` (never the child's current class).
  3. **Par enfant** — one child's summary, average check-in/check-out
     times, and full attendance history over an optional date range.
  4. **Période / Mensuel** — a broader overview with "Aujourd'hui" /
     "Cette semaine" / "Ce mois" / "Entre deux dates" presets
     (relabeled from "Période personnalisée" on 2026-10-06, same
     custom-range behavior, label text only), plus "by class" and "by
     HALF_DAY/FULL_DAY" breakdowns.
- **Current routes**: `/reports` (new). `navigation.ts` gained one new
  "Rapports" entry (no existing placeholder existed for it, unlike
  prior phases — confirmed by inspection before adding one).
- **Current database state**: unchanged from Phase 11.1 — no new
  table, no migration. Every report number is computed live from
  `attendance_records` (joined with `children`/`classes`/
  `child_subscriptions`/`subscription_plans`), confirmed sufficient
  with the existing `idx_attendance_records_date`/
  `idx_attendance_records_class_id`/`idx_child_subscriptions_child_id`
  indexes (migrations 0009/0012) — no new index was needed.
- **Attendance rate**: one canonical definition,
  `(present + late) / total` as a percentage, computed once in
  `attendance_report_repository::compute_attendance_rate` — see
  `CLAUDE.md` rule 96 for the full reasoning. Never duplicated on the
  frontend.
- **Current test count**: **551/551 passing** (up from 524 — 27 new:
  15 repository, 12 service). `cargo check` clean. `cargo clippy
  --all-targets` clean except the same 1 pre-existing, unrelated
  warning in `pdf_service.rs` test code. `npx tsc --noEmit` clean.
  `npm run build` succeeds (bundle grew proportionally to the new
  feature code, ~1023KB→~1051KB — the same pre-existing "no code
  -splitting" warning category, not a new warning class).
- **Known limitations**: "total expected children" on the Class report
  reflects that class's *current* roster, not a historical one (no
  historical roster was ever recorded — disclosed, not fabricated).
  Average check-in/check-out time is offered for the Child report
  only, per this phase's own explicit scope guidance. No PDF/Excel
  export, no Dashboard integration, no charts beyond stat cards/tables
  — all explicitly deferred to a later Phase 12 sub-phase.
- **Deferred Phase 12 items**: PDF export, Excel export, Dashboard
  integration, financial/payment/subscription-revenue reports,
  notifications, scheduling, parent portal.
- **Next recommended step**: **Superseded 2026-10-06 — Phase 12.3
  shipped** (see the "Phase 12.3" section above).

## Phase 11.2 — Post-Phase-11.1 Stabilization & Final Validation (2026-10-04)

A narrow, test-only stabilization pass. No production code, no
business logic, no migration, no Attendance/Subscription/Finance
behavior changed — exactly one test fixture fixed.

- **Resolved**: the one pre-existing, unrelated Finance test fragility
  flagged in Phase 11.1
  (`financial_transaction_service::tests::get_financial_statistics_reflects_a_registered_payment`).
  Root cause: the test hardcoded `entry_date: "2026-09-05"` while the
  production statistics query it exercises (`get_financial_statistics`)
  matches `strftime('%Y-%m', entry_date) = strftime('%Y-%m', 'now')` —
  the real SQLite clock. Once real time advanced past September 2026,
  the fixture no longer fell in SQLite's own "this month," so the
  assertion failed. Fix: the test now computes `today` via
  `conn.query_row("SELECT date('now')", ...)` and overrides just that
  one field, mirroring the exact pattern an existing sibling
  repository-level test already used
  (`financial_transaction_repository::tests::get_financial_statistics_reflects_todays_transactions`).
  No assertion was weakened — the test still proves a payment
  registered this month is reflected in this month's revenue.
- **Current full test count**: **524/524 passing.** `cargo check`
  clean. `cargo clippy --all-targets` clean except the same 1
  pre-existing, unrelated style warning in `pdf_service.rs` test code
  (untouched, as instructed — it did not disappear as a side effect of
  this fix). `npx tsc --noEmit` clean. `npm run build` succeeds (same
  pre-existing bundle-size note, unrelated).
- **Current project health**: fully green across backend and
  frontend verification. No known test fragility remains.
- **Files touched**: exactly one —
  `src-tauri/src/services/financial_transaction_service.rs` (one test
  function only; `register_subscription_payment`/
  `get_financial_statistics` themselves were not modified).
- **Next recommended step**: no feature work is queued. The standing
  menu remains: Scheduling, Notifications, Reports, or a deferred
  Health Audit item (route-based code splitting, `toErrorMessage`
  deduplication) — `CLAUDE.md` rule 14 still applies, ask before
  assuming.

## Phase 11.1 — Subscription Day Type + Smart Attendance Check-In/Check-Out Integration (2026-10-04)

Extends Phase 11 (Attendance) and the Subscription Plans module —
neither was rebuilt. Fully additive: no existing migration edited, no
protected module's business logic changed outside the two new fields
below.

- **Database**: one new migration, `0013_add_subscription_day_type_and_attendance_checkout.sql`
  — `subscription_plans.day_type` (`NOT NULL DEFAULT 'FULL_DAY'`,
  `CHECK IN ('HALF_DAY','FULL_DAY')`; existing plans backfilled to
  FULL_DAY automatically by the `ADD COLUMN` default — chosen over
  HALF_DAY because defaulting an actually-full-time plan to HALF_DAY
  risks checking a still-present child out at noon, a worse failure
  mode than staying "checked in" longer) and
  `attendance_records.check_out_time` (nullable `TEXT`, same row as
  `check_in_time`, no second row per child/day).
- **Subscription enhancement**: "Type de journée" (Demi-journée /
  Journée complète) is now a required field on every Subscription
  Plan — create/edit form, plans table, and plan detail card. Lives on
  the plan only; `children`/`child_subscriptions` were not touched
  (Approved Business Decisions #2/#3).
- **Attendance integration**: barcode scanning now runs a full
  check-in/check-out state machine on the *same* attendance row —
  first scan checks in; a repeat scan before the active subscription's
  plan's checkout threshold (12:00 HALF_DAY / 16:00 FULL_DAY) is an
  idempotent no-op; a scan at/after the threshold records checkout; a
  scan after checkout is an idempotent no-op that never overwrites the
  recorded time. The active subscription is resolved **by attendance
  date**, via a new repository function
  (`find_active_subscription_for_date`) — deliberately not the
  pre-existing `get_current_child_subscription` (which resolves "most
  recently started," not "active for this date" — using it here would
  have silently misattributed attendance after any plan change).
  Manual attendance is untouched.
- **Completed functionality**: 4 distinct French Scanner UI states
  ("Présence enregistrée" / "Présence déjà enregistrée" / "Sortie
  enregistrée" / "Sortie déjà enregistrée"), plus a clear validation
  message when a child has no active subscription covering today (no
  day type is ever fabricated).
- **Tests**: `cargo check`/`cargo clippy --all-targets` clean (1
  pre-existing, unrelated style warning in PDF test code, already
  documented in the 2026-09-29 checkpoint). `cargo test`
  **523/524 passing** — the one failure
  (`financial_transaction_service::tests::get_financial_statistics_reflects_a_registered_payment`)
  is a **pre-existing, unrelated** test that hardcodes a payment
  `entry_date` of `"2026-09-05"` and compares it against SQLite's real
  `date('now')` for "this month"; it broke purely because the sandbox
  clock advanced into October during this project's lifetime, not
  because of anything in this phase (confirmed: this file's only touch
  this phase was adding the now-required `day_type` field to an
  unrelated test fixture literal — its business logic was not
  modified). `npx tsc --noEmit` clean, `npm run build` succeeds (same
  known bundle-size finding as before, unrelated, not touched).
- **Known limitations**: the two threshold-crossing barcode branches
  (checkout actually firing) can't be driven deterministically through
  a real wall clock without a mocking dependency (deliberately not
  introduced) — covered instead by a pure, directly-parametrized
  decision function (`decide_barcode_scan`/`is_past_checkout_threshold`)
  with full before/at-threshold unit-test coverage for both HALF_DAY
  and FULL_DAY. Manual smoke-testing of the Scanner UI was not possible
  in this sandboxed, display-less environment — disclosed rather than
  claimed, same as every prior phase.
- **Protected working modules**: Children, Parents, Employees, Classes
  untouched. Finance was touched only to add the now-required
  `day_type` field to pre-existing test fixture literals in
  `financial_transaction_repository.rs`/`financial_transaction_service.rs`/
  `pdf_service.rs` — zero business logic changed in any of them.
- **Next recommended step**: no further feature work is queued or
  assumed. The next session should ask the user before starting
  Scheduling, Notifications, Reports, or any deferred Health Audit item
  (route-based code splitting, `toErrorMessage` deduplication) —
  `CLAUDE.md` rule 14 still applies. The
  `get_financial_statistics_reflects_a_registered_payment` test
  fragility flagged here was **resolved by Phase 11.2** — see that
  section above.

## Phase 11 — Smart Attendance System (2026-09-29)

Shipped after the read-only Project Health Audit and documentation
checkpoint recorded below (both predate this phase — no code was
touched by either). Manual + Barcode Scanner attendance, exactly per
the approved plan (`/Users/laouedjzakaria/.claude/plans/abundant-gathering-pie.md`).

- **New database table**: `attendance_records` (migration `0012`),
  `UNIQUE(child_id, date)` — the real mechanism behind "one record per
  child per day," not just an application-level check. `class_id` is
  captured at record time (never re-derived from a child's *current*
  class later), same "historically locked in" reasoning as
  `child_subscriptions.amount_paid`.
- **New backend files**: `models/attendance.rs`,
  `repositories/attendance_repository.rs`,
  `services/attendance_service.rs`, `commands/attendance_commands.rs`
  — 5 commands (`create_attendance`, `update_attendance`,
  `list_attendance`, `get_child_attendance_history`,
  `scan_child_barcode`).
- **One additive touch to a protected module**: `child_repository.rs`
  gained one new function, `find_by_registration_number` (exact-match
  lookup for barcode scanning) — zero existing function changed. This
  was the one point explicitly flagged in the plan and confirmed via
  `AskUserQuestion` before implementation began. No other file inside
  `children`/`parents`/`employees`/`classes`/`subscriptions`/`finance`
  (backend or frontend) was touched.
- **Two confirmed business decisions** (via `AskUserQuestion`, not
  assumed): a class roster for attendance excludes **both** ARCHIVED
  and INACTIVE children (not just ARCHIVED); re-scanning an
  already-present child's barcode the same day returns the existing
  record with no error (never blocks a rapid-fire scan workflow).
- **Barcode scanning needed zero new dependencies** — confirmed by
  direct inspection of `pdf_service/barcode.rs` that `barcoders` only
  *encodes* (for printing), never decodes. A standard USB/Bluetooth
  scanner emulates a keyboard (HID); `BarcodeScannerMode` is a
  focused/re-focused input buffering keystrokes, submitted on Enter or
  a ~300ms idle-timeout fallback.
- **New frontend feature**: `src/features/attendance/` (full
  `types/api/schemas-omitted/lib/hooks/components/pages` slice — no
  `schemas/attendance-schema.ts` was needed; `MarkAttendanceDialog`
  uses plain controlled state, same precedent `CompletePaymentDialog`
  already set for a small dialog). Two routes added to `App.tsx`:
  `/attendance` (manual roster + scanner mode toggle) and
  `/attendance/history` (full filterable ledger, mirrors
  `FinancialTransactionsPage`'s exact shape). `navigation.ts` needed
  **zero changes** — its `/attendance` placeholder already pointed
  here.
- **Tests**: backend `cargo test` **492/492 passing** (up from the
  prior checkpoint's 455 — 37 new tests: repository, migration, and
  service layers), `cargo check` clean with zero warnings. Frontend
  `npx tsc --noEmit` clean, `npm run build` succeeds (single ~1MB JS
  bundle, same known/disclosed bundle-size finding as before — not a
  regression, no code splitting was in scope this phase).
- **Explicitly NOT built this phase** (per the plan's own "future
  ready" section): attendance statistics, monthly reports, parent
  notifications, late-arrival analysis, dashboard cards. All are
  natural future work once this ledger has real data.
- **Manual smoke test**: not possible in this sandboxed, display-less
  environment — same documented limitation every prior phase has
  disclosed rather than claiming a false pass.

## Health Audit Cleanup — 2026-09-30

Acted on 3 of the 2026-09-29 Health Audit's disclosed-but-unfixed
findings, per explicit user request ("Health Audit cleanup" — chosen
from a short list of live options presented to the user, since the
request initially arrived as a generic, unfilled feature-request
template with no feature name specified).

- **Known Issue #7 resolved**: `run_pending_migrations_for_tests` now
  calls `configure_connection` (FK pragma + the others) before running
  migrations, mirroring `init`'s own order exactly. `CLAUDE.md` rule
  84 added to keep this permanent.
- **Known Issue #9 resolved**: removed both unused dependencies —
  `@tauri-apps/plugin-opener` (`package.json`) and `serde_json`
  (`Cargo.toml`) — after re-confirming zero usages of either anywhere
  in `src/`/`src-tauri/src/`.
- **Known Issue #8 resolved by removal, not by wiring up delete
  buttons**: `useDeleteParent`/`useDeleteEmployee`/`useDeleteClass`
  wrapped real, permanent hard-delete commands with no undo — adding a
  "Supprimer" button for 3 modules is a genuine new destructive
  feature, not a cleanup, so this was confirmed with the user via
  `AskUserQuestion` rather than assumed. Chosen: delete the unused
  hooks; leave the backend commands dormant/untouched. `CLAUDE.md` rule
  85 added ("no speculative hooks ahead of a real caller," reversing
  this project's earlier "hook before its first caller" convention
  that produced the 3 orphaned hooks in the first place).
- **Deliberately not touched** (both explicitly flagged in the
  original audit as larger, more deliberate undertakings deserving
  their own separate go-ahead, not bundled into a routine cleanup):
  Known Issue #6 (route-based code splitting) and Known Issue #10
  (`toErrorMessage` duplication, now 49+ copies).
- **Verification**: `cargo check` clean; `cargo test` **492/492
  passing** (re-run with FK enforcement now active in every test — no
  hidden violation surfaced); `npx tsc --noEmit` clean; `npm run
  build` succeeds (bundle size unchanged, as expected — no
  code-splitting work was in scope). File-modification-time scan
  confirmed only `Cargo.toml`/`Cargo.lock`, `package.json`/
  `package-lock.json`, `database/mod.rs`, the 3 deleted hook files, and
  one stale doc-comment fix in `use-delete-subscription-plan.ts` were
  touched — no protected module's business logic changed.

## Handoff Checkpoint — 2026-09-29 (read this first)

*(The section below predates Phase 11 and this cleanup pass — written
right after the Project Health Audit, before either existed. Kept
as-is for its own historical record; see "Phase 11" and "Health Audit
Cleanup" above for what changed since.)*

A documentation-only checkpoint, written just before a context-window
compaction, immediately after a full read-only "Project Health Audit"
(9 categories: Rust compilation, TypeScript errors, dead code, unused
dependencies, migration integrity, architecture violations, duplicate
logic, UI consistency, performance risk on target hardware). **No
application code, migration, or business logic was touched by either
the audit or this checkpoint** — `cargo test` still 455/455, `npx tsc
--noEmit` still clean, verified again at checkpoint time.

- **Current completed phase**: Phase 10.7.2 — Subscription Payment
  History (shipped 2026-09-28). No new feature phase has started since.
- **Current application state**: fully working, buildable, and tested
  end to end — `cargo check`/`cargo clippy --all-targets` (1 trivial
  style warning in test code only), `cargo test` 455/455, `npx tsc
  --noEmit` clean, `npx vite build` succeeds (2642 modules, single
  ~1MB JS bundle — see Known Issues below). No `.git` repository exists
  for this project.
- **Modules completed**: Children, Parents, Parent Documents,
  Child-Parent Relationships, Employees, Classes/Groups, Child↔Class
  Assignment, Subscription Plans, Child Subscriptions (assign/renew/
  history/detail/receipt), Subscription Monitoring
  (`/subscriptions`), Crèche Settings (`/settings/creche`), Financial
  Transactions & Subscription Payment Tracking (`/finance/transactions`),
  Subscription Payment Flow Improvement (pay at assignment time),
  Subscription Payment History (per-subscription payment log). Full
  detail for each in "Completed Features" below.
- **Modules in progress**: **none.** Nothing is mid-implementation;
  every phase started so far was finished and documented before the
  next one began.
- **Known issues**: see the full numbered "Known Issues" section below
  for the pre-existing 5 (child card phone number vs. rule 75, no
  `.git` repo, "Activité récente" has no edit/update activity type,
  `delete_parent`/`delete_employee` are hard deletes with no frontend
  button). **New this checkpoint**, from the Health Audit (all
  disclosed, none blocking, none touched): a single ~1MB JS bundle
  with no route-based code splitting; 23 of 25 backend test modules
  run without `PRAGMA foreign_keys = ON` by default (production
  connections are unaffected — always on); 3 orphaned delete hooks
  (`useDeleteParent`/`useDeleteEmployee`/`useDeleteClass`, no frontend
  button ever calls them — the same fact as Known Issue #5, just
  confirmed from the frontend side too); an N+1-shaped IPC pattern in
  `useRowPhotoPreviews` (Subscription Monitoring page, bounded by
  `page_size`); two unused dependencies (`@tauri-apps/plugin-opener`
  in `package.json`, `serde_json` in `Cargo.toml`); `toErrorMessage`
  duplicated 49 times across the frontend (the project's own
  established "duplicate small helpers" convention, just quantified).
  Full audit report with severity ranking was delivered directly to
  the user in-conversation (not saved as a file) — see this
  checkpoint's own `DEVELOPMENT_LOG.md` entry for a durable summary of
  every finding, since the live report itself will not survive
  compaction otherwise.
- **Pending decisions** (none blocking, all await explicit user
  direction before any code changes):
  1. Whether to implement route-based code splitting (`React.lazy`)
     for performance on the target i3/4GB/HDD hardware. **Still open**
     — deliberately deferred by the 2026-09-30 cleanup pass as a
     larger, separate undertaking.
  2. **Resolved 2026-09-30**: `PRAGMA foreign_keys = ON` is now enabled
     by default inside `run_pending_migrations_for_tests`.
  3. **Resolved 2026-09-30**: the unused hooks were deleted (not wired
     to a button) — an explicit user decision, since these are real,
     undoable hard deletes. See "Health Audit Cleanup — 2026-09-30"
     above.
  4. **Resolved 2026-09-30**: both `@tauri-apps/plugin-opener` and
     `serde_json` were removed.
  5. Whether/how to reduce the 49+-copy `toErrorMessage` duplication
     (would need a decision on *where* a shared version could safely
     live without violating the "don't modify a protected module"
     convention that caused the duplication in the first place).
     **Still open** — deliberately deferred by the 2026-09-30 cleanup
     pass as a larger, separate undertaking.
  6. **Superseded 2026-09-29**: Attendance shipped as Phase 11 (see
     the "Phase 11" section above). The standing "which major module
     comes next" question now narrows to Scheduling, Notifications, or
     Reports.
- **Next recommended step**: no feature work is queued or assumed.
  The next Claude Code session should **ask the user** whether to (a)
  tackle one of the two remaining larger Health Audit items (code
  splitting or `toErrorMessage` dedup), or (b) start a new major module
  (Scheduling/Notifications/Reports) — do not assume either without
  explicit instruction. Full prioritized detail in "Next Recommended
  Step" further down.

## Current Completed Phase

**Phase 10.7.2 — Subscription Payment History**

**Status: COMPLETED**

Closes the last visibility gap in the Phase 10.7/10.7.1 payment
workflow: the Child Profile could show a subscription's current
Total/Payé/Restant/Statut, but never the individual payments that
produced those numbers. A new "Historique des paiements" section
(`PaymentHistoryCard`, a sibling to `ChildPaymentSection` on the Child
Profile) lists every payment ever registered against the *current*
subscription — Date/Montant/Méthode/Type, with date-range presets
(Aujourd'hui/Cette semaine/Ce mois) and a payment-method filter, and a
row-click detail dialog (Date/Amount/Method/Category/Related child/
Related subscription/Notes/who registered it). **No new payment
table** — the entire feature reads the *existing* `financial_transactions`
ledger (Phase 10.7) through the *existing* `list_financial_transactions`
query, extended with two new, purely additive filter dimensions
(`source_type`/`source_id`, to scope the list to one subscription's own
payments; `payment_method`) rather than a second, duplicated query.
"Type" reuses each transaction's own auto-generated `notes` field
(already meaningful: "Paiement complet"/"Paiement partiel de
l'abonnement enfant") rather than inventing a new stored concept.
**Zero new backend files, zero new database migration** — every
backend change was additive to the exact files Phase 10.7 already
created. See the dedicated `Phase 10.7.2` entry further down and in
`DEVELOPMENT_LOG.md` for the full account.

This is a checkpoint summary — a quick-glance restatement of state
already detailed further down in this file (`Status`, `Completed
Features`, `Protected Working Modules`) and in `DEVELOPMENT_LOG.md`.
Written so the project can resume correctly after a context reset,
without needing to re-derive it from scratch.

**Completed modules:**

✅ **Children Module**
- Child CRUD
- Child Detail
- Parent relationship (linked from the Child Profile — create new,
  associate existing, replace, dissociate)
- Class assignment (Phase 10.3) — assign/change/remove a child's class
  directly from the Child Profile, plus a "Classe" field in `ChildForm`
  itself, both enforcing "cannot assign to a full class"

✅ **Parents Module**
- Parent CRUD
- Parent documents (identity/authorization PDFs, app-managed storage)
- PDF opening (command-scoped, OS default viewer)
- Child-parent linking
- Replace/Dissociate relationship

✅ **Employee Module**
- Employee CRUD
- Employee profile (personal + professional + HR fields)
- Employee photo (resized/re-encoded, same convention as
  `children.photo_path`)
- Employee documents (identity document, diploma — PDF, app-managed
  storage, same convention as `medical_certificate_path`)
- Employee status (`ACTIVE`/`INACTIVE` lifecycle — never a hard delete
  for "removing" an employee)
- Teacher filtering capability (`employee_type = TEACHER AND status =
  ACTIVE`, built and tested end to end, consumed for real by Classes)

✅ **Classes / Groups Module**
- Class CRUD (name, level, capacity, description, school year)
- Responsible teacher selection — restricted to `employee_type =
  TEACHER AND status = ACTIVE` employees, enforced both in the
  frontend dropdown and, authoritatively, in `class_service::validate_teacher`
- Dynamic capacity statistics — `children_count`/`available_places`
  computed on every read, never stored. As of Phase 10.3,
  `children_count` is a **real** `COUNT(*) FROM children WHERE
  class_id = ?` query (`child_repository::count_children_in_class`) —
  the seam Phase 10.2 documented and left for this phase to fill
- Class Detail page (info + statistics + "Enfants de la classe" roster,
  Phase 10.3 — each row links to that child's own profile)

✅ **Subscription Management Module** (Phase 10.4, extended in 10.4.1)
- Subscription Plan CRUD (title, type, duration, price, registration
  fee, books fee, description, status) — the reusable template
- Child Subscription assignment — one child, one plan, one date range;
  `end_date` always computed server-side (`start_date +
  duration_days`), never accepted as input
- Discount/Total/Total final breakdown at assignment time (Phase
  10.4.1) — persisted as `amount_paid`
- Renewal (Phase 10.4.1) — a new `child_subscriptions` row via the same
  assign flow, pre-filled from the expiring one; previous history is
  never overwritten
- Full subscription history per child (Phase 10.4.1) — every
  assignment ever made, most recent first
- Child Detail page "Abonnement" section (extracted into
  `ChildSubscriptionSection`) — current subscription display, "Ajouter
  un abonnement" always, "Renouveler" when expired/near expiry, and the
  history table
- Subscription detail view (Phase 10.4.2) — `SubscriptionDetailDialog`
  ("Voir détail"): child/subscription/financial information in one
  read-only dialog
- Payment receipt PDF (Phase 10.4.2) — a professional A4 "Reçu de
  paiement" (crèche header, client info, subscription details, a
  financial table, signature area), open/print via the OS's default
  viewer or save a copy, generated by the same `pdf_service` Phase 8
  built
- Subscription Monitoring page (Phase 10.6) — `/subscriptions`: every
  child's current subscription in one searchable/filterable/paginated
  table (class, 3-tier status, start/end date range), 4 global
  statistics cards, and "Voir détail"/"Imprimer reçu"/"Renouveler" row
  actions all reusing the existing dialogs/commands unchanged. Plan
  template CRUD moved to `/subscriptions/plans`.
- Payment tracking (Phase 10.7) — `child_subscriptions.paid_amount`/
  `remaining_amount`/`payment_status`, advanced only by
  `register_subscription_payment_command`, atomically alongside a new
  `financial_transactions` ledger row. A "Paiement" section on the
  Child Profile (sibling to "Abonnement") shows Total/Payé/Restant/
  Statut and a "Compléter le paiement" action.
- Payment at assignment time (Phase 10.7.1) — "Ajouter un abonnement"
  now has a "Montant payé" field (pre-filled with the full total, pay
  in full by default), registering that amount as the subscription's
  first payment atomically on save; "Voir détail" also shows payment
  status and a conditional "Compléter le paiement" button, reusing the
  same dialog `ChildPaymentSection` already used.
- Payment history (Phase 10.7.2) — a new "Historique des paiements"
  section on the Child Profile (`PaymentHistoryCard`, sibling to
  `ChildPaymentSection`) lists every payment ever made against the
  current subscription, with date-range presets/payment-method filters
  and a row-click detail dialog — reading the existing
  `financial_transactions` ledger, no new table.

✅ **Crèche Settings Module** (Phase 10.5)
- View/edit the crèche's own identity (name, logo, address, phone,
  secondary phone, email, registration number, director name,
  description) — a genuine singleton, one row, one page
- Logo upload/preview, mirroring the Employee photo pattern exactly
- The payment receipt PDF now reads this data dynamically, falling
  back to the old hardcoded defaults until it is configured

✅ **Financial Transactions Module** (Phase 10.7)
- Accounting ledger (`financial_transactions`) with a seeded
  `financial_categories` lookup (7 defaults: 3 revenue, 4 expense)
- Automatically created (never manually entered) whenever a
  subscription payment is registered — `source_type =
  CHILD_SUBSCRIPTION`, `source_id` = the `child_subscriptions.id` it
  came from
- `/finance/transactions` page — filterable (date range/type/category),
  paginated list plus Daily/Weekly/Monthly Revenue/Expense/Balance
  statistics; read-only this phase, no manual "add transaction" form

**Current architecture (entity dependency order):**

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
Subscription Monitoring (Phase 10.6 — a read-only cross-child view over
the same Child <-> Subscription Assignment data, no new table)
    |
Financial Transactions (Phase 10.7 — depends on Child <-> Subscription
Assignment for its one automatic source today; independently extensible
to future sources, e.g. employee payroll)
    |
Crèche Settings (independent — feeds the payment receipt PDF only)
    |
Next:
Attendance, Payments, Scheduling, Notifications
```

## Current Phase

**Phase 10 — Employee + Classes modules, their assignment
relationship, and Subscription Management.** Phase 9 (Parents module,
Steps 9.1–9.8: full CRUD) and Phase 8 (PDF generation + Dashboard) both
remain complete and untouched. Phase 10.1 — Employee Management
Foundation — built database, models, repositories, services, commands,
and a full frontend for the `Employee` entity. Phase 10.1.1 — Employee
Profile Enhancement — extended that same entity with administrative/HR
fields. Phase 10.2 — Class / Group Management Foundation — added a new
`Class` entity that depends on `Employee` (its responsible teacher must
be an active teacher). Phase 10.3 — Child Class Assignment Management —
connected `Children` and `Classes` via `children.class_id`, filling in
`class_service::count_children_in_class`'s own documented seam. Phase
10.3.1 fixed a real bug in that same dropdown (a `page_size` above the
backend's own cap silently emptied it). Phase 10.4 — Subscription
Management Foundation — added a brand-new, independent
`SubscriptionPlan`/`ChildSubscription` pair of entities, following the
exact same full-stack layering every prior entity/relationship in this
project uses, touching no existing table. Phase 10.4.1 — Child
Subscription Management — surfaced the discount/renewal/history
capabilities Phase 10.4's own backend had already been built to support
but had no UI for yet. Phase 10.4.2 — Subscription Detail & Payment
Receipt Generation — added a read-only detail view and a real,
printable payment receipt PDF. Phase 10.5 — Crèche Settings Module —
made the receipt's previously-hardcoded header
(`CRECHE_INFO`) backed by a real, editable `creche_settings`
singleton, exactly the "prepare structure for a future Crèche Settings
module" groundwork Phase 10.4.2 laid down being put to use. Phase 10.6
— Subscription Monitoring & Management List — is now also complete: a
centralized `/subscriptions` page lists every child's current
subscription at once (search/class/status/date-range filters,
statistics cards), reusing Phase 10.4.1/10.4.2's detail/receipt/renewal
UI unchanged; the pre-existing Subscription Plans list moved to
`/subscriptions/plans` to free up that route for the monitoring page.
Phase 10.7 — Financial Transactions & Subscription Payment Tracking —
is now also complete: a new accounting ledger
(`financial_transactions` + seeded `financial_categories`) plus real
payment progress tracking on `child_subscriptions` itself
(`paid_amount`/`remaining_amount`/`payment_status`), advanced
atomically by `register_subscription_payment_command`; a new
"Paiement" section on the Child Profile and a new `/finance/transactions`
page (the "Paiements" nav entry retargeted here). Phase 10.7.1 —
Subscription Payment Flow Improvement — is now also complete:
"Ajouter un abonnement" gained the "Montant payé" field itself (pay in
full by default, editable for installments), registering that initial
payment atomically on save by reusing Phase 10.7's own
`register_subscription_payment` wholesale; "Voir détail" gained a
payment-status row and a conditional "Compléter le paiement" button.
No new files, no changes to the Financial Transactions ledger/
statistics logic itself. Phase 10.7.2 — Subscription Payment History —
is now also complete: a new "Historique des paiements" section on the
Child Profile lists every payment made against the current
subscription (date/amount/method/type, date-range and payment-method
filters, a row-click detail view), reading the existing
`financial_transactions` ledger through the existing
`list_financial_transactions` query (extended with two new optional
filter fields, `source_type`/`source_id`/`payment_method`) — no new
table, no new command, no new migration.

## Current Step

**Phase 10.7.2 — Subscription Payment History.**

## Status

COMPLETED. `ChildDetailPage`'s "Informations du père"/"Informations de
la mère" rows in `ChildDocumentsTable` are real now — previously always
a permanently-disabled "Voir" behind a "Module parent à venir" tooltip
(rule 74's original placeholder), they now read the child's actual
`child_parents` links (`useChildParents`, first consumer of the
Parents module's backend `child_parent_*` layer, which has existed
since Steps 9.3.3/9.4.3/9.5.3 with no frontend on top of it until now).
No linked father/mother: a real "Ajouter le père"/"Ajouter la mère"
button (`Plus` icon, primary variant, matching this app's "Ajouter"
convention) navigates to `/parents/new?childId=<id>&relation=<Father|Mother>`.
A linked one: the row shows "Disponible" and a real "Voir" (`Eye` icon,
rule 61) linking straight to that parent's existing `/parents/:id`
profile — reusing Step 9.6.5's page, not a new one.
`NewParentPage` (`ParentForm`/`useCreateParent`/`useCreateParentDocument`
all reused unchanged — no parent-creation logic duplicated) reads those
two query params: when present, it links the newly created parent to
the child via a new `useAddParentToChild` → `add_parent_to_child_command`
right after creation (and after any optional document uploads,
non-blocking on failure, same pattern as those uploads), then returns
to `/children/:id` instead of `/parents`; reached without the params
(the normal "Ajouter un parent" flow from `ParentsPage`), behavior is
byte-for-byte unchanged from Step 9.6.6. **Frontend only, no backend
changes** — `child_parent_repository.rs`/`_service.rs`/`_commands.rs`
were already complete and untouched.

**Step 9.7.2** then closed the "no way to link an *existing* parent"
gap Step 9.7.1 explicitly left open: the father/mother "Ajouter"
button is now `AddParentDialog`, a modal offering two paths instead of
navigating straight to `NewParentPage`. "Créer un nouveau père/une
nouvelle mère" is the unchanged Step 9.7.1 navigation. "Associer un
père/une mère existant(e)" switches the same dialog to `ParentSelector`
— a searchable, paginated table of every parent in the database (Nom,
Prénom, Téléphone, Email, Profession, Action columns) reusing
`ParentsToolbar`/`ParentsPagination`/`useParents`/`useDebouncedValue`
unchanged, with an "Associer" button per row that calls
`useAddParentToChild` (also reused, unchanged, from Step 9.7.1) —
**never creates or modifies a `Parent` row**, only ever inserts one
`child_parents` link. On success, `ChildDetailPage`'s `useChildParents`
is re-fetched (via a new `onChildParentsChanged` prop threaded through
`ChildDocumentsTable`) and the dialog closes — no navigation away from
the Child Profile at all for this path, unlike the "create new" path.
**Frontend only, no backend changes** — same `child_parent_*` layer as
Step 9.7.1, unmodified. **Associate-and-link only** — no Edit page, no
"remove this link" UI, no display of the linked parent's name/details
beyond the existing "Voir" link (unchanged from Step 9.7.1).

**Step 9.7.3** closes the "remove this link" gap Step 9.7.2 explicitly
left open, plus adds a replace action neither prior step covered. A
linked father/mother row now shows three buttons: the existing "Voir"
(unchanged), a new "Remplacer le père"/"Remplacer la mère"
(`ReplaceParentDialog`, opens `ParentSelector` directly — no
create-new choice, per this step's own spec — with
`excludeParentId` set to the currently-linked parent so they can't
"replace" themselves; on selection, the new `child_parents` row is
created first via the existing `useAddParentToChild`, then the old one
is removed via a new `useRemoveParentFromChild`, so a failure removing
the old link — surfaced as a non-blocking `toast.warning` — never
leaves the child with zero fathers/mothers), and a new "Dissocier"
(`DissociateParentDialog`, a confirmation step in front of the same
`useRemoveParentFromChild`, `variant="destructive"`/red per rule 62,
since this is the app's first genuine "remove" action). **Both new
actions call the already-existing `remove_parent_from_child_command`
and `add_parent_to_child_command` — no new Tauri command, no backend
change of any kind.** They only ever insert/delete rows in
`child_parents`: `useRemoveParentFromChild(link.id)` deletes exactly
one relationship row by its own primary key (the same guarantee
`child_parent_service::remove_parent_from_child` already proved
structurally incapable of touching `children`/`parents`/
`parent_documents`, verified by a dedicated backend test since Step
9.3.3) — the `Parent` record, the `Child` record, and any
`ParentDocument` are never deleted or modified by either action.
**Frontend only, no backend changes** — same `child_parent_*` layer as
Steps 9.7.1/9.7.2, unmodified; `cargo test` stayed at 157. **Stops
here** — no Edit page, no Payments/Attendance/Notifications work, no
inline parent-name display on the row.

**Step 9.8** adds the Edit page Step 9.7.3 left as the next gap:
`ParentsTable`'s "Modifier" button is a real link to
`/parents/:id/edit` now, matching `ChildRowActions`'s `Eye`/`Pencil`
pattern (rule 61) — the disabled-button-plus-tooltip placeholder from
every prior step is gone. `EditParentPage` loads the parent
(`useParent`), pre-fills the *unmodified* `ParentForm` via
`defaultValues` (rule 50/63 — the exact same component `NewParentPage`
already uses, never forked), and saves through `useUpdateParent` — both
hooks already existed, built ahead of their first consumer the same way
`useCreateParentDocument`/`useChildParents` were before their own first
steps. A new `parent-form-mapper.ts` (`toParentFormValues`/
`toParentMutationInput`) mirrors `child-form-mapper.ts` exactly.
Editable fields are exactly the 7 named in this step's spec
(`first_name`/`last_name`/`phone`/`secondary_phone`/`email`/`address`/
`profession`); `id`/`created_at`/`updated_at` are never rendered as
inputs (`update_parent_command` has no parameter for any of them, so
there is no code path through which a different value could be sent —
same guarantee `EditChildPage` already relies on for
`registration_number`), and child-parent relationships are completely
out of this page's scope (still only managed from the Child Profile,
Step 9.7.3). Because `ParentForm` is reused unchanged, its "Documents"
card (identity/authorization pickers) appears on Edit too; submitting
a new document there is attached via the already-existing
`useCreateParentDocument` *after* the base update succeeds, non
-blocking on failure — the same pattern `EditChildPage` already uses
for a replacement photo/certificate. **Frontend only, no backend
changes** — `parent_service.rs`/`parent_commands.rs`'s
`update_parent`/`update_parent_command` already existed, complete,
since Steps 9.4.1/9.5.1; `cargo test` stayed at 157. **Stops here** —
no child-relationship editing on this page (that stays on the Child
Profile), no Payments/Attendance/Notifications.

**Phase 10.1** opens a new phase: the `Employee` entity, the first
Phase 10 building block, built as the foundation a future Class/Groups
module will need to assign a responsible teacher. Full stack, every
layer, following the exact `database → models → repositories →
services → commands → frontend API → hooks → pages` shape every prior
entity in this project has used, no layer skipped:
`0005_create_employees.sql` creates `employees` (id/first_name/
last_name/phone/email/address/employee_type/created_at/updated_at —
no status/lifecycle column, the same deliberate schema decision
already made for `parents` in migration 0004, since this phase only
needs a hard `delete_employee`). `employee_type` is a proper Rust
enum (`EmployeeType` in `models/employee.rs`, mirroring `Gender`/
`ChildStatus` in `models/child.rs` — `ToSql`/`FromSql` plus a matching
`CHECK` constraint at the database level), not free `TEXT` like
`child_parents.relation`: the business requirement named an exact,
closed list (`TEACHER`/`RECEPTION`/`AIDE`/`CLEANING`/`DIRECTOR`/
`OTHER`), with `OTHER` as the deliberate catch-all satisfying "must
remain compatible with future expansion" without leaving the column
unconstrained. `employee_repository.rs`/`employee_service.rs`/
`employee_commands.rs` mirror `parent_repository.rs`/`parent_service.rs`/
`parent_commands.rs` line-for-line in shape (`NewEmployee`/
`UpdatedEmployee`/`EmployeeListFilter`, the same `SELECT_COLUMNS`/
row-mapper/sort-whitelist pattern, the same validation helpers
duplicated rather than imported from `parent_service.rs` — same
documented tradeoff repeated a fifth time now), with one addition:
`EmployeeListFilter`/`ListEmployeesInput` accept an optional
`employee_type` filter (AND-combined with search), directly serving
this phase's "teachers can be filtered easily" requirement — a future
Class module can call `list_employees_command` with
`employee_type: "TEACHER"` and get exactly that. `delete_employee` is
a genuine hard delete (`employees` has no status column, mirroring
`delete_parent`'s already-documented rule-38 tension), but unlike
`delete_parent` it has **zero** cascade implications to reason about:
no other table references `employees.id` yet in this phase (no
employee documents, no class assignments), so the delete is a plain
leaf-row removal.
Frontend: a full new `src/features/employees/` (types/api/hooks/
components/pages), mirroring `src/features/parents/`'s shape entity
-for-entity — `Employee`/`CreateEmployeeInput`/`UpdateEmployeeInput`/
`EmployeesListParams`/`EmployeeApiError` in `types/employee.ts`;
`employees-api.ts` wrapping all 5 commands; `useEmployees`/`useEmployee`/
`useCreateEmployee`/`useUpdateEmployee`/`useDeleteEmployee` (the last
one, like `useDeleteParent` before it, built with no consumer yet — no
"Supprimer" button exists in this step's UI scope); `EmployeesPage`
(list, search/sort/paginate entirely server-side per rule 44, real
"Voir"/"Modifier" row actions from the start — unlike the Parents
module's own multi-step phased rollout, this foundation ships with
full CRUD UI in one step), `NewEmployeePage`/`EmployeeDetailPage`/
`EditEmployeePage` mirroring `NewParentPage`/`ParentDetailPage`/
`EditParentPage` (no documents section on any of the three — employees
have no document entity in this phase). `EmployeeForm` mirrors
`ParentForm` minus the "Documents" card, plus a required
`employee_type` `Select` (`Controller` + explicit `SelectValue`
label-formatting function, matching `ChildForm`'s `gender`/`status`
pattern exactly — rule 52). Visible enum labels are French
(`EMPLOYEE_TYPE_LABELS` in `lib/employee-format.ts`: "Enseignant(e)"/
"Réceptionniste"/"Aide"/"Femme de ménage"/"Directeur/Directrice"/
"Autre"), internal values stay English (rule 45) — the task's own
informally-worded "Teacher/Reception/.../Femme de ménage/Director/
Other" selector listing was read as a rough description, not literal
UI copy, since CLAUDE.md rule 4 requires all visible text to be
French, no exception. `/employees` (already a placeholder-routed
`navItems` entry since Step 2) is now a real route, removed from
`App.tsx`'s placeholder-filter list the same way `/parents` was
carved out before it. **`cargo test`: 197 passing (157 + 40 new:**
repository 12, service 24, migration 4). **Frontend-only additions
aside, both backend and frontend changes were required here** (this
phase explicitly is the backend-plus-frontend foundation) — verified
no Children/Parents/Dashboard/PDF file was touched, only the minimal
required registration edits (`mod.rs` × 4, `migrations.rs`, `lib.rs`,
`App.tsx`). **Foundation only** — no Classes/Groups, no Attendance,
no Payments, no Scheduling, no employee documents, no "Supprimer"
button.

**Phase 10.1.1** upgrades that same `Employee` entity — no new module,
no new table — with the administrative/HR fields the reference
employee-profile design needed. Migration 0006 (`ALTER TABLE employees
ADD COLUMN ...`, purely additive, every new column nullable or backed
by a constant `DEFAULT`) adds `secondary_phone`, `photo_path`,
`barcode_code` (unique via a separate index — `ADD COLUMN` cannot
carry an inline `UNIQUE`), `salary`, `level`, `identity_document_path`/
`_name`, `diploma_path`/`_name`, `hire_date`, and `status` (`NOT NULL
DEFAULT 'ACTIVE'`, `CHECK (status IN ('ACTIVE', 'INACTIVE'))` — every
pre-existing employee row is automatically and correctly backfilled as
`ACTIVE`). `employee_type`'s existing values are completely untouched
— the request's own informally-spelled "RECEPTIONIST" was read as
referring to the *existing* `RECEPTION` value (not a new/renamed one),
since "do not remove existing values" forbids exactly that kind of
silent rename. **No hard delete for "removing" an employee** — that
was never how `delete_employee` was meant to be used going forward;
`status = INACTIVE` (via the ordinary `update_employee` path) is now
the supported lifecycle transition, and the row (plus every attached
file) stays in the database, satisfying "inactive employees remain in
database" literally. `delete_employee_command` itself is completely
unmodified and still exists, unused by any lifecycle UI.
Backend: `models/employee.rs` gained `EmployeeStatus` (mirrors
`EmployeeType`'s own enum+`CHECK` shape). `employee_repository.rs`/
`employee_service.rs` gained the new fields end-to-end (`NewEmployee`/
`UpdatedEmployee`/`EmployeeListFilter` all extended, `status` now
AND-combinable with `employee_type` in `list_employees` — the literal
"all active teachers" query this phase's future requirement named).
Two new parallel services, `employee_photo_service.rs`/
`employee_document_service.rs`, mirror `photo_service.rs`/
`certificate_service.rs` — duplicated rather than extended, since both
originals are Children-scoped (`child_repository`, hardcoded "children"
subfolders) and this phase's protected-modules list forbids touching
them; `employee_document_service.rs` avoids duplicating its PDF-copy
logic *twice* (identity document + diploma) via one shared
`import_document` helper parameterized by destination file name and a
repository-setter function pointer. Photo storage mirrors
`children.photo_path` exactly (absolute path, resize/re-encode to
JPEG ≤600px); both documents mirror `medical_certificate_path`/`_name`
exactly (relative path + original name, PDF-signature-validated,
10 MB cap). The *existing*, already-generic `read_image_preview`
command is reused directly for the employee photo picker's preview —
no new command needed for that half of the flow. 6 new commands
registered (`import_employee_photo_command`,
`get_employee_photo_preview_command`,
`import_employee_identity_document_command`,
`import_employee_diploma_command`,
`open_employee_identity_document_command`,
`open_employee_diploma_command`).
Frontend: `EmployeeForm` gained an `EmployeePhotoField` + two
`EmployeeDocumentField` instances (both new, mirroring `ChildPhotoField`/
`ChildCertificateField`), a `status` `Select`, and
`level`/`salary`/`hire_date` (via the *shared*, already generic
`FrenchDateSelect` — genuinely reused, not duplicated, since it lives
under `src/components/shared/`, not inside the Children feature)/
`barcode_code` inputs. `EmployeesTable` gained a "Statut" column
(`EmployeeStatusBadge`, new, mirrors `ChildStatusBadge`).
`EmployeesToolbar` gained type + status `Select` filters (mirrors
`ChildrenToolbar`'s "ALL"-sentinel pattern) — exactly the "show only
active teachers" example this phase named. `EmployeeDetailPage` now
has four sections: Informations personnelles (`EmployeeDetailCard`,
trimmed to personal fields only), Informations professionnelles (type/
status/level), Documents (`DocumentRow`, mirrors `ParentDocumentRow`),
Informations d'embauche (hire date/salary/barcode). `NewEmployeePage`/
`EditEmployeePage` both extended to the 4-argument `onSubmit` shape
(values + 3 optional file paths), attaching each file independently
after the base create/update succeeds — non-blocking on failure, same
convention `NewParentPage`/`EditChildPage` already established.
**`cargo test`: 232 passing (197 + 35 new** across the repository/
service/photo/document-service/migration test modules). **Both backend
and frontend changes were required and made** — verified no Children/
Parents/Dashboard/PDF file was touched: only the 25 new/updated
Employee files plus the minimal required registration edits (`mod.rs`
× 2, `migrations.rs`, `lib.rs`) fall inside this step's edit window; no
new route was needed in `App.tsx` (Phase 10.1 already registered all
four). **Stops here** — no Classes, Groups, teacher assignment,
Attendance, or Payments.

**Phase 10.2** opens the `Class` entity — a new, full-stack module
that *depends on* `Employee` (its responsible teacher) without
modifying it. Backend: migration 0007 creates `classes` (id,
`teacher_id INTEGER NOT NULL REFERENCES employees (id)` — no `ON
DELETE` clause, so SQLite's default "NO ACTION" behavior rejects
deleting an employee who is still a class's responsible teacher —
name, level, capacity, description, school_year, created_by,
updated_by, created_at, updated_at). `level` stays free `TEXT`
(the request's own "Petite section"/.../"TAHDIRI" were *examples*, the
same "examples, not exhaustive" wording already used for
`child_parents.relation`) — unlike `employee_type`/`status`, which got
real `CHECK` constraints because those were given as closed lists.
`created_by`/`updated_by` are nullable `TEXT` placeholders, always
`NULL` today: this project has no user/auth system, so nothing
meaningful can populate them yet — never filled with invented data.
`class_repository.rs`/`class_service.rs`/`class_commands.rs` mirror
`employee_repository.rs`/`employee_service.rs`/`employee_commands.rs`
line-for-line in shape, with one new piece of business logic
`class_service::validate_teacher` — the responsible teacher must be an
`employee_type = TEACHER` **and** `status = ACTIVE` employee, a
condition a plain foreign key can't express (it only checks
existence), so it's enforced here by reading `employee_repository`
directly (consuming the Employees module's existing `pub(crate)` API,
never modifying it — the same cross-entity-read pattern
`employee_service.rs` itself already uses for
`child_repository::resolve_sort_direction`). Re-checked on every
`update_class` too, not just create.
**Capacity is never stored.** `ClassWithStats` (`#[serde(flatten)]`
over `Class` plus `children_count`/`available_places`) is computed on
every read by `class_service::count_children_in_class` — a function
that **always returns `0` today**, since there is no child↔class
assignment mechanism yet (this phase's own explicit exclusion). This
is documented as the single seam a future phase will change to a real
query; every caller (`create_class`, `get_class_by_id`, `update_class`,
`list_classes`) already treats it as the one source of truth, so
nothing else changes when that day comes. `available_places` is
clamped at `0` (`(capacity - children_count).max(0)`) so it can never
go negative.
Frontend: a complete new `src/features/classes/` mirroring
`src/features/employees/`'s shape — `ClassesPage` (list, real
"Voir"/"Modifier" from the start, columns Nom/Niveau/Enseignant(e)
responsable/Capacité/Enfants/Places disponibles), `NewClassPage`/
`ClassDetailPage`/`EditClassPage`, `ClassForm` (name/level/capacity/
school-year text inputs — `level` deliberately a plain `Input`, not a
`Select`, to avoid misrepresenting a field the backend leaves open as
if it were closed — plus a "Enseignant(e) responsable" `Select`
populated **only** with active teachers via a new `useActiveTeachers`
hook). Two new hooks bridge to the Employees feature's own API module
directly (`useActiveTeachers` for the selectable dropdown —
`employee_type: TEACHER, status: ACTIVE`; `useTeachersLookup`, no
status filter, for *displaying* any class's current teacher name even
if that teacher has since gone `INACTIVE`) — a deliberate, precedented
cross-feature import, the same reasoning `ChildParent`'s
`AddParentDialog` already established for Children↔Parents. `school_year`
defaults to the existing centralized `CURRENT_SCHOOL_YEAR` constant
(`src/config/creche-info.ts`, rule 76 — never retyped inline).
`/groups` (already a placeholder `navItems` entry since Step 2, labeled
"Groupes") is now the real route prefix for this feature — reused
as-is rather than renamed, the same way `/employees`/`/parents` were
carved out of their own pre-existing entries.
**A disclosed, known limitation**: if a class's assigned teacher later
becomes `INACTIVE` (or has their `employee_type` changed away from
`TEACHER`), `ClassForm`'s dropdown on Edit no longer shows them as a
selectable option — re-submitting without touching that field would
then be rejected by `validate_teacher`. Not fixed this step (real UI
work outside this phase's scope), documented directly in `class-form.tsx`.
**`cargo test`: 273 passing (232 + 41 new** across the repository/
service/migration test modules). **Both backend and frontend changes
were required and made** — verified via a file-modification-time scan:
every changed file is either a new `src/features/classes/`/
`src-tauri/src/*class*` file or one of the 6 expected minimal
registration edits (`mod.rs` × 4, `migrations.rs`, `lib.rs`,
`App.tsx`); zero files under `src/features/children/`,
`src/features/parents/`, or `src/features/employees/` fall inside this
step's edit window. **Stops here** — no child assignment to classes,
no Attendance, no Payments, no Scheduling, no Notifications;
`useDeleteClass` exists (mirroring `useDeleteEmployee`) but has no
consumer yet.

**Phase 10.3** closes exactly the gap Phase 10.2 left open by design:
connecting `Children` and `Classes`. Database: migration 0008
(`ALTER TABLE children ADD COLUMN class_id INTEGER REFERENCES classes
(id) ON DELETE SET NULL`, plus an index) — a plain nullable foreign key
on `children`, not a join table, since a child belongs to *at most one*
class at a time (a genuine many-to-one, unlike `child_parents`'
genuinely many-to-many relationship, which correctly stayed a join
table). Nullable because "Aucune classe affectée" is a normal state,
not an error; `ON DELETE SET NULL` because losing a class must never
lose a child — the deliberate opposite of `classes.teacher_id`'s own
"NO ACTION" default (Phase 10.2), which instead *blocks* deleting an
in-use teacher. `children.group_name` (the free-text legacy field) is
untouched — no existing data was migrated into `class_id` automatically,
since that would have been a silent, unrequested data decision.
Backend: `models/child.rs` gained `class_id: Option<i64>`.
`child_repository.rs` gained `assign_child_to_class`,
`remove_child_from_class`, `list_children_by_class`,
`count_children_in_class` (all four touch the `children` table, so all
four live here rather than in `class_repository.rs`, consumed
cross-module by `class_service.rs` — mirroring `class_service::
validate_teacher`'s own precedented cross-read of `employee_repository`).
`child_service.rs` gained `validate_class_has_room` (rejects assigning
to a class already at capacity, e.g. 20/20), wired into `create_child`
(any `class_id` on a brand-new child is always a genuine assignment)
and `update_child` (capacity is **only** re-checked when `class_id` is
a genuine change from the child's existing one — fetched first
specifically to compare — so editing an unrelated field on a child
already sitting in an exactly-full class continues to succeed, and
clearing the assignment to "no class" never needs a check either), plus
`assign_child_to_class`/`remove_child_from_class`/`list_children_by_class`
service wrappers. **The Phase 10.2 seam is now filled in**:
`class_service::count_children_in_class` no longer hardcodes `0` — it
calls the new `child_repository::count_children_in_class(conn,
class_id)`, which required threading `conn: &Connection` through
`to_class_with_stats` (now fallible, `Result<ClassWithStats, AppError>`)
and updating all 4 call sites (`create_class`, `get_class_by_id`,
`update_class`, `list_classes`) — exactly as that function's own Phase
10.2 doc comment predicted, with no other Class-side code needing to
change. Three new commands in `child_commands.rs`
(`assign_child_to_class`, `remove_child_from_class`,
`list_children_by_class`), registered in `lib.rs`; `class_commands.rs`
itself needed no new command (the capacity/count logic lives entirely
behind the existing `get_class_by_id_command`/`list_classes_command`,
now returning real numbers). Frontend: `ChildForm` gained a "Classe"
`Select` (name/teacher/available-places per option, mirroring the
spec's literal display format, a full class's option disabled except
for the child's own current class so an unrelated edit never gets
silently blocked, plus an inline "✅ Places disponibles: N"/"🔴 Classe
complète (N/N)" status line) via a new `useClassesForSelection` hook
(cross-imports `listClasses` from the Classes feature, same precedent
`useActiveTeachers`/`useTeachersLookup` already established) and the
*existing* `useTeachersLookup` (imported directly, not duplicated).
`ChildDetailPage` gained a "Classe" card: current class name + teacher
+ available places, or "Aucune classe affectée", with
"Assigner une classe"/"Changer de classe" (`AssignClassDialog` →
`ClassSelector`, mirroring `ReplaceParentDialog`/`ParentSelector`'s
"straight to selection, no create-new choice" shape) and, once
assigned, "Retirer de la classe" (`RemoveClassDialog`, mirroring
`DissociateParentDialog`'s confirmation shape). Both mutations
re-fetch via `useChild`'s `reload()` afterward (rule 54) rather than
patching the child locally. `ClassDetailPage` gained an "Enfants de la
classe" roster (`useClassChildren`, a new cross-feature hook in the
Classes feature importing `listChildrenByClass` from the Children API
— the same cross-import pattern used in the opposite direction by
`useTeachersLookup`), each row linking "Voir" to that child's own
profile — no inline parent data (would need N+1 queries not justified
by the brief). `ClassesPage`'s "Enfants"/"Places disponibles" columns
needed **no frontend change at all** — they already read
`children_count`/`available_places` from `ClassWithStats` and now show
real numbers automatically once the backend seam was filled in, exactly
as Phase 10.2 predicted. **`cargo test`: 298 passing (273 + 25 new**
across `child_repository.rs`'s 8 new tests and `child_service.rs`'s 17
new tests covering `validate_class_has_room`, both assign/remove
functions, `list_children_by_class`, and the capacity-rejection paths
in `create_child`/`update_child`, including the "editing an unrelated
field while already in a full class must still succeed" case).
**Both backend and frontend changes were required and made** —
verified via a file-modification-time scan: zero files under
`src/features/parents/`, `src/features/employees/`, or the core
Classes CRUD (`class_repository.rs`, `class_commands.rs`,
`models/class.rs`, `ClassForm`, `classes-table.tsx`, etc.) fall inside
this step's edit window; the only Classes-side changes are the
anticipated `class_service.rs` seam completion and two new/updated
files (`use-class-children.ts`, `class-detail-page.tsx`). **Stops
here** — no Attendance, no Payments, no Scheduling, no Notifications.

**Phase 10.3.1** is a bug-fix pass over Phase 10.3, triggered by a
user report: after creating a class in the Classes module, `ChildForm`'s
"Classe" dropdown on "Ajouter un enfant" showed no classes at all.
Traced the full data flow (Classes DB → `class_repository::list_classes`
→ `class_service::list_classes` → `list_classes_command` →
`classes-api.ts`'s `listClasses` → `useClassesForSelection` →
`ClassSelector`/`ChildForm`) with the repository and service layers
re-verified against their own existing, still-passing test suites at
each step (both untouched — the bug was never in them). **Root
cause**: `useClassesForSelection` (`src/features/children/hooks/
use-classes-for-selection.ts`) requested `page_size: 200`
(`MAX_CLASSES`), but `class_service::list_classes`'s own validation
caps `page_size` at `MAX_PAGE_SIZE = 100` and rejects anything above it
with `AppError::Validation("page_size must not exceed 100")` — so
*every* call from this hook failed validation before a single row was
ever read, leaving `classes` permanently empty regardless of how many
classes actually existed in the database. Since `ClassSelector` (the
Child Detail page's "Assigner une classe" dialog) consumes the exact
same hook, it silently had the identical bug. **Fix**: lowered
`MAX_CLASSES` from `200` to `100`, matching the backend's actual cap
(the same value `useActiveTeachers`/`useTeachersLookup` already use for
their own "fetch everything in one page" pattern — this hook had simply
picked a different, too-high number). Also tightened the UX per this
step's own explicit requirement: when zero classes exist, the "Classe"
`Select` is now disabled with the placeholder/helper text reading
exactly "Aucune classe disponible" (previously "Aucune classe créée
pour le moment.", and the trigger stayed enabled showing a
confusingly-empty-looking dropdown). **No backend file was touched at
all** (`cargo test` stayed at 298, unchanged) — confirmed the entire
fix is two frontend lines: the `MAX_CLASSES` constant and the
empty-state text/disabled-state in `child-form.tsx`. Verified via a
file-modification-time scan (`find src src-tauri/src -mmin -10`) that
only `use-classes-for-selection.ts` and `child-form.tsx` were touched —
`src/features/parents/`, `src/features/employees/`, the Dashboard, the
PDF system, and every other Phase 10.3 file are untouched.

**Phase 10.4** opens an entirely new, independent module: Subscription
Management. Database: migration 0009 creates `subscription_plans`
(title, `subscription_type` — a closed enum+`CHECK` column, since the
business requirement named an exact list including an explicit "Autre"
catch-all, the same signal that made `employee_type` an enum rather
than free `TEXT` like `classes.level` — duration_days, price,
registration_fee, books_fee, description, status) and
`child_subscriptions` (child_id, subscription_id, start_date, end_date,
amount_paid, status). These are deliberately two separate tables, never
merged — a plan is a reusable template, a child subscription is one
concrete assignment for one date range. Relationships:
`child_subscriptions.child_id → children.id` uses `ON DELETE CASCADE`
(a child's subscription history has no independent meaning once the
child is gone, mirroring `child_parents.child_id`);
`child_subscriptions.subscription_id → subscription_plans.id` has **no**
`ON DELETE` clause (blocks deleting a plan any child has ever
subscribed to, mirroring `classes.teacher_id`'s own protection).
Neither `children` nor `parents` was modified in any way. Backend:
`subscription_plan_repository.rs`/`_service.rs`/`_commands.rs` mirror
`class_repository.rs`/`_service.rs`/`_commands.rs` line-for-line in
shape, full CRUD including a genuine hard delete (the "Supprimer"
action this phase's own UI spec asked for — the first working delete
button in this app, every prior module's `useDeleteX` hook having
existed with no consumer until now).
`child_subscription_repository.rs`/`_service.rs`/`_commands.rs` own the
one real business rule this phase introduced: `end_date = start_date +
subscription_plan.duration_days`, computed via
`child_subscription_repository::compute_end_date` (SQLite's own
`date()` function — no date/time crate needed, the same convention
`created_at`/`updated_at` already use) and **never** accepted as
caller input — `AssignSubscriptionInput` has no `end_date` field at
all. "The child's current subscription" is resolved as the most
recently *started* one (`ORDER BY start_date DESC, id DESC LIMIT 1`),
not a stored flag — a child can have many `child_subscriptions` rows
over time (real history), unlike the one-to-one `children.class_id`
column Phase 10.3 added. A subscription's own `status` column only
ever holds `ACTIVE`/`CANCELLED` — whether it has *expired* is a purely
derived, computed-for-display fact (`end_date` vs. today), never
stored, the same "don't store what can be computed" rule already
applied to a child's age (rule 47). Frontend: a complete new
`src/features/subscriptions/` (api/hooks/components/pages/types/
schemas/lib) mirroring `src/features/classes/`'s shape —
`SubscriptionPlansPage` (list, Nom/Type/Durée/Prix/Actions columns,
real "Voir"/"Modifier"/**"Supprimer"** row actions — three inline
buttons, not a dropdown, since rule 60's own threshold reasoning didn't
yet justify introducing an unprecedented dropdown-menu pattern for one
table), `NewSubscriptionPlanPage`/`SubscriptionPlanDetailPage`/
`EditSubscriptionPlanPage`, `SubscriptionPlanForm` (title/type-select/
duration/price/fees/description/status). New nav entry `/subscriptions`
("Abonnements", `Repeat` icon — no pre-existing placeholder route
matched this concept, unlike Employees/Classes reusing Step 2's own
slots). `ChildDetailPage` gained an "Abonnement" section: current
subscription (plan title via a new `useSubscriptionPlansLookup` cross
-feature hook, dates, price, status/"Expiré") or "Aucun abonnement",
plus `AssignSubscriptionDialog` ("Ajouter un abonnement"/"Renouveler
l'abonnement" — plan `Select` + `FrenchDateSelect` for the start date,
a client-side `end_date` *preview* only, computed the same day-add way
SQLite does, purely for display before Save; the real, persisted
`end_date` always comes back from the backend's own response). No
capacity check exists for subscriptions (unlike classes) — a plan has
no seat limit, so nothing analogous to `validate_class_has_room` was
needed or invented. **`cargo test`: 367 passing (298 + 69 new** across
the migration/repository/service test modules). **Both backend and
frontend changes were required and made** — verified via a
file-modification-time scan (`find ... -newermt "2026-09-26"`): zero
files under `src/features/parents/`, `src/features/employees/`,
`src/features/dashboard/`, the PDF system, or the core Class-assignment
files (`class_repository.rs`, `class_commands.rs`, `child_repository.rs`,
`child_service.rs`, `child_commands.rs`) fall inside this step's edit
window — the only pre-existing file touched beyond registration
boilerplate (`mod.rs` × 4, `migrations.rs`, `lib.rs`, `App.tsx`,
`navigation.ts`) is `child-detail-page.tsx` itself, for the new
"Abonnement" section. **Stops here** — no Payments, no Attendance, no
Scheduling, no Notifications.

**Phase 10.4.1** surfaces three capabilities Phase 10.4's own backend
had already been built to support but shipped with no UI for: a
discount/total breakdown at assignment time, a renewal action, and a
full subscription history. **No backend file was touched at all** —
confirmed by a file-modification-time scan restricted to this step's
own edit window (`find src src-tauri/src -mmin -15`, isolating today's
edits from earlier-today's Phase 10.4 work): `assign_subscription_to_child_command`
already accepted an optional `amount_paid: Option<f64>` (built in Phase
10.4 for exactly this future use, never consumed by any UI until now),
and `list_child_subscriptions_command` already existed with no consumer.
Frontend: `AssignSubscriptionDialog` (in `src/features/subscriptions/`)
gained a fee breakdown (price/registration fee/books fee/duration,
read live from the selected plan), a "Remise" input, and a computed
"Total"/"Total final" pair — `Total = price + registration_fee +
books_fee` (never stored, recomputed from the plan's *current* fields
every time the dialog opens, since it's just a preview of what a fresh
assignment would cost today), `Total final = Total - Remise` (clamped
at `0`, with the Save button disabled and an inline error if the
discount exceeds the total), sent as `amount_paid` on save — this is
the real, historically-locked-in value for *that* subscription, so
unlike `Total` it must be persisted (a plan's price/fees can change
later via `update_subscription_plan`, and old history must not
silently reflect a plan's *current* numbers). New
`RenewSubscriptionDialog` (`src/features/subscriptions/components/`) is
a thin wrapper around the same `AssignSubscriptionDialog` — a renewal
is structurally identical to a fresh assignment (a new
`child_subscriptions` row via the same `assign_subscription_to_child`
command), so no separate backend path or duplicated form was built for
it; it only pre-fills the same plan and a start date of "the expiring
subscription's own `end_date` + 1 day". It appears only when the
child's current subscription `isSubscriptionExpired` or
`isSubscriptionNearExpiry` (a new, documented, arbitrary-but-reasonable
7-day warning window — no exact number was specified — both purely
derived from `end_date` vs. today, never stored, the same "don't store
what can be computed" rule already applied to a child's age).
`ChildDetailPage`'s previously-inline "Abonnement" `Card` was extracted
into a new `ChildSubscriptionSection` (`src/features/children/components/`)
which also renders a new "Historique abonnement" table (via a new
`useChildSubscriptions` hook wrapping the already-existing
`list_child_subscriptions_command`) — every subscription the child has
ever had, most recent first, showing the plan's title (via the
already-existing `useSubscriptionPlansLookup`), both dates, the stored
`amount_paid` as "Total final" (`—` for the handful of pre-10.4.1 rows
that predate this column being populated — never fabricated), and a
computed status label ("Expiré"/"Actif"/"Annulé"). A renewal never
overwrites the row it renews — verified structurally, the same way
`child_parent_service::remove_parent_from_child`'s "structurally
incapable of touching other tables" guarantee was verified in Step
9.3.3: `assign_subscription_to_child` only ever `INSERT`s, has no
`UPDATE`/`DELETE` path at all, so the previous row is mechanically
unreachable from this code path. **`cargo test`: unchanged at 367**
(no backend file touched, nothing to regress). `npx tsc --noEmit`/`npx
vite build`: clean, 2604 modules. **Stops here** — no Payments,
Attendance, Scheduling, or Notifications; no cancellation UI for a
subscription (the `CANCELLED` status/enum still exist with no
consumer, unchanged from Phase 10.4).

**Phase 10.4.2** adds two capabilities to the current-subscription
card: a "Voir détail" read-only view and a "Imprimer reçu"/"Télécharger"
payment receipt PDF. **Database: unchanged** — no migration, no new
column; every field the detail view/receipt need already existed on
`subscription_plans`/`child_subscriptions` after Phase 10.4.1. Shared
frontend math: a new `computeSubscriptionFinancials(plan, subscription)`
in `subscription-format.ts` — `subtotal = price + registration_fee +
books_fee` (always computed from the plan's *current* fields, a
disclosed approximation if the plan's price has changed since
assignment — the one number that *is* historically locked in is
`finalAmount`, i.e. `child_subscriptions.amount_paid`); `discount =
subtotal − finalAmount` when `amount_paid` is known, else `null`
(never fabricated for pre-10.4.1 rows); `amountPaid` mirrors
`finalAmount` and `remainingAmount` is always `0` when known — both
kept as their own fields for a forward-compatible structure, since
there is no partial-payment tracking yet (a future Payments module's
territory). `childSubscriptionStatusLabel` was also extracted from
`ChildSubscriptionSection`'s own private `statusLabel` into this same
shared file, so `SubscriptionDetailDialog`, the history table, and the
receipt's Rust-side status logic all apply the identical
"Annulé"-then-derived-"Expiré"-then-"Actif" rule (rule: reuse existing
calculation logic, never duplicate a business rule on the frontend).
New `SubscriptionDetailDialog` (`src/features/subscriptions/components/`):
Child Information (id, first/last name, class — resolved from the
`classes`/`childParents` `ChildDetailPage` already had loaded, no new
fetch except a lazily-triggered `useParent` for the first linked
parent's name/phone), Subscription Information (id, plan, dates,
duration, status, "Jours restants" via a new `remainingDays` helper —
a signed day count, purely derived), and Financial Information (every
`computeSubscriptionFinancials` field, plus the plan's own raw
price/fees). Backend: a brand-new `pdf_service/receipt.rs` (mirroring
`attestation.rs`'s header/title/body layout shape, extended with a
client-info block, a financial table, and a two-column signature area)
plus one new function in the *existing* `pdf_service.rs`,
`generate_child_subscription_receipt_pdf` — **the existing
attestation/card code was not modified at all**, confirmed by a
file-modification-time scan restricted to this step's own window.
Reuses `CRECHE_INFO`/`logo::load_logo` for the header ("prepare
structure for a future Crèche Settings module" was already done in
Phase 8 — nothing new was needed), and the receipt's own
"Sous-total"/"Remise"/"Total facturé"/"Montant payé"/"Reste à payer"
numbers are a Rust-side port of the exact same
`computeSubscriptionFinancials` formula (necessarily duplicated across
the Rust/TS boundary — the same "necessary duplication, not sharing
across languages" tradeoff already accepted for `CrecheInfo` itself).
Two new commands, `open_child_subscription_receipt`/
`save_child_subscription_receipt_as`, added to the *existing*
`pdf_commands.rs` — "Print" is the OS's own PDF viewer opening the
generated file (rule 80's established convention; no second print
pipeline was built), "Save" is the existing native Save-As-dialog
pattern. Reference number: `REC-{child_subscription_id:06}`, derived
directly from the existing, already-unique `child_subscriptions.id`
primary key — no new sequence/table needed. **`cargo test`: 371
passing (367 + 4 new** PDF-generation tests). **Both backend and
frontend changes were required and made** — verified via a
file-modification-time scan: exactly 9 files touched (2 new Rust, 1 new
`.tsx`, 6 modified — 3 Rust, 3 TypeScript), zero files under
`src/features/parents/`, `src/features/employees/`,
`src/features/classes/`, the Dashboard, or any pre-existing PDF
submodule (`attestation.rs`/`card.rs`/`barcode.rs`/`logo.rs`/
`text_layout.rs`/`image_placement.rs`). **Stops here** — no Crèche
Settings module, no Payments module, no Attendance, no Notifications.

**Phase 10.5** builds the Crèche Settings module Phase 10.4.2's own
receipt header explicitly anticipated. Database: migration 0010
creates `creche_settings` — a genuine singleton, enforced twice (a
service-level "does a row already exist?" check before deciding
insert-vs-update, backed by a hard database guarantee: every insert
this project ever performs writes the same literal `id = 1`, so the
`PRIMARY KEY` itself makes a second row structurally impossible — no
`CHECK (COUNT(*) <= 1)`-style trigger was needed). `name` is the one
required column; every other field (`logo_path`, `address`, `phone`,
`secondary_phone`, `email`, `registration_number`, `director_name`,
`description`) is nullable — "View current information" before
anything has ever been saved is a normal state
(`get_creche_settings_command` returning `null`), not an error, the
same convention `get_current_child_subscription` already established.
Backend: `creche_settings_repository.rs`/`_service.rs`/`_commands.rs`
mirror `subscription_plan_repository.rs`'s `SELECT_COLUMNS`/row-mapper
shape, adapted for the singleton (no `list`, no `delete`; one
`save_creche_settings` function decides insert-vs-update itself,
covering both "the very first save" and "every subsequent edit" with
one input — deliberately *not* the usual create/update-struct split
every other entity in this project uses, since a crèche's own identity
has no meaningful "new vs. existing" distinction). Logo upload
(`import_creche_logo`/`get_creche_logo_preview`, folded into the same
`creche_settings_service.rs`/`_commands.rs` files rather than a
separate pair, per this phase's own explicit file list) duplicates
`employee_photo_service.rs`'s decode/resize/encode helpers exactly (a
slightly larger 800px cap than a profile photo's 600px, since a logo
is reused at a fixed size across every generated document's header) —
stored at the fixed, id-free path `media/creche/logo.jpg` (no
per-entity subfolder needed for a singleton), never a SQLite BLOB. A
logo can only be attached to an *already-saved* settings row
(`AppError::NotFound` otherwise), the same "attach a file to an
already-existing record" precedent `import_employee_photo` already
established. **PDF integration, scoped to the receipt only** (per this
phase's own explicit instruction — `attestation.rs`/`card.rs` are
untouched): `pdf_service::generate_child_subscription_receipt_pdf` now
calls a new `resolve_creche_header`/`load_creche_settings_logo` pair
that reads `creche_settings`, falling back field-by-field to the old
`CRECHE_INFO` constant for anything not yet configured (including the
logo, which falls back to the bundled resource `logo::load_logo` —
`CRECHE_INFO`/the bundled logo resource were **not removed**, only
demoted to a fallback). Frontend: a complete new
`src/features/settings/` mirroring the established feature-slice
shape, a single `/settings/creche` page (the existing "Paramètres" nav
entry now points here directly, the same way `/employees`/
`/subscriptions` were carved out of their own placeholder slots) with
a "view → Modifier → edit form → Enregistrer → view" flow — no
list/new/detail/edit page quartet, since there is nothing to list,
create anew, or look up by id. `CrecheLogoField` mirrors
`EmployeePhotoField` exactly; the logo is attached only after the
general information save succeeds, non-blocking on failure, the same
`EditEmployeePage` pattern. **`cargo test`: 397 passing (371 + 26
new** across the migration/repository/service/pdf_service test
modules). **Both backend and frontend changes were required and
made** — verified via a file-modification-time scan: zero files under
`src/features/children/`, `src/features/parents/`,
`src/features/employees/`, `src/features/classes/`, or any pre-existing
PDF submodule (`attestation.rs`/`card.rs`/`barcode.rs`/`logo.rs`/
`text_layout.rs`/`image_placement.rs`) fall inside this step's edit
window — the only pre-existing files touched are `pdf_service.rs`
itself (additive only), the minimal registration edits (`mod.rs` × 3,
`migrations.rs`, `lib.rs`), and `App.tsx`/`navigation.ts` (one new
route, one nav entry retargeted). **Stops here** — no Payments module,
no Attendance, no Notifications, no Subscription monitoring page.

**Phase 10.6** builds exactly the "no Subscription monitoring page yet"
gap Phase 10.5 explicitly left open. Database: **no migration** — no
new table, no altered table; the whole feature is a read-only join over
`children`/`child_subscriptions`/`subscription_plans`/`classes`, all
already existing. Backend: one new repository function,
`list_child_subscriptions_overview` (`child_subscription_repository.rs`)
— one row per child, always that child's *current* subscription (a
correlated subquery, `ORDER BY start_date DESC, id DESC LIMIT 1` per
child, the exact same "current" definition
`get_current_child_subscription` already uses, just resolved for every
child at once), with search (first/last name), class, and a 3-tier
status filter (`SubscriptionOverviewStatusFilter::{Active,ExpiringSoon,
Expired}`, a SQL-side `date(cs.end_date)` comparison against a 5-day
window — a necessary Rust-side duplicate of `subscription-format.ts`'s
own rule, the same "duplicated across the Rust/TS boundary" tradeoff
`pdf_service.rs` already accepted) and start/end date-range filters, all
AND-combined and paginated (`ChildSubscriptionOverviewFilter`, mirroring
`SubscriptionPlanListFilter`'s exact shape). A second function,
`get_child_subscriptions_overview_statistics`, computes the same "current
subscription per child" dataset's global Total/Actifs/Expirent
bientôt/Expirés counts in one `COALESCE(SUM(CASE …))` query, deliberately
never affected by the list's own filters. A third, tiny addition —
`get_child_subscription_by_id_command` — finally exposes the
already-existing `get_child_subscription_by_id` service function (used
internally by receipt generation since Phase 10.4.2, never a command
before) so the frontend can load one exact row's full record on demand.
Three new commands total, all additive; nothing existing was modified.
Frontend: a new `SubscriptionsPage` at `/subscriptions` —
`SubscriptionStatistics` (4 `StatCard`s), `SubscriptionFilters` (search +
class `Select` + status `Select` + two `FrenchDateSelect` pairs, rule
55 — no native `<input type="date">` was introduced), and
`SubscriptionsTable` (Photo/Nom/Prénom/Classe/Type/Date début/Date
fin/Statut/Actions, exactly this phase's own spec). `SubscriptionStatusBadge`
computes the same 3-tier status (`subscriptionOverviewStatus`, built
only on the existing `isSubscriptionExpired`/`isSubscriptionNearExpiry`
primitives) shown by both the table and the "Renouveler" visibility
check, so they can never disagree. "Voir détail" lazily loads
`SubscriptionRowDetailDialog` (a container fetching `Child`/
`ChildParent[]`/the exact `ChildSubscription` row via three existing/new
hooks) around the **unmodified** `SubscriptionDetailDialog`; "Imprimer
reçu" calls the **unmodified** `openChildSubscriptionReceipt`;
"Renouveler" (shown only when expired/near-expiry) lazily loads the
full row and renders the **unmodified** `RenewSubscriptionDialog` — none
of the three action components were touched. The Photo column reuses
the existing **child-scoped** `get_child_photo_preview` command once per
visible row (`useRowPhotoPreviews`), never a new bulk/generic photo
command (rule 66). One shared constant changed: `NEAR_EXPIRY_DAYS`
(`subscription-format.ts`) went from a previously-undocumented default
of 7 days to the exact 5-day window this phase's spec named — updated
in place (not forked into a second constant) so the Child Detail page's
own "Renouveler" visibility and this new page's status/statistics can
never drift apart; both consumers were re-verified against the new
value. **Route restructuring**: since the spec's own `/subscriptions`
route was already the Subscription Plans list, that list (and its
`/new`, `/:id`, `/:id/edit` children) moved, byte-for-byte unchanged
internally, to `/subscriptions/plans/*` — reached from the new
monitoring page via a "Gérer les formules d'abonnement" button and
from the plans list via a "Retour aux abonnements" link back. The
`navItems` "Abonnements" entry needed no change: it already pointed at
`/subscriptions`, exactly where the spec wanted the monitoring page.
**`cargo test`: 411 passing (397 + 14 new** across the repository/
service test modules). **Both backend and
frontend changes were required and made** — verified via a
file-modification-time scan: zero files under `src/features/children/`,
`src/features/parents/`, `src/features/employees/`,
`src/features/classes/`, `src/features/settings/`, or any pre-existing
PDF submodule fall inside this phase's edit window. **Stops here** — no
Payments module, no Attendance, no Notifications, no Reports.

**Phase 10.7** builds the Financial Transactions system, closing the
"Payments module" gap named in every prior phase's own "Next step"
notes. Database: migration 0011 creates `financial_categories`
(seeded with the 7 default categories this phase's own spec named — id
1, "Abonnement enfant", is relied on by name in code as the category
every automatic subscription payment is filed under) and
`financial_transactions` (the ledger itself: `type`/`category_id`/
`amount`/`entry_date`/`source_type`/`source_id`/`payment_method`/
`notes`, `source_id` deliberately without a foreign key since
`source_type` can point into more than one table). It also adds three
purely additive columns to `child_subscriptions`:
`paid_amount`/`remaining_amount`/`payment_status`. **A key design
decision**: the existing `amount_paid` column (Phase 10.4.1) was
**not** renamed, even though the new spec's own vocabulary calls a
similar concept by a similar name — `amount_paid` keeps meaning "the
historically-locked final agreed total," and the new `paid_amount`
column means "cumulative amount actually received," tracked
separately, to avoid touching the protected discount/
`computeSubscriptionFinancials`/receipt-PDF calculation logic. Every
pre-existing subscription with a known final amount is backfilled as
`paid_amount = 0, payment_status = 'UNPAID'` — never assumed already
paid, since no `financial_transactions` row exists yet proving cash
was actually received for it (a deliberate, disclosed choice: see this
phase's own `DEVELOPMENT_LOG.md` entry). Backend: one atomic
repository function, `financial_transaction_repository::record_subscription_payment`,
runs the `child_subscriptions` `UPDATE` and the `financial_transactions`
`INSERT` inside one `rusqlite::Transaction` — the first `UPDATE`
`child_subscriptions` has ever had in this codebase, deliberately
narrow (only the 3 new columns, only for the exact row a payment
applies to) and orthogonal to the existing "a renewal only ever
`INSERT`s" guarantee, which stays unchanged.
`financial_transaction_service::register_subscription_payment` owns
the one real business rule (amount must be positive and never exceed
what remains; the new `payment_status` is `PAID` once nothing remains,
`PARTIAL` otherwise; an auto-generated note — never a free-text
input — records "Paiement complet"/"Paiement partiel de l'abonnement
enfant"). Frontend: a new `src/features/finance/` slice —
`ChildPaymentSection` (a new sibling to `ChildSubscriptionSection` on
the Child Profile, showing Total/Payé/Restant/Statut and a
context-sensitive "Enregistrer un paiement"/"Compléter le paiement"
button, hidden once `PAID`) and `FinancialTransactionsPage` at
`/finance/transactions` (the "Paiements" nav entry retargeted here,
the same carved-out-of-its-placeholder pattern Employees/Settings/
Subscriptions already used) with date-range/type/category filters and
Daily/Weekly/Monthly statistics. The payment receipt PDF
(`pdf_service.rs`) and `computeSubscriptionFinancials`
(`subscription-format.ts`) were both updated — the *only* touches to
existing Subscriptions files this phase made — to read the real
`paid_amount`/`remaining_amount` instead of the Phase-10.4.2 placeholder
that always pretended the full final amount had already been received;
`subtotal`/`discount`/`finalAmount`/`end_date`/`compute_end_date` are
byte-for-byte unchanged. **`cargo test`: 446 passing (411 + 35 new**
across the migration/repository/service test modules). **Both backend
and frontend changes were required and made** — verified via a
file-modification-time scan: zero files under `src/features/parents/`,
`src/features/employees/`, `src/features/classes/`,
`src/features/settings/`, or any pre-existing PDF submodule fall
inside this phase's edit window; `src/features/children/` had exactly
one file touched (`child-detail-page.tsx`, one new section mounted,
the same minimal addition Phase 10.4 already made to this same file
for "Abonnement"). **Stops here** — no Attendance, no Notifications,
no Reports.

**Phase 10.7.1** closes the exact gap Phase 10.7's own spec had scoped
away: "Ajouter un abonnement" itself had no way to record a payment
made at signup, so a full-cash-on-the-spot subscription produced
`paid_amount = 0`/`payment_status = UNPAID` until someone separately
opened "Paiement" afterward. Before writing anything,
`child_subscription_service.rs` and `financial_transaction_service.rs`
were both re-read in full per this phase's own explicit instruction
("review existing... reuse existing logic, do not duplicate payment
logic") — confirming `register_subscription_payment` already owned
every rule needed (overpayment guard, status computation, atomic
`UPDATE`+`INSERT`) and only needed to be *called*, never re-implemented.
Backend: `AssignSubscriptionInput` gained one new field, `paid_now`
(how much is being paid right now, distinct from the unchanged
`amount_paid` — "Total à payer", the historically-locked final amount);
`assign_subscription_to_child`'s signature changed from `&Connection`
to `&mut Connection` (the one necessary mechanical change, since the
reused call needs its own `rusqlite::Transaction`) and now, after
inserting the new row, calls
`financial_transaction_service::register_subscription_payment`
directly whenever `paid_now > 0` — a new, deliberate service-to-service
call (this project's established convention was previously
service-reads-another-repository only; calling a full reusable
*operation*, not just a data read, is the correct way to satisfy "do
not duplicate payment logic" here, and introduces no circular
dependency). No new validation was written: overpayment
(`paid_now` exceeding "Total à payer") is rejected by
`register_subscription_payment`'s own existing check, reached
identically whether the payment happens at assignment time or later
via "Compléter le paiement". Frontend: `AssignSubscriptionDialog` gained
"Montant payé" (pre-filled with "Total à payer", editable down only for
an installment) with a live "Reste à payer"/`PaymentStatusBadge`
preview (a client-side-only preview, never sent as input);
`RenewSubscriptionDialog` inherited this for free (same shared
component). `SubscriptionDetailDialog` gained a "Statut de paiement"
row and a conditional "Compléter le paiement" button (`remaining_amount
> 0`), reusing the *existing*, unmodified `CompletePaymentDialog` — the
same one `ChildPaymentSection` already used — via a new `onPaid` prop
threaded through both of this dialog's existing callers
(`ChildSubscriptionSection`'s already-existing `handleChanged`, and
`SubscriptionRowDetailDialog`'s own subscription re-fetch, for which
`useChildSubscription` gained a `reload()` — its first, mirroring every
other data hook in this project). **Zero new files, backend or
frontend** — every change was additive to already-existing files, and
`financial_transaction_repository.rs`/`_service.rs`/`_commands.rs`
(the ledger/statistics/category logic) were read but not modified at
all. **`cargo test`: 452 passing (446 + 6 new** covering exactly the 4
scenarios this phase's spec named, plus 2 edge cases: a zero
`paid_now` behaves like no payment, and completing a
partially-paid-at-assignment subscription still creates a second,
independent transaction). **Both backend and frontend changes were
required and made** — verified via a file-modification-time scan:
exactly 8 files touched, all within the Subscriptions payment
workflow (`child_subscription_commands.rs`/`_service.rs`, and 6
frontend files under `src/features/subscriptions/`/
`src/features/children/`); zero files under `src/features/parents/`,
`src/features/employees/`, `src/features/classes/`,
`src/features/settings/`, `src/features/finance/`, or any Rust
`financial_*`/PDF file. **Stops here** — no Attendance, no
Notifications, no Reports.

**Phase 10.7.2** adds visibility the Phase 10.7/10.7.1 payment
workflow never had: a subscription's Total/Payé/Restant/Statut
summary existed, but nothing showed the *individual* payments behind
those numbers. Before writing anything,
`financial_transaction_repository.rs`/`_service.rs` and
`child_subscription_service.rs` were re-read in full per this phase's
own explicit instruction, confirming `list_financial_transactions`
already returned everything a payment-history row needs
(date/amount/method/category/source child) except a `source_id`
filter dimension and the `created_by` column — both small, additive
gaps in an already-reusable query, not a reason to write a second one.
Backend: `FinancialTransactionListFilter` gained `source_type`/
`source_id`/`payment_method` (three more optional, AND-combined
conditions in the exact same `list_financial_transactions` SQL — no
new query, no new function); `FinancialTransactionRow` gained
`created_by` (already selected for the plain `FinancialTransaction`
struct, simply never projected into the list row before). No new
migration — every column already existed as of migration 0011.
Frontend: `useSubscriptionPaymentHistory` (in `src/features/subscriptions/hooks/`,
per this phase's own explicit placement) calls the *existing*
`listFinancialTransactions` with `source_type: "CHILD_SUBSCRIPTION"`/
`source_id: <the current subscription's id>`, resolved via the
*existing* `useCurrentChildSubscription` hook rather than threading an
id down as a prop. Two new components in
`src/features/subscriptions/components/` (per this phase's own
explicit file list): `PaymentHistoryTable` (Date/Montant/Méthode/Type
— "Type" reuses each transaction's own auto-generated `notes`, e.g.
"Paiement complet de l'abonnement enfant", rather than inventing a new
stored "payment type" concept; a row click opens a detail dialog using
fields already present on the same fetched row, no second fetch) and
`PaymentHistoryCard` (date-range presets — Aujourd'hui/Cette
semaine/Ce mois, the same window definitions `FinancialStatistics`
already established — plus a payment-method `Select`, both applied
server-side). Mounted as a new sibling to `ChildPaymentSection` on the
Child Profile. **Zero new backend files, zero new database migration,
zero new commands** — every backend change was additive to the exact
3 files Phase 10.7 already created. **`cargo test`: 455 passing (452 +
3 new**, covering all 3 requested test scenarios: a full payment shows
one history row, a two-installment payment shows two, and a child with
an old and a new subscription only ever shows the *selected*
subscription's own payments — verified twice, once against the
repository directly and once through the service, both inserting a
second, decoy subscription+payment for the same child to prove no
cross-subscription leakage). **Both backend and frontend changes were
required and made** — verified via a file-modification-time scan:
exactly 7 files touched (3 Rust, additive only; 4 TypeScript — 2 new
components, 1 new hook, 1 wiring line in `child-detail-page.tsx`, plus
`finance/types/finance.ts`'s own additive fields); zero files under
`src/features/parents/`, `src/features/employees/`,
`src/features/classes/`, `src/features/settings/`, and zero new/
modified files under any command module. A known, accepted limitation
carried over from this project's existing per-component-independent
-fetch pattern (already present between `ChildSubscriptionSection` and
`ChildPaymentSection` since Phase 10.7): registering a payment
elsewhere on the page does not live-refresh `PaymentHistoryCard`'s own
already-rendered list until the page is next loaded/reloaded — no new
cross-component state-sync mechanism was introduced to fix this,
since none has ever existed in this codebase and this phase's own
scope did not ask for one. **Stops here** — no Attendance, no
Notifications, no Reports.

## Completed Features

Verified directly in code (not inferred from `CLAUDE.md` alone):

- **UI shell & navigation** (Step 2): sidebar/header layout, French UI
  text, light/dark/system theme (`localStorage` key
  `creche-manager-theme`), full `navItems` list in
  `src/config/navigation.ts`.
- **SQLite foundation** (Step 3): `rusqlite` (bundled), WAL mode, foreign
  keys on, app-local data directory storage, 3 applied migrations
  (`0001_create_children`, `0002_add_child_contact_medical_fields`,
  `0003_add_child_medical_certificate_fields`).
- **Children backend** (Step 4A): full `commands → services →
  repositories → database` layering for the `children` entity only
  (`child_commands.rs`, `child_service.rs`, `child_repository.rs`,
  `models/child.rs`). Includes unit tests in `child_service.rs`.
- **Children frontend data layer** (Step 4B): centralized
  `children-api.ts`, server-side pagination/search/sort/filter via
  TanStack Table in manual mode.
- **Children forms** (Step 4C / 4C.1): shared `ChildForm` (React Hook Form
  + Zod) for create and edit, French Day/Month/Year date picker, photo
  import with server-side resize/re-encode (max 600px, JPEG ~80–85%),
  sensitive fields (`allergies`, `medical_notes`) isolated to a dedicated
  "Informations médicales" section.
- **Row actions & read-only profile** (Step 5): `Eye`/`Pencil` icon
  convention, `ChildDetailPage`, immutable `registration_number`/`id`/
  `created_at` through Edit.
- **Medical certificate PDFs** (Step 6): file-based storage (never a
  BLOB), extension **and** `%PDF-` signature validation, 10 MB cap,
  child-scoped import/open/save-as commands.
- **Documents section on Child Profile** (Step 7 → superseded by Step 8):
  the fixed five-row "Documents et informations" table exists, but its
  attestation/card rows no longer show a static React preview — they now
  trigger real PDF generation (see Phase 8 below).
- **Real PDF generation** (Step 8.1): `printpdf` + `barcoders` dependencies;
  `pdf_service::generate_attestation_pdf` / `generate_child_card_pdf`;
  registration-number barcode and crèche logo rendered onto the PDFs;
  `open_child_attestation`, `open_child_card`, `save_attestation_as`,
  `save_child_card_as` commands, all child-scoped and registered in
  `lib.rs`; frontend buttons in `ChildDocumentsTable` call all of them.
- **Dashboard real data** (Step 8.2.1): new `DashboardStats` model
  (`src-tauri/src/models/dashboard.rs`), `get_dashboard_stats` service
  function reusing the existing `count_all_children`/`count_active_children`
  wrappers plus a new `count_new_registrations_this_month` (repository +
  service), exposed via a new `get_dashboard_stats` command
  (`dashboard_commands.rs`), consumed by a new
  `src/features/dashboard/` (types/api/hook) and rendered in
  `dashboard-page.tsx` with loading/error states via the existing
  `Skeleton`/`ErrorState` components. "Groupes" stays a documented,
  hardcoded placeholder (no Groups table exists).
- **Dashboard professional enhancement** (Step 8.2.2): a **"Dernières
  inscriptions"** table (name, French-formatted enrollment date,
  registration number, a "Voir" link to the child's profile) and a real
  **"Activité récente"** feed both replacing the old empty placeholder,
  both fed by one shared fetch — the 5 most recently enrolled `ACTIVE`
  children via the existing `list_children` command (reused as-is,
  `sort_by=enrollment_date`, zero backend changes needed since that sort
  field was already whitelisted). New hook:
  `src/features/dashboard/hooks/use-recent-registrations.ts`. Matching
  loading (`Skeleton`), empty (`EmptyState`), and error (`ErrorState`,
  with retry) states for both sections, consistent with the rest of the
  app.
- **Parents database foundation** (Step 9.1): migration 0004 creates
  `parents` (id, first_name, last_name, phone, secondary_phone, email,
  address, profession, created_at, updated_at — English column names per
  rule 5, confirmed with the user over the request's original French
  field names), `parent_documents` (parent_id → parents.id, ON DELETE
  CASCADE; file-based, `file_path` only, no BLOBs — rule 33/57/67
  convention), and `child_parents` (child_id → children.id, parent_id →
  parents.id, both ON DELETE CASCADE; `relation` free-text, deliberately
  no CHECK constraint since "Father"/"Mother"/"Guardian" were given as
  examples, not a closed list; `UNIQUE(child_id, parent_id, relation)`).
  Indexed on `last_name` and both join tables' foreign-key columns,
  mirroring the `children` table's own indexing pattern. **No Rust model,
  repository, service, or command was created** — matching the actual
  precedent set by the Children module, where models were introduced
  together with the repository/service layer (Step 4A), not during the
  database-only step (Step 3).
- **Parents models foundation** (Step 9.2): `Parent`
  (`src-tauri/src/models/parent.rs`), `ParentDocument`
  (`parent_document.rs`), and `ChildParent` (`child_parent.rs`) — plain
  data structs mirroring the Step 9.1 tables field-for-field, same
  `#[derive(Debug, Clone, Serialize, Deserialize)]` and `Option<String>`
  -for-nullable-column pattern as `Child` in `models/child.rs`,
  `created_at`/`updated_at` as `String` with the same "RFC3339 UTC
  timestamp" doc comment. `ChildParent.relation` stays plain `String`
  (not a `Gender`/`ChildStatus`-style Rust enum with `ToSql`/`FromSql`
  impls) — deliberately, since the Step 9.1 migration already decided not
  to lock `relation` down at the database level. Each struct is marked
  `#[allow(dead_code)]` since nothing constructs one yet (no repository
  exists), the same way `count_all_children`/`count_active_children`
  were marked before Step 8.2.1 wired them up.
- **Parent repository foundation** (Step 9.3.1):
  `src-tauri/src/repositories/parent_repository.rs` — `create_parent`,
  `get_parent_by_id`, `update_parent`, `delete_parent`, `list_parents`
  (search + pagination + `ALLOWED_SORT_COLUMNS` whitelist), all built
  against the `parents` table only, matching
  `child_repository.rs`'s exact style (same `SELECT_COLUMNS` constant,
  same row-mapping function shape, same `NewX`/`UpdatedX`/`XListFilter`
  struct naming). `delete_parent` is a genuine hard `DELETE` — a
  deliberate, documented departure from rule 38 ("archived, not hard
  deleted"), because `parents` has no status/lifecycle column (that was
  already decided in Step 9.1); relies on `ON DELETE CASCADE`
  (`parent_documents.parent_id`, `child_parents.parent_id`, both from
  migration 0004) rather than manually pre-deleting dependent rows. The
  whole file is `#![allow(dead_code)]` — nothing outside its own 12 tests
  calls it yet.
- **Parent documents repository foundation** (Step 9.3.2):
  `src-tauri/src/repositories/parent_document_repository.rs` —
  `create_parent_document`, `get_document_by_id`, `get_parent_documents`,
  `delete_parent_document`, all built against the `parent_documents`
  table only, matching `parent_repository.rs`'s style (`NewParentDocument`
  struct, same `SELECT_COLUMNS`/row-mapper shape). `get_parent_documents`
  is deliberately unpaginated (unlike `list_children`/`list_parents`) —
  the number of documents attached to one parent is inherently small, so
  `LIMIT`/`OFFSET` machinery would be unused complexity. `delete_parent_document`
  only removes the database row, never the file at `file_path` — actual
  file cleanup is left for a future `parent_document_service` to own
  (repositories stay SQL-only). The whole file is `#![allow(dead_code)]`,
  same as `parent_repository.rs`.
- **Child-parent relationship repository foundation** (Step 9.3.3):
  `src-tauri/src/repositories/child_parent_repository.rs` —
  `add_parent_to_child`, `get_child_parents`, `get_parent_children`,
  `remove_parent_from_child`, all built against the `child_parents` table
  only, matching the other two Parents-module repositories' style
  (`NewChildParent` struct, same `SELECT_COLUMNS`/row-mapper shape,
  unpaginated list functions like `parent_document_repository`'s).
  `add_parent_to_child` never bypasses the `UNIQUE(child_id, parent_id,
  relation)` constraint — a duplicate triple surfaces as a plain
  `rusqlite::Error`, left for a future service to translate.
  `remove_parent_from_child` deletes by the link's own `id` only (not by
  `child_id`/`parent_id`), matching `delete_parent`/`delete_parent_document`'s
  delete-by-primary-key convention; it is structurally incapable of
  touching `children`/`parents`/`parent_documents` since this table's
  foreign keys only cascade *into* it, never out of it — verified with a
  dedicated test. **This completes repository coverage for all three
  Parents-module tables.** The whole file is `#![allow(dead_code)]`, same
  as the other two.
- **Parent service foundation** (Step 9.4.1):
  `src-tauri/src/services/parent_service.rs` — `create_parent`,
  `get_parent_by_id`, `update_parent`, `delete_parent`, `list_parents`,
  matching `child_service.rs`'s exact validation/error-handling style
  (required-field checks, a `ValidatedParentFields` struct mirroring
  `ValidatedChildFields`, `AppError::NotFound` for an unknown id,
  `AppError::Validation` for bad input). `phone`/`secondary_phone` reuse
  the same character-set/length rules as `children.primary_phone`
  (required here, unlike children's optional one).  `email`/`address`/
  `profession` get the same free-text-with-a-length-cap treatment already
  used for `allergies`/`medical_notes` — deliberately **no** new
  email-format validation was added, since no such pattern exists
  anywhere in this codebase to reuse (rule against inventing new
  patterns). Several small validation helpers
  (`require_non_empty`/`normalize_optional`/`validate_max_length`/
  `validate_phone`) are duplicated from `child_service.rs` rather than
  imported, since they're private there and that file was off-limits to
  modify this step — same documented tradeoff already made for
  `escape_like` in the repository layer. `resolve_sort_direction`, by
  contrast, *is* reused directly from `child_repository.rs` (already
  `pub(crate)` and entity-agnostic). `delete_parent` adds no new delete
  behavior — it only translates the repository's existing `bool` result
  into the project's usual `NotFound` convention. The whole file is
  `#![allow(dead_code)]` — no command exists yet to call it.
- **Parent document service foundation** (Step 9.4.2):
  `src-tauri/src/services/parent_document_service.rs` —
  `create_parent_document`, `get_parent_documents`, `get_document_by_id`,
  `delete_parent_document`, built on `parent_document_repository.rs`.
  `document_type`/`file_path` get the same required
  -field-plus-length-cap treatment as `parent_service.rs`'s free-text
  fields (`MAX_DOCUMENT_TYPE_LENGTH = 100`, `MAX_FILE_PATH_LENGTH = 500`)
  — no path-shape/traversal validation was added, since this step's
  `file_path` is accepted as already-resolved data (mirroring how
  `photo_path`/`medical_certificate_path` are treated once past the
  service boundary elsewhere in this project), not a user-picked source
  path needing that kind of check. `parent_id` is not pre-checked for
  existence: an unknown one is rejected by the existing
  `parent_documents.parent_id` foreign key at the database level and
  surfaces as `AppError::Database`, the same way a duplicate
  `registration_number` is handled in `child_service::create_child` — no
  new referential-integrity pattern was invented. **One deliberate,
  spec-driven difference from `parent_service.rs`**:
  `get_document_by_id` returns `Ok(None)` for an unknown id rather than
  `AppError::NotFound` — this step's own instructions explicitly said
  "ParentDocument **or None**," unlike the previous step's
  `get_parent_by_id` spec (which just said "according to project
  convention" and was built as NotFound-raising); `delete_parent_document`
  still uses the NotFound-translating convention, since nothing in its
  spec suggested otherwise. No file-system deletion logic was added, as
  explicitly instructed — the repository already only removes the
  database row. The whole file is `#![allow(dead_code)]` — no command
  exists yet to call it.
- **Child-parent relationship service foundation** (Step 9.4.3):
  `src-tauri/src/services/child_parent_service.rs` —
  `add_parent_to_child`, `get_child_parents`, `get_parent_children`,
  `remove_parent_from_child`, built on `child_parent_repository.rs`.
  `relation` gets the same required-field-plus-length-cap treatment as
  `document_type` in `parent_document_service.rs`
  (`MAX_RELATION_LENGTH = 50`) rather than a closed enum — consistent
  with the repository's own Step 9.3.3 decision to leave it as
  unconstrained `TEXT`, not a stricter check the schema doesn't back.
  Neither `child_id` nor `parent_id` is pre-checked for existence, and
  the `UNIQUE(child_id, parent_id, relation)` constraint is left to
  surface as `AppError::Database` — the same unchecked-foreign-key
  precedent `parent_document_service.rs` established one step earlier.
  `remove_parent_from_child` adds no new delete behavior (translates the
  repository's `bool` into `NotFound`, like its two siblings) and is
  structurally incapable of deleting the child, the parent, or the
  parent's documents — verified again here at the service layer (on top
  of the repository's own Step 9.3.3 test) with a dedicated test. **This
  completes service coverage for all three Parents-module entities.**
  The whole file is `#![allow(dead_code)]` — no command exists yet to
  call it.
- **Parent commands foundation** (Step 9.5.1):
  `src-tauri/src/commands/parent_commands.rs` —
  `create_parent_command`, `get_parent_by_id_command`,
  `list_parents_command`, `update_parent_command`,
  `delete_parent_command`, each a thin `lock_connection` +
  `parent_service::*` call, matching `child_commands.rs`'s exact shape.
  Reuses `child_commands::lock_connection` directly rather than
  duplicating it — that function's own doc comment already says it's
  `pub(crate)` specifically so other command modules can share it (every
  other command module already does: `photo_`, `certificate_`, `pdf_`,
  `dashboard_commands.rs`), so this is the established pattern, not a
  new one. Function names carry an explicit `_command` suffix — a
  deliberate difference from `child_commands.rs`'s plain names
  (`create_child`, not `create_child_command`), because this step's own
  spec named all 5 functions with that suffix explicitly; the Tauri
  command name the frontend will eventually `invoke()` is therefore
  `create_parent_command` etc., not `create_parent`. Registered in
  `lib.rs`'s `invoke_handler!`, right after
  `commands::dashboard_commands::get_dashboard_stats`. **Parent entity
  only** — `ParentDocument`/`ChildParent` have no commands yet. Unlike
  every repository/service before it, this file needed no
  `#![allow(dead_code)]`: registering the commands in `lib.rs` makes them
  "used."
- **Parent document commands foundation** (Step 9.5.2):
  `src-tauri/src/commands/parent_document_commands.rs` —
  `create_parent_document_command`, `get_parent_documents_command`,
  `get_parent_document_by_id_command`, `delete_parent_document_command`,
  each a thin `lock_connection` + `parent_document_service::*` call,
  matching `parent_commands.rs`'s exact shape (including reusing
  `child_commands::lock_connection` directly rather than duplicating it
  again). `get_parent_document_by_id_command` returns
  `Result<Option<ParentDocument>, AppError>` — a direct pass-through of
  `parent_document_service::get_document_by_id`'s own `Option`-returning
  contract (see Step 9.4.2's note on why that one deliberately doesn't
  raise `NotFound`), so this command inherits that same behavior rather
  than introducing a new translation at the command layer.
  `delete_parent_document_command` deletes the database row only — no
  filesystem access of any kind happens in this file, consistent with
  the service beneath it. Registered in `lib.rs`'s `invoke_handler!`,
  right after the 5 `parent_commands.rs` entries. **`ParentDocument`
  entity only** — `ChildParent` still has no commands. Needed no
  `#![allow(dead_code)]`, same as `parent_commands.rs`.
- **Child-parent relationship commands foundation** (Step 9.5.3):
  `src-tauri/src/commands/child_parent_commands.rs` —
  `add_parent_to_child_command`, `get_child_parents_command`,
  `get_parent_children_command`, `remove_parent_from_child_command`,
  each a thin `lock_connection` + `child_parent_service::*` call,
  matching the other two Parents-module command files' shape (same
  `child_commands::lock_connection` reuse). `remove_parent_from_child_command`
  adds nothing beyond that thin call — the guarantee that it can never
  delete the child, the parent, or the parent's documents is structural,
  already established two layers down at the repository (Step 9.3.3) and
  re-verified at the service layer (Step 9.4.3); this command doesn't
  re-verify it a third time, since there's no new code path here that
  could break it. Registered in `lib.rs`'s `invoke_handler!`, right after
  the 4 `parent_document_commands.rs` entries. **This completes command
  coverage for all three Parents-module entities.** Needed no
  `#![allow(dead_code)]`, same as its two siblings.
- **Parents frontend API foundation** (Step 9.6.1):
  `src/features/parents/types/parent.ts` (`Parent`, `PagedResult<T>`,
  `ParentSortField`, `SortDirection`, `ParentsListParams`,
  `ParentApiError`, `CreateParentInput`, `UpdateParentInput` — mirroring
  `types/child.ts`'s exact shape and snake_case-on-purpose convention)
  and `src/features/parents/api/parents-api.ts` (`createParent`,
  `getParentById`, `listParents`, `updateParent`, `deleteParent`, each a
  thin `invoke()` call, mirroring `children-api.ts`). Multi-word Rust
  parameters use the same camelCase JS argument convention already
  established (`get_parent_by_id_command`'s `parent_id: i64` is called as
  `{ parentId: id }`, verified against the existing `child_id`/`source_path`
  → `{ childId, sourcePath }` precedent in `import_child_photo`). No
  cross-feature import from `features/children`: `SortDirection` is
  redefined locally (a 1-line type alias) rather than imported, keeping
  `features/parents` self-contained the way `features/children` already
  is. **API/types only** — no hook, component, page, route, or sidebar
  entry was created; nothing in the running app can reach this code yet.
- **Parents frontend hooks foundation** (Step 9.6.2):
  `src/features/parents/hooks/{use-parents,use-parent,use-create-parent,
  use-update-parent,use-delete-parent}.ts`. This project has no React
  Query (or any data-fetching library) anywhere — every hook is
  hand-rolled with `useState`/`useEffect`/`useRef` and a race-safe
  `requestId` guard, so these 5 follow that exact same shape rather than
  introducing one. `useParents` mirrors `useChildrenList` field-for-field;
  `useParent` mirrors `useChild`'s race-safe/`NotFound`-aware pattern,
  plus a deliberate addition this step's own spec asked for that no
  Children hook has a precedent for: passing `id: null` skips the fetch
  entirely ("enabled only when id exists"). The three mutation hooks
  (`useCreateParent`/`useUpdateParent`/`useDeleteParent`) are a genuinely
  new shape for this project — Children has no mutation-hook precedent at
  all; its forms call `children-api.ts` directly with local `submitting`
  state (rule 53) — so these were designed fresh but conservatively: each
  exposes `{ <action>, loading, error, success }`, re-throws the caught
  error after capturing it (so a caller can still `await`/`catch`
  directly), and contains zero navigation/toast/UI logic, keeping them
  reusable by whatever future form calls them. Every hook duplicates a
  small local `toErrorMessage` function rather than sharing one from a
  new `lib/` file — matching this same project's own precedent from
  `use-dashboard-stats.ts`/`use-recent-registrations.ts` (Steps 8.2.1/
  8.2.2), which made the identical choice for the same reason. **Hooks
  only** — no component, page, route, or sidebar entry was created;
  nothing in the running app calls these yet.
- **Parents page UI foundation** (Step 9.6.3):
  `src/features/parents/pages/parents-page.tsx` +
  `components/{parents-table,parents-toolbar,parents-pagination}.tsx`,
  wired into `App.tsx` at the already-existing `/parents` route (swapping
  out `PlaceholderPage`, not adding a new route). Mirrors `ChildrenPage`'s
  exact structure: search (debounced) + sortable/paginated table +
  loading skeleton + error state (with retry) + two distinct empty
  states (no results vs. no parents at all), all driven by `useParents`.
  Table columns: Prénom, Nom, Téléphone, Email, Profession, Actions —
  exactly the 6 requested, with `email`/`profession` falling back to
  "—" when null, matching `group_name`'s null-handling in
  `ChildrenTable`.
  **One necessary UI decision this step's own constraints forced**: row
  actions ("Voir"/"Modifier") are rendered but `disabled`, each wrapped
  in a `Tooltip` ("Fiche parent à venir" / "Modification à venir") — the
  exact same disabled-button-plus-tooltip pattern already used for the
  father/mother placeholder rows in `ChildDocumentsTable` (rule 74),
  rather than a new one. This was necessary because no `/parents/:id`
  profile or edit route exists yet (both explicitly out of scope this
  step) — real, enabled buttons would have had nowhere to navigate to.
  For the same reason, there is no "Ajouter un parent" button in the
  page header (unlike `ChildrenPage`'s "Ajouter un enfant"): no
  create-parent route exists yet either.
  Two small pieces are deliberately duplicated rather than imported from
  the Children feature: `ParentsPagination` (from `ChildrenPagination`)
  and `use-debounced-value.ts` — both fully generic with zero
  children-specific logic, but kept local to `features/parents` for the
  same self-containment reasoning already applied to `SortDirection` in
  Step 9.6.1.
  `App.tsx` gained one new import, one explicit `<Route path="/parents">`
  (mirroring how `/children` is already carved out of the generic
  `navItems` loop), and one added condition in that loop's filter —
  the minimal change required to fulfill this step's literal objective
  ("replace the Parents placeholder page"), not a new route. This is the
  **first point the Parents module is visible and usable (read-only) in
  the running app.**
- **Add Parent form foundation** (Step 9.6.4):
  `src/features/parents/schemas/parent-schema.ts` (Zod, mirroring
  `child-schema.ts`'s style — frontend-only fast checks, backend stays
  authoritative per rule 49), `components/parent-form.tsx` (React Hook
  Form + Zod, same architecture as `ChildForm`, deliberately built so a
  future Edit page can reuse it unchanged per rule 50), and
  `pages/new-parent-page.tsx` (mirrors `NewChildPage`: uses
  `useCreateParent` — never calls `parents-api.ts` directly — then
  toasts success/error and navigates back to `/parents` so `useParents`
  re-fetches for real, rather than splicing the new row into local state
  by hand, per rule 54). `ParentsPage` gained a working "+ Ajouter un
  parent" header button (`Link` to `/parents/new`), matching
  `ChildrenPage`'s exact header layout — this replaces the deliberate
  omission documented in Step 9.6.3.
  Phone validation (`phone` required, `secondary_phone` optional) reuses
  the exact backend character-set rule already established
  (`parent_service::validate_phone`'s digits/`+`/`-`/`(`/`)`/space
  whitelist) — no email-format check was added, since
  `parent_service.rs` itself has none (Step 9.4.1's own documented
  choice); the frontend does not invent a stricter rule than the
  backend. No `<Entity>-form-mapper.ts` equivalent was needed:
  `ParentFormValues` and `CreateParentInput` are already identical in
  shape (unlike `Child`, `Parent` has no dates/photo/certificate needing
  transformation), so form values are passed straight through.
  `App.tsx` gained one more import and one more explicit `<Route
  path="/parents/new">`, mirroring `/children/new` exactly; no
  `navItems` filter change was needed since sub-routes were never part
  of that list to begin with. **Create only** — no Edit page, no Parent
  Profile page, no documents UI, no child-parent linking UI. A parent
  can now genuinely be added and immediately appears in the list.
- **Parent detail page foundation** (Step 9.6.5):
  `pages/parent-detail-page.tsx` + `components/parent-detail-card.tsx`,
  wired to a new `/parents/:id` route. Mirrors `ChildDetailPage`'s exact
  structure: a `DetailPageSkeleton`, `notFound`/`error`/loaded branches
  driven by `useParent` (Step 9.6.2), and a `DetailField` helper
  (duplicated, not imported — private/unexported in
  `child-detail-page.tsx`, and the Children feature stays off-limits).
  Unlike `ChildDetailPage`, which inlines every section directly in the
  page, the 7 requested fields (Prénom, Nom, Téléphone, Téléphone
  secondaire, Email, Profession, Adresse) were extracted into a separate
  `ParentDetailCard` component, per this step's own explicit file scope
  — `email`/`secondary_phone`/`profession`/`address` fall back to "—"
  when null, matching `ParentsTable`'s existing null-handling. No
  avatar/photo hook exists here (unlike `ChildDetailPage`'s
  `useChildPhotoPreview`) — `Parent` has no `photo_path` field at all,
  so the header always shows the generic `User` icon fallback.
  The "Documents" section is a **placeholder only**, exactly as
  instructed: a fixed `Card` + `EmptyState`, not backed by any fetch —
  `ParentDocument` has full backend coverage (Steps 9.3.2/9.4.2/9.5.2)
  but still no frontend API/hooks, so this renders honest "not built
  yet" content rather than a fake or empty-looking real list.
  `ParentsTable`'s "Voir" button is now a real `Link` to
  `/parents/${parent.id}`, matching `ChildRowActions`'s exact pattern;
  "Modifier" is unchanged — still disabled with a tooltip, since no
  `/parents/:id/edit` route exists yet. `App.tsx` gained one import and
  one `<Route path="/parents/:id">`, placed after `/parents/new`
  (mirroring `/children/:id`'s position after `/children/new`).
  **View only** — no Edit page, no document upload, no child-parent
  linking UI.
- **Parent documents upload during Parent creation** (Step 9.6.6):
  the Parents module's `ParentDocument` frontend foundation —
  `types/parent-document.ts`, `api/parent-documents-api.ts`
  (`createParentDocument`, `getParentDocuments`, `getParentDocumentById`,
  `deleteParentDocument`, `selectParentDocumentFile`), and two hooks
  (`useCreateParentDocument`, `useParentDocuments`) — plus a working
  "Documents" section in `ParentForm` (two picker fields: "Pièce
  d'identité", "Autorisation") wired into `NewParentPage`'s creation
  flow. Read `NewChildPage`/`ChildForm`/`ChildCertificateField` in full
  first, then mirrored the exact "create the parent, then upload each
  selected document as an independent second step" pattern (one
  document failing never blocks the other or rolls back the parent),
  including the identical optional-attachment convention (neither
  document is required to submit, same as `ChildForm`'s photo/
  certificate).
  **A real, disclosed limitation, not a silent gap**: unlike
  `certificate_service.rs` (which copies a picked file into
  `<app-local-data-dir>/documents/children/<id>/`),
  `parent_document_service::create_parent_document` has no file-copy
  step at all — it stores whatever `file_path` string it's given
  as-is, exactly as designed back in Steps 9.3.2/9.4.2. Since this step
  explicitly forbade touching `src-tauri/`/repositories/services/
  commands, the frontend sends the raw, absolute path the native file
  picker returned — meaning a stored parent document currently points
  at wherever the *original* file happened to be on the user's disk,
  not a copy the app manages. If the user later moves, renames, or
  deletes that original file, the reference breaks. This is flagged as
  new Known Issue #6 below, not fixed here (fixing it would mean adding
  real file-copy logic to `parent_document_service.rs`, which was
  off-limits this step).
  `useParentDocuments` is built but was not yet consumed anywhere at the
  time — `ParentDetailPage`'s "Documents" section (Step 9.6.5) stayed a
  static placeholder, since wiring it up was explicitly out of scope
  ("do not implement Parent profile" this step). Wired up one step later
  (Step 9.6.7, below). File selection is restricted to PDF
  (`selectParentDocumentFile`, mirroring `selectPdfFile`'s
  certificate-style filter — the closest existing single-document-per
  -entity analogue in this app), not the broader image-picker pattern
  `selectPhotoFile` uses. **Create-flow upload only** — no Parent
  Profile changes, no Parent Edit, no child-parent linking UI.
- **Parent detail page documents display** (Step 9.6.7):
  `ParentDetailPage`'s "Documents" section is real now — a fixed
  two-row layout ("Pièce d'identité", "Autorisation", matching
  `ChildDocumentsTable`'s fixed-row convention, rule 73) driven by
  `useParentDocuments(parentId)`, with the row showing the document's
  file name plus a "Voir PDF" button when one exists, or the literal
  text "Aucun document ajouté" (the exact wording a same-titled
  follow-up request specified explicitly, one day after this step first
  shipped with the more generic "Non ajouté"; corrected as a one-line
  label change, not a re-implementation) when that document type hasn't
  been uploaded — no button rendered in that case.
  At the time this step shipped, opening a document called
  `openParentDocument(filePath)` directly on the frontend (bypassing the
  command layer — Known Issue #7); **fixed one step later, see Step
  9.6.8 below.** `ParentsTable`'s "Voir" button needed no change — it
  was already a real link to `/parents/:id` as of Step 9.6.5.
  **Documents display only** — no Edit page, no document
  deletion/replacement UI, no child-parent linking UI.
- **Parent document storage and PDF opening fix** (Step 9.6.8): fixes
  Known Issues #6 and #7 together, closing the gap Step 9.6.6/9.6.7 left
  open once `src-tauri/` was back in scope. Read `certificate_service.rs`
  in full first, then mirrored its exact pattern for parent documents.
  `parent_document_service::create_parent_document`
  (`src-tauri/src/services/parent_document_service.rs`) gained a
  `documents_root: &Path` parameter and now: validates the source file
  exists, `fs::create_dir_all`s
  `<documents_root>/documents/parents/<parent_id>/`, `fs::copy`s the
  file there as `<document_type>.<original extension>` (extension
  -preserving, not PDF-only, in case a future document type is an
  image), and stores a path *relative* to `documents_root` — never the
  original absolute picked path. `CreateParentDocumentInput.file_path`
  was renamed to `source_path` throughout (backend struct, frontend
  `CreateParentDocumentInput` type, both `new-parent-page.tsx` call
  sites) to make explicit that it is a *source*, not the final stored
  path — the same naming `certificate_service::import_child_medical_certificate`
  already used. A new `resolve_parent_document_path` (mirrors
  `resolve_child_certificate_path`) backs a new
  `open_parent_document_command` (`parent_document_commands.rs`,
  registered in `lib.rs`) that resolves a document's absolute path from
  SQLite by `document_id` alone and opens it via
  `tauri-plugin-opener`'s server-side `OpenerExt`, exactly like
  `open_child_medical_certificate`. `parent-documents-api.ts`'s
  `openParentDocument` now takes a `documentId` and calls that command
  instead of the frontend `openPath()` plugin directly (which is no
  longer imported there at all); `parent-detail-page.tsx`'s
  `handleOpenDocument` now passes `document.id` instead of
  `document.file_path`. A missing file on disk (deleted/moved after
  being recorded) now surfaces as a clean `AppError::NotFound` —> "the
  document file could not be found" — instead of a raw plugin failure,
  satisfying "missing files show a clear error."
  **Backward compatible by construction, not by migration**: a document
  row saved *before* this fix has an absolute `file_path`; `resolve_parent_document_path`
  joins it onto `documents_root` with `PathBuf::join`, whose documented
  behavior is to return the second (absolute) path unchanged when it is
  absolute — so pre-existing rows keep opening correctly with zero
  schema change or backfill, as long as their original source file
  hasn't since moved. Six new backend tests cover this exact case
  (`resolve_parent_document_path_returns_the_absolute_path_unchanged_for_a_legacy_absolute_file_path`)
  alongside the new copy-into-storage/missing-source-file/distinct-file
  -per-document-type behavior. `cargo test`: 157 passing (151 + 6 new).
  **Storage/opening fix only** — no Edit page, no document
  deletion/replacement UI, no child-parent linking UI, Children/Dashboard/
  PDF generation untouched.
- **Create parent from Child context with auto-link** (Step 9.7.1): the
  first `ChildParent` frontend built on top of the backend's Steps
  9.3.3/9.4.3/9.5.3 layer. Four new files, all in `src/features/parents/`
  (mirroring where `parent_document_*` frontend already lives, for the
  same reason — this is Parents-module domain even though its first
  consumer sits in the Children feature): `types/child-parent.ts`
  (`ChildParent`, `AddParentToChildInput`, a narrow `ParentRelation =
  "Father" | "Mother"` union scoped to this flow only — `relation` stays
  plain `string` on `ChildParent` itself, the database column is
  unconstrained `TEXT`); `api/child-parents-api.ts` (wraps the full
  `child_parent_commands.rs` surface — `addParentToChild`,
  `getChildParents`, `getParentChildren`, `removeParentFromChild` — even
  though only the first two are consumed yet, same convention
  `parent-documents-api.ts` already set); `hooks/use-add-parent-to-child.ts`
  (mutation, same shape as `useCreateParentDocument`); `hooks/use-child-parents.ts`
  (race-safe list fetch, same shape as `useParentDocuments`).
  `child-documents-table.tsx` (Children feature) does one cross-feature
  type-only import (`ChildParent` from `@/features/parents/types/child-parent`)
  and gained two new required props (`childParents`, `childParentsLoading`),
  supplied by `child-detail-page.tsx` via the new `useChildParents(childId)`
  — the first cross-feature import in this codebase, justified the same
  way `parent_document_*` living under `parents/` already was: one
  feature owns the relationship's read/write API, another is a
  consumer. `new-parent-page.tsx` reads `?childId=`/`?relation=` via
  `useSearchParams`; when present, the page's title/subtitle/back-button
  text adapt ("Ajouter le père"/"Ajouter la mère", "Retour à la fiche de
  l'enfant") and, after `createParent` (and any optional document
  uploads) succeed, `useAddParentToChild` links the two — failure there
  is non-blocking (a `toast.warning`, same pattern as a failed document
  upload) since the parent already exists and is not rolled back.
  **Frontend only** — no `src-tauri/` file was touched; `cargo test`
  stayed at 157 (unchanged from Step 9.6.8), confirming this. **Create
  -and-link only** — no Edit page, no removing a link, no linking an
  *existing* parent (the flow only ever creates a new one), no
  child-parent linking UI beyond these two buttons.
- **Associate existing parent with child** (Step 9.7.2): closes the "no
  linking an *existing* parent" gap Step 9.7.1 left open, without
  touching `src-tauri/` or duplicating any API/hook logic. Two new
  components in `src/features/parents/components/` (same
  domain-ownership reasoning as Step 9.7.1's four new files):
  `parent-selector.tsx` (`ParentSelector`) — a reusable "pick an
  existing Parent" component: `ParentsToolbar` search +
  `ParentsPagination`-paginated table reusing `useParents`/
  `useDebouncedValue` completely unchanged, columns Nom/Prénom/
  Téléphone/Email/Profession/Action (this table's own JSX, not
  `ParentsTable`, since the column order/action differ — no
  API/data-fetching logic duplicated, only presentation), an
  "Associer" button per row (per-row loading state via a single
  `associatingId`, mirroring `ChildDocumentsTable`'s own
  `pendingAction` convention) that calls the *existing*
  `useAddParentToChild` (Step 9.7.1, untouched) with `{ child_id,
  parent_id: parent.id, relation }` — this only ever inserts a
  `child_parents` row; it never calls `createParent`/`updateParent`, so
  a `Parent` record can never be duplicated or modified by this flow.
  Loading state (a handful of `Skeleton` bars) and empty state
  (`EmptyState`, "Aucun résultat" when filtered vs. "Aucun parent
  enregistré" otherwise) both present, matching `ParentsPage`'s own
  branching. `add-parent-dialog.tsx` (`AddParentDialog`) — wraps the
  existing `Dialog`/`DialogContent`/`DialogTrigger` shadcn primitives
  (their first consumer anywhere in this app) around a small two-mode
  state machine: "choice" (two buttons — "Créer un nouveau père"/"Créer
  une nouvelle mère", a plain `Link` to `NewParentPage` with
  `?childId=&relation=`, i.e. Step 9.7.1's flow, completely unchanged;
  and "Associer un père existant"/"Associer une mère existante", which
  switches the dialog to "select" mode) and "select" (renders
  `ParentSelector`, plus a "Retour" button back to "choice"). Resets to
  "choice" whenever the dialog closes. `child-documents-table.tsx`'s
  `ParentRelationAction` no longer renders a plain `Link`-based
  "Ajouter" button for the unlinked case — it renders `AddParentDialog`
  instead (this file's first *value* cross-feature import, extending
  Step 9.7.1's type-only one) and gained one new required prop,
  `onChildParentsChanged`, threaded from `child-detail-page.tsx`'s
  `useChildParents(childId).reload` so a successful association
  refreshes the row immediately — no navigation, no full-page remount,
  unlike the "create new" path. **Frontend only** — no `src-tauri/`
  file was touched; `cargo test` stayed at 157 (unchanged from Step
  9.7.1), confirming this — verified both by re-reading every edit and
  by a file-modification-time scan. **Associate-and-link only** — no
  Edit page, no removing a link, no inline display of the associated
  parent's name/details beyond the existing "Voir" link.
- **Parent relationship management** (Step 9.7.3): closes the
  "removing a link" gap Step 9.7.2 left open, plus adds a replace
  action. One new hook, `src/features/parents/hooks/use-remove-parent-from-child.ts`
  (`useRemoveParentFromChild`) — byte-for-byte the same shape as
  `useAddParentToChild`, wrapping the *existing* `removeParentFromChild`
  in `child-parents-api.ts` (wrapped since Step 9.7.1, never before
  consumed). Two new components in `src/features/parents/components/`:
  `dissociate-parent-dialog.tsx` (`DissociateParentDialog`) — a
  confirmation step (reusing the same `Dialog` primitive as
  `AddParentDialog`) in front of `useRemoveParentFromChild(link.id)`;
  trigger button is `variant="destructive"` (red, rule 62 — the app's
  first genuine "remove" action, so the first real use of that
  reserved color). `replace-parent-dialog.tsx` (`ReplaceParentDialog`)
  — opens `ParentSelector` *directly* (no "create new" choice, per this
  step's own spec, unlike `AddParentDialog`'s two-choice flow), with a
  new optional `ParentSelector` prop, `excludeParentId`, set to the
  currently-linked parent's id (client-side filter on the fetched page;
  documented in `parent-selector.tsx` as a deliberate cosmetic tradeoff
  over a backend change) so the user can't "replace" a parent with
  themselves. On selection, `ParentSelector`'s existing `useAddParentToChild`
  creates the *new* link first; only once that succeeds does
  `ReplaceParentDialog` call `useRemoveParentFromChild` to remove the
  *old* one — sequenced this way (create-then-remove, not remove-then
  -create) so a failure on the removal step, surfaced as a non-blocking
  `toast.warning`, can never leave the child with zero fathers/mothers
  (same "one step failing never rolls back an already-successful step"
  convention already used by `NewParentPage`'s document uploads and
  Step 9.7.1's auto-link).
  `child-documents-table.tsx`'s `ParentRelationAction` linked branch
  now renders three buttons ("Voir", `ReplaceParentDialog`,
  `DissociateParentDialog`) in a `flex flex-wrap justify-end gap-2`
  row instead of just "Voir"; its `onAssociated` prop was renamed to
  `onChanged` (now covers three relationship-changing outcomes, not
  just one) and two new aria-label props (`replaceAriaLabel`,
  `dissociateAriaLabel`) were added, built the same explicit-per-row
  way `addAriaLabel`/`viewAriaLabel` already were (French grammar
  differs by gender — "le père" vs. "la mère" — so these are literal
  strings per row, not a generic template).
  **Both new actions call the already-existing
  `remove_parent_from_child_command`/`add_parent_to_child_command` —
  no new Tauri command, no `src-tauri/` file touched at all.** Neither
  can delete/modify a `Parent`, a `Child`, or a `ParentDocument`: the
  only write either performs is `add_parent_to_child`/
  `remove_parent_from_child`, both already proven (Step 9.3.3's own
  backend test) structurally incapable of touching anything but the one
  `child_parents` row. `cargo test` stayed at 157 (unchanged from Step
  9.7.2) — verified both by re-reading every edit and by a
  file-modification-time scan. **Stops here** — no Edit page, no
  Payments/Attendance/Notifications, no inline parent-name display on
  the row (the confirmation dialogs use generic "ce père"/"cette mère"
  wording rather than fetching the parent's name, deliberately — the
  existing "Voir" link already answers "who is this" for an unsure
  user, so no new per-row `getParentById` fetch was added).
- **Parent Edit page** (Step 9.8): the Edit gap Step 9.7.3 named as the
  other standing gap, now closed. Two new files:
  `src/features/parents/lib/parent-form-mapper.ts`
  (`toParentFormValues`/`toParentMutationInput`, a direct structural
  mirror of `child-form-mapper.ts`'s `toChildFormValues`/
  `toChildMutationInput` — `""` ↔ `null` conversion for the four
  optional fields, one mapper function serving both `create_parent` and
  `update_parent` since their input shapes are structurally identical)
  and `src/features/parents/pages/edit-parent-page.tsx`
  (`EditParentPage`, same shape as `EditChildPage`: loading/not-found/
  error/loaded branches driven by `useParent`, a `submitting` boolean
  guarding double-submit per rule 53, `ParentForm` reused unchanged via
  its `defaultValues` prop). **Both `useParent` and `useUpdateParent`
  already existed** (built in earlier Parents-module steps, ahead of
  any consumer — the same "hook before its first caller" pattern this
  project has followed since `parent_repository.rs` predated
  `parent_service.rs`) — Step 9.8 is their first real consumer, not a
  new hook. `ParentsTable`'s "Modifier" button changed from a
  permanently-disabled placeholder (present since Step 9.6.5) to a real
  `Link` to `/parents/:id/edit`, matching `ChildRowActions`'s `Eye`/
  `Pencil` icon convention (rule 61) exactly; the now-unused `Tooltip`
  import was removed from `parents-table.tsx`.
  Editable fields are exactly `first_name`/`last_name`/`phone`/
  `secondary_phone`/`email`/`address`/`profession` — `id`/`created_at`/
  `updated_at` are never editable inputs (`update_parent_command` has
  no parameter for any of them, so no code path could send a different
  value) and child-parent relationships are entirely out of this page's
  scope (still exclusively managed from the Child Profile, Step 9.7.3).
  Because `ParentForm` is reused *unchanged* (rule 50 — "do not fork a
  second copy of a form for editing"), its "Documents" card appears on
  Edit too; a document picked there is attached via the already-
  existing `useCreateParentDocument`, after the base `updateParent`
  call succeeds, non-blocking on failure (`toast.warning`) — the exact
  pattern `EditChildPage` already uses for a replacement photo/
  certificate. Save navigates to `/parents/:id` (Parent Detail, which
  remounts and re-fetches via its own `useParent` — rule 54, never a
  hand-patched local update), matching this step's specified user flow
  exactly. **Frontend only, no backend changes** — `update_parent`/
  `update_parent_command` already existed, complete, since Steps
  9.4.1/9.5.1; `cargo test` stayed at 157 — verified both by re-reading
  every edit and by a file-modification-time scan (no `src-tauri/`
  file, and no file under `src/features/children/`, falls inside this
  step's edit window). **Stops here** — no child-relationship editing
  on this page.
- **Employee Management Foundation** (Phase 10.1): a new, full-stack
  `Employee` entity — the first piece of Phase 10, laying the
  foundation a future Class/Groups module needs to assign a
  responsible teacher. Backend: migration 0005 (`employees` table, no
  status/lifecycle column, same deliberate decision as `parents`),
  `models/employee.rs` (`EmployeeType` — a proper enum with `ToSql`/
  `FromSql` and a matching `CHECK` constraint, mirroring `Gender`/
  `ChildStatus`, not the free-`TEXT` `child_parents.relation`
  convention, since this business requirement named an exact, closed
  list with `OTHER` as an explicit catch-all), `employee_repository.rs`/
  `employee_service.rs`/`employee_commands.rs` mirroring
  `parent_repository.rs`/`parent_service.rs`/`parent_commands.rs`
  line-for-line, plus an `employee_type` list filter serving "teachers
  can be filtered easily." `delete_employee` is a hard delete with
  **zero** cascade risk (no table references `employees.id` yet).
  Frontend: a complete new `src/features/employees/` mirroring
  `src/features/parents/`'s shape — `EmployeesPage` (list, real
  "Voir"/"Modifier" from the start), `NewEmployeePage`/
  `EmployeeDetailPage`/`EditEmployeePage`, `EmployeeForm` (mirrors
  `ParentForm` minus documents, plus a required `employee_type`
  `Select`). `/employees` (a placeholder `navItems` entry since Step 2)
  is now a real route. `cargo test`: 197 passing (157 + 40 new:
  repository 12, service 24, migration 4). **Foundation only** — no
  Classes/Groups, Attendance, Payments, Scheduling, employee documents,
  or "Supprimer" button; `useDeleteEmployee` exists (mirroring
  `useDeleteParent`) but has no consumer yet.
- **Employee Profile Enhancement** (Phase 10.1.1): upgrades the same
  `Employee` entity (migration 0006, additive-only) with
  `secondary_phone`/`photo_path`/`barcode_code`/`salary`/`level`/
  `identity_document_path`+`_name`/`diploma_path`+`_name`/`hire_date`/
  `status`. `status` (`ACTIVE`/`INACTIVE`, DB `CHECK` + a new
  `EmployeeStatus` Rust enum mirroring `EmployeeType`) is the supported
  lifecycle transition now — `delete_employee` remains a genuine, still
  -unused-by-any-UI hard delete, unchanged. Two new parallel services
  (`employee_photo_service.rs`, `employee_document_service.rs`) mirror
  `photo_service.rs`/`certificate_service.rs` without modifying either
  (both are Children-scoped and protected). Full frontend coverage:
  `EmployeeForm` gained a photo field and two document fields plus
  status/level/salary/hire_date/barcode inputs; `EmployeesTable`
  gained a "Statut" column; `EmployeesToolbar` gained type+status
  filters (the explicit "active teachers" example); `EmployeeDetailPage`
  now has 4 sections (Personnelles/Professionnelles/Documents/
  Embauche). `cargo test`: 232 passing (197 + 35 new). See "Status"
  above for the full account, including the deliberate `RECEPTION`
  -not-`RECEPTIONIST` naming decision.
- **Class / Group Management Foundation** (Phase 10.2): a new `Class`
  entity, full stack, depending on `Employee` without modifying it —
  migration 0007 (`classes`, `teacher_id` FK into `employees`, no `ON
  DELETE` clause so an in-use teacher can't be deleted), `class_repository.rs`/
  `class_service.rs`/`class_commands.rs` mirroring the Employee
  module's exact shape, plus one new business rule:
  `class_service::validate_teacher` (responsible teacher must be
  `employee_type = TEACHER AND status = ACTIVE`, re-checked on every
  update). Capacity is never stored — `ClassWithStats` computes
  `children_count` (always `0` today, no assignment mechanism exists
  yet — the single documented seam for a future phase) and
  `available_places = (capacity - children_count).max(0)` on every
  read. Full frontend (`src/features/classes/`) mirroring
  `src/features/employees/`: list/create/detail/edit pages, `ClassForm`
  (a `Select` scoped to active teachers only via a new
  `useActiveTeachers` hook that reads the Employees feature's own API
  directly — a precedented cross-feature import), `/groups` (an
  existing placeholder route) now real. `cargo test`: 273 passing
  (232 + 41 new). See "Status" above for the full account, including
  the disclosed known limitation around a teacher going inactive after
  assignment.
- **Child Class Assignment Management** (Phase 10.3): connects
  `Children` and `Classes` — migration 0008 adds `children.class_id`
  (nullable FK, `ON DELETE SET NULL`); `child_repository.rs`/
  `child_service.rs` gain assign/remove/list/count functions plus
  `validate_class_has_room` (rejects assigning to a full class, checked
  on create always and on update only for a genuine class change);
  `class_service::count_children_in_class` is no longer a hardcoded
  `0` — it's the real query Phase 10.2 left as a documented seam. Full
  frontend: a "Classe" field in `ChildForm`, an assign/remove UI on
  `ChildDetailPage` (`AssignClassDialog`/`ClassSelector`,
  `RemoveClassDialog`), and an "Enfants de la classe" roster on
  `ClassDetailPage`. `cargo test`: 298 passing (273 + 25 new). See
  "Status" above for the full account.
- **Child Form Class Selector Fix** (Phase 10.3.1): fixes a real bug in
  Phase 10.3's `ChildForm`/`ClassSelector` "Classe" dropdown — it never
  showed any classes, no matter how many existed. Root cause:
  `useClassesForSelection` requested `page_size: 200`, above
  `class_service::list_classes`'s own `MAX_PAGE_SIZE = 100` cap, so
  every fetch silently failed backend validation. Fixed by lowering the
  hook's `MAX_CLASSES` constant to `100`; also tightened the empty
  -state text to the exact required "Aucune classe disponible" and
  disabled the dropdown when no classes exist. Two-line fix, no backend
  change, no new files. `cargo test`: unchanged at 298 (nothing to
  regress). See "Status" above for the full account.
- **Subscription Management Foundation** (Phase 10.4): a brand-new,
  independent module — migration 0009 creates `subscription_plans`
  (reusable templates) and `child_subscriptions` (one child's concrete
  history), never merged. `end_date = start_date + duration_days`
  always computed server-side (`child_subscription_repository::compute_end_date`,
  via SQLite's own `date()` function), never accepted as input. Full
  CRUD for plans including a genuine hard delete (the first working
  "Supprimer" button in this app); assign-only for child subscriptions,
  with "the current one" resolved as the most recently started row, not
  a stored flag. Full frontend: `src/features/subscriptions/` mirroring
  `src/features/classes/`'s shape, a new `/subscriptions` nav entry, and
  a new "Abonnement" section on `ChildDetailPage`
  (`AssignSubscriptionDialog`). `cargo test`: 367 passing (298 + 69
  new). See "Status" above for the full account.
- **Child Subscription Management** (Phase 10.4.1): a frontend-only
  extension — no backend file touched, since `assign_subscription_to_child_command`
  already accepted `amount_paid` and `list_child_subscriptions_command`
  already existed, both unused until now. `AssignSubscriptionDialog`
  gained a fee breakdown + "Remise" (discount) input + computed
  "Total"/"Total final" (persisted as `amount_paid`, since a plan's own
  price can change later and history must reflect what was true at
  assignment time). New `RenewSubscriptionDialog` — a thin wrapper
  around the same assign flow, shown only when the current subscription
  `isSubscriptionExpired`/`isSubscriptionNearExpiry` (a new 7-day
  window, purely derived, never stored); a renewal only ever inserts a
  new row, structurally incapable of overwriting the one it renews.
  `ChildDetailPage`'s inline Abonnement block was extracted into a new
  `ChildSubscriptionSection`, which also gained a full "Historique
  abonnement" table via a new `useChildSubscriptions` hook. `cargo
  test`: unchanged at 367 (nothing to regress). See "Status" above for
  the full account.
- **Subscription Detail & Payment Receipt Generation** (Phase 10.4.2):
  a "Voir détail" dialog (`SubscriptionDetailDialog`) and a professional
  "Reçu de paiement" PDF (`pdf_service/receipt.rs`, new — the existing
  attestation/card generation code untouched), both reusing a new
  shared `computeSubscriptionFinancials` helper so the
  subtotal/discount/final-amount math is never duplicated. Two new
  commands (`open_child_subscription_receipt`/
  `save_child_subscription_receipt_as`) added to the *existing*
  `pdf_commands.rs` — Print/Save reuse the exact OS-viewer/Save-As-dialog
  pattern Phase 8 established, no second PDF system. No database change
  at all. `cargo test`: 371 passing (367 + 4 new). See "Status" above
  for the full account.
- **Crèche Settings Module** (Phase 10.5): a new singleton
  `creche_settings` entity (view/edit name, logo, address, phone,
  secondary phone, email, registration number, director name,
  description) at `/settings/creche`, replacing the hardcoded
  `CRECHE_INFO` the payment receipt PDF previously read from directly
  (falling back to it whenever a field is left unconfigured — never a
  hard requirement). Logo upload mirrors the Employee photo pattern
  exactly. `attestation.rs`/`card.rs` remain untouched — only the
  receipt reads `creche_settings`. `cargo test`: 397 passing (371 + 26
  new). See "Status" above for the full account.

## Protected Working Modules

These are confirmed working end-to-end. Do not modify without an explicit
request:

- `src-tauri/src/database/` (connection, migrations, pragmas) — untouched
  in Step 8.2.1
- `src-tauri/src/{commands,services,repositories,models}/child_*.rs`,
  `photo_*`, `certificate_*`, `pdf_*` — untouched in Step 8.2.1
- `src/features/children/**` (api, components, hooks, pages, schemas,
  types, lib) — untouched in Step 8.2.1
- `src/components/**` (layout shell, shadcn/ui primitives, theme system)
  — untouched in Step 8.2.1
- `src/config/{navigation,creche-info}.ts` — untouched in Step 8.2.1
- All 3 SQL migrations under `src-tauri/src/database/migrations/` —
  untouched; Step 8.2.1 needed no schema change
- New as of Step 8.2.1, now also protected: `src-tauri/src/models/dashboard.rs`,
  `src-tauri/src/commands/dashboard_commands.rs`,
  `src/features/dashboard/**`, and the `count_new_registrations_this_month`
  /`get_dashboard_stats` functions added to the existing `child_repository.rs`
  / `child_service.rs`
- Step 8.2.2 touched **no backend file at all** (see Description above) —
  every `src-tauri/` file remains exactly as Step 8.2.1 left it
- Step 9.1 touched **no frontend file at all**, and no existing migration
  file — only added `migrations/0004_create_parents_tables.sql` and
  registered it in `migrations.rs`. Everything protected above (Children,
  Dashboard, PDF generation) remains exactly as Step 8.2.2 left it
- Step 9.2 touched **no frontend file, no migration, and no existing
  model file** — only added the 3 new model files and registered them in
  `models/mod.rs`. `models/child.rs` and `models/dashboard.rs` are
  byte-for-byte unchanged. New as of Step 9.2, now also protected:
  `src-tauri/src/models/{parent,parent_document,child_parent}.rs`
- Step 9.3.1 touched **no frontend file, no migration, no model file, and
  no existing repository file** — `child_repository.rs` is byte-for-byte
  unchanged; only added `repositories/parent_repository.rs` and
  registered it in `repositories/mod.rs`. New as of Step 9.3.1, now also
  protected: `src-tauri/src/repositories/parent_repository.rs`
- Step 9.3.2 touched **no frontend file, no migration, no model file, and
  no existing repository file (including `parent_repository.rs`, which
  was explicitly off-limits this step)** — only added
  `repositories/parent_document_repository.rs` and registered it in
  `repositories/mod.rs`. New as of Step 9.3.2, now also protected:
  `src-tauri/src/repositories/parent_document_repository.rs`
- Step 9.3.3 touched **no frontend file, no migration, no model file, and
  no existing repository file (including `parent_repository.rs` and
  `parent_document_repository.rs`, both explicitly off-limits this
  step)** — only added `repositories/child_parent_repository.rs` and
  registered it in `repositories/mod.rs`. New as of Step 9.3.3, now also
  protected: `src-tauri/src/repositories/child_parent_repository.rs`
- Step 9.4.1 touched **no frontend file, no migration, no model file, no
  repository file at all (all three explicitly off-limits this step,
  confirmed unchanged by timestamp — `repositories/mod.rs`'s last edit
  predates this step entirely), and no existing service file
  (`child_service.rs` is byte-for-byte unchanged)** — only added
  `services/parent_service.rs` and registered it in `services/mod.rs`.
  New as of Step 9.4.1, now also protected:
  `src-tauri/src/services/parent_service.rs`
- Step 9.4.2 touched **no frontend file, no migration, no model file, no
  repository file, and no other service file (`parent_service.rs`,
  `child_service.rs`, and all three repositories confirmed byte-for-byte
  unchanged by exact timestamp comparison)** — only added
  `services/parent_document_service.rs` and registered it in
  `services/mod.rs`. New as of Step 9.4.2, now also protected:
  `src-tauri/src/services/parent_document_service.rs`
- Step 9.4.3 touched **no frontend file, no migration, no model file, no
  repository file, and no other service file (`parent_service.rs`,
  `parent_document_service.rs`, `child_service.rs`, and all three
  repositories all confirmed byte-for-byte unchanged by exact timestamp
  comparison)** — only added `services/child_parent_service.rs` and
  registered it in `services/mod.rs`. New as of Step 9.4.3, now also
  protected: `src-tauri/src/services/child_parent_service.rs`
- Step 9.5.1 touched **no frontend file, no migration, no model file, no
  repository file, no service file (all three Parents-module services
  and `child_service.rs` confirmed byte-for-byte unchanged by exact
  timestamp comparison), and no existing command file
  (`child_commands.rs`, `dashboard_commands.rs`,
  `photo_commands.rs`/`certificate_commands.rs`/`pdf_commands.rs` are all
  byte-for-byte unchanged)** — only added `commands/parent_commands.rs`,
  registered it in `commands/mod.rs`, and added the 5 new commands to
  `lib.rs`'s `invoke_handler!`. New as of Step 9.5.1, now also protected:
  `src-tauri/src/commands/parent_commands.rs`
- Step 9.5.2 touched **no frontend file, no migration, no model file, no
  repository file, no service file, and no other existing command file
  (`parent_commands.rs`, `child_commands.rs`, `dashboard_commands.rs`,
  `photo_commands.rs`, `certificate_commands.rs`, and `pdf_commands.rs`
  all confirmed byte-for-byte unchanged by exact timestamp comparison)**
  — only added `commands/parent_document_commands.rs`, registered it in
  `commands/mod.rs`, and added the 4 new commands to `lib.rs`'s
  `invoke_handler!`. New as of Step 9.5.2, now also protected:
  `src-tauri/src/commands/parent_document_commands.rs`
- Step 9.5.3 touched **no frontend file, no migration, no model file, no
  repository file, no service file, and no other existing command file
  (`parent_commands.rs`, `parent_document_commands.rs`,
  `child_commands.rs`, `dashboard_commands.rs`, `photo_commands.rs`,
  `certificate_commands.rs`, and `pdf_commands.rs` all confirmed
  byte-for-byte unchanged by exact timestamp comparison)** — only added
  `commands/child_parent_commands.rs`, registered it in
  `commands/mod.rs`, and added the 4 new commands to `lib.rs`'s
  `invoke_handler!`. New as of Step 9.5.3, now also protected:
  `src-tauri/src/commands/child_parent_commands.rs`
- Step 9.6.1 touched **no backend file at all** (`cargo check`/`cargo
  test` both confirm this — same 151 tests, no recompilation-relevant
  change) **and no existing frontend file** (`src/features/children/**`,
  `src/pages/**`, `src/components/**` all confirmed unchanged — verified
  via `find src -newer dashboard-page.tsx`, which returned only the 2 new
  files) — only added `src/features/parents/types/parent.ts` and
  `src/features/parents/api/parents-api.ts`. New as of Step 9.6.1, now
  also protected: `src/features/parents/**`
- Step 9.6.2 touched **no backend file at all** (same 151 tests, unchanged)
  **and no existing frontend file** (`src/features/children/**`,
  `src/pages/**`, `src/components/**`, and Step 9.6.1's own
  `types/api` files all confirmed unchanged — verified via `find src
  -newer parents-api.ts`, which returned only the 5 new hook files) —
  only added the 5 files under `src/features/parents/hooks/`.
- Step 9.6.3 touched **no backend file at all** (same 151 tests,
  unchanged) and **no existing frontend file other than `App.tsx`**
  (`src/features/children/**`, `src/pages/**`, `src/components/**`, and
  every Step 9.6.1/9.6.2 file all confirmed unchanged by exact timestamp
  — verified via `find src -newer use-delete-parent.ts`, which returned
  only `App.tsx` plus 5 new files under `src/features/parents/`).
  `App.tsx`'s change is minimal and required by this step's own stated
  objective (swap `PlaceholderPage` for `ParentsPage` at the
  already-existing `/parents` route) — one import, one explicit
  `<Route>`, one filter condition; no other route, page, or nav entry
  was touched. New as of Step 9.6.3, now also protected:
  `src/features/parents/{pages,components}/**`
- Step 9.6.4 touched **no backend file at all** (same 151 tests,
  unchanged) and **no existing frontend file other than `App.tsx` and
  `parents-page.tsx`** (`src/features/children/**` — including
  `children-page.tsx` and `child-form.tsx`, spot-checked directly —
  `src/pages/**`, `src/components/**`, and every Step 9.6.1/9.6.2/9.6.3
  file all confirmed unchanged by exact timestamp comparison, precisely
  separating this step's 12:59–13:00 edits from Step 9.6.3's own
  12:23–12:24 edits) — only added
  `schemas/parent-schema.ts`, `components/parent-form.tsx`, and
  `pages/new-parent-page.tsx` under `src/features/parents/`, plus the
  two required edits. New as of Step 9.6.4, now also protected:
  `src/features/parents/{schemas,components/parent-form.tsx,
  pages/new-parent-page.tsx}`
- Step 9.6.5 touched **no backend file at all** (same 151 tests,
  unchanged) and **no existing frontend file other than `App.tsx` and
  `parents-table.tsx`** (`src/features/children/**` — including
  `child-detail-page.tsx` and `children-table.tsx`, spot-checked
  directly — `src/pages/**`, `src/components/**`, and every prior
  Parents-module frontend file (`new-parent-page.tsx` explicitly
  confirmed to retain its Step 9.6.4 timestamp) all confirmed unchanged
  by exact timestamp comparison) — only added
  `pages/parent-detail-page.tsx` and `components/parent-detail-card.tsx`
  under `src/features/parents/`, plus the two required edits
  (`parents-table.tsx`'s "Voir" button, `App.tsx`'s new route). New as
  of Step 9.6.5, now also protected:
  `src/features/parents/{pages/parent-detail-page.tsx,
  components/parent-detail-card.tsx}`
- Step 9.6.6 touched **no backend file at all** (same 151 tests,
  unchanged, confirmed by exact file timestamps — `App.tsx`,
  `parent-detail-page.tsx`, and `parents-table.tsx` all retained their
  Step 9.6.5 timestamps unchanged) and **no existing frontend file
  other than `parent-form.tsx` and `new-parent-page.tsx`**
  (`src/features/children/**` — including `new-child-page.tsx`,
  `child-certificate-field.tsx`, and `children-api.ts`, spot-checked
  directly — `src/pages/**`, `src/components/**` all confirmed
  unchanged) — only added `types/parent-document.ts`,
  `api/parent-documents-api.ts`, and
  `hooks/{use-create-parent-document,use-parent-documents}.ts` under
  `src/features/parents/`, plus the two required edits. New as of Step
  9.6.6, now also protected: `src/features/parents/{types/parent-document.ts,
  api/parent-documents-api.ts, hooks/use-create-parent-document.ts,
  hooks/use-parent-documents.ts}`
- Step 9.6.7 touched **no backend file at all** (same 151 tests,
  unchanged) and **no existing frontend file other than
  `parent-documents-api.ts`** (`App.tsx` and `parents-table.tsx` both
  confirmed to retain their Step 9.6.5 timestamps unchanged —
  `ParentsTable`'s "Voir" link needed no edit this step;
  `src/features/children/**`, including `child-detail-page.tsx` and
  `child-documents-table.tsx`, spot-checked directly and unchanged) —
  only added one function (`openParentDocument`) to the existing
  `parent-documents-api.ts` and rewrote `parent-detail-page.tsx`'s
  "Documents" section. No new files this step.
- Steps 9.6.8 through 9.8 (parent document storage fix, child-parent
  linking/replace/dissociate, Parent Edit) touched only files under
  `src/features/parents/`, `src/features/children/components/child-documents-table.tsx`/
  `pages/child-detail-page.tsx` (both by design, for the Child-Parent
  linking UI), and their own required `App.tsx`/`lib.rs` registration
  edits — verified individually in each step's own DEVELOPMENT_LOG.md
  entry. Phase 10.1 (Employee Management Foundation) touched **no file**
  under `src/features/children/`, `src/features/parents/`,
  `src/features/dashboard/`, `src/pages/dashboard-page.tsx`, or any
  `src-tauri/` file outside the 4 new `employee_*.rs` files plus the
  minimal registration edits (`mod.rs` × 4, `migrations.rs`, `lib.rs`)
  — confirmed by a file-modification-time scan. New as of Phase 10.1,
  now also protected: `src-tauri/src/{models,repositories,services,commands}/employee_*.rs`,
  `src-tauri/src/database/migrations/0005_create_employees.sql`,
  `src/features/employees/**`
- Phase 10.2 (Class / Group Management Foundation) touched **no file**
  under `src/features/children/`, `src/features/parents/`,
  `src/features/employees/`, or any `src-tauri/` file outside the 4 new
  `class_*.rs` files plus the minimal registration edits (`mod.rs` × 4,
  `migrations.rs`, `lib.rs`, `App.tsx`). New as of Phase 10.2, now also
  protected: `src-tauri/src/{models,repositories,services,commands}/class_*.rs`,
  `src-tauri/src/database/migrations/0007_create_classes_table.sql`,
  `src/features/classes/**`
- Phase 10.3 (Child Class Assignment Management) touched **no file**
  under `src/features/parents/`, `src/features/employees/`, or the core
  Classes CRUD (`class_repository.rs`, `class_commands.rs`,
  `models/class.rs`, `ClassForm`, `classes-table.tsx`, and every other
  pre-existing `src/features/classes/` file) — confirmed by a
  file-modification-time scan. The one deliberate, anticipated
  exception is `class_service.rs` itself (Phase 10.2's own doc comment
  named `count_children_in_class` as the seam this phase would fill
  in). New as of Phase 10.3, now also protected:
  `src-tauri/src/database/migrations/0008_add_children_class_id.sql`,
  the `assign_child_to_class`/`remove_child_from_class`/
  `list_children_by_class`/`count_children_in_class` functions added to
  `child_repository.rs`/`child_service.rs`, the 3 new commands in
  `child_commands.rs`, and the new
  `src/features/children/{hooks/use-classes-for-selection.ts,
  hooks/use-assign-child-to-class.ts,
  hooks/use-remove-child-from-class.ts,
  components/class-selector.tsx,
  components/assign-class-dialog.tsx,
  components/remove-class-dialog.tsx}` plus
  `src/features/classes/hooks/use-class-children.ts`
- Phase 10.3.1 (Child Form Class Selector Fix) touched exactly 2 files
  — `src/features/children/hooks/use-classes-for-selection.ts` (the
  `MAX_CLASSES` constant) and `src/features/children/components/child-form.tsx`
  (empty-state text/disabled state) — confirmed via `find src
  src-tauri/src -mmin -10` during the fix. No backend file, no other
  frontend file, no Parents/Employees/Dashboard/PDF file touched.
- Phase 10.4 (Subscription Management Foundation) touched **no file**
  under `src/features/parents/`, `src/features/employees/`,
  `src/features/dashboard/`, the PDF system, or the core Class
  -assignment files (`class_repository.rs`, `class_commands.rs`,
  `child_repository.rs`, `child_service.rs`, `child_commands.rs`) —
  confirmed via `find ... -newermt "2026-09-26"`. The only pre-existing
  file touched beyond the minimal registration edits (`mod.rs` × 4,
  `migrations.rs`, `lib.rs`, `App.tsx`, `navigation.ts`) is
  `src/features/children/pages/child-detail-page.tsx`, for the new
  "Abonnement" section. New as of Phase 10.4, now also protected:
  `src-tauri/src/{models,repositories,services,commands}/{subscription_plan,child_subscription}_*.rs`,
  `src-tauri/src/database/migrations/0009_create_subscriptions_tables.sql`,
  `src/features/subscriptions/**`
- Phase 10.4.1 (Child Subscription Management) touched **zero backend
  files** (confirmed by a file-modification-time scan restricted to
  this step's own edit window, `find src src-tauri/src -mmin -15`) and
  no file under `src/features/parents/`, `src/features/employees/`, or
  `src/features/classes/` — only
  `src/features/subscriptions/components/assign-subscription-dialog.tsx`,
  `src/features/subscriptions/lib/subscription-format.ts`, and
  `src/features/children/pages/child-detail-page.tsx` were modified,
  plus the new files listed above (`child-subscription-section.tsx`,
  `renew-subscription-dialog.tsx`, `use-child-subscriptions.ts`). New as
  of Phase 10.4.1, now also protected:
  `src/features/subscriptions/components/renew-subscription-dialog.tsx`,
  `src/features/subscriptions/hooks/use-child-subscriptions.ts`,
  `src/features/children/components/child-subscription-section.tsx`
- Phase 10.4.2 (Subscription Detail & Payment Receipt Generation)
  touched no file under `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`, the Dashboard, or
  any pre-existing PDF submodule — confirmed via a file-modification
  -time scan (`find src src-tauri/src -mmin -90`), which returned
  exactly 9 files: 2 new Rust files, 1 new `.tsx`, and 6 modified files
  (3 Rust: `lib.rs`, `pdf_commands.rs`, `pdf_service.rs` — each only
  additive, confirmed by a separate scan showing every existing PDF
  submodule file's timestamp predates this step entirely; 3
  TypeScript). New as of Phase 10.4.2, now also protected:
  `src-tauri/src/services/pdf_service/receipt.rs`,
  `src/features/subscriptions/components/subscription-detail-dialog.tsx`
- Phase 10.5 (Crèche Settings Module) touched no file under
  `src/features/children/`, `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/subscriptions/`, or any pre-existing PDF submodule
  (`attestation.rs`/`card.rs`/`barcode.rs`/`logo.rs`/`text_layout.rs`/
  `image_placement.rs`) — confirmed via a file-modification-time scan
  (`find src src-tauri/src -mmin -60`). The only pre-existing files
  touched beyond the minimal registration edits (`mod.rs` × 3,
  `migrations.rs`, `lib.rs`) are `pdf_service.rs` itself (additive
  only — `resolve_creche_header`/`load_creche_settings_logo` added,
  nothing removed or rewritten) and `App.tsx`/`navigation.ts` (one new
  route, the existing "Paramètres" nav entry retargeted from the
  generic `/settings` placeholder to `/settings/creche`). New as of
  Phase 10.5, now also protected:
  `src-tauri/src/{models,repositories,services,commands}/creche_settings_*.rs`,
  `src-tauri/src/database/migrations/0010_create_creche_settings.sql`,
  `src/features/settings/**`
- Phase 10.6 (Subscription Monitoring & Management List) touched no
  file under `src/features/children/`, `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, `subscription-format.ts`'s own status
  *definitions* (only the shared `NEAR_EXPIRY_DAYS` constant's value
  changed, from 7 to 5 days — see this phase's own `DEVELOPMENT_LOG.md`
  entry for why), or any existing PDF submodule — confirmed via a
  file-modification-time scan (`find . -newermt "..." -type f`), which
  returned exactly 23 files, every one of them either a new file inside
  `src/features/subscriptions/` or `src-tauri/src/{models,repositories,
  services,commands}/child_subscription_*.rs`, plus `lib.rs` (3 new
  command registrations, additive only) and `App.tsx` (the
  `/subscriptions` route restructuring below). No new database
  migration — no table was created or altered. New as of Phase 10.6,
  now also protected:
  `src/features/subscriptions/{components,hooks,pages}/*` (the new
  monitoring-specific files listed in this phase's own
  `DEVELOPMENT_LOG.md` entry).
- **Route restructuring (Phase 10.6):** `/subscriptions` now renders
  the new `SubscriptionsPage` (Subscription Monitoring) instead of the
  Subscription Plans list — that plan-template CRUD moved, unchanged,
  to `/subscriptions/plans` (`+ /new`, `+ /:id`, `+ /:id/edit`), reached
  from the monitoring page via a "Gérer les formules d'abonnement"
  button and from the plans list via a "Retour aux abonnements" back
  link. The `navItems` entry for "Abonnements" in `navigation.ts` did
  not need to change — it already pointed at `/subscriptions`, which is
  exactly the route this phase's own spec asked the monitoring page to
  occupy.
- Phase 10.7 (Financial Transactions & Subscription Payment Tracking)
  touched no file under `src/features/parents/`,
  `src/features/employees/`, `src/features/classes/`,
  `src/features/settings/`, or any pre-existing PDF submodule other
  than `pdf_service.rs` itself — confirmed via a file-modification-time
  scan (`find . -newermt "..." -type f`), which returned exactly 35
  files (documentation files excluded from that count): the entire new
  `src/features/finance/` slice, 2 new Rust
  model files, 1 new Rust repository file, 1 new Rust service file, 1
  new Rust command file, 1 new migration, and a small, fully-enumerated
  set of additive edits to already-existing files (see this phase's
  own `DEVELOPMENT_LOG.md` entry for the exact list). `src/features/children/`
  had exactly one file touched — `child-detail-page.tsx`, one new
  section (`ChildPaymentSection`) mounted, the same class of minimal
  addition Phase 10.4 already made to this same file for
  "Abonnement." `src/features/subscriptions/` had exactly two files
  touched: `types/subscription.ts` (3 new fields on `ChildSubscription`)
  and `lib/subscription-format.ts` (`computeSubscriptionFinancials`'s
  `amountPaid`/`remainingAmount` now read the real tracked values — see
  the Status section's own account of why this was a deliberate,
  spec-anticipated fix, not a "calculation logic" change).
  `src-tauri/src/repositories/child_subscription_repository.rs` and
  `src-tauri/src/models/child_subscription.rs` were extended
  (additive — 3 new columns/fields) but no existing function's
  behavior changed. New as of Phase 10.7, now also protected:
  `src-tauri/src/{models,repositories,services,commands}/financial_*.rs`,
  `src-tauri/src/database/migrations/0011_create_financial_transactions.sql`,
  `src/features/finance/**`.
- **Route restructuring (Phase 10.7):** the "Paiements" nav entry in
  `navigation.ts` was retargeted from the generic `/payments`
  placeholder to `/finance/transactions` — the same
  carved-out-of-its-placeholder pattern already used for Employees
  (`/employees`), Settings (`/settings/creche`), and now Subscriptions
  (`/subscriptions`).
- Phase 10.7.1 (Subscription Payment Flow Improvement) touched **zero**
  files under `src/features/parents/`, `src/features/employees/`,
  `src/features/classes/`, `src/features/settings/`, or
  `src/features/finance/`, and **zero** Rust files under
  `financial_transaction_*`/`financial_category*`/any PDF submodule —
  confirmed via a file-modification-time scan, which returned exactly
  8 files: `src-tauri/src/commands/child_subscription_commands.rs`,
  `src-tauri/src/services/child_subscription_service.rs`, and 6
  frontend files (`assign-subscription-dialog.tsx`,
  `subscription-detail-dialog.tsx`, `subscription-row-detail-dialog.tsx`,
  `use-child-subscription.ts`, `types/subscription.ts` — all under
  `src/features/subscriptions/` — plus `child-subscription-section.tsx`
  under `src/features/children/`). No migration, no new model/
  repository/command file. This is the tightest-scoped phase in this
  project's history: the entire feature was delivered by *calling*
  Phase 10.7's own `register_subscription_payment` from one new call
  site, never re-implementing any part of it.
- Phase 10.7.2 (Subscription Payment History) touched **zero** files
  under `src/features/parents/`, `src/features/employees/`,
  `src/features/classes/`, `src/features/settings/`, and added
  **zero** new backend files/commands/migrations — confirmed via a
  file-modification-time scan, which returned exactly 7 files:
  `src-tauri/src/models/financial_transaction.rs`,
  `src-tauri/src/repositories/financial_transaction_repository.rs`,
  `src-tauri/src/services/financial_transaction_service.rs` (all
  additive extensions of Phase 10.7's own files), and 4 frontend files
  (`src/features/subscriptions/components/{payment-history-card,
  payment-history-table}.tsx` — new, per this phase's own explicit
  file list; `src/features/subscriptions/hooks/use-subscription-payment-history.ts`
  — new; `src/features/finance/types/finance.ts` — additive fields;
  `src/features/children/pages/child-detail-page.tsx` — one new import
  + one new section mounted). New as of Phase 10.7.2, now also
  protected: the two new component files and the new hook listed
  above.

## Known Issues

1. **Child card PDF includes a phone number, contradicting `CLAUDE.md`
   rule 75.** Rule 75 says the child card "must never contain... a
   parent's phone number." The actual generator
   (`src-tauri/src/services/pdf_service/card.rs`, ~line 123) prints
   `Téléphone : {child.primary_phone}` on the card. This is a real
   conflict between a still-valid documented rule and the shipped
   implementation — it needs a deliberate decision (drop the phone line
   from the card, or explicitly revise rule 75), not a silent fix by
   whoever touches this next. **Still open** — out of scope for Step
   8.2.1 (Dashboard only), not touched.
2. ~~"Groupes" is a hardcoded placeholder~~ — **resolved 2026-10-12**
   (Dashboard "Groupes" count fix). A real `classes` table has existed
   since Phase 10.2, but the Dashboard's "Groupes" stat card was never
   wired up to it — `GROUPS_PLACEHOLDER_VALUE = 6` stayed in
   `dashboard-page.tsx` through every subsequent phase. Fixed by adding
   `DashboardStats.groups_count`
   (`child_service::get_dashboard_stats` → new
   `class_repository::count_classes`, a plain `COUNT(*) FROM classes`
   — `classes` has no archived/status column, so no lifecycle filter
   applies) and removing the placeholder constant on the frontend. See
   this file's own "Dashboard 'Groupes' Count Fix" entry below for
   full detail.
3. **No `.git` repository exists** for this project. There is no commit
   history, so no authoritative record of *when* each step happened or
   *what exact prompt* produced it — this and prior stabilization passes
   had to rely on filesystem modification timestamps as a secondary
   signal (see `DEVELOPMENT_LOG.md`'s notes on data provenance).
4. **"Activité récente" only shows registration events, not edits.** A
   genuine "child X's profile was updated" activity type would require
   sorting `list_children` by `updated_at`, which is not in the Children
   module's backend sort whitelist (`ALLOWED_SORT_COLUMNS` in
   `child_repository.rs`) — adding it was out of scope for Step 8.2.2
   (Children module was explicitly off-limits). There is also no
   dedicated activity-log table (would need a migration, also
   off-limits this step). Not a bug — a documented, deliberate scope
   boundary. If a richer activity feed is wanted later, either add
   `updated_at` to that whitelist (small, backward-compatible Children
   module change) or introduce a real activity-log table via a new
   migration.
5. **`delete_parent` is a real hard delete, unlike every entity in the
   Children module.** Rule 38 says "every future entity with a lifecycle"
   is archived, not hard deleted — but `parents` (as designed in Step
   9.1) has no `status` column to archive into, and a hard
   `delete_parent` was explicitly requested for this step. Implemented as
   requested, with a doc comment in `parent_repository.rs` flagging the
   rule 38 tension. Worth a deliberate decision before a `parent_service`
   /`parent_commands` layer exposes it to the UI: either accept parents
   as a genuinely delete-capable entity (no soft-delete needed), or add a
   `status` column via a new migration before Step 9.3.2 if archiving is
   actually wanted here too.

**New as of the 2026-09-29 Project Health Audit** (read-only analysis,
no code changed — see `DEVELOPMENT_LOG.md`'s checkpoint entry for the
full report with severity ranking):

6. **Single ~1MB JS bundle, no route-based code splitting.**
   `npx vite build` produces one `dist/assets/index-*.js` (285 KB
   gzipped) covering every feature page at once. On the target
   hardware (Intel i3 4th gen, 4 GB RAM, mechanical HDD) this is a real
   parse/execute cost on every cold start — a strong candidate for
   `React.lazy`/`Suspense` per route. Not started; no decision made on
   whether/when to do it.
7. ~~23 of 25 backend test modules run without `PRAGMA foreign_keys =
   ON`~~ — **resolved 2026-09-30**. `run_pending_migrations_for_tests`
   (`src-tauri/src/database/mod.rs`) now calls `connection::configure_connection`
   before running migrations, same order as `init`. Full suite
   re-verified at 492/492 passing with FK enforcement now active in
   every test — no hidden violation surfaced. See `CLAUDE.md` rule 84.
8. ~~Three delete hooks are wired up on the backend but have no
   frontend consumer~~ — **resolved 2026-09-30**, by removal rather
   than wiring up a "Supprimer" button (explicit user decision — these
   commands are real, permanent hard deletes with no undo, and adding
   destructive UI for 3 modules was judged out of scope for a cleanup
   pass). `useDeleteParent`/`useDeleteEmployee`/`useDeleteClass` were
   deleted; their backing backend commands
   (`delete_parent_command`/`delete_employee_command`/`delete_class_command`)
   were left untouched/dormant — reintroducing a frontend caller later
   is a small, low-risk addition if a real "Supprimer" feature is ever
   explicitly requested. `delete_subscription_plan` remains the only
   entity with a real, working delete button today. See `CLAUDE.md`
   rule 85 (no more speculative hooks going forward).
9. ~~Two unused dependencies~~ — **resolved 2026-09-30**.
   `@tauri-apps/plugin-opener` removed from `package.json`
   (`npm install` confirmed 1 package removed, zero other changes);
   `serde_json` removed from `Cargo.toml` (`cargo check`/`cargo test`
   confirmed clean, 492/492 passing).
10. **`toErrorMessage` is duplicated 49+ times** across `src/features/`
    (2 more copies added by Phase 11's own hooks since the count was
    last taken) — the project's own established, documented "duplicate
    small helpers rather than share" convention (see
    `AI_PROJECT_CONTEXT.md`), now quantified at real scale. Not a bug,
    but a real maintenance-cost data point for whoever eventually
    decides whether to introduce one shared, safely-importable version.
    **Still open** — deliberately not touched in the 2026-09-30
    cleanup pass (explicitly called out in the original audit as a
    larger, more deliberate undertaking deserving its own go-ahead, not
    bundled into a routine cleanup).
11. **`useRowPhotoPreviews` (Subscription Monitoring page) issues up
    to `page_size` (≤100) individual `get_child_photo_preview` IPC
    calls per page load**, each a separate SQLite read + disk file
    read. Bounded and not a correctness issue, but on a mechanical HDD
    (not SSD) 100 individual random-access file reads carry real,
    user-perceptible latency — a candidate for a future batch-preview
    command if this page's photo column turns out to matter in
    practice.

Resolved by Step 8.2.1 (previously listed here, no longer open):
- ~~Dashboard stats are hardcoded mock data~~ — fixed; 3 of 4 stat cards
  now read real data.
- ~~`count_all_children`/`count_active_children` were dead code~~ —
  fixed; both are now called by `get_dashboard_stats`.

Resolved by Step 8.2.2 (previously listed here, no longer open):
- ~~"Activité récente" was an empty placeholder~~ — fixed; it now shows
  real recent registration events (see Known Issue #4 above for the one
  remaining limitation: no edit/update activity type yet).

Resolved by Step 9.6.8 (previously listed here as #6/#7, no longer open):
- ~~Parent documents were not copied into app-managed storage~~ — fixed;
  `parent_document_service::create_parent_document` now takes a
  `documents_root` and a `source_path`, `fs::copy`s the file to
  `<app-local-data-dir>/documents/parents/<parent_id>/<document_type>.<ext>`,
  and stores that *relative* path in `parent_documents.file_path` —
  mirroring `certificate_service.rs` exactly (rule 33/57/67).
- ~~Opening a parent document bypassed the command layer~~ — fixed; a
  new `document_id`-scoped `open_parent_document_command`
  (`parent_document_commands.rs`) resolves the absolute path from SQLite
  server-side via a new `parent_document_service::resolve_parent_document_path`,
  mirroring `open_child_medical_certificate`/
  `resolve_child_certificate_path` exactly (rule 70).
  `parent-documents-api.ts`'s `openParentDocument` now takes a
  `documentId` and calls that command — it no longer touches
  `file_path`/`openPath` from the frontend at all. Legacy rows saved
  before this fix (with an absolute `file_path`) keep working
  transparently: `PathBuf::join` on an absolute second argument returns
  that path unchanged, so no migration/backfill was needed.

## Next Recommended Step

`Parent` now has list, create (with document upload), view, document
display, correct document storage/opening, create-from-Child-context
with auto-link, associate-an-existing-parent, full relationship
management (replace/dissociate), and Edit (Steps 9.6.3–9.8) — feature
parity with Children for every CRUD-level operation (`delete_parent`
remains the one deliberate, documented exception — Known Issue #5).
`Employee` (Phases 10.1–10.1.1) has a complete professional profile.
`Class` (Phase 10.2) has its responsible-teacher selection fully wired
to `Employee`'s `TEACHER`+`ACTIVE` filter. `Child ↔ Class` assignment
(Phase 10.3) now closes the loop: `children.class_id` connects the two,
capacity is enforced on both create and update, and every dynamic
statistic Phase 10.2 built (`children_count`/`available_places`,
`ClassesTable`'s "Enfants"/"Places disponibles" columns) reflects real
data end to end. **Every entity dependency chain planned through Phase
10 is now built and tested.** Phase 10.3.1 fixed the one real bug that
had shipped in Phase 10.3: `ChildForm`'s "Classe" dropdown was
unusable (a `page_size` sent above the backend's own cap silently
failed validation on every request) — it is now genuinely working end
to end, not just backend-tested. Phase 10.4 added a wholly independent
new module, Subscription Management: `SubscriptionPlan`/
`ChildSubscription` exist end to end (full plan CRUD including a
genuine "Supprimer", assign-only child subscriptions with a
server-computed `end_date`), with a new `/subscriptions` route and a
new "Abonnement" section on the Child Profile. Phase 10.4.1 filled in
that section for real: a discount/total breakdown now feeds
`amount_paid` (previously an unused, always-`null` column), a
"Renouveler" action creates a fresh subscription without ever touching
the one it renews, and a full "Historique abonnement" table is visible
on every Child Profile. Phase 10.4.2 rounds this out with a "Voir
détail" view and a genuinely professional, printable payment receipt
PDF — the current-subscription card's three actions
(détail/reçu/renouveler) are now all real. Phase 10.5 replaces that
receipt's hardcoded `CRECHE_INFO` header with a real, editable
`creche_settings` singleton at `/settings/creche` — logo included,
falling back to the old defaults for anything left unconfigured. Phase
10.6 adds the daycare-wide Subscription Monitoring page item (4) below
used to describe as "genuinely not started" — it now is: `/subscriptions`
lists every child's current subscription with search/class/status/date
-range filters and 4 statistics cards, all reusing the existing detail/
receipt/renewal UI unchanged; the Subscription Plans list moved to
`/subscriptions/plans`. Phase 10.7 then builds the Payments module item
(1) below used to describe as "later than (1)/(2), no `payments` table
or installment/reconciliation UI exists yet" — a `financial_transactions`
ledger plus real `child_subscriptions.paid_amount`/`remaining_amount`/
`payment_status` tracking now exist, registered atomically via a new
"Paiement" section on the Child Profile; `/finance/transactions` lists
every transaction with Daily/Weekly/Monthly statistics. Phase 10.7.1
then closes the one usability gap Phase 10.7 left in place: paying at
assignment/renewal time itself, not only afterward — "Ajouter un
abonnement" gained "Montant payé" (defaulting to the full total),
registering that first payment atomically by calling Phase 10.7's own
`register_subscription_payment`, never re-implementing it. Phase
10.7.2 then adds the one remaining piece of the payment workflow's own
visibility — the individual payments themselves, not just their
running total: a new "Historique des paiements" section reads the
existing ledger through the existing list query, extended with a
`source_id` filter rather than a second query.

Immediate next steps, roughly in priority order:
(1) **Attendance, Scheduling, or Notifications** — the next major
module, per `CLAUDE.md`'s own "future features" list and the
architecture diagram above. None of the groundwork for any of these
exists yet (no table, no entity) — whichever is chosen next starts from
a clean slate, the same way Phase 10.1 (Employees), Phase 10.2
(Classes), Phase 10.4 (Subscriptions), Phase 10.5 (Settings), and Phase
10.7 (Finance) each did.
(1b) Smaller, lower-priority Finance polish new to Phase 10.7: no
manual "add transaction" form (the spec only asked for a read-only
list this phase — every transaction today is auto-created by a
subscription payment); `source_type = EMPLOYEE_PAYMENT`/`OTHER` exist
in the schema/enum but have no producing UI yet (payroll is a natural
future consumer); no category management UI (the 7 seeded defaults are
fixed, read-only); no "Cancelled" option anywhere that would need a
matching payment-status filter; the Financial Transactions table has
no sortable columns (not requested, same reasoning Phase 10.6 already
documented for its own monitoring table). A daycare with real
pre-Phase-10.7 payment history has every existing subscription
backfilled as `UNPAID` (see this phase's own `DEVELOPMENT_LOG.md`
entry) — an administrator who needs to reconcile genuinely-already
-received historical payments would re-enter them through the same
"Enregistrer un paiement" flow; no bulk-reconciliation tool exists for
that scenario.
(2) Smaller, lower-priority Settings polish new to Phase 10.5: the
`/settings` nav entry now points straight at `/settings/creche` since
that is the only sub-page today — if more Settings sub-sections are
ever added, this would need a real hub/tab structure instead; no
"remove logo" action beyond picking a replacement (mirrors
`EmployeePhotoField`'s own "Retirer" being a pending-selection-only
undo, not a permanent-delete action — the same scope this phase's own
logo spec asked for).
(3) Smaller, lower-priority Subscriptions polish new to Phase 10.4.1/
10.4.2: no "Cancelled" action anywhere in the UI yet (the
`ChildSubscriptionStatus` enum/column exist, but nothing sets a row to
`CANCELLED`); no "subscribers of this plan" list on
`SubscriptionPlanDetailPage` (unlike `ClassDetailPage`'s roster, not
requested in any subscriptions phase so far); no "Voir détail"/
"Imprimer reçu" on the History table's *past* rows (only the current
subscription has these actions today — a natural, not-yet-requested
extension). The "near expiry" warning window (`NEAR_EXPIRY_DAYS` in
`subscription-format.ts`) is now a spec'd 5 days (Phase 10.6, was a
documented 7-day default before) — a real Settings module now exists
and this could still become one of its fields instead of a hardcoded
constant, if the daycare ever wants it tunable.
(4) **Subscription monitoring page + filters/statistics — done in
Phase 10.6.** `/subscriptions` now shows every child's current
subscription with search/class/status/date-range filters and 4
statistics cards (Total/Actifs/Expirent bientôt/Expirés), backed by a
new `list_child_subscriptions_overview` repository query. Deliberately
**not** built in this phase: counts by plan/type, or any
revenue-style total from `amount_paid` — the spec named exactly the
columns/filters/statistics above and nothing about money aggregation,
so that stays a candidate for a future Payments-adjacent phase instead
of being guessed at here. A "Cancelled" filter option was likewise not
added to the monitoring page's status filter (mirrors item (3) above —
no UI anywhere sets a subscription to `CANCELLED` yet, so filtering by
it would have no way to ever produce a match).
(5) Smaller, lower-priority Class polish: the `ClassForm` teacher
-dropdown limitation when an assigned teacher later goes `INACTIVE`
(documented in `class-form.tsx`); no "Supprimer" button
(`useDeleteClass` exists, mirroring `useDeleteEmployee`, unconsumed —
Phase 10.4's own `SubscriptionPlansPage` is proof this is a small lift
whenever it's wanted).
(6) Smaller, lower-priority Employee polish: no "Supprimer" button yet
(`useDeleteEmployee` exists, mirroring `useDeleteParent`, but has no
consumer — same open question as Known Issue #5 for a third entity
now, compounded by `status = INACTIVE` now being the *intended*
lifecycle path); no document *replacement/removal* UI beyond
picking a new file in `EmployeeForm`.
(7) Smaller, lower-priority Parent polish (unchanged from before this
phase): showing the linked parent's name inline on the Child Profile
row instead of only behind "Voir"; a `ParentDetailPage`-side view of
which children a parent is linked to (`getParentChildren` wrapped
since Step 9.7.1, still no consumer).
(8) Smaller, lower-priority Class/Child polish new to Phase 10.3: if a
class's assigned teacher later goes `INACTIVE`, nothing currently warns
that class's children or blocks new assignments to it beyond the
capacity check — `validate_teacher` only re-runs when the class itself
is edited, not when a child is assigned to it (out of this phase's
scope, not attempted); `children.group_name` (the free-text legacy
field, Known Issue #2) remains untouched and un-migrated into
`class_id` — a data-migration decision this phase deliberately left
for whoever wants it.
(9) **Payments — a distinct future module, later than (4).** Per
`CLAUDE.md`'s roadmap and the explicit "Payments later" ordering
reconfirmed at the last checkpoint: `child_subscriptions.amount_paid`
is real, populated data as of Phase 10.4.1, and the receipt PDF (Phase
10.4.2) already prints a "Reste à payer" line structured for partial
payment — but there is still no `payments` table, no partial-payment/
installment tracking, and no reconciliation UI — a Payments module
would consume `amount_paid` as its "amount owed" reference point, not
replace it.

Known Issues #1 (child card phone number vs. rule 75), #4 (activity
feed has no edit/update type), and #5 (`delete_parent`/now also
`delete_employee` are hard deletes, unlike Children) remain open
decisions independent of whichever step comes next — none blocks it.
Former Known Issues #6/#7 (parent document storage/opening) were
resolved by Step 9.6.8 — see "Resolved by Step 9.6.8" above.

---

**Superseding note, added 2026-09-29 (read this instead of trusting
item (9) above, which is now stale):** everything above this line
predates Phase 10.5 and describes the state as it stood back then —
kept as a historical record, not current guidance. **Payments is no
longer a future module: it shipped as Phases 10.7/10.7.1/10.7.2**
(`financial_transactions` ledger, `child_subscriptions.paid_amount`/
`remaining_amount`/`payment_status`, pay-at-assignment, per-subscription
payment history). The actually-current priority list, reconfirmed at
this checkpoint, is:

1. **No feature work is queued.** Do not assume Attendance,
   Scheduling, Notifications, or Reports without asking the user which
   one (if any) to start — `CLAUDE.md` rule 14 ("do not start future
   phases unless explicitly requested") applies here as much as ever.
2. If the user instead wants to act on the 2026-09-29 Health Audit,
   the fixes are ranked in `DEVELOPMENT_LOG.md`'s own checkpoint entry
   for that date — the cheapest, safest ones first are: enabling
   `foreign_keys` in the test helper (Known Issue #7 above), removing
   the two unused dependencies (#9), and resolving the three orphaned
   delete hooks one way or the other (#8). Route-based code splitting
   (#6) and the `toErrorMessage` duplication (#10) are larger, more
   deliberate undertakings that deserve their own explicit go-ahead.
3. Every smaller polish item listed in (2)/(3)/(5)/(6)/(7)/(8) above
   (pre-Phase-10.5) is still accurate and still open — none of it was
   touched by Phases 10.5 through 10.7.2 or by this checkpoint.

---

**Second superseding note, added 2026-09-29 (Phase 11 shipped after
the note above):** item (1) immediately above is now stale in one
respect — **Attendance is no longer an unstarted candidate: it shipped
as Phase 11** (Manual + Barcode Scanner, `attendance_records` table,
`/attendance` + `/attendance/history`; full detail in the "Phase 11"
section near the top of this file). Nothing else in items (1)–(3)
changed: no Health Audit finding was acted on, Scheduling/
Notifications/Reports remain unstarted, and CLAUDE.md rule 14 still
applies — the next session should ask the user before assuming any of
them.

---

**Third superseding note, added 2026-09-30 (Health Audit Cleanup
shipped after the note above):** item (2) two notes back is now
partly stale — 3 of its 4 Health Audit findings were acted on this
pass (test FK pragma parity, the 2 unused dependencies, and the 3
orphaned delete hooks — all resolved by deletion, not by wiring up new
"Supprimer" buttons, per an explicit user decision since these are
real, undoable hard deletes). The 2 remaining, larger findings (route
-based code splitting; `toErrorMessage` duplication) were deliberately
left untouched, exactly as previously flagged as "deserving their own
explicit go-ahead." Full detail in the "Health Audit Cleanup —
2026-09-30" section near the top of this file. No new feature module
was started — CLAUDE.md rule 14 still applies for whatever comes next.

---

## Executive Dashboard — 2026-11-07

- Existing "Tableau de bord" upgraded in place: 6 KPIs, enrollment trend (3/6/12 months), weekly attendance, group distribution (SVG), financial summary, alerts, quick actions, recent registrations, recent activity (admin only), upcoming birthdays. Real data only, read-only, no migration, no polling.
- Evidence: Rust 1054/1054, vitest 25/25, tsc clean, build clean. Not run: `tauri build`, any GUI/visual check, Windows, hardware performance. `npm audit`: 19 advisories, no dependency changed by this work.
- Next action: owner review and manual visual acceptance; no new phase started. Nothing committed (no git repository).
