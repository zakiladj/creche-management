use std::fs;
use std::path::{Path, PathBuf};

use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
use base64::Engine as _;
use image::GenericImageView;
use rusqlite::Connection;

use crate::error::AppError;
use crate::models::child::Child;
use crate::repositories::child_repository;

/// Extensions accepted for a child photo. Matched case-insensitively against
/// the source file's extension; content is still decoded afterwards, so a
/// renamed non-image file is still rejected.
const SUPPORTED_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp"];

/// The stored profile image's longest side, in pixels. Small on purpose:
/// this is a thumbnail-sized profile photo, not an archival copy, and the
/// target machine has a mechanical HDD.
const MAX_IMAGE_DIMENSION: u32 = 600;

/// JPEG quality for the saved/preview copy — visually clean, still compact.
const JPEG_QUALITY: u8 = 82;

/// Guards against reading an absurdly large source file into memory before
/// we even know it decodes. 20 MB comfortably covers a full-resolution
/// phone photo.
const MAX_SOURCE_FILE_BYTES: u64 = 20 * 1024 * 1024;

const MEDIA_DIR_NAME: &str = "media";
const CHILDREN_MEDIA_SUBDIR: &str = "children";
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
        eprintln!("[photo] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;

    if metadata.len() > MAX_SOURCE_FILE_BYTES {
        return Err(AppError::Validation(
            "the selected image is too large".to_string(),
        ));
    }

    Ok(())
}

/// Validates, decodes, and downsizes a source image, preserving aspect
/// ratio so the longest side is at most `MAX_IMAGE_DIMENSION`. Shared by
/// both the real import (which then saves the result to disk) and the
/// ephemeral preview (which only base64-encodes it for display).
fn decode_and_resize(source_path: &str) -> Result<image::RgbImage, AppError> {
    let path = Path::new(source_path);
    validate_supported_extension(path)?;
    check_source_file_size(path)?;

    let image = image::open(path).map_err(|err| {
        eprintln!("[photo] failed to decode image: {err}");
        AppError::Validation("the selected file is not a valid image".to_string())
    })?;

    let (width, height) = image.dimensions();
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

/// Encodes an RGB image as a JPEG byte buffer at `JPEG_QUALITY`. JPEG has no
/// alpha channel, hence `RgbImage` (not `RgbaImage`) throughout this module.
fn encode_jpeg(image: &image::RgbImage) -> Result<Vec<u8>, AppError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    encoder
        .encode_image(image)
        .map_err(|err| {
            eprintln!("[photo] failed to encode image: {err}");
            AppError::Database("could not process the selected image".to_string())
        })?;
    Ok(bytes)
}

fn child_media_dir(media_root: &Path, child_id: i64) -> PathBuf {
    media_root
        .join(MEDIA_DIR_NAME)
        .join(CHILDREN_MEDIA_SUBDIR)
        .join(child_id.to_string())
}

/// Verifies `child_id` exists, decodes/resizes/re-encodes the image at
/// `source_path`, saves it under
/// `<media_root>/media/children/<child_id>/profile.jpg`, and updates
/// `children.photo_path` to point at that file. The frontend never chooses
/// the destination path — it is always derived from `child_id` here.
pub(crate) fn import_child_photo(
    conn: &Connection,
    media_root: &Path,
    child_id: i64,
    source_path: &str,
) -> Result<Child, AppError> {
    child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))?;

    let rgb_image = decode_and_resize(source_path)?;
    let jpeg_bytes = encode_jpeg(&rgb_image)?;

    let child_dir = child_media_dir(media_root, child_id);
    fs::create_dir_all(&child_dir).map_err(|err| {
        eprintln!("[photo] failed to create media directory: {err}");
        AppError::Database("could not save the photo".to_string())
    })?;

    let dest_path = child_dir.join(PROFILE_PHOTO_FILE_NAME);
    fs::write(&dest_path, &jpeg_bytes).map_err(|err| {
        eprintln!("[photo] failed to write photo file: {err}");
        AppError::Database("could not save the photo".to_string())
    })?;

    let dest_path_str = dest_path.to_string_lossy().into_owned();
    child_repository::update_photo_path(conn, child_id, &dest_path_str)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

