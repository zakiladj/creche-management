//! Employee identity-document/diploma handling (Phase 10.1.1). A
//! parallel, employee-scoped mirror of `certificate_service.rs` — that
//! file is child-scoped throughout (`child_repository`, a hardcoded
//! "children" documents subfolder) and belongs to the protected
//! Children module, so rather than modify it this file duplicates its
//! private validation helpers (the same documented tradeoff already
//! used repeatedly across this project). Two document fields
//! (`identity_document`, `diploma`) share the exact same shape, so
//! instead of duplicating the copy/validate logic twice, one private
//! `import_document` helper is parameterized by destination file name
//! and a repository-setter function pointer.

use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::employee::Employee;
use crate::repositories::employee_repository;

/// Same cap as `certificate_service::MAX_CERTIFICATE_SIZE_BYTES`.
const MAX_DOCUMENT_SIZE_BYTES: u64 = 10 * 1024 * 1024;

const PDF_SIGNATURE: &[u8] = b"%PDF-";

const DOCUMENTS_DIR_NAME: &str = "documents";
const EMPLOYEES_DOCUMENTS_SUBDIR: &str = "employees";
const IDENTITY_DOCUMENT_FILE_NAME: &str = "identity-document.pdf";
const DIPLOMA_FILE_NAME: &str = "diploma.pdf";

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

fn validate_pdf_signature(path: &Path) -> Result<(), AppError> {
    let invalid = || AppError::Validation("the selected file is not a valid PDF".to_string());

    let mut file = fs::File::open(path).map_err(|err| {
        eprintln!("[employee_document] failed to open source file: {err}");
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
        eprintln!("[employee_document] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be found".to_string())
    })?;

    if metadata.len() > MAX_DOCUMENT_SIZE_BYTES {
        return Err(AppError::Validation(
            "the selected file exceeds the maximum size of 10 MB".to_string(),
        ));
    }

    Ok(())
}

fn original_file_name(path: &Path, fallback: &str) -> String {
    path.file_name()
        .and_then(|name| name.to_str())
        .map(|name| name.to_string())
        .unwrap_or_else(|| fallback.to_string())
}

fn employee_documents_dir(documents_root: &Path, employee_id: i64) -> PathBuf {
    documents_root
        .join(DOCUMENTS_DIR_NAME)
        .join(EMPLOYEES_DOCUMENTS_SUBDIR)
        .join(employee_id.to_string())
}

/// Shared implementation for both `import_employee_identity_document`
/// and `import_employee_diploma`: verifies `employee_id` exists,
/// validates the source file (exists, PDF extension + `%PDF-`
/// signature, size <= 10 MB), copies it to
/// `<documents_root>/documents/employees/<employee_id>/<dest_file_name>`,
/// and records a path *relative* to `documents_root` plus the original
/// file name via `update` (rule 68 — never absolute, so a fetched
/// `Employee` never leaks local filesystem structure).
fn import_document(
    conn: &Connection,
    documents_root: &Path,
    employee_id: i64,
    source_path: &str,
    dest_file_name: &str,
    update: fn(&Connection, i64, &str, &str) -> rusqlite::Result<Option<Employee>>,
) -> Result<Employee, AppError> {
    employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))?;

    let source = Path::new(source_path);
    if !source.exists() {
        return Err(AppError::Validation(
            "the selected file could not be found".to_string(),
        ));
    }

    validate_pdf_extension(source)?;
    validate_pdf_signature(source)?;
    validate_size(source)?;

    let original_name = original_file_name(source, dest_file_name);

    let employee_dir = employee_documents_dir(documents_root, employee_id);
    fs::create_dir_all(&employee_dir).map_err(|err| {
        eprintln!("[employee_document] failed to create documents directory: {err}");
        AppError::Database("could not save the document".to_string())
    })?;

    let dest_path = employee_dir.join(dest_file_name);
    fs::copy(source, &dest_path).map_err(|err| {
        eprintln!("[employee_document] failed to copy document file: {err}");
        AppError::Database("could not save the document".to_string())
    })?;

    let relative_path = Path::new(DOCUMENTS_DIR_NAME)
        .join(EMPLOYEES_DOCUMENTS_SUBDIR)
        .join(employee_id.to_string())
        .join(dest_file_name)
        .to_string_lossy()
        .into_owned();

    update(conn, employee_id, &relative_path, &original_name)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))
}

pub(crate) fn import_employee_identity_document(
    conn: &Connection,
    documents_root: &Path,
    employee_id: i64,
    source_path: &str,
) -> Result<Employee, AppError> {
    import_document(
        conn,
        documents_root,
        employee_id,
        source_path,
        IDENTITY_DOCUMENT_FILE_NAME,
        employee_repository::update_identity_document,
    )
}

pub(crate) fn import_employee_diploma(
    conn: &Connection,
    documents_root: &Path,
    employee_id: i64,
    source_path: &str,
) -> Result<Employee, AppError> {
    import_document(
        conn,
        documents_root,
        employee_id,
        source_path,
        DIPLOMA_FILE_NAME,
        employee_repository::update_diploma_document,
    )
}

