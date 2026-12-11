//! Service layer for parent documents. As of Step 9.6.8, `create_parent_document`
//! copies the picked source file into app-managed storage under
//! `<documents_root>/documents/parents/<parent_id>/`, mirroring
//! `certificate_service.rs`'s exact pattern for child medical
//! certificates (never a SQLite BLOB, never the original picked path
//! stored verbatim — rule 33/57/67/70). `resolve_parent_document_path`
//! (also new this step) lets `open_parent_document_command` open a
//! document by `document_id` alone, the same way
//! `certificate_service::resolve_child_certificate_path` backs
//! `open_child_medical_certificate`.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::parent_document::ParentDocument;
use crate::repositories::parent_document_repository::{self, NewParentDocument};

const MAX_DOCUMENT_TYPE_LENGTH: usize = 100;
const MAX_FILE_PATH_LENGTH: usize = 500;

const DOCUMENTS_DIR_NAME: &str = "documents";
const PARENTS_DOCUMENTS_SUBDIR: &str = "parents";

/// Raw input for `create_parent_document`. `source_path` is the raw path
/// the frontend's native file picker returned — never the final stored
/// path; this function alone decides where the copy actually lives,
/// mirroring `certificate_service::import_child_medical_certificate`'s
/// `source_path` parameter exactly.
#[derive(Debug, Deserialize)]
pub(crate) struct CreateParentDocumentInput {
    pub parent_id: i64,
    pub document_type: String,
    pub source_path: String,
}

fn parent_documents_dir(documents_root: &Path, parent_id: i64) -> PathBuf {
    documents_root
        .join(DOCUMENTS_DIR_NAME)
        .join(PARENTS_DOCUMENTS_SUBDIR)
        .join(parent_id.to_string())
}

/// Produces a filesystem-safe file stem from a `document_type` value
/// (e.g. "identity" -> "identity"). `document_type` is unconstrained
/// `TEXT` at the database level (migration 0004), so this defends
/// against path-unsafe characters even though today's only two frontend
/// callers ("identity"/"authorization") never trigger it.
fn sanitize_document_type_for_filename(document_type: &str) -> String {
    let sanitized: String = document_type
        .trim()
        .to_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' { ch } else { '_' })
        .collect();
    if sanitized.is_empty() {
        "document".to_string()
    } else {
        sanitized
    }
}

/// The original file's extension (lowercased), defaulting to "pdf" when
/// the source has none — every document uploaded through the current
/// frontend flow is a PDF (`selectParentDocumentFile`'s picker filter),
/// but this stays extension-preserving rather than PDF-only so a future
/// image upload keeps its own extension instead of being silently
/// renamed to ".pdf".
fn source_extension(source: &Path) -> String {
    source
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_lowercase())
        .unwrap_or_else(|| "pdf".to_string())
}

// --- Validation helpers ---
//
// Duplicated (not imported) from `parent_service.rs`/`child_service.rs`:
// both are private there, and both files are off-limits to modify this
// step — the same documented tradeoff already made for `escape_like`
// (repository layer, Step 9.3.1) and for these exact two helpers when
// `parent_service.rs` first duplicated them from `child_service.rs`
// (Step 9.4.1).

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

