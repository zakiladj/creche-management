use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `financial_transactions` table (migration
/// 0011, Phase 10.7) — the crèche's accounting ledger: every revenue
/// and expense event, whatever its origin. A child subscription
/// payment is the first (and, this phase, only) automatic source
/// (`source_type = CHILD_SUBSCRIPTION`); `EMPLOYEE_PAYMENT`/`OTHER`
/// exist now so a future payroll/manual-expense phase has a ready home
/// without a second migration. `child_subscriptions` remains the
/// authoritative source of *a child's own* payment status
/// (`paid_amount`/`remaining_amount`/`payment_status`, see
/// `ChildSubscription`'s own doc comment) — this table is for
/// accounting history/statistics/reports only, never a replacement for
/// it.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct FinancialTransaction {
    pub id: i64,
    /// Rust field named `transaction_type`, not `type` — `type` is a
    /// reserved keyword. The underlying SQL/JSON column is still
    /// simply `type`/`transaction_type` respectively (positional
    /// mapping in the repository, plain field serialization here), the
    /// same naming adjustment `SubscriptionPlan.subscription_type`
    /// already made for the exact same reason.
    pub transaction_type: TransactionType,
    /// `NULL` when no category was assigned (e.g. this phase's own
    /// automatic subscription-payment transactions may reasonably be
    /// left uncategorized in a future edit path) — never defaulted to
    /// a guessed value.
    pub category_id: Option<i64>,
    pub amount: f64,
    /// ISO-8601 date (`YYYY-MM-DD`) — the date the money was actually
    /// received/spent, not necessarily "today": a payment can
    /// legitimately be logged after the fact.
    pub entry_date: String,
    pub source_type: TransactionSourceType,
    /// The id of the row `source_type` refers to (e.g. a
    /// `child_subscriptions.id` when `source_type = CHILD_SUBSCRIPTION`).
    /// No foreign key: `source_type` can point into more than one
    /// table, the same "polymorphic reference, plain column" reasoning
    /// already applied to `child_parents.relation`.
    pub source_id: Option<i64>,
    pub payment_method: Option<PaymentMethod>,
    pub notes: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub created_by: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub updated_by: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// A closed, two-value set (the spec's own "type: revenue / expense",
/// no catch-all named) — the same `CHECK`-backed Rust enum treatment
/// already given `SubscriptionPlanStatus`/`Gender`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum TransactionType {
    Revenue,
    Expense,
}

impl TransactionType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            TransactionType::Revenue => "REVENUE",
            TransactionType::Expense => "EXPENSE",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "REVENUE" => Ok(TransactionType::Revenue),
            "EXPENSE" => Ok(TransactionType::Expense),
            other => Err(format!("invalid type '{other}': expected REVENUE or EXPENSE")),
        }
    }
}

impl ToSql for TransactionType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for TransactionType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        TransactionType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// A closed set with an explicit "other" catch-all (this phase's own
/// spec literally lists "child_subscription / employee_payment /
/// other" as its examples) — the same signal that made
/// `SubscriptionType::Other` a real enum value rather than open
/// `TEXT`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum TransactionSourceType {
    ChildSubscription,
    EmployeePayment,
    Other,
}

impl TransactionSourceType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            TransactionSourceType::ChildSubscription => "CHILD_SUBSCRIPTION",
            TransactionSourceType::EmployeePayment => "EMPLOYEE_PAYMENT",
            TransactionSourceType::Other => "OTHER",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CHILD_SUBSCRIPTION" => Ok(TransactionSourceType::ChildSubscription),
            "EMPLOYEE_PAYMENT" => Ok(TransactionSourceType::EmployeePayment),
            "OTHER" => Ok(TransactionSourceType::Other),
            other => Err(format!(
                "invalid source_type '{other}': expected CHILD_SUBSCRIPTION, EMPLOYEE_PAYMENT or OTHER"
            )),
        }
    }
}

impl ToSql for TransactionSourceType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for TransactionSourceType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        TransactionSourceType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// The "Payment method" field on the Complete Payment dialog (this
/// phase's own explicit spec: "Espèces / Virement / Carte / Other") —
/// a closed set with an explicit catch-all, same reasoning as
/// `TransactionSourceType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum PaymentMethod {
    Cash,
    BankTransfer,
    Card,
    Other,
}

impl PaymentMethod {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            PaymentMethod::Cash => "CASH",
            PaymentMethod::BankTransfer => "BANK_TRANSFER",
            PaymentMethod::Card => "CARD",
            PaymentMethod::Other => "OTHER",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CASH" => Ok(PaymentMethod::Cash),
            "BANK_TRANSFER" => Ok(PaymentMethod::BankTransfer),
            "CARD" => Ok(PaymentMethod::Card),
            "OTHER" => Ok(PaymentMethod::Other),
            other => Err(format!(
                "invalid payment_method '{other}': expected CASH, BANK_TRANSFER, CARD or OTHER"
            )),
        }
    }
}

impl ToSql for PaymentMethod {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for PaymentMethod {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        PaymentMethod::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// One row of the Financial Transactions page's table (`/finance/transactions`,
/// Phase 10.7) — a read-only join projection, never a table-backed
/// model of its own (same "no dedicated table, this is a read-only
/// projection" precedent as `DashboardStats`/`ChildSubscriptionOverviewRow`).
/// Enriches the plain `FinancialTransaction` row with its category's
/// name (so the table never shows a bare id) and, only when
/// `source_type = CHILD_SUBSCRIPTION`, the child's own name — resolved
/// via a `LEFT JOIN` through `child_subscriptions` into `children`, so
/// a receptionist can see *which child* a subscription-revenue line
/// belongs to without a second lookup.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct FinancialTransactionRow {
    pub id: i64,
    pub transaction_type: TransactionType,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub amount: f64,
    pub entry_date: String,
    pub source_type: TransactionSourceType,
    pub source_id: Option<i64>,
    /// Only ever `Some` when `source_type = CHILD_SUBSCRIPTION` and the
    /// child still exists.
    pub source_child_first_name: Option<String>,
    pub source_child_last_name: Option<String>,
    pub payment_method: Option<PaymentMethod>,
    pub notes: Option<String>,
    /// "User who registered payment (if available)" (Phase 10.7.2's own
    /// spec wording) — no user/auth system exists yet, so this is
    /// always `NULL` today, the same convention as every other
    /// `created_by` column in this project. Kept as a real field (not
    /// omitted) so the frontend has a ready place to render it once an
    /// auth system exists, without another migration/query change.
    pub created_by: Option<String>,
    pub created_at: String,
}

/// Revenue/Expense/Balance for one reporting window — the same 3
/// numbers, repeated for "Aujourd'hui"/"Cette semaine"/"Ce mois" in
/// `FinancialStatistics` below.
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct PeriodFinancialStats {
    pub revenue: f64,
    pub expenses: f64,
    pub balance: f64,
}

/// Backs the Financial Transactions page's statistics header (Phase
/// 10.7's own "Daily / Weekly / Monthly" requirement). "Weekly" is a
/// rolling 7-day window ending today (`entry_date >= date('now', '-6
/// days')`), not a calendar week — deliberately unambiguous, avoiding
/// any locale-dependent "start of week" definition this project has
/// never needed before. "Monthly" is the current calendar month
/// (`strftime('%Y-%m', entry_date) = strftime('%Y-%m', 'now')`).
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct FinancialStatistics {
    pub today: PeriodFinancialStats,
    pub this_week: PeriodFinancialStats,
    pub this_month: PeriodFinancialStats,
}
