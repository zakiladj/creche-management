//! Models for Cash Register Management ("Gestion de la caisse", Phase 19).
//!
//! Cash balance (liquidity) is deliberately a separate dimension from
//! revenue / expense / profit: a withdrawal for a bank deposit lowers the
//! cash but is not an expense; a bank-transfer revenue raises profit but
//! not the cash. A cash movement therefore only ever *references* a
//! `financial_transactions` row — it never duplicates or creates one.
//! Money stays `REAL`/`f64`, the ledger's own representation.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

macro_rules! text_enum {
    ($name:ident { $($variant:ident => $text:literal),+ $(,)? }) => {
        impl $name {
            pub(crate) fn as_str(&self) -> &'static str {
                match self { $( $name::$variant => $text, )+ }
            }
            pub(crate) fn parse(value: &str) -> Result<Self, String> {
                match value {
                    $( $text => Ok($name::$variant), )+
                    other => Err(format!("invalid {} '{other}'", stringify!($name))),
                }
            }
        }
        impl ToSql for $name {
            fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
                Ok(self.as_str().into())
            }
        }
        impl FromSql for $name {
            fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
                $name::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
            }
        }
    };
}

/// `OPEN` -> `CLOSED`, one way. There is no reopening.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum CashSessionStatus {
    Open,
    Closed,
}
text_enum!(CashSessionStatus { Open => "OPEN", Closed => "CLOSED" });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum CashDirection {
    In,
    Out,
}
text_enum!(CashDirection { In => "IN", Out => "OUT" });

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub(crate) enum CashMovementType {
    PaymentCashIn,
    ExpenseCashOut,
    ManualCashIn,
    ManualCashOut,
    Deposit,
    Withdrawal,
    AdjustmentIn,
    AdjustmentOut,
}
text_enum!(CashMovementType {
    PaymentCashIn => "PAYMENT_CASH_IN",
    ExpenseCashOut => "EXPENSE_CASH_OUT",
    ManualCashIn => "MANUAL_CASH_IN",
    ManualCashOut => "MANUAL_CASH_OUT",
    Deposit => "DEPOSIT",
    Withdrawal => "WITHDRAWAL",
    AdjustmentIn => "ADJUSTMENT_IN",
    AdjustmentOut => "ADJUSTMENT_OUT",
});

impl CashMovementType {
    /// The direction is a property of the type, never an input — a caller
    /// cannot send a signed amount.
    pub(crate) fn direction(&self) -> CashDirection {
        match self {
            CashMovementType::PaymentCashIn | CashMovementType::ManualCashIn | CashMovementType::Deposit | CashMovementType::AdjustmentIn => CashDirection::In,
            CashMovementType::ExpenseCashOut | CashMovementType::ManualCashOut | CashMovementType::Withdrawal | CashMovementType::AdjustmentOut => CashDirection::Out,
        }
    }

    /// Automatic movements follow their source transaction; only manual
    /// ones can be created or cancelled directly.
    pub(crate) fn is_manual(&self) -> bool {
        !matches!(self, CashMovementType::PaymentCashIn | CashMovementType::ExpenseCashOut)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum CashMovementStatus {
    Active,
    Cancelled,
}
text_enum!(CashMovementStatus { Active => "ACTIVE", Cancelled => "CANCELLED" });

/// One session as the UI shows it. The breakdown figures are aggregated in
/// SQLite from the session's `ACTIVE` movements; for a closed session the
/// movements are frozen by trigger, and `theoretical_balance` is the
/// stored closing snapshot (the authority), not a recomputation.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct CashSession {
    pub id: i64,
    pub status: CashSessionStatus,
    pub opened_at: String,
    pub opened_by_name: String,
    pub opening_amount: f64,
    pub opening_notes: Option<String>,
    pub closed_at: Option<String>,
    pub closed_by_name: Option<String>,
    pub closing_notes: Option<String>,
    /// Total active cash in / out (payments + manual).
    pub cash_in_total: f64,
    pub cash_out_total: f64,
    pub payments_in_total: f64,
    pub expenses_out_total: f64,
    pub manual_in_total: f64,
    pub manual_out_total: f64,
    /// `opening_amount + cash_in_total - cash_out_total`.
    pub theoretical_balance: f64,
    pub counted_amount: Option<f64>,
    /// `counted - theoretical`; positive = excédent, negative = manque.
    pub difference_amount: Option<f64>,
    pub movement_count: i64,
}

/// One row of a session's movement list.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct CashMovement {
    pub id: i64,
    pub session_id: i64,
    pub movement_type: CashMovementType,
    pub direction: CashDirection,
    pub amount: f64,
    /// Human reference of the source transaction (`CHG-000042` for a
    /// charge, `PAI-000012` for a payment); `None` for a manual movement.
    pub reference: Option<String>,
    /// Source description (charge label, or the child's name for a
    /// subscription payment) — or the reason of a manual movement.
    pub description: Option<String>,
    pub notes: Option<String>,
    pub status: CashMovementStatus,
    pub occurred_at: String,
    pub created_by_name: String,
    pub cancelled_at: Option<String>,
    pub cancel_reason: Option<String>,
}

/// A cash transaction recorded while no session was open (or before the
/// register was in use) — reported, never silently attached.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct UnassignedCashTransaction {
    pub transaction_id: i64,
    pub reference: String,
    pub direction: CashDirection,
    pub amount: f64,
    pub entry_date: String,
    pub description: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct UnassignedCashSummary {
    pub count: i64,
    pub items: Vec<UnassignedCashTransaction>,
}

/// Rounds to 2 decimals: the ledger's own money precision. Applied to
/// every balance and difference so f64 noise (0.1 + 0.2) never surfaces.
pub(crate) fn round_money(value: f64) -> f64 {
    (value * 100.0).round() / 100.0
}
