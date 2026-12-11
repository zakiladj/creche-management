//! Repository layer for the Subscription Plans module (Phase 10.4),
//! mirroring `class_repository.rs`'s exact shape: same `NewX`/
//! `UpdatedX`/`XListFilter` naming, same `SELECT_COLUMNS`/row-mapper
//! pattern, same sort-column whitelist convention (rule 40).
#![allow(dead_code)]

use rusqlite::{Connection, OptionalExtension, Row};

use crate::models::subscription_plan::{DayType, SubscriptionPlan, SubscriptionPlanStatus, SubscriptionType};

/// Columns allowed in `ORDER BY` — same whitelist pattern as
/// `class_repository::ALLOWED_SORT_COLUMNS`. Nothing outside this list
/// is ever interpolated into SQL.
const ALLOWED_SORT_COLUMNS: &[&str] = &["title", "subscription_type", "duration_days", "price", "created_at"];

/// `day_type` (Phase 11.1) is appended at the end, not interleaved —
/// same "append, don't interleave" convention migration 0011 already
/// established for `child_subscriptions`' own trailing columns — so
/// every existing positional `row.get(index)` above it keeps working
/// unchanged.
const SELECT_COLUMNS: &str = "id, title, subscription_type, duration_days, price, registration_fee, \
     books_fee, description, status, created_by, updated_by, created_at, updated_at, day_type";

/// Already-validated data ready to be inserted. Built by the service
/// layer. `created_by`/`updated_by` are deliberately absent — see
/// `SubscriptionPlan`'s own doc comment; they are always written as
/// `NULL` by `create_subscription_plan`/`update_subscription_plan`
/// below, never invented.
pub(crate) struct NewSubscriptionPlan {
    pub title: String,
    pub subscription_type: SubscriptionType,
    pub duration_days: i64,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub description: Option<String>,
    pub status: SubscriptionPlanStatus,
    pub day_type: DayType,
}

/// Already-validated data ready to overwrite a plan's editable fields.
/// Same shape as `NewSubscriptionPlan`.
pub(crate) struct UpdatedSubscriptionPlan {
    pub title: String,
    pub subscription_type: SubscriptionType,
    pub duration_days: i64,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub description: Option<String>,
    pub status: SubscriptionPlanStatus,
    pub day_type: DayType,
}

/// Already-validated listing parameters, matching
/// `class_repository::ClassListFilter`'s shape, extended with an
/// optional `subscription_type`/`status` equality filter (AND-combined
/// with the search condition and with each other, when present) — the
/// same pattern `EmployeeListFilter` already uses for `employee_type`/
/// `status`.
pub(crate) struct SubscriptionPlanListFilter {
    pub search: Option<String>,
    pub subscription_type: Option<SubscriptionType>,
    pub status: Option<SubscriptionPlanStatus>,
    pub sort_column: &'static str,
    pub sort_direction: &'static str,
    pub page: u32,
    pub page_size: u32,
}

/// Resolves a frontend-supplied sort field name against the fixed column
/// whitelist. Returns `None` for anything not in the list.
pub(crate) fn resolve_sort_column(name: &str) -> Option<&'static str> {
    ALLOWED_SORT_COLUMNS.iter().copied().find(|&column| column == name)
}

fn map_row_to_subscription_plan(row: &Row) -> rusqlite::Result<SubscriptionPlan> {
    Ok(SubscriptionPlan {
        id: row.get(0)?,
        title: row.get(1)?,
        subscription_type: row.get(2)?,
        duration_days: row.get(3)?,
        price: row.get(4)?,
        registration_fee: row.get(5)?,
        books_fee: row.get(6)?,
        description: row.get(7)?,
        status: row.get(8)?,
        created_by: row.get(9)?,
        updated_by: row.get(10)?,
        created_at: row.get(11)?,
        updated_at: row.get(12)?,
        day_type: row.get(13)?,
    })
}

/// Escapes `%`, `_` and the escape character itself so a search term is
/// matched literally rather than as a `LIKE` pattern. Duplicated from
/// `class_repository::escape_like` (private there) rather than shared —
/// same documented tradeoff already made repeatedly in this project.
fn escape_like(term: &str) -> String {
    term.replace('\\', "\\\\")
        .replace('%', "\\%")
        .replace('_', "\\_")
}

