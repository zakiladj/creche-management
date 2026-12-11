-- Migration 0003: add medical certificate columns to children.
--
-- Both columns are nullable with no DEFAULT beyond SQLite's implicit NULL,
-- so every existing row is left exactly as it was — this migration only
-- adds columns, it never rewrites existing data or registration numbers.
--
-- `medical_certificate_path` stores a path *relative* to the app-local
-- data directory (e.g. "documents/children/3/medical-certificate.pdf"),
-- never an absolute path — see certificate_service.rs.
ALTER TABLE children ADD COLUMN medical_certificate_path TEXT;
ALTER TABLE children ADD COLUMN medical_certificate_name TEXT;
