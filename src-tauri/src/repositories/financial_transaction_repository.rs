//! Repository layer for the Financial Transactions module (Phase
//! 10.7) — the crèche's accounting ledger, plus the one atomic
//! operation that both advances a `child_subscriptions` row's payment
//! progress and records the accounting entry it represents. Mirrors
//! `subscription_plan_repository.rs`'s exact shape (`SELECT_COLUMNS`/
//! row-mapper, an `XListFilter` struct, a sort-column whitelist).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::child_subscription::{ChildSubscription, PaymentStatus};
use crate::models::financial_category::FinancialCategory;
use crate::models::financial_transaction::{
    FinancialStatistics, FinancialTransaction, FinancialTransactionRow, PaymentMethod, PeriodFinancialStats,
    TransactionSourceType, TransactionType,
};

/// The seeded `financial_categories` row (migration 0011's own fixed
/// insertion order — "Abonnement enfant" is always id 1) used for
/// every automatic child-subscription-payment transaction. The same
/// "hardcoded id, structurally guaranteed by seed order" convention
/// `creche_settings_repository::SETTINGS_ID` already established for
/// its own singleton.
pub(crate) const CHILD_SUBSCRIPTION_CATEGORY_ID: i64 = 1;

/// Columns allowed in `ORDER BY` for `list_financial_transactions` —
/// same whitelist pattern as `subscription_plan_repository::ALLOWED_SORT_COLUMNS`,
/// pre-qualified with the `ft` table alias since the query joins
/// against `financial_categories`/`children`.
const ALLOWED_SORT_COLUMNS: &[(&str, &str)] = &[
    ("entry_date", "ft.entry_date"),
    ("amount", "ft.amount"),
    ("type", "ft.type"),
    ("created_at", "ft.created_at"),
];

const FT_SELECT_COLUMNS: &str = "id, type, category_id, amount, entry_date, source_type, source_id, \
     payment_method, notes, created_by, updated_by, created_at, updated_at";

/// Duplicated from `child_subscription_repository.rs`'s own
/// `SELECT_COLUMNS`/`map_row_to_child_subscription` (private there)
/// rather than shared — same documented tradeoff already made
/// repeatedly in this project. Needed here only so
/// `record_subscription_payment` can return the freshly-updated row
/// without a second round trip through another repository module.
const CS_SELECT_COLUMNS: &str = "id, child_id, subscription_id, start_date, end_date, amount_paid, \
     status, created_by, updated_by, created_at, updated_at, paid_amount, remaining_amount, payment_status";

fn map_row_to_financial_transaction(row: &Row) -> rusqlite::Result<FinancialTransaction> {
    Ok(FinancialTransaction {
        id: row.get(0)?,
        transaction_type: row.get(1)?,
        category_id: row.get(2)?,
        amount: row.get(3)?,
        entry_date: row.get(4)?,
        source_type: row.get(5)?,
        source_id: row.get(6)?,
        payment_method: row.get(7)?,
        notes: row.get(8)?,
        created_by: row.get(9)?,
        updated_by: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
    })
}

fn map_row_to_child_subscription(row: &Row) -> rusqlite::Result<ChildSubscription> {
    Ok(ChildSubscription {
        id: row.get(0)?,
        child_id: row.get(1)?,
        subscription_id: row.get(2)?,
        start_date: row.get(3)?,
        end_date: row.get(4)?,
        amount_paid: row.get(5)?,
        status: row.get(6)?,
        created_by: row.get(7)?,
        updated_by: row.get(8)?,
        created_at: row.get(9)?,
        updated_at: row.get(10)?,
        paid_amount: row.get(11)?,
        remaining_amount: row.get(12)?,
        payment_status: row.get(13)?,
    })
}

