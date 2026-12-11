//! Domain model for the In-App Notifications Foundation (Phase 14.1)
//! — mirrors the `notifications` table (migration 0015) 1:1. See that
//! migration's own doc comment for the full reasoning behind the
//! `unique_key` idempotency mechanism and the separate `is_read`/
//! `dismissed_at` states.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::Serialize;

/// A closed, five-value set (rule: "do not use arbitrary free-text
/// type names" — this phase's own explicit instruction). `Attendance`/
/// `Planning` are included so the enum/`CHECK` constraint never needs
/// a future migration just to add a type that was always a known
/// category — only a future *producer* for them is new work, not a
/// schema change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum NotificationType {
    Subscription,
    Payment,
    Attendance,
    Planning,
    System,
}

impl NotificationType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            NotificationType::Subscription => "SUBSCRIPTION",
            NotificationType::Payment => "PAYMENT",
            NotificationType::Attendance => "ATTENDANCE",
            NotificationType::Planning => "PLANNING",
            NotificationType::System => "SYSTEM",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "SUBSCRIPTION" => Ok(NotificationType::Subscription),
            "PAYMENT" => Ok(NotificationType::Payment),
            "ATTENDANCE" => Ok(NotificationType::Attendance),
            "PLANNING" => Ok(NotificationType::Planning),
            "SYSTEM" => Ok(NotificationType::System),
            other => Err(format!("invalid notification_type '{other}': expected SUBSCRIPTION, PAYMENT, ATTENDANCE, PLANNING or SYSTEM")),
        }
    }
}

impl ToSql for NotificationType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for NotificationType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        NotificationType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// A small, stable 3-value severity set — this phase's own explicit
/// "do not overcomplicate severity" instruction.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum NotificationSeverity {
    Info,
    Warning,
    Critical,
}

impl NotificationSeverity {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            NotificationSeverity::Info => "INFO",
            NotificationSeverity::Warning => "WARNING",
            NotificationSeverity::Critical => "CRITICAL",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "INFO" => Ok(NotificationSeverity::Info),
            "WARNING" => Ok(NotificationSeverity::Warning),
            "CRITICAL" => Ok(NotificationSeverity::Critical),
            other => Err(format!("invalid severity '{other}': expected INFO, WARNING or CRITICAL")),
        }
    }
}

impl ToSql for NotificationSeverity {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for NotificationSeverity {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        NotificationSeverity::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// What `entity_id` refers to, when present — a closed, deliberately
/// narrow set (see migration 0015's own doc comment on why this isn't
/// speculatively widened ahead of a real future producer's need).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum NotificationEntityType {
    Child,
}

impl NotificationEntityType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            NotificationEntityType::Child => "CHILD",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CHILD" => Ok(NotificationEntityType::Child),
            other => Err(format!("invalid entity_type '{other}': expected CHILD")),
        }
    }
}

impl ToSql for NotificationEntityType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for NotificationEntityType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        NotificationEntityType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct Notification {
    pub id: i64,
    pub notification_type: NotificationType,
    pub severity: NotificationSeverity,
    pub title: String,
    pub message: String,
    /// `entity_type`/`entity_id` together identify a safe
    /// click-through navigation target — always `CHILD`/`children.id`
    /// for every Phase 14.1 producer (see `notification_service.rs`),
    /// both `None` when no safe navigation target exists for a given
    /// notification.
    pub entity_type: Option<NotificationEntityType>,
    pub entity_id: Option<i64>,
    /// The idempotency key — e.g. `"subscription_expiring:42"`. Never
    /// shown in the UI; only ever compared by the generator and
    /// enforced unique by the database.
    pub unique_key: String,
    pub is_read: bool,
    pub created_at: String,
    pub read_at: Option<String>,
    pub dismissed_at: Option<String>,
}
