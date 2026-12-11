//! Service layer for the In-App Notifications Foundation (Phase
//! 14.1) — owns all business validation and the notification
//! *generator* (the one place deciding which business conditions
//! become an alert). Every function here is read-only toward
//! `children`/`child_subscriptions`/`financial_transactions` — only
//! `notifications` is ever written.
#![allow(dead_code)]

use rusqlite::Connection;

use crate::auth::CurrentUser;
use crate::error::AppError;
use crate::models::attendance::AttendanceStatus;
use crate::models::notification::{Notification, NotificationEntityType, NotificationSeverity, NotificationType};
use crate::models::permission::Module;
use crate::models::user::UserRole;
use crate::models::PagedResult;
use crate::repositories::notification_repository::{self, NewNotification, NotificationListFilter};
use crate::repositories::user_permission_repository;

const DEFAULT_PAGE: u32 = 1;
const DEFAULT_PAGE_SIZE: u32 = 25;
const MAX_PAGE_SIZE: u32 = 100;

/// The one canonical "near expiry" window for every subscription
/// expiry alert in this project — reused as-is from
/// `child_subscription_repository::SubscriptionOverviewStatusFilter::ExpiringSoon`
/// (itself duplicated from `subscription-format.ts::NEAR_EXPIRY_DAYS`,
/// per that file's own documented tradeoff). Never buried inline in
/// SQL — this is the one named constant the generator query is built
/// from.
const NEAR_EXPIRY_DAYS: i64 = 5;

/// How many minutes before a Planning activity's own `start_time` its
/// "starting soon" reminder may first appear (Phase 14.2's own
/// explicit "preferred initial threshold: 30 minutes" instruction).
/// Named and used from Rust, never buried as a raw `'+30 minutes'`
/// literal inside a SQL string — the one place this number lives.
const PLANNING_SOON_THRESHOLD_MINUTES: i64 = 30;

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() { None } else { Some(trimmed.to_string()) }
    })
}

fn parse_severity(value: &str) -> Result<NotificationSeverity, AppError> {
    NotificationSeverity::parse(value.trim()).map_err(AppError::Validation)
}

fn parse_notification_type(value: &str) -> Result<NotificationType, AppError> {
    NotificationType::parse(value.trim()).map_err(AppError::Validation)
}

/// "YYYY-MM-DD" (as stored) -> "DD/MM/YYYY" — French display text
/// baked directly into a generated notification's `message` at
/// creation time, the same precedent
/// `financial_transaction_repository::record_subscription_payment`
/// already set for its own auto-generated, French `notes` text (rule
/// 4 applies to generated user-facing content, not only JSX markup).
fn format_date_fr(iso_date: &str) -> String {
    let mut parts = iso_date.split('-');
    let (year, month, day) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    format!("{day}/{month}/{year}")
}

/// Today's date, straight from SQLite's own clock — the same "ask
/// SQLite, never a Rust date crate" convention this project follows
/// everywhere (rule 32).
fn today_iso(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT date('now')", [], |row| row.get(0))?)
}

fn tomorrow_iso(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT date('now', '+1 day')", [], |row| row.get(0))?)
}

/// Duplicated from `attendance_service.rs::current_local_minutes_since_midnight`
/// (private there, that file off-limits to modify this phase) — the
/// host machine's own local time, since this is an offline, on-site
/// desktop app with no separate server timezone to reconcile against.
fn current_local_minutes_since_midnight(conn: &Connection) -> Result<i64, AppError> {
    Ok(conn.query_row(
        "SELECT CAST(strftime('%H', 'now', 'localtime') AS INTEGER) * 60 \
         + CAST(strftime('%M', 'now', 'localtime') AS INTEGER)",
        [],
        |row| row.get(0),
    )?)
}

/// Raw input for `list_notifications` — every field optional (an
/// absent filter means "no restriction on this dimension"), same
/// convention as every other report/list service in this project.
#[derive(Debug, Default, serde::Deserialize)]
pub(crate) struct ListNotificationsInput {
    pub is_read: Option<bool>,
    pub severity: Option<String>,
    pub notification_type: Option<String>,
    pub include_dismissed: Option<bool>,
    pub page: Option<u32>,
    pub page_size: Option<u32>,
}

/// Which `NotificationType`s `current` is not allowed to see the
/// *content* of — a notification can reference Finance/Subscription/
/// Attendance/Planning-sensitive data (rule: "Notifications Security
/// — do not leak Finance-sensitive information to an Assistant who
/// has no Finance VIEW permission"), so list/count filtering gates on
/// the same underlying domain `VIEW` permission the source data itself
/// requires, not on a separate "Notifications" sub-permission. Always
/// empty for an `Admin`. Pushed into the SQL `WHERE` clause (rule 44:
/// filtering stays database-side) rather than filtered after the fact
/// in Rust, which would silently corrupt pagination totals.
fn excluded_notification_types_for(conn: &Connection, current: &CurrentUser) -> Result<Vec<NotificationType>, AppError> {
    if current.role == UserRole::Admin {
        return Ok(Vec::new());
    }

    let can_view = |module: Module| -> Result<bool, AppError> {
        Ok(user_permission_repository::get_permission_for_module(conn, current.id, module)?.map(|permission| permission.can_view).unwrap_or(false))
    };

    let mut excluded = Vec::new();
    if !can_view(Module::Subscriptions)? {
        excluded.push(NotificationType::Subscription);
    }
    if !can_view(Module::Finance)? {
        excluded.push(NotificationType::Payment);
    }
    if !can_view(Module::Attendance)? {
        excluded.push(NotificationType::Attendance);
    }
    if !can_view(Module::Planning)? {
        excluded.push(NotificationType::Planning);
    }
    Ok(excluded)
}

