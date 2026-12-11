//! Service layer for the Financial Transactions module (Phase 10.7).
//! Owns the one real business rule this phase asks for: registering a
//! subscription payment atomically advances the subscription's own
//! payment progress *and* records the accounting entry it represents
//! (`register_subscription_payment`) — every other function here is a
//! plain, validated read (list/statistics), mirroring
//! `subscription_plan_service.rs`'s exact shape.
#![allow(dead_code)]

use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::error::AppError;
use crate::models::child_subscription::{ChildSubscription, PaymentStatus};
use crate::models::financial_category::FinancialCategory;
use crate::models::financial_transaction::{
    FinancialStatistics, FinancialTransaction, FinancialTransactionRow, PaymentMethod, TransactionSourceType,
    TransactionType,
};
use crate::models::PagedResult;
use crate::repositories::financial_transaction_repository::{
    self, FinancialTransactionListFilter, RegisterSubscriptionPaymentInput,
};

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;
const DEFAULT_SORT_COLUMN: &str = "ft.entry_date";
const DEFAULT_SORT_DIRECTION: &str = "DESC";

/// Raw input for `register_subscription_payment`. Deliberately has no
/// `paid_amount`/`remaining_amount`/`payment_status`/`notes` fields —
/// all four are computed server-side from the subscription's own
/// current progress, never accepted from the caller (the same
/// "backend-generated, never hand-entered" treatment this project
/// already gives `registration_number`/`end_date`).
#[derive(Debug, Deserialize)]
pub(crate) struct RegisterSubscriptionPaymentApiInput {
    pub child_subscription_id: i64,
    pub amount: f64,
    pub entry_date: String,
    pub payment_method: Option<String>,
}

/// Returned to the frontend so it can refresh both the subscription
/// card and any transaction list already on screen without a second
/// round trip — still real, freshly-read-back-from-SQLite data (rule
/// 54), not a locally-patched guess.
#[derive(Debug, Serialize)]
pub(crate) struct SubscriptionPaymentResult {
    pub child_subscription: ChildSubscription,
    pub transaction: FinancialTransaction,
}

