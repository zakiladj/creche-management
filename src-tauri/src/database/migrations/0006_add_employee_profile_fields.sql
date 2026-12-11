-- Migration 0006: extend `employees` with administrative/HR profile
-- fields (Phase 10.1.1) — upgrading the entity created in migration
-- 0005, not creating a new one.
--
-- Purely additive: every new column is nullable (or, for `status`,
-- NOT NULL with a constant DEFAULT), so this migration never rewrites
-- or discards a single existing row. `ALTER TABLE ... ADD COLUMN` is
-- SQLite's own supported mechanism for exactly this ("Do not destroy
-- existing data").
--
-- Reversibility: this project's migration system (`migrations.rs`) has
-- been forward-only since migration 1 — there is no down/rollback
-- mechanism for any of migrations 0001-0005 either, so "reversible if
-- the project convention supports it" resolves to "no such convention
-- exists." The safest available equivalent was chosen instead: every
-- new column here is additive and nullable (never NOT NULL without a
-- default, never a data transformation), so undoing this migration —
-- if ever needed — would itself be a plain forward migration
-- (`ALTER TABLE employees DROP COLUMN ...`, supported by modern
-- SQLite) rather than a destructive rewrite.
--
-- `employee_type`'s existing CHECK constraint (migration 0005) is left
-- completely untouched — no new type values were requested, and
-- renaming an already-shipped value would both violate "do not remove
-- existing values" and require rewriting existing rows for no reason.

-- Personal
ALTER TABLE employees ADD COLUMN secondary_phone TEXT;
-- Path to the employee's profile photo, resized/re-encoded and stored
-- on disk exactly like `children.photo_path` (rule 33/57/67) — never a
-- SQLite BLOB. Absolute path, matching `children.photo_path`'s own
-- convention (unlike the *relative* convention used for certificate
-- -style single documents further below).
ALTER TABLE employees ADD COLUMN photo_path TEXT;

-- Professional / HR
ALTER TABLE employees ADD COLUMN salary REAL;
ALTER TABLE employees ADD COLUMN level TEXT;
-- ISO-8601 `YYYY-MM-DD` text, same convention as every other date-only
-- column in this project (rule 32). Nullable: existing employees have
-- no recorded hire date yet, and backfilling one would be inventing
-- data this migration has no authority to invent.
ALTER TABLE employees ADD COLUMN hire_date TEXT;
-- Lifecycle status (rule: never hard-delete an employee to mark them
-- inactive — same reasoning already applied to `children.status`,
-- migration 0001). DEFAULT 'ACTIVE' backfills every existing row
-- automatically and correctly: an employee that already existed before
-- this migration ran was, by definition, active.
ALTER TABLE employees ADD COLUMN status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'INACTIVE'));
-- Optional badge/timeclock identifier. Deliberately plain TEXT with no
-- CHECK constraint (no fixed format was specified) but enforced unique
-- via a separate index below — `ALTER TABLE ADD COLUMN` cannot carry an
-- inline UNIQUE constraint, only a `CREATE UNIQUE INDEX` can.
ALTER TABLE employees ADD COLUMN barcode_code TEXT;

-- Documents — single-file-per-field, same path+original-name pair
-- pattern already used for `children.medical_certificate_path`/
-- `medical_certificate_name` (rule 68): the stored path is *relative*
-- to the app-local data directory, never absolute, so a fetched
-- `Employee` never leaks local filesystem structure; only the name is
-- safe to display.
ALTER TABLE employees ADD COLUMN identity_document_path TEXT;
ALTER TABLE employees ADD COLUMN identity_document_name TEXT;
ALTER TABLE employees ADD COLUMN diploma_path TEXT;
ALTER TABLE employees ADD COLUMN diploma_name TEXT;

-- SQLite's own UNIQUE index already treats multiple NULLs as distinct
-- (does not conflict), so no employee needs a barcode assigned for this
-- constraint to hold.
CREATE UNIQUE INDEX idx_employees_barcode_code ON employees (barcode_code);

-- Supports the explicit future requirement: "provide an easy way to
-- query all active teachers" (`employee_type = 'TEACHER' AND status =
-- 'ACTIVE'`) — a future Class module's own lookup, backed by an index
-- from day one.
CREATE INDEX idx_employees_status ON employees (status);
