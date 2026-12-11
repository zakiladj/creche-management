//! Repository layer for the Child Subscription module (Phase 10.4) —
//! a child's concrete subscription history, distinct from the reusable
//! `subscription_plans` templates (see `subscription_plan_repository.rs`).
//! Mirrors `child_repository.rs`'s "list/count by foreign id" functions
//! in shape (`list_children_by_class`/`count_children_in_class`'s own
//! "no existence check, unknown id yields empty/0" convention, applied
//! here to `child_id`).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::child_subscription::{
    ChildSubscription, ChildSubscriptionOverviewRow, ChildSubscriptionOverviewStatistics, ChildSubscriptionStatus,
};

/// Extended in Phase 10.7 with the 3 trailing payment-tracking columns
/// (`paid_amount`/`remaining_amount`/`payment_status`) — appended, not
/// interleaved, so every existing positional `row.get(index)` above
/// them keeps working unchanged.
const SELECT_COLUMNS: &str = "id, child_id, subscription_id, start_date, end_date, amount_paid, \
     status, created_by, updated_by, created_at, updated_at, paid_amount, remaining_amount, payment_status";

/// Already-validated data ready to be inserted. Built by the service
/// layer — `end_date` has already been computed (via `compute_end_date`
/// below) by the time this reaches here; this repository never derives
/// it itself. `created_by`/`updated_by` are deliberately absent — see
/// `ChildSubscription`'s own doc comment; always written as `NULL`.
pub(crate) struct NewChildSubscription {
    pub child_id: i64,
    pub subscription_id: i64,
    pub start_date: String,
    pub end_date: String,
    pub amount_paid: Option<f64>,
    pub status: ChildSubscriptionStatus,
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

/// Computes `start_date + duration_days` via SQLite's own `date()`
/// function — the same "let SQLite do date arithmetic, no date/time
/// crate needed" convention this project already uses for
/// `created_at`/`updated_at` (`strftime`). Handles month-length/leap
/// -year correctness for free; a hand-rolled Rust equivalent would only
/// duplicate logic SQLite already gets right.
pub(crate) fn compute_end_date(conn: &Connection, start_date: &str, duration_days: i64) -> rusqlite::Result<String> {
    conn.query_row(
        "SELECT date(?1, '+' || ?2 || ' days')",
        (start_date, duration_days),
        |row| row.get(0),
    )
}

/// Inserts a new child subscription. `created_at`/`updated_at` are set
/// to the current UTC time via SQLite's own `strftime`, the same
/// convention as `child_repository::insert_child`. Phase 10.7:
/// `paid_amount`/`remaining_amount`/`payment_status` are initialized
/// from `data.amount_paid` alone (`0`/`amount_paid`/`'UNPAID'` when a
/// final amount is known, `NULL`/`NULL`/`NULL` otherwise) — the same
/// backfill rule migration 0011 applied to every pre-existing row,
/// applied here to every newly-inserted one. This never touches the
/// discount/`end_date` computation above it; a fresh subscription
/// simply starts unpaid, exactly like a real one would.
pub(crate) fn create_child_subscription(
    conn: &Connection,
    data: &NewChildSubscription,
) -> rusqlite::Result<ChildSubscription> {
    conn.execute(
        "INSERT INTO child_subscriptions (
            child_id, subscription_id, start_date, end_date, amount_paid,
            status, created_by, updated_by, created_at, updated_at,
            paid_amount, remaining_amount, payment_status
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'),
            CASE WHEN ?5 IS NOT NULL THEN 0 ELSE NULL END,
            ?5,
            CASE WHEN ?5 IS NOT NULL THEN 'UNPAID' ELSE NULL END
        )",
        (
            &data.child_id,
            &data.subscription_id,
            &data.start_date,
            &data.end_date,
            &data.amount_paid,
            &data.status,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM child_subscriptions WHERE id = ?1"),
        [id],
        map_row_to_child_subscription,
    )
}

/// Fetches a single child subscription by id, or `Ok(None)` if it does
/// not exist.
pub(crate) fn get_child_subscription_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<ChildSubscription>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM child_subscriptions WHERE id = ?1"),
        [id],
        map_row_to_child_subscription,
    )
    .optional()
}

/// Every subscription a child has ever had, most recently started
/// first. Deliberately unpaginated, like
/// `parent_document_repository::get_parent_documents` — one child's
/// subscription history is bounded by how many times a daycare
/// re-subscribes the same child, never large enough to need
/// `LIMIT`/`OFFSET`. No existence check on `child_id` — an unknown id
/// simply yields an empty list, the same convention
/// `child_repository::list_children_by_class` already uses.
pub(crate) fn list_child_subscriptions_by_child(
    conn: &Connection,
    child_id: i64,
) -> rusqlite::Result<Vec<ChildSubscription>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {SELECT_COLUMNS} FROM child_subscriptions WHERE child_id = ?1 ORDER BY start_date DESC, id DESC"
    ))?;

    let items = statement
        .query_map([child_id], map_row_to_child_subscription)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(items)
}

