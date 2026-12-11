//! Read-only aggregation for the executive Dashboard. Authorization is the
//! command's job (one `require_view` per widget group); this layer only
//! assembles already-authoritative figures — reusing the financial report
//! summary, the cash service, the subscription overview statistics and the
//! backup settings rather than recomputing any of them — and never writes.

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::audit::AuditLog;
use crate::models::dashboard_overview::{
    DashboardActivity, DashboardAlert, DashboardAlertKind, DashboardAlertSeverity, DashboardAlerts, DashboardAttendance,
    DashboardCashSession, DashboardChildren, DashboardFinance, DashboardGroups, EnrollmentTrend,
};
use crate::repositories::audit_repository::{self, AuditLogListFilter};
use crate::repositories::financial_report_repository::{self, FinancialReportFilter};
use crate::repositories::{backup_repository, child_subscription_repository, dashboard_overview_repository as repo};
use crate::services::backup_service::BACKUP_INTERVAL_DAYS;
use crate::models::cash::round_money;
use crate::services::cash_service;

const RECENT_REGISTRATIONS_LIMIT: i64 = 5;
const BIRTHDAY_WINDOW_DAYS: i64 = 30;
const BIRTHDAY_LIMIT: i64 = 5;
const ACTIVITY_LIMIT: u32 = 8;
const ALLOWED_TREND_MONTHS: [i64; 3] = [3, 6, 12];

/// Which source modules the caller may view — decided by the command from
/// the real permission engine, so the alert list never leaks a count from
/// a module the user cannot open.
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct AlertAccess {
    pub subscriptions: bool,
    pub finance: bool,
    pub attendance: bool,
    pub classes: bool,
    pub settings: bool,
}

pub(crate) fn get_children_overview(conn: &Connection) -> Result<DashboardChildren, AppError> {
    let today = repo::local_today(conn)?;
    get_children_overview_on(conn, &today)
}

pub(crate) fn get_children_overview_on(conn: &Connection, today: &str) -> Result<DashboardChildren, AppError> {
    let counts = repo::count_children(conn, today)?;
    Ok(DashboardChildren {
        active_children: counts.active,
        total_children: counts.total,
        new_this_month: counts.new_this_month,
        new_previous_month: counts.new_previous_month,
        unassigned_active_children: counts.unassigned_active,
        recent_registrations: repo::list_recent_registrations(conn, RECENT_REGISTRATIONS_LIMIT)?,
        upcoming_birthdays: repo::list_upcoming_birthdays(conn, today, BIRTHDAY_WINDOW_DAYS, BIRTHDAY_LIMIT)?,
    })
}

pub(crate) fn get_enrollment_trend(conn: &Connection, months: i64) -> Result<EnrollmentTrend, AppError> {
    let today = repo::local_today(conn)?;
    get_enrollment_trend_on(conn, &today, months)
}

pub(crate) fn get_enrollment_trend_on(conn: &Connection, today: &str, months: i64) -> Result<EnrollmentTrend, AppError> {
    if !ALLOWED_TREND_MONTHS.contains(&months) {
        return Err(AppError::Validation("months must be 3, 6 or 12".to_string()));
    }
    Ok(EnrollmentTrend { months, points: repo::enrollment_trend(conn, today, months)? })
}

pub(crate) fn get_attendance_overview(conn: &Connection) -> Result<DashboardAttendance, AppError> {
    let today = repo::local_today(conn)?;
    get_attendance_overview_on(conn, &today)
}

pub(crate) fn get_attendance_overview_on(conn: &Connection, today: &str) -> Result<DashboardAttendance, AppError> {
    let expected_children = repo::count_children(conn, today)?.active;
    let counts = repo::count_attendance_on(conn, today)?;
    let recorded = counts.present + counts.late + counts.absent + counts.excused;
    Ok(DashboardAttendance {
        date: today.to_string(),
        expected_children,
        present: counts.present + counts.late,
        late: counts.late,
        absent: counts.absent,
        excused: counts.excused,
        recorded,
        not_recorded: (expected_children - recorded).max(0),
        week: repo::weekly_attendance(conn, today)?,
    })
}

