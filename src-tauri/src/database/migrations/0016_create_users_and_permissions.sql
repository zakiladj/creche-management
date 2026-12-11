-- Migration 0016: Users, Authentication & Role-Based Access Control
-- (Phase 16.1).
--
-- Two brand-new, independent tables — `users` and `user_permissions` —
-- referencing nothing else in the schema (no existing table's column
-- meaning or data changes). `users.password_hash` stores only an
-- Argon2id hash, generated/verified exclusively in the Rust backend
-- (`services/auth_service.rs`); plaintext is never written anywhere.
--
-- `role` is a closed 2-value set: `ADMIN` (always full access, never
-- gated by `user_permissions`) and `ASSISTANT` (access controlled
-- entirely by its own `user_permissions` rows). Users are soft
-- -disabled via `is_active`, the same "archive, never hard-delete"
-- convention this project already established for `children`/
-- `employees` — there is no delete command for a user.
CREATE TABLE users (
    id INTEGER PRIMARY KEY,
    full_name TEXT NOT NULL,
    username TEXT NOT NULL,
    password_hash TEXT NOT NULL,
    role TEXT NOT NULL CHECK (role IN ('ADMIN', 'ASSISTANT')),
    is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Usernames are the login identifier and must be unique — the real,
-- database-level mechanism behind "username already exists," not just
-- an application-level check a race condition could slip past (the
-- same "UNIQUE index is the real mechanism" precedent
-- `idx_attendance_records_child_date`/`idx_notifications_unique_key`
-- already established).
CREATE UNIQUE INDEX idx_users_username ON users (username);

-- `user_permissions` holds exactly the customizable ASSISTANT access
-- matrix (`CHILDREN`/`PARENTS`/`EMPLOYEES`/`CLASSES`/`SUBSCRIPTIONS`/
-- `ATTENDANCE`/`FINANCE`/`REPORTS`/`PLANNING`/`NOTIFICATIONS`/
-- `SETTINGS` — deliberately NOT `USERS`: user management is ADMIN-only
-- and is never represented as a customizable module row). An ADMIN
-- user never has rows here — admin access is unconditional, decided in
-- Rust (`auth.rs`), never read from this table. `can_manage = 1`
-- implies `can_view = 1`; this invariant is enforced in the service
-- layer on every write (never trusted from the frontend) rather than a
-- `CHECK` constraint, since SQLite's boolean-as-INTEGER columns make a
-- cross-column `CHECK (NOT (can_manage = 1 AND can_view = 0))` workable
-- but the richer, more informative validation error ("MANAGE implies
-- VIEW") belongs in `user_service.rs`, consistent with how every other
-- cross-field business rule in this project is enforced service-side,
-- not via a terse constraint-violation message.
CREATE TABLE user_permissions (
    id INTEGER PRIMARY KEY,
    user_id INTEGER NOT NULL REFERENCES users (id) ON DELETE CASCADE,
    module TEXT NOT NULL CHECK (module IN (
        'CHILDREN', 'PARENTS', 'EMPLOYEES', 'CLASSES', 'SUBSCRIPTIONS',
        'ATTENDANCE', 'FINANCE', 'REPORTS', 'PLANNING', 'NOTIFICATIONS', 'SETTINGS'
    )),
    can_view INTEGER NOT NULL DEFAULT 0 CHECK (can_view IN (0, 1)),
    can_manage INTEGER NOT NULL DEFAULT 0 CHECK (can_manage IN (0, 1))
);

-- One row per user per module at most — the real mechanism behind
-- "a user's permission matrix never has two conflicting rows for the
-- same module." `ON DELETE CASCADE` above (deliberately different
-- from every other FK in this project, which use the default
-- `NO ACTION` since their parent rows are archived, never deleted):
-- there genuinely is no "delete a user" path, but if one existed,
-- orphaned permission rows would be meaningless dead data, not
-- historical record worth preserving (unlike e.g. a child's past
-- attendance).
CREATE UNIQUE INDEX idx_user_permissions_user_module ON user_permissions (user_id, module);