/// The child's "current" subscription — defined as the most recently
/// *started* one (`ORDER BY start_date DESC, id DESC LIMIT 1`), tie
/// -broken by insertion order. Deliberately not "the one whose date
/// range contains today": that would require comparing against
/// SQLite's own notion of "now" on every read for a value that isn't
/// actually stored anywhere, and this phase's spec only ever asks to
/// "view the child's current subscription" — the latest assignment —
/// not to reconcile it against today's date. `Ok(None)` if the child
/// has never been subscribed to anything.
pub(crate) fn get_current_child_subscription(
    conn: &Connection,
    child_id: i64,
) -> rusqlite::Result<Option<ChildSubscription>> {
    conn.query_row(
        &format!(
            "SELECT {SELECT_COLUMNS} FROM child_subscriptions WHERE child_id = ?1 \
             ORDER BY start_date DESC, id DESC LIMIT 1"
        ),
        [child_id],
        map_row_to_child_subscription,
    )
    .optional()
}

/// Whether `child_subscription_id` is `child_id`'s very first
/// subscription ever (Phase 16.4) — true iff no *other* row for this
/// same `child_id` has a smaller `id`. `id` is a reliable proxy for
/// "created earlier" here: this table's only write path
/// (`create_child_subscription`, called exclusively by
/// `child_subscription_service::assign_subscription_to_child`) always
/// inserts in real chronological order, there is no bulk-import/
/// backdating feature that could reorder creation vs. insertion.
///
/// This is a stable, purely-derived historical fact, not a stored
/// flag: once computed for a given row it can never change later, even
/// after the child gets a second, third, etc. subscription — a later
/// insert always receives a *larger* `id`, so it can never retroactively
/// become "the one with no earlier sibling." This is what lets a
/// receipt regenerated long after the fact (rule 80: always on-demand,
/// never cached) keep showing the exact same classification for an old
/// row it always has, satisfying this phase's own historical
/// -immutability requirement without a new column.
///
/// Deliberately counts a `CANCELLED` row as real prior history too
/// (see `ChildSubscriptionStatus`'s own doc comment: `CANCELLED` is an
/// explicit admin action taken on a subscription that was genuinely
/// created and assigned — never a "this never really happened" voided
/// state; the model has no such state to distinguish from a real one).
pub(crate) fn is_first_subscription_for_child(
    conn: &Connection,
    child_id: i64,
    child_subscription_id: i64,
) -> rusqlite::Result<bool> {
    let has_earlier_subscription: bool = conn.query_row(
        "SELECT EXISTS(SELECT 1 FROM child_subscriptions WHERE child_id = ?1 AND id < ?2)",
        (child_id, child_subscription_id),
        |row| row.get(0),
    )?;
    Ok(!has_earlier_subscription)
}

/// The `ACTIVE` child subscription whose `[start_date, end_date]`
/// range covers `date` (Phase 11.1) — a deliberately different notion
/// of "current" than `get_current_child_subscription` above (that
/// function's own doc comment explicitly disclaims being "the one
/// whose date range contains today"). This is the one the Attendance
/// module resolves `day_type` through (Approved Business Decision #5:
/// "resolve the subscription active FOR THE ATTENDANCE DATE," not the
/// most recently started one) — a child who changes plans over time
/// has each attendance day resolved against whichever subscription was
/// actually active that day, never their latest one. `CANCELLED`
/// subscriptions never match, even if their date range covers `date`.
/// `ORDER BY start_date DESC LIMIT 1` is a defensive tie-break for the
/// should-never-happen case of overlapping `ACTIVE` ranges; in the
/// normal case at most one row matches. `Ok(None)` when no `ACTIVE`
/// subscription's range covers `date` — the caller must never
/// fabricate a day type in that case.
///
/// No new index was added for this query: the existing
/// `idx_child_subscriptions_child_id` index (migration 0009) already
/// narrows it to one child's own subscription history before the
/// `status`/`start_date`/`end_date` filters run in memory, and that
/// history is bounded by how many times a daycare re-subscribes the
/// same child — never large enough to justify a composite index (the
/// same reasoning `list_child_subscriptions_by_child`'s own doc
/// comment already gives for staying unpaginated).
pub(crate) fn find_active_subscription_for_date(
    conn: &Connection,
    child_id: i64,
    date: &str,
) -> rusqlite::Result<Option<ChildSubscription>> {
    conn.query_row(
        &format!(
            "SELECT {SELECT_COLUMNS} FROM child_subscriptions \
             WHERE child_id = ?1 AND status = 'ACTIVE' AND start_date <= ?2 AND end_date >= ?2 \
             ORDER BY start_date DESC LIMIT 1"
        ),
        (child_id, date),
        map_row_to_child_subscription,
    )
    .optional()
}

