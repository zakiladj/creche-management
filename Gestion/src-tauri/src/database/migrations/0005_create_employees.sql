-- Migration 0005: create the Employees module's database foundation
-- (`employees`) — Phase 10.1, the foundation a future Class/Groups
-- module will need to assign a responsible teacher.
--
-- Field names are English internally per project rule 5.
--
-- `employees` has no status/lifecycle column, the same deliberate
-- schema decision already made for `parents` in migration 0004 — this
-- phase only requires a hard `delete_employee` (see
-- `employee_repository.rs`), not an archived state.
--
-- `employee_type` is a closed, bounded set — unlike
-- `child_parents.relation`/`parent_documents.document_type` (left open
-- TEXT on purpose, since those were only ever given as examples), the
-- business requirement that introduced this table named an exact list
-- (Teacher/Reception/Aide/Cleaning/Director/Other, the last one an
-- explicit catch-all for future expansion) — the same shape
-- `children.gender`/`children.status` already use, so this column gets
-- a CHECK constraint too, enforced at the database level, not only the
-- service layer.
--
-- created_at / updated_at are stored as RFC3339 UTC timestamp TEXT, the
-- same convention as every other table in this project (rule 32).
CREATE TABLE employees (
    id INTEGER PRIMARY KEY,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    phone TEXT NOT NULL,
    email TEXT,
    address TEXT,
    employee_type TEXT NOT NULL CHECK (
        employee_type IN ('TEACHER', 'RECEPTION', 'AIDE', 'CLEANING', 'DIRECTOR', 'OTHER')
    ),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_employees_last_name ON employees (last_name);

-- Supports filtering employees by type efficiently — needed by a future
-- Class/Groups module to list only Teachers when assigning a
-- responsible teacher to a class (this phase's own "must remain
-- compatible with future expansion" / "teachers can be filtered easily"
-- requirements).
CREATE INDEX idx_employees_employee_type ON employees (employee_type);
