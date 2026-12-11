//! Employee profile photo handling (Phase 10.1.1). A parallel,
//! employee-scoped mirror of `photo_service.rs` — that file is
//! child-scoped throughout (`child_repository`, a hardcoded "children"
//! media subfolder) and belongs to the protected Children module, so
//! rather than modify it this file duplicates its private
//! decode/resize/encode helpers (the same documented tradeoff already
//! used repeatedly across this project — e.g. `escape_like`,
//! `validate_phone`). `read_image_preview` in `photo_service.rs`,
//! by contrast, *is* already `pub(crate)` and entity-agnostic (it only
//! ever touches a source path, never a child), so the frontend reuses
//! that existing command directly instead of a new one — see
//! `employees-api.ts`.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use crate::error::AppError;
use crate::models::employee::Employee;
use crate::repositories::employee_repository;

/// Extensions accepted for an employee photo — identical list to
/// `photo_service::SUPPORTED_EXTENSIONS`.
const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp"];

/// Same thumbnail-sized target as `photo_service::MAX_IMAGE_DIMENSION` —
/// the target hardware has a mechanical HDD (rule 6).
const MAX_IMAGE_DIMENSION: u32 = 600;

const JPEG_QUALITY: u8 = 82;

const MAX_SOURCE_FILE_BYTES: u64 = 20 * 1024 * 1024;

const MEDIA_DIR_NAME: &str = "media";
const EMPLOYEES_MEDIA_SUBDIR: &str = "employees";
const PROFILE_PHOTO_FILE_NAME: &str = "profile.jpg";

fn validate_supported_extension(path: &Path) -> Result<String, AppError> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase());

    match extension {
        Some(ext) if SUPPORTED_EXTENSIONS.contains(&ext.as_str()) => Ok(ext),
        _ => Err(AppError::Validation(
            "unsupported image format: expected JPG, JPEG, PNG or WEBP".to_string(),
        )),
    }
}

fn check_source_file_size(path: &Path) -> Result<(), AppError> {
    let metadata = fs::metadata(path).map_err(|err| {
        eprintln!("[employee_photo] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;

    if metadata.len() > MAX_SOURCE_FILE_BYTES {
        return Err(AppError::Validation(
            "the selected image is too large".to_string(),
        ));
    }

    Ok(())
}

fn decode_and_resize(source_path: &str) -> Result<image::RgbImage, AppError> {
    let path = Path::new(source_path);
    validate_supported_extension(path)?;
    check_source_file_size(path)?;

    let image = image::open(path).map_err(|err| {
        eprintln!("[employee_photo] failed to decode image: {err}");
        AppError::Validation("the selected file is not a valid image".to_string())
    })?;

    let (width, height) = image::GenericImageView::dimensions(&image);
    let resized = if width > MAX_IMAGE_DIMENSION || height > MAX_IMAGE_DIMENSION {
        image.resize(
            MAX_IMAGE_DIMENSION,
            MAX_IMAGE_DIMENSION,
            image::imageops::FilterType::Lanczos3,
        )
    } else {
        image
    };

    Ok(resized.to_rgb8())
}

fn encode_jpeg(image: &image::RgbImage) -> Result<Vec<u8>, AppError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    encoder.encode_image(image).map_err(|err| {
        eprintln!("[employee_photo] failed to encode image: {err}");
        AppError::Database("could not process the selected image".to_string())
    })?;
    Ok(bytes)
}

fn employee_media_dir(media_root: &Path, employee_id: i64) -> PathBuf {
    media_root
        .join(MEDIA_DIR_NAME)
        .join(EMPLOYEES_MEDIA_SUBDIR)
        .join(employee_id.to_string())
}

/// Verifies `employee_id` exists, decodes/resizes/re-encodes the image
/// at `source_path`, saves it under
/// `<media_root>/media/employees/<employee_id>/profile.jpg`, and updates
/// `employees.photo_path` to point at that file. The frontend never
/// chooses the destination path — it is always derived from
/// `employee_id` here, mirroring `photo_service::import_child_photo`.
pub(crate) fn import_employee_photo(
    conn: &Connection,
    media_root: &Path,
    employee_id: i64,
    source_path: &str,
) -> Result<Employee, AppError> {
    employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))?;

    let rgb_image = decode_and_resize(source_path)?;
    let jpeg_bytes = encode_jpeg(&rgb_image)?;

    let employee_dir = employee_media_dir(media_root, employee_id);
    fs::create_dir_all(&employee_dir).map_err(|err| {
        eprintln!("[employee_photo] failed to create media directory: {err}");
        AppError::Database("could not save the photo".to_string())
    })?;

    let dest_path = employee_dir.join(PROFILE_PHOTO_FILE_NAME);
    fs::write(&dest_path, &jpeg_bytes).map_err(|err| {
        eprintln!("[employee_photo] failed to write photo file: {err}");
        AppError::Database("could not save the photo".to_string())
    })?;

    let dest_path_str = dest_path.to_string_lossy().into_owned();
    employee_repository::update_photo_path(conn, employee_id, &dest_path_str)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))
}