/// How many children are currently subscribed (any status) to
/// `subscription_id` — not used by any command this phase, but a
/// natural counterpart to `child_repository::count_children_in_class`,
/// kept here in case a future step wants a plan's "active subscribers"
/// count without re-deriving this query.
pub(crate) fn count_subscriptions_for_plan(conn: &Connection, subscription_id: i64) -> rusqlite::Result<i64> {
    conn.query_row(
        "SELECT COUNT(*) FROM child_subscriptions WHERE subscription_id = ?1",
        [subscription_id],
        |row| row.get(0),
    )
}

/// Escapes `%`, `_` and the escape character itself so a search term is
/// matched literally rather than as a `LIKE` pattern. Duplicated from
/// `subscription_plan_repository::escape_like` (private there) rather
/// than shared — same documented tradeoff already made repeatedly in
/// this project.
fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\").replace('%', "\\%").replace('_', "\\_")
}

/// A subscription's computed status tier for the Subscription
/// Monitoring list (Phase 10.6), mirroring
/// `subscription-format.ts`'s `isSubscriptionExpired`/
/// `isSubscriptionNearExpiry` — a necessary Rust-side duplicate of that
/// same frontend rule (the same "necessarily duplicated across the
/// Rust/TS boundary" tradeoff `pdf_service.rs`'s own
/// `subscription_status_label_fr` already accepts), needed here only
/// because rule 44 requires this filter to run in SQL, not client-side.
/// The 5-day window in `sql_condition` below must be kept in sync with
/// `NEAR_EXPIRY_DAYS` in `subscription-format.ts` if that shared
/// threshold is ever revisited again.
pub(crate) enum SubscriptionOverviewStatusFilter {
    Active,
    ExpiringSoon,
    Expired,
}

impl SubscriptionOverviewStatusFilter {
    fn sql_condition(&self) -> &'static str {
        match self {
            SubscriptionOverviewStatusFilter::Active => "date(cs.end_date) > date('now', '+5 days')",
            SubscriptionOverviewStatusFilter::ExpiringSoon => {
                "date(cs.end_date) >= date('now') AND date(cs.end_date) <= date('now', '+5 days')"
            }
            SubscriptionOverviewStatusFilter::Expired => "date(cs.end_date) < date('now')",
        }
    }
}

