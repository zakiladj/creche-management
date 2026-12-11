//! Invoice / supporting-document attachments for charges (Phase 18).
//! Follows the established medical-certificate pattern
//! (`certificate_service.rs`): the frontend only ever supplies a
//! `source_path` picked through the native dialog plus an `expense_id`;
//! Rust validates the file, copies it under
//! `<app-local-data-dir>/documents/expenses/<expense_id>/`, and SQLite
//! stores only a *relative* path plus the original file name — never
//! file contents, never an absolute path. Because the destination is
//! under `documents/`, the existing backup/restore pipeline
//! (`ATTACHMENT_ROOT_DIRS`) already includes these files with no change.
//!
//! Ordering is chosen so the database can never point at a missing
//! file: on attach/replace, the new file is fully written first, then
//! the row is updated, and only then is the previous file removed (and
//! if the row update fails, the new file is removed instead); on
//! removal, the row is cleared first and the file deleted afterwards (a
//! leftover orphan file is harmless, a dangling row is not).
#![allow(dead_code)]

use std::fs;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::expense::Expense;
use crate::repositories::expense_repository;
use crate::services::expense_service;

const MAX_INVOICE_SIZE_BYTES: u64 = 10 * 1024 * 1024;
const DOCUMENTS_DIR_NAME: &str = "documents";
const EXPENSES_SUBDIR: &str = "expenses";
const MAX_DISPLAY_NAME_LENGTH: usize = 120;

const PDF_SIGNATURE: &[u8] = b"%PDF-";
const JPEG_SIGNATURE: &[u8] = &[0xFF, 0xD8, 0xFF];
const PNG_SIGNATURE: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InvoiceKind {
    Pdf,
    Jpeg,
    Png,
}

impl InvoiceKind {
    fn from_extension(path: &Path) -> Option<Self> {
        let extension = path.extension()?.to_str()?.to_ascii_lowercase();
        match extension.as_str() {
            "pdf" => Some(InvoiceKind::Pdf),
            "jpg" | "jpeg" => Some(InvoiceKind::Jpeg),
            "png" => Some(InvoiceKind::Png),
            _ => None,
        }
    }

    fn stored_extension(&self) -> &'static str {
        match self {
            InvoiceKind::Pdf => "pdf",
            InvoiceKind::Jpeg => "jpg",
            InvoiceKind::Png => "png",
        }
    }

    fn signature(&self) -> &'static [u8] {
        match self {
            InvoiceKind::Pdf => PDF_SIGNATURE,
            InvoiceKind::Jpeg => JPEG_SIGNATURE,
            InvoiceKind::Png => PNG_SIGNATURE,
        }
    }
}