/// Same pattern used for `allergies`/`medical_notes` in `child_service.rs`
/// and for `email`/`address`/`profession` in `parent_service.rs`: a
/// length cap only, no format validation invented for fields with no
/// existing precedent in this codebase.
fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Validates `input`, copies the file at `input.source_path` into
/// app-managed storage under
/// `<documents_root>/documents/parents/<parent_id>/<document_type>.<ext>`
/// (a direct OS-level `fs::copy`, the file is never fully loaded into
/// memory), and records a path *relative* to `documents_root` in
/// `parent_documents.file_path` — never the original picked path, and
/// never an absolute path (same convention as
/// `certificate_service::relative_certificate_path`, rule 68). Fixes
/// Known Issue #6: before this step, `file_path` stored the picked path
/// verbatim, so the app never owned a copy of the file.
///
/// `parent_id` is not separately checked for existence here — an
/// unknown `parent_id` is rejected by the `parent_documents.parent_id`
/// foreign key at the database level (`foreign_keys = ON`, always) and
/// surfaces as `AppError::Database` via the existing `From<rusqlite::Error>
/// for AppError` conversion, the same way a duplicate `registration_number`
/// is handled in `child_service::create_child` — this project does not
/// pre-check referential integrity in the service layer before letting
/// the database enforce it.
pub(crate) fn create_parent_document(
    conn: &Connection,
    documents_root: &Path,
    input: CreateParentDocumentInput,
) -> Result<ParentDocument, AppError> {
    let document_type = validate_max_length(
        "document_type",
        &require_non_empty("document_type", &input.document_type)?,
        MAX_DOCUMENT_TYPE_LENGTH,
    )?;
    let source_path = validate_max_length(
        "source_path",
        &require_non_empty("source_path", &input.source_path)?,
        MAX_FILE_PATH_LENGTH,
    )?;

    let source = Path::new(&source_path);
    if !source.exists() {
        return Err(AppError::Validation(
            "the selected file could not be found".to_string(),
        ));
    }

    let parent_dir = parent_documents_dir(documents_root, input.parent_id);
    fs::create_dir_all(&parent_dir).map_err(|err| {
        eprintln!("[parent_document] failed to create documents directory: {err}");
        AppError::Database("could not save the document".to_string())
    })?;

    let file_name = format!(
        "{}.{}",
        sanitize_document_type_for_filename(&document_type),
        source_extension(source)
    );
    let dest_path = parent_dir.join(&file_name);
    fs::copy(source, &dest_path).map_err(|err| {
        eprintln!("[parent_document] failed to copy document file: {err}");
        AppError::Database("could not save the document".to_string())
    })?;

    let relative_path = Path::new(DOCUMENTS_DIR_NAME)
        .join(PARENTS_DOCUMENTS_SUBDIR)
        .join(input.parent_id.to_string())
        .join(&file_name)
        .to_string_lossy()
        .into_owned();

    let new_document = NewParentDocument {
        parent_id: input.parent_id,
        document_type,
        file_path: relative_path,
    };

    Ok(parent_document_repository::create_parent_document(conn, &new_document)?)
}

/// Returns every document belonging to one parent. No existence check on
/// `parent_id` — an unknown id simply yields an empty list, exactly like
/// `parent_document_repository::get_parent_documents` itself; this
/// service adds no business logic beyond translating the error type.
pub(crate) fn get_parent_documents(conn: &Connection, parent_id: i64) -> Result<Vec<ParentDocument>, AppError> {
    Ok(parent_document_repository::get_parent_documents(conn, parent_id)?)
}

/// Fetches a document by id. Returns `Ok(None)` if it does not exist —
/// deliberately **not** translated into `AppError::NotFound` the way
/// `parent_service::get_parent_by_id`/`child_service::get_child` do. This
/// step's own spec is explicit about it ("ParentDocument or None"),
/// unlike the previous step's `get_parent_by_id` spec (which said only
/// "according to project convention" and was implemented as
/// NotFound-raising) — a real, deliberate difference between the two
/// functions' contracts, not an inconsistency.
pub(crate) fn get_document_by_id(conn: &Connection, document_id: i64) -> Result<Option<ParentDocument>, AppError> {
    Ok(parent_document_repository::get_document_by_id(conn, document_id)?)
}

/// Resolves `document_id`'s absolute file path, for the
/// `open_parent_document_command` only — mirrors
/// `certificate_service::resolve_child_certificate_path` exactly. Never
/// accepts a path from the frontend, only a `document_id`, and confirms
/// the file still exists on disk before handing an absolute path back to
/// the command layer. Fixes Known Issue #7: opening a parent document
/// now goes through a `document_id`-scoped backend command instead of a
/// raw path handed directly to the frontend's opener plugin.
///
/// `documents_root.join(...)` on a *relative* `file_path` (every
/// document created after this step) yields the correct absolute path;
/// on a legacy *absolute* `file_path` (a document created before this
/// step, back when the original picked path was stored verbatim),
/// `PathBuf::join` returns that absolute path unchanged (per its own
/// documented behavior), so already-saved documents keep opening
/// correctly — as long as their original source file hasn't since moved
/// — with no migration needed.
pub(crate) fn resolve_parent_document_path(
    conn: &Connection,
    documents_root: &Path,
    document_id: i64,
) -> Result<PathBuf, AppError> {
    let document = parent_document_repository::get_document_by_id(conn, document_id)?
        .ok_or_else(|| AppError::NotFound(format!("parent document {document_id} not found")))?;

    let absolute_path = documents_root.join(&document.file_path);
    if !absolute_path.exists() {
        eprintln!("[parent_document] stored file is missing on disk for document {document_id}");
        return Err(AppError::NotFound(
            "the document file could not be found".to_string(),
        ));
    }

    Ok(absolute_path)
}

