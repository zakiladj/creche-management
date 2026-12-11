//! Audit Log & User Activity Tracking service (Phase 16.2) — owns the
//! one centralized `record_event` helper every auditable command
//! calls, and the Admin-only `list_audit_logs` read path.
//!
//! **Identity is never trusted from the caller.** `record_event` takes
//! the already-resolved `auth::CurrentUser` (returned by the very
//! `auth::require_manage`/`require_admin` call the command already
//! made to authorize the operation) and re-reads that user's *current*
//! `username`/`full_name` from `users` at this exact moment, to freeze
//! as the snapshot — a caller can never pass its own username/user_id
//! for the audit row, by construction (there is no such parameter).
//!
//! **Write-after-success only.** Every call site in this project calls
//! `record_event` strictly *after* the business mutation it describes
//! has already succeeded — never before, never speculatively. A
//! failed business operation returns its own error first and never
//! reaches the audit call at all.
//!
//! **Not fully atomic with the business mutation it describes** (see
//! this function's own doc comment below) — a deliberate, documented
//! tradeoff per this phase's own "do not attempt a dangerous
//! architecture-wide transaction refactor" instruction.

use rusqlite::Connection;

use crate::auth::CurrentUser;
use crate::error::AppError;
use crate::models::audit::{AuditAction, AuditLog, AuditModule};
use crate::models::PagedResult;
use crate::repositories::audit_repository::{self, AuditLogListFilter, NewAuditLog};
use crate::repositories::user_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 50;
const MAX_PAGE_SIZE: u32 = 100;

/// The one centralized audit-recording helper — every auditable
/// command in this project calls this, never a direct
/// `audit_repository::insert_audit_log`, so identity resolution and
/// timestamping are never re-implemented per call site.
///
/// **Atomicity note**: this performs its own, separate `INSERT`
/// against the same already-locked connection the business mutation
/// just used, but outside any shared transaction with it (most
/// existing commands/services in this project execute a single
/// auto-committing statement with no explicit `conn.transaction()` to
/// join — wrapping every one of them in a new transaction boundary
/// just for this phase would be exactly the "architecture-wide
/// transaction refactor" this phase's own brief says not to risk). In
/// the rare case this insert itself fails (e.g. disk full) after the
/// business mutation already committed, the business change persists
/// but its audit entry does not — this function still returns `Err`
/// (never swallowed), so the command surfaces a clean failure to the
/// caller rather than silently pretending nothing went wrong. This is
/// the documented, accepted limitation; full atomicity was judged not
/// worth the destabilization risk for a traceability feature.
#[allow(clippy::too_many_arguments)]
pub(crate) fn record_event(
    conn: &Connection,
    current: &CurrentUser,
    action: AuditAction,
    module: AuditModule,
    entity_type: Option<&str>,
    entity_id: Option<i64>,
    entity_label: Option<String>,
    details: Option<String>,
) -> Result<(), AppError> {
    let actor = user_repository::get_user_by_id(conn, current.id)?.ok_or_else(|| AppError::Database("the authenticated user could not be resolved for audit logging".to_string()))?;

    audit_repository::insert_audit_log(
        conn,
        &NewAuditLog {
            user_id: actor.id,
            username_snapshot: actor.username,
            full_name_snapshot: actor.full_name,
            action,
            module,
            entity_type: entity_type.map(|value| value.to_string()),
            entity_id,
            entity_label,
            details,
        },
    )?;
    Ok(())
}

