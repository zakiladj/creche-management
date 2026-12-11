-- Migration 0012: Smart Attendance System (Phase 11).
--
-- A brand-new, independent table — `attendance_records` — referencing
-- two already-existing tables (`children`, `classes`) by foreign key.
-- No existing table's schema, column meaning, or data is touched.
--
-- `class_id` is captured on the record itself, not always re-derived
-- from `children.class_id` at read time — the same "historically
-- locked in" reasoning migration 0009 already established for
-- `child_subscriptions.amount_paid`: a child reassigned to a new class
-- later must never have their past attendance silently reattributed.
-- No `ON DELETE` clause on either FK (default `NO ACTION`) — the same
-- choice `classes.teacher_id` (migration 0007) already made; children
-- are archived, never hard-deleted, so this is never actually
-- exercised, but declaring it explicitly keeps the FK honest.
--
-- `created_by`/`updated_by` are included even though no auth system
-- exists yet (always `NULL` today) — the same forward-compatible
-- convention `financial_transactions` (migration 0011) already
-- established, so a future auth phase needs no further migration here.
CREATE TABLE attendance_records (
    id INTEGER PRIMARY KEY,
    child_id INTEGER NOT NULL REFERENCES children (id),
    class_id INTEGER REFERENCES classes (id),
    -- ISO-8601 date (YYYY-MM-DD), same convention as every other
    -- date-only column in this project (rule 32).
    date TEXT NOT NULL,
    status TEXT NOT NULL CHECK (status IN ('PRESENT', 'ABSENT', 'LATE', 'EXCUSED')),
    method TEXT NOT NULL CHECK (method IN ('MANUAL', 'BARCODE')),
    -- RFC3339 UTC timestamp, nullable — an ABSENT/EXCUSED record has
    -- no check-in moment.
    check_in_time TEXT,
    notes TEXT,
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- The real mechanism behind "one attendance record per child per day,
-- cannot create a duplicate" — a database-level guarantee, not just an
-- application-level check a race condition could slip past. Also the
-- natural index for the barcode scan's own "does this child already
-- have a record today?" lookup and the duplicate-prevention check in
-- `create_attendance`.
CREATE UNIQUE INDEX idx_attendance_records_child_date ON attendance_records (child_id, date);

-- Backs "load attendance for this date" (the Manual Attendance page's
-- own daily view) and date-range filtering on the History page.
CREATE INDEX idx_attendance_records_date ON attendance_records (date);

-- Backs "load attendance for this class" filtering.
CREATE INDEX idx_attendance_records_class_id ON attendance_records (class_id);
