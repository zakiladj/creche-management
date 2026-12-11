//! Authentication service (Phase 16.1) — First Admin Setup, login,
//! logout, and the current-session lookup. Owns the ONLY two places a
//! password is ever touched: hashing (here and in `user_service.rs`,
//! which delegates back to `hash_password` below) and verification
//! (`login`). Plaintext never reaches SQLite, a log line, or the
//! frontend — only `password_hash` (Argon2id) is ever stored.

use argon2::password_hash::rand_core::OsRng;
use argon2::password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString};
use argon2::Argon2;
use rusqlite::Connection;

use crate::auth::AuthState;
use crate::error::AppError;
use crate::models::user::{AuthenticatedUser, User, UserRole};
use crate::repositories::{user_permission_repository, user_repository};

/// Deliberately practical, per this phase's own "keep the first
/// version practical" instruction: non-empty, at least 8 characters.
/// No symbol/uppercase/digit requirement — security comes from Argon2id,
/// not from password complexity theater.
const MIN_PASSWORD_LENGTH: usize = 8;

const INVALID_CREDENTIALS_MESSAGE: &str = "Nom d'utilisateur ou mot de passe incorrect.";

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} est requis.")));
    }
    Ok(trimmed.to_string())
}

pub(crate) fn validate_password(password: &str) -> Result<(), AppError> {
    if password.len() < MIN_PASSWORD_LENGTH {
        return Err(AppError::Validation(format!("Le mot de passe doit contenir au moins {MIN_PASSWORD_LENGTH} caractères.")));
    }
    Ok(())
}

fn validate_passwords_match(password: &str, confirm_password: &str) -> Result<(), AppError> {
    if password != confirm_password {
        return Err(AppError::Validation("Les mots de passe ne correspondent pas.".to_string()));
    }
    Ok(())
}

/// Hashes `password` with Argon2id, a fresh random salt per call
/// (`SaltString::generate`, backed by the OS's own CSPRNG — no
/// OS-specific code path, `OsRng` is cross-platform). Never reused by
/// any other hashing scheme in this project.
pub(crate) fn hash_password(password: &str) -> Result<String, AppError> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|hash| hash.to_string())
        .map_err(|err| {
            eprintln!("[auth] password hashing failed: {err}");
            AppError::Database("une erreur est survenue lors du traitement du mot de passe".to_string())
        })
}

/// Verifies `password` against a previously-stored Argon2id hash.
/// Never logs or returns the password itself; a malformed stored hash
/// (should never happen in practice) is treated as "does not match,"
/// not as a crash.
fn verify_password(password: &str, hash: &str) -> bool {
    match PasswordHash::new(hash) {
        Ok(parsed) => Argon2::default().verify_password(password.as_bytes(), &parsed).is_ok(),
        Err(_) => false,
    }
}

