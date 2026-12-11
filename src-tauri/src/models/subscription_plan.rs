use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `subscription_plans` table (migration
/// 0009, Phase 10.4). A reusable template (e.g. "Abonnement Mensuel
/// Standard") — never a specific child's subscription; see
/// `ChildSubscription` for that.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct SubscriptionPlan {
    pub id: i64,
    pub title: String,
    pub subscription_type: SubscriptionType,
    pub duration_days: i64,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub description: Option<String>,
    pub status: SubscriptionPlanStatus,
    /// Whether this plan represents a half-day or full-day attendance
    /// schedule (Phase 11.1) — read by the Attendance module to
    /// resolve a barcode scan's checkout threshold. A distinct concept
    /// from `subscription_type` above (the billing period); neither
    /// field was repurposed to mean the other.
    pub day_type: DayType,
    /// No user/auth system exists yet — always `NULL` today, same
    /// convention as `classes.created_by`.
    pub created_by: Option<String>,
    /// No user/auth system exists yet — always `NULL` today, same
    /// convention as `classes.updated_by`.
    pub updated_by: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// A closed, bounded set — the business requirement that introduced
/// this table named an exact list (Mensuel/Trimestriel/Semestriel/
/// Annuel/Autre) *including* an explicit "Autre" catch-all, the same
/// signal that made `EmployeeType` a real enum+`CHECK` column rather
/// than free `TEXT` (unlike `classes.level`, only ever given as
/// *examples*, with no catch-all named). `Other` is the deliberate
/// catch-all this requirement named explicitly, so a genuinely new
/// named type still needs a new migration to extend the `CHECK`
/// constraint — the same tradeoff already accepted for `EmployeeType`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum SubscriptionType {
    Monthly,
    Quarterly,
    Biannual,
    Annual,
    Other,
}

impl SubscriptionType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            SubscriptionType::Monthly => "MONTHLY",
            SubscriptionType::Quarterly => "QUARTERLY",
            SubscriptionType::Biannual => "BIANNUAL",
            SubscriptionType::Annual => "ANNUAL",
            SubscriptionType::Other => "OTHER",
        }
    }

    /// Parses a raw (frontend-supplied) string into a `SubscriptionType`,
    /// for use in service-layer validation where a clean error message
    /// is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "MONTHLY" => Ok(SubscriptionType::Monthly),
            "QUARTERLY" => Ok(SubscriptionType::Quarterly),
            "BIANNUAL" => Ok(SubscriptionType::Biannual),
            "ANNUAL" => Ok(SubscriptionType::Annual),
            "OTHER" => Ok(SubscriptionType::Other),
            other => Err(format!(
                "invalid subscription_type '{other}': expected MONTHLY, QUARTERLY, BIANNUAL, ANNUAL or OTHER"
            )),
        }
    }
}

impl ToSql for SubscriptionType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for SubscriptionType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        SubscriptionType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// Whether a plan is currently offered to new children. Mirrors
/// `EmployeeStatus`'s shape and reasoning exactly: a plan is never
/// hard-deleted to represent "no longer offered" — `status =
/// INACTIVE` is the supported way to retire it while the historical
/// `child_subscriptions` rows that reference it stay intact.
/// `delete_subscription_plan` still exists as a genuine hard delete
/// (this phase's own "Supprimer" UI action), but is blocked by the
/// database whenever any child has ever subscribed to that plan (see
/// migration 0009's own note on `child_subscriptions.subscription_id`'s
/// foreign key).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum SubscriptionPlanStatus {
    Active,
    Inactive,
}

impl SubscriptionPlanStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            SubscriptionPlanStatus::Active => "ACTIVE",
            SubscriptionPlanStatus::Inactive => "INACTIVE",
        }
    }

    /// Parses a raw (frontend-supplied) string into a
    /// `SubscriptionPlanStatus`, for use in service-layer validation
    /// where a clean error message is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ACTIVE" => Ok(SubscriptionPlanStatus::Active),
            "INACTIVE" => Ok(SubscriptionPlanStatus::Inactive),
            other => Err(format!("invalid status '{other}': expected ACTIVE or INACTIVE")),
        }
    }
}

impl ToSql for SubscriptionPlanStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for SubscriptionPlanStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        SubscriptionPlanStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// Whether a plan represents a half-day or full-day attendance
/// schedule (Phase 11.1, migration 0013) — a closed, two-value set
/// named explicitly by the business requirement that introduced it,
/// the same `CHECK`-backed Rust enum treatment already given
/// `AttendanceStatus`/`AttendanceMethod`. This value lives on the
/// plan, never duplicated onto `children` or `attendance_records`:
/// the active `ChildSubscription` for the attendance date is the one
/// source of truth, resolved fresh on every barcode scan (see
/// `attendance_service::resolve_day_type_for_attendance`) — a child
/// who changes plans over time has each past attendance day resolved
/// against whichever plan was actually active that day, never the
/// child's current one.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum DayType {
    HalfDay,
    FullDay,
}

impl DayType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            DayType::HalfDay => "HALF_DAY",
            DayType::FullDay => "FULL_DAY",
        }
    }

    /// Parses a raw (frontend-supplied) string into a `DayType`, for
    /// use in service-layer validation where a clean error message is
    /// needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "HALF_DAY" => Ok(DayType::HalfDay),
            "FULL_DAY" => Ok(DayType::FullDay),
            other => Err(format!("invalid day_type '{other}': expected HALF_DAY or FULL_DAY")),
        }
    }
}

impl ToSql for DayType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for DayType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        DayType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}
