//! Repository layer for `audit_logs` (Phase 16.2) — the only place SQL
//! for this table is written (rule 35). Deliberately has no
//! `update_audit_log`/`delete_audit_log` function, and none should
//! ever be added: audit history is append-only by construction, not
//! merely by UI convention.
#![allow(dead_code)]

use rusqlite::{Connection, Row};

use crate::models::audit::{AuditAction, AuditLog, AuditModule};

const SELECT_COLUMNS: &str = "id, user_id, username_snapshot, full_name_snapshot, action, module, \
     entity_type, entity_id, entity_label, details, created_at";

fn map_row_to_audit_log(row: &Row) -> rusqlite::Result<AuditLog> {
    Ok(AuditLog {
        id: row.get(0)?,
        user_id: row.get(1)?,
        username_snapshot: row.get(2)?,
        full_name_snapshot: row.get(3)?,
        action: row.get(4)?,
        module: row.get(5)?,
        entity_type: row.get(6)?,
        entity_id: row.get(7)?,
        entity_label: row.get(8)?,
        details: row.get(9)?,
        created_at: row.get(10)?,
    })
}

/// Already-validated, already-authenticated data for `insert_audit_log`
/// — `username_snapshot`/`full_name_snapshot` are resolved by
/// `audit_service::record_event` from the *current* `users` row at
/// the moment of the call, never supplied by a caller further up.
pub(crate) struct NewAuditLog {
    pub user_id: i64,
    pub username_snapshot: String,
    pub full_name_snapshot: String,
    pub action: AuditAction,
    pub module: AuditModule,
    pub entity_type: Option<String>,
    pub entity_id: Option<i64>,
    pub entity_label: Option<String>,
    pub details: Option<String>,
}

pub(crate) fn insert_audit_log(conn: &Connection, data: &NewAuditLog) -> rusqlite::Result<AuditLog> {
    conn.execute(
        "INSERT INTO audit_logs (
            user_id, username_snapshot, full_name_snapshot, action, module,
            entity_type, entity_id, entity_label, details, created_at
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))",
        (
            data.user_id,
            &data.username_snapshot,
            &data.full_name_snapshot,
            &data.action,
            &data.module,
            &data.entity_type,
            &data.entity_id,
            &data.entity_label,
            &data.details,
        ),
    )?;
    let id = conn.last_insert_rowid();
    conn.query_row(&format!("SELECT {SELECT_COLUMNS} FROM audit_logs WHERE id = ?1"), [id], map_row_to_audit_log)
}

/// Already-validated filters for `list_audit_logs` — every field
/// optional (an absent filter means "no restriction on this
/// dimension"), same convention as every other list in this project.
/// `date_from`/`date_to` are plain ISO `YYYY-MM-DD` dates, compared
/// against `date(created_at)` (both bounds inclusive — documented on
/// the service-layer function that builds this).
#[derive(Debug, Default)]
pub(crate) struct AuditLogListFilter {
    pub user_id: Option<i64>,
    pub module: Option<AuditModule>,
    pub action: Option<AuditAction>,
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    /// Matched against `username_snapshot`/`full_name_snapshot`/
    /// `entity_label` (whichever is non-null) via `LIKE`, case
    /// -insensitively (SQLite's default `LIKE` behavior for ASCII).
    pub search: Option<String>,
    pub page: u32,
    pub page_size: u32,
}