/// Deletes a document record. No new delete behavior is introduced here:
/// this only translates the repository's existing `bool` (found/not
/// -found) result into this project's `AppError::NotFound` convention,
/// the same translation `parent_service::delete_parent` already does.
/// Per this step's explicit instruction, **no file-system deletion is
/// performed** — `parent_document_repository::delete_parent_document`
/// already only removes the database row (see its own Step 9.3.2 doc
/// comment); actually removing the file at `file_path` from disk is
/// deferred to a future step, exactly as instructed.
pub(crate) fn delete_parent_document(conn: &Connection, document_id: i64) -> Result<(), AppError> {
    let deleted = parent_document_repository::delete_parent_document(conn, document_id)?;
    if !deleted {
        return Err(AppError::NotFound(format!("parent document {document_id} not found")));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::parent_repository::{self, NewParent};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn create_test_parent(conn: &Connection) -> i64 {
        parent_repository::create_parent(
            conn,
            &NewParent {
                first_name: "Jean".to_string(),
                last_name: "Doe".to_string(),
                phone: "0550000000".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                profession: None,
            },
        )
        .unwrap()
        .id
    }

    fn write_sample_file(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        fs::write(&path, b"sample file content").expect("write sample file");
        path
    }

    fn valid_input(parent_id: i64, source_path: &str) -> CreateParentDocumentInput {
        CreateParentDocumentInput {
            parent_id,
            document_type: "identity".to_string(),
            source_path: source_path.to_string(),
        }
    }

    #[test]
    fn creates_a_valid_document_and_copies_it_into_app_managed_storage() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let document = create_parent_document(&conn, &documents_root, valid_input(parent_id, source.to_str().unwrap()))
            .expect("should create document");

        assert_eq!(document.parent_id, parent_id);
        assert_eq!(document.document_type, "identity");
        assert!(!Path::new(&document.file_path).is_absolute(), "stored path must be relative");
        assert!(documents_root.join(&document.file_path).exists(), "the copied file should exist on disk");
        assert!(source.exists(), "the original source file must be untouched (copy, not move)");
        assert!(!document.created_at.is_empty());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn different_document_types_for_the_same_parent_get_distinct_files() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-types-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let identity_source = write_sample_file(&temp_dir, "identity.pdf");
        let auth_source = write_sample_file(&temp_dir, "authorization.pdf");
        let documents_root = temp_dir.join("app-data");

        let identity_doc = create_parent_document(
            &conn,
            &documents_root,
            CreateParentDocumentInput {
                parent_id,
                document_type: "identity".to_string(),
                source_path: identity_source.to_str().unwrap().to_string(),
            },
        )
        .unwrap();
        let auth_doc = create_parent_document(
            &conn,
            &documents_root,
            CreateParentDocumentInput {
                parent_id,
                document_type: "authorization".to_string(),
                source_path: auth_source.to_str().unwrap().to_string(),
            },
        )
        .unwrap();

        assert_ne!(identity_doc.file_path, auth_doc.file_path);
        assert!(documents_root.join(&identity_doc.file_path).exists());
        assert!(documents_root.join(&auth_doc.file_path).exists());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn rejects_a_missing_source_file() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let documents_root = std::env::temp_dir().join("creche-parent-doc-test-missing-source");

        let result = create_parent_document(&conn, &documents_root, valid_input(parent_id, "/nonexistent/path/to/file.pdf"));

        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_empty_document_type() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-empty-type-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let mut input = valid_input(parent_id, source.to_str().unwrap());
        input.document_type = "   ".to_string();

        let result = create_parent_document(&conn, &documents_root, input);
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn rejects_document_type_over_max_length() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-long-type-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let mut input = valid_input(parent_id, source.to_str().unwrap());
        input.document_type = "a".repeat(MAX_DOCUMENT_TYPE_LENGTH + 1);

        let result = create_parent_document(&conn, &documents_root, input);
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn rejects_empty_source_path() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let documents_root = std::env::temp_dir().join("creche-parent-doc-test-empty-source");

        let mut input = valid_input(parent_id, "placeholder");
        input.source_path = "".to_string();

        let result = create_parent_document(&conn, &documents_root, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_source_path_over_max_length() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);
        let documents_root = std::env::temp_dir().join("creche-parent-doc-test-long-source");

        let mut input = valid_input(parent_id, "placeholder");
        input.source_path = "a".repeat(MAX_FILE_PATH_LENGTH + 1);

        let result = create_parent_document(&conn, &documents_root, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn get_parent_documents_returns_only_that_parents_documents() {
        let conn = setup_db();
        let parent_a = create_test_parent(&conn);
        let parent_b = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join("creche-parent-doc-test-list");
        fs::create_dir_all(&temp_dir).unwrap();
        let source_a = write_sample_file(&temp_dir, "a.pdf");
        let source_b = write_sample_file(&temp_dir, "b.pdf");
        let documents_root = temp_dir.join("app-data");

        create_parent_document(&conn, &documents_root, valid_input(parent_a, source_a.to_str().unwrap())).unwrap();
        create_parent_document(&conn, &documents_root, valid_input(parent_b, source_b.to_str().unwrap())).unwrap();

        let documents = get_parent_documents(&conn, parent_a).unwrap();

        assert_eq!(documents.len(), 1);
        assert_eq!(documents[0].parent_id, parent_a);

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn get_parent_documents_returns_empty_vec_when_none_exist() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        assert!(get_parent_documents(&conn, parent_id).unwrap().is_empty());
    }

    #[test]
    fn get_document_by_id_returns_none_for_unknown_id() {
        let conn = setup_db();
        assert!(get_document_by_id(&conn, 999).unwrap().is_none());
    }

    #[test]
    fn get_document_by_id_returns_the_inserted_row() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-getbyid-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let created = create_parent_document(&conn, &documents_root, valid_input(parent_id, source.to_str().unwrap())).unwrap();

        let fetched = get_document_by_id(&conn, created.id).unwrap().expect("document exists");

        assert_eq!(fetched.id, created.id);

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn delete_parent_document_removes_the_row() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-delete-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let created = create_parent_document(&conn, &documents_root, valid_input(parent_id, source.to_str().unwrap())).unwrap();

        delete_parent_document(&conn, created.id).unwrap();

        assert!(get_document_by_id(&conn, created.id).unwrap().is_none());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn delete_nonexistent_parent_document_fails() {
        let conn = setup_db();
        let result = delete_parent_document(&conn, 999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn resolve_parent_document_path_returns_the_absolute_path_for_a_relative_file_path() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-resolve-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_file(&temp_dir, "id-card.pdf");
        let documents_root = temp_dir.join("app-data");

        let created = create_parent_document(&conn, &documents_root, valid_input(parent_id, source.to_str().unwrap())).unwrap();

        let resolved = resolve_parent_document_path(&conn, &documents_root, created.id).unwrap();

        assert!(resolved.exists());
        assert!(resolved.is_absolute());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn resolve_parent_document_path_returns_the_absolute_path_unchanged_for_a_legacy_absolute_file_path() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-parent-doc-test-resolve-legacy-{parent_id}"));
        fs::create_dir_all(&temp_dir).unwrap();
        let legacy_file = write_sample_file(&temp_dir, "legacy-id-card.pdf");

        parent_document_repository::create_parent_document(
            &conn,
            &NewParentDocument {
                parent_id,
                document_type: "identity".to_string(),
                file_path: legacy_file.to_str().unwrap().to_string(),
            },
        )
        .unwrap();
        let created = get_parent_documents(&conn, parent_id).unwrap().into_iter().next().unwrap();

        let documents_root = temp_dir.join("app-data");
        let resolved = resolve_parent_document_path(&conn, &documents_root, created.id).unwrap();

        assert_eq!(resolved, legacy_file);

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn resolve_parent_document_path_fails_cleanly_when_the_file_is_missing_on_disk() {
        let conn = setup_db();
        let parent_id = create_test_parent(&conn);

        parent_document_repository::create_parent_document(
            &conn,
            &NewParentDocument {
                parent_id,
                document_type: "identity".to_string(),
                file_path: "documents/parents/999/identity.pdf".to_string(),
            },
        )
        .unwrap();
        let created = get_parent_documents(&conn, parent_id).unwrap().into_iter().next().unwrap();

        let documents_root = std::env::temp_dir().join("creche-parent-doc-test-resolve-missing");
        let result = resolve_parent_document_path(&conn, &documents_root, created.id);

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn resolve_parent_document_path_fails_cleanly_for_an_unknown_document_id() {
        let conn = setup_db();
        let documents_root = std::env::temp_dir().join("creche-parent-doc-test-resolve-unknown");

        let result = resolve_parent_document_path(&conn, &documents_root, 999);

        assert!(matches!(result, Err(AppError::NotFound(_))));
    }
}
