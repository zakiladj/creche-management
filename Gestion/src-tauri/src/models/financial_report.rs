//! Read-only reporting models for Financial Analytics (Phase 12.3) —
//! the same "read-report DTO, never a mutation DTO" separation
//! `models/attendance_report.rs`/`models/subscription_payment_report.rs`
//! already established in Phases 12.1/12.2. Nothing here is backed by
//! a dedicated table: every value is derived live from the existing
//! `financial_transactions` table (joined with `financial_categories`/
//! `child_subscriptions`/`children`/`subscription_plans`/`classes` for
//! enrichment, exactly like every other report this project has built).
//!
//! **Scope difference from Phase 12.2's Payment Report, on purpose**:
//! the Payment Report only ever surfaces `source_type =
//! 'CHILD_SUBSCRIPTION'` transactions (an inner join), because its own
//! job is "payments against subscriptions." This phase's job is "how
//! much revenue/expense did the crèche record, period" — that must
//! include *every* `financial_transactions` row regardless of
//! `source_type`, so every query here uses `LEFT JOIN`s into
//! `child_subscriptions`/`children`/`subscription_plans`/`classes`.
//! A class/plan/day_type/child filter can therefore only ever match a
//! `CHILD_SUBSCRIPTION`-sourced row (every other `source_type` joins
//! to `NULL` on those columns and is naturally excluded the moment one
//! of those filters is active) — this is the "may only apply to
//! transactions that can be safely related back to a child
//! subscription" rule, enforced structurally by the join shape itself,
//! never by special-casing a source type in application code.
//!
//! **Accounting rule, read directly from `models/financial_transaction.rs`**:
//! `amount` is always stored positive (`CHECK (amount > 0)`, migration
//! 0011); `type` (`REVENUE`/`EXPENSE`) is the only sign-like dimension.
//! `net_balance = total_revenue - total_expenses` is therefore the
//! correct, and only correct, formula — there is no second sign to
//! apply, and summing `amount` directly (never negating an expense
//! amount) is required or expenses would be double-counted against
//! themselves.

use serde::Serialize;

use crate::models::financial_transaction::{PaymentMethod, TransactionSourceType, TransactionType};
use crate::models::subscription_plan::DayType;

/// Core financial summary over every `financial_transactions` row
/// matching the request's filters — see this module's own top-of-file
/// note on why this is never restricted to subscription-linked rows.
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct FinancialReportSummary {
    pub total_revenue: f64,
    pub total_expenses: f64,
    /// `total_revenue - total_expenses`. The only correct formula given
    /// `amount` is always stored positive — see this module's doc comment.
    pub net_balance: f64,
    pub revenue_transaction_count: i64,
    pub expense_transaction_count: i64,
    pub total_transaction_count: i64,
    /// `total_revenue / revenue_transaction_count`, or `0.0` when that
    /// count is `0` — never a division by zero.
    pub average_revenue_transaction: f64,
    /// `total_expenses / expense_transaction_count`, or `0.0` when that
    /// count is `0`.
    pub average_expense_transaction: f64,
}

/// One existing `financial_transactions` row, enriched for the
/// Financial Report's own detail table. `child_*`/`class_*`/
/// `subscription_plan_id`/`plan_title`/`day_type` are `None` for any
/// transaction that isn't `source_type = 'CHILD_SUBSCRIPTION'` (an
/// `EMPLOYEE_PAYMENT` or `OTHER` row, e.g. a manually-logged expense) —
/// the frontend renders "Non renseigné" for those, never a fabricated
/// child/class.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct FinancialReportRow {
    pub transaction_id: i64,
    /// ISO-8601 date (`YYYY-MM-DD`) — `financial_transactions.entry_date`,
    /// the only date this report ever filters/sorts on.
    pub entry_date: String,
    pub transaction_type: TransactionType,
    pub category_id: Option<i64>,
    pub category_name: Option<String>,
    pub amount: f64,
    pub payment_method: Option<PaymentMethod>,
    pub source_type: TransactionSourceType,
    pub child_id: Option<i64>,
    pub child_first_name: Option<String>,
    pub child_last_name: Option<String>,
    /// The child's *current* class (`children.class_id`) — same
    /// disclosed limitation as Phase 12.2's reports:
    /// `child_subscriptions` has no historical class column.
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    pub subscription_plan_id: Option<i64>,
    pub plan_title: Option<String>,
    pub day_type: Option<DayType>,
    pub notes: Option<String>,
}

/// How a `FinancialTrendResult`'s points are bucketed — chosen
/// automatically, backend-side, from the requested date range's span
/// (see `financial_report_service::choose_trend_granularity`). Never a
/// frontend choice: the frontend only ever renders whatever
/// `granularity` the backend already picked, so the "short range →
/// daily, medium → weekly, long → monthly" rule lives in exactly one
/// place.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum TrendGranularity {
    Daily,
    Weekly,
    Monthly,
}

/// One point of the financial trend chart. `period_label` is an ISO
/// date (`YYYY-MM-DD`) for `Daily` (the day itself) and `Weekly` (the
/// Monday starting that week — Monday→Sunday, the same convention
/// `period-presets.ts::weekRangeContaining` already established), or
/// `YYYY-MM` for `Monthly`. Every date in the requested range produces
/// exactly one point, even when it has zero transactions (`revenue`/
/// `expenses` both `0.0`) — a chart must never silently skip a gap.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct FinancialTrendPoint {
    pub period_label: String,
    pub revenue: f64,
    pub expenses: f64,
}

/// A trend chart's full, already-bucketed series — `granularity` is
/// returned alongside the points so the frontend can label the axis
/// correctly without re-deriving the same decision a second time.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct FinancialTrendResult {
    pub granularity: TrendGranularity,
    pub points: Vec<FinancialTrendPoint>,
}

/// One bucket of the "revenue by payment method" composition chart —
/// `REVENUE` transactions only (an expense has no meaningful
/// "collection method" in this project's own domain). `payment_method:
/// None` means the transaction row itself never recorded one (a
/// distinct, real state — never merged into the `Other` enum value).
#[derive(Debug, Clone, Serialize)]
pub(crate) struct PaymentMethodRevenueBucket {
    pub payment_method: Option<PaymentMethod>,
    pub revenue: f64,
    pub transaction_count: i64,
}

/// One bucket of the "revenue by class" composition chart — `REVENUE`
/// transactions only, grouped by the child's *current* class
/// (`children.class_id`). `class_id: None` covers both "this revenue
/// row has no linked child" (an `EMPLOYEE_PAYMENT`/`OTHER` row) and "the
/// linked child has no class assigned" — both genuinely mean "not
/// attributable to a class," so both fold into the same "Non renseigné"
/// bucket rather than one being hidden.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ClassRevenueBucket {
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    pub revenue: f64,
}
