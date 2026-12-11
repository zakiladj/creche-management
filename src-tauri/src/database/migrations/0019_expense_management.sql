-- Migration 0019: Expense Management ("Gestion des charges", Phase 18).
--
-- Purely additive. `financial_transactions` (migration 0011) already is
-- the crèche's single ledger for revenues AND expenses (`type IN
-- ('REVENUE','EXPENSE')`, `source_type = 'OTHER'` reserved for exactly
-- this kind of manual entry), and `financial_categories` already
-- carries EXPENSE categories — so no second ledger or second category
-- table is created. This migration only adds what that ledger was
-- missing to manage charges properly:
--
--   financial_categories.is_active
--     Soft deactivation: an inactive category stays resolvable on every
--     historical transaction but cannot be chosen for a new one.
--
--   financial_transactions.status ('ACTIVE' | 'CANCELLED')
--     Financial rows are never hard-deleted. Every pre-existing row is
--     backfilled to 'ACTIVE' by the column default, so every existing
--     total is unchanged; only a charge explicitly cancelled through the
--     new workflow is ever excluded from totals.
--
--   label, supplier, invoice_number
--     Charge metadata (label is required for a charge by the service
--     layer; nullable here since revenue rows have none).
--
--   invoice_attachment_path (relative to the app-local data directory)
--   invoice_attachment_name (original file name, safe to display)
--     The invoice itself lives on the filesystem, never as a BLOB.
ALTER TABLE financial_categories ADD COLUMN is_active INTEGER NOT NULL DEFAULT 1 CHECK (is_active IN (0, 1));

ALTER TABLE financial_transactions ADD COLUMN status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'CANCELLED'));
ALTER TABLE financial_transactions ADD COLUMN label TEXT;
ALTER TABLE financial_transactions ADD COLUMN supplier TEXT;
ALTER TABLE financial_transactions ADD COLUMN invoice_number TEXT;
ALTER TABLE financial_transactions ADD COLUMN invoice_attachment_path TEXT;
ALTER TABLE financial_transactions ADD COLUMN invoice_attachment_name TEXT;

-- A category name is unique per side (REVENUE/EXPENSE), case-insensitive.
CREATE UNIQUE INDEX idx_financial_categories_name_type ON financial_categories (name COLLATE NOCASE, type);

CREATE INDEX idx_financial_transactions_status ON financial_transactions (status);
CREATE INDEX idx_financial_transactions_type_status_date ON financial_transactions (type, status, entry_date);