pub(crate) fn get_groups_overview(conn: &Connection) -> Result<DashboardGroups, AppError> {
    let today = repo::local_today(conn)?;
    let counts = repo::count_children(conn, &today)?;
    let groups = repo::list_group_shares(conn)?;
    let total_capacity: i64 = groups.iter().map(|group| group.capacity).sum();
    let occupied_places: i64 = groups.iter().map(|group| group.children_count).sum();
    let occupancy_percent = if total_capacity > 0 {
        Some((occupied_places as f64 / total_capacity as f64 * 1000.0).round() / 10.0)
    } else {
        None
    };
    let full_groups = groups.iter().filter(|group| group.capacity > 0 && group.children_count >= group.capacity).count() as i64;
    Ok(DashboardGroups {
        groups,
        active_children: counts.active,
        unassigned_active_children: counts.unassigned_active,
        total_capacity,
        occupied_places,
        occupancy_percent,
        full_groups,
    })
}

pub(crate) fn get_finance_overview(conn: &Connection) -> Result<DashboardFinance, AppError> {
    let today = repo::local_today(conn)?;
    get_finance_overview_on(conn, &today)
}

pub(crate) fn get_finance_overview_on(conn: &Connection, today: &str) -> Result<DashboardFinance, AppError> {
    let (period_start, period_end) = repo::month_bounds(conn, today)?;
    let summary = financial_report_repository::get_financial_report_summary(
        conn,
        &FinancialReportFilter { date_from: Some(period_start.clone()), date_to: Some(period_end.clone()), ..Default::default() },
    )?;
    let (pending_payments_count, pending_payments_amount) = repo::pending_payments(conn)?;
    let open_cash_session = cash_service::get_current_session(conn)?.map(|session| DashboardCashSession {
        session_id: session.id,
        status: session.status,
        theoretical_balance: session.theoretical_balance,
    });
    Ok(DashboardFinance {
        period_start,
        period_end,
        collected: round_money(summary.total_revenue),
        expenses: round_money(summary.total_expenses),
        net_result: round_money(summary.net_balance),
        open_cash_session,
        pending_payments_count,
        pending_payments_amount: round_money(pending_payments_amount),
    })
}

pub(crate) fn get_alerts(conn: &Connection, access: AlertAccess) -> Result<DashboardAlerts, AppError> {
    let today = repo::local_today(conn)?;
    get_alerts_on(conn, &today, access)
}

pub(crate) fn get_alerts_on(conn: &Connection, today: &str, access: AlertAccess) -> Result<DashboardAlerts, AppError> {
    use DashboardAlertKind as Kind;
    use DashboardAlertSeverity as Severity;

    let mut items: Vec<DashboardAlert> = Vec::new();
    let mut push = |kind: Kind, severity: Severity, count: i64| {
        if count > 0 {
            items.push(DashboardAlert { kind, severity, count });
        }
    };

    if access.subscriptions {
        let stats = child_subscription_repository::get_child_subscriptions_overview_statistics(conn)?;
        push(Kind::SubscriptionsExpired, Severity::Critical, stats.expired);
        push(Kind::SubscriptionsExpiringSoon, Severity::Warning, stats.expiring_soon);
    }
    if access.finance {
        push(Kind::PaymentsPending, Severity::Warning, repo::pending_payments(conn)?.0);
        push(Kind::CashUnassigned, Severity::Warning, cash_service::list_unassigned(conn)?.count);
    }
    if access.attendance {
        let attendance = get_attendance_overview_on(conn, today)?;
        let open_today = attendance.week.iter().any(|day| day.is_today && day.typically_open);
        if open_today {
            push(Kind::AttendanceNotRecorded, Severity::Info, attendance.not_recorded);
        }
    }
    if access.classes {
        push(Kind::GroupsFull, Severity::Info, get_groups_overview(conn)?.full_groups);
    }
    if access.settings {
        let settings = backup_repository::get_backup_settings(conn)?;
        match settings.last_local_backup_at.as_deref() {
            None => items.push(DashboardAlert { kind: Kind::BackupMissing, severity: Severity::Critical, count: 0 }),
            Some(last) => {
                if let Some(days) = repo::days_since(conn, last)? {
                    if days > BACKUP_INTERVAL_DAYS {
                        items.push(DashboardAlert { kind: Kind::BackupStale, severity: Severity::Warning, count: days });
                    }
                }
            }
        }
    }

    items.sort_by_key(|item| match item.severity {
        DashboardAlertSeverity::Critical => 0,
        DashboardAlertSeverity::Warning => 1,
        DashboardAlertSeverity::Info => 2,
    });
    Ok(DashboardAlerts { items })
}

