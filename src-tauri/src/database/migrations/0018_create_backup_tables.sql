-- Migration 0018: Secure Automatic Backup & Restore (Phase 17).
--
-- Two new, independent tables. Neither is referenced by, nor
-- references, any existing table — backup/restore operates on the
-- database as a whole, not on any single entity.
--
-- `backup_settings` is a genuine singleton (`CHECK (id = 1)`, the same
-- "exactly one row, enforced structurally" pattern `creche_settings`
-- (migration 0010) already established) holding the user's own
-- configuration: whether weekly auto-backup is on, the chosen local
-- and external (USB) destination folders, and a small identity token
-- written to the USB destination the first time it is configured (so
-- a later backup can detect "a different drive is now mounted at this
-- same path" rather than silently writing into the wrong place).
-- `last_local_backup_at`/`last_usb_backup_at` record the last
-- *successful* run of each — not merely the last attempted one — so
-- the weekly due-date calculation is never fooled by a run that
-- started but failed. Seeded with exactly one disabled-by-default row
-- so the application never has to handle a "no settings row yet"
-- state for this feature.
CREATE TABLE backup_settings (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    auto_backup_enabled INTEGER NOT NULL DEFAULT 0 CHECK (auto_backup_enabled IN (0, 1)),
    local_destination_path TEXT,
    usb_destination_path TEXT,
    usb_identity_token TEXT,
    last_local_backup_at TEXT,
    last_usb_backup_at TEXT,
    -- Set when a local backup succeeded but the USB copy could not be
    -- made (drive disconnected, unwritable, …) — read on the next
    -- backup attempt (manual or scheduled) to retry the USB copy from
    -- the already-verified local archive, without regenerating a new
    -- database snapshot just to retry the same copy.
    usb_pending INTEGER NOT NULL DEFAULT 0 CHECK (usb_pending IN (0, 1)),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

INSERT INTO backup_settings (id, auto_backup_enabled, created_at, updated_at)
VALUES (1, 0, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

-- `backup_runs` is this feature's own history — every attempted backup
-- (manual or scheduled), local and USB legs tracked *independently*
-- (a local success is never proof the USB copy also succeeded, and
-- vice versa — this phase's own core requirement). A row is inserted
-- with both legs' status set to their "in progress"/"not applicable"
-- default the moment a run starts, then updated in place as each leg
-- finishes — unlike `audit_logs` (migration 0017), this table is not
-- append-only, since "update this run's own outcome" is exactly its
-- job. A row still showing `local_status = 'RUNNING'` with no
-- `finished_at` after an application restart means the previous run
-- never finished (a crash or forced shutdown) — the application marks
-- any such row `INTERRUPTED` on the next startup, never silently
-- leaves it looking "in progress" forever.
CREATE TABLE backup_runs (
    id INTEGER PRIMARY KEY,
    kind TEXT NOT NULL CHECK (kind IN ('MANUAL', 'SCHEDULED')),
    started_at TEXT NOT NULL,
    finished_at TEXT,
    local_status TEXT NOT NULL DEFAULT 'RUNNING' CHECK (
        local_status IN ('RUNNING', 'SUCCESS', 'FAILED', 'INTERRUPTED')
    ),
    local_archive_path TEXT,
    local_archive_sha256 TEXT,
    local_error TEXT,
    usb_status TEXT NOT NULL DEFAULT 'NOT_APPLICABLE' CHECK (
        usb_status IN ('NOT_APPLICABLE', 'PENDING', 'SUCCESS', 'FAILED')
    ),
    usb_archive_path TEXT,
    usb_archive_sha256 TEXT,
    usb_error TEXT,
    created_at TEXT NOT NULL
);

-- Backs "most recent run first" (the history view) and the due-date
-- calculation's own "most recent successful run" lookup.
CREATE INDEX idx_backup_runs_started_at ON backup_runs (started_at);