fn map_row_to_financial_transaction_row(row: &Row) -> rusqlite::Result<FinancialTransactionRow> {
    Ok(FinancialTransactionRow {
        id: row.get(0)?,
        transaction_type: row.get(1)?,
        category_id: row.get(2)?,
        category_name: row.get(3)?,
        amount: row.get(4)?,
        entry_date: row.get(5)?,
        source_type: row.get(6)?,
        source_id: row.get(7)?,
        source_child_first_name: row.get(8)?,
        source_child_last_name: row.get(9)?,
        payment_method: row.get(10)?,
        notes: row.get(11)?,
        created_at: row.get(12)?,
        created_by: row.get(13)?,
    })
}

fn map_row_to_financial_category(row: &Row) -> rusqlite::Result<FinancialCategory> {
    Ok(FinancialCategory {
        id: row.get(0)?,
        name: row.get(1)?,
        category_type: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
        is_active: row.get::<_, i64>(5)? != 0,
    })
}

/// Resolves a frontend-supplied sort field name against the fixed
/// column whitelist, returning the already-qualified (`ft.`-prefixed)
/// column to interpolate into `ORDER BY`. `None` for anything not in
/// the list.
pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS
        .iter()
        .find(|(field, _)| *field == name)
        .map(|(_, column)| *column)
}

/// Just enough of a `child_subscriptions` row to validate a payment
/// against — `final_amount` (the historically-locked `amount_paid`
/// column) and how much has already been received. `None` when the id
/// does not exist at all.
pub(crate) struct SubscriptionPaymentSnapshot {
    pub final_amount: Option<f64>,
    pub paid_amount: Option<f64>,
}

pub(crate) fn get_subscription_payment_snapshot(
    conn: &Connection,
    child_subscription_id: i64,
) -> rusqlite::Result<Option<SubscriptionPaymentSnapshot>> {
    conn.query_row(
        "SELECT amount_paid, paid_amount FROM child_subscriptions WHERE id = ?1",
        [child_subscription_id],
        |row| {
            Ok(SubscriptionPaymentSnapshot {
                final_amount: row.get(0)?,
                paid_amount: row.get(1)?,
            })
        },
    )
    .optional()
}

/// Already-validated data ready to be recorded. Built by the service
/// layer, which has already: verified the subscription exists and has
/// a known final amount, validated `amount` (positive, not exceeding
/// what remains), and computed `new_paid_amount`/`new_remaining_amount`/
/// `new_payment_status`/`notes` — this repository never re-derives or
/// re-checks any of that, mirroring every other repository in this
/// project.
pub(crate) struct RegisterSubscriptionPaymentInput {
    pub child_subscription_id: i64,
    pub amount: f64,
    pub entry_date: String,
    pub payment_method: Option<PaymentMethod>,
    pub notes: Option<String>,
    pub new_paid_amount: f64,
    pub new_remaining_amount: f64,
    pub new_payment_status: PaymentStatus,
}

/// Atomically (a) advances a child subscription's payment progress and
/// (b) inserts the corresponding `financial_transactions` row —
/// "Payment creation must be atomic" (this phase's own instruction):
/// both statements run inside one `rusqlite::Transaction`, so either
/// both are committed or neither is. This is the first `UPDATE`
/// `child_subscriptions` has ever had in this codebase — a
/// deliberately narrow one (only the 3 payment-tracking columns this
/// phase added, only for the exact row a payment applies to), entirely
/// orthogonal to the existing "a renewal only ever `INSERT`s, never
/// touches the row it renews" guarantee, which this leaves unchanged.
pub(crate) fn record_subscription_payment(
    conn: &mut Connection,
    input: &RegisterSubscriptionPaymentInput,
) -> rusqlite::Result<(ChildSubscription, FinancialTransaction)> {
    let tx = conn.transaction()?;

    tx.execute(
        "UPDATE child_subscriptions
         SET paid_amount = ?1, remaining_amount = ?2, payment_status = ?3,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?4",
        (
            input.new_paid_amount,
            input.new_remaining_amount,
            input.new_payment_status,
            input.child_subscription_id,
        ),
    )?;

    tx.execute(
        "INSERT INTO financial_transactions (
            type, category_id, amount, entry_date, source_type, source_id,
            payment_method, notes, created_by, updated_by, created_at, updated_at
        ) VALUES (
            'REVENUE', ?1, ?2, ?3, 'CHILD_SUBSCRIPTION', ?4, ?5, ?6,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
        )",
        (
            CHILD_SUBSCRIPTION_CATEGORY_ID,
            input.amount,
            &input.entry_date,
            input.child_subscription_id,
            &input.payment_method,
            &input.notes,
        ),
    )?;
    let transaction_id = tx.last_insert_rowid();

    let child_subscription = tx.query_row(
        &format!("SELECT {CS_SELECT_COLUMNS} FROM child_subscriptions WHERE id = ?1"),
        [input.child_subscription_id],
        map_row_to_child_subscription,
    )?;
    let financial_transaction = tx.query_row(
        &format!("SELECT {FT_SELECT_COLUMNS} FROM financial_transactions WHERE id = ?1"),
        [transaction_id],
        map_row_to_financial_transaction,
    )?;

    tx.commit()?;
    Ok((child_subscription, financial_transaction))
}

