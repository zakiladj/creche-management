-- Migration 0002: add optional contact/medical columns to children.
--
-- All three columns are nullable and added with no DEFAULT beyond SQLite's
-- implicit NULL, so every existing row is left exactly as it was — this
-- migration only adds columns, it never rewrites existing data.
ALTER TABLE children ADD COLUMN primary_phone TEXT;
ALTER TABLE children ADD COLUMN allergies TEXT;
ALTER TABLE children ADD COLUMN medical_notes TEXT;
