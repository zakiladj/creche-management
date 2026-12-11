-- Migration 0020: Cash Register Management ("Gestion de la caisse", Phase 19).
--
-- Cash movement / liquidity is a different thing from revenue / expense /
-- profit. Nothing here creates a second ledger: `financial_transactions`
-- stays the only record of revenues and charges, and a cash movement merely
-- REFERENCES one of its rows (`financial_transaction_id`, unique, so the
-- same transaction can never have its cash effect counted twice).
--
--   cash_sessions   one row per register session: OPEN -> CLOSED, never
--                   reopened. The closure figures (theoretical / counted /
--                   difference and the in/out totals at closing) are
--                   stored as a snapshot, and triggers make a CLOSED
--                   session and all of its movements physically immutable,
--                   so a later edit of a source transaction can never
--                   silently rewrite a closed cash statement.
--   cash_movements  PAYMENT_CASH_IN / EXPENSE_CASH_OUT (automatic, linked
--                   to a financial transaction) and manual movements
--                   (MANUAL_CASH_IN/OUT, DEPOSIT, WITHDRAWAL,
--                   ADJUSTMENT_IN/OUT). Direction is derived from the type
--                   and enforced by CHECK, never supplied by a caller.
--                   Never deleted: ACTIVE or CANCELLED.
--
-- Users are stored as an id plus a name snapshot (as audit_logs does), so
-- history keeps the name as it was at the time.
CREATE TABLE cash_sessions (
    id INTEGER PRIMARY KEY,
    status TEXT NOT NULL CHECK (status IN ('OPEN', 'CLOSED')),
    opened_at TEXT NOT NULL,
    opened_by_user_id INTEGER NOT NULL REFERENCES users (id),
    opened_by_name TEXT NOT NULL,
    opening_amount REAL NOT NULL CHECK (opening_amount >= 0),
    opening_notes TEXT,
    closed_at TEXT,
    closed_by_user_id INTEGER REFERENCES users (id),
    closed_by_name TEXT,
    closing_cash_in_total REAL,
    closing_cash_out_total REAL,
    theoretical_closing_amount REAL,
    counted_closing_amount REAL CHECK (counted_closing_amount IS NULL OR counted_closing_amount >= 0),
    difference_amount REAL,
    closing_notes TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    CHECK (
        (status = 'OPEN' AND closed_at IS NULL AND closed_by_user_id IS NULL AND theoretical_closing_amount IS NULL
            AND counted_closing_amount IS NULL AND difference_amount IS NULL)
        OR
        (status = 'CLOSED' AND closed_at IS NOT NULL AND closed_by_user_id IS NOT NULL AND closed_by_name IS NOT NULL
            AND closing_cash_in_total IS NOT NULL AND closing_cash_out_total IS NOT NULL
            AND theoretical_closing_amount IS NOT NULL AND counted_closing_amount IS NOT NULL AND difference_amount IS NOT NULL)
    )
);

-- At most one OPEN session, enforced by the database itself.
CREATE UNIQUE INDEX idx_cash_sessions_single_open ON cash_sessions (status) WHERE status = 'OPEN';
CREATE INDEX idx_cash_sessions_opened_at ON cash_sessions (opened_at);
CREATE INDEX idx_cash_sessions_closed_at ON cash_sessions (closed_at);

CREATE TABLE cash_movements (
    id INTEGER PRIMARY KEY,
    session_id INTEGER NOT NULL REFERENCES cash_sessions (id),
    movement_type TEXT NOT NULL CHECK (movement_type IN (
        'PAYMENT_CASH_IN', 'EXPENSE_CASH_OUT',
        'MANUAL_CASH_IN', 'MANUAL_CASH_OUT', 'DEPOSIT', 'WITHDRAWAL', 'ADJUSTMENT_IN', 'ADJUSTMENT_OUT'
    )),
    direction TEXT NOT NULL CHECK (direction IN ('IN', 'OUT')),
    amount REAL NOT NULL CHECK (amount > 0),
    financial_transaction_id INTEGER UNIQUE REFERENCES financial_transactions (id),
    reason TEXT,
    notes TEXT,
    status TEXT NOT NULL DEFAULT 'ACTIVE' CHECK (status IN ('ACTIVE', 'CANCELLED')),
    occurred_at TEXT NOT NULL,
    created_by_user_id INTEGER NOT NULL REFERENCES users (id),
    created_by_name TEXT NOT NULL,
    cancelled_at TEXT,
    cancelled_by_user_id INTEGER REFERENCES users (id),
    cancelled_by_name TEXT,
    cancel_reason TEXT,
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    CHECK (
        (movement_type IN ('PAYMENT_CASH_IN', 'MANUAL_CASH_IN', 'DEPOSIT', 'ADJUSTMENT_IN') AND direction = 'IN')
        OR
        (movement_type IN ('EXPENSE_CASH_OUT', 'MANUAL_CASH_OUT', 'WITHDRAWAL', 'ADJUSTMENT_OUT') AND direction = 'OUT')
    ),
    CHECK (
        (movement_type IN ('PAYMENT_CASH_IN', 'EXPENSE_CASH_OUT') AND financial_transaction_id IS NOT NULL)
        OR
        (movement_type NOT IN ('PAYMENT_CASH_IN', 'EXPENSE_CASH_OUT') AND financial_transaction_id IS NULL)
    )
);

CREATE INDEX idx_cash_movements_session_id ON cash_movements (session_id, occurred_at);
CREATE INDEX idx_cash_movements_status ON cash_movements (status);

-- Closed-session immutability, enforced in the database (not just by
-- convention): a CLOSED session can never be updated, and no movement of
-- a CLOSED session can be added or changed.
CREATE TRIGGER trg_cash_sessions_closed_is_immutable
BEFORE UPDATE ON cash_sessions
WHEN OLD.status = 'CLOSED'
BEGIN
    SELECT RAISE(ABORT, 'a closed cash session is immutable');
END;

CREATE TRIGGER trg_cash_movements_no_insert_into_closed_session
BEFORE INSERT ON cash_movements
WHEN (SELECT status FROM cash_sessions WHERE id = NEW.session_id) = 'CLOSED'
BEGIN
    SELECT RAISE(ABORT, 'cannot add a movement to a closed cash session');
END;

CREATE TRIGGER trg_cash_movements_closed_session_is_immutable
BEFORE UPDATE ON cash_movements
WHEN (SELECT status FROM cash_sessions WHERE id = OLD.session_id) = 'CLOSED'
BEGIN
    SELECT RAISE(ABORT, 'a movement of a closed cash session is immutable');
END;

-- Lookup used to find cash transactions that were never linked to a session.
CREATE INDEX idx_financial_transactions_payment_method ON financial_transactions (payment_method);