/// Inserts a new subscription plan. `created_at`/`updated_at` are set to
/// the current UTC time via SQLite's own `strftime`, the same
/// convention as `class_repository::create_class`. `created_by`/
/// `updated_by` are written as `NULL` — see `NewSubscriptionPlan`'s own
/// doc comment.
pub(crate) fn create_subscription_plan(
    conn: &Connection,
    data: &NewSubscriptionPlan,
) -> rusqlite::Result<SubscriptionPlan> {
    conn.execute(
        "INSERT INTO subscription_plans (
            title, subscription_type, duration_days, price, registration_fee,
            books_fee, description, status, created_by, updated_by, created_at, updated_at, day_type
        ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            NULL, NULL, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), strftime('%Y-%m-%dT%H:%M:%fZ', 'now'), ?9
        )",
        (
            &data.title,
            &data.subscription_type,
            &data.duration_days,
            &data.price,
            &data.registration_fee,
            &data.books_fee,
            &data.description,
            &data.status,
            &data.day_type,
        ),
    )?;

    let id = conn.last_insert_rowid();
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM subscription_plans WHERE id = ?1"),
        [id],
        map_row_to_subscription_plan,
    )
}

/// Fetches a single subscription plan by id, or `Ok(None)` if it does
/// not exist.
pub(crate) fn get_subscription_plan_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<SubscriptionPlan>> {
    conn.query_row(
        &format!("SELECT {SELECT_COLUMNS} FROM subscription_plans WHERE id = ?1"),
        [id],
        map_row_to_subscription_plan,
    )
    .optional()
}

/// Overwrites a subscription plan's editable fields and bumps
/// `updated_at`. Returns `Ok(None)` (without writing anything) if `id`
/// does not exist — this never creates a new row. `updated_by` stays
/// `NULL` — see `UpdatedSubscriptionPlan`'s own doc comment.
pub(crate) fn update_subscription_plan(
    conn: &Connection,
    id: i64,
    data: &UpdatedSubscriptionPlan,
) -> rusqlite::Result<Option<SubscriptionPlan>> {
    let affected = conn.execute(
        "UPDATE subscription_plans SET
            title = ?1,
            subscription_type = ?2,
            duration_days = ?3,
            price = ?4,
            registration_fee = ?5,
            books_fee = ?6,
            description = ?7,
            status = ?8,
            day_type = ?9,
            updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE id = ?10",
        (
            &data.title,
            &data.subscription_type,
            &data.duration_days,
            &data.price,
            &data.registration_fee,
            &data.books_fee,
            &data.description,
            &data.status,
            &data.day_type,
            id,
        ),
    )?;

    if affected == 0 {
        return Ok(None);
    }

    get_subscription_plan_by_id(conn, id)
}

/// Hard-deletes a subscription plan — the "Supprimer" action this
/// phase's own UI spec asks for. Blocked by the database (surfaces as
/// a plain `rusqlite::Error`, translated to `AppError::Database` by the
/// service layer, same as `delete_class`'s own teacher-in-use case)
/// whenever any `child_subscriptions` row still references this plan —
/// see migration 0009's own note on that foreign key.
///
/// Returns `Ok(true)` if a row was deleted, `Ok(false)` if `id` did not
/// exist.
pub(crate) fn delete_subscription_plan(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let affected = conn.execute("DELETE FROM subscription_plans WHERE id = ?1", [id])?;
    Ok(affected > 0)
}

