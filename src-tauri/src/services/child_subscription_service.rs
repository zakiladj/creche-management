//! Service layer for the Child Subscription module (Phase 10.4) — a
//! child's concrete subscription history, distinct from the reusable
//! `subscription_plans` templates (see `subscription_plan_service.rs`).
//! Owns the one real business rule this phase asks for: `end_date =
//! start_date + subscription_plan.duration_days`, always computed
//! here, never accepted as input — the same "backend-generated, never
//! hand-entered" treatment this project already gives
//! `registration_number` (rule 51). Reads `child_repository`/
//! `subscription_plan_repository` directly for validation — the same
//! cross-entity-read pattern `class_service::validate_teacher` already
//! established for reading `employee_repository`.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::child_subscription::{
    ChildSubscription, ChildSubscriptionOverviewRow, ChildSubscriptionOverviewStatistics, ChildSubscriptionStatus,
    SubscriptionCreationKind,
};
use crate::models::PagedResult;
use crate::repositories::child_repository;
use crate::repositories::child_subscription_repository::{
    self, ChildSubscriptionOverviewFilter, NewChildSubscription, SubscriptionOverviewStatusFilter,
};
use crate::repositories::subscription_plan_repository;
use crate::services::financial_transaction_service::{self, RegisterSubscriptionPaymentApiInput};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;

/// Raw input for `assign_subscription_to_child`. Deliberately has no
/// `end_date` field at all — it is always computed server-side, never
/// supplied by the caller (see this module's own doc comment).
/// `amount_paid` is "Total à payer" — the final agreed total after
/// discount, unchanged in meaning since Phase 10.4.1. `paid_now`
/// (Phase 10.7.1) is a separate, new concept: how much of that total
/// is being paid *right now*, at assignment/renewal time — defaults to
/// the full total in the "Ajouter un abonnement" dialog (rule: "pay in
/// full by default"), but the user may lower it for an installment.
/// `None`/`0` means no immediate payment is registered — the
/// subscription is created `UNPAID`, exactly today's existing
/// behavior, so this stays backward compatible with any caller that
/// does not send it.
#[derive(Debug, Deserialize)]
pub(crate) struct AssignSubscriptionInput {
    pub child_id: i64,
    pub subscription_id: i64,
    pub start_date: String,
    pub amount_paid: Option<f64>,
    pub paid_now: Option<f64>,
    /// How `paid_now` was paid (`CASH` / `BANK_TRANSFER` / `CARD` /
    /// `OTHER`). Optional for backward compatibility: when omitted the
    /// payment is recorded with no method, which — like every
    /// unspecified method — never affects the cash register. Only
    /// `CASH` does (Phase 19), and only through the command layer's
    /// cash resync.
    pub payment_method: Option<String>,
}

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

fn is_leap_year(year: i32) -> bool {
    (year % 4 == 0 && year % 100 != 0) || year % 400 == 0
}

/// Duplicated from `child_service::parse_iso_date`/
/// `employee_service::parse_iso_date` (private there, and both files
/// are off-limits to modify this step) — format validation only
/// (`YYYY-MM-DD`, real calendar date). No "not in the future" check —
/// unlike `date_of_birth`, a subscription's start date can legitimately
/// be set in advance (e.g. registering a child for next month).
fn parse_iso_date(field_name: &str, value: &str) -> Result<String, AppError> {
    let value = value.trim();
    let invalid = || AppError::Validation(format!("{field_name} must be a valid ISO date (YYYY-MM-DD)"));

    let bytes = value.as_bytes();
    if value.len() != 10 || bytes[4] != b'-' || bytes[7] != b'-' {
        return Err(invalid());
    }

    let year: i32 = value[0..4].parse().map_err(|_| invalid())?;
    let month: u32 = value[5..7].parse().map_err(|_| invalid())?;
    let day: u32 = value[8..10].parse().map_err(|_| invalid())?;

    if !(1..=12).contains(&month) {
        return Err(invalid());
    }

    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => unreachable!("month already validated to be 1..=12"),
    };

    if day < 1 || day > days_in_month {
        return Err(invalid());
    }

    Ok(value.to_string())
}