/// Already-validated listing parameters for the Subscription Monitoring
/// list — same AND-combined-filters shape as `SubscriptionPlanListFilter`/
/// `EmployeeListFilter`, extended with a date-range pair for both
/// `start_date` and `end_date`. Deliberately has no `sort_column` field
/// (unlike every other `*ListFilter` in this project): this phase's own
/// spec never asks for sortable columns on this table, only
/// search/filter/pagination — the list is always ordered
/// soonest-to-expire first (see `list_child_subscriptions_overview`).
pub(crate) struct ChildSubscriptionOverviewFilter {
    pub search: Option<String>,
    pub class_id: Option<i64>,
    pub status: Option<SubscriptionOverviewStatusFilter>,
    pub start_date_from: Option<String>,
    pub start_date_to: Option<String>,
    pub end_date_from: Option<String>,
    pub end_date_to: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// `FROM`/`JOIN` clause shared by `list_child_subscriptions_overview`
/// and `get_child_subscriptions_overview_statistics` — one row per
/// child who has ever been subscribed, always that child's *current*
/// (most recently started) `child_subscriptions` row, the same
/// correlated-subquery definition `get_current_child_subscription`
/// already uses above, just applied to every child at once. A child
/// with no subscription history at all is simply absent, exactly like
/// `get_current_child_subscription` returning `None` for them.
const OVERVIEW_BASE_QUERY: &str = "
    FROM children c
    JOIN child_subscriptions cs ON cs.id = (
        SELECT cs2.id FROM child_subscriptions cs2
        WHERE cs2.child_id = c.id
        ORDER BY cs2.start_date DESC, cs2.id DESC
        LIMIT 1
    )
    JOIN subscription_plans sp ON sp.id = cs.subscription_id
    LEFT JOIN classes cls ON cls.id = c.class_id
";

fn map_row_to_overview_row(row: &Row) -> rusqlite::Result<ChildSubscriptionOverviewRow> {
    Ok(ChildSubscriptionOverviewRow {
        child_subscription_id: row.get(0)?,
        child_id: row.get(1)?,
        child_first_name: row.get(2)?,
        child_last_name: row.get(3)?,
        child_photo_path: row.get(4)?,
        class_id: row.get(5)?,
        class_name: row.get(6)?,
        subscription_id: row.get(7)?,
        plan_title: row.get(8)?,
        subscription_type: row.get(9)?,
        start_date: row.get(10)?,
        end_date: row.get(11)?,
    })
}

/// Builds the `WHERE` conditions/params shared by
/// `list_child_subscriptions_overview`'s count and select queries.
fn build_overview_conditions(filter: &ChildSubscriptionOverviewFilter) -> (Vec<String>, Vec<Box<dyn rusqlite::ToSql>>) {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(search) = &filter.search {
        let pattern = format!("%{}%", escape_like(search));
        conditions.push("(c.first_name LIKE ? ESCAPE '\\' OR c.last_name LIKE ? ESCAPE '\\')".to_string());
        params.push(Box::new(pattern.clone()));
        params.push(Box::new(pattern));
    }

    if let Some(class_id) = filter.class_id {
        conditions.push("c.class_id = ?".to_string());
        params.push(Box::new(class_id));
    }

    if let Some(status) = &filter.status {
        conditions.push(status.sql_condition().to_string());
    }

    if let Some(start_date_from) = &filter.start_date_from {
        conditions.push("cs.start_date >= ?".to_string());
        params.push(Box::new(start_date_from.clone()));
    }

    if let Some(start_date_to) = &filter.start_date_to {
        conditions.push("cs.start_date <= ?".to_string());
        params.push(Box::new(start_date_to.clone()));
    }

    if let Some(end_date_from) = &filter.end_date_from {
        conditions.push("cs.end_date >= ?".to_string());
        params.push(Box::new(end_date_from.clone()));
    }

    if let Some(end_date_to) = &filter.end_date_to {
        conditions.push("cs.end_date <= ?".to_string());
        params.push(Box::new(end_date_to.clone()));
    }

    (conditions, params)
}

/// Returns one page of the Subscription Monitoring list matching
/// `filter`, plus the total number of matching rows (before
/// pagination) — same two-query (`COUNT(*)` then `SELECT ... LIMIT`)
/// shape as `subscription_plan_repository::list_subscription_plans`.
/// Always ordered soonest-to-expire first (`cs.end_date ASC`) — see
/// `ChildSubscriptionOverviewFilter`'s own doc comment on why there is
/// no sort whitelist here.
pub(crate) fn list_child_subscriptions_overview(
    conn: &Connection,
    filter: &ChildSubscriptionOverviewFilter,
) -> rusqlite::Result<(Vec<ChildSubscriptionOverviewRow>, i64)> {
    let (conditions, mut params) = build_overview_conditions(filter);

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) {OVERVIEW_BASE_QUERY} {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT cs.id, c.id, c.first_name, c.last_name, c.photo_path, c.class_id, cls.name, \
         cs.subscription_id, sp.title, sp.subscription_type, cs.start_date, cs.end_date \
         {OVERVIEW_BASE_QUERY} {where_clause} ORDER BY cs.end_date ASC, cs.id ASC LIMIT ? OFFSET ?"
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_overview_row,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

/// Global counts for the Subscription Monitoring page's statistics
/// cards — one query, `COALESCE`d to `0` since `SUM` over zero matching
/// rows is `NULL`. Never affected by any list filter — see
/// `ChildSubscriptionOverviewStatistics`'s own doc comment.
pub(crate) fn get_child_subscriptions_overview_statistics(
    conn: &Connection,
) -> rusqlite::Result<ChildSubscriptionOverviewStatistics> {
    let sql = format!(
        "SELECT \
            COUNT(*), \
            COALESCE(SUM(CASE WHEN date(cs.end_date) > date('now', '+5 days') THEN 1 ELSE 0 END), 0), \
            COALESCE(SUM(CASE WHEN date(cs.end_date) >= date('now') AND date(cs.end_date) <= date('now', '+5 days') THEN 1 ELSE 0 END), 0), \
            COALESCE(SUM(CASE WHEN date(cs.end_date) < date('now') THEN 1 ELSE 0 END), 0) \
         {OVERVIEW_BASE_QUERY}"
    );

    conn.query_row(&sql, [], |row| {
        Ok(ChildSubscriptionOverviewStatistics {
            total: row.get(0)?,
            active: row.get(1)?,
            expiring_soon: row.get(2)?,
            expired: row.get(3)?,
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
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

    fn create_test_plan_with_day_type(conn: &Connection, day_type: DayType) -> i64 {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: SubscriptionType::Monthly,
                duration_days: 30,
                price: 8000.0,
                registration_fee: None,
                books_fee: None,
                description: None,
                status: SubscriptionPlanStatus::Active,
                day_type,
            },
        )
        .unwrap()
        .id
    }

    #[test]
    fn compute_end_date_adds_duration_days_to_start_date() {
        let conn = setup_db();

        let end_date = compute_end_date(&conn, "2026-09-01", 30).unwrap();

        assert_eq!(end_date, "2026-10-01");
    }

    #[test]
    fn compute_end_date_handles_month_and_year_boundaries() {
        let conn = setup_db();

        assert_eq!(compute_end_date(&conn, "2026-01-15", 365).unwrap(), "2027-01-15");
        assert_eq!(compute_end_date(&conn, "2026-12-20", 15).unwrap(), "2027-01-04");
    }

    #[test]
    fn create_child_subscription_inserts_and_returns_the_row() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let subscription_id = create_test_plan(&conn, 30);

        let subscription = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert_eq!(subscription.child_id, child_id);
        assert_eq!(subscription.subscription_id, subscription_id);
        assert_eq!(subscription.start_date, "2026-09-01");
        assert_eq!(subscription.end_date, "2026-09-30");
        assert_eq!(subscription.status, ChildSubscriptionStatus::Active);
        assert_eq!(subscription.amount_paid, None);
        assert_eq!(subscription.created_by, None);
    }

    #[test]
    fn get_child_subscription_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_child_subscription_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn list_child_subscriptions_by_child_orders_most_recent_first() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let subscription_id = create_test_plan(&conn, 30);

        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        let history = list_child_subscriptions_by_child(&conn, child_id).unwrap();

        assert_eq!(history.len(), 2);
        assert_eq!(history[0].start_date, "2026-09-01");
        assert_eq!(history[1].start_date, "2026-01-01");
    }

    #[test]
    fn list_child_subscriptions_by_child_returns_empty_for_unknown_child() {
        let conn = setup_db();
        assert!(list_child_subscriptions_by_child(&conn, 999).unwrap().is_empty());
    }

    #[test]
    fn get_current_child_subscription_returns_the_most_recently_started_one() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let subscription_id = create_test_plan(&conn, 30);

        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        let current = get_current_child_subscription(&conn, child_id).unwrap().expect("a subscription exists");

        assert_eq!(current.start_date, "2026-09-01");
    }

    #[test]
    fn get_current_child_subscription_returns_none_for_a_child_with_no_history() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");

        assert!(get_current_child_subscription(&conn, child_id).unwrap().is_none());
    }