/// Returns one page of subscription plans matching `filter`, plus the
/// total number of matching rows (before pagination) — same shape as
/// `employee_repository::list_employees`.
pub(crate) fn list_subscription_plans(
    conn: &Connection,
    filter: &SubscriptionPlanListFilter,
) -> rusqlite::Result<(Vec<SubscriptionPlan>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(search) = &filter.search {
        let pattern = format!("%{}%", escape_like(search));
        conditions.push("title LIKE ? ESCAPE '\\'".to_string());
        params.push(Box::new(pattern));
    }

    if let Some(subscription_type) = filter.subscription_type {
        conditions.push("subscription_type = ?".to_string());
        params.push(Box::new(subscription_type));
    }

    if let Some(status) = filter.status {
        conditions.push("status = ?".to_string());
        params.push(Box::new(status));
    }

    let where_clause = if conditions.is_empty() {
        String::new()
    } else {
        format!("WHERE {}", conditions.join(" AND "))
    };

    let count_sql = format!("SELECT COUNT(*) FROM subscription_plans {where_clause}");
    let total_items: i64 = conn.query_row(
        &count_sql,
        rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
        |row| row.get(0),
    )?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!(
        "SELECT {SELECT_COLUMNS} FROM subscription_plans {where_clause} \
         ORDER BY {} {} LIMIT ? OFFSET ?",
        filter.sort_column, filter.sort_direction
    );

    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(
            rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())),
            map_row_to_subscription_plan,
        )?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok((items, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn sample_new_plan() -> NewSubscriptionPlan {
        NewSubscriptionPlan {
            title: "Abonnement Mensuel Standard".to_string(),
            subscription_type: SubscriptionType::Monthly,
            duration_days: 30,
            price: 8000.0,
            registration_fee: None,
            books_fee: None,
            description: None,
            status: SubscriptionPlanStatus::Active,
            day_type: DayType::FullDay,
        }
    }

    #[test]
    fn create_subscription_plan_inserts_and_returns_the_row() {
        let conn = setup_db();

        let plan = create_subscription_plan(&conn, &sample_new_plan()).unwrap();

        assert_eq!(plan.title, "Abonnement Mensuel Standard");
        assert_eq!(plan.subscription_type, SubscriptionType::Monthly);
        assert_eq!(plan.duration_days, 30);
        assert_eq!(plan.price, 8000.0);
        assert_eq!(plan.status, SubscriptionPlanStatus::Active);
        assert_eq!(plan.created_by, None);
        assert_eq!(plan.updated_by, None);
        assert!(!plan.created_at.is_empty());
        assert_eq!(plan.created_at, plan.updated_at);
    }

    #[test]
    fn create_subscription_plan_stores_fees_and_description() {
        let conn = setup_db();
        let mut input = sample_new_plan();
        input.registration_fee = Some(2000.0);
        input.books_fee = Some(1500.0);
        input.description = Some("Formule d'entrée pour les tout-petits".to_string());

        let plan = create_subscription_plan(&conn, &input).unwrap();

        assert_eq!(plan.registration_fee, Some(2000.0));
        assert_eq!(plan.books_fee, Some(1500.0));
        assert_eq!(plan.description.as_deref(), Some("Formule d'entrée pour les tout-petits"));
    }

    #[test]
    fn create_subscription_plan_persists_half_day() {
        let conn = setup_db();
        let mut input = sample_new_plan();
        input.day_type = DayType::HalfDay;

        let plan = create_subscription_plan(&conn, &input).unwrap();

        assert_eq!(plan.day_type, DayType::HalfDay);
        let reloaded = get_subscription_plan_by_id(&conn, plan.id).unwrap().expect("plan exists");
        assert_eq!(reloaded.day_type, DayType::HalfDay);
    }

    #[test]
    fn create_subscription_plan_persists_full_day() {
        let conn = setup_db();
        let mut input = sample_new_plan();
        input.day_type = DayType::FullDay;

        let plan = create_subscription_plan(&conn, &input).unwrap();

        assert_eq!(plan.day_type, DayType::FullDay);
        let reloaded = get_subscription_plan_by_id(&conn, plan.id).unwrap().expect("plan exists");
        assert_eq!(reloaded.day_type, DayType::FullDay);
    }

    #[test]
    fn get_subscription_plan_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_subscription_plan_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_subscription_plan_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, &sample_new_plan()).unwrap();

        let fetched = get_subscription_plan_by_id(&conn, created.id).unwrap().expect("plan exists");

        assert_eq!(fetched.id, created.id);
        assert_eq!(fetched.title, "Abonnement Mensuel Standard");
    }

    #[test]
    fn update_subscription_plan_overwrites_fields_and_preserves_created_at() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, &sample_new_plan()).unwrap();

        let update = UpdatedSubscriptionPlan {
            title: "Abonnement Mensuel Premium".to_string(),
            subscription_type: SubscriptionType::Quarterly,
            duration_days: 90,
            price: 20000.0,
            registration_fee: Some(2500.0),
            books_fee: Some(1800.0),
            description: Some("Nouvelle description".to_string()),
            status: SubscriptionPlanStatus::Inactive,
            day_type: DayType::HalfDay,
        };

        let updated = update_subscription_plan(&conn, created.id, &update).unwrap().expect("plan exists");

        assert_eq!(updated.title, "Abonnement Mensuel Premium");
        assert_eq!(updated.subscription_type, SubscriptionType::Quarterly);
        assert_eq!(updated.duration_days, 90);
        assert_eq!(updated.price, 20000.0);
        assert_eq!(updated.status, SubscriptionPlanStatus::Inactive);
        assert_eq!(updated.day_type, DayType::HalfDay);
        assert_eq!(updated.created_at, created.created_at);
    }

    #[test]
    fn update_subscription_plan_returns_none_for_unknown_id() {
        let conn = setup_db();
        let update = UpdatedSubscriptionPlan {
            title: "Abonnement Mensuel Standard".to_string(),
            subscription_type: SubscriptionType::Monthly,
            duration_days: 30,
            price: 8000.0,
            registration_fee: None,
            books_fee: None,
            description: None,
            status: SubscriptionPlanStatus::Active,
            day_type: DayType::FullDay,
        };

        assert!(update_subscription_plan(&conn, 999, &update).unwrap().is_none());
    }

    #[test]
    fn delete_subscription_plan_removes_the_row() {
        let conn = setup_db();
        let created = create_subscription_plan(&conn, &sample_new_plan()).unwrap();

        let deleted = delete_subscription_plan(&conn, created.id).unwrap();

        assert!(deleted);
        assert!(get_subscription_plan_by_id(&conn, created.id).unwrap().is_none());
    }

    #[test]
    fn delete_subscription_plan_returns_false_for_unknown_id() {
        let conn = setup_db();
        assert!(!delete_subscription_plan(&conn, 999).unwrap());
    }

    #[test]
    fn list_subscription_plans_paginates_correctly() {
        let conn = setup_db();
        for i in 0..5 {
            let mut input = sample_new_plan();
            input.title = format!("Plan {i}");
            create_subscription_plan(&conn, &input).unwrap();
        }

        let filter = SubscriptionPlanListFilter {
            search: None,
            subscription_type: None,
            status: None,
            sort_column: "title",
            sort_direction: "ASC",
            page: 2,
            page_size: 2,
        };

        let (items, total) = list_subscription_plans(&conn, &filter).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
        assert_eq!(items[0].title, "Plan 2");
    }

    #[test]
    fn list_subscription_plans_search_matches_title() {
        let conn = setup_db();
        create_subscription_plan(&conn, &sample_new_plan()).unwrap();
        let mut other = sample_new_plan();
        other.title = "Abonnement Annuel Premium".to_string();
        create_subscription_plan(&conn, &other).unwrap();

        let filter = SubscriptionPlanListFilter {
            search: Some("Annuel".to_string()),
            subscription_type: None,
            status: None,
            sort_column: "title",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_subscription_plans(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].title, "Abonnement Annuel Premium");
    }

    #[test]
    fn list_subscription_plans_filters_by_subscription_type() {
        let conn = setup_db();
        create_subscription_plan(&conn, &sample_new_plan()).unwrap();
        let mut annual = sample_new_plan();
        annual.subscription_type = SubscriptionType::Annual;
        create_subscription_plan(&conn, &annual).unwrap();

        let filter = SubscriptionPlanListFilter {
            search: None,
            subscription_type: Some(SubscriptionType::Annual),
            status: None,
            sort_column: "title",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_subscription_plans(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].subscription_type, SubscriptionType::Annual);
    }

    #[test]
    fn list_subscription_plans_filters_by_status() {
        let conn = setup_db();
        create_subscription_plan(&conn, &sample_new_plan()).unwrap(); // ACTIVE
        let mut inactive = sample_new_plan();
        inactive.status = SubscriptionPlanStatus::Inactive;
        create_subscription_plan(&conn, &inactive).unwrap();

        let filter = SubscriptionPlanListFilter {
            search: None,
            subscription_type: None,
            status: Some(SubscriptionPlanStatus::Active),
            sort_column: "title",
            sort_direction: "ASC",
            page: 1,
            page_size: 25,
        };

        let (items, total) = list_subscription_plans(&conn, &filter).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].status, SubscriptionPlanStatus::Active);
    }

    #[test]
    fn resolve_sort_column_rejects_unknown_fields() {
        assert_eq!(resolve_sort_column("title"), Some("title"));
        assert_eq!(resolve_sort_column("id; DROP TABLE subscription_plans"), None);
    }
}
