//! Domain model for Users, Authentication & RBAC (Phase 16.1) — mirrors
//! the `users` table (migration 0016) 1:1, except `password_hash`,
//! which is deliberately never part of any `Serialize`-able struct that
//! could cross the Tauri IPC boundary (rule: never return a password
//! hash to the frontend). `AuthService`/`user_repository` reach the
//! hash only through the dedicated `UserCredentials` projection below.

use rusqlite::types::{FromSql, FromSqlError, FromSqlResult, ToSql, ToSqlOutput, ValueRef};
use serde::Serialize;

use super::permission::ModulePermission;

/// A closed, 2-value set. `Admin` always has full, unconditional
/// access — it is never gated by a `user_permissions` row, and an
/// `Admin` user never has any such rows. `Assistant` access is
/// entirely decided by that user's own `user_permissions` rows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "UPPERCASE")]
pub(crate) enum UserRole {
    Admin,
    Assistant,
}

impl UserRole {
    pub(crate) fn as_str(&self) -> &'static str {
        match self {
            UserRole::Admin => "ADMIN",
            UserRole::Assistant => "ASSISTANT",
        }
    }

    pub(crate) fn parse(value: &str) -> Result<Self, String> {
        match value {
            "ADMIN" => Ok(UserRole::Admin),
            "ASSISTANT" => Ok(UserRole::Assistant),
            other => Err(format!("invalid role '{other}': expected ADMIN or ASSISTANT")),
        }
    }
}

impl ToSql for UserRole {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(self.as_str().into())
    }
}

impl FromSql for UserRole {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        UserRole::parse(value.as_str()?).map_err(|_| FromSqlError::InvalidType)
    }
}

/// Frontend-safe user record — never carries `password_hash`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct User {
    pub id: i64,
    pub full_name: String,
    pub username: String,
    pub role: UserRole,
    pub is_active: bool,
    pub created_at: String,
    pub updated_at: String,
}

/// `User` plus its current permission matrix (empty for an `Admin` —
/// full access is unconditional, never represented as rows) — the
/// shape the User Management page's list/detail views consume.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct UserWithPermissions {
    pub user: User,
    pub permissions: Vec<ModulePermission>,
}

/// Internal-only projection carrying the password hash — returned by
/// `user_repository::find_credentials_by_username` and consumed
/// exclusively inside `auth_service::login`'s own verification step.
/// Deliberately NOT `Serialize`: this type must never be able to cross
/// the Tauri IPC boundary, even by accident.
#[derive(Debug, Clone)]
pub(crate) struct UserCredentials {
    pub id: i64,
    pub password_hash: String,
    pub is_active: bool,
}

/// The session-facing view of "who is logged in and what can they do"
/// — returned by `login`/`get_current_session`. `permissions` is empty
/// for an `Admin` (the frontend's own authorization helper already
/// treats `role === "ADMIN"` as unconditional access — see
/// `src/features/auth/lib/permissions.ts`), populated for an
/// `Assistant`.
#[derive(Debug, Clone, Serialize)]
pub(crate) struct AuthenticatedUser {
    pub id: i64,
    pub full_name: String,
    pub username: String,
    pub role: UserRole,
    pub permissions: Vec<ModulePermission>,
}