/// Duplicated from `child_subscription_service::parse_iso_date`
/// (private there, and that file is off-limits to modify this phase) —
/// format validation only (`YYYY-MM-DD`, real calendar date). No "not
/// in the future" check — a payment can legitimately be logged for a
/// past date (backlog entry) or, less commonly, a near-future one.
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

    let is_leap_year = (year % 4 == 0 && year % 100 != 0) || year % 400 == 0;
    let days_in_month = match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year {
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

/// Trims a caller-supplied optional string, turning blank input into
/// `None` — duplicated from `subscription_plan_service::normalize_optional`
/// (private there), same documented tradeoff made repeatedly in this
/// project.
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

fn parse_transaction_type(value: &str) -> Result<TransactionType, AppError> {
    TransactionType::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_payment_method(value: &str) -> Result<PaymentMethod, AppError> {
    PaymentMethod::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_source_type(value: &str) -> Result<TransactionSourceType, AppError> {
    TransactionSourceType::parse(value.trim()).map_err(AppError::Validation)
}

/// Registers a payment against one child subscription: validates the
/// amount (finite, positive, never exceeding what remains) and the
/// entry date, reads the subscription's current payment progress,
/// computes the new `paid_amount`/`remaining_amount`/`payment_status`
/// and an auto-generated note ("Paiement complet"/"Paiement partiel de
/// l'abonnement enfant" — never a user-typed free-text field, per this
/// phase's own dialog spec naming only Remaining amount/Amount
/// paid/Payment date/Payment method as inputs), then delegates the
/// atomic write to `financial_transaction_repository::record_subscription_payment`.
/// `AppError::NotFound` for an unknown `child_subscription_id`;
/// `AppError::Validation` if that subscription has no recorded final
/// amount yet, or if `amount` is not a positive number not exceeding
/// the remaining balance.
pub(crate) fn register_subscription_payment(
    conn: &mut Connection,
    input: RegisterSubscriptionPaymentApiInput,
) -> Result<SubscriptionPaymentResult, AppError> {
    if !input.amount.is_finite() || input.amount <= 0.0 {
        return Err(AppError::Validation("amount must be a positive number".to_string()));
    }

    let entry_date = parse_iso_date("entry_date", &input.entry_date)?;

    let payment_method = match &input.payment_method {
        Some(raw) => Some(parse_payment_method(raw)?),
        None => None,
    };

    let snapshot =
        financial_transaction_repository::get_subscription_payment_snapshot(conn, input.child_subscription_id)?
            .ok_or_else(|| AppError::NotFound(format!("child subscription {} not found", input.child_subscription_id)))?;

    let final_amount = snapshot.final_amount.ok_or_else(|| {
        AppError::Validation("this subscription has no recorded final amount to register a payment against".to_string())
    })?;
    let already_paid = snapshot.paid_amount.unwrap_or(0.0);
    let remaining_before = (final_amount - already_paid).max(0.0);

    if input.amount > remaining_before {
        return Err(AppError::Validation(format!(
            "amount ({:.2}) cannot exceed the remaining balance ({:.2})",
            input.amount, remaining_before
        )));
    }

    let new_paid_amount = already_paid + input.amount;
    let new_remaining_amount = (final_amount - new_paid_amount).max(0.0);
    let new_payment_status = if new_remaining_amount <= 0.0 {
        PaymentStatus::Paid
    } else {
        PaymentStatus::Partial
    };
    let notes = Some(
        if new_payment_status == PaymentStatus::Paid {
            "Paiement complet de l'abonnement enfant"
        } else {
            "Paiement partiel de l'abonnement enfant"
        }
        .to_string(),
    );

    let repo_input = RegisterSubscriptionPaymentInput {
        child_subscription_id: input.child_subscription_id,
        amount: input.amount,
        entry_date,
        payment_method,
        notes,
        new_paid_amount,
        new_remaining_amount,
        new_payment_status,
    };

    let (child_subscription, transaction) =
        financial_transaction_repository::record_subscription_payment(conn, &repo_input)?;

    Ok(SubscriptionPaymentResult { child_subscription, transaction })
}

/// Raw input for `list_financial_transactions`. Every field is
/// optional; defaults and limits are applied by this service, same
/// convention as `ListSubscriptionPlansInput`. `source_type`/
/// `source_id` (Phase 10.7.2) are what
/// `useSubscriptionPaymentHistory` sends to scope this exact same
/// command down to one subscription's own payments — reused wholesale,
/// never a second "get payments for this subscription" command.
#[derive(Debug, Deserialize, Default)]
pub(crate) struct ListFinancialTransactionsInput {
    pub page: Option<u32>,
    pub page_size: Option<u32>,
    pub transaction_type: Option<String>,
    pub category_id: Option<i64>,
    pub source_type: Option<String>,
    pub source_id: Option<i64>,
    pub payment_method: Option<String>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
}

/// Normalizes `input` (defaults, limits, whitelist checks) and returns
/// one page of the Financial Transactions list.
pub(crate) fn list_financial_transactions(
    conn: &Connection,
    input: ListFinancialTransactionsInput,
) -> Result<PagedResult<FinancialTransactionRow>, AppError> {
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

    let transaction_type = match &input.transaction_type {
        Some(raw) => Some(parse_transaction_type(raw)?),
        None => None,
    };

    let source_type = match &input.source_type {
        Some(raw) => Some(parse_source_type(raw)?),
        None => None,
    };

    let payment_method = match &input.payment_method {
        Some(raw) => Some(parse_payment_method(raw)?),
        None => None,
    };

    let date_from = match normalize_optional(&input.date_from) {
        Some(raw) => Some(parse_iso_date("date_from", &raw)?),
        None => None,
    };
    let date_to = match normalize_optional(&input.date_to) {
        Some(raw) => Some(parse_iso_date("date_to", &raw)?),
        None => None,
    };

    let filter = FinancialTransactionListFilter {
        transaction_type,
        category_id: input.category_id,
        source_type,
        source_id: input.source_id,
        payment_method,
        date_from,
        date_to,
        sort_column: DEFAULT_SORT_COLUMN,
        sort_direction: DEFAULT_SORT_DIRECTION,
        page,
        page_size,
    };

    let (items, total_items) = financial_transaction_repository::list_financial_transactions(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Every seeded financial category, for the "Catégorie" filter
/// dropdown on the Financial Transactions page.
pub(crate) fn list_financial_categories(conn: &Connection) -> Result<Vec<FinancialCategory>, AppError> {
    Ok(financial_transaction_repository::list_financial_categories(conn)?)
}

/// Daily/Weekly/Monthly revenue/expense/balance statistics.
pub(crate) fn get_financial_statistics(conn: &Connection) -> Result<FinancialStatistics, AppError> {
    Ok(financial_transaction_repository::get_financial_statistics(conn)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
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

    fn create_test_subscription(conn: &mut Connection, amount_paid: Option<f64>) -> i64 {
        let child_id = create_test_child(conn);
        let plan_id = subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 12000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id;

        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
        .id
    }

    fn valid_input(child_subscription_id: i64, amount: f64) -> RegisterSubscriptionPaymentApiInput {
        RegisterSubscriptionPaymentApiInput {
            child_subscription_id,
            amount,
            entry_date: "2026-09-05".to_string(),
            payment_method: Some("CASH".to_string()),
        }
    }

    #[test]
    fn registers_a_partial_payment() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 5000.0)).unwrap();

        assert_eq!(result.child_subscription.paid_amount, Some(5000.0));
        assert_eq!(result.child_subscription.remaining_amount, Some(7000.0));
        assert_eq!(result.child_subscription.payment_status, Some(PaymentStatus::Partial));
        assert_eq!(result.transaction.amount, 5000.0);
    }

    #[test]
    fn completing_the_remaining_balance_marks_the_subscription_paid() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        register_subscription_payment(&mut conn, valid_input(subscription_id, 5000.0)).unwrap();

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 7000.0)).unwrap();

        assert_eq!(result.child_subscription.paid_amount, Some(12000.0));
        assert_eq!(result.child_subscription.remaining_amount, Some(0.0));
        assert_eq!(result.child_subscription.payment_status, Some(PaymentStatus::Paid));
    }

    #[test]
    fn a_single_full_payment_marks_the_subscription_paid_immediately() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 12000.0)).unwrap();

        assert_eq!(result.child_subscription.payment_status, Some(PaymentStatus::Paid));
        assert_eq!(result.child_subscription.remaining_amount, Some(0.0));
    }

    #[test]
    fn rejects_a_payment_exceeding_the_remaining_balance() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 15000.0));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_second_payment_that_would_overshoot_the_remaining_balance() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        register_subscription_payment(&mut conn, valid_input(subscription_id, 5000.0)).unwrap();

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 8000.0));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_zero_amount() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 0.0));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_negative_amount() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, -100.0));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_payment_against_an_unknown_subscription() {
        let mut conn = setup_db();

        let result = register_subscription_payment(&mut conn, valid_input(999, 100.0));

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn rejects_a_subscription_with_no_recorded_final_amount() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, None);

        let result = register_subscription_payment(&mut conn, valid_input(subscription_id, 100.0));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_malformed_entry_date() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        let mut input = valid_input(subscription_id, 5000.0);
        input.entry_date = "05/09/2026".to_string();

        let result = register_subscription_payment(&mut conn, input);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_an_unknown_payment_method() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        let mut input = valid_input(subscription_id, 5000.0);
        input.payment_method = Some("BITCOIN".to_string());

        let result = register_subscription_payment(&mut conn, input);

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_a_missing_payment_method() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        let mut input = valid_input(subscription_id, 5000.0);
        input.payment_method = None;

        let result = register_subscription_payment(&mut conn, input);

        assert!(result.is_ok());
    }

    #[test]
    fn list_financial_transactions_applies_defaults_and_returns_paged_result() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        register_subscription_payment(&mut conn, valid_input(subscription_id, 12000.0)).unwrap();

        let result = list_financial_transactions(&conn, ListFinancialTransactionsInput::default()).unwrap();

        assert_eq!(result.page, 1);
        assert_eq!(result.total_items, 1);
    }

    #[test]
    fn list_financial_transactions_rejects_page_size_over_100() {
        let conn = setup_db();
        let input = ListFinancialTransactionsInput {
            page_size: Some(101),
            ..Default::default()
        };

        let result = list_financial_transactions(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_financial_transactions_rejects_an_unknown_transaction_type() {
        let conn = setup_db();
        let input = ListFinancialTransactionsInput {
            transaction_type: Some("UNKNOWN".to_string()),
            ..Default::default()
        };

        let result = list_financial_transactions(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_financial_transactions_scoped_to_one_subscription_ignores_the_childs_other_subscription() {
        // Phase 10.7.2 test scenario 3: a child with an old and a new
        // subscription — the payment history for one must never leak
        // payments made against the other.
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn);
        let plan_id = subscription_plan_repository::create_subscription_plan(
            &conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 12000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type: DayType::FullDay,
            },
        )
        .unwrap()
        .id;

        let old_subscription = child_subscription_repository::create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(10000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
        .id;
        let new_subscription = child_subscription_repository::create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: Some(12000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
        .id;

        register_subscription_payment(&mut conn, valid_input(old_subscription, 10000.0)).unwrap();
        register_subscription_payment(&mut conn, valid_input(new_subscription, 5000.0)).unwrap();
        register_subscription_payment(&mut conn, valid_input(new_subscription, 7000.0)).unwrap();

        let input = ListFinancialTransactionsInput {
            source_type: Some("CHILD_SUBSCRIPTION".to_string()),
            source_id: Some(new_subscription),
            ..Default::default()
        };
        let result = list_financial_transactions(&conn, input).unwrap();

        assert_eq!(result.total_items, 2, "only the new subscription's own 2 payments should be returned");
        assert!(result.items.iter().all(|row| row.source_id == Some(new_subscription)));
    }

    #[test]
    fn list_financial_categories_returns_seeded_defaults() {
        let conn = setup_db();

        let categories = list_financial_categories(&conn).unwrap();

        assert_eq!(categories.len(), 7);
    }

    #[test]
    fn get_financial_statistics_reflects_a_registered_payment() {
        let mut conn = setup_db();
        let subscription_id = create_test_subscription(&mut conn, Some(12000.0));
        // `this_month` is matched against SQLite's own real clock
        // (`financial_transaction_repository::get_financial_statistics`,
        // `strftime('%Y-%m', entry_date) = strftime('%Y-%m', 'now')`),
        // so the payment's own `entry_date` must be derived from that
        // same clock rather than a fixed calendar date — otherwise this
        // test silently stops testing "this month" the moment real time
        // moves past whichever month was hardcoded. Same
        // `SELECT date('now')`-inside-the-test pattern already used by
        // `financial_transaction_repository::tests::get_financial_statistics_reflects_todays_transactions`.
        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();
        let mut input = valid_input(subscription_id, 12000.0);
        input.entry_date = today;
        register_subscription_payment(&mut conn, input).unwrap();

        let stats = get_financial_statistics(&conn).unwrap();

        assert_eq!(stats.this_month.revenue, 12000.0);
    }
}
