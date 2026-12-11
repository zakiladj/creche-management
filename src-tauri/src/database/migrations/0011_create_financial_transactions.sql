-- Migration 0011: Financial Transactions & Subscription Payment
-- Tracking (Phase 10.7).
--
-- Two brand-new tables (`financial_categories`, `financial_transactions`)
-- plus three purely additive columns on the existing `child_subscriptions`
-- table. No existing table's existing column is touched, renamed, or
-- reinterpreted.
--
-- `child_subscriptions.amount_paid` (Phase 10.4.1) keeps its exact
-- existing meaning — the historically-locked "Total final" (post
-- -discount) amount agreed for one subscription — and is NOT renamed
-- here, even though its name now reads confusingly close to the new
-- `paid_amount` column below. Renaming it would touch the protected
-- subscription calculation logic (`compute_end_date`,
-- `assign_subscription_to_child`, `computeSubscriptionFinancials`, the
-- payment receipt PDF) for zero behavioral benefit. Instead:
--   - `paid_amount`   = cumulative amount actually *received* so far
--                       (new, starts at 0 once a final amount exists)
--   - `remaining_amount` = amount_paid (the final agreed total) minus
--                       paid_amount, kept in sync on every payment
--   - `payment_status`  = 'UNPAID' | 'PARTIAL' | 'PAID', kept in sync
--                       alongside the two amounts above
-- All three are written only by
-- `financial_transaction_repository::record_subscription_payment`,
-- inside the same database transaction as the `financial_transactions`
-- insert it creates — never hand-entered, never computed ad hoc
-- elsewhere.
CREATE TABLE financial_categories (
    id INTEGER PRIMARY KEY,
    name TEXT NOT NULL,
    type TEXT NOT NULL CHECK (type IN ('REVENUE', 'EXPENSE')),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

-- Seeded defaults, exactly the examples this phase's own spec named.
-- Explicit ids, in this exact order: id 1 ("Abonnement enfant") is
-- relied on by name in code
-- (`financial_transaction_repository::CHILD_SUBSCRIPTION_CATEGORY_ID`)
-- as the category every automatic subscription-payment transaction is
-- filed under — this row must never be deleted or renumbered.
INSERT INTO financial_categories (id, name, type, created_at, updated_at) VALUES
    (1, 'Abonnement enfant', 'REVENUE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (2, 'Frais d''inscription', 'REVENUE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (3, 'Autres revenus', 'REVENUE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (4, 'Salaires', 'EXPENSE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (5, 'Fournitures', 'EXPENSE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (6, 'Loyer', 'EXPENSE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    (7, 'Factures', 'EXPENSE', strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'));

-- The accounting ledger itself. `source_id` deliberately has no
-- foreign key — `source_type` names which table it points into
-- (polymorphic reference, the same reasoning that already left
-- `child_parents.relation`/`parent_documents.document_type` as plain
-- TEXT rather than forcing one single FK shape onto every possible
-- source). `category_id` uses `ON DELETE SET NULL` since a category is
-- just a classification, never something a transaction's own validity
-- should depend on.
CREATE TABLE financial_transactions (
    id INTEGER PRIMARY KEY,
    type TEXT NOT NULL CHECK (type IN ('REVENUE', 'EXPENSE')),
    category_id INTEGER REFERENCES financial_categories (id) ON DELETE SET NULL,
    amount REAL NOT NULL CHECK (amount > 0),
    entry_date TEXT NOT NULL,
    source_type TEXT NOT NULL CHECK (source_type IN ('CHILD_SUBSCRIPTION', 'EMPLOYEE_PAYMENT', 'OTHER')),
    source_id INTEGER,
    payment_method TEXT CHECK (payment_method IN ('CASH', 'BANK_TRANSFER', 'CARD', 'OTHER')),
    notes TEXT,
    created_by TEXT,
    updated_by TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL
);

CREATE INDEX idx_financial_transactions_entry_date ON financial_transactions (entry_date);
CREATE INDEX idx_financial_transactions_type ON financial_transactions (type);
CREATE INDEX idx_financial_transactions_source ON financial_transactions (source_type, source_id);
CREATE INDEX idx_financial_transactions_category_id ON financial_transactions (category_id);

-- child_subscriptions payment tracking (see the top-of-file note).
-- Nullable: a row whose own `amount_paid` (final agreed total) was
-- never recorded has nothing to compute payment progress from either.
ALTER TABLE child_subscriptions ADD COLUMN paid_amount REAL;
ALTER TABLE child_subscriptions ADD COLUMN remaining_amount REAL;
ALTER TABLE child_subscriptions ADD COLUMN payment_status TEXT CHECK (payment_status IN ('UNPAID', 'PARTIAL', 'PAID'));

-- Backfill: every existing row that already has a final agreed amount
-- starts, under this new ledger, as fully unpaid — no
-- `financial_transactions` row exists yet proving any cash was ever
-- actually received for it, so this migration does not fabricate one.
-- An administrator with real historical payments to reconcile can
-- register them the same way any new payment is registered, going
-- forward.
UPDATE child_subscriptions
SET paid_amount = 0,
    remaining_amount = amount_paid,
    payment_status = 'UNPAID'
WHERE amount_paid IS NOT NULL;
