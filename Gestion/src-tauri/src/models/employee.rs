use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `employees` table (see migrations 0005
/// and 0006 — the profile/HR fields added in the latter, Phase 10.1.1).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Employee {
    pub id: i64,
    pub first_name: String,
    pub last_name: String,
    pub phone: String,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub address: Option<String>,
    pub employee_type: EmployeeType,
    pub status: EmployeeStatus,
    /// Absolute path, matching `children.photo_path`'s own convention
    /// (rule 33/57/67) — never a SQLite BLOB.
    pub photo_path: Option<String>,
    /// Optional badge/timeclock identifier, unique when present
    /// (`idx_employees_barcode_code`, migration 0006).
    pub barcode_code: Option<String>,
    pub salary: Option<f64>,
    /// Free-text seniority/grade level — deliberately not a closed enum
    /// (no fixed set was specified, unlike `employee_type`/`status`).
    pub level: Option<String>,
    /// Path *relative* to the app-local data directory (never absolute,
    /// never exposed as such to the UI) — see `employee_document_service.rs`,
    /// mirroring `Child::medical_certificate_path` (rule 68).
    pub identity_document_path: Option<String>,
    /// The original file name only, safe to display — the storage path itself never is.
    pub identity_document_name: Option<String>,
    pub diploma_path: Option<String>,
    pub diploma_name: Option<String>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub hire_date: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// A closed, bounded set — unlike `child_parents.relation`/
/// `parent_documents.document_type` (deliberately left open `TEXT`,
/// since those were only ever given as examples), this business
/// requirement named an exact list, so `EmployeeType` follows the same
/// shape `Gender`/`ChildStatus` already use in `models/child.rs`: a
/// proper Rust enum with `ToSql`/`FromSql`, backed by a matching `CHECK`
/// constraint at the database level (migration 0005). `Other` is the
/// deliberate catch-all this requirement named explicitly, so a future
/// employee role that doesn't fit one of the first five variants is
/// never a hard blocker; a genuinely new named role (e.g. "Nurse")
/// still needs a new migration to extend the `CHECK` constraint, the
/// same tradeoff already accepted for `ChildStatus`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum EmployeeType {
    Teacher,
    Reception,
    Aide,
    Cleaning,
    Director,
    Other,
}

impl EmployeeType {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            EmployeeType::Teacher => "TEACHER",
            EmployeeType::Reception => "RECEPTION",
            EmployeeType::Aide => "AIDE",
            EmployeeType::Cleaning => "CLEANING",
            EmployeeType::Director => "DIRECTOR",
            EmployeeType::Other => "OTHER",
        }
    }

    /// Parses a raw (frontend-supplied) string into an `EmployeeType`,
    /// for use in service-layer validation where a clean error message
    /// is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "TEACHER" => Ok(EmployeeType::Teacher),
            "RECEPTION" => Ok(EmployeeType::Reception),
            "AIDE" => Ok(EmployeeType::Aide),
            "CLEANING" => Ok(EmployeeType::Cleaning),
            "DIRECTOR" => Ok(EmployeeType::Director),
            "OTHER" => Ok(EmployeeType::Other),
            other => Err(format!(
                "invalid employee_type '{other}': expected TEACHER, RECEPTION, AIDE, CLEANING, DIRECTOR or OTHER"
            )),
        }
    }
}

impl ToSql for EmployeeType {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for EmployeeType {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        EmployeeType::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// An employee's lifecycle status (Phase 10.1.1) — mirrors
/// `ChildStatus`'s shape, but with only the two variants this business
/// requirement named. An employee is never hard-deleted to represent
/// "no longer active": `status = INACTIVE` is the only supported way
/// to do that, and the row (and every file attached to it) remains in
/// the database exactly like an `INACTIVE`/`ARCHIVED` child would.
/// `delete_employee`/`delete_employee_command` still exist (Phase
/// 10.1) as a genuine hard delete, but nothing in this phase's UI
/// calls them for "removing" an employee — that path is reserved for
/// a true data-entry mistake, not a lifecycle transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum EmployeeStatus {
    Active,
    Inactive,
}

impl EmployeeStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            EmployeeStatus::Active => "ACTIVE",
            EmployeeStatus::Inactive => "INACTIVE",
        }
    }

    /// Parses a raw (frontend-supplied) string into an `EmployeeStatus`,
    /// for use in service-layer validation where a clean error message
    /// is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ACTIVE" => Ok(EmployeeStatus::Active),
            "INACTIVE" => Ok(EmployeeStatus::Inactive),
            other => Err(format!("invalid status '{other}': expected ACTIVE or INACTIVE")),
        }
    }
}

impl ToSql for EmployeeStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for EmployeeStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        EmployeeStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}