    #[test]
    fn find_active_subscription_for_date_resolves_the_subscription_covering_that_date() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan_with_day_type(&conn, DayType::HalfDay);
        child_subscription_repository_create(
            &conn,
            child_id,
            plan_id,
            "2026-01-01",
            "2026-01-31",
            ChildSubscriptionStatus::Active,
        );

        let found = find_active_subscription_for_date(&conn, child_id, "2026-01-15").unwrap();
        assert!(found.is_some());
        assert_eq!(found.unwrap().subscription_id, plan_id);

        assert!(find_active_subscription_for_date(&conn, child_id, "2026-02-01").unwrap().is_none());
        assert!(find_active_subscription_for_date(&conn, child_id, "2025-12-31").unwrap().is_none());
    }

    #[test]
    fn find_active_subscription_for_date_ignores_cancelled_subscriptions() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan_with_day_type(&conn, DayType::FullDay);
        child_subscription_repository_create(
            &conn,
            child_id,
            plan_id,
            "2026-01-01",
            "2026-01-31",
            ChildSubscriptionStatus::Cancelled,
        );

        assert!(find_active_subscription_for_date(&conn, child_id, "2026-01-15").unwrap().is_none());
    }

    #[test]
    fn find_active_subscription_for_date_resolves_the_historically_correct_subscription_after_a_plan_change() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let half_day_plan = create_test_plan_with_day_type(&conn, DayType::HalfDay);
        let full_day_plan = create_test_plan_with_day_type(&conn, DayType::FullDay);

        child_subscription_repository_create(
            &conn,
            child_id,
            half_day_plan,
            "2026-01-01",
            "2026-01-31",
            ChildSubscriptionStatus::Active,
        );
        child_subscription_repository_create(
            &conn,
            child_id,
            full_day_plan,
            "2026-02-01",
            "2026-02-28",
            ChildSubscriptionStatus::Active,
        );

        let january = find_active_subscription_for_date(&conn, child_id, "2026-01-15").unwrap().expect("january subscription");
        assert_eq!(january.subscription_id, half_day_plan);
        let january_plan = subscription_plan_repository::get_subscription_plan_by_id(&conn, january.subscription_id)
            .unwrap()
            .expect("plan exists");
        assert_eq!(january_plan.day_type, DayType::HalfDay);

        let february = find_active_subscription_for_date(&conn, child_id, "2026-02-15").unwrap().expect("february subscription");
        assert_eq!(february.subscription_id, full_day_plan);
        let february_plan = subscription_plan_repository::get_subscription_plan_by_id(&conn, february.subscription_id)
            .unwrap()
            .expect("plan exists");
        assert_eq!(february_plan.day_type, DayType::FullDay);

        // History preserved: both rows still present, neither overwritten
        // by the other (Approved Business Decisions #6/#7).
        let history = list_child_subscriptions_by_child(&conn, child_id).unwrap();
        assert_eq!(history.len(), 2);
    }

    /// Small helper used only by the `find_active_subscription_for_date`
    /// tests above — inserts a child subscription with explicit
    /// `start_date`/`end_date`/`status`, bypassing `compute_end_date`
    /// (these tests need full control over both dates, unlike every
    /// other test in this module which only ever supplies `start_date`).
    fn child_subscription_repository_create(
        conn: &Connection,
        child_id: i64,
        subscription_id: i64,
        start_date: &str,
        end_date: &str,
        status: ChildSubscriptionStatus,
    ) {
        create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: start_date.to_string(),
                end_date: end_date.to_string(),
                amount_paid: None,
                status,
            },
        )
        .unwrap();
    }

    #[test]
    fn count_subscriptions_for_plan_reflects_assignments() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn, "Doe");
        let child_b = create_test_child(&mut conn, "Kadi");
        let subscription_id = create_test_plan(&conn, 30);

        assert_eq!(count_subscriptions_for_plan(&conn, subscription_id).unwrap(), 0);

        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id: child_a,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id: child_b,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-09-30".to_string(),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert_eq!(count_subscriptions_for_plan(&conn, subscription_id).unwrap(), 2);
    }

    /// Relative date fixtures for the overview tests below: always built
    /// from SQLite's own `date('now', ...)`, never a hardcoded literal —
    /// the status/statistics logic under test is itself defined purely
    /// in terms of "today", so a hardcoded date would silently rot.
    fn relative_date(conn: &Connection, offset: &str) -> String {
        conn.query_row(&format!("SELECT date('now', '{offset}')"), [], |row| row.get(0))
            .unwrap()
    }

    fn create_test_employee(conn: &Connection) -> i64 {
        use crate::models::employee::{EmployeeStatus, EmployeeType};
        use crate::repositories::employee_repository::{self, NewEmployee};

        employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Benali".to_string(),
                phone: "0555000000".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                employee_type: EmployeeType::Teacher,
                status: EmployeeStatus::Active,
                barcode_code: None,
                salary: None,
                level: None,
                hire_date: None,
            },
        )
        .unwrap()
        .id
    }

    fn create_test_class(conn: &Connection, name: &str) -> i64 {
        use crate::repositories::class_repository::{self, NewClass};

        let teacher_id = create_test_employee(conn);
        class_repository::create_class(
            conn,
            &NewClass {
                teacher_id,
                name: name.to_string(),
                level: "TAHDIRI".to_string(),
                capacity: 20,
                description: None,
                school_year: "2026-2027".to_string(),
            },
        )
        .unwrap()
        .id
    }

    fn create_overview_subscription(conn: &Connection, child_id: i64, subscription_id: i64, start_offset: &str, end_offset: &str) {
        create_child_subscription(
            conn,
            &NewChildSubscription {
                child_id,
                subscription_id,
                start_date: relative_date(conn, start_offset),
                end_date: relative_date(conn, end_offset),
                amount_paid: None,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
    }

    fn default_overview_filter() -> ChildSubscriptionOverviewFilter {
        ChildSubscriptionOverviewFilter {
            search: None,
            class_id: None,
            status: None,
            start_date_from: None,
            start_date_to: None,
            end_date_from: None,
            end_date_to: None,
            page: 1,
            page_size: 25,
        }
    }

    #[test]
    fn list_child_subscriptions_overview_returns_one_row_per_child_using_the_current_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let subscription_id = create_test_plan(&conn, 30);

        create_overview_subscription(&conn, child_id, subscription_id, "-60 days", "-30 days");
        create_overview_subscription(&conn, child_id, subscription_id, "0 days", "+30 days");

        let (items, total) = list_child_subscriptions_overview(&conn, &default_overview_filter()).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].end_date, relative_date(&conn, "+30 days"));
    }

    #[test]
    fn list_child_subscriptions_overview_ignores_children_with_no_subscription() {
        let mut conn = setup_db();
        create_test_child(&mut conn, "NeverSubscribed");

        let (items, total) = list_child_subscriptions_overview(&conn, &default_overview_filter()).unwrap();

        assert_eq!(total, 0);
        assert!(items.is_empty());
    }

    #[test]
    fn list_child_subscriptions_overview_search_matches_first_or_last_name() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        let doe_id = create_test_child(&mut conn, "Doe");
        let kadi_id = create_test_child(&mut conn, "Kadi");
        create_overview_subscription(&conn, doe_id, subscription_id, "0 days", "+30 days");
        create_overview_subscription(&conn, kadi_id, subscription_id, "0 days", "+30 days");

        let filter = ChildSubscriptionOverviewFilter {
            search: Some("Kadi".to_string()),
            ..default_overview_filter()
        };
        let (items, total) = list_child_subscriptions_overview(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].child_last_name, "Kadi");
    }

    #[test]
    fn list_child_subscriptions_overview_filters_by_class_id() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        let class_id = create_test_class(&conn, "TAHDIRI 1");
        let in_class_id = create_test_child(&mut conn, "InClass");
        let no_class_id = create_test_child(&mut conn, "NoClass");
        child_repository::assign_child_to_class(&conn, in_class_id, class_id).unwrap();
        create_overview_subscription(&conn, in_class_id, subscription_id, "0 days", "+30 days");
        create_overview_subscription(&conn, no_class_id, subscription_id, "0 days", "+30 days");

        let filter = ChildSubscriptionOverviewFilter {
            class_id: Some(class_id),
            ..default_overview_filter()
        };
        let (items, total) = list_child_subscriptions_overview(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].child_last_name, "InClass");
        assert_eq!(items[0].class_name.as_deref(), Some("TAHDIRI 1"));
    }

    #[test]
    fn list_child_subscriptions_overview_filters_by_status_tier() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        let active_id = create_test_child(&mut conn, "Active");
        let soon_id = create_test_child(&mut conn, "Soon");
        let expired_id = create_test_child(&mut conn, "Expired");
        create_overview_subscription(&conn, active_id, subscription_id, "-10 days", "+20 days");
        create_overview_subscription(&conn, soon_id, subscription_id, "-25 days", "+3 days");
        create_overview_subscription(&conn, expired_id, subscription_id, "-40 days", "-1 days");

        let active_filter = ChildSubscriptionOverviewFilter {
            status: Some(SubscriptionOverviewStatusFilter::Active),
            ..default_overview_filter()
        };
        let (active_items, active_total) = list_child_subscriptions_overview(&conn, &active_filter).unwrap();
        assert_eq!(active_total, 1);
        assert_eq!(active_items[0].child_last_name, "Active");

        let soon_filter = ChildSubscriptionOverviewFilter {
            status: Some(SubscriptionOverviewStatusFilter::ExpiringSoon),
            ..default_overview_filter()
        };
        let (soon_items, soon_total) = list_child_subscriptions_overview(&conn, &soon_filter).unwrap();
        assert_eq!(soon_total, 1);
        assert_eq!(soon_items[0].child_last_name, "Soon");

        let expired_filter = ChildSubscriptionOverviewFilter {
            status: Some(SubscriptionOverviewStatusFilter::Expired),
            ..default_overview_filter()
        };
        let (expired_items, expired_total) = list_child_subscriptions_overview(&conn, &expired_filter).unwrap();
        assert_eq!(expired_total, 1);
        assert_eq!(expired_items[0].child_last_name, "Expired");
    }

    #[test]
    fn list_child_subscriptions_overview_filters_by_date_range() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        let early_id = create_test_child(&mut conn, "Early");
        let late_id = create_test_child(&mut conn, "Late");
        create_overview_subscription(&conn, early_id, subscription_id, "-60 days", "-30 days");
        create_overview_subscription(&conn, late_id, subscription_id, "0 days", "+30 days");

        let filter = ChildSubscriptionOverviewFilter {
            end_date_from: Some(relative_date(&conn, "-1 days")),
            ..default_overview_filter()
        };
        let (items, total) = list_child_subscriptions_overview(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].child_last_name, "Late");
    }

    #[test]
    fn list_child_subscriptions_overview_paginates_correctly() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        for i in 0..5 {
            let child_id = create_test_child(&mut conn, &format!("Child{i}"));
            create_overview_subscription(&conn, child_id, subscription_id, "0 days", &format!("+{} days", 10 + i));
        }

        let filter = ChildSubscriptionOverviewFilter {
            page: 2,
            page_size: 2,
            ..default_overview_filter()
        };
        let (items, total) = list_child_subscriptions_overview(&conn, &filter).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn get_child_subscriptions_overview_statistics_counts_every_tier() {
        let mut conn = setup_db();
        let subscription_id = create_test_plan(&conn, 30);
        let active_id = create_test_child(&mut conn, "Active");
        let soon_id = create_test_child(&mut conn, "Soon");
        let expired_a_id = create_test_child(&mut conn, "ExpiredA");
        let expired_b_id = create_test_child(&mut conn, "ExpiredB");
        create_overview_subscription(&conn, active_id, subscription_id, "-10 days", "+20 days");
        create_overview_subscription(&conn, soon_id, subscription_id, "-25 days", "+2 days");
        create_overview_subscription(&conn, expired_a_id, subscription_id, "-40 days", "-1 days");
        create_overview_subscription(&conn, expired_b_id, subscription_id, "-50 days", "-10 days");

        let stats = get_child_subscriptions_overview_statistics(&conn).unwrap();

        assert_eq!(stats.total, 4);
        assert_eq!(stats.active, 1);
        assert_eq!(stats.expiring_soon, 1);
        assert_eq!(stats.expired, 2);
    }

    #[test]
    fn get_child_subscriptions_overview_statistics_is_zero_for_an_empty_database() {
        let conn = setup_db();

        let stats = get_child_subscriptions_overview_statistics(&conn).unwrap();

        assert_eq!(stats.total, 0);
        assert_eq!(stats.active, 0);
        assert_eq!(stats.expiring_soon, 0);
        assert_eq!(stats.expired, 0);
    }

    // --- Phase 16.4: first subscription vs. renewal classification ---

    #[test]
    fn is_first_subscription_for_child_is_true_for_a_childs_only_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        let subscription = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(is_first_subscription_for_child(&conn, child_id, subscription.id).unwrap());
    }

    #[test]
    fn is_first_subscription_for_child_is_false_for_a_second_subscription() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        let first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        let second = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-02-01".to_string(),
                end_date: "2026-03-03".to_string(),
                amount_paid: Some(8000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(is_first_subscription_for_child(&conn, child_id, first.id).unwrap());
        assert!(!is_first_subscription_for_child(&conn, child_id, second.id).unwrap());
    }

    #[test]
    fn is_first_subscription_for_child_treats_an_expired_prior_subscription_as_real_history() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        // The first subscription's own date range has long since
        // elapsed (`status` stays `ACTIVE` — "Expiré" is a purely
        // *derived* display label, never a stored third status; see
        // `ChildSubscriptionStatus`'s own doc comment) — this must
        // still count as real prior history for the next one.
        let expired_first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2020-01-01".to_string(),
                end_date: "2020-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        let renewal = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-02-01".to_string(),
                end_date: "2026-03-03".to_string(),
                amount_paid: Some(8000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(is_first_subscription_for_child(&conn, child_id, expired_first.id).unwrap());
        assert!(
            !is_first_subscription_for_child(&conn, child_id, renewal.id).unwrap(),
            "an expired prior subscription still makes the next one a renewal"
        );
    }

    #[test]
    fn is_first_subscription_for_child_stays_false_even_when_the_first_was_cancelled() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        let first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Cancelled,
            },
        )
        .unwrap();
        let second = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-02-01".to_string(),
                end_date: "2026-03-03".to_string(),
                amount_paid: Some(8000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(
            is_first_subscription_for_child(&conn, child_id, first.id).unwrap(),
            "a cancelled row still counts as the child's real first subscription"
        );
        assert!(
            !is_first_subscription_for_child(&conn, child_id, second.id).unwrap(),
            "a cancelled prior subscription still makes the next one a renewal"
        );
    }

    #[test]
    fn is_first_subscription_for_child_is_unaffected_by_a_plan_change() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_a = create_test_plan(&conn, 30);
        let plan_b = create_test_plan(&conn, 90);

        let first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_a,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        let renewal_on_new_plan = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_b,
                start_date: "2026-02-01".to_string(),
                end_date: "2026-05-02".to_string(),
                amount_paid: Some(8000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(is_first_subscription_for_child(&conn, child_id, first.id).unwrap());
        assert!(
            !is_first_subscription_for_child(&conn, child_id, renewal_on_new_plan.id).unwrap(),
            "changing plan does not reset first-subscription status"
        );
    }

    #[test]
    fn is_first_subscription_for_child_handles_a_gap_between_subscriptions() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        let first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        // A long gap (several months) before the child subscribes again —
        // still a renewal, never reclassified as first.
        let after_gap = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id,
                subscription_id: plan_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-10-01".to_string(),
                amount_paid: Some(8000.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(is_first_subscription_for_child(&conn, child_id, first.id).unwrap());
        assert!(!is_first_subscription_for_child(&conn, child_id, after_gap.id).unwrap());
    }

    #[test]
    fn is_first_subscription_for_child_handles_many_historical_subscriptions() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let plan_id = create_test_plan(&conn, 30);

        let mut ids = Vec::new();
        for month in 1..=5 {
            let subscription = create_child_subscription(
                &conn,
                &NewChildSubscription {
                    child_id,
                    subscription_id: plan_id,
                    start_date: format!("2026-{month:02}-01"),
                    end_date: format!("2026-{month:02}-28"),
                    amount_paid: Some(8000.0),
                    status: ChildSubscriptionStatus::Active,
                },
            )
            .unwrap();
            ids.push(subscription.id);
        }

        assert!(is_first_subscription_for_child(&conn, child_id, ids[0]).unwrap());
        for &later_id in &ids[1..] {
            assert!(!is_first_subscription_for_child(&conn, child_id, later_id).unwrap());
        }
    }

    #[test]
    fn is_first_subscription_for_child_never_mixes_up_two_different_children() {
        let mut conn = setup_db();
        let child_a = create_test_child(&mut conn, "Doe");
        let child_b = create_test_child(&mut conn, "Bensalem");
        let plan_id = create_test_plan(&conn, 30);

        // Child B's very first subscription is inserted *after* Child
        // A's, so it has a larger `id` overall — but it must still be
        // classified as Child B's own first, never influenced by
        // Child A's unrelated history.
        create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id: child_a,
                subscription_id: plan_id,
                start_date: "2026-01-01".to_string(),
                end_date: "2026-01-31".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();
        let child_b_first = create_child_subscription(
            &conn,
            &NewChildSubscription {
                child_id: child_b,
                subscription_id: plan_id,
                start_date: "2026-01-05".to_string(),
                end_date: "2026-02-04".to_string(),
                amount_paid: Some(11500.0),
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap();

        assert!(
            is_first_subscription_for_child(&conn, child_b, child_b_first.id).unwrap(),
            "child B's own first subscription must not be affected by child A's unrelated history"
        );
    }
}
