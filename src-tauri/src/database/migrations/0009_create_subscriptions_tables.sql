-- Migration 0009: create the Subscription Management module's database
-- foundation (Phase 10.4) — `subscription_plans` (reusable templates,
-- e.g. "Abonnement Mensuel Standard") and `child_subscriptions` (one
-- child's actual subscription history, e.g. "Ahmed is subscribed to
-- Mensuel Standard from 01/09/2026 to 30/09/2026"). These are
-- deliberately two separate tables, never merged: a plan is a template
-- reused by many children over time, a child subscription is one
-- concrete assignment of a child to a plan for one date range — the
-- same "reusable template vs. concrete assignment" split this project
-- already draws between `classes` (a template-like entity) and
-- `child_subscriptions` (a per-child, per-period record), or between
-- `subscription_plans` and every child who has ever subscribed to one.
--
-- Field names are English internally per project rule 5.
--
-- `children`/`parents` are completely untouched by this migration — no
-- column, index, or constraint on either table is added, changed, or
-- removed.
--
-- `subscription_plans.subscription_type` is a closed, bounded set —
-- the business requirement that introduced this table named an exact
-- list (Mensuel/Trimestriel/Semestriel/Annuel/Autre) *including* an
-- explicit "Autre" catch-all, the same signal that made
-- `employees.employee_type` a real enum+CHECK column rather than free
-- `TEXT` (unlike `classes.level`/`child_parents.relation`, which were
-- only ever given as *examples*, with no catch-all named at all). So
-- this column gets the same enum+CHECK shape as `employee_type`, not
-- the free-`TEXT` shape of `level`.
--
-- `subscription_plans.status` (`ACTIVE`/`INACTIVE`) lets a plan be
-- retired from being offered to new children without losing the
-- historical `child_subscriptions` rows that already reference it —
-- mirroring `employees.status`'s own "never hard-delete to represent
-- 'no longer offered'" reasoning. Deleting a plan outright (the
-- "Supprimer" action this phase's own UI spec asks for) remains a
-- separate, genuine hard delete, exactly like `delete_employee`/
-- `delete_class` — a plan currently referenced by any
-- `child_subscriptions` row cannot be deleted (see the FK below), the
-- same "NO ACTION blocks the delete" protection `classes.teacher_id`
-- already relies on for employees.
--
-- `child_subscriptions.status` is only ever `ACTIVE` or `CANCELLED` —
-- an explicit admin action, not an automatically-computed "EXPIRED"
-- state. Whether a subscription's date range has already elapsed is a
-- purely *derived* fact (`end_date < today`), computed for display
-- only, the same "never store what can be computed from data already
-- on hand" rule this project already applies to a child's age (rule
-- 47) — no cron, no background job, no stored `EXPIRED` value.
--
-- `child_subscriptions.end_date` is never supplied by the caller: it
-- is always `start_date + subscription_plans.duration_days`, computed
-- server-side (`child_subscription_repository::compute_end_date`, via
-- SQLite's own `date()` function — no date/time crate needed, the same
-- "SQLite computes dates" convention already used for
-- `created_at`/`updated_at` via `strftime`) — the same
-- "backend-generated, never hand-entered" treatment this project
-- already gives `registration_number` (rule 51).
--
-- Relationships:
-- `child_subscriptions.child_id → children.id` uses `ON DELETE
-- CASCADE`: a child's subscription history has no independent meaning
-- once the child row itself is gone — the same reasoning already
-- applied to `child_parents.child_id`/`parent_documents.parent_id`
-- (migration 0004). In practice children are archived, never hard
-- deleted (rule 38), so this cascade is a safety net, not an
-- everyday occurrence.
-- `child_subscriptions.subscription_id → subscription_plans.id` has
-- **no** `ON DELETE` clause (SQLite's default "NO ACTION"), the exact
-- same choice migration 0007 made for `classes.teacher_id →
-- employees.id`: it blocks deleting a plan that any child has ever
-- been subscribed to, protecting that historical record rather than
-- silently destroying or orphaning it.
--
-- `amount_paid` is nullable and, this phase, has no input anywhere in
-- the UI to set it — the "Ajouter un abonnement" dialog this phase's
-- own spec describes only ever asks for a plan and a start date, never
-- a paid amount (Payments is explicitly out of scope this phase). It
-- stays `NULL` until a future Payments module populates it, the same
-- "nothing meaningful to write yet" reasoning already documented for
-- `classes.created_by`/`updated_by`.
--
-- `created_by`/`updated_by` on both tables are nullable `TEXT`,
-- always `NULL` today — this project has no user/auth system, the same
-- convention `classes` already established.
--
-- created_at / updated_at are stored as RFC3339 UTC timestamp TEXT,
-- the same convention as every other table in this project (rule 32).
CREATE TABLE subscription_plans (
    id INTEGER PRIMARY KEY,
    title TEXT NOT NULL,
    subscription_type TEXT NOT NULL CHECK (
        subscription_type IN ('MONTHLY', 'QUARTERLY', 'BIANNUAL', 'ANNUAL', 'OTHER')
    ),
    duration_days INTEGER NOT NULL,
    price REAL NOT NULL,
    registration_fee REAL,
    books_fee REAL,
    description TEXT,
    status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'INACTIVE')),
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_subscription_plans_title ON subscription_plans (title);
CREATE INDEX idx_subscription_plans_status ON subscription_plans (status);

CREATE TABLE child_subscriptions (
    id INTEGER PRIMARY KEY,
    child_id INTEGER NOT NULL REFERENCES children (id) ON DELETE CASCADE,
    subscription_id INTEGER NOT NULL REFERENCES subscription_plans (id),
    start_date TEXT NOT NULL,
    end_date TEXT NOT NULL,
    amount_paid REAL,
    status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'CANCELLED')),
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_child_subscriptions_child_id ON child_subscriptions (child_id);
CREATE INDEX idx_child_subscriptions_subscription_id ON child_subscriptions (subscription_id);
