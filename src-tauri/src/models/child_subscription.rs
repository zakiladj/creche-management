use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

use super::subscription_plan::SubscriptionType;

/// Domain model mirroring the `child_subscriptions` table (migration
/// 0009, Phase 10.4). One concrete assignment of a child to a
/// `SubscriptionPlan` for one date range (e.g. "Ahmed is subscribed to
/// Mensuel Standard from 01/09/2026 to 30/09/2026") — never the
/// reusable template itself; see `SubscriptionPlan` for that. A child
/// can have many of these over time (history); "the child's current
/// subscription" is the most recently started one, resolved by
/// `child_subscription_service::get_current_child_subscription`, not a
/// separate stored flag.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct ChildSubscription {
    pub id: i64,
    pub child_id: i64,
    pub subscription_id: i64,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub start_date: String,
    /// ISO-8601 date (`YYYY-MM-DD`) — always `start_date +
    /// subscription_plans.duration_days`, computed server-side
    /// (`child_subscription_repository::compute_end_date`). Never
    /// supplied by the caller, the same "backend-generated, never
    /// hand-entered" treatment this project already gives
    /// `registration_number`.
    pub end_date: String,
    /// The historically-locked "Total final" (post-discount) amount
    /// agreed for this subscription at assignment/renewal time — set
    /// once, never updated afterward. **Not** "how much has actually
    /// been received in cash" — see `paid_amount` below for that (Phase
    /// 10.7 deliberately did not rename this field: doing so would have
    /// touched the protected discount/`computeSubscriptionFinancials`
    /// calculation logic for zero behavioral benefit). Nullable — a row
    /// predating Phase 10.4.1 (or created before that dialog's
    /// "Remise"/"Total final" breakdown existed) may have no final
    /// amount recorded at all.
    pub amount_paid: Option<f64>,
    pub status: ChildSubscriptionStatus,
    /// Cumulative amount actually *received* toward `amount_paid` so
    /// far (Phase 10.7) — starts at `0` the moment `amount_paid` is
    /// known (see migration 0011's backfill), grows only through
    /// `financial_transaction_service::register_subscription_payment`.
    /// `NULL` only when `amount_paid` itself is `NULL` (nothing to
    /// track payment progress against).
    pub paid_amount: Option<f64>,
    /// `amount_paid - paid_amount`, kept in sync in the same atomic
    /// update as `paid_amount`/`payment_status` — never independently
    /// computed or hand-entered.
    pub remaining_amount: Option<f64>,
    /// Kept in sync alongside `paid_amount`/`remaining_amount` — a
    /// genuine stored lifecycle-style state (like `status` above), not
    /// a rule-47 "never store what's computed" violation: unlike an
    /// expiry date's derived label, this depends on an *accumulation*
    /// of payment events over time, which the atomic payment-recording
    /// transaction is the one place authorized to advance.
    pub payment_status: Option<PaymentStatus>,
    /// No user/auth system exists yet — always `NULL` today.
    pub created_by: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub updated_by: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// An explicit admin lifecycle action, not an automatically-computed
/// state: whether a subscription's date range has already elapsed
/// ("Expiré") is purely *derived* from `end_date` vs. today, computed
/// for display only (the same "never store what can be computed" rule
/// already applied to a child's age, rule 47) — never a third stored
/// value here. `Cancelled` is the one genuine early-termination action
/// an admin can take; nothing in this phase's UI exposes it yet
/// (assignment only), but the model/column exist for a future step to
/// wire up without another migration.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum ChildSubscriptionStatus {
    Active,
    Cancelled,
}

impl ChildSubscriptionStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            ChildSubscriptionStatus::Active => "ACTIVE",
            ChildSubscriptionStatus::Cancelled => "CANCELLED",
        }
    }

    /// Parses a raw (frontend-supplied) string into a
    /// `ChildSubscriptionStatus`, for use in service-layer validation
    /// where a clean error message is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ACTIVE" => Ok(ChildSubscriptionStatus::Active),
            "CANCELLED" => Ok(ChildSubscriptionStatus::Cancelled),
            other => Err(format!("invalid status '{other}': expected ACTIVE or CANCELLED")),
        }
    }
}

