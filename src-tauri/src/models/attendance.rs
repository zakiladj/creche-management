use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::{Deserialize, Serialize};

/// Domain model mirroring the `attendance_records` table (migration
/// 0012, Phase 11) — one child's attendance for one day, recorded
/// either manually or via a barcode scan. `class_id` is captured here,
/// not always re-derived from `children.class_id` at read time — a
/// child reassigned to a new class later must never have their past
/// attendance silently reattributed, the same "historically locked
/// in" reasoning `child_subscriptions.amount_paid` already established.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub(crate) struct AttendanceRecord {
    pub id: i64,
    pub child_id: i64,
    pub class_id: Option<i64>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub date: String,
    pub status: AttendanceStatus,
    pub method: AttendanceMethod,
    /// RFC3339 UTC timestamp — `None` for `ABSENT`/`EXCUSED` records,
    /// which have no check-in moment.
    pub check_in_time: Option<String>,
    /// RFC3339 UTC timestamp (Phase 11.1, migration 0013) — set only
    /// by a barcode checkout scan (`attendance_service::scan_child_barcode`);
    /// `None` until then, and always `None` for `ABSENT`/`EXCUSED`
    /// records (which have no check-in moment either). Lives on the
    /// *same* row as `check_in_time` — never a second attendance
    /// record for the same child/day.
    pub check_out_time: Option<String>,
    pub notes: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub created_by: Option<String>,
    /// No user/auth system exists yet — always `NULL` today.
    pub updated_by: Option<String>,
    /// RFC3339 UTC timestamp.
    pub created_at: String,
    /// RFC3339 UTC timestamp.
    pub updated_at: String,
}

/// A closed, bounded set — this phase's own spec named exactly these
/// four values, no catch-all. Same `CHECK`-backed Rust enum treatment
/// already given `TransactionType`/`PaymentMethod`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum AttendanceStatus {
    Present,
    Absent,
    Late,
    Excused,
}

impl AttendanceStatus {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            AttendanceStatus::Present => "PRESENT",
            AttendanceStatus::Absent => "ABSENT",
            AttendanceStatus::Late => "LATE",
            AttendanceStatus::Excused => "EXCUSED",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "PRESENT" => Ok(AttendanceStatus::Present),
            "ABSENT" => Ok(AttendanceStatus::Absent),
            "LATE" => Ok(AttendanceStatus::Late),
            "EXCUSED" => Ok(AttendanceStatus::Excused),
            other => Err(format!("invalid status '{other}': expected PRESENT, ABSENT, LATE or EXCUSED")),
        }
    }
}

impl ToSql for AttendanceStatus {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for AttendanceStatus {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        AttendanceStatus::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// How the record was created — a closed, two-value set (no catch-all
/// named).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum AttendanceMethod {
    Manual,
    Barcode,
}

impl AttendanceMethod {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            AttendanceMethod::Manual => "MANUAL",
            AttendanceMethod::Barcode => "BARCODE",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "MANUAL" => Ok(AttendanceMethod::Manual),
            "BARCODE" => Ok(AttendanceMethod::Barcode),
            other => Err(format!("invalid method '{other}': expected MANUAL or BARCODE")),
        }
    }
}

impl ToSql for AttendanceMethod {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for AttendanceMethod {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        AttendanceMethod::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// One *existing* attendance record, enriched with the child's/class's
/// display names — a read-only join projection (no dedicated table,
/// same "read-projection struct" precedent as `DashboardStats`/
/// `ChildSubscriptionOverviewRow`/`FinancialTransactionRow`). Backs
/// `list_attendance` (used both by the History page's own
/// filters/pagination and by the Manual Attendance page's "load
/// today's already-marked records for this class" fetch) and the
/// barcode scan's own confirmation payload — a scan is, once
/// resolved, exactly one row of this same shape. A child with **no**
/// record for a given date simply does not appear in a `list_attendance`
/// result at all (the same "only real rows, never a synthetic one"
/// rule `FinancialTransactionRow` already follows) — the Manual
/// Attendance page's own roster (children with *no* record yet, shown
/// as "non marqué") comes from a *separate* fetch (the frontend's own
/// `useClassRoster`, reusing the existing `list_children_by_class`
/// command directly) and is merged with this one client-side, never
/// confused with it here.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct ChildAttendanceRow {
    pub id: i64,
    pub child_id: i64,
    pub child_first_name: String,
    pub child_last_name: String,
    pub registration_number: String,
    /// Never rendered directly as an `<img src>` (rule 66) — present
    /// only so a future need has the raw value; the frontend resolves
    /// the actual preview through the existing child-scoped
    /// `get_child_photo_preview` command instead.
    pub child_photo_path: Option<String>,
    pub class_id: Option<i64>,
    pub class_name: Option<String>,
    /// ISO-8601 date (`YYYY-MM-DD`).
    pub date: String,
    pub status: AttendanceStatus,
    pub method: AttendanceMethod,
    pub check_in_time: Option<String>,
    /// RFC3339 UTC timestamp (Phase 11.1) — `None` until a barcode
    /// checkout scan sets it. See `AttendanceRecord::check_out_time`'s
    /// own doc comment.
    pub check_out_time: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
}

/// What a barcode scan actually did (Phase 11.1) — returned alongside
/// the resulting row so the frontend can show the exact right French
/// confirmation ("Présence enregistrée" / "Présence déjà enregistrée"
/// / "Sortie enregistrée" / "Sortie déjà enregistrée") without having
/// to infer it from a before/after diff of `check_in_time`/
/// `check_out_time`, which a single response on its own can't express
/// unambiguously.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum BarcodeScanOutcome {
    /// First scan of the day — a new PRESENT/BARCODE record was just created.
    CheckedIn,
    /// The child was already checked in today and it is still before
    /// their plan's checkout threshold — the existing record is
    /// returned unchanged (idempotent, never an error).
    AlreadyCheckedIn,
    /// The child was already checked in and it is at/after their
    /// plan's checkout threshold — `check_out_time` was just set.
    CheckedOut,
    /// The child was already checked out today — the existing record
    /// is returned unchanged (idempotent, never an error, never
    /// overwrites the recorded checkout time).
    AlreadyCheckedOut,
}

/// The full result of one barcode scan (Phase 11.1) — the resulting
/// row plus which of the four check-in/check-out states it represents.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct BarcodeScanResult {
    pub row: ChildAttendanceRow,
    pub outcome: BarcodeScanOutcome,
}