/// Extension *and* leading-bytes check — a renamed non-image/non-PDF
/// file is rejected, never trusted on its extension alone.
fn validate_source(source: &Path) -> Result<InvoiceKind, AppError> {
    if !source.is_file() {
        return Err(AppError::Validation("the selected file could not be found".to_string()));
    }
    let kind = InvoiceKind::from_extension(source)
        .ok_or_else(|| AppError::Validation("unsupported file format: expected a PDF, JPG or PNG".to_string()))?;

    let metadata = fs::metadata(source).map_err(|err| {
        eprintln!("[expense] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;
    if metadata.len() > MAX_INVOICE_SIZE_BYTES {
        return Err(AppError::Validation("the selected file exceeds the maximum size of 10 MB".to_string()));
    }

    let signature = kind.signature();
    let mut file = fs::File::open(source).map_err(|err| {
        eprintln!("[expense] failed to open source file: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;
    let mut header = vec![0u8; signature.len()];
    file.read_exact(&mut header)
        .map_err(|_| AppError::Validation("the selected file is not a valid PDF, JPG or PNG".to_string()))?;
    if header != signature {
        return Err(AppError::Validation("the selected file is not a valid PDF, JPG or PNG".to_string()));
    }
    Ok(kind)
}

/// The original file name only, control characters stripped and
/// length-capped — safe to store and display; never the source path.
fn display_name(source: &Path, kind: InvoiceKind) -> String {
    let raw = source.file_name().and_then(|name| name.to_str()).unwrap_or("");
    let cleaned: String = raw.chars().filter(|c| !c.is_control()).take(MAX_DISPLAY_NAME_LENGTH).collect();
    if cleaned.trim().is_empty() { format!("facture.{}", kind.stored_extension()) } else { cleaned }
}

fn expense_dir(data_root: &Path, expense_id: i64) -> PathBuf {
    data_root.join(DOCUMENTS_DIR_NAME).join(EXPENSES_SUBDIR).join(expense_id.to_string())
}

fn relative_path(expense_id: i64, stored_file_name: &str) -> String {
    format!("{DOCUMENTS_DIR_NAME}/{EXPENSES_SUBDIR}/{expense_id}/{stored_file_name}")
}

/// Resolves a *stored* relative path to an absolute one, refusing
/// anything that is not exactly `documents/expenses/<id>/<file>` made
/// only of plain components — an absolute path, `..`, or a path for a
/// different expense can never be read back, even if a row were
/// tampered with.
fn safe_absolute_path(data_root: &Path, expense_id: i64, stored_relative: &str) -> Result<PathBuf, AppError> {
    let relative = Path::new(stored_relative);
    let components: Vec<_> = relative.components().collect();
    let expected_id = expense_id.to_string();
    let well_formed = components.len() == 4
        && components.iter().all(|component| matches!(component, Component::Normal(_)))
        && components[0].as_os_str() == DOCUMENTS_DIR_NAME
        && components[1].as_os_str() == EXPENSES_SUBDIR
        && components[2].as_os_str() == expected_id.as_str();
    if !well_formed {
        eprintln!("[expense] refusing malformed stored invoice path for expense {expense_id}");
        return Err(AppError::Validation("the invoice is no longer available".to_string()));
    }
    Ok(data_root.join(relative))
}

fn unique_stored_name(kind: InvoiceKind) -> String {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    format!("invoice-{nanos}.{}", kind.stored_extension())
}

/// Attaches (or replaces) a charge's invoice. Only an `ACTIVE` charge
/// can be modified.
pub(crate) fn attach_invoice(conn: &Connection, data_root: &Path, expense_id: i64, source_path: &str) -> Result<Expense, AppError> {
    let expense = expense_service::get_expense(conn, expense_id)?;
    expense_service::require_active(&expense)?;

    let source = Path::new(source_path);
    let kind = validate_source(source)?;
    let name = display_name(source, kind);

    let previous = expense_repository::get_attachment(conn, expense_id)?;

    let dir = expense_dir(data_root, expense_id);
    fs::create_dir_all(&dir).map_err(|err| {
        eprintln!("[expense] failed to create invoice directory: {err}");
        AppError::Database("could not save the invoice".to_string())
    })?;

    let stored_name = unique_stored_name(kind);
    let final_path = dir.join(&stored_name);
    let part_path = dir.join(format!("{stored_name}.part"));
    fs::copy(source, &part_path).map_err(|err| {
        eprintln!("[expense] failed to copy invoice: {err}");
        let _ = fs::remove_file(&part_path);
        AppError::Database("could not save the invoice".to_string())
    })?;
    fs::rename(&part_path, &final_path).map_err(|err| {
        eprintln!("[expense] failed to finalize invoice copy: {err}");
        let _ = fs::remove_file(&part_path);
        AppError::Database("could not save the invoice".to_string())
    })?;

    let stored_relative = relative_path(expense_id, &stored_name);
    if let Err(err) = expense_repository::set_attachment(conn, expense_id, Some((&stored_relative, &name))) {
        eprintln!("[expense] failed to record invoice metadata: {err}");
        let _ = fs::remove_file(&final_path);
        return Err(AppError::Database("could not save the invoice".to_string()));
    }

    if let Some((old_relative, _)) = previous {
        if let Ok(old_absolute) = safe_absolute_path(data_root, expense_id, &old_relative) {
            let _ = fs::remove_file(old_absolute);
        }
    }

    expense_service::get_expense(conn, expense_id)
}

/// Removes a charge's invoice: row first, file second.
pub(crate) fn remove_invoice(conn: &Connection, data_root: &Path, expense_id: i64) -> Result<Expense, AppError> {
    let expense = expense_service::get_expense(conn, expense_id)?;
    expense_service::require_active(&expense)?;

    let previous = expense_repository::get_attachment(conn, expense_id)?;
    let Some((old_relative, _)) = previous else {
        return Err(AppError::Validation("this expense has no invoice attached".to_string()));
    };

    expense_repository::set_attachment(conn, expense_id, None)?;
    if let Ok(old_absolute) = safe_absolute_path(data_root, expense_id, &old_relative) {
        if let Err(err) = fs::remove_file(&old_absolute) {
            eprintln!("[expense] failed to delete removed invoice file: {err}");
        }
    }
    expense_service::get_expense(conn, expense_id)
}

/// Resolves the on-disk invoice of `expense_id` (and its display name)
/// for the open/save commands. Allowed for cancelled charges too —
/// viewing history is not a modification.
pub(crate) fn resolve_invoice_path(conn: &Connection, data_root: &Path, expense_id: i64) -> Result<(PathBuf, String), AppError> {
    expense_service::get_expense(conn, expense_id)?;
    let (stored_relative, name) = expense_repository::get_attachment(conn, expense_id)?
        .ok_or_else(|| AppError::Validation("this expense has no invoice attached".to_string()))?;
    let absolute = safe_absolute_path(data_root, expense_id, &stored_relative)?;
    if !absolute.is_file() {
        return Err(AppError::Validation("the invoice is no longer available".to_string()));
    }
    Ok((absolute, name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::expense_service::{self, ExpenseInput};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn temp_dir(name: &str) -> PathBuf {
        let path = std::env::temp_dir().join(format!(
            "creche-expense-test-{name}-{}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        fs::create_dir_all(&path).unwrap();
        path
    }

    fn new_expense(conn: &Connection) -> Expense {
        expense_service::create_expense(
            conn,
            ExpenseInput {
                category_id: 6,
                expense_date: "2026-03-01".to_string(),
                amount: 100.0,
                label: "Loyer".to_string(),
                supplier: None,
                invoice_number: None,
                notes: None,
                payment_method: None,
            },
        )
        .unwrap()
    }

    fn write_file(dir: &Path, name: &str, bytes: &[u8]) -> String {
        let path = dir.join(name);
        fs::write(&path, bytes).unwrap();
        path.to_string_lossy().into_owned()
    }

    const PDF_BYTES: &[u8] = b"%PDF-1.4 fake invoice";
    const JPG_BYTES: &[u8] = &[0xFF, 0xD8, 0xFF, 0xE0, 0, 1, 2, 3];
    const PNG_BYTES: &[u8] = &[0x89, 0x50, 0x4E, 0x47, 0x0D, 0x0A, 0x1A, 0x0A, 0, 0];

    fn files_in_expense_dir(root: &Path, expense_id: i64) -> Vec<String> {
        let dir = expense_dir(root, expense_id);
        if !dir.exists() {
            return vec![];
        }
        fs::read_dir(dir).unwrap().flatten().map(|entry| entry.file_name().to_string_lossy().into_owned()).collect()
    }

    #[test]
    fn attaches_a_valid_pdf_jpg_and_png() {
        let conn = setup_db();
        let root = temp_dir("valid-root");
        let source = temp_dir("valid-source");
        for (name, bytes) in [("facture.pdf", PDF_BYTES), ("photo.JPG", JPG_BYTES), ("scan.jpeg", JPG_BYTES), ("scan.png", PNG_BYTES)] {
            let expense = new_expense(&conn);
            let path = write_file(&source, name, bytes);
            let updated = attach_invoice(&conn, &root, expense.id, &path).unwrap();
            assert!(updated.has_attachment, "{name} must attach");
            assert_eq!(updated.attachment_name.as_deref(), Some(name));
            let (absolute, display) = resolve_invoice_path(&conn, &root, expense.id).unwrap();
            assert!(absolute.is_file());
            assert_eq!(display, name);
            assert!(absolute.starts_with(root.join("documents").join("expenses").join(expense.id.to_string())));
        }
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn rejects_unsupported_extension_renamed_files_and_missing_sources() {
        let conn = setup_db();
        let root = temp_dir("reject-root");
        let source = temp_dir("reject-source");
        let expense = new_expense(&conn);

        let txt = write_file(&source, "notes.txt", b"hello");
        let fake_pdf = write_file(&source, "fake.pdf", b"not really a pdf");
        let fake_png = write_file(&source, "fake.png", PDF_BYTES);
        assert!(matches!(attach_invoice(&conn, &root, expense.id, &txt), Err(AppError::Validation(_))));
        assert!(matches!(attach_invoice(&conn, &root, expense.id, &fake_pdf), Err(AppError::Validation(_))), "extension alone is never trusted");
        assert!(matches!(attach_invoice(&conn, &root, expense.id, &fake_png), Err(AppError::Validation(_))));
        assert!(matches!(attach_invoice(&conn, &root, expense.id, "/definitely/not/here.pdf"), Err(AppError::Validation(_))));

        assert!(files_in_expense_dir(&root, expense.id).is_empty(), "a rejected file must leave nothing on disk");
        assert!(!expense_service::get_expense(&conn, expense.id).unwrap().has_attachment, "nor in the database");
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn rejects_an_oversized_file() {
        let conn = setup_db();
        let root = temp_dir("big-root");
        let source = temp_dir("big-source");
        let expense = new_expense(&conn);
        let mut bytes = PDF_BYTES.to_vec();
        bytes.resize(MAX_INVOICE_SIZE_BYTES as usize + 1, 0);
        let path = write_file(&source, "huge.pdf", &bytes);

        assert!(matches!(attach_invoice(&conn, &root, expense.id, &path), Err(AppError::Validation(_))));
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn replacing_keeps_exactly_one_file_and_the_new_content() {
        let conn = setup_db();
        let root = temp_dir("replace-root");
        let source = temp_dir("replace-source");
        let expense = new_expense(&conn);
        attach_invoice(&conn, &root, expense.id, &write_file(&source, "v1.pdf", PDF_BYTES)).unwrap();
        let first = resolve_invoice_path(&conn, &root, expense.id).unwrap().0;

        attach_invoice(&conn, &root, expense.id, &write_file(&source, "v2.png", PNG_BYTES)).unwrap();
        let (second, name) = resolve_invoice_path(&conn, &root, expense.id).unwrap();

        assert_eq!(name, "v2.png");
        assert!(!first.exists(), "the replaced file must be cleaned up");
        assert_eq!(fs::read(&second).unwrap(), PNG_BYTES);
        assert_eq!(files_in_expense_dir(&root, expense.id).len(), 1);
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn removing_clears_the_row_and_the_file() {
        let conn = setup_db();
        let root = temp_dir("remove-root");
        let source = temp_dir("remove-source");
        let expense = new_expense(&conn);
        attach_invoice(&conn, &root, expense.id, &write_file(&source, "v1.pdf", PDF_BYTES)).unwrap();

        let updated = remove_invoice(&conn, &root, expense.id).unwrap();

        assert!(!updated.has_attachment);
        assert!(files_in_expense_dir(&root, expense.id).is_empty());
        assert!(matches!(resolve_invoice_path(&conn, &root, expense.id), Err(AppError::Validation(_))));
        assert!(matches!(remove_invoice(&conn, &root, expense.id), Err(AppError::Validation(_))), "nothing left to remove");
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn a_missing_file_on_disk_is_reported_clearly_not_as_a_crash() {
        let conn = setup_db();
        let root = temp_dir("missing-root");
        let source = temp_dir("missing-source");
        let expense = new_expense(&conn);
        attach_invoice(&conn, &root, expense.id, &write_file(&source, "v1.pdf", PDF_BYTES)).unwrap();
        let (absolute, _) = resolve_invoice_path(&conn, &root, expense.id).unwrap();
        fs::remove_file(absolute).unwrap();

        match resolve_invoice_path(&conn, &root, expense.id) {
            Err(AppError::Validation(message)) => assert!(message.contains("no longer available")),
            other => panic!("expected a clear validation error, got {other:?}"),
        }
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn a_tampered_stored_path_is_never_resolved() {
        let conn = setup_db();
        let root = temp_dir("tamper-root");
        let expense = new_expense(&conn);
        for bad in [
            "../../../etc/passwd",
            "/etc/passwd",
            "documents/expenses/999/invoice-1.pdf",
            "documents/expenses/../expenses/1/x.pdf",
            "documents/children/1/medical-certificate.pdf",
            "C:\\Windows\\win.ini",
        ] {
            conn.execute(
                "UPDATE financial_transactions SET invoice_attachment_path = ?1, invoice_attachment_name = 'x.pdf' WHERE id = ?2",
                rusqlite::params![bad, expense.id],
            )
            .unwrap();
            assert!(resolve_invoice_path(&conn, &root, expense.id).is_err(), "stored path '{bad}' must be refused");
        }
        fs::remove_dir_all(&root).ok();
    }

    #[test]
    fn a_cancelled_expense_cannot_have_its_invoice_changed_but_can_still_be_viewed() {
        let conn = setup_db();
        let root = temp_dir("cancelled-root");
        let source = temp_dir("cancelled-source");
        let expense = new_expense(&conn);
        attach_invoice(&conn, &root, expense.id, &write_file(&source, "v1.pdf", PDF_BYTES)).unwrap();
        expense_service::cancel_expense(&conn, expense.id).unwrap();

        assert!(matches!(attach_invoice(&conn, &root, expense.id, &write_file(&source, "v2.pdf", PDF_BYTES)), Err(AppError::Validation(_))));
        assert!(matches!(remove_invoice(&conn, &root, expense.id), Err(AppError::Validation(_))));
        assert!(resolve_invoice_path(&conn, &root, expense.id).is_ok(), "viewing history is not a modification");
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn a_revenue_transaction_id_can_never_receive_an_invoice() {
        let conn = setup_db();
        let root = temp_dir("revenue-root");
        let source = temp_dir("revenue-source");
        conn.execute(
            "INSERT INTO financial_transactions (type, category_id, amount, entry_date, source_type, source_id, created_at, updated_at)
             VALUES ('REVENUE', 1, 5000.0, '2026-03-01', 'CHILD_SUBSCRIPTION', 7, 'x', 'x')",
            [],
        )
        .unwrap();
        let revenue_id: i64 = conn.query_row("SELECT id FROM financial_transactions", [], |row| row.get(0)).unwrap();
        assert!(matches!(attach_invoice(&conn, &root, revenue_id, &write_file(&source, "v.pdf", PDF_BYTES)), Err(AppError::NotFound(_))));
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn stored_names_are_generated_and_windows_safe_while_the_display_name_keeps_accents() {
        let conn = setup_db();
        let root = temp_dir("names-root");
        let source = temp_dir("names-source");
        let expense = new_expense(&conn);
        let path = write_file(&source, "Facture électricité été.pdf", PDF_BYTES);

        let updated = attach_invoice(&conn, &root, expense.id, &path).unwrap();

        assert_eq!(updated.attachment_name.as_deref(), Some("Facture électricité été.pdf"));
        let on_disk = files_in_expense_dir(&root, expense.id);
        assert_eq!(on_disk.len(), 1);
        assert!(on_disk[0].starts_with("invoice-") && on_disk[0].ends_with(".pdf"));
        assert!(on_disk[0].chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.'), "no character that Windows forbids or mangles");
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }

    #[test]
    fn the_expense_json_never_exposes_the_stored_path() {
        let conn = setup_db();
        let root = temp_dir("json-root");
        let source = temp_dir("json-source");
        let expense = new_expense(&conn);
        let updated = attach_invoice(&conn, &root, expense.id, &write_file(&source, "v.pdf", PDF_BYTES)).unwrap();
        let json = serde_json::to_string(&updated).unwrap();
        assert!(!json.contains("documents/"), "only the display name may cross the IPC boundary: {json}");
        assert!(!json.contains("invoice-"));
        fs::remove_dir_all(&root).ok();
        fs::remove_dir_all(&source).ok();
    }
}