/// A paid amount, when supplied, must be finite and non-negative — the
/// same sanity check `subscription_plan_service::validate_amount`
/// already applies to a plan's own price/fees.
fn validate_amount_paid(value: f64) -> Result<f64, AppError> {
    if !value.is_finite() || value < 0.0 {
        return Err(AppError::Validation("amount_paid must be a non-negative number".to_string()));
    }
    Ok(value)
}

/// Trims a caller-supplied optional string, turning blank input into
/// `None` — duplicated from `subscription_plan_service::normalize_optional`
/// (private there) rather than shared, same documented tradeoff already
/// made repeatedly in this project.
fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn parse_overview_status_filter(value: &str) -> Result<SubscriptionOverviewStatusFilter, AppError> {
    match value {
        "ACTIVE" => Ok(SubscriptionOverviewStatusFilter::Active),
        "EXPIRING_SOON" => Ok(SubscriptionOverviewStatusFilter::ExpiringSoon),
        "EXPIRED" => Ok(SubscriptionOverviewStatusFilter::Expired),
        other => Err(AppError::Validation(format!(
            "invalid status '{other}': expected ACTIVE, EXPIRING_SOON or EXPIRED"
        ))),
    }
}

/// Assigns a child to a subscription plan: validates the child exists
/// (`AppError::NotFound` if not — the child is the resource being
/// acted on, the same treatment `child_service::assign_child_to_class`
/// gives an unknown `child_id`), validates the referenced plan exists
/// (`AppError::Validation` if not — `subscription_id` is input data
/// being validated, the same treatment
/// `child_service::validate_class_has_room` gives an unknown
/// `class_id`), validates `start_date`, computes `end_date =
/// start_date + plan.duration_days` via
/// `child_subscription_repository::compute_end_date`, and inserts the
/// new `child_subscription` row with `status: ACTIVE`. Never checks
/// the plan's own `status` — an `INACTIVE` plan can still legitimately
/// be assigned to extend an existing relationship (e.g. renewing a
/// child already on a since-retired plan); nothing in this phase's
/// spec asks for that additional restriction.
///
/// Phase 10.7.1: when `input.paid_now` is a positive amount, this also
/// registers that amount as the subscription's first payment —
/// reusing `financial_transaction_service::register_subscription_payment`
/// wholesale (never a second, duplicated payment/validation code path)
/// once the new row exists, so the exact same overpayment guard, status
/// computation, and atomic `UPDATE`+`INSERT` this project already built
/// for "Compléter le paiement" apply identically to money collected at
/// assignment/renewal time. `conn` is `&mut` (a change from before this
/// phase) only because that reused call needs its own
/// `rusqlite::Transaction`; the subscription insert itself is
/// unaffected. The payment is dated to the subscription's own
/// `start_date`. Its method is `input.payment_method` (the dialog
/// gained a "Mode de paiement" field in the cash-register regression
/// fix; before that the method was always recorded as none, so an
/// assignment/renewal payment could never reach the cash register).
pub(crate) fn assign_subscription_to_child(
    conn: &mut Connection,
    input: AssignSubscriptionInput,
) -> Result<ChildSubscription, AppError> {
    child_repository::find_by_id(conn, input.child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {} not found", input.child_id)))?;

    let plan = subscription_plan_repository::get_subscription_plan_by_id(conn, input.subscription_id)?
        .ok_or_else(|| AppError::Validation("subscription plan not found".to_string()))?;

    let start_date = parse_iso_date("start_date", &require_non_empty("start_date", &input.start_date)?)?;

    let amount_paid = match input.amount_paid {
        Some(raw) => Some(validate_amount_paid(raw)?),
        None => None,
    };

    let paid_now = match input.paid_now {
        Some(raw) => Some(validate_amount_paid(raw)?),
        None => None,
    };

    // Validate the payment method up front: a bad value must be rejected
    // before the subscription row exists, never leave an orphan one behind.
    if let Some(raw) = &input.payment_method {
        crate::models::financial_transaction::PaymentMethod::parse(raw.trim()).map_err(AppError::Validation)?;
    }

    let end_date = child_subscription_repository::compute_end_date(conn, &start_date, plan.duration_days)?;

    let new_subscription = NewChildSubscription {
        child_id: input.child_id,
        subscription_id: input.subscription_id,
        start_date: start_date.clone(),
        end_date,
        amount_paid,
        status: ChildSubscriptionStatus::Active,
    };

    let subscription = child_subscription_repository::create_child_subscription(conn, &new_subscription)?;

    match paid_now {
        Some(amount) if amount > 0.0 => {
            let payment_result = financial_transaction_service::register_subscription_payment(
                conn,
                RegisterSubscriptionPaymentApiInput {
                    child_subscription_id: subscription.id,
                    amount,
                    entry_date: start_date,
                    payment_method: input.payment_method,
                },
            )?;
            Ok(payment_result.child_subscription)
        }
        _ => Ok(subscription),
    }
}

/// Fetches a single child subscription by id, returning
/// `AppError::NotFound` if it does not exist.
pub(crate) fn get_child_subscription_by_id(conn: &Connection, id: i64) -> Result<ChildSubscription, AppError> {
    child_subscription_repository::get_child_subscription_by_id(conn, id)?
        .ok_or_else(|| AppError::NotFound(format!("child subscription {id} not found")))
}

/// The child's full subscription history, most recently started first.
/// An empty list (unknown or never-subscribed `child_id`) is a normal
/// result, not an error — same convention
/// `child_service::list_children_by_class` already uses.
pub(crate) fn list_child_subscriptions(conn: &Connection, child_id: i64) -> Result<Vec<ChildSubscription>, AppError> {
    Ok(child_subscription_repository::list_child_subscriptions_by_child(conn, child_id)?)
}

/// The child's current subscription (the most recently started one —
/// see `child_subscription_repository::get_current_child_subscription`'s
/// own doc comment for exactly what "current" means here), or `None`
/// if the child has never been subscribed to anything — a normal
/// result ("Aucun abonnement"), not an error.
pub(crate) fn get_current_child_subscription(
    conn: &Connection,
    child_id: i64,
) -> Result<Option<ChildSubscription>, AppError> {
    Ok(child_subscription_repository::get_current_child_subscription(conn, child_id)?)
}

/// Classifies one already-existing `child_subscriptions` row as this
/// child's first subscription ever, or a renewal (Phase 16.4) — the
/// one centralized place this business rule is evaluated for an
/// *existing* row (never duplicated elsewhere); see
/// `child_subscription_repository::is_first_subscription_for_child`
/// for the actual historical-fact derivation. Used by the Subscription
/// Monitoring page's lazily-loaded "Voir détail" view, so it can show
/// the exact same fee breakdown the payment receipt PDF would for the
/// same row (`pdf_service::generate_child_subscription_receipt_pdf`
/// calls the repository function directly, for the same reason).
pub(crate) fn classify_existing_subscription(
    conn: &Connection,
    child_subscription_id: i64,
) -> Result<SubscriptionCreationKind, AppError> {
    let subscription = get_child_subscription_by_id(conn, child_subscription_id)?;
    let is_first =
        child_subscription_repository::is_first_subscription_for_child(conn, subscription.child_id, subscription.id)?;
    Ok(if is_first { SubscriptionCreationKind::FirstSubscription } else { SubscriptionCreationKind::Renewal })
}

/// Raw input for `list_child_subscriptions_overview` (Phase 10.6's
/// Subscription Monitoring list). Every field is optional; defaults and
/// limits are applied by this service, same convention as
/// `ListSubscriptionPlansInput`. Deliberately has no `sort_by`/
/// `sort_direction` — see `ChildSubscriptionOverviewFilter`'s own doc
/// comment on why this list has no sort whitelist.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListChildSubscriptionsOverviewInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub search: Option<String>,
    pub class_id: Option<i64>,
    pub status: Option<String>,
    pub start_date_from: Option<String>,
    pub start_date_to: Option<String>,
    pub end_date_from: Option<String>,
    pub end_date_to: Option<String>,
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of the Subscription Monitoring list — the cross-child
/// counterpart to `list_child_subscriptions` above, one row per child
/// showing their *current* subscription (see
/// `ChildSubscriptionOverviewRow`'s own doc comment). Date-range fields
/// are validated with the same `parse_iso_date` this file already uses
/// for `start_date`, but are never rejected for being in the past or
/// future — a monitoring filter legitimately searches historical and
/// upcoming ranges alike.
pub(crate) fn list_child_subscriptions_overview(
    conn: &Connection,
    input: ListChildSubscriptionsOverviewInput,
) -> Result<PagedResult<ChildSubscriptionOverviewRow>, AppError> {
    let page = input.page.unwrap_or(DEFAULT_PAGE);
    if page < 1 {
        return Err(AppError::Validation("page must be at least 1".to_string()));
    }

    let page_size = input.page_size.unwrap_or(DEFAULT_PAGE_SIZE);
    if page_size < 1 {
        return Err(AppError::Validation("page_size must be at least 1".to_string()));
    }
    if page_size > MAX_PAGE_SIZE {
        return Err(AppError::Validation(format!("page_size must not exceed {MAX_PAGE_SIZE}")));
    }

    let status = match &input.status {
        Some(raw) => Some(parse_overview_status_filter(raw)?),
        None => None,
    };

    let start_date_from = match normalize_optional(&input.start_date_from) {
        Some(raw) => Some(parse_iso_date("start_date_from", &raw)?),
        None => None,
    };
    let start_date_to = match normalize_optional(&input.start_date_to) {
        Some(raw) => Some(parse_iso_date("start_date_to", &raw)?),
        None => None,
    };
    let end_date_from = match normalize_optional(&input.end_date_from) {
        Some(raw) => Some(parse_iso_date("end_date_from", &raw)?),
        None => None,
    };
    let end_date_to = match normalize_optional(&input.end_date_to) {
        Some(raw) => Some(parse_iso_date("end_date_to", &raw)?),
        None => None,
    };

    let filter = ChildSubscriptionOverviewFilter {
        search: normalize_optional(&input.search),
        class_id: input.class_id,
        status,
        start_date_from,
        start_date_to,
        end_date_from,
        end_date_to,
        page,
        page_size,
    };

    let (items, total_items) = child_subscription_repository::list_child_subscriptions_overview(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Global statistics for the Subscription Monitoring page's cards — see
/// `ChildSubscriptionOverviewStatistics`'s own doc comment on why these
/// are never affected by the list's own filters.
pub(crate) fn get_child_subscriptions_overview_statistics(
    conn: &Connection,
) -> Result<ChildSubscriptionOverviewStatistics, AppError> {
    Ok(child_subscription_repository::get_child_subscriptions_overview_statistics(conn)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::PaymentStatus;
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection) -> i64 {
        child_repository::insert_child(
            conn,
            &NewChild {
                first_name: "Ahmed".to_string(),
                last_name: "Doe".to_string(),
                date_of_birth: "2020-01-01".to_string(),
                gender: Gender::Male,
                place_of_birth: None,
                enrollment_date: "2026-01-01".to_string(),
                group_name: None,
                status: ChildStatus::Active,
                notes: None,
                primary_phone: None,
                allergies: None,
                medical_notes: None,
                class_id: None,
            },
        )
        .unwrap()
        .id
    }

    fn create_test_plan(conn: &Connection, duration_days: i64) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days,
                price: 8000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id
    }

    fn valid_input(child_id: i64, subscription_id: i64) -> AssignSubscriptionInput {
        AssignSubscriptionInput {
            child_id,
            subscription_id,
            start_date: "2026-09-01".to_string(),
            amount_paid: None,
            paid_now: None,
            payment_method: None,
        }
    }

    #[test]
    fn assigns_a_subscription_and_computes_end_date() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let subscription = assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id))
            .expect("should assign subscription");

        assert_eq!(subscription.child_id, child_id);
        assert_eq!(subscription.subscription_id, subscription_id);
        assert_eq!(subscription.start_date, "2026-09-01");
        assert_eq!(subscription.end_date, "2026-10-01");
        assert_eq!(subscription.status, ChildSubscriptionStatus::Active);
    }

    #[test]
    fn end_date_reflects_the_plans_own_duration() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 90);

        let subscription = assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id)).unwrap();

        assert_eq!(subscription.end_date, "2026-11-30");
    }

    #[test]
    fn rejects_assignment_to_a_nonexistent_child() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);

        let result = assign_subscription_to_child(&mut conn, valid_input(999, subscription_id));
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn rejects_assignment_to_a_nonexistent_plan() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);

        let result = assign_subscription_to_child(&mut conn, valid_input(child_id, 999));
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_malformed_start_date() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.start_date = "01/09/2026".to_string();

        let result = assign_subscription_to_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_negative_amount_paid() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(-100.0);

        let result = assign_subscription_to_child(&mut conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_an_explicit_amount_paid() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(8000.0);

        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        assert_eq!(subscription.amount_paid, Some(8000.0));
    }

    fn count_transactions_for_subscription(conn: &Connection, child_subscription_id: i64) -> i64 {
        conn.query_row(
            "SELECT COUNT(*) FROM financial_transactions WHERE source_type = 'CHILD_SUBSCRIPTION' AND source_id = ?1",
            [child_subscription_id],
            |row| row.get(0),
        )
        .unwrap()
    }

    // --- Phase 10.7.1: paying at assignment/renewal time ---

    #[test]
    fn assigning_with_paid_now_equal_to_total_marks_the_subscription_paid_and_creates_a_transaction() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(10000.0);
        input.paid_now = Some(10000.0);

        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        assert_eq!(subscription.paid_amount, Some(10000.0));
        assert_eq!(subscription.remaining_amount, Some(0.0));
        assert_eq!(subscription.payment_status, Some(PaymentStatus::Paid));
        assert_eq!(count_transactions_for_subscription(&conn, subscription.id), 1);
    }

    #[test]
    fn assigning_with_a_partial_paid_now_marks_the_subscription_partial_and_creates_a_transaction() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(10000.0);
        input.paid_now = Some(3000.0);

        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        assert_eq!(subscription.paid_amount, Some(3000.0));
        assert_eq!(subscription.remaining_amount, Some(7000.0));
        assert_eq!(subscription.payment_status, Some(PaymentStatus::Partial));
        assert_eq!(count_transactions_for_subscription(&conn, subscription.id), 1);
    }

    #[test]
    fn completing_a_subscription_assigned_with_a_partial_payment_creates_a_second_transaction() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(10000.0);
        input.paid_now = Some(3000.0);
        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        let result = financial_transaction_service::register_subscription_payment(
            &mut conn,
            crate::services::financial_transaction_service::RegisterSubscriptionPaymentApiInput {
                child_subscription_id: subscription.id,
                amount: 7000.0,
                entry_date: "2026-09-15".to_string(),
                payment_method: Some("CASH".to_string()),
            },
        )
        .unwrap();

        assert_eq!(result.child_subscription.paid_amount, Some(10000.0));
        assert_eq!(result.child_subscription.remaining_amount, Some(0.0));
        assert_eq!(result.child_subscription.payment_status, Some(PaymentStatus::Paid));
        assert_eq!(count_transactions_for_subscription(&conn, subscription.id), 2);
    }

    #[test]
    fn assigning_with_paid_now_exceeding_the_total_is_rejected() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(5000.0);
        input.paid_now = Some(7000.0);

        let result = assign_subscription_to_child(&mut conn, input);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn assigning_without_paid_now_leaves_the_subscription_unpaid_with_no_transaction() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(10000.0);

        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        assert_eq!(subscription.paid_amount, Some(0.0));
        assert_eq!(subscription.remaining_amount, Some(10000.0));
        assert_eq!(subscription.payment_status, Some(PaymentStatus::Unpaid));
        assert_eq!(count_transactions_for_subscription(&conn, subscription.id), 0);
    }

    #[test]
    fn assigning_with_a_zero_paid_now_behaves_like_no_payment() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut input = valid_input(child_id, subscription_id);
        input.amount_paid = Some(10000.0);
        input.paid_now = Some(0.0);

        let subscription = assign_subscription_to_child(&mut conn, input).unwrap();

        assert_eq!(subscription.payment_status, Some(PaymentStatus::Unpaid));
        assert_eq!(count_transactions_for_subscription(&conn, subscription.id), 0);
    }

    // --- Phase 16.5: financial consistency audit — payment progress
    // tracks the *correct*, classification-aware total end to end ---

    fn create_test_plan_with_fees(conn: &Connection, price: f64, registration_fee: f64, books_fee: f64) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price,
                registration_fee: Some(registration_fee),
                books_fee: Some(books_fee),
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id
    }

    /// End-to-end proof that a child's first subscription and its later
    /// renewal each track partial-payment progress against their own
    /// correct, classification-aware total — never against "price plus
    /// fees" unconditionally. Mirrors exactly what the (Phase 16.4
    /// -fixed) "Ajouter un abonnement"/"Renouveler" dialog now computes
    /// and sends as `amount_paid`.
    #[test]
    fn first_subscription_and_its_renewal_each_track_partial_payment_against_their_own_correct_total() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan_with_fees(&conn, 8000.0, 2000.0, 1500.0);

        // First subscription: correct base total = 8000 + 2000 + 1500 = 11500.
        let mut first_input = valid_input(child_id, subscription_id);
        first_input.amount_paid = Some(11500.0);
        first_input.paid_now = Some(2000.0);
        let first = assign_subscription_to_child(&mut conn, first_input).unwrap();

        assert!(child_subscription_repository::is_first_subscription_for_child(&conn, child_id, first.id).unwrap());
        assert_eq!(first.paid_amount, Some(2000.0));
        assert_eq!(first.remaining_amount, Some(9500.0), "remaining must be based on the full 11500 total, never 8000");
        assert_eq!(first.payment_status, Some(PaymentStatus::Partial));
        assert_eq!(count_transactions_for_subscription(&conn, first.id), 1);

        // Renewal: correct base total = 8000 (subscription fee only) —
        // registration/books fee must never be added again.
        let mut renewal_input = valid_input(child_id, subscription_id);
        renewal_input.start_date = "2026-10-01".to_string();
        renewal_input.amount_paid = Some(8000.0);
        renewal_input.paid_now = Some(2000.0);
        let renewal = assign_subscription_to_child(&mut conn, renewal_input).unwrap();

        assert!(!child_subscription_repository::is_first_subscription_for_child(&conn, child_id, renewal.id).unwrap());
        assert_eq!(renewal.paid_amount, Some(2000.0));
        assert_eq!(renewal.remaining_amount, Some(6000.0), "remaining must be based on 8000 only, never 8000 + fees");
        assert_eq!(renewal.payment_status, Some(PaymentStatus::Partial));
        assert_eq!(count_transactions_for_subscription(&conn, renewal.id), 1);

        // The two subscriptions' payment progress never cross-contaminate.
        assert_ne!(first.id, renewal.id);
    }

    /// Same scenario, paid in full — proves `payment_status` correctly
    /// reaches `PAID` against each subscription's own correct total,
    /// never requiring (or being thrown off by) the other fee
    /// composition, and that exactly one financial transaction is
    /// created per subscription (never duplicated).
    #[test]
    fn first_subscription_and_its_renewal_each_reach_paid_status_against_their_own_correct_total() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan_with_fees(&conn, 8000.0, 2000.0, 1500.0);

        let mut first_input = valid_input(child_id, subscription_id);
        first_input.amount_paid = Some(11500.0);
        first_input.paid_now = Some(11500.0);
        let first = assign_subscription_to_child(&mut conn, first_input).unwrap();

        assert_eq!(first.remaining_amount, Some(0.0));
        assert_eq!(first.payment_status, Some(PaymentStatus::Paid));
        assert_eq!(count_transactions_for_subscription(&conn, first.id), 1);

        let mut renewal_input = valid_input(child_id, subscription_id);
        renewal_input.start_date = "2026-10-01".to_string();
        renewal_input.amount_paid = Some(8000.0);
        renewal_input.paid_now = Some(8000.0);
        let renewal = assign_subscription_to_child(&mut conn, renewal_input).unwrap();

        assert_eq!(renewal.remaining_amount, Some(0.0));
        assert_eq!(renewal.payment_status, Some(PaymentStatus::Paid));
        assert_eq!(count_transactions_for_subscription(&conn, renewal.id), 1);
    }

    #[test]
    fn get_nonexistent_child_subscription_fails() {
        let conn = setup_db();
        let result = get_child_subscription_by_id(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn list_child_subscriptions_returns_full_history_most_recent_first() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut first = valid_input(child_id, subscription_id);
        first.start_date = "2026-01-01".to_string();
        assign_subscription_to_child(&mut conn, first).unwrap();

        let mut second = valid_input(child_id, subscription_id);
        second.start_date = "2026-09-01".to_string();
        assign_subscription_to_child(&mut conn, second).unwrap();

        let history = list_child_subscriptions(&conn, child_id).unwrap();

        assert_eq!(history.len(), 2);
        assert_eq!(history[0].start_date, "2026-09-01");
    }

    #[test]
    fn list_child_subscriptions_is_empty_for_a_child_with_no_history() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);

        let history = list_child_subscriptions(&conn, child_id).unwrap();
        assert!(history.is_empty());
    }

    #[test]
    fn get_current_child_subscription_returns_the_latest_one() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        let mut first = valid_input(child_id, subscription_id);
        first.start_date = "2026-01-01".to_string();
        assign_subscription_to_child(&mut conn, first).unwrap();

        let mut second = valid_input(child_id, subscription_id);
        second.start_date = "2026-09-01".to_string();
        assign_subscription_to_child(&mut conn, second).unwrap();

        let current = get_current_child_subscription(&conn, child_id).unwrap().expect("a subscription exists");

        assert_eq!(current.start_date, "2026-09-01");
    }

    #[test]
    fn get_current_child_subscription_returns_none_when_never_subscribed() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);

        let current = get_current_child_subscription(&conn, child_id).unwrap();
        assert!(current.is_none());
    }

    #[test]
    fn list_child_subscriptions_overview_applies_defaults_and_returns_paged_result() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);
        assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id)).unwrap();

        let result = list_child_subscriptions_overview(&conn, ListChildSubscriptionsOverviewInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.page_size, 25);
        assert_eq!(result.total_items, 1);
        assert_eq!(result.items.len(), 1);
    }

    #[test]
    fn list_child_subscriptions_overview_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListChildSubscriptionsOverviewInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_child_subscriptions_overview(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_child_subscriptions_overview_rejects_an_unknown_status_filter() {
        let conn = setup_db();
        let input = ListChildSubscriptionsOverviewInput {
            status: Some("RETIRED".to_string()),
            ..Default::default()
        };

        let result = list_child_subscriptions_overview(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_child_subscriptions_overview_rejects_a_malformed_date_range_bound() {
        let conn = setup_db();
        let input = ListChildSubscriptionsOverviewInput {
            end_date_from: Some("30/09/2026".to_string()),
            ..Default::default()
        };

        let result = list_child_subscriptions_overview(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_child_subscriptions_overview_statistics_reflects_assignments() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);
        assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id)).unwrap();

        let stats = get_child_subscriptions_overview_statistics(&conn).unwrap();

        assert_eq!(stats.total, 1);
    }

    // --- Phase 16.4: first subscription vs. renewal classification ---

    #[test]
    fn classify_existing_subscription_reports_first_subscription_for_a_childs_only_one() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);
        let subscription = assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id)).unwrap();

        let kind = classify_existing_subscription(&conn, subscription.id).unwrap();

        assert_eq!(kind, SubscriptionCreationKind::FirstSubscription);
    }

    #[test]
    fn classify_existing_subscription_reports_renewal_for_a_second_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);
        let first = assign_subscription_to_child(&mut conn, valid_input(child_id, subscription_id)).unwrap();
        let mut second_input = valid_input(child_id, subscription_id);
        second_input.start_date = "2026-10-01".to_string();
        let second = assign_subscription_to_child(&mut conn, second_input).unwrap();

        assert_eq!(classify_existing_subscription(&conn, first.id).unwrap(), SubscriptionCreationKind::FirstSubscription);
        assert_eq!(classify_existing_subscription(&conn, second.id).unwrap(), SubscriptionCreationKind::Renewal);
    }

    #[test]
    fn classify_existing_subscription_fails_cleanly_for_an_unknown_id() {
        let conn = setup_db();
        let result = classify_existing_subscription(&conn, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn classify_existing_subscription_never_mixes_up_two_different_children() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn);
        let child_b = create_test_child(&mut conn);
        let subscription_id = create_test_plan(&conn, 30);

        assign_subscription_to_child(&mut conn, valid_input(child_a, subscription_id)).unwrap();
        let child_b_first = assign_subscription_to_child(&mut conn, valid_input(child_b, subscription_id)).unwrap();

        assert_eq!(
            classify_existing_subscription(&conn, child_b_first.id).unwrap(),
            SubscriptionCreationKind::FirstSubscription,
            "child B's own first subscription must not be affected by child A's unrelated history"
        );
    }
}