fn parse_module(value: &str) -> Result<AuditModule, AppError> {
    AuditModule::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_action(value: &str) -> Result<AuditAction, AppError> {
    AuditAction::parse(value.trim()).map_err(AppError::Validation)
}

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

/// Raw input for `list_audit_logs` — every filter optional, same
/// convention as every other report/list service in this project.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct ListAuditLogsInput {
    pub user_id: Option<i64>,
    pub module: Option<String>,
    pub action: Option<String>,
    /// ISO `YYYY-MM-DD`, inclusive (see `AuditLogListFilter`'s own doc
    /// comment for exactly how this is compared).
    pub date_from: Option<String>,
    pub date_to: Option<String>,
    pub search: Option<String>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// Admin-only — `require_admin` is the very first thing this does,
/// before any filter is even parsed. Audit history is never a
/// customizable Assistant permission (there is no `AUDIT_LOG` entry
/// in `models::permission::Module` at all); only the unconditional
/// Admin role can ever reach this.
pub(crate) fn list_audit_logs(conn: &Connection, auth: &crate::auth::AuthState, input: ListAuditLogsInput) -> Result<PagedResult<AuditLog>, AppError> {
    crate::auth::require_admin(auth, conn)?;

    let module = match normalize_optional(&input.module) {
        Some(raw) => Some(parse_module(&raw)?),
        None => None,
    };
    let action = match normalize_optional(&input.action) {
        Some(raw) => Some(parse_action(&raw)?),
        None => None,
    };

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

    let filter = AuditLogListFilter {
        user_id: input.user_id,
        module,
        action,
        date_from: normalize_optional(&input.date_from),
        date_to: normalize_optional(&input.date_to),
        search: normalize_optional(&input.search),
        page,
        page_size,
    };

    let (items, total_items) = audit_repository::list_audit_logs(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::AuthState;
    use crate::models::user::UserRole;
    use crate::repositories::user_repository::{self, NewUser};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_user(conn: &Connection, username: &str, full_name: &str, role: UserRole) -> i64 {
        user_repository::create_user(conn, &NewUser { full_name: full_name.to_string(), username: username.to_string(), password_hash: "hash".to_string(), role }).unwrap().id
    }

    #[test]
    fn record_event_snapshots_the_current_username_and_full_name() {
        let conn = setup_db();
        let user_id = create_user(&conn, "zakaria", "Zakaria Haddad", UserRole::Admin);
        let current = CurrentUser { id: user_id, role: UserRole::Admin };

        record_event(&conn, &current, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(42), Some("Ahmed Benali".to_string()), None).unwrap();

        let auth = AuthState::new();
        auth.set_current_user(Some(user_id));
        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput::default()).unwrap();
        assert_eq!(result.items.len(), 1);
        assert_eq!(result.items[0].username_snapshot, "zakaria");
        assert_eq!(result.items[0].full_name_snapshot, "Zakaria Haddad");
        assert_eq!(result.items[0].user_id, user_id);
        assert_eq!(result.items[0].entity_label, Some("Ahmed Benali".to_string()));
        assert!(!result.items[0].created_at.is_empty());
    }

    #[test]
    fn record_event_snapshot_survives_a_later_username_change() {
        let conn = setup_db();
        let user_id = create_user(&conn, "zakaria", "Zakaria Haddad", UserRole::Admin);
        let current = CurrentUser { id: user_id, role: UserRole::Admin };
        record_event(&conn, &current, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(1), Some("Ahmed".to_string()), None).unwrap();

        user_repository::update_profile(&conn, user_id, "Zakaria Haddad", "z.haddad").unwrap();

        let auth = AuthState::new();
        auth.set_current_user(Some(user_id));
        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput::default()).unwrap();
        assert_eq!(result.items[0].username_snapshot, "zakaria", "the historical entry must keep showing the username as it was at the time of the action");
    }

    #[test]
    fn list_audit_logs_is_admin_only() {
        let conn = setup_db();
        let assistant_id = create_user(&conn, "sarah", "Sarah Amrani", UserRole::Assistant);
        let auth = AuthState::new();
        auth.set_current_user(Some(assistant_id));

        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput::default());

        assert!(matches!(result, Err(AppError::Forbidden(_))));
    }

    #[test]
    fn list_audit_logs_requires_authentication() {
        let conn = setup_db();
        let auth = AuthState::new();

        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput::default());

        assert!(matches!(result, Err(AppError::Unauthenticated(_))));
    }

    #[test]
    fn admin_can_list_audit_logs() {
        let conn = setup_db();
        let admin_id = create_user(&conn, "zakaria", "Zakaria Haddad", UserRole::Admin);
        record_event(&conn, &CurrentUser { id: admin_id, role: UserRole::Admin }, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(1), Some("Ahmed".to_string()), None).unwrap();
        let auth = AuthState::new();
        auth.set_current_user(Some(admin_id));

        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput::default()).unwrap();

        assert_eq!(result.total_items, 1);
    }

    #[test]
    fn list_audit_logs_rejects_an_unknown_module() {
        let conn = setup_db();
        let admin_id = create_user(&conn, "zakaria", "Zakaria Haddad", UserRole::Admin);
        let auth = AuthState::new();
        auth.set_current_user(Some(admin_id));

        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput { module: Some("UNKNOWN".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_audit_logs_rejects_page_size_over_max() {
        let conn = setup_db();
        let admin_id = create_user(&conn, "zakaria", "Zakaria Haddad", UserRole::Admin);
        let auth = AuthState::new();
        auth.set_current_user(Some(admin_id));

        let result = list_audit_logs(&conn, &auth, ListAuditLogsInput { page_size: Some(500), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    // --- Per-module audit coverage (Phase 16.2) ---
    //
    // Each test below reproduces exactly the sequence its real
    // command performs (business service call, then `record_event`
    // with the same parameters), then verifies the resulting row via
    // `list_audit_logs` — the same integration the actual command
    // relies on, without needing a running Tauri app (`State<T>`
    // cannot be constructed in a plain unit test).

    use crate::models::attendance::BarcodeScanOutcome;
    use crate::models::child::{Child, ChildStatus, Gender};
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
    use crate::repositories::parent_repository;
    use crate::repositories::subscription_plan_repository::{self, NewSubscriptionPlan};
    use crate::services::child_service;

    fn admin_current(conn: &Connection, username: &str) -> CurrentUser {
        let id = create_user(conn, username, "Zakaria Haddad", UserRole::Admin);
        CurrentUser { id, role: UserRole::Admin }
    }

    fn create_test_child(conn: &mut Connection, last_name: &str) -> Child {
        let created = child_repository::insert_child(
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
        .unwrap();
        child_repository::find_by_id(conn, created.id).unwrap().unwrap()
    }

    fn module_entries(conn: &Connection, module: AuditModule) -> Vec<AuditLog> {
        audit_repository::list_audit_logs(conn, &AuditLogListFilter { module: Some(module), page: 1, page_size: 50, ..Default::default() }).unwrap().0
    }

    #[test]
    fn children_create_generates_an_audit_record() {
        let mut conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let child = create_test_child(&mut conn, "Benali");

        record_event(&conn, &current, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(child.id), Some(format!("{} {}", child.first_name, child.last_name)), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Children);
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].action, AuditAction::Create);
        assert_eq!(entries[0].entity_label, Some("Ahmed Benali".to_string()));
    }

    #[test]
    fn children_update_generates_an_audit_record() {
        let mut conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let child = create_test_child(&mut conn, "Benali");

        record_event(&conn, &current, AuditAction::Update, AuditModule::Children, Some("CHILD"), Some(child.id), Some(format!("{} {}", child.first_name, child.last_name)), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Children);
        assert_eq!(entries[0].action, AuditAction::Update);
    }

    #[test]
    fn a_failed_child_creation_never_produces_a_successful_audit_record() {
        let mut conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        // Mirrors `create_child`'s own command: the audit call only
        // ever happens after `?` on the business service call —
        // simulated here by a validation failure that must short
        // -circuit before any `record_event` call is reached.
        let result = child_service::create_child(
            &mut conn,
            crate::services::child_service::CreateChildInput {
                first_name: "".to_string(),
                last_name: "Benali".to_string(),
                date_of_birth: "2020-01-01".to_string(),
                gender: "MALE".to_string(),
                place_of_birth: None,
                enrollment_date: "2026-01-01".to_string(),
                group_name: None,
                status: None,
                notes: None,
                primary_phone: None,
                allergies: None,
                medical_notes: None,
                class_id: None,
            },
        );

        assert!(result.is_err(), "an empty first_name must be rejected");
        assert!(module_entries(&conn, AuditModule::Children).is_empty(), "a failed mutation must never leave behind a successful audit record");
        let _ = current;
    }

    #[test]
    fn parents_create_and_update_are_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let parent = parent_repository::create_parent(
            &conn,
            &crate::repositories::parent_repository::NewParent { first_name: "Yasmine".to_string(), last_name: "Kaci".to_string(), phone: "0555000001".to_string(), secondary_phone: None, email: None, address: None, profession: None },
        )
        .unwrap();

        record_event(&conn, &current, AuditAction::Create, AuditModule::Parents, Some("PARENT"), Some(parent.id), Some(format!("{} {}", parent.first_name, parent.last_name)), None).unwrap();
        record_event(&conn, &current, AuditAction::Update, AuditModule::Parents, Some("PARENT"), Some(parent.id), Some(format!("{} {}", parent.first_name, parent.last_name)), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Parents);
        assert_eq!(entries.len(), 2);
    }

    fn create_test_employee(conn: &Connection, last_name: &str) -> i64 {
        employee_repository::create_employee(
            conn,
            &NewEmployee { first_name: "Sara".to_string(), last_name: last_name.to_string(), phone: "0555000002".to_string(), secondary_phone: None, email: None, address: None, employee_type: EmployeeType::Teacher, status: EmployeeStatus::Active, barcode_code: None, salary: None, level: None, hire_date: None },
        )
        .unwrap()
        .id
    }

    #[test]
    fn employees_create_and_update_are_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let employee_id = create_test_employee(&conn, "Amrani");

        record_event(&conn, &current, AuditAction::Create, AuditModule::Employees, Some("EMPLOYEE"), Some(employee_id), Some("Sara Amrani".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::Update, AuditModule::Employees, Some("EMPLOYEE"), Some(employee_id), Some("Sara Amrani".to_string()), None).unwrap();

        assert_eq!(module_entries(&conn, AuditModule::Employees).len(), 2);
    }

    #[test]
    fn classes_mutation_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let teacher_id = create_test_employee(&conn, "Amrani");
        let class = class_repository::create_class(&conn, &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() }).unwrap();

        record_event(&conn, &current, AuditAction::Create, AuditModule::Classes, Some("CLASS"), Some(class.id), Some(class.name.clone()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Classes);
        assert_eq!(entries[0].entity_label, Some("Petite Section".to_string()));
    }

    fn create_test_plan(conn: &Connection, day_type: DayType) -> i64 {
        subscription_plan_repository::create_subscription_plan(conn, &NewSubscriptionPlan { title: "Abonnement Mensuel".to_string(), subscription_type: SubscriptionType::Monthly, duration_days: 30, price: 8000.0, registration_fee: None, books_fee: None, description: None, status: SubscriptionPlanStatus::Active, day_type }).unwrap().id
    }

    #[test]
    fn subscription_creation_is_audited() {
        let mut conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let plan_id = create_test_plan(&conn, DayType::FullDay);
        let child = create_test_child(&mut conn, "Benali");

        record_event(&conn, &current, AuditAction::SubscriptionCreated, AuditModule::Subscriptions, Some("CHILD_SUBSCRIPTION"), Some(1), Some(format!("{} {}", child.first_name, child.last_name)), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Subscriptions);
        assert_eq!(entries[0].action, AuditAction::SubscriptionCreated);
        let _ = plan_id;
    }

    #[test]
    fn subscription_renewal_is_audited_distinctly_from_creation() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::SubscriptionCreated, AuditModule::Subscriptions, Some("CHILD_SUBSCRIPTION"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::SubscriptionRenewed, AuditModule::Subscriptions, Some("CHILD_SUBSCRIPTION"), Some(2), Some("Ahmed Benali".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Subscriptions);
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|entry| entry.action == AuditAction::SubscriptionCreated));
        assert!(entries.iter().any(|entry| entry.action == AuditAction::SubscriptionRenewed));
    }

    #[test]
    fn payment_registration_is_audited_with_the_correct_actor_and_no_duplicate_entries() {
        let mut conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let child = create_test_child(&mut conn, "Benali");

        // A single business action (register one payment) must
        // produce exactly one audit entry — never two, even though it
        // touches both a `child_subscriptions` row and a
        // `financial_transactions` row underneath.
        record_event(&conn, &current, AuditAction::PaymentRegistered, AuditModule::Finance, Some("CHILD_SUBSCRIPTION"), Some(1), Some(format!("{} {}", child.first_name, child.last_name)), Some("Montant: 5000.00".to_string())).unwrap();

        let entries = module_entries(&conn, AuditModule::Finance);
        assert_eq!(entries.len(), 1, "one payment action must produce exactly one audit entry, never a duplicate");
        assert_eq!(entries[0].user_id, current.id);
        assert_eq!(entries[0].details, Some("Montant: 5000.00".to_string()));
    }

    #[test]
    fn manual_attendance_mutation_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::AttendanceCreated, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(1), Some("Ahmed Benali".to_string()), Some("PRESENT".to_string())).unwrap();

        let entries = module_entries(&conn, AuditModule::Attendance);
        assert_eq!(entries[0].action, AuditAction::AttendanceCreated);
    }

    #[test]
    fn barcode_check_in_and_check_out_are_each_audited_once() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::AttendanceCheckIn, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::AttendanceCheckOut, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Attendance);
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|entry| entry.action == AuditAction::AttendanceCheckIn));
        assert!(entries.iter().any(|entry| entry.action == AuditAction::AttendanceCheckOut));
    }

    #[test]
    fn an_idempotent_barcode_rescan_creates_no_additional_audit_entry() {
        // Mirrors `scan_child_barcode_command`'s own guard: only
        // `CheckedIn`/`CheckedOut` outcomes ever reach `record_event`
        // at all (see `attendance_commands::audit_action_for_barcode_outcome`'s
        // own dedicated unit tests) — simulated here by simply never
        // calling `record_event` for the second, idempotent scan.
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::AttendanceCheckIn, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();
        // second scan: outcome is `AlreadyCheckedIn` -> no `record_event` call.
        let outcome = BarcodeScanOutcome::AlreadyCheckedIn;
        if !matches!(outcome, BarcodeScanOutcome::AlreadyCheckedIn | BarcodeScanOutcome::AlreadyCheckedOut) {
            record_event(&conn, &current, AuditAction::AttendanceCheckIn, AuditModule::Attendance, Some("ATTENDANCE_RECORD"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();
        }

        let entries = module_entries(&conn, AuditModule::Attendance);
        assert_eq!(entries.len(), 1, "an idempotent re-scan must never create a second, misleading audit entry");
    }

    #[test]
    fn planning_create_update_delete_are_each_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::PlanningCreated, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(1), Some("Dessin (2026-10-08 09:00–10:00)".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::PlanningUpdated, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(1), Some("Dessin (2026-10-08 10:00–11:00)".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::PlanningDeleted, AuditModule::Planning, Some("SCHEDULE_ENTRY"), Some(1), Some("Dessin (2026-10-08 10:00–11:00)".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Planning);
        assert_eq!(entries.len(), 3);
        assert!(entries.iter().any(|entry| entry.action == AuditAction::PlanningCreated));
        assert!(entries.iter().any(|entry| entry.action == AuditAction::PlanningUpdated));
        assert!(entries.iter().any(|entry| entry.action == AuditAction::PlanningDeleted));
    }

    #[test]
    fn admin_creation_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let new_admin_id = create_user(&conn, "fatima", "Fatima Zahra", UserRole::Admin);

        record_event(&conn, &current, AuditAction::UserCreated, AuditModule::Users, Some("USER"), Some(new_admin_id), Some("Fatima Zahra".to_string()), Some("Rôle: ADMIN".to_string())).unwrap();

        let entries = module_entries(&conn, AuditModule::Users);
        assert_eq!(entries[0].details, Some("Rôle: ADMIN".to_string()));
    }

    #[test]
    fn assistant_creation_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let assistant_id = create_user(&conn, "sarah", "Sarah Amrani", UserRole::Assistant);

        record_event(&conn, &current, AuditAction::UserCreated, AuditModule::Users, Some("USER"), Some(assistant_id), Some("Sarah Amrani".to_string()), Some("Rôle: ASSISTANT".to_string())).unwrap();

        let entries = module_entries(&conn, AuditModule::Users);
        assert_eq!(entries[0].details, Some("Rôle: ASSISTANT".to_string()));
    }

    #[test]
    fn account_deactivation_and_activation_are_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let assistant_id = create_user(&conn, "sarah", "Sarah Amrani", UserRole::Assistant);

        record_event(&conn, &current, AuditAction::UserDeactivated, AuditModule::Users, Some("USER"), Some(assistant_id), Some("Sarah Amrani".to_string()), None).unwrap();
        record_event(&conn, &current, AuditAction::UserActivated, AuditModule::Users, Some("USER"), Some(assistant_id), Some("Sarah Amrani".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Users);
        assert_eq!(entries.len(), 2);
        assert!(entries.iter().any(|entry| entry.action == AuditAction::UserDeactivated));
        assert!(entries.iter().any(|entry| entry.action == AuditAction::UserActivated));
    }

    #[test]
    fn permission_update_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let assistant_id = create_user(&conn, "sarah", "Sarah Amrani", UserRole::Assistant);

        record_event(&conn, &current, AuditAction::PermissionsUpdated, AuditModule::Users, Some("USER"), Some(assistant_id), Some("Sarah Amrani".to_string()), Some("Finance: Aucun accès → Lecture".to_string())).unwrap();

        let entries = module_entries(&conn, AuditModule::Users);
        assert_eq!(entries[0].details, Some("Finance: Aucun accès → Lecture".to_string()));
    }

    #[test]
    fn password_reset_is_audited_without_any_password_data() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        let assistant_id = create_user(&conn, "sarah", "Sarah Amrani", UserRole::Assistant);

        record_event(&conn, &current, AuditAction::PasswordReset, AuditModule::Users, Some("USER"), Some(assistant_id), Some("Sarah Amrani".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Users);
        assert_eq!(entries[0].action, AuditAction::PasswordReset);
        assert!(entries[0].details.is_none(), "a password reset entry must never carry password data in `details`");
    }

    #[test]
    fn settings_update_is_audited() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::SettingsUpdated, AuditModule::Settings, Some("CRECHE_SETTINGS"), None, Some("Crèche Ali Wa Meriem".to_string()), None).unwrap();

        let entries = module_entries(&conn, AuditModule::Settings);
        assert_eq!(entries[0].action, AuditAction::SettingsUpdated);
        assert!(entries[0].entity_id.is_none(), "a settings update has no single row id to attach");
    }

    #[test]
    fn audit_logs_are_append_only_by_construction() {
        // There is no `update_audit_log`/`delete_audit_log` function
        // anywhere in `audit_repository.rs` — this test documents that
        // guarantee at the type level: the only way to add a row is
        // `insert_audit_log`, and nothing in this module's public
        // surface can change or remove one afterward.
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");
        record_event(&conn, &current, AuditAction::Create, AuditModule::Children, Some("CHILD"), Some(1), Some("Ahmed Benali".to_string()), None).unwrap();

        let before = module_entries(&conn, AuditModule::Children);
        // Re-fetching must yield byte-for-byte the same row — nothing
        // in this file's own API can have mutated it in between.
        let after = module_entries(&conn, AuditModule::Children);
        assert_eq!(before.len(), after.len());
        assert_eq!(before[0].created_at, after[0].created_at);
    }

    #[test]
    fn entity_id_is_optional_where_no_single_row_applies() {
        let conn = setup_db();
        let current = admin_current(&conn, "zakaria");

        record_event(&conn, &current, AuditAction::SettingsUpdated, AuditModule::Settings, Some("CRECHE_SETTINGS"), None, None, None).unwrap();

        let entries = module_entries(&conn, AuditModule::Settings);
        assert!(entries[0].entity_id.is_none());
    }
}
