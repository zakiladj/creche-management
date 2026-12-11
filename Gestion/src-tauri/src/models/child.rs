use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `children` table.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct Child {
    pub id: i64,
    pub registration_number: String,
    pub first_name: String,
    pub last_name: String,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub date_of_birth: String,
    pub gender: Gender,
    pub place_of_birth: Option<String>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub enrollment_date: String,
    /// Free-text legacy field, superseded by `class_id` (Phase 10.3) for
    /// any child assigned to a real `Class` — kept, unmigrated, for any
    /// child not yet assigned one; converting existing values into real
    /// `class_id` references is a data decision this phase does not
    /// make unilaterally.
    pub group_name: Option<String>,
    pub status: ChildStatus,
    pub photo_path: Option<String>,
    pub notes: Option<String>,
    pub primary_phone: Option<String>,
    /// Sensitive: never logged, never shown in list tables/dashboard cards.
    pub allergies: Option<String>,
    /// Sensitive: never logged, never shown in list tables/dashboard cards.
    pub medical_notes: Option<String>,
    /// Path *relative* to the app-local data directory (never absolute,
    /// never exposed as such to the UI) — see `certificate_service.rs`.
    pub medical_certificate_path: Option<String>,
    /// The original file name only (e.g. "certificat-medical.pdf"), safe to
    /// display — the storage path itself never is.
    pub medical_certificate_name: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
    /// The `Class` this child currently belongs to, if any (Phase
    /// 10.3) — `NULL` is a normal, expected state ("Aucune classe
    /// affectée"), not an error. A child belongs to at most one class
    /// at a time; see migration 0008 for why this is a plain nullable
    /// foreign key rather than a join table.
    pub class_id: Option<i64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum Gender {
    Male,
    Female,
}

impl Gender {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            Gender::Male => "MALE",
            Gender::Female => "FEMALE",
        }
    }

    /// Parses a raw (frontend-supplied) string into a `Gender`, for use in
    /// service-layer validation where a clean error message is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "MALE" => Ok(Gender::Male),
            "FEMALE" => Ok(Gender::Female),
            other => Err(format!(
                "invalid gender '{other}': expected MALE or FEMALE"
            )),
        }
    }
}

impl ToSql for Gender {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for Gender {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        Gender::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum ChildStatus {
    Active,
    Inactive,
    Archived,
}

impl ChildStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            ChildStatus::Active => "ACTIVE",
            ChildStatus::Inactive => "INACTIVE",
            ChildStatus::Archived => "ARCHIVED",
        }
    }

    /// Parses a raw (frontend-supplied) string into a `ChildStatus`, for use
    /// in service-layer validation where a clean error message is needed.
    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ACTIVE" => Ok(ChildStatus::Active),
            "INACTIVE" => Ok(ChildStatus::Inactive),
            "ARCHIVED" => Ok(ChildStatus::Archived),
            other => Err(format!(
                "invalid status '{other}': expected ACTIVE, INACTIVE or ARCHIVED"
            )),
        }
    }
}

impl ToSql for ChildStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for ChildStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        ChildStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}