pub(crate) fn list_notifications(conn: &Connection, current: &CurrentUser, input: ListNotificationsInput) -> Result<PagedResult<Notification>, AppError> {
    let severity = match normalize_optional(&input.severity) {
        Some(raw) => Some(parse_severity(&raw)?),
        None => None,
    };
    let notification_type = match normalize_optional(&input.notification_type) {
        Some(raw) => Some(parse_notification_type(&raw)?),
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

    let filter = NotificationListFilter {
        is_read: input.is_read,
        severity,
        notification_type,
        include_dismissed: input.include_dismissed.unwrap_or(false),
        excluded_types: excluded_notification_types_for(conn, current)?,
        page,
        page_size,
    };

    let (items, total_items) = notification_repository::list_notifications(conn, &filter)?;
    Ok(PagedResult::new(items, page, page_size, total_items))
}

/// Dedicated `COUNT` query — the unread badge must never be derived
/// from fetching a full list. Excludes the same domain-restricted
/// types `list_notifications` does, so the badge count itself never
/// hints at the existence of content `current` cannot see.
pub(crate) fn get_unread_notification_count(conn: &Connection, current: &CurrentUser) -> Result<i64, AppError> {
    let excluded_types = excluded_notification_types_for(conn, current)?;
    Ok(notification_repository::count_unread_notifications_excluding(conn, &excluded_types)?)
}

pub(crate) fn mark_notification_read(conn: &Connection, id: i64) -> Result<Notification, AppError> {
    let marked = notification_repository::mark_notification_read(conn, id)?;
    if !marked {
        return Err(AppError::NotFound(format!("notification {id} not found")));
    }
    notification_repository::get_notification_by_id(conn, id)?.ok_or_else(|| AppError::NotFound(format!("notification {id} not found")))
}

/// Returns how many notifications were actually changed.
pub(crate) fn mark_all_notifications_read(conn: &Connection) -> Result<usize, AppError> {
    Ok(notification_repository::mark_all_notifications_read(conn)?)
}

pub(crate) fn dismiss_notification(conn: &Connection, id: i64) -> Result<Notification, AppError> {
    let dismissed = notification_repository::dismiss_notification(conn, id)?;
    if !dismissed {
        return Err(AppError::NotFound(format!("notification {id} not found")));
    }
    notification_repository::get_notification_by_id(conn, id)?.ok_or_else(|| AppError::NotFound(format!("notification {id} not found")))
}

/// Summary of one `refresh_notifications` run — lets the frontend
/// show a small "3 nouvelles notifications" confirmation without a
/// second round trip.
#[derive(Debug, Clone, Copy, serde::Serialize)]
pub(crate) struct RefreshNotificationsResult {
    pub created: i64,
    pub resolved: i64,
}

/// Synchronizes notification instances against current domain
/// conditions — the one place this phase's three alert producers run.
/// Idempotent by construction: every producer's `unique_key` is
/// entity-scoped (never date-scoped), so inserting is always
/// `ON CONFLICT DO NOTHING`-safe, and any existing, non-dismissed
/// alert whose condition no longer holds (e.g. the subscription was
/// renewed or paid) is auto-dismissed rather than left stale forever.
/// Triggered only by an explicit call (the Notifications page load, a
/// manual "Actualiser," or app/session entry) — never a background
/// loop, never continuous polling.
pub(crate) fn refresh_notifications(conn: &Connection) -> Result<RefreshNotificationsResult, AppError> {
    let (created_expiring, resolved_expiring) = sync_subscription_expiring(conn)?;
    let (created_expired, resolved_expired) = sync_subscription_expired(conn)?;
    let (created_payment, resolved_payment) = sync_payment_overdue(conn)?;

    let today = today_iso(conn)?;
    let tomorrow = tomorrow_iso(conn)?;
    let current_minutes = current_local_minutes_since_midnight(conn)?;

    let (created_planning_today, resolved_planning_today) = sync_planning_today(conn, &today)?;
    let (created_planning_soon, resolved_planning_soon) = sync_planning_soon(conn, &today, current_minutes)?;
    let (created_planning_tomorrow, resolved_planning_tomorrow) = sync_planning_tomorrow(conn, &tomorrow)?;

    let (created_attendance_absence, resolved_attendance_absence) = sync_attendance_frequent_absence(conn)?;
    let (created_attendance_late, resolved_attendance_late) = sync_attendance_frequent_lateness(conn)?;
    let (created_attendance_unexcused, resolved_attendance_unexcused) = sync_attendance_repeated_unexcused_absence(conn)?;

    Ok(RefreshNotificationsResult {
        created: created_expiring
            + created_expired
            + created_payment
            + created_planning_today
            + created_planning_soon
            + created_planning_tomorrow
            + created_attendance_absence
            + created_attendance_late
            + created_attendance_unexcused,
        resolved: resolved_expiring
            + resolved_expired
            + resolved_payment
            + resolved_planning_today
            + resolved_planning_soon
            + resolved_planning_tomorrow
            + resolved_attendance_absence
            + resolved_attendance_late
            + resolved_attendance_unexcused,
    })
}

const EXPIRING_PREFIX: &str = "subscription_expiring:";
const EXPIRED_PREFIX: &str = "subscription_expired:";
const PAYMENT_OVERDUE_PREFIX: &str = "payment_overdue:";

fn sync_subscription_expiring(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_subscriptions_expiring_soon(conn, NEAR_EXPIRY_DAYS)?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{EXPIRING_PREFIX}{}", candidate.child_subscription_id);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Subscription,
                severity: NotificationSeverity::Warning,
                title: "Abonnement bientôt expiré".to_string(),
                message: format!(
                    "L'abonnement de {} {} se termine le {}.",
                    candidate.child_first_name,
                    candidate.child_last_name,
                    format_date_fr(&candidate.end_date)
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Subscription, EXPIRING_PREFIX, &candidates.iter().map(|c| c.child_subscription_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

fn sync_subscription_expired(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_subscriptions_expired(conn)?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{EXPIRED_PREFIX}{}", candidate.child_subscription_id);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Subscription,
                severity: NotificationSeverity::Critical,
                title: "Abonnement expiré".to_string(),
                message: format!(
                    "L'abonnement de {} {} a expiré le {}.",
                    candidate.child_first_name,
                    candidate.child_last_name,
                    format_date_fr(&candidate.end_date)
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Subscription, EXPIRED_PREFIX, &candidates.iter().map(|c| c.child_subscription_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

fn sync_payment_overdue(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_subscriptions_with_outstanding_payment(conn)?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{PAYMENT_OVERDUE_PREFIX}{}", candidate.child_subscription_id);
        let remaining = candidate.remaining_amount.unwrap_or(0.0);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Payment,
                severity: NotificationSeverity::Warning,
                title: "Paiement en attente".to_string(),
                message: format!(
                    "Il reste {:.2} à payer pour l'abonnement de {} {}.",
                    remaining, candidate.child_first_name, candidate.child_last_name
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Payment, PAYMENT_OVERDUE_PREFIX, &candidates.iter().map(|c| c.child_subscription_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

/// Auto-dismisses every existing, non-dismissed notification of one
/// producer's own kind (`notification_type` + `unique_key` prefix)
/// whose referenced subscription is no longer in `still_relevant_ids`
/// — e.g. a subscription that was renewed, paid off, or no longer
/// meets the expiry window. Retiring a stale alert is a dismissal,
/// never a delete (migration 0015's own rule) — the row stays as
/// durable history.
fn resolve_stale(conn: &Connection, notification_type: NotificationType, prefix: &str, still_relevant_ids: &[i64]) -> Result<i64, AppError> {
    let existing = notification_repository::list_non_dismissed_unique_keys(conn, notification_type, prefix)?;

    let mut to_dismiss: Vec<i64> = Vec::new();
    for (notification_id, unique_key) in &existing {
        let subscription_id: Option<i64> = unique_key.strip_prefix(prefix).and_then(|suffix| suffix.parse().ok());
        let stale = match subscription_id {
            Some(id) => !still_relevant_ids.contains(&id),
            None => false,
        };
        if stale {
            to_dismiss.push(*notification_id);
        }
    }

    let resolved = notification_repository::dismiss_notifications_by_ids(conn, &to_dismiss)?;
    Ok(resolved as i64)
}

// --- Planning reminders (Phase 14.2) ---
//
// Three producers — today, starting-soon, tomorrow — each reading
// `schedule_entries` only (never writing to it; rule: "Notifications
// may read Planning. Notifications must not modify Planning."). Every
// `unique_key` embeds both the `schedule_entry_id` *and* the resolved
// date (`"planning_today:<id>:<date>"`, etc.) rather than just the id
// — this is deliberate, not an inconsistency with the subscription
// producers above: a Planning reminder's own relevance is itself
// date-relative ("today"/"tomorrow"), so embedding the date means
// yesterday's now-stale "today" reminder is automatically excluded
// from today's own candidate set and retired by `resolve_stale_planning`
// below, with no special-cased "has a day passed?" logic anywhere —
// the same mechanism that retires a reminder whose entry was deleted
// or moved to a different date/time.
//
// **Documented limitation (this phase's own explicit "important time
// design" instruction)**: there is no background polling, so
// "starting soon" only ever means "was within the configured window
// *at the moment `refresh_notifications` last ran*." An activity at
// 10:00 refreshed at 09:40 correctly produces the reminder; the same
// activity refreshed only once at 08:00 and never again before 10:00
// will never produce one — the next refresh (whenever the user next
// opens the Notifications page or clicks "Actualiser") is what
// evaluates the window, not a timer.

const PLANNING_TODAY_PREFIX: &str = "planning_today:";
const PLANNING_SOON_PREFIX: &str = "planning_soon:";
const PLANNING_TOMORROW_PREFIX: &str = "planning_tomorrow:";

fn format_planning_message(entry: &crate::models::schedule_entry::ScheduleEntryRow) -> String {
    format!(
        "{} — {} — {} {} — {}–{}",
        entry.activity_name, entry.class_name, entry.employee_first_name, entry.employee_last_name, entry.start_time, entry.end_time
    )
}

/// "Activités aujourd'hui" — one notification per activity (never one
/// giant combined notification: this phase's own explicit "individual
/// reminders are clearer and more actionable" instruction), `INFO`.
fn sync_planning_today(conn: &Connection, today: &str) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_schedule_entries_on_date(conn, today)?;
    let mut created = 0i64;
    let mut current_keys: Vec<String> = Vec::with_capacity(candidates.len());

    for entry in &candidates {
        let unique_key = format!("{PLANNING_TODAY_PREFIX}{}:{}", entry.id, today);
        current_keys.push(unique_key.clone());

        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Planning,
                severity: NotificationSeverity::Info,
                title: "Activité aujourd'hui".to_string(),
                message: format_planning_message(entry),
                entity_type: None,
                entity_id: None,
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale_planning(conn, PLANNING_TODAY_PREFIX, &current_keys)?;
    Ok((created, resolved))
}

/// "Activité dans N minutes" — a stronger, `WARNING` reminder for
/// today's activities whose `start_time` is within
/// `PLANNING_SOON_THRESHOLD_MINUTES` of the current local time (and
/// has not already started). Coexists with, never replaces, the
/// `PLANNING_TODAY_PREFIX` reminder for the same entry — the two are
/// genuinely distinct kinds with distinct `unique_key`s, so both can
/// be present on screen at once for the same activity.
fn sync_planning_soon(conn: &Connection, today: &str, current_local_minutes: i64) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_schedule_entries_starting_soon(conn, today, current_local_minutes, PLANNING_SOON_THRESHOLD_MINUTES)?;
    let mut created = 0i64;
    let mut current_keys: Vec<String> = Vec::with_capacity(candidates.len());

    for entry in &candidates {
        let unique_key = format!("{PLANNING_SOON_PREFIX}{}:{}", entry.id, today);
        current_keys.push(unique_key.clone());

        let start_minutes = parse_hhmm_to_minutes(&entry.start_time).unwrap_or(current_local_minutes);
        let remaining_minutes = (start_minutes - current_local_minutes).max(0);
        let unit = if remaining_minutes == 1 { "minute" } else { "minutes" };

        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Planning,
                severity: NotificationSeverity::Warning,
                title: format!("Activité dans {remaining_minutes} {unit}"),
                message: format_planning_message(entry),
                entity_type: None,
                entity_id: None,
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale_planning(conn, PLANNING_SOON_PREFIX, &current_keys)?;
    Ok((created, resolved))
}

/// "Activité prévue demain" — one `INFO` notification per activity
/// scheduled for tomorrow.
fn sync_planning_tomorrow(conn: &Connection, tomorrow: &str) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_schedule_entries_on_date(conn, tomorrow)?;
    let mut created = 0i64;
    let mut current_keys: Vec<String> = Vec::with_capacity(candidates.len());

    for entry in &candidates {
        let unique_key = format!("{PLANNING_TOMORROW_PREFIX}{}:{}", entry.id, tomorrow);
        current_keys.push(unique_key.clone());

        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Planning,
                severity: NotificationSeverity::Info,
                title: "Activité prévue demain".to_string(),
                message: format_planning_message(entry),
                entity_type: None,
                entity_id: None,
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale_planning(conn, PLANNING_TOMORROW_PREFIX, &current_keys)?;
    Ok((created, resolved))
}

/// Same role as `resolve_stale` above, generalized to compare full
/// `unique_key` strings instead of a parsed trailing id — needed
/// because a Planning key embeds *two* values (`schedule_entry_id`
/// and a date), not one. This single mechanism handles every stale
/// -reminder case at once: the entry was deleted, the entry moved to
/// a different date/time (so today's/tomorrow's/soon's candidate
/// query no longer includes it under that old key), or a day simply
/// passed (yesterday's "today" key is never regenerated as part of
/// *today's* candidate set).
fn resolve_stale_planning(conn: &Connection, prefix: &str, still_relevant_keys: &[String]) -> Result<i64, AppError> {
    let existing = notification_repository::list_non_dismissed_unique_keys(conn, NotificationType::Planning, prefix)?;

    let to_dismiss: Vec<i64> =
        existing.into_iter().filter(|(_, unique_key)| !still_relevant_keys.contains(unique_key)).map(|(notification_id, _)| notification_id).collect();

    let resolved = notification_repository::dismiss_notifications_by_ids(conn, &to_dismiss)?;
    Ok(resolved as i64)
}

/// Parses a zero-padded `HH:MM` string into minutes-since-midnight —
/// the inverse of the SQL expression
/// `find_schedule_entries_starting_soon` already uses, needed here
/// only to compute the human-facing "dans N minutes" wording.
fn parse_hhmm_to_minutes(value: &str) -> Option<i64> {
    let (hour, minute) = value.split_once(':')?;
    Some(hour.parse::<i64>().ok()? * 60 + minute.parse::<i64>().ok()?)
}

// --- Attendance anomaly alerts (Phase 15.2) ---
//
// Three deterministic, rule-based producers reading `attendance_records`
// only (never writing to it — rule: "Notifications may read Attendance.
// Notifications must not modify Attendance."). This is not predictive
// AI: each rule is a plain `COUNT(*) >= threshold` over a fixed rolling
// window, computed entirely in SQLite
// (`notification_repository::find_children_with_frequent_attendance_status`).
// Every `unique_key` is child-scoped only (`"attendance_absence:<child_id>"`,
// etc.), the same id-only shape the subscription producers already use —
// so the existing `resolve_stale` helper (no new stale-resolution
// mechanism needed) retires an alert the moment a child's rolling
// window no longer meets the threshold, exactly like a renewed/paid
// subscription is retired today.

/// How many `ABSENT` records within `ATTENDANCE_ABSENCE_LOOKBACK_DAYS`
/// trigger "Absences fréquentes" (`WARNING`).
const ATTENDANCE_ABSENCE_THRESHOLD: i64 = 3;
const ATTENDANCE_ABSENCE_LOOKBACK_DAYS: i64 = 7;

/// How many `LATE` records within `ATTENDANCE_LATE_LOOKBACK_DAYS`
/// trigger "Retards fréquents" (`WARNING`).
const ATTENDANCE_LATE_THRESHOLD: i64 = 3;
const ATTENDANCE_LATE_LOOKBACK_DAYS: i64 = 30;

/// How many `ABSENT` records within `ATTENDANCE_UNEXCUSED_LOOKBACK_DAYS`
/// trigger "Absences non justifiées répétées" (`CRITICAL`). `ABSENT` is
/// this project's only unexcused-absence status — `EXCUSED` is a
/// separate, justified-absence status (`AttendanceStatus`'s own doc
/// comment) and is never counted by either absence rule. This
/// threshold is deliberately lower than `ATTENDANCE_ABSENCE_THRESHOLD`
/// over the *same* 7-day window: both rules read the same underlying
/// ABSENT count, but serve different purposes — "Absences fréquentes"
/// is an early frequency signal, "Absences non justifiées répétées" is
/// a lower-threshold, higher-severity call to action. A child who
/// reaches the first threshold will therefore usually also trigger the
/// second — this is deliberate, additive behavior (the same
/// "notifications are additive, never mutually exclusive" precedent
/// Planning's today/soon reminders already established at
/// `sync_planning_soon`'s own doc comment), not a bug.
const ATTENDANCE_UNEXCUSED_THRESHOLD: i64 = 2;
const ATTENDANCE_UNEXCUSED_LOOKBACK_DAYS: i64 = 7;

const ATTENDANCE_ABSENCE_PREFIX: &str = "attendance_absence:";
const ATTENDANCE_LATE_PREFIX: &str = "attendance_late:";
const ATTENDANCE_UNEXCUSED_PREFIX: &str = "attendance_unexcused:";

fn sync_attendance_frequent_absence(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_children_with_frequent_attendance_status(
        conn,
        AttendanceStatus::Absent,
        ATTENDANCE_ABSENCE_LOOKBACK_DAYS,
        ATTENDANCE_ABSENCE_THRESHOLD,
    )?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{ATTENDANCE_ABSENCE_PREFIX}{}", candidate.child_id);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Attendance,
                severity: NotificationSeverity::Warning,
                title: "Absences fréquentes".to_string(),
                message: format!(
                    "Cet enfant a été absent {} fois au cours des {} derniers jours.",
                    candidate.occurrence_count, ATTENDANCE_ABSENCE_LOOKBACK_DAYS
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Attendance, ATTENDANCE_ABSENCE_PREFIX, &candidates.iter().map(|c| c.child_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

fn sync_attendance_frequent_lateness(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_children_with_frequent_attendance_status(
        conn,
        AttendanceStatus::Late,
        ATTENDANCE_LATE_LOOKBACK_DAYS,
        ATTENDANCE_LATE_THRESHOLD,
    )?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{ATTENDANCE_LATE_PREFIX}{}", candidate.child_id);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Attendance,
                severity: NotificationSeverity::Warning,
                title: "Retards fréquents".to_string(),
                message: format!(
                    "Cet enfant a été en retard {} fois au cours des {} derniers jours.",
                    candidate.occurrence_count, ATTENDANCE_LATE_LOOKBACK_DAYS
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Attendance, ATTENDANCE_LATE_PREFIX, &candidates.iter().map(|c| c.child_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

fn sync_attendance_repeated_unexcused_absence(conn: &Connection) -> Result<(i64, i64), AppError> {
    let candidates = notification_repository::find_children_with_frequent_attendance_status(
        conn,
        AttendanceStatus::Absent,
        ATTENDANCE_UNEXCUSED_LOOKBACK_DAYS,
        ATTENDANCE_UNEXCUSED_THRESHOLD,
    )?;
    let mut created = 0i64;

    for candidate in &candidates {
        let unique_key = format!("{ATTENDANCE_UNEXCUSED_PREFIX}{}", candidate.child_id);
        let inserted = notification_repository::insert_notification_if_absent(
            conn,
            &NewNotification {
                notification_type: NotificationType::Attendance,
                severity: NotificationSeverity::Critical,
                title: "Absences non justifiées répétées".to_string(),
                message: format!(
                    "Cet enfant a eu {} absences non justifiées au cours des {} derniers jours.",
                    candidate.occurrence_count, ATTENDANCE_UNEXCUSED_LOOKBACK_DAYS
                ),
                entity_type: Some(NotificationEntityType::Child),
                entity_id: Some(candidate.child_id),
                unique_key,
            },
        )?;
        if inserted {
            created += 1;
        }
    }

    let resolved = resolve_stale(conn, NotificationType::Attendance, ATTENDANCE_UNEXCUSED_PREFIX, &candidates.iter().map(|c| c.child_id).collect::<Vec<_>>())?;
    Ok((created, resolved))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};
    use crate::models::child_subscription::ChildSubscriptionStatus;
    use crate::models::financial_transaction::PaymentMethod;
    use crate::models::subscription_plan::{DayType, SubscriptionPlanStatus, SubscriptionType};
    use crate::repositories::child_repository::{self, NewChild};
    use crate::repositories::child_subscription_repository::{self, NewChildSubscription};
    use crate::repositories::financial_transaction_repository::{self, RegisterSubscriptionPaymentInput};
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
                title: "Abonnement Test".to_string(),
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

    fn create_subscription(conn: &Connection, child_id: i64, plan_id: i64, start_date: &str, end_date: &str, amount_paid: Option<f64>) -> i64 {
        child_subscription_repository::create_child_subscription(
            conn,
            &NewChildSubscription { child_id, subscription_id: plan_id, start_date: start_date.to_string(), end_date: end_date.to_string(), amount_paid, status: ChildSubscriptionStatus::Active },
        )
        .unwrap()
        .id
    }

    fn register_payment(conn: &mut Connection, child_subscription_id: i64, amount: f64, entry_date: &str) {
        let snapshot = financial_transaction_repository::get_subscription_payment_snapshot(conn, child_subscription_id).unwrap().unwrap();
        let already_paid = snapshot.paid_amount.unwrap_or(0.0);
        let final_amount = snapshot.final_amount.unwrap();
        let new_paid = already_paid + amount;
        let new_remaining = (final_amount - new_paid).max(0.0);
        let new_status = if new_remaining <= 0.0 { crate::models::child_subscription::PaymentStatus::Paid } else { crate::models::child_subscription::PaymentStatus::Partial };

        financial_transaction_repository::record_subscription_payment(
            conn,
            &RegisterSubscriptionPaymentInput {
                child_subscription_id,
                amount,
                entry_date: entry_date.to_string(),
                payment_method: Some(PaymentMethod::Cash),
                notes: None,
                new_paid_amount: new_paid,
                new_remaining_amount: new_remaining,
                new_payment_status: new_status,
            },
        )
        .unwrap();
    }

    #[test]
    fn list_notifications_rejects_an_unknown_severity() {
        let conn = setup_db();

        let result = list_notifications(&conn, &CurrentUser { id: 0, role: UserRole::Admin }, ListNotificationsInput { severity: Some("URGENT".to_string()), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn list_notifications_rejects_page_size_over_max() {
        let conn = setup_db();

        let result = list_notifications(&conn, &CurrentUser { id: 0, role: UserRole::Admin }, ListNotificationsInput { page_size: Some(101), ..Default::default() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn mark_notification_read_returns_not_found_for_an_unknown_id() {
        let conn = setup_db();

        let result = mark_notification_read(&conn, 999);

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn dismiss_notification_returns_not_found_for_an_unknown_id() {
        let conn = setup_db();

        let result = dismiss_notification(&conn, 999);

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn refresh_generates_an_expiring_soon_alert() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let end_date: String = conn.query_row("SELECT date('now', '+3 days')", [], |row| row.get(0)).unwrap();
        let child_id = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, child_id, plan_id, "2026-01-01", &end_date, None); // no amount_paid: isolates this test from the payment-overdue producer

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 1);
        let (items, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Subscription), ..Default::default() }).unwrap();
        assert_eq!(total, 1);
        assert_eq!(items[0].severity, NotificationSeverity::Warning);
        assert_eq!(items[0].entity_id, Some(child_id));
    }

    #[test]
    fn refresh_generates_an_expired_alert_with_critical_severity() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let end_date: String = conn.query_row("SELECT date('now', '-2 days')", [], |row| row.get(0)).unwrap();
        let child_id = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, child_id, plan_id, "2025-01-01", &end_date, None); // no amount_paid: isolates this test from the payment-overdue producer

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 1);
        let (items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Subscription), ..Default::default() }).unwrap();
        assert_eq!(items[0].severity, NotificationSeverity::Critical);
        assert!(items[0].title.contains("expiré"));
    }

    #[test]
    fn refresh_generates_no_alert_for_an_unrelated_subscription() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let end_date: String = conn.query_row("SELECT date('now', '+60 days')", [], |row| row.get(0)).unwrap();
        let child_id = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, child_id, plan_id, "2026-01-01", &end_date, None); // no amount_paid: isolates this test from the payment-overdue producer

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 0);
    }

    #[test]
    fn refresh_generates_a_payment_overdue_alert_using_existing_payment_status() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe");
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));
        register_payment(&mut conn, sub_id, 4000.0, "2026-01-05");

        let result = refresh_notifications(&conn).unwrap();

        let (items, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Payment), ..Default::default() }).unwrap();
        assert_eq!(total, 1);
        assert!(items[0].message.contains("6000"), "must reuse the real remaining_amount, not a recomputed figure: {}", items[0].message);
        assert_eq!(result.created, 1);
    }

    #[test]
    fn repeated_refresh_never_duplicates_an_alert() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let end_date: String = conn.query_row("SELECT date('now', '+3 days')", [], |row| row.get(0)).unwrap();
        let child_id = create_test_child(&mut conn, "Doe");
        create_subscription(&conn, child_id, plan_id, "2026-01-01", &end_date, None); // no amount_paid: isolates this test from the payment-overdue producer

        let first = refresh_notifications(&conn).unwrap();
        let second = refresh_notifications(&conn).unwrap();
        let third = refresh_notifications(&conn).unwrap();

        assert_eq!(first.created, 1);
        assert_eq!(second.created, 0, "the same still-true condition must never create a second row");
        assert_eq!(third.created, 0);
        let (_, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, include_dismissed: true, ..Default::default() }).unwrap();
        assert_eq!(total, 1);
    }

    #[test]
    fn refresh_auto_dismisses_a_resolved_payment_alert() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe");
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));

        let first = refresh_notifications(&conn).unwrap();
        assert_eq!(first.created, 1);

        register_payment(&mut conn, sub_id, 10000.0, "2026-01-05");
        let second = refresh_notifications(&conn).unwrap();

        assert_eq!(second.resolved, 1, "a fully-paid subscription's own overdue alert must be auto-dismissed");
        let (active, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Payment), ..Default::default() }).unwrap();
        assert!(active.is_empty());
    }

    #[test]
    fn existing_subscription_and_payment_modules_are_unaffected_by_refresh() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let child_id = create_test_child(&mut conn, "Doe");
        let sub_id = create_subscription(&conn, child_id, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));

        refresh_notifications(&conn).unwrap();

        let subscription = child_subscription_repository::get_child_subscription_by_id(&conn, sub_id).unwrap().unwrap();
        assert_eq!(subscription.payment_status, Some(crate::models::child_subscription::PaymentStatus::Unpaid));
        assert_eq!(subscription.remaining_amount, Some(10000.0));
    }

    // --- Planning reminders (Phase 14.2) ---

    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::class_repository::{self, NewClass};
    use crate::repositories::employee_repository::{self, NewEmployee};
    use crate::repositories::schedule_entry_repository::{self, NewScheduleEntry};

    fn create_test_employee_for_planning(conn: &Connection, last_name: &str) -> i64 {
        employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: last_name.to_string(),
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

    fn create_test_class_for_planning(conn: &Connection, teacher_id: i64) -> i64 {
        class_repository::create_class(
            conn,
            &NewClass { teacher_id, name: "Petite Section".to_string(), level: "Petite section".to_string(), capacity: 20, description: None, school_year: "2026-2027".to_string() },
        )
        .unwrap()
        .id
    }

    fn create_test_schedule_entry(conn: &Connection, class_id: i64, employee_id: i64, date: &str, start: &str, end: &str) -> i64 {
        schedule_entry_repository::create_schedule_entry(
            conn,
            &NewScheduleEntry { class_id, employee_id, activity_name: "Dessin".to_string(), schedule_date: date.to_string(), start_time: start.to_string(), end_time: end.to_string(), note: None },
        )
        .unwrap()
        .id
    }

    fn today(conn: &Connection) -> String {
        conn.query_row("SELECT date('now')", [], |row| row.get(0)).unwrap()
    }

    fn tomorrow(conn: &Connection) -> String {
        conn.query_row("SELECT date('now', '+1 day')", [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn refresh_generates_a_planning_today_reminder() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 1);
        let (items, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert_eq!(total, 1);
        assert_eq!(items[0].severity, NotificationSeverity::Info);
        assert_eq!(items[0].title, "Activité aujourd'hui");
        assert!(items[0].message.contains("Dessin"));
        assert!(items[0].message.contains("Petite Section"));
        assert!(items[0].message.contains("Sara"));
    }

    #[test]
    fn refresh_generates_a_planning_tomorrow_reminder() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &tomorrow(&conn), "09:00", "10:00");

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 1);
        let (items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert_eq!(items[0].severity, NotificationSeverity::Info);
        assert_eq!(items[0].title, "Activité prévue demain");
    }

    #[test]
    fn refresh_generates_no_planning_reminder_for_a_distant_date() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let far_date: String = conn.query_row("SELECT date('now', '+10 days')", [], |row| row.get(0)).unwrap();
        create_test_schedule_entry(&conn, class_id, employee_id, &far_date, "09:00", "10:00");

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 0, "an activity that is neither today nor tomorrow must never produce a reminder");
    }

    #[test]
    fn sync_planning_soon_generates_a_warning_reminder_within_the_threshold() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "10:00", "11:00");

        // Deterministic "current time" of 09:40 — 20 minutes before the 10:00 start.
        let (created, _) = sync_planning_soon(&conn, &today_date, 9 * 60 + 40).unwrap();

        assert_eq!(created, 1);
        let (items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert_eq!(items[0].severity, NotificationSeverity::Warning);
        assert_eq!(items[0].title, "Activité dans 20 minutes");
    }

    #[test]
    fn sync_planning_soon_does_not_generate_outside_the_threshold() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "10:00", "11:00");

        // Deterministic "current time" of 08:00 — 2 hours before the 10:00 start, well outside the 30-minute window.
        let (created, _) = sync_planning_soon(&conn, &today_date, 8 * 60).unwrap();

        assert_eq!(created, 0, "refresh at 08:00 for a 10:00 activity must not generate a 'starting soon' reminder yet");
    }

    #[test]
    fn sync_planning_soon_boundary_is_inclusive_at_exactly_the_threshold() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "10:00", "11:00");

        let (created_at_boundary, _) = sync_planning_soon(&conn, &today_date, 9 * 60 + 30).unwrap();
        assert_eq!(created_at_boundary, 1, "exactly 30 minutes before start must be included");
    }

    #[test]
    fn repeated_refresh_never_duplicates_a_planning_reminder() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");

        let first = refresh_notifications(&conn).unwrap();
        let second = refresh_notifications(&conn).unwrap();
        let third = refresh_notifications(&conn).unwrap();

        assert_eq!(first.created, 1);
        assert_eq!(second.created, 0, "repeated refresh must never duplicate the same Planning reminder");
        assert_eq!(third.created, 0);
        let (_, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), include_dismissed: true, ..Default::default() }).unwrap();
        assert_eq!(total, 1);
    }

    #[test]
    fn same_schedule_entry_can_have_both_today_and_soon_reminders_at_once() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "10:00", "11:00");

        sync_planning_today(&conn, &today_date).unwrap();
        sync_planning_soon(&conn, &today_date, 9 * 60 + 45).unwrap();

        let (items, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert_eq!(total, 2, "the 'today' and 'starting soon' reminders for the same entry are distinct kinds and both remain");
        assert!(items.iter().any(|n| n.severity == NotificationSeverity::Info));
        assert!(items.iter().any(|n| n.severity == NotificationSeverity::Warning));
    }

    #[test]
    fn refresh_dismisses_a_planning_reminder_after_its_schedule_entry_is_deleted() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let entry_id = create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");

        let first = refresh_notifications(&conn).unwrap();
        assert_eq!(first.created, 1);

        schedule_entry_repository::delete_schedule_entry(&conn, entry_id).unwrap();
        let second = refresh_notifications(&conn).unwrap();

        assert_eq!(second.resolved, 1, "deleting the schedule entry must auto-dismiss its stale reminder on the next refresh");
        let (active, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert!(active.is_empty());
    }

    #[test]
    fn refresh_dismisses_a_stale_reminder_after_the_schedule_entry_moves_to_a_different_date() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        let entry_id = create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "09:00", "10:00");

        let first = refresh_notifications(&conn).unwrap();
        assert_eq!(first.created, 1);

        let far_date: String = conn.query_row("SELECT date('now', '+10 days')", [], |row| row.get(0)).unwrap();
        schedule_entry_repository::update_schedule_entry(
            &conn,
            entry_id,
            &schedule_entry_repository::UpdatedScheduleEntry { class_id, employee_id, activity_name: "Dessin".to_string(), schedule_date: far_date, start_time: "09:00".to_string(), end_time: "10:00".to_string(), note: None },
        )
        .unwrap();
        let second = refresh_notifications(&conn).unwrap();

        assert_eq!(second.resolved, 1, "moving the entry away from today must auto-dismiss its now-stale 'today' reminder");
        assert_eq!(second.created, 0, "the far-future date must not itself produce a reminder");
    }

    #[test]
    fn list_notifications_filters_by_planning_type() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");
        refresh_notifications(&conn).unwrap();

        let result = list_notifications(&conn, &CurrentUser { id: 0, role: UserRole::Admin }, ListNotificationsInput { notification_type: Some("PLANNING".to_string()), ..Default::default() }).unwrap();

        assert_eq!(result.total_items, 1);
        assert_eq!(result.items[0].notification_type, NotificationType::Planning);
    }

    #[test]
    fn refresh_still_generates_subscription_and_payment_alerts_alongside_planning_reminders() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let sub_child = create_test_child(&mut conn, "Kadi");
        let sub_id = create_subscription(&conn, sub_child, plan_id, "2026-01-01", "2026-12-31", Some(10000.0));
        let _ = sub_id;

        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 2, "one payment-overdue alert and one Planning reminder must both be generated in the same refresh");
        let (_, payment_total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Payment), ..Default::default() }).unwrap();
        assert_eq!(payment_total, 1);
        let (_, planning_total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert_eq!(planning_total, 1);
    }

    #[test]
    fn planning_data_is_never_mutated_by_refresh() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let entry_id = create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");
        let before = schedule_entry_repository::get_schedule_entry_by_id(&conn, entry_id).unwrap().unwrap();

        refresh_notifications(&conn).unwrap();
        refresh_notifications(&conn).unwrap();

        let after = schedule_entry_repository::get_schedule_entry_by_id(&conn, entry_id).unwrap().unwrap();
        assert_eq!(before.updated_at, after.updated_at, "refresh must never write to schedule_entries, not even updated_at");
        assert_eq!(before.schedule_date, after.schedule_date);
        assert_eq!(before.start_time, after.start_time);
    }

    #[test]
    fn empty_schedule_produces_no_planning_reminders() {
        let conn = setup_db();

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 0);
        let (items, total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        assert!(items.is_empty());
        assert_eq!(total, 0);
    }

    #[test]
    fn multiple_activities_generate_their_own_reminders_in_one_batched_refresh() {
        let conn = setup_db();
        let employee_id = create_test_employee_for_planning(&conn, "Doe");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        let today_date = today(&conn);
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "09:00", "10:00");
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "11:00", "12:00");
        create_test_schedule_entry(&conn, class_id, employee_id, &today_date, "14:00", "15:00");

        refresh_notifications(&conn).unwrap();

        // Asserts on the "today" reminders specifically, not on
        // `result.created`'s total — the real wall clock this test
        // runs at may also fall inside one of these fixed start times'
        // `sync_planning_soon` window (a pre-existing, time-of-day
        // -dependent flakiness fixed here, unrelated to Phase 16.1),
        // which would add a 4th, legitimately-additive "starting soon"
        // notification the original assertion did not account for.
        let (today_items, today_total) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Planning), ..Default::default() }).unwrap();
        let today_reminders = today_items.iter().filter(|n| n.title == "Activité aujourd'hui").count();
        assert_eq!(today_reminders, 3, "each activity gets its own individual 'today' reminder, never one combined notification");
        assert!(today_total >= 3);
    }

    // --- Attendance anomaly alerts (Phase 15.2) ---

    use crate::models::attendance::{AttendanceMethod, AttendanceStatus};
    use crate::repositories::attendance_repository::{self, NewAttendanceRecord};

    fn create_test_attendance_record(conn: &Connection, child_id: i64, date: &str, status: AttendanceStatus) -> i64 {
        attendance_repository::create_attendance_record(
            conn,
            &NewAttendanceRecord { child_id, class_id: None, date: date.to_string(), status, method: AttendanceMethod::Manual, check_in_time: None, notes: None },
        )
        .unwrap()
        .id
    }

    /// Deterministic date derivation (`CLAUDE.md` rule 93): always
    /// asks SQLite's own clock, never a hardcoded literal.
    fn days_ago(conn: &Connection, days: i64) -> String {
        conn.query_row(&format!("SELECT date('now', '-{days} days')"), [], |row| row.get(0)).unwrap()
    }

    fn attendance_notifications(conn: &Connection) -> Vec<Notification> {
        notification_repository::list_notifications(
            conn,
            &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Attendance), ..Default::default() },
        )
        .unwrap()
        .0
    }

    #[test]
    fn refresh_generates_a_frequent_absence_alert() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        let absence_alert = items.iter().find(|n| n.title == "Absences fréquentes").expect("a frequent-absence alert must be generated");
        assert_eq!(absence_alert.severity, NotificationSeverity::Warning);
        assert_eq!(absence_alert.message, "Cet enfant a été absent 3 fois au cours des 7 derniers jours.");
    }

    #[test]
    fn two_absences_trigger_only_the_lower_unexcused_threshold_not_the_frequent_absence_alert() {
        // 2 ABSENT rows meet ATTENDANCE_UNEXCUSED_THRESHOLD (2) but not
        // ATTENDANCE_ABSENCE_THRESHOLD (3) — the two rules are
        // independent even though they read the same underlying count.
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..2 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        assert!(items.iter().any(|n| n.title == "Absences non justifiées répétées"), "2 unexcused absences must meet the lower threshold");
        assert!(!items.iter().any(|n| n.title == "Absences fréquentes"), "2 absences must not meet the higher frequent-absence threshold of 3");
    }

    #[test]
    fn absences_outside_the_lookback_window_are_ignored() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 0), AttendanceStatus::Absent);
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 30), AttendanceStatus::Absent);
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 31), AttendanceStatus::Absent);

        refresh_notifications(&conn).unwrap();

        assert!(attendance_notifications(&conn).is_empty(), "only 1 of the 3 absences falls inside the 7-day window — no alert should fire");
    }

    #[test]
    fn refresh_generates_a_frequent_lateness_alert() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Late);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        let late_alert = items.iter().find(|n| n.title == "Retards fréquents").expect("a frequent-lateness alert must be generated");
        assert_eq!(late_alert.severity, NotificationSeverity::Warning);
        assert_eq!(late_alert.message, "Cet enfant a été en retard 3 fois au cours des 30 derniers jours.");
    }

    #[test]
    fn fewer_than_the_lateness_threshold_creates_no_alert() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..2 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Late);
        }

        refresh_notifications(&conn).unwrap();

        assert!(attendance_notifications(&conn).is_empty(), "only 2 latenesses must not meet the threshold of 3");
    }

    #[test]
    fn lateness_outside_the_30_day_lookback_window_is_ignored() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 0), AttendanceStatus::Late);
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 1), AttendanceStatus::Late);
        create_test_attendance_record(&conn, child_id, &days_ago(&conn, 35), AttendanceStatus::Late);

        refresh_notifications(&conn).unwrap();

        assert!(attendance_notifications(&conn).is_empty(), "only 2 of the 3 latenesses fall inside the 30-day window — no alert should fire");
    }

    #[test]
    fn excused_records_never_count_toward_either_absence_rule() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Excused);
        }

        refresh_notifications(&conn).unwrap();

        assert!(attendance_notifications(&conn).is_empty(), "EXCUSED is a justified absence and must never be treated as unexcused");
    }

    #[test]
    fn repeated_refresh_never_duplicates_an_attendance_alert() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent);
        }

        let first = refresh_notifications(&conn).unwrap();
        let second = refresh_notifications(&conn).unwrap();

        assert_eq!(second.created, 0, "a second refresh must never recreate an already-active attendance alert");
        assert!(first.created > 0);
    }

    #[test]
    fn different_anomaly_types_for_the_same_child_remain_distinct() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            create_test_attendance_record(&conn, child_id, &days_ago(&conn, day), AttendanceStatus::Absent);
        }
        for day in 3..6 {
            create_test_attendance_record(&conn, child_id, &days_ago(&conn, day), AttendanceStatus::Late);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        assert!(items.iter().any(|n| n.title == "Absences fréquentes"));
        assert!(items.iter().any(|n| n.title == "Absences non justifiées répétées"));
        assert!(items.iter().any(|n| n.title == "Retards fréquents"));
        assert_eq!(items.len(), 3, "the same child can carry 3 distinct, independently-keyed attendance alerts at once");
    }

    #[test]
    fn different_children_receive_separate_attendance_alerts() {
        let mut conn = setup_db();
        let first_child = create_test_child(&mut conn, "Doe");
        let second_child = create_test_child(&mut conn, "Kadi");
        for day in 0..3 {
            let date = days_ago(&conn, day);
            create_test_attendance_record(&conn, first_child, &date, AttendanceStatus::Absent);
            create_test_attendance_record(&conn, second_child, &date, AttendanceStatus::Absent);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        let flagged_children: std::collections::HashSet<Option<i64>> = items.iter().map(|n| n.entity_id).collect();
        assert!(flagged_children.contains(&Some(first_child)));
        assert!(flagged_children.contains(&Some(second_child)));
    }

    #[test]
    fn stale_frequent_absence_alert_auto_dismisses_once_below_threshold() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let mut record_ids = Vec::new();
        for day in 0..3 {
            let date = days_ago(&conn, day);
            record_ids.push(create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent));
        }

        let first = refresh_notifications(&conn).unwrap();
        assert!(attendance_notifications(&conn).iter().any(|n| n.title == "Absences fréquentes"));

        // Simulates the rolling window emptying out (e.g. a correction to
        // a mis-entered absence) by removing 2 of the 3 records directly
        // — `date`/`status` are immutable/non-deletable through the real
        // service API, so this is a deterministic test-only fixture
        // change, not a path production code can take.
        conn.execute("DELETE FROM attendance_records WHERE id IN (?1, ?2)", (record_ids[0], record_ids[1])).unwrap();

        let second = refresh_notifications(&conn).unwrap();

        assert!(first.created > 0);
        assert!(second.resolved > 0, "the alert must be dismissed once fewer than 3 absences remain in the window");
        assert!(!attendance_notifications(&conn).iter().any(|n| n.title == "Absences fréquentes"));
    }

    #[test]
    fn stale_frequent_lateness_alert_auto_dismisses_once_below_threshold() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let mut record_ids = Vec::new();
        for day in 0..3 {
            let date = days_ago(&conn, day);
            record_ids.push(create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Late));
        }

        refresh_notifications(&conn).unwrap();
        assert!(attendance_notifications(&conn).iter().any(|n| n.title == "Retards fréquents"));

        conn.execute("DELETE FROM attendance_records WHERE id IN (?1, ?2)", (record_ids[0], record_ids[1])).unwrap();
        let second = refresh_notifications(&conn).unwrap();

        assert!(second.resolved > 0, "the lateness alert must be dismissed once fewer than 3 latenesses remain in the window");
        assert!(!attendance_notifications(&conn).iter().any(|n| n.title == "Retards fréquents"));
    }

    #[test]
    fn stale_unexcused_absence_alert_auto_dismisses_once_below_threshold() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        let mut record_ids = Vec::new();
        for day in 0..2 {
            let date = days_ago(&conn, day);
            record_ids.push(create_test_attendance_record(&conn, child_id, &date, AttendanceStatus::Absent));
        }

        refresh_notifications(&conn).unwrap();
        assert!(attendance_notifications(&conn).iter().any(|n| n.title == "Absences non justifiées répétées"));

        conn.execute("DELETE FROM attendance_records WHERE id = ?1", [record_ids[0]]).unwrap();
        let second = refresh_notifications(&conn).unwrap();

        assert!(second.resolved > 0, "the unexcused-absence alert must be dismissed once fewer than 2 unexcused absences remain in the window");
        assert!(!attendance_notifications(&conn).iter().any(|n| n.title == "Absences non justifiées répétées"));
    }

    #[test]
    fn attendance_type_filter_returns_attendance_anomaly_alerts() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            create_test_attendance_record(&conn, child_id, &days_ago(&conn, day), AttendanceStatus::Absent);
        }

        refresh_notifications(&conn).unwrap();

        let (attendance_items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Attendance), ..Default::default() }).unwrap();
        let (subscription_items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, notification_type: Some(NotificationType::Subscription), ..Default::default() }).unwrap();

        assert!(!attendance_items.is_empty());
        assert!(subscription_items.is_empty());
    }

    #[test]
    fn attendance_anomaly_alerts_use_the_child_entity_for_click_through() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            create_test_attendance_record(&conn, child_id, &days_ago(&conn, day), AttendanceStatus::Absent);
        }

        refresh_notifications(&conn).unwrap();

        let items = attendance_notifications(&conn);
        assert!(!items.is_empty());
        for item in &items {
            assert_eq!(item.entity_type, Some(NotificationEntityType::Child));
            assert_eq!(item.entity_id, Some(child_id));
        }
    }

    #[test]
    fn refresh_still_generates_subscription_payment_and_planning_alerts_alongside_attendance_anomalies() {
        let mut conn = setup_db();
        let plan_id = create_test_plan(&conn, 10000.0);
        let subscribing_child = create_test_child(&mut conn, "Doe");
        let soon_end_date: String = conn.query_row("SELECT date('now', '+3 days')", [], |row| row.get(0)).unwrap();
        create_subscription(&conn, subscribing_child, plan_id, "2026-01-01", &soon_end_date, Some(10000.0));

        let employee_id = create_test_employee_for_planning(&conn, "Kadi");
        let class_id = create_test_class_for_planning(&conn, employee_id);
        create_test_schedule_entry(&conn, class_id, employee_id, &today(&conn), "09:00", "10:00");

        let attendance_child = create_test_child(&mut conn, "Benali");
        for day in 0..3 {
            create_test_attendance_record(&conn, attendance_child, &days_ago(&conn, day), AttendanceStatus::Absent);
        }

        let result = refresh_notifications(&conn).unwrap();

        assert!(result.created >= 4, "subscription-expiring + payment-overdue + planning-today + at least one attendance alert must all fire together");
        let (items, _) = notification_repository::list_notifications(&conn, &NotificationListFilter { page: 1, page_size: 25, include_dismissed: true, ..Default::default() }).unwrap();
        for notification_type in [NotificationType::Subscription, NotificationType::Payment, NotificationType::Planning, NotificationType::Attendance] {
            assert!(items.iter().any(|n| n.notification_type == notification_type), "{notification_type:?} alerts must be unaffected by the new attendance producers");
        }
    }

    #[test]
    fn attendance_records_are_never_mutated_by_refresh() {
        let mut conn = setup_db();
        let child_id = create_test_child(&mut conn, "Doe");
        for day in 0..3 {
            create_test_attendance_record(&conn, child_id, &days_ago(&conn, day), AttendanceStatus::Absent);
        }
        let before: Vec<(String, String)> = {
            let mut statement = conn.prepare("SELECT date, status FROM attendance_records ORDER BY id").unwrap();
            statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
        };

        refresh_notifications(&conn).unwrap();

        let after: Vec<(String, String)> = {
            let mut statement = conn.prepare("SELECT date, status FROM attendance_records ORDER BY id").unwrap();
            statement.query_map([], |row| Ok((row.get(0)?, row.get(1)?))).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap()
        };
        assert_eq!(before, after, "refresh_notifications must never write to attendance_records");
    }

    #[test]
    fn empty_attendance_dataset_creates_no_attendance_alerts() {
        let conn = setup_db();

        let result = refresh_notifications(&conn).unwrap();

        assert_eq!(result.created, 0);
        assert_eq!(result.resolved, 0);
        assert!(attendance_notifications(&conn).is_empty());
    }

    // --- Notifications permission-based content filtering (Phase 16.1) ---

    use crate::repositories::user_permission_repository;
    use crate::repositories::user_repository::{self, NewUser};

    fn create_assistant_with_permissions(conn: &Connection, permissions: &[crate::models::permission::ModulePermission]) -> CurrentUser {
        let user = user_repository::create_user(conn, &NewUser { full_name: "Sara".to_string(), username: "assistant1".to_string(), password_hash: "hash".to_string(), role: UserRole::Assistant }).unwrap();
        user_permission_repository::replace_permissions_for_user(conn, user.id, permissions).unwrap();
        CurrentUser { id: user.id, role: UserRole::Assistant }
    }

    fn admin_current_user(conn: &Connection) -> CurrentUser {
        let user = user_repository::create_user(conn, &NewUser { full_name: "Admin".to_string(), username: "admin1".to_string(), password_hash: "hash".to_string(), role: UserRole::Admin }).unwrap();
        CurrentUser { id: user.id, role: UserRole::Admin }
    }

    /// Creates a subscription that is simultaneously near-expiry
    /// (triggers a SUBSCRIPTION-type alert) and unpaid (triggers a
    /// PAYMENT-type alert) in one `refresh_notifications` call — the
    /// fixture these permission-filtering tests need both alert types
    /// present at once to tell them apart.
    fn create_subscription_and_payment_alert_fixture(conn: &mut Connection) {
        let plan_id = create_test_plan(conn, 10000.0);
        let child_id = create_test_child(conn, "Doe");
        let near_end_date: String = conn.query_row("SELECT date('now', '+3 days')", [], |row| row.get(0)).unwrap();
        // `create_subscription`'s `amount_paid` parameter is actually
        // "the final contracted price" (a pre-Phase-10.7 naming
        // holdover — see `create_child_subscription`'s own doc
        // comment): passing `Some(10000.0)` here sets
        // `remaining_amount = 10000.0` and `payment_status = 'UNPAID'`
        // (nothing has actually been paid), which is what makes
        // `find_subscriptions_with_outstanding_payment` match. `None`
        // would leave both `NULL`, matching nothing.
        create_subscription(conn, child_id, plan_id, "2026-01-01", &near_end_date, Some(10000.0));
    }

    #[test]
    fn admin_sees_every_notification_type_unfiltered() {
        let mut conn = setup_db();
        create_subscription_and_payment_alert_fixture(&mut conn);
        refresh_notifications(&conn).unwrap();
        let admin = admin_current_user(&conn);

        let result = list_notifications(&conn, &admin, ListNotificationsInput::default()).unwrap();

        assert!(!result.items.is_empty(), "an Admin must see every generated notification regardless of type");
    }

    #[test]
    fn assistant_without_finance_view_never_sees_payment_notifications() {
        let mut conn = setup_db();
        create_subscription_and_payment_alert_fixture(&mut conn);
        refresh_notifications(&conn).unwrap();

        let assistant = create_assistant_with_permissions(&conn, &[crate::models::permission::ModulePermission { module: Module::Subscriptions, can_view: true, can_manage: false }]);

        let result = list_notifications(&conn, &assistant, ListNotificationsInput::default()).unwrap();

        assert!(!result.items.iter().any(|n| n.notification_type == NotificationType::Payment), "PAYMENT notifications are Finance-sensitive and must never reach an Assistant without Finance VIEW");
        assert!(result.items.iter().any(|n| n.notification_type == NotificationType::Subscription), "SUBSCRIPTION notifications must still be visible with Subscriptions VIEW granted");
    }

    #[test]
    fn assistant_with_finance_view_sees_payment_notifications() {
        let mut conn = setup_db();
        create_subscription_and_payment_alert_fixture(&mut conn);
        refresh_notifications(&conn).unwrap();

        let assistant = create_assistant_with_permissions(&conn, &[crate::models::permission::ModulePermission { module: Module::Finance, can_view: true, can_manage: false }]);

        let result = list_notifications(&conn, &assistant, ListNotificationsInput::default()).unwrap();

        assert!(result.items.iter().any(|n| n.notification_type == NotificationType::Payment));
    }

    #[test]
    fn unread_count_excludes_the_same_restricted_types_as_the_list() {
        let mut conn = setup_db();
        create_subscription_and_payment_alert_fixture(&mut conn);
        refresh_notifications(&conn).unwrap();

        let assistant = create_assistant_with_permissions(&conn, &[]);
        let admin = admin_current_user(&conn);

        let assistant_count = get_unread_notification_count(&conn, &assistant).unwrap();
        let admin_count = get_unread_notification_count(&conn, &admin).unwrap();

        assert_eq!(assistant_count, 0, "an Assistant with no relevant module permissions must see a zero badge count, never a hint that restricted alerts exist");
        assert!(admin_count > 0);
    }

    #[test]
    fn assistant_without_attendance_or_planning_view_does_not_see_those_notification_types() {
        let conn = setup_db();
        let assistant = create_assistant_with_permissions(&conn, &[crate::models::permission::ModulePermission { module: Module::Attendance, can_view: false, can_manage: false }]);

        let excluded = excluded_notification_types_for(&conn, &assistant).unwrap();

        assert!(excluded.contains(&NotificationType::Attendance));
        assert!(excluded.contains(&NotificationType::Planning));
    }
}
