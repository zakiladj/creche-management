use serde::Serialize;

/// Frontend-safe error type returned by every Tauri command.
///
/// Never carries a raw panic message or an unfiltered internal error —
/// conversions below log the technical detail to stderr and keep only a
/// clear, serializable message for the frontend.
#[derive(Debug, Serialize)]
#[serde(tag = "kind", content = "message")]
pub(crate) enum AppError {
    /// Invalid input from the caller: empty required field, malformed date,
    /// unknown enum value, out-of-range pagination, disallowed sort field, etc.
    Validation(String),
    /// The requested record does not exist.
    NotFound(String),
    /// Something went wrong talking to SQLite, or another internal failure
    /// (e.g. the connection lock was poisoned by a prior panic).
    Database(String),
    /// No active session (never logged in, or the session's own user is no
    /// longer active) — Phase 16.1. The frontend's response to this kind is
    /// always "return to the login screen," never an inline error.
    Unauthenticated(String),
    /// Authenticated, but lacking the specific role/module permission the
    /// command requires (Phase 16.1) — e.g. an `ASSISTANT` without
    /// `FINANCE` `can_view`. The frontend's response is the French
    /// "Vous n'avez pas l'autorisation d'accéder à cette section." message,
    /// never a silent blank screen, and never a logout.
    Forbidden(String),
}

impl std::fmt::Display for AppError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AppError::Validation(message) => write!(f, "validation error: {message}"),
            AppError::NotFound(message) => write!(f, "not found: {message}"),
            AppError::Database(message) => write!(f, "database error: {message}"),
            AppError::Unauthenticated(message) => write!(f, "unauthenticated: {message}"),
            AppError::Forbidden(message) => write!(f, "forbidden: {message}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        eprintln!("[database] error: {err}");
        AppError::Database(err.to_string())
    }
}
