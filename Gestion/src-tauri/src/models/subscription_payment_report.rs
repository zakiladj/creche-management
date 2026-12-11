//! Read-only reporting models for Subscription & Payment Reports
//! (Phase 12.2) — the same "read-report DTO, never a mutation DTO"
//! separation `models/attendance_report.rs` already established for
//! Phase 12.1. Nothing here is backed by a dedicated table: every
//! value is derived live from the existing `child_subscriptions` /
//! `subscription_plans` / `financial_transactions` tables (joined with
//! `children`/`classes` for display).
//!
//! **Class resolution limitation, documented once here rather than on
//! every struct**: unlike `attendance_records` (which stores its own
//! historically-locked `class_id` per row, migration 0012),
//! `child_subscriptions` has **no `class_id` column at all** — it was
//! never captured at subscription/payment time. Every `class_id`/
//! `class_name` field below is therefore always the child's *current*
//! class (`children.class_id`), never a historical snapshot. This is
//! a genuine, disclosed limitation of the existing schema, not a bug
//! introduced by this phase — fabricating a historical class
//! membership the schema never recorded would be worse than admitting
//! the data isn't there.
//!
//! **Two deliberately distinct kinds of aggregate in this file**:
//! - *Subscription-level* (`SubscriptionReportSummary`): a **current
//!   state** snapshot — "of the subscriptions matching these filters,
//!   what's expected/paid/remaining right now" — never bound to a
//!   date range, because `child_subscriptions.amount_paid`/
//!   `paid_amount`/`remaining_amount` are running totals, not
//!   per-period figures. A `SubscriptionReportFilter`'s own
//!   `date_from`/`date_to` constrains this one differently: it is a
//!   *subscription activity* overlap test (did this subscription's
//!   own `[start_date, end_date]` range overlap the requested
//!   period), used only by the Subscription Report.
//! - *Transaction-level* (`PaymentReportSummary`'s `transaction_count`/
//!   `total_collected`, and every `PaymentReportRow`): a genuine
//!   **period-bound cash-flow** figure — `SUM`/`COUNT` over
//!   `financial_transactions` rows whose own `entry_date` falls in
//!   range, each row counted exactly once (rule: never double-count a
//!   repeated/partial payment — a subscription with 2 partial
//!   payments contributes 2 separate transaction rows here, correctly,
//!   never collapsed into 1 and never summed twice for the same row).

use serde::Serialize;

use crate::models::child_subscription::{ChildSubscriptionStatus, PaymentStatus};
use crate::models::financial_transaction::PaymentMethod;
use crate::models::subscription_plan::DayType;

/// Subscription-level aggregate — see this module's own top-of-file
/// note for the full "current state, never date-bound" reasoning.
/// `active`/`expired`/`upcoming` are purely *derived* from `end_date`/
/// `start_date` vs. today (the same "never store what can be
/// computed" rule already applied to a child's age, rule 47; the same
/// derivation precedent `subscription-format.ts::isSubscriptionExpired`/
/// `SubscriptionOverviewStatusFilter` already established for Phase
/// 10.6), applied only to rows whose stored `status` is `ACTIVE` —
/// `cancelled` is reported as its own, separate count, never merged
/// into "expired" (Subscription status and date-derived lifecycle are
/// two different concepts; neither is collapsed into the other, nor
/// into `PaymentStatus`, per this phase's own explicit "do not merge
/// the meaning of" rule).
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct SubscriptionReportSummary {
    pub total_subscriptions: i64,
    pub active: i64,
    pub expired: i64,
    pub upcoming: i64,
    pub cancelled: i64,
    pub half_day: i64,
    pub full_day: i64,
    pub distinct_children: i64,
    /// `SUM(child_subscriptions.amount_paid)` — the historically-locked
    /// "Total final" expected amount (Phase 10.4.1), never confused
    /// with cumulative cash actually received (see `total_paid_amount`).
    /// Rows with no recorded final amount (`amount_paid IS NULL`) are
    /// simply excluded from this sum (`COALESCE`d to 0 overall, never
    /// treated as "expects 0").
    pub total_expected_amount: f64,
    /// `SUM(child_subscriptions.paid_amount)` — cumulative cash
    /// received to date, as already tracked atomically by
    /// `financial_transaction_repository::record_subscription_payment`
    /// (Phase 10.7). Never re-derived from `financial_transactions`
    /// here — that table's own rows back the separate, genuinely
    /// different *transaction-level* aggregate in `PaymentReportSummary`.
    pub total_paid_amount: f64,
    pub total_remaining_amount: f64,
    pub paid_count: i64,
    pub partial_count: i64,
    pub unpaid_count: i64,
}