impl ToSql for ChildSubscriptionStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for ChildSubscriptionStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        ChildSubscriptionStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// One row of the cross-child "Subscription Monitoring" list (Phase
/// 10.6) — a read-only join projection across `children`/
/// `child_subscriptions`/`subscription_plans`/`classes`, never a
/// table-backed model of its own (same "no dedicated table, this is a
/// read-only projection" precedent as `DashboardStats`). Always that
/// child's *current* subscription — the exact same definition
/// `child_subscription_repository::get_current_child_subscription`
/// already uses (most recently started), just resolved for every child
/// at once instead of one at a time.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ChildSubscriptionOverviewRow {
    pub child_subscription_id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    /// Never read directly by the frontend as an `<img src>` (rule 66) —
    /// present only so a future need has the raw value available;
    /// today's UI resolves the actual preview through the existing
    /// child-scoped `get_child_photo_preview` command instead.
    pub child_photo_path: Option<String>,
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    pub subscription_id: i64,
    pub plan_title: String,
    pub subscription_type: SubscriptionType,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub start_date: String,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub end_date: String,
}

/// Global counts backing the Subscription Monitoring page's statistics
/// cards (Phase 10.6) — computed from the exact same "current
/// subscription per child" dataset as `ChildSubscriptionOverviewRow`,
/// never a second, differently-defined count (this phase's own "must
/// be calculated from the same subscription data source" requirement).
/// Deliberately unaffected by the list's own search/filter/pagination
/// state: an admin should always see true system-wide totals here, not
/// "how many rows match my current search."
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ChildSubscriptionOverviewStatistics {
    pub total: i64,
    pub active: i64,
    pub expiring_soon: i64,
    pub expired: i64,
}

/// A child subscription's payment progress (Phase 10.7) — distinct
/// from `ChildSubscriptionStatus` above (the `ACTIVE`/`CANCELLED`
/// lifecycle) and from the purely-derived expiry status Phase 10.6
/// computes for the monitoring list. Advanced only by
/// `financial_transaction_repository::record_subscription_payment`,
/// atomically alongside the `paid_amount`/`remaining_amount` columns
/// it summarizes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum PaymentStatus {
    Unpaid,
    Partial,
    Paid,
}

impl PaymentStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            PaymentStatus::Unpaid => "UNPAID",
            PaymentStatus::Partial => "PARTIAL",
            PaymentStatus::Paid => "PAID",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "UNPAID" => Ok(PaymentStatus::Unpaid),
            "PARTIAL" => Ok(PaymentStatus::Partial),
            "PAID" => Ok(PaymentStatus::Paid),
            other => Err(format!("invalid payment_status '{other}': expected UNPAID, PARTIAL or PAID")),
        }
    }
}

impl ToSql for PaymentStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for PaymentStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        PaymentStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// Whether a `child_subscriptions` row is a child's very first
/// subscription ever, or a later renewal (Phase 16.4) — a response
/// -only classification, never a stored column: it is always re
/// -derived fresh from `child_subscriptions` itself (see
/// `child_subscription_repository::is_first_subscription_for_child`),
/// the same "prefer derived state over duplicated persisted state"
/// choice this phase's own spec asked for. Drives which fees apply
/// (enrollment/books fees only on a first subscription, never on a
/// renewal) wherever that distinction matters — the payment receipt
/// PDF and the Child Profile's "Voir détail"/"Ajouter un abonnement"
/// previews — without ever being trusted from the frontend.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub(crate) enum SubscriptionCreationKind {
    #[serde(rename = "FIRST_SUBSCRIPTION")]
    FirstSubscription,
    #[serde(rename = "RENEWAL")]
    Renewal,
}