/// One page of audit log entries matching `filter`, newest first
/// (`created_at DESC, id DESC` — a deterministic secondary order,
/// never just `created_at DESC` alone, since two entries can share
/// the same timestamp), plus the total matching count — same
/// two-query shape as every other `list_*` function in this project.
pub(crate) fn list_audit_logs(conn: &Connection, filter: &AuditLogListFilter) -> rusqlite::Result<(Vec<AuditLog>, i64)> {
    let mut conditions: Vec<String> = Vec::new();
    let mut params: Vec<Box<dyn rusqlite::ToSql>> = Vec::new();

    if let Some(user_id) = filter.user_id {
        conditions.push("user_id = ?".to_string());
        params.push(Box::new(user_id));
    }
    if let Some(module) = filter.module {
        conditions.push("module = ?".to_string());
        params.push(Box::new(module));
    }
    if let Some(action) = filter.action {
        conditions.push("action = ?".to_string());
        params.push(Box::new(action));
    }
    if let Some(date_from) = &filter.date_from {
        conditions.push("date(created_at) >= date(?)".to_string());
        params.push(Box::new(date_from.clone()));
    }
    if let Some(date_to) = &filter.date_to {
        conditions.push("date(created_at) <= date(?)".to_string());
        params.push(Box::new(date_to.clone()));
    }
    if let Some(search) = &filter.search {
        let pattern = format!("%{search}%");
        conditions.push("(username_snapshot LIKE ? OR full_name_snapshot LIKE ? OR entity_label LIKE ?)".to_string());
        params.push(Box::new(pattern.clone()));
        params.push(Box::new(pattern.clone()));
        params.push(Box::new(pattern));
    }

    let where_sql = if conditions.is_empty() { String::new() } else { format!("WHERE {}", conditions.join(" AND ")) };

    let count_sql = format!("SELECT COUNT(*) FROM audit_logs {where_sql}");
    let total_items: i64 = conn.query_row(&count_sql, rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), |row| row.get(0))?;

    let offset = (filter.page.saturating_sub(1)) as i64 * filter.page_size as i64;
    params.push(Box::new(filter.page_size as i64));
    params.push(Box::new(offset));

    let select_sql = format!("SELECT {SELECT_COLUMNS} FROM audit_logs {where_sql} ORDER BY created_at DESC, id DESC LIMIT ? OFFSET ?");
    let mut statement = conn.prepare(&select_sql)?;
    let items = statement
        .query_map(rusqlite::params_from_iter(params.iter().map(|value| value.as_ref())), map_row_to_audit_log)?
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

    fn create_test_user(conn: &Connection, username: &str) -> i64 {
        use crate::models::user::UserRole;
        use crate::repositories::user_repository::{self, NewUser};
        user_repository::create_user(conn, &NewUser { full_name: "Zakaria Haddad".to_string(), username: username.to_string(), password_hash: "hash".to_string(), role: UserRole::Admin }).unwrap().id
    }

    fn new_log(user_id: i64, action: AuditAction, module: AuditModule) -> NewAuditLog {
        NewAuditLog { user_id, username_snapshot: "zakaria".to_string(), full_name_snapshot: "Zakaria Haddad".to_string(), action, module, entity_type: Some("CHILD".to_string()), entity_id: Some(1), entity_label: Some("Ahmed Benali".to_string()), details: None }
    }

    #[test]
    fn insert_audit_log_persists_and_returns_the_row() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");

        let log = insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();

        assert_eq!(log.user_id, user_id);
        assert_eq!(log.action, AuditAction::Create);
        assert_eq!(log.module, AuditModule::Children);
        assert_eq!(log.entity_label, Some("Ahmed Benali".to_string()));
        assert!(!log.created_at.is_empty());
    }

    #[test]
    fn list_audit_logs_defaults_to_newest_first() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Update, AuditModule::Children)).unwrap();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 2);
        assert_eq!(items[0].action, AuditAction::Update, "the most recently inserted row must come first");
        assert_eq!(items[1].action, AuditAction::Create);
    }

    #[test]
    fn list_audit_logs_filters_by_user() {
        let conn = setup_db();
        let user_a = create_test_user(&conn, "zakaria");
        let user_b = create_test_user(&conn, "sarah");
        insert_audit_log(&conn, &new_log(user_a, AuditAction::Create, AuditModule::Children)).unwrap();
        insert_audit_log(&conn, &new_log(user_b, AuditAction::Create, AuditModule::Children)).unwrap();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { user_id: Some(user_b), page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].user_id, user_b);
    }

    #[test]
    fn list_audit_logs_filters_by_module() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        insert_audit_log(&conn, &new_log(user_id, AuditAction::PaymentRegistered, AuditModule::Finance)).unwrap();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { module: Some(AuditModule::Finance), page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].module, AuditModule::Finance);
    }

    #[test]
    fn list_audit_logs_filters_by_action() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Update, AuditModule::Children)).unwrap();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { action: Some(AuditAction::Update), page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 1);
        assert_eq!(items[0].action, AuditAction::Update);
    }

    #[test]
    fn list_audit_logs_date_range_is_inclusive() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        let today: String = conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { date_from: Some(today.clone()), date_to: Some(today), page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 1, "today's own date, used as both bounds, must include a row created today");
        assert_eq!(items.len(), 1);
    }

    #[test]
    fn list_audit_logs_date_range_excludes_outside_entries() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        let far_future: String = conn.query_row("SELECT date('now', '+30 days')", [], |row| row.get(0)).unwrap();

        let (_, total) = list_audit_logs(&conn, &AuditLogListFilter { date_from: Some(far_future), page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert_eq!(total, 0);
    }

    #[test]
    fn list_audit_logs_search_matches_username_full_name_and_entity_label() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        insert_audit_log(&conn, &NewAuditLog { user_id, username_snapshot: "zakaria".to_string(), full_name_snapshot: "Zakaria Haddad".to_string(), action: AuditAction::Create, module: AuditModule::Children, entity_type: Some("CHILD".to_string()), entity_id: Some(1), entity_label: Some("Ahmed Benali".to_string()), details: None }).unwrap();
        insert_audit_log(&conn, &NewAuditLog { user_id, username_snapshot: "sarah".to_string(), full_name_snapshot: "Sarah Amrani".to_string(), action: AuditAction::Create, module: AuditModule::Children, entity_type: Some("CHILD".to_string()), entity_id: Some(2), entity_label: Some("Yasmine Kaci".to_string()), details: None }).unwrap();

        let by_label = list_audit_logs(&conn, &AuditLogListFilter { search: Some("Ahmed".to_string()), page: 1, page_size: 50, ..Default::default() }).unwrap();
        assert_eq!(by_label.1, 1);

        let by_full_name = list_audit_logs(&conn, &AuditLogListFilter { search: Some("Sarah".to_string()), page: 1, page_size: 50, ..Default::default() }).unwrap();
        assert_eq!(by_full_name.1, 1);
    }

    #[test]
    fn list_audit_logs_pagination_is_correct() {
        let conn = setup_db();
        let user_id = create_test_user(&conn, "zakaria");
        for _ in 0..5 {
            insert_audit_log(&conn, &new_log(user_id, AuditAction::Create, AuditModule::Children)).unwrap();
        }

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { page: 2, page_size: 2, ..Default::default() }).unwrap();

        assert_eq!(total, 5);
        assert_eq!(items.len(), 2);
    }

    #[test]
    fn list_audit_logs_empty_returns_safely() {
        let conn = setup_db();

        let (items, total) = list_audit_logs(&conn, &AuditLogListFilter { page: 1, page_size: 50, ..Default::default() }).unwrap();

        assert!(items.is_empty());
        assert_eq!(total, 0);
    }
}