/// Builds the session-facing view of a user: empty `permissions` for
/// an `Admin` (full access is unconditional, never represented as
/// rows — rule: "ADMIN permissions must NOT depend on a permission
/// matrix"), the full matrix for an `Assistant`.
fn build_authenticated_user(conn: &Connection, user: User) -> Result<AuthenticatedUser, AppError> {
    let permissions = match user.role {
        UserRole::Admin => Vec::new(),
        UserRole::Assistant => crate::models::permission::with_every_module(user_permission_repository::get_permissions_for_user(conn, user.id)?),
    };
    Ok(AuthenticatedUser { id: user.id, full_name: user.full_name, username: user.username, role: user.role, permissions })
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct CreateFirstAdminInput {
    pub full_name: String,
    pub username: String,
    pub password: String,
    pub confirm_password: String,
}

/// Only callable when the `users` table is empty — the backend's own
/// enforcement of "First Admin Setup is no longer available after
/// initialization" (rule), independent of whatever the frontend
/// chooses to show. Never requires an existing session (there cannot
/// be one yet) and logs the newly-created admin straight in, exactly
/// like a normal successful login would.
pub(crate) fn create_first_admin(conn: &Connection, auth: &AuthState, input: CreateFirstAdminInput) -> Result<AuthenticatedUser, AppError> {
    if user_repository::count_users(conn)? > 0 {
        return Err(AppError::Forbidden("Un compte administrateur existe déjà. L'initialisation n'est plus disponible.".to_string()));
    }

    let full_name = require_non_empty("Le nom complet", &input.full_name)?;
    let username = require_non_empty("Le nom d'utilisateur", &input.username)?;
    validate_password(&input.password)?;
    validate_passwords_match(&input.password, &input.confirm_password)?;

    let password_hash = hash_password(&input.password)?;
    let user = user_repository::create_user(conn, &user_repository::NewUser { full_name, username, password_hash, role: UserRole::Admin })?;

    auth.set_current_user(Some(user.id));
    build_authenticated_user(conn, user)
}

#[derive(Debug, serde::Deserialize)]
pub(crate) struct LoginInput {
    pub username: String,
    pub password: String,
}

/// Verifies credentials and, on success, establishes the single
/// in-memory session (`AuthState::set_current_user`). Deliberately
/// never reveals *which* half of the credentials was wrong — unknown
/// username, wrong password, and (for safety, so an inactive account's
/// existence isn't confirmed either) a deactivated account all return
/// the exact same generic message.
pub(crate) fn login(conn: &Connection, auth: &AuthState, input: LoginInput) -> Result<AuthenticatedUser, AppError> {
    let username = input.username.trim();
    if username.is_empty() || input.password.is_empty() {
        return Err(AppError::Validation(INVALID_CREDENTIALS_MESSAGE.to_string()));
    }

    let credentials = user_repository::find_credentials_by_username(conn, username)?;

    let Some(credentials) = credentials else {
        return Err(AppError::Validation(INVALID_CREDENTIALS_MESSAGE.to_string()));
    };
    if !credentials.is_active || !verify_password(&input.password, &credentials.password_hash) {
        return Err(AppError::Validation(INVALID_CREDENTIALS_MESSAGE.to_string()));
    }

    let user = user_repository::get_user_by_id(conn, credentials.id)?.ok_or_else(|| AppError::Validation(INVALID_CREDENTIALS_MESSAGE.to_string()))?;

    auth.set_current_user(Some(user.id));
    build_authenticated_user(conn, user)
}

/// Destroys the active session. Idempotent — logging out with no
/// active session is a no-op, never an error.
pub(crate) fn logout(auth: &AuthState) {
    auth.set_current_user(None);
}

/// Returns the currently logged-in user's session view, or `None` if
/// nobody is logged in (never an error — the frontend uses this on
/// startup to decide "show the login screen" vs. "enter the app," and
/// an empty session is an entirely normal state, not a failure).
pub(crate) fn get_current_session(conn: &Connection, auth: &AuthState) -> Result<Option<AuthenticatedUser>, AppError> {
    match crate::auth::require_authenticated(auth, conn) {
        Ok(current) => {
            let user = user_repository::get_user_by_id(conn, current.id)?.ok_or_else(|| AppError::Unauthenticated("Veuillez vous connecter.".to_string()))?;
            Ok(Some(build_authenticated_user(conn, user)?))
        }
        Err(AppError::Unauthenticated(_)) => Ok(None),
        Err(other) => Err(other),
    }
}

/// `true` once at least one user exists — the frontend's own "show
/// First Admin Setup vs. show Login" decision calls this, but the
/// real enforcement is `create_first_admin`'s own backend check above;
/// this is read-only and informational.
pub(crate) fn is_initialized(conn: &Connection) -> Result<bool, AppError> {
    Ok(user_repository::count_users(conn)? > 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn first_admin_input() -> CreateFirstAdminInput {
        CreateFirstAdminInput { full_name: "Yasmine Belkacem".to_string(), username: "admin".to_string(), password: "password123".to_string(), confirm_password: "password123".to_string() }
    }

    #[test]
    fn hash_password_never_returns_the_plaintext() {
        let hash = hash_password("password123").unwrap();
        assert_ne!(hash, "password123");
        assert!(hash.starts_with("$argon2id$"), "must use the Argon2id variant specifically");
    }

    #[test]
    fn verify_password_accepts_the_correct_password_and_rejects_a_wrong_one() {
        let hash = hash_password("password123").unwrap();
        assert!(verify_password("password123", &hash));
        assert!(!verify_password("wrong-password", &hash));
    }

    #[test]
    fn create_first_admin_succeeds_on_an_empty_users_table() {
        let conn = setup_db();
        let auth = AuthState::new();

        let user = create_first_admin(&conn, &auth, first_admin_input()).unwrap();

        assert_eq!(user.role, UserRole::Admin);
        assert_eq!(user.username, "admin");
        assert!(user.permissions.is_empty(), "an Admin never carries permission rows");
    }

    #[test]
    fn create_first_admin_logs_the_new_admin_in() {
        let conn = setup_db();
        let auth = AuthState::new();

        let user = create_first_admin(&conn, &auth, first_admin_input()).unwrap();

        let session = get_current_session(&conn, &auth).unwrap().unwrap();
        assert_eq!(session.id, user.id);
    }

    #[test]
    fn create_first_admin_is_rejected_once_a_user_already_exists() {
        let conn = setup_db();
        let auth = AuthState::new();
        create_first_admin(&conn, &auth, first_admin_input()).unwrap();

        let second_attempt = create_first_admin(&conn, &auth, CreateFirstAdminInput { full_name: "Autre".to_string(), username: "admin2".to_string(), password: "password123".to_string(), confirm_password: "password123".to_string() });

        assert!(matches!(second_attempt, Err(AppError::Forbidden(_))), "initialization must never be possible a second time");
    }

    #[test]
    fn create_first_admin_rejects_a_too_short_password() {
        let conn = setup_db();
        let auth = AuthState::new();

        let result = create_first_admin(&conn, &auth, CreateFirstAdminInput { full_name: "Test".to_string(), username: "admin".to_string(), password: "short".to_string(), confirm_password: "short".to_string() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn create_first_admin_rejects_mismatched_confirmation() {
        let conn = setup_db();
        let auth = AuthState::new();

        let result = create_first_admin(&conn, &auth, CreateFirstAdminInput { full_name: "Test".to_string(), username: "admin".to_string(), password: "password123".to_string(), confirm_password: "different123".to_string() });

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn login_succeeds_with_the_correct_password() {
        let conn = setup_db();
        let setup_auth = AuthState::new();
        create_first_admin(&conn, &setup_auth, first_admin_input()).unwrap();

        let login_auth = AuthState::new();
        let session = login(&conn, &login_auth, LoginInput { username: "admin".to_string(), password: "password123".to_string() }).unwrap();

        assert_eq!(session.username, "admin");
    }

    #[test]
    fn login_fails_with_the_wrong_password() {
        let conn = setup_db();
        let setup_auth = AuthState::new();
        create_first_admin(&conn, &setup_auth, first_admin_input()).unwrap();

        let login_auth = AuthState::new();
        let result = login(&conn, &login_auth, LoginInput { username: "admin".to_string(), password: "wrong-password".to_string() });

        assert!(matches!(result, Err(AppError::Validation(message)) if message == INVALID_CREDENTIALS_MESSAGE));
    }

    #[test]
    fn login_fails_for_an_unknown_username_with_the_same_generic_message() {
        let conn = setup_db();
        let auth = AuthState::new();

        let result = login(&conn, &auth, LoginInput { username: "nobody".to_string(), password: "password123".to_string() });

        assert!(matches!(result, Err(AppError::Validation(message)) if message == INVALID_CREDENTIALS_MESSAGE));
    }

    #[test]
    fn login_fails_for_an_inactive_user() {
        let conn = setup_db();
        let setup_auth = AuthState::new();
        create_first_admin(&conn, &setup_auth, first_admin_input()).unwrap();
        user_repository::set_active(&conn, 1, false).unwrap();

        let login_auth = AuthState::new();
        let result = login(&conn, &login_auth, LoginInput { username: "admin".to_string(), password: "password123".to_string() });

        assert!(matches!(result, Err(AppError::Validation(message)) if message == INVALID_CREDENTIALS_MESSAGE));
    }

    #[test]
    fn logout_clears_the_session_and_blocks_further_access() {
        let conn = setup_db();
        let auth = AuthState::new();
        create_first_admin(&conn, &auth, first_admin_input()).unwrap();
        assert!(get_current_session(&conn, &auth).unwrap().is_some());

        logout(&auth);

        assert!(get_current_session(&conn, &auth).unwrap().is_none());
        assert!(matches!(crate::auth::require_authenticated(&auth, &conn), Err(AppError::Unauthenticated(_))));
    }

    #[test]
    fn get_current_session_returns_none_with_no_active_session() {
        let conn = setup_db();
        let auth = AuthState::new();

        assert!(get_current_session(&conn, &auth).unwrap().is_none());
    }

    #[test]
    fn is_initialized_reflects_whether_any_user_exists() {
        let conn = setup_db();
        assert!(!is_initialized(&conn).unwrap());

        let auth = AuthState::new();
        create_first_admin(&conn, &auth, first_admin_input()).unwrap();

        assert!(is_initialized(&conn).unwrap());
    }
}