/// Already-validated listing parameters, matching
/// `SubscriptionPlanListFilter`'s AND-combined-filters shape.
/// `source_type`/`source_id` (Phase 10.7.2) are what the Subscription
/// Payment History view uses to scope this exact same query down to
/// one `child_subscriptions` row's own payments — reusing this list
/// function wholesale rather than writing a second, near-identical
/// query, per that phase's own "reuse existing queries" instruction.
pub(crate) struct FinancialTransactionListFilter {
    pub transaction_type: Option<TransactionType>,
    pub category_id: Option<i64>,
    pub source_type: Option<TransactionSourceType>,
    pub source_id: Option<i64>,
    pub payment_method: Option<PaymentMethod>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

const LIST_BASE_QUERY: &str = "
    FROM financial_transactions ft
    LEFT JOIN financial_categories fc ON fc.id = ft.category_id
    LEFT JOIN child_subscriptions cs ON ft.source_type = 'CHILD_SUBSCRIPTION' AND cs.id = ft.source_id
    LEFT JOIN children c ON c.id = cs.child_id
";

/// Returns one page of the Financial Transactions list matching
/// `filter`, plus the total number of matching rows (before
/// pagination) — same two-query shape as
/// `subscription_plan_repository::list_subscription_plans`.
pub(crate) fn list_financial_transactions(
    conn: &Connection,
    filter: &FinancialTransactionListFilter,
) -> rusqlite::Result<(Vec<FinancialTransactionRow>, i64)> {
    // Cancelled charges (Phase 18) live on the Charges page; this
    // ledger list and its statistics only ever show active rows.
    let mut conditions: Vec<String> = vec!["ft.status = 'ACTIVE'".to_string()];
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(transaction_type) = filter.transaction_type {
        conditions.push("ft.type = ?".to_string());
        params.push(Box::new(transaction_type));
    }

    if let Some(category_id) = filter.category_id {
        conditions.push("ft.category_id = ?".to_string());
        params.push(Box::new(category_id));
    }

    if let Some(source_type) = filter.source_type {
        conditions.push("ft.source_type = ?".to_string());
        params.push(Box::new(source_type));
    }

    if let Some(source_id) = filter.source_id {
        conditions.push("ft.source_id = ?".to_string());
        params.push(Box::new(source_id));
    }

    if let Some(payment_method) = filter.payment_method {
        conditions.push("ft.payment_method = ?".to_string());
        params.push(Box::new(payment_method));
    }

    if let Some(date_from) = &filter.date_from {
        conditions.push("ft.entry_date >= ?".to_string());
        params.push(Box::new(date_from.clone()));
    }

    if let Some(date_to) = &filter.date_to {
        conditions.push("ft.entry_date <= ?".to_string());
        params.push(Box::new(date_to.clone()));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) {LIST_BASE_QUERY} {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT ft.id, ft.type, ft.category_id, fc.name, ft.amount, ft.entry_date, \
         ft.source_type, ft.source_id, c.first_name, c.last_name, ft.payment_method, \
         ft.notes, ft.created_at, ft.created_by \
         {LIST_BASE_QUERY} {where_clause} ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_financial_transaction_row,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

/// Every seeded financial category — small, fixed lookup table, no
/// pagination needed (mirrors `subscription_plan_repository`'s own
/// reasoning for any similarly-small reference list).
pub(crate) fn list_financial_categories(conn: &Connection) -> rusqlite::Result<Vec<FinancialCategory>> {
    let mut statement = conn.prepare("SELECT id, name, type, created_at, updated_at, is_active FROM financial_categories ORDER BY type, name")?;
    let items = statement
        .query_map([], map_row_to_financial_category)?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(items)
}

/// Global Daily/Weekly/Monthly revenue/expense/balance statistics — see
/// `FinancialStatistics`'s own doc comment for the exact window
/// definitions. One query, `COALESCE`d to `0` for each of the 6 sums.
pub(crate) fn get_financial_statistics(conn: &Connection) -> rusqlite::Result<FinancialStatistics> {
    let (today_revenue, today_expenses, week_revenue, week_expenses, month_revenue, month_expenses): (
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) = conn.query_row(
        "SELECT
            COALESCE(SUM(CASE WHEN entry_date = date('now') AND type = 'REVENUE' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN entry_date = date('now') AND type = 'EXPENSE' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN entry_date >= date('now', '-6 days') AND type = 'REVENUE' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN entry_date >= date('now', '-6 days') AND type = 'EXPENSE' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN strftime('%Y-%m', entry_date) = strftime('%Y-%m', 'now') AND type = 'REVENUE' THEN amount ELSE 0 END), 0),
            COALESCE(SUM(CASE WHEN strftime('%Y-%m', entry_date) = strftime('%Y-%m', 'now') AND type = 'EXPENSE' THEN amount ELSE 0 END), 0)
         FROM financial_transactions WHERE status = 'ACTIVE'",
        [],
        |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?, row.get(4)?, row.get(5)?)),
    )?;

    Ok(FinancialStatistics {
        today: PeriodFinancialStats {
            revenue: today_revenue,
            expenses: today_expenses,
            balance: today_revenue - today_expenses,
        },
        this_week: PeriodFinancialStats {
            revenue: week_revenue,
            expenses: week_expenses,
            balance: week_revenue - week_expenses,
        },
        this_month: PeriodFinancialStats {
            revenue: month_revenue,
            expenses: month_expenses,
            balance: month_revenue - month_expenses,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::financial_transaction::TransactionSourceType;
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_child(conn: &mut Connection, last_name: &str) -> i64 {
        child_repository::insert_child(
            conn,
            &NewChild {
                first_name: "Ahmed".to_string(),
                last_name: last_name.to_string(),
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

    fn create_test_plan(conn: &Connection, price: f64) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price,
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

    fn create_test_subscription(conn: &Connection, child_id: i64, subscription_id: i64, amount_paid: Option<f64>) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
        .id
    }

    fn default_filter() -> FinancialTransactionListFilter {
        FinancialTransactionListFilter {
            transaction_type: None,
            category_id: None,
            source_type: None,
            source_id: None,
            payment_method: None,
            date_from: None,
            date_to: None,
            sort_column: "ft.entry_date",
            sort_direction: "DESC",
            page: 1,
            page_size: 25,
        }
    }

    #[test]
    fn list_financial_categories_returns_the_seven_seeded_defaults() {
        let conn = setup_db();

        let categories = list_financial_categories(&conn).unwrap();

        assert_eq!(categories.len(), 7);
        assert!(categories.iter().any(|category| category.name == "Abonnement enfant"));
    }

    #[test]
    fn get_subscription_payment_snapshot_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_subscription_payment_snapshot(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_subscription_payment_snapshot_reflects_a_freshly_assigned_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_id = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));

        let snapshot = get_subscription_payment_snapshot(&conn, subscription_id).unwrap().unwrap();

        assert_eq!(snapshot.final_amount, Some(12000.0));
        assert_eq!(snapshot.paid_amount, Some(0.0));
    }

    #[test]
    fn record_subscription_payment_creates_a_partial_payment_atomically() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_id = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));

        let input = RegisterSubscriptionPaymentInput {
            child_subscription_id: subscription_id,
            amount: 5000.0,
            entry_date: "2026-09-05".to_string(),
            payment_method: Some(PaymentMethod::Cash),
            notes: Some("Paiement partiel de l'abonnement enfant".to_string()),
            new_paid_amount: 5000.0,
            new_remaining_amount: 7000.0,
            new_payment_status: PaymentStatus::Partial,
        };

        let (subscription, transaction) = record_subscription_payment(&mut conn, &input).unwrap();

        assert_eq!(subscription.paid_amount, Some(5000.0));
        assert_eq!(subscription.remaining_amount, Some(7000.0));
        assert_eq!(subscription.payment_status, Some(PaymentStatus::Partial));

        assert_eq!(transaction.amount, 5000.0);
        assert_eq!(transaction.transaction_type, TransactionType::Revenue);
        assert_eq!(transaction.source_type, TransactionSourceType::ChildSubscription);
        assert_eq!(transaction.source_id, Some(subscription_id));
        assert_eq!(transaction.category_id, Some(CHILD_SUBSCRIPTION_CATEGORY_ID));
        assert_eq!(transaction.payment_method, Some(PaymentMethod::Cash));
    }

    #[test]
    fn record_subscription_payment_can_be_called_twice_to_complete_a_payment() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_id = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));

        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_id,
                amount: 5000.0,
                entry_date: "2026-09-05".to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: 5000.0,
                new_remaining_amount: 7000.0,
                new_payment_status: PaymentStatus::Partial,
            },
        )
        .unwrap();

        let (subscription, _) = record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_id,
                amount: 7000.0,
                entry_date: "2026-09-20".to_string(),
                payment_method: Some(PaymentMethod::BankTransfer),
                notes: None,
                new_paid_amount: 12000.0,
                new_remaining_amount: 0.0,
                new_payment_status: PaymentStatus::Paid,
            },
        )
        .unwrap();

        assert_eq!(subscription.paid_amount, Some(12000.0));
        assert_eq!(subscription.remaining_amount, Some(0.0));
        assert_eq!(subscription.payment_status, Some(PaymentStatus::Paid));

        let total_transactions: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM financial_transactions WHERE source_id = ?1",
                [subscription_id],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(total_transactions, 2, "both payments must have created their own transaction row");
    }

    #[test]
    fn list_financial_transactions_resolves_category_name_and_source_child() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_id = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));

        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_id,
                amount: 12000.0,
                entry_date: "2026-09-05".to_string(),
                payment_method: Some(PaymentMethod::Card),
                notes: Some("Paiement complet de l'abonnement enfant".to_string()),
                new_paid_amount: 12000.0,
                new_remaining_amount: 0.0,
                new_payment_status: PaymentStatus::Paid,
            },
        )
        .unwrap();

        let filter = default_filter();
        let (items, total) = list_financial_transactions(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].category_name.as_deref(), Some("Abonnement enfant"));
        assert_eq!(items[0].source_child_first_name.as_deref(), Some("Ahmed"));
        assert_eq!(items[0].source_child_last_name.as_deref(), Some("Doe"));
        assert_eq!(items[0].created_by, None);
    }

    #[test]
    fn list_financial_transactions_filters_by_type_and_date_range() {
        let conn = setup_db();
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('EXPENSE', 3000.0, '2026-09-10', 'OTHER', '2026-09-10T00:00:00Z', '2026-09-10T00:00:00Z')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('REVENUE', 4000.0, '2026-01-01', 'OTHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [],
        )
        .unwrap();

        let filter = FinancialTransactionListFilter {
            transaction_type: Some(TransactionType::Expense),
            date_from: Some("2026-09-01".to_string()),
            date_to: Some("2026-09-30".to_string()),
            ..default_filter()
        };
        let (items, total) = list_financial_transactions(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].amount, 3000.0);
    }

    // --- Phase 10.7.2: scoping the list to one subscription's own payment history ---

    #[test]
    fn list_financial_transactions_filters_by_source_type_and_source_id() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_a = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));
        let subscription_b = create_test_subscription(&conn, child_id, plan_id, Some(9000.0));

        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_a,
                amount: 5000.0,
                entry_date: "2026-09-05".to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: 5000.0,
                new_remaining_amount: 7000.0,
                new_payment_status: PaymentStatus::Partial,
            },
        )
        .unwrap();
        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_a,
                amount: 7000.0,
                entry_date: "2026-09-20".to_string(),
                payment_method: Some(PaymentMethod::BankTransfer),
                notes: None,
                new_paid_amount: 12000.0,
                new_remaining_amount: 0.0,
                new_payment_status: PaymentStatus::Paid,
            },
        )
        .unwrap();
        // A payment on a *different* subscription for the same child — must never leak into subscription_a's own history.
        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_b,
                amount: 9000.0,
                entry_date: "2026-10-01".to_string(),
                payment_method: Some(PaymentMethod::Card),
                notes: None,
                new_paid_amount: 9000.0,
                new_remaining_amount: 0.0,
                new_payment_status: PaymentStatus::Paid,
            },
        )
        .unwrap();

        let filter = FinancialTransactionListFilter {
            source_type: Some(TransactionSourceType::ChildSubscription),
            source_id: Some(subscription_a),
            ..default_filter()
        };
        let (items, total) = list_financial_transactions(&conn, &filter).unwrap();

        assert_eq!(total, 2, "only subscription_a's own 2 payments should be returned");
        assert!(items.iter().all(|row| row.source_id == Some(subscription_a)));
        assert!(items.iter().any(|row| row.amount == 5000.0));
        assert!(items.iter().any(|row| row.amount == 7000.0));
    }

    #[test]
    fn list_financial_transactions_filters_by_payment_method() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 12000.0);
        let subscription_id = create_test_subscription(&conn, child_id, plan_id, Some(12000.0));

        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_id,
                amount: 5000.0,
                entry_date: "2026-09-05".to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: 5000.0,
                new_remaining_amount: 7000.0,
                new_payment_status: PaymentStatus::Partial,
            },
        )
        .unwrap();
        record_subscription_payment(
            &mut conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id: subscription_id,
                amount: 7000.0,
                entry_date: "2026-09-20".to_string(),
                payment_method: Some(PaymentMethod::BankTransfer),
                notes: None,
                new_paid_amount: 12000.0,
                new_remaining_amount: 0.0,
                new_payment_status: PaymentStatus::Paid,
            },
        )
        .unwrap();

        let filter = FinancialTransactionListFilter {
            payment_method: Some(PaymentMethod::Cash),
            ..default_filter()
        };
        let (items, total) = list_financial_transactions(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].amount, 5000.0);
    }

    #[test]
    fn get_financial_statistics_reflects_todays_transactions() {
        let conn = setup_db();
        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('REVENUE', 5000.0, ?1, 'OTHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [&today],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, created_at, updated_at)
             VALUES ('EXPENSE', 2000.0, ?1, 'OTHER', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')",
            [&today],
        )
        .unwrap();

        let stats = get_financial_statistics(&conn).unwrap();

        assert_eq!(stats.today.revenue, 5000.0);
        assert_eq!(stats.today.expenses, 2000.0);
        assert_eq!(stats.today.balance, 3000.0);
        assert_eq!(stats.this_week.revenue, 5000.0);
        assert_eq!(stats.this_month.revenue, 5000.0);
    }

    #[test]
    fn get_financial_statistics_is_zero_for_an_empty_database() {
        let conn = setup_db();

        let stats = get_financial_statistics(&conn).unwrap();

        assert_eq!(stats.today.revenue, 0.0);
        assert_eq!(stats.today.expenses, 0.0);
        assert_eq!(stats.today.balance, 0.0);
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("entry_date"), Some("ft.entry_date"));
        assert_eq!(resolve_sort_column("id; DROP TABLE financial_transactions"), None);
    }
}