/// Returns the already-saved profile photo for `employee_id` as a
/// base64 `data:` URL, or `Ok(None)` if that employee has no photo yet.
/// Employee-scoped read only, mirroring
/// `photo_service::get_child_photo_preview` — the frontend supplies
/// only an `employee_id`, never a path.
pub(crate) fn get_employee_photo_preview(
    conn: &Connection,
    employee_id: i64,
) -> Result<Option<String>, AppError> {
    use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
    use base64::Engine as _;

    let employee = employee_repository::get_employee_by_id(conn, employee_id)?
        .ok_or_else(|| AppError::NotFound(format!("employee {employee_id} not found")))?;

    let Some(photo_path) = employee.photo_path else {
        return Ok(None);
    };

    let bytes = fs::read(&photo_path).map_err(|err| {
        eprintln!("[employee_photo] failed to read stored photo for employee {employee_id}: {err}");
        AppError::Database("could not load the photo".to_string())
    })?;

    let encoded = BASE64_STANDARD.encode(bytes);
    Ok(Some(format!("data:image/jpeg;base64,{encoded}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repositories::employee_repository::NewEmployee;
    use crate::models::employee::{EmployeeStatus, EmployeeType};
    use image::{ImageBuffer, Rgb};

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

    fn write_test_image(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_pixel(10, 10, Rgb([200, 50, 50]));
        img.save(&path).expect("write test image");
        path
    }

    #[test]
    fn import_photo_saves_a_resized_jpeg_and_updates_photo_path() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-employee-photo-test-{}", employee.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_test_image(&temp_dir, "photo.png");
        let media_root = temp_dir.join("app-data");

        let updated = import_employee_photo(&conn, &media_root, employee.id, source.to_str().unwrap()).unwrap();

        let photo_path = updated.photo_path.expect("photo_path should be set");
        assert!(Path::new(&photo_path).is_absolute(), "employee photo path stays absolute, matching children");
        assert!(Path::new(&photo_path).exists(), "the resized JPEG should exist on disk");

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_photo_fails_cleanly_for_a_nonexistent_employee() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-employee-photo-test-no-employee");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_test_image(&temp_dir, "photo.png");
        let media_root = temp_dir.join("app-data");

        let result = import_employee_photo(&conn, &media_root, 999_999, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::NotFound(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn get_photo_preview_returns_none_when_no_photo_is_saved() {
        let conn = setup_db();
        let employee = insert_sample_employee(&conn);

        let preview = get_employee_photo_preview(&conn, employee.id).unwrap();
        assert!(preview.is_none());
    }

    #[test]
    fn get_photo_preview_fails_cleanly_for_a_nonexistent_employee() {
        let conn = setup_db();
        let result = get_employee_photo_preview(&conn, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }
}
