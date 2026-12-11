-- Migration 0017: Audit Log & User Activity Tracking (Phase 16.2).
--
-- One brand-new, independent table — `audit_logs` — referencing
-- `users.id` for traceability back to the authenticated actor, but
-- never relying on that join alone: `username_snapshot`/
-- `full_name_snapshot` freeze the actor's identity *as it was at the
-- moment of the action*, so a later username change or deactivation
-- never rewrites or obscures history. No `ON DELETE` clause is
-- declared (the default, `NO ACTION`): there is no delete path for
-- `users` at all (only soft `is_active` disable), so this is never
-- actually exercised, but it keeps the FK honest and guarantees audit
-- history can never be destroyed by a future user-lifecycle change —
-- the same "FK is never actually exercised but kept honest" precedent
-- `classes.teacher_id` (migration 0007) already established.
--
-- Append-only by design: there is no `update_audit_log`/
-- `delete_audit_log` command anywhere in this project, and none is
-- ever added — this migration does not even need to defend against
-- it structurally (an admin console could still issue raw SQL, but
-- nothing in this application's own UI/IPC surface can).
CREATE TABLE audit_logs (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users (id),
    username_snapshot TEXT NOT NULL,
    full_name_snapshot TEXT NOT NULL,
    action TEXT NOT NULL CHECK (action IN (
        'CREATE', 'UPDATE', 'DELETE', 'ACTIVATE', 'DEACTIVATE',
        'PAYMENT_REGISTERED',
        'SUBSCRIPTION_CREATED', 'SUBSCRIPTION_RENEWED', 'SUBSCRIPTION_UPDATED',
        'ATTENDANCE_CREATED', 'ATTENDANCE_UPDATED', 'ATTENDANCE_CHECK_IN', 'ATTENDANCE_CHECK_OUT',
        'PLANNING_CREATED', 'PLANNING_UPDATED', 'PLANNING_DELETED',
        'USER_CREATED', 'USER_UPDATED', 'USER_ACTIVATED', 'USER_DEACTIVATED',
        'PERMISSIONS_UPDATED', 'PASSWORD_RESET',
        'SETTINGS_UPDATED'
    )),
    -- A deliberately smaller, closed set than the full permission
    -- `Module` enum (migration 0016/`models/permission.rs`) — this is
    -- a *different* classification (which business area a mutation
    -- belongs to for audit purposes), not the customizable-access
    -- matrix. `REPORTS`/`NOTIFICATIONS` are intentionally absent here:
    -- neither has a mutating operation this phase audits.
    module TEXT NOT NULL CHECK (module IN (
        'CHILDREN', 'PARENTS', 'EMPLOYEES', 'CLASSES', 'SUBSCRIPTIONS',
        'ATTENDANCE', 'FINANCE', 'PLANNING', 'USERS', 'SETTINGS'
    )),
    -- Free-text, deliberately not `CHECK`-constrained: a short,
    -- human-facing descriptor of what kind of record was affected
    -- (`"CHILD"`, `"CHILD_SUBSCRIPTION"`, `"SCHEDULE_ENTRY"`, ...),
    -- informational only — never joined, never relied on for
    -- authorization. `entity_id`/`entity_label` are both nullable:
    -- some audited actions (e.g. a settings update) have no single
    -- row id that makes sense to show.
    entity_type TEXT,
    entity_id INTEGER,
    entity_label TEXT,
    -- A short, optional human summary (e.g. "Montant: 12000 DA" or
    -- "Finance: Aucun accès → Lecture") — never a full object dump,
    -- never a document/file/medical-note value, never a password or
    -- password hash.
    details TEXT,
    -- RFC3339 UTC timestamp, same convention as every other table in
    -- this project (rule 32).
    created_at TEXT NOT NULL
);

-- Backs the default "newest first" listing and the date-range filter.
-- A single-column index is enough here (rule: do not over-index on
-- HDD-backed storage) — ties within the same `created_at` second
-- resolve naturally through `id` (the table's own `INTEGER PRIMARY
-- KEY`/rowid), which SQLite can read without a second index.
CREATE INDEX idx_audit_logs_created_at ON audit_logs (created_at);

-- Backs the "User" filter.
CREATE INDEX idx_audit_logs_user_id ON audit_logs (user_id);

-- Backs the "Module" filter.
CREATE INDEX idx_audit_logs_module ON audit_logs (module);

-- Backs the "Action" filter.
CREATE INDEX idx_audit_logs_action ON audit_logs (action);