/// One existing `child_subscriptions` row enriched for the
/// Subscription Report's own detail table.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct SubscriptionReportRow {
    pub child_subscription_id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub registration_number: String,
    /// The child's *current* class — see this module's own top-of-file
    /// note on why this can never be a historical snapshot.
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    pub subscription_plan_id: i64,
    pub plan_title: String,
    pub day_type: DayType,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub start_date: String,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub end_date: String,
    pub subscription_status: ChildSubscriptionStatus,
    pub expected_amount: Option<f64>,
    pub paid_amount: Option<f64>,
    pub remaining_amount: Option<f64>,
    pub payment_status: Option<PaymentStatus>,
}

/// Payment-report summary — see this module's own top-of-file note.
/// `total_expected_amount`/`total_remaining_amount`/`paid_count`/
/// `partial_count`/`unpaid_count` are the *same* subscription-level
/// aggregate `SubscriptionReportSummary` computes (reused via the
/// shared repository function, never a second formula), scoped by
/// class/plan/day_type/payment_status/child but **not** by date —
/// deliberately not zero even when the date range is narrow.
/// `transaction_count`/`total_collected` are the genuinely different,
/// period-bound cash-flow figures: a `COUNT`/`SUM` over
/// `financial_transactions` rows whose `entry_date` falls in the
/// requested range, each row counted exactly once.
#[derive(Debug, Clone, Copy, Serialize)]
pub(crate) struct PaymentReportSummary {
    pub total_expected_amount: f64,
    pub total_remaining_amount: f64,
    pub paid_count: i64,
    pub partial_count: i64,
    pub unpaid_count: i64,
    pub transaction_count: i64,
    pub total_collected: f64,
}

/// One existing `financial_transactions` row (always
/// `source_type = 'CHILD_SUBSCRIPTION'` — the only source type with
/// real data today; `EMPLOYEE_PAYMENT`/`OTHER` remain placeholders for
/// a future payroll/manual-expense phase, per
/// `financial_transaction.rs`'s own doc comment, so this report does
/// not surface them), enriched for the Payment Report's own detail
/// table. `expected_amount`/`remaining_amount`/`payment_status` are
/// the linked subscription's *current* state (not this transaction's
/// own point-in-time contribution) — shown for context, so an admin
/// can see "this 5000 DA payment, and here's where that subscription
/// stands overall today" on the same row, without implying this one
/// transaction caused the full remaining balance.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct PaymentReportRow {
    pub transaction_id: i64,
    /// ISO-8601 date (`YYYY-MM-DD`) — `financial_transactions.entry_date`,
    /// the date actually used for every date-range filter on this
    /// report (never a subscription's own `start_date`/`end_date`).
    pub entry_date: String,
    /// This transaction's own amount — never the subscription's
    /// cumulative `paid_amount` (see `remaining_amount`'s own doc
    /// comment for why that stays separate).
    pub transaction_amount: f64,
    pub payment_method: Option<PaymentMethod>,
    pub notes: Option<String>,
    pub child_subscription_id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub registration_number: String,
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    pub subscription_plan_id: i64,
    pub plan_title: String,
    pub day_type: DayType,
    pub expected_amount: Option<f64>,
    pub remaining_amount: Option<f64>,
    pub payment_status: Option<PaymentStatus>,
}
