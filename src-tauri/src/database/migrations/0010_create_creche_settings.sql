-- Migration 0010: create the Crèche Settings module's database
-- foundation (Phase 10.5) — a single, centralized source of the
-- establishment's own identity (name, logo, address, contact info),
-- replacing the hardcoded `CRECHE_INFO` constant the payment receipt
-- PDF previously read from directly.
--
-- Singleton by construction, not by a `CHECK` constraint (SQLite
-- cannot express "at most one row" that way): every insert this
-- project ever performs writes `id = 1` explicitly (see
-- `creche_settings_repository::SETTINGS_ID`) — the `PRIMARY KEY`
-- itself then makes a second row structurally impossible, and the
-- service layer never even attempts one (it always checks for an
-- existing row first, via `get_creche_settings`, before deciding
-- whether to insert or update). "Do not create multiple crèche
-- profiles" is therefore enforced twice: once as a service-level
-- check, once as a hard database guarantee behind it.
--
-- `name` is the one required field — a crèche needs at least a name
-- to exist meaningfully in this system. Every other field is
-- nullable: "View current information" before anything has ever been
-- saved is a normal, expected state (`get_creche_settings_command`
-- returning `NULL`/no row at all), not an error — the same "no row
-- yet is not a failure" convention already used for
-- `get_current_child_subscription`.
--
-- `logo_path` follows the exact same convention as
-- `employees.photo_path` (rule 33/57/58): an absolute path to a
-- resized/re-encoded JPEG on disk, never a SQLite BLOB, set only via
-- its own dedicated command after the file has actually been copied —
-- never part of the general save input (`SaveCrecheSettingsInput` has
-- no `logo_path` field at all).
--
-- `children`/`parents`/`employees`/`classes`/`subscription_plans`/
-- `child_subscriptions` are completely untouched by this migration —
-- no column, index, or constraint on any of them is added, changed,
-- or removed.
--
-- created_at / updated_at are stored as RFC3339 UTC timestamp TEXT,
-- the same convention as every other table in this project (rule 32).
CREATE TABLE creche_settings (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    logo_path TEXT,
    address TEXT,
    phone TEXT,
    secondary_phone TEXT,
    email TEXT,
    registration_number TEXT,
    director_name TEXT,
    description TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);
