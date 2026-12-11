-- Migration 0007: create the Classes/Groups module's database
-- foundation (`classes`) — Phase 10.2, the first entity that depends on
-- both `employees` (Phase 10.1) and the existing `children`/`parents`
-- foundation, but deliberately does *not* touch `children` itself:
-- there is no child↔class assignment mechanism yet (explicitly out of
-- scope for this phase), so `children` is left completely untouched by
-- this migration.
--
-- Field names are English internally per project rule 5.
--
-- `teacher_id` is a required foreign key into `employees` — "the
-- responsible teacher must come from Employees" is a hard requirement,
-- not an optional one, so this column is NOT NULL. No `ON DELETE`
-- clause is specified, which makes SQLite enforce its default "NO
-- ACTION" behavior: deleting an employee who is still a class's
-- responsible teacher is rejected at the database level rather than
-- silently orphaning the reference. The *stronger* rule — that the
-- referenced employee must specifically be `employee_type = 'TEACHER'`
-- AND `status = 'ACTIVE'` — cannot be expressed as a plain foreign key
-- (SQLite FKs only check existence, not business conditions on the
-- referenced row), so that half is enforced by `class_service.rs`
-- instead, the same way this project already layers business rules a
-- database constraint can't express (see `child_parent_service.rs`'s
-- own precedent for this).
--
-- `level` stays free `TEXT`, deliberately not a closed enum: the
-- request that introduced this table called "Petite section"/"Moyenne
-- section"/"Grande section"/"TAHDIRI" *examples*, the same "examples,
-- not an exhaustive list" wording already used for
-- `child_parents.relation` (which also stayed free `TEXT`) — unlike
-- `employee_type`/`status`, which were given as closed, exhaustive
-- lists and got real `CHECK` constraints.
--
-- `capacity` is a plain integer; "available places" is deliberately
-- *not* a column here (per this phase's own "do not store
-- place_disponible permanently" instruction) — it is computed on read,
-- in `class_service.rs`, from `capacity` minus however many children
-- are currently assigned (always `0` today, since no assignment
-- mechanism exists yet).
--
-- `created_by`/`updated_by` are nullable `TEXT` placeholders: this
-- project has no user/auth system yet (no login, no users table,
-- single-operator desktop app), so there is no real value to populate
-- them with today. They exist so a future multi-user/auth phase can
-- start writing to them without a schema change — never populated with
-- invented data in the meantime.
--
-- created_at / updated_at are stored as RFC3339 UTC timestamp TEXT, the
-- same convention as every other table in this project (rule 32).
CREATE TABLE classes (
    id INTEGER PRIMARY KEY,
    teacher_id INTEGER NOT NULL REFERENCES employees (id),
    name TEXT NOT NULL,
    level TEXT NOT NULL,
    capacity INTEGER NOT NULL,
    description TEXT,
    school_year TEXT NOT NULL,
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_classes_teacher_id ON classes (teacher_id);
CREATE INDEX idx_classes_school_year ON classes (school_year);
