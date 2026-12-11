-- Migration 0014: Weekly Class Scheduling Foundation (Phase 13.1).
--
-- A brand-new, independent table — `schedule_entries` — referencing
-- two already-existing tables (`classes`, `employees`) by foreign
-- key. No existing table's schema, column meaning, or data is touched.
--
-- Actual calendar dates are stored (`schedule_date`), not a recurring
-- weekday — the same "store actual dates" convention this project
-- already uses for `attendance_records.date` (migration 0012), for
-- the same reasons: straightforward historical accuracy, straight-
-- forward "selected week" filtering, and no ambiguous recurring
-- -weekday semantics to resolve later. A recurring-schedule engine is
-- an explicit non-goal of this phase (and of this table's design).
--
-- `start_time`/`end_time` are zero-padded 24-hour `HH:MM` text — this
-- project's first user-entered time-of-day value (unlike
-- `attendance_records.check_in_time`/`check_out_time`, which are full
-- RFC3339 timestamps recorded automatically, never picked by the
-- user). Zero-padded `HH:MM` compares correctly with plain `<`/`>` as
-- TEXT, so the overlap/conflict query below needs no numeric
-- conversion.
--
-- `employee_id` is NOT NULL: the business objective lists "classe /
-- activité / date / heure de début / heure de fin / responsable" as
-- the entry's core fields with no "optional" qualifier (only the
-- trailing "note" is explicitly optional) — a schedule entry always
-- names exactly one responsible employee. Enforced here at the
-- database level and again, with a stricter "must currently be
-- ACTIVE" rule, by the service layer
-- (`schedule_entry_service::validate_responsible_employee`).
-- Deliberately not restricted to `employee_type = 'TEACHER'` — unlike
-- `classes.teacher_id` (migration 0007) — a daycare activity may
-- reasonably be run by any active staff member, not only a teacher.
--
-- No `ON DELETE` clause on either FK (default `NO ACTION`) — the same
-- choice `classes.teacher_id`/`attendance_records.child_id` already
-- made: deleting a `class` or `employee` still referenced by a
-- schedule entry is rejected by SQLite's own foreign-key enforcement
-- (`PRAGMA foreign_keys = ON`, rule 34), never a silent orphan.
--
-- `created_by`/`updated_by` are included even though no auth system
-- exists yet (always `NULL` today) — the same forward-compatible
-- convention `financial_transactions`/`attendance_records` already
-- established.
--
-- Historical integrity, disclosed: if a class or employee's name is
-- changed later, a schedule entry's displayed class/employee name
-- changes with it (no historical name snapshot is taken) — the same
-- limitation Phase 12.2's Subscription/Payment Reports already
-- disclosed for `child_subscriptions`'s lack of a historical class
-- column. Not attempted here either; a genuine future requirement,
-- not a default.
CREATE TABLE schedule_entries (
    id INTEGER PRIMARY KEY,
    class_id INTEGER NOT NULL REFERENCES classes (id),
    employee_id INTEGER NOT NULL REFERENCES employees (id),
    activity_name TEXT NOT NULL,
    -- ISO-8601 date (YYYY-MM-DD), same convention as every other
    -- date-only column in this project (rule 32).
    schedule_date TEXT NOT NULL,
    -- Zero-padded 24-hour "HH:MM".
    start_time TEXT NOT NULL,
    end_time TEXT NOT NULL,
    note TEXT,
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Backs the weekly view's own "selected week" query
-- (`schedule_date BETWEEN ? AND ?`) — the single most frequent query
-- this table will ever serve, and the half of the conflict-detection
-- query that narrows to one specific date.
CREATE INDEX idx_schedule_entries_date ON schedule_entries (schedule_date);

-- Backs the "Classe" filter and the conflict-detection query's own
-- "same class" half.
CREATE INDEX idx_schedule_entries_class_id ON schedule_entries (class_id);

-- Backs the "Employé" filter and the conflict-detection query's own
-- "same employee" half.
CREATE INDEX idx_schedule_entries_employee_id ON schedule_entries (employee_id);
