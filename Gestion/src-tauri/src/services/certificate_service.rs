use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::child::Child;
use crate::repositories::child_repository;

/// Maximum accepted medical certificate size. Rejected with a clean French
/// message before any copy is attempted.
const MAX_CERTIFICATE_SIZE_BYTES: u64 = 10 * 1024 * 1024;

/// The first bytes of every valid PDF file. Checked in addition to the
/// extension, so a renamed non-PDF file is still rejected.
const PDF_SIGNATURE: &[u8] = b"%PDF-";

const DOCUMENTS_DIR_NAME: &str = "documents";
const CHILDREN_DOCUMENTS_SUBDIR: &str = "children";
const CERTIFICATE_FILE_NAME: &str = "medical-certificate.pdf";

fn validate_pdf_extension(path: &Path) -> Result<(), AppError> {
    let is_pdf = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.eq_ignore_ascii_case("pdf"))
        .unwrap_or(false);

    if !is_pdf {
        return Err(AppError::Validation(
            "unsupported file format: expected a PDF".to_string(),
        ));
    }

    Ok(())
}

/// Reads only the first few bytes of the file (never the whole thing) to
/// confirm it actually starts with the PDF signature — relying on the
/// ".pdf" extension alone would accept a renamed non-PDF file.
fn validate_pdf_signature(path: &Path) -> Result<(), AppError> {
    let invalid = || AppError::Validation("the selected file is not a valid PDF".to_string());

    let mut file = fs::File::open(path).map_err(|err| {
        eprintln!("[certificate] failed to open source file: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;

    let mut header = [0u8; PDF_SIGNATURE.len()];
    file.read_exact(&mut header).map_err(|_| invalid())?;

    if header != *PDF_SIGNATURE {
        return Err(invalid());
    }

    Ok(())
}

fn validate_size(path: &Path) -> Result<(), AppError> {
    let metadata = fs::metadata(path).map_err(|err| {
        eprintln!("[certificate] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be found".to_string())
    })?;

    if metadata.len() > MAX_CERTIFICATE_SIZE_BYTES {
        return Err(AppError::Validation(
            "the selected file exceeds the maximum size of 10 MB".to_string(),
        ));
    }

    Ok(())
}

/// The original file name only (e.g. "certificat-medical.pdf") — this is
/// what gets stored/displayed, never the source's full path.
fn original_file_name(path: &Path) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_string())
        .unwrap_or_else(|| CERTIFICATE_FILE_NAME.to_string())
}

fn child_documents_dir(documents_root: &Path, child_id: i64) -> PathBuf {
    documents_root
        .join(DOCUMENTS_DIR_NAME)
        .join(CHILDREN_DOCUMENTS_SUBDIR)
        .join(child_id.to_string())
}

/// The path recorded in SQLite: *relative* to the app-local data
/// directory, e.g. "documents/children/3/medical-certificate.pdf" — never
/// an absolute path, so a `Child` sent to the frontend never leaks local
/// filesystem structure.
fn relative_certificate_path(child_id: i64) -> PathBuf {
    PathBuf::from(DOCUMENTS_DIR_NAME)
        .join(CHILDREN_DOCUMENTS_SUBDIR)
        .join(child_id.to_string())
        .join(CERTIFICATE_FILE_NAME)
}

/// Verifies `child_id` exists, validates the source file at `source_path`
/// (exists, PDF extension + `%PDF-` signature, size <= 10 MB), copies it
/// (a direct OS-level `fs::copy` — the file is never fully loaded into
/// memory) to
/// `<documents_root>/documents/children/<child_id>/medical-certificate.pdf`,
/// and records a *relative* path plus the original file name in SQLite.
/// The frontend never chooses the destination path.
pub(crate) fn import_child_medical_certificate(
    conn: &Connection,
    documents_root: &Path,
    child_id: i64,
    source_path: &str,
) -> Result<Child, AppError> {
    child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))?;

    let source = Path::new(source_path);
    if !source.exists() {
        return Err(AppError::Validation(
            "the selected file could not be found".to_string(),
        ));
    }

    validate_pdf_extension(source)?;
    validate_pdf_signature(source)?;
    validate_size(source)?;

    let original_name = original_file_name(source);

    let child_dir = child_documents_dir(documents_root, child_id);
    fs::create_dir_all(&child_dir).map_err(|err| {
        eprintln!("[certificate] failed to create documents directory: {err}");
        AppError::Database("could not save the certificate".to_string())
    })?;

    let dest_path = child_dir.join(CERTIFICATE_FILE_NAME);
    fs::copy(source, &dest_path).map_err(|err| {
        eprintln!("[certificate] failed to copy certificate file: {err}");
        AppError::Database("could not save the certificate".to_string())
    })?;

    let relative_path = relative_certificate_path(child_id)
        .to_string_lossy()
        .into_owned();

    child_repository::update_medical_certificate(conn, child_id, &relative_path, &original_name)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