/// Produces a small, ephemeral `data:` URL for previewing a picked image
/// before it is attached to a child. Reuses the same resize/encode pipeline
/// as the real import, so the preview matches what would actually be
/// saved and never ships a multi-megabyte original over IPC. Never written
/// to SQLite or disk — display-only, held in React state until submit.
pub(crate) fn read_image_preview(source_path: &str) -> Result<String, AppError> {
    let rgb_image = decode_and_resize(source_path)?;
    let jpeg_bytes = encode_jpeg(&rgb_image)?;
    let encoded = BASE64_STANDARD.encode(jpeg_bytes);
    Ok(format!("data:image/jpeg;base64,{encoded}"))
}

/// Returns the already-saved profile photo for `child_id` as a base64
/// `data:` URL, or `Ok(None)` if that child has no photo yet. This is a
/// child-scoped read only: the path it reads is always the one already
/// recorded in `children.photo_path` for the given id, resolved entirely
/// server-side — the frontend supplies only a `child_id`, never a path, so
/// this can never be used to read an arbitrary file.
pub(crate) fn get_child_photo_preview(
    conn: &Connection,
    child_id: i64,
) -> Result<Option<String>, AppError> {
    let child = child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))?;

    let Some(photo_path) = child.photo_path else {
        return Ok(None);
    };

    let bytes = fs::read(&photo_path).map_err(|err| {
        eprintln!("[photo] failed to read stored photo for child {child_id}: {err}");
        AppError::Database("could not load the photo".to_string())
    })?;

    let encoded = BASE64_STANDARD.encode(bytes);
    Ok(Some(format!("data:image/jpeg;base64,{encoded}")))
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

    /// Writes a tiny valid PNG (1x1 pixel) to a temp file and returns its path.
    fn write_sample_png(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let img = image::RgbImage::from_pixel(4, 4, image::Rgb([200, 50, 50]));
        image::DynamicImage::ImageRgb8(img)
            .save(&path)
            .expect("save sample png");
        path
    }

    fn write_garbage_file(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let mut file = fs::File::create(&path).expect("create garbage file");
        file.write_all(b"not an image").expect("write garbage bytes");
        path
    }

    #[test]
    fn import_updates_child_photo_path() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-photo-test-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_png(&temp_dir, "source.png");
        let media_root = temp_dir.join("app-data");

        let updated =
            import_child_photo(&conn, &media_root, child.id, source.to_str().unwrap()).unwrap();

        assert!(updated.photo_path.is_some());
        let stored_path = PathBuf::from(updated.photo_path.unwrap());
        assert!(stored_path.exists(), "the resized photo file should exist on disk");

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_unsupported_extension() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-photo-test-ext-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_garbage_file(&temp_dir, "document.pdf");
        let media_root = temp_dir.join("app-data");

        let result = import_child_photo(&conn, &media_root, child.id, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_rejects_a_file_that_is_not_really_an_image() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-photo-test-bad-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_garbage_file(&temp_dir, "fake.jpg");
        let media_root = temp_dir.join("app-data");

        let result = import_child_photo(&conn, &media_root, child.id, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::Validation(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_fails_cleanly_for_a_nonexistent_child() {
        let conn = setup_db();

        let temp_dir = std::env::temp_dir().join("creche-photo-test-no-child");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_png(&temp_dir, "source.png");
        let media_root = temp_dir.join("app-data");

        let result = import_child_photo(&conn, &media_root, 999_999, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::NotFound(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn get_photo_preview_returns_none_when_child_has_no_photo() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let result = get_child_photo_preview(&conn, child.id).unwrap();
        assert_eq!(result, None);
    }

    #[test]
    fn get_photo_preview_returns_a_data_url_after_import() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);

        let temp_dir = std::env::temp_dir().join(format!("creche-photo-test-preview-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_png(&temp_dir, "source.png");
        let media_root = temp_dir.join("app-data");
        import_child_photo(&conn, &media_root, child.id, source.to_str().unwrap()).unwrap();

        let result = get_child_photo_preview(&conn, child.id).unwrap();
        assert!(result.unwrap().starts_with("data:image/jpeg;base64,"));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn get_photo_preview_fails_cleanly_for_a_nonexistent_child() {
        let conn = setup_db();
        let result = get_child_photo_preview(&conn, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn preview_returns_a_data_url_without_touching_the_database() {
        let temp_dir = std::env::temp_dir().join("creche-photo-test-preview");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_sample_png(&temp_dir, "source.png");

        let preview = read_image_preview(source.to_str().unwrap()).unwrap();
        assert!(preview.starts_with("data:image/jpeg;base64,"));

        fs::remove_dir_all(&temp_dir).ok();
    }
}
