-- Migration 0015: In-App Notifications Foundation (Phase 14.1).
--
-- A brand-new, independent table — `notifications` — with no foreign
-- key at all: `entity_id` is a polymorphic reference (its meaning
-- depends on `entity_type`), the same "no FK on a polymorphic
-- reference" reasoning `financial_transactions.source_id` (migration
-- 0011) already established. No existing table's schema, column
-- meaning, or data is touched. Notification *generation* only ever
-- READS other tables (`children`, `child_subscriptions`) — it never
-- writes to them.
--
-- `entity_type` is deliberately a narrow, closed set today (`CHILD`
-- only) rather than speculatively wide — a future notification
-- producer that needs a new navigable entity type adds it via a new
-- migration when it actually exists, never by widening this CHECK
-- ahead of a real need.
--
-- `unique_key` is the idempotency mechanism this phase's own spec
-- requires: a `UNIQUE` index (see below) means
-- `INSERT ... ON CONFLICT(unique_key) DO NOTHING` can never create a
-- duplicate row for the same underlying business condition, no matter
-- how many times `refresh_notifications` runs — enforced by SQLite
-- itself, not just application-level care.
--
-- `is_read`/`read_at` and `dismissed_at` are two deliberately
-- independent pieces of state (per this phase's own "keep dismissal
-- separate from read state" instruction) — marking something read
-- never dismisses it, and dismissing something never un-reads or
-- deletes it; both are durable history, never erased.
CREATE TABLE notifications (
    id INTEGER PRIMARY KEY,
    notification_type TEXT NOT NULL CHECK (notification_type IN ('SUBSCRIPTION', 'PAYMENT', 'ATTENDANCE', 'PLANNING', 'SYSTEM')),
    severity TEXT NOT NULL CHECK (severity IN ('INFO', 'WARNING', 'CRITICAL')),
    title TEXT NOT NULL,
    message TEXT NOT NULL,
    -- Polymorphic "what this is about," for safe click-through
    -- navigation only — never joined, never a real foreign key.
    entity_type TEXT CHECK (entity_type IN ('CHILD')),
    entity_id INTEGER,
    -- The idempotency key — see this file's own top-of-file note.
    unique_key TEXT NOT NULL,
    is_read INTEGER NOT NULL DEFAULT 0 CHECK (is_read IN (0, 1)),
    created_at TEXT NOT NULL,
    read_at TEXT,
    dismissed_at TEXT
);

-- The real mechanism behind "refreshing never duplicates an alert" —
-- a database-level guarantee, not just an application-level check a
-- race condition could slip past (the same "UNIQUE index is the real
-- mechanism" precedent `idx_attendance_records_child_date`, migration
-- 0012, already established).
CREATE UNIQUE INDEX idx_notifications_unique_key ON notifications (unique_key);

-- Backs the unread-count `COUNT` query and the "Non lus"/"Lus" list
-- filter — both must never require scanning the whole table.
CREATE INDEX idx_notifications_is_read ON notifications (is_read);

-- Backs the notification feed's own default sort (most recent first)
-- and any future date-range filtering.
CREATE INDEX idx_notifications_created_at ON notifications (created_at);

-- Backs the "Type" filter and the generator's own per-type lookups
-- (e.g. resolving which existing SUBSCRIPTION alerts are now stale).
CREATE INDEX idx_notifications_notification_type ON notifications (notification_type);