pub(crate) fn get_recent_activity(conn: &Connection) -> Result<DashboardActivity, AppError> {
    let filter = AuditLogListFilter { user_id: None, module: None, action: None, date_from: None, date_to: None, search: None, page: 1, page_size: ACTIVITY_LIMIT };
    let (items, _total): (Vec<AuditLog>, i64) = audit_repository::list_audit_logs(conn, &filter)?;
    Ok(DashboardActivity { items })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::attendance::{AttendanceMethod, AttendanceStatus};
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::attendance_repository::{self, NewAttendanceRecord};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::employee_repository::{self, NewEmployee};

    // 2026-03-11 is a Wednesday: its Monday→Sunday week is 03-09..03-15.
    const TODAY: &str = "2026-03-11";

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn add_child(conn: &mut Connection, first: &str, dob: &str, enrolled: &str, status: ChildStatus, class_id: Option<i64>) -> i64 {
        child_repository::insert_child(
            conn,
            &NewChild {
                first_name: first.to_string(),
                last_name: "Test".to_string(),
                date_of_birth: dob.to_string(),
                gender: Gender::Female,
                place_of_birth: None,
                enrollment_date: enrolled.to_string(),
                group_name: None,
                status,
                notes: None,
                primary_phone: None,
                allergies: None,
                medical_notes: None,
                class_id,
            },
        )
        .unwrap()
        .id
    }

    fn add_class(conn: &Connection, name: &str, capacity: i64) -> i64 {
        let teacher = employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "T".to_string(),
                last_name: name.to_string(),
                phone: format!("0550{capacity:06}{}", name.len()),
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
        .id;
        conn.execute(
            "INSERT INTO classes (teacher_id, name, level, capacity, school_year, created_at, updated_at) VALUES (?1, ?2, 'L', ?3, '2025-2026', 'x', 'x')",
            (teacher, name, capacity),
        )
        .unwrap();
        conn.last_insert_rowid()
    }

    fn mark(conn: &Connection, child_id: i64, date: &str, status: AttendanceStatus) {
        attendance_repository::create_attendance_record(
            conn,
            &NewAttendanceRecord { child_id, class_id: None, date: date.to_string(), status, method: AttendanceMethod::Manual, check_in_time: None, notes: None },
        )
        .unwrap();
    }

    #[test]
    fn children_counts_split_active_total_and_months() {
        let mut conn = setup_db();
        add_child(&mut conn, "A", "2022-05-05", "2026-03-02", ChildStatus::Active, None);
        add_child(&mut conn, "B", "2022-05-05", "2026-02-20", ChildStatus::Active, None);
        add_child(&mut conn, "C", "2022-05-05", "2026-03-10", ChildStatus::Archived, None);
        let data = get_children_overview_on(&conn, TODAY).unwrap();
        assert_eq!(data.active_children, 2);
        assert_eq!(data.total_children, 3);
        assert_eq!(data.new_this_month, 2, "an archived child still counts as a registration that happened");
        assert_eq!(data.new_previous_month, 1);
        assert_eq!(data.unassigned_active_children, 2);
        assert_eq!(data.recent_registrations.len(), 2, "archived children are not listed");
        assert_eq!(data.recent_registrations[0].first_name, "A");
    }

    #[test]
    fn empty_database_yields_zeros_not_errors() {
        let conn = setup_db();
        let children = get_children_overview_on(&conn, TODAY).unwrap();
        assert_eq!((children.active_children, children.total_children), (0, 0));
        assert!(children.recent_registrations.is_empty() && children.upcoming_birthdays.is_empty());
        let groups = get_groups_overview(&conn).unwrap();
        assert!(groups.groups.is_empty());
        assert_eq!(groups.occupancy_percent, None, "no capacity means no percentage, not 0% or NaN");
        let attendance = get_attendance_overview_on(&conn, TODAY).unwrap();
        assert_eq!((attendance.expected_children, attendance.not_recorded), (0, 0));
        assert_eq!(attendance.week.len(), 7);
    }

    #[test]
    fn trend_is_zero_filled_ordered_and_marks_current_month() {
        let mut conn = setup_db();
        add_child(&mut conn, "A", "2022-05-05", "2026-01-15", ChildStatus::Active, None);
        add_child(&mut conn, "B", "2022-05-05", "2026-03-01", ChildStatus::Active, None);
        add_child(&mut conn, "C", "2022-05-05", "2026-03-09", ChildStatus::Active, None);
        let trend = get_enrollment_trend_on(&conn, TODAY, 3).unwrap();
        let months: Vec<_> = trend.points.iter().map(|p| (p.month.as_str(), p.new_registrations, p.is_current_month)).collect();
        assert_eq!(months, vec![("2026-01", 1, false), ("2026-02", 0, false), ("2026-03", 2, true)]);
        assert_eq!(get_enrollment_trend_on(&conn, TODAY, 12).unwrap().points.len(), 12);
        assert!(get_enrollment_trend_on(&conn, TODAY, 5).is_err());
    }

    #[test]
    fn trend_crosses_a_year_boundary() {
        let conn = setup_db();
        let trend = get_enrollment_trend_on(&conn, "2026-01-20", 3).unwrap();
        let months: Vec<_> = trend.points.iter().map(|p| p.month.as_str()).collect();
        assert_eq!(months, vec!["2025-11", "2025-12", "2026-01"]);
    }

    #[test]
    fn birthdays_handle_leap_day_year_end_and_ordering() {
        let mut conn = setup_db();
        add_child(&mut conn, "Leap", "2024-02-29", "2025-01-01", ChildStatus::Active, None);
        add_child(&mut conn, "Soon", "2023-03-15", "2025-01-01", ChildStatus::Active, None);
        add_child(&mut conn, "Far", "2023-09-01", "2025-01-01", ChildStatus::Active, None);
        add_child(&mut conn, "Gone", "2023-03-12", "2025-01-01", ChildStatus::Archived, None);
        add_child(&mut conn, "Today", "2023-03-11", "2025-01-01", ChildStatus::Active, None);
        let data = get_children_overview_on(&conn, "2026-02-27").unwrap();
        let names: Vec<_> = data.upcoming_birthdays.iter().map(|b| (b.first_name.as_str(), b.next_birthday.as_str(), b.turning_age, b.days_until)).collect();
        assert_eq!(names, vec![("Leap", "2026-03-01", 2, 2), ("Today", "2026-03-11", 3, 12), ("Soon", "2026-03-15", 3, 16)]);

        let on_day = get_children_overview_on(&conn, "2026-03-11").unwrap();
        assert_eq!(on_day.upcoming_birthdays[0].first_name, "Today");
        assert_eq!(on_day.upcoming_birthdays[0].days_until, 0);

        let year_end = get_children_overview_on(&conn, "2026-12-25").unwrap();
        assert!(year_end.upcoming_birthdays.iter().all(|b| b.next_birthday.starts_with("2027")));
    }

    #[test]
    fn attendance_counts_late_as_present_and_separates_unrecorded() {
        let mut conn = setup_db();
        let a = add_child(&mut conn, "A", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        let b = add_child(&mut conn, "B", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        let c = add_child(&mut conn, "C", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        let _d = add_child(&mut conn, "D", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        let archived = add_child(&mut conn, "E", "2022-01-01", "2025-01-01", ChildStatus::Archived, None);
        mark(&conn, a, TODAY, AttendanceStatus::Present);
        mark(&conn, b, TODAY, AttendanceStatus::Late);
        mark(&conn, c, TODAY, AttendanceStatus::Absent);
        mark(&conn, archived, TODAY, AttendanceStatus::Present);
        let data = get_attendance_overview_on(&conn, TODAY).unwrap();
        assert_eq!(data.expected_children, 4);
        assert_eq!((data.present, data.late, data.absent, data.excused), (2, 1, 1, 0));
        assert_eq!(data.recorded, 3, "an archived child's record is ignored");
        assert_eq!(data.not_recorded, 1, "an unrecorded child is not counted absent");
    }

    #[test]
    fn week_is_monday_to_sunday_flags_today_future_and_closed_days() {
        let mut conn = setup_db();
        let a = add_child(&mut conn, "A", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        // Recorded on Mon 03-09 and Tue 03-10; also on Mon 03-02 (history).
        mark(&conn, a, "2026-03-09", AttendanceStatus::Present);
        mark(&conn, a, "2026-03-10", AttendanceStatus::Absent);
        mark(&conn, a, "2026-03-02", AttendanceStatus::Present);
        let week = get_attendance_overview_on(&conn, TODAY).unwrap().week;
        let dates: Vec<_> = week.iter().map(|d| d.date.as_str()).collect();
        assert_eq!(dates, vec!["2026-03-09", "2026-03-10", "2026-03-11", "2026-03-12", "2026-03-13", "2026-03-14", "2026-03-15"]);
        assert!(week[2].is_today && !week[2].is_future);
        assert!(week[3].is_future && !week[3].is_today);
        assert_eq!((week[0].present, week[0].recorded), (1, 1));
        assert_eq!((week[1].absent, week[1].recorded), (1, 1));
        assert!(week[0].typically_open && week[1].typically_open);
        assert!(!week[2].typically_open, "Wednesday never had a record: unrecorded, not a zero");
        assert!(!week[5].typically_open && !week[6].typically_open);
    }

    #[test]
    fn week_on_a_sunday_still_ends_that_day() {
        let conn = setup_db();
        let week = get_attendance_overview_on(&conn, "2026-03-15").unwrap().week;
        assert_eq!(week[0].date, "2026-03-09");
        assert_eq!(week[6].date, "2026-03-15");
        assert!(week[6].is_today);
    }

    #[test]
    fn groups_use_real_names_active_children_and_flag_full_groups() {
        let mut conn = setup_db();
        let small = add_class(&conn, "Petits", 2);
        let big = add_class(&conn, "Grands", 10);
        add_child(&mut conn, "A", "2022-01-01", "2025-01-01", ChildStatus::Active, Some(small));
        add_child(&mut conn, "B", "2022-01-01", "2025-01-01", ChildStatus::Active, Some(small));
        add_child(&mut conn, "C", "2022-01-01", "2025-01-01", ChildStatus::Active, Some(big));
        add_child(&mut conn, "D", "2022-01-01", "2025-01-01", ChildStatus::Archived, Some(big));
        add_child(&mut conn, "E", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        let data = get_groups_overview(&conn).unwrap();
        let names: Vec<_> = data.groups.iter().map(|g| (g.name.as_str(), g.children_count, g.available_places)).collect();
        assert_eq!(names, vec![("Grands", 1, 9), ("Petits", 2, 0)]);
        assert_eq!((data.total_capacity, data.occupied_places, data.full_groups), (12, 3, 1));
        assert_eq!(data.occupancy_percent, Some(25.0));
        assert_eq!((data.active_children, data.unassigned_active_children), (4, 1));
    }

    #[test]
    fn finance_reuses_report_and_excludes_cancelled_and_other_months() {
        let conn = setup_db();
        let insert = |kind: &str, amount: f64, date: &str, status: &str| {
            conn.execute(
                "INSERT INTO financial_transactions (type, amount, entry_date, source_type, status, payment_method, created_at, updated_at)
                 VALUES (?1, ?2, ?3, 'OTHER', ?4, 'CASH', 'x', 'x')",
                (kind, amount, date, status),
            )
            .unwrap();
        };
        insert("REVENUE", 1000.0, "2026-03-05", "ACTIVE");
        insert("REVENUE", 500.0, "2026-02-28", "ACTIVE");
        insert("EXPENSE", 300.0, "2026-03-06", "ACTIVE");
        insert("EXPENSE", 999.0, "2026-03-07", "CANCELLED");
        let data = get_finance_overview_on(&conn, TODAY).unwrap();
        assert_eq!((data.period_start.as_str(), data.period_end.as_str()), ("2026-03-01", "2026-03-31"));
        assert_eq!((data.collected, data.expenses, data.net_result), (1000.0, 300.0, 700.0));
        assert!(data.open_cash_session.is_none(), "no open session is reported as such, never as a zero balance");
    }

    #[test]
    fn finance_net_result_may_be_negative() {
        let conn = setup_db();
        conn.execute(
            "INSERT INTO financial_transactions (type, amount, entry_date, source_type, status, created_at, updated_at)
             VALUES ('EXPENSE', 50, '2026-03-05', 'OTHER', 'ACTIVE', 'x', 'x')",
            [],
        )
        .unwrap();
        assert_eq!(get_finance_overview_on(&conn, TODAY).unwrap().net_result, -50.0);
    }

    #[test]
    fn alerts_are_empty_when_nothing_needs_attention_and_access_is_off() {
        let conn = setup_db();
        let none = get_alerts_on(&conn, TODAY, AlertAccess::default()).unwrap();
        assert!(none.items.is_empty(), "no access means no counts leak");
    }

    #[test]
    fn backup_alert_reflects_real_history_and_requires_settings_access() {
        let conn = setup_db();
        let settings_only = AlertAccess { settings: true, ..Default::default() };
        let missing = get_alerts_on(&conn, TODAY, settings_only).unwrap();
        assert_eq!(missing.items.len(), 1);
        assert_eq!(missing.items[0].kind, DashboardAlertKind::BackupMissing);

        conn.execute("UPDATE backup_settings SET last_local_backup_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-30 days')", []).unwrap();
        let stale = get_alerts_on(&conn, TODAY, settings_only).unwrap();
        assert_eq!(stale.items[0].kind, DashboardAlertKind::BackupStale);
        assert!(stale.items[0].count >= 29);

        conn.execute("UPDATE backup_settings SET last_local_backup_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '-1 days')", []).unwrap();
        assert!(get_alerts_on(&conn, TODAY, settings_only).unwrap().items.is_empty());

        let no_settings = get_alerts_on(&conn, TODAY, AlertAccess::default()).unwrap();
        assert!(no_settings.items.is_empty(), "a user without Settings access never learns about backups");
    }

    #[test]
    fn group_full_alert_needs_classes_access() {
        let mut conn = setup_db();
        let class = add_class(&conn, "Mini", 1);
        add_child(&mut conn, "A", "2022-01-01", "2025-01-01", ChildStatus::Active, Some(class));
        let denied = get_alerts_on(&conn, TODAY, AlertAccess::default()).unwrap();
        assert!(denied.items.is_empty());
        let allowed = get_alerts_on(&conn, TODAY, AlertAccess { classes: true, ..Default::default() }).unwrap();
        assert_eq!(allowed.items[0].kind, DashboardAlertKind::GroupsFull);
        assert_eq!(allowed.items[0].count, 1);
    }

    #[test]
    fn dashboard_reads_never_mutate_domain_tables() {
        let mut conn = setup_db();
        let a = add_child(&mut conn, "A", "2022-01-01", "2025-01-01", ChildStatus::Active, None);
        mark(&conn, a, TODAY, AttendanceStatus::Present);
        let snapshot = |conn: &Connection| -> (i64, i64, i64, i64) {
            let n = |t: &str| conn.query_row(&format!("SELECT COUNT(*) FROM {t}"), [], |r| r.get::<_, i64>(0)).unwrap();
            (n("children"), n("attendance_records"), n("notifications"), n("audit_logs"))
        };
        let before = snapshot(&conn);
        let all = AlertAccess { subscriptions: true, finance: true, attendance: true, classes: true, settings: true };
        get_children_overview_on(&conn, TODAY).unwrap();
        get_enrollment_trend_on(&conn, TODAY, 6).unwrap();
        get_attendance_overview_on(&conn, TODAY).unwrap();
        get_groups_overview(&conn).unwrap();
        get_finance_overview_on(&conn, TODAY).unwrap();
        get_alerts_on(&conn, TODAY, all).unwrap();
        get_recent_activity(&conn).unwrap();
        assert_eq!(snapshot(&conn), before, "no dashboard read may create a notification or any other row");
    }
}
