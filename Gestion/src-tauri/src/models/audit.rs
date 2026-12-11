//! Domain model for the Audit Log & User Activity Tracking foundation
//! (Phase 16.2) — mirrors the `audit_logs` table (migration 0017) 1:1.
//! Append-only by convention: there is no `update`/`delete` function
//! anywhere in `audit_repository.rs`, and none should ever be added.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::Serialize;

/// A closed, 23-value set — deliberately a mix of generic
/// (`Create`/`Update`/`Delete`/`Activate`/`Deactivate`, reused across
/// Children/Parents/Employees/Classes/Subscription Plans, where the
/// `module` column already disambiguates which entity changed) and
/// specific (`SubscriptionRenewed`, `AttendanceCheckIn`, ...) values,
/// where the generic pair would lose a distinction worth keeping.
/// Never add a near-duplicate variant for a module that already fits
/// the generic set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum AuditAction {
    Create,
    Update,
    Delete,
    Activate,
    Deactivate,
    PaymentRegistered,
    SubscriptionCreated,
    SubscriptionRenewed,
    SubscriptionUpdated,
    AttendanceCreated,
    AttendanceUpdated,
    AttendanceCheckIn,
    AttendanceCheckOut,
    PlanningCreated,
    PlanningUpdated,
    PlanningDeleted,
    UserCreated,
    UserUpdated,
    UserActivated,
    UserDeactivated,
    PermissionsUpdated,
    PasswordReset,
    SettingsUpdated,
}

impl AuditAction {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            AuditAction::Create => "CREATE",
            AuditAction::Update => "UPDATE",
            AuditAction::Delete => "DELETE",
            AuditAction::Activate => "ACTIVATE",
            AuditAction::Deactivate => "DEACTIVATE",
            AuditAction::PaymentRegistered => "PAYMENT_REGISTERED",
            AuditAction::SubscriptionCreated => "SUBSCRIPTION_CREATED",
            AuditAction::SubscriptionRenewed => "SUBSCRIPTION_RENEWED",
            AuditAction::SubscriptionUpdated => "SUBSCRIPTION_UPDATED",
            AuditAction::AttendanceCreated => "ATTENDANCE_CREATED",
            AuditAction::AttendanceUpdated => "ATTENDANCE_UPDATED",
            AuditAction::AttendanceCheckIn => "ATTENDANCE_CHECK_IN",
            AuditAction::AttendanceCheckOut => "ATTENDANCE_CHECK_OUT",
            AuditAction::PlanningCreated => "PLANNING_CREATED",
            AuditAction::PlanningUpdated => "PLANNING_UPDATED",
            AuditAction::PlanningDeleted => "PLANNING_DELETED",
            AuditAction::UserCreated => "USER_CREATED",
            AuditAction::UserUpdated => "USER_UPDATED",
            AuditAction::UserActivated => "USER_ACTIVATED",
            AuditAction::UserDeactivated => "USER_DEACTIVATED",
            AuditAction::PermissionsUpdated => "PERMISSIONS_UPDATED",
            AuditAction::PasswordReset => "PASSWORD_RESET",
            AuditAction::SettingsUpdated => "SETTINGS_UPDATED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CREATE" => Ok(AuditAction::Create),
            "UPDATE" => Ok(AuditAction::Update),
            "DELETE" => Ok(AuditAction::Delete),
            "ACTIVATE" => Ok(AuditAction::Activate),
            "DEACTIVATE" => Ok(AuditAction::Deactivate),
            "PAYMENT_REGISTERED" => Ok(AuditAction::PaymentRegistered),
            "SUBSCRIPTION_CREATED" => Ok(AuditAction::SubscriptionCreated),
            "SUBSCRIPTION_RENEWED" => Ok(AuditAction::SubscriptionRenewed),
            "SUBSCRIPTION_UPDATED" => Ok(AuditAction::SubscriptionUpdated),
            "ATTENDANCE_CREATED" => Ok(AuditAction::AttendanceCreated),
            "ATTENDANCE_UPDATED" => Ok(AuditAction::AttendanceUpdated),
            "ATTENDANCE_CHECK_IN" => Ok(AuditAction::AttendanceCheckIn),
            "ATTENDANCE_CHECK_OUT" => Ok(AuditAction::AttendanceCheckOut),
            "PLANNING_CREATED" => Ok(AuditAction::PlanningCreated),
            "PLANNING_UPDATED" => Ok(AuditAction::PlanningUpdated),
            "PLANNING_DELETED" => Ok(AuditAction::PlanningDeleted),
            "USER_CREATED" => Ok(AuditAction::UserCreated),
            "USER_UPDATED" => Ok(AuditAction::UserUpdated),
            "USER_ACTIVATED" => Ok(AuditAction::UserActivated),
            "USER_DEACTIVATED" => Ok(AuditAction::UserDeactivated),
            "PERMISSIONS_UPDATED" => Ok(AuditAction::PermissionsUpdated),
            "PASSWORD_RESET" => Ok(AuditAction::PasswordReset),
            "SETTINGS_UPDATED" => Ok(AuditAction::SettingsUpdated),
            other => Err(format!("invalid audit action '{other}'")),
        }
    }
}

impl ToSql for AuditAction {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for AuditAction {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        AuditAction::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// A closed, 10-value set — deliberately smaller than, and distinct
/// from, `models::permission::Module` (the customizable-access
/// matrix): `REPORTS`/`NOTIFICATIONS` have no mutating operation this
/// phase audits, so they are absent here even though they exist as
/// permission modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum AuditModule {
    Children,
    Parents,
    Employees,
    Classes,
    Subscriptions,
    Attendance,
    Finance,
    Planning,
    Users,
    Settings,
}

impl AuditModule {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            AuditModule::Children => "CHILDREN",
            AuditModule::Parents => "PARENTS",
            AuditModule::Employees => "EMPLOYEES",
            AuditModule::Classes => "CLASSES",
            AuditModule::Subscriptions => "SUBSCRIPTIONS",
            AuditModule::Attendance => "ATTENDANCE",
            AuditModule::Finance => "FINANCE",
            AuditModule::Planning => "PLANNING",
            AuditModule::Users => "USERS",
            AuditModule::Settings => "SETTINGS",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "CHILDREN" => Ok(AuditModule::Children),
            "PARENTS" => Ok(AuditModule::Parents),
            "EMPLOYEES" => Ok(AuditModule::Employees),
            "CLASSES" => Ok(AuditModule::Classes),
            "SUBSCRIPTIONS" => Ok(AuditModule::Subscriptions),
            "ATTENDANCE" => Ok(AuditModule::Attendance),
            "FINANCE" => Ok(AuditModule::Finance),
            "PLANNING" => Ok(AuditModule::Planning),
            "USERS" => Ok(AuditModule::Users),
            "SETTINGS" => Ok(AuditModule::Settings),
            other => Err(format!("invalid audit module '{other}'")),
        }
    }
}

impl ToSql for AuditModule {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for AuditModule {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        AuditModule::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

#[derive(Debug, Clone, Serialize)]
pub(crate) struct AuditLog {
    pub id: i64,
    pub user_id: i64,
    pub username_snapshot: String,
    pub full_name_snapshot: String,
    pub action: AuditAction,
    pub module: AuditModule,
    pub entity_type: Option<String>,
    pub entity_id: Option<i64>,
    pub entity_label: Option<String>,
    pub details: Option<String>,
    pub created_at: String,
}