fn resolve_document_path(
    documents_root: &Path,
    employee_id: i64,
    relative_path: Option<String>,
    not_found_message: &str,
) -> Result<PathBuf, AppError> {
    let relative_path = relative_path.ok_or_else(|| AppError::NotFound(not_found_message.to_string()))?;

    let absolute_path = documents_root.join(&relative_path);
    if !absolute_path.exists() {
        eprintln!("[employee_document] stored document file is missing on disk for employee {employee_id}");
        return Err(AppError::NotFound(
            "the document file could not be found".to_string(),
        ));
    }

    Ok(absolute_path)
}

/// Resolves the absolute path to `employee_id`'s saved identity
/// document, for the `open_employee_identity_document_command` only.
/// Never accepts a path from the frontend — only an `employee_id`.
pub(crate) fn resolve_employee_identity_document_path(
    conn: &Connection,
    documents_root: &Path,
    employee_id: i64,
) -> Result<PathBuf, AppError> {
    let employee = employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))?;

    resolve_document_path(
        documents_root,
        employee_id,
        employee.identity_document_path,
        &format!("employee {employee_id} has no identity document"),
    )
}

/// Same as `resolve_employee_identity_document_path`, for the diploma.
pub(crate) fn resolve_employee_diploma_path(
    conn: &Connection,
    documents_root: &Path,
    employee_id: i64,
) -> Result<PathBuf, AppError> {
    let employee = employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))?;

    resolve_document_path(
        documents_root,
        employee_id,
        employee.diploma_path,
        &format!("employee {employee_id} has no diploma"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use crate::repositories::employee_repository::NewEmployee;
    use std::io::Write;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn insert_sample_employee(conn: &Connection) -> Employee {
        employee_repository::create_employee(
            conn,
            &NewEmployee {
                first_name: "Sara".to_string(),
                last_name: "Ben".to_string(),
                phone: "0550000000".to_string(),
                secondary_phone: None,
                email: None,
                address: None,
                employee_type: EmployeeType::Teacher,
                status: EmployeeStatus::Active,
                barcode_code: None,
                salary: None,
                level: None,
                hire_date: None,
            },
        )
        .expect("insert sample employee")
    }

    fn write_valid_pdf(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create test pdf");
        file.write_all(b"%PDF-1.7\n%mock pdf content for tests\n")
            .expect("write pdf bytes");
        path
    }

    fn write_garbage_file(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create garbage file");
        file.write_all(b"not a pdf at all").expect("write garbage bytes");
        path
    }

    #[test]
    fn import_identity_document_accepts_a_valid_pdf() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-doc-test-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "carte-identite.pdf");
        let documents_root = temp_dir.join("app-data");

        let updated =
            import_employee_identity_document(&conn, &documents_root, employee.id, source.to_str().unwrap()).unwrap();

        assert_eq!(updated.identity_document_name.as_deref(), Some("carte-identite.pdf"));
        let relative_path = updated.identity_document_path.unwrap();
        assert!(!Path::new(&relative_path).is_absolute(), "stored path must be relative");
        assert!(documents_root.join(&relative_path).exists());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_diploma_accepts_a_valid_pdf_and_does_not_collide_with_identity_document() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-doc-test-diploma-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let identity_source = write_valid_pdf(&temp_dir, "identity.pdf");
        let diploma_source = write_valid_pdf(&temp_dir, "diplome.pdf");
        let documents_root = temp_dir.join("app-data");

        import_employee_identity_document(&conn, &documents_root, employee.id, identity_source.to_str().unwrap())
            .unwrap();
        let updated =
            import_employee_diploma(&conn, &documents_root, employee.id, diploma_source.to_str().unwrap()).unwrap();

        assert_eq!(updated.diploma_name.as_deref(), Some("diplome.pdf"));
        assert_ne!(updated.identity_document_path, updated.diploma_path);
        assert!(documents_root.join(updated.identity_document_path.unwrap()).exists());
        assert!(documents_root.join(updated.diploma_path.unwrap()).exists());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_non_pdf_extension() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-doc-test-ext-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "diploma.docx");
        let documents_root = temp_dir.join("app-data");

        let result = import_employee_diploma(&conn, &documents_root, employee.id, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_fake_pdf_with_the_right_extension_but_wrong_signature() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-doc-test-fake-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_garbage_file(&temp_dir, "fake.pdf");
        let documents_root = temp_dir.join("app-data");

        let result = import_employee_identity_document(&conn, &documents_root, employee.id, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_fails_cleanly_for_a_nonexistent_employee() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-employee-doc-test-no-employee");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "diploma.pdf");
        let documents_root = temp_dir.join("app-data");

        let result = import_employee_diploma(&conn, &documents_root, 999_999, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::NotFound(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn resolve_identity_document_path_fails_cleanly_when_none_is_saved() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);
        let documents_root = std::env::temp_dir().join("creche-employee-doc-test-none");

        let result = resolve_employee_identity_document_path(&conn, &documents_root, employee.id);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn resolve_diploma_path_returns_the_absolute_path_once_saved() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-doc-test-resolve-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_valid_pdf(&temp_dir, "diplome.pdf");
        let documents_root = temp_dir.join("app-data");

        import_employee_diploma(&conn, &documents_root, employee.id, source.to_str().unwrap()).unwrap();
        let resolved = resolve_employee_diploma_path(&conn, &documents_root, employee.id).unwrap();

        assert!(resolved.exists());
        assert!(resolved.is_absolute());

        fs::remove_dir_all(&temp_dir).ok();
    }
}
