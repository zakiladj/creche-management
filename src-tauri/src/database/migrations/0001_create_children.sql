-- Migration 0001: create the children table.
--
-- `group_name` is a plain text field for now; a dedicated `groups` table
-- will replace it once group management is implemented in a later phase.
--
-- Dates (date_of_birth, enrollment_date) are stored as ISO-8601 `YYYY-MM-DD` text.
-- created_at / updated_at are stored as RFC3339 UTC timestamps.
CREATE TABLE children (
    id INTEGER PRIMARY KEY,
    registration_number TEXT NOT NULL UNIQUE,
    first_name TEXT NOT NULL,
    last_name TEXT NOT NULL,
    date_of_birth TEXT NOT NULL,
    gender TEXT NOT NULL CHECK (gender IN ('MALE', 'FEMALE')),
    place_of_birth TEXT,
    enrollment_date TEXT NOT NULL,
    group_name TEXT,
    status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'INACTIVE', 'ARCHIVED')),
    photo_path TEXT,
    notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_children_last_name ON children (last_name);
CREATE INDEX idx_children_status ON children (status);
CREATE INDEX idx_children_group_name ON children (group_name);