/// Resolves the absolute path to `child_id`'s saved certificate, for the
/// `open_child_medical_certificate` command only. Never accepts a path
/// from the frontend — only a `child_id` — and confirms the file still
/// exists on disk before handing an absolute path back to the command
/// layer (which alone is responsible for actually opening it).
pub(crate) fn resolve_child_certificate_path(
    conn: &Connection,
    documents_root: &Path,
    child_id: i64,
) -> Result<PathBuf, AppError> {
    let child = child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))?;

    let relative_path = child.medical_certificate_path.ok_or_else(|| {
        AppError::NotFound(format!("child {child_id} has no medical certificate"))
    })?;

    let absolute_path = documents_root.join(&relative_path);
    if !absolute_path.exists() {
        eprintln!(
            "[certificate] stored certificate file is missing on disk for child {child_id}"
        );
        return Err(AppError::NotFound(
            "the certificate file could not be found".to_string(),
        ));
    }

    Ok(absolute_path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn insert_sample_child(conn: &mut Connection) -> Child {
        let new_child = child_repository::NewChild {
            first_name: "Alice".to_string(),
            last_name: "Doe".to_string(),
            date_of_birth: "2020-01-01".to_string(),
            gender: crate::models::child::Gender::Female,
            place_of_birth: None,
            enrollment_date: "2026-01-01".to_string(),
            group_name: None,
            status: crate::models::child::ChildStatus::Active,
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            class_id: None,
        };
        child_repository::insert_child(conn, &new_child).expect("insert sample child")
    }

    fn write_valid_pdf(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create test pdf");
        file.write_all(b"%PDF-1.7\n%mock pdf content for tests\n")
            .expect("write pdf bytes");
        path
    }

    fn write_oversized_pdf(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create oversized test pdf");
        file.write_all(b"%PDF-1.7\n").expect("write pdf signature");
        // Sparse-extend the file past the 10 MB limit without allocating
        // that much memory in the test process itself.
        file.set_len(MAX_CERTIFICATE_SIZE_BYTES + 1)
            .expect("extend file length");
        path
    }

    fn write_garbage_file(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create garbage file");
        file.write_all(b"not a pdf at all").expect("write garbage bytes");
        path
    }

    #[test]
    fn import_accepts_a_valid_pdf_and_updates_certificate_fields() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-cert-test-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "certificat-medical.pdf");
        let documents_root = temp_dir.join("app-data");

        let updated = import_child_medical_certificate(
            &conn,
            &documents_root,
            child.id,
            source.to_str().unwrap(),
        )
        .unwrap();

        assert_eq!(
            updated.medical_certificate_name.as_deref(),
            Some("certificat-medical.pdf")
        );
        let relative_path = updated.medical_certificate_path.unwrap();
        assert!(!Path::new(&relative_path).is_absolute(), "stored path must be relative");
        assert!(documents_root.join(&relative_path).exists(), "the copied PDF should exist on disk");

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_non_pdf_extension() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-cert-test-ext-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "certificate.docx");
        let documents_root = temp_dir.join("app-data");

        let result = import_child_medical_certificate(
            &conn,
            &documents_root,
            child.id,
            source.to_str().unwrap(),
        );
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_fake_pdf_with_the_right_extension_but_wrong_signature() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-cert-test-fake-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_garbage_file(&temp_dir, "fake.pdf");
        let documents_root = temp_dir.join("app-data");

        let result = import_child_medical_certificate(
            &conn,
            &documents_root,
            child.id,
            source.to_str().unwrap(),
        );
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_file_over_the_size_limit() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-cert-test-big-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_oversized_pdf(&temp_dir, "big.pdf");
        let documents_root = temp_dir.join("app-data");

        let result = import_child_medical_certificate(
            &conn,
            &documents_root,
            child.id,
            source.to_str().unwrap(),
        );
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_fails_cleanly_for_a_nonexistent_child() {
        let conn = setup_db();

        let temp_dir = std::env::temp_dir().join("creche-cert-test-no-child");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "certificate.pdf");
        let documents_root = temp_dir.join("app-data");

        let result = import_child_medical_certificate(
            &conn,
            &documents_root,
            999_999,
            source.to_str().unwrap(),
        );
        assert!(matches!(result, Err(AppError::NotFound(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn resolve_certificate_path_fails_cleanly_when_the_file_is_missing_on_disk() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        // Simulates a certificate recorded in SQLite whose file was deleted
        // (or never existed) on disk.
        child_repository::update_medical_certificate(
            &conn,
            child.id,
            "documents/children/999/medical-certificate.pdf",
            "certificate.pdf",
        )
        .unwrap();

        let documents_root = std::env::temp_dir().join("creche-cert-test-missing-file");
        let result = resolve_child_certificate_path(&conn, &documents_root, child.id);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn resolve_certificate_path_fails_cleanly_when_child_has_no_certificate() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let documents_root = std::env::temp_dir().join("creche-cert-test-none");
        let result = resolve_child_certificate_path(&conn, &documents_root, child.id);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }
}
