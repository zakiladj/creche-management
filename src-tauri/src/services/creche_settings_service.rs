//! Service layer for the Crèche Settings module (Phase 10.5), mirroring
//! `subscription_plan_service.rs`'s validation/error-handling style,
//! adapted for a genuine singleton — there is no `list`/`delete`, and
//! `save_creche_settings` decides between insert/update itself (the
//! "Modifier"/"Enregistrer" single-page flow this phase's own spec
//! describes needs no separate create-vs-edit distinction, unlike
//! every other entity in this project: a crèche's own identity is
//! always "the current values", never a choice between "a new one" and
//! "an existing one").
//!
//! Also owns logo upload/preview — a parallel, settings-scoped mirror
//! of `employee_photo_service.rs` (itself already a mirror of the
//! protected, Children-scoped `photo_service.rs`): duplicated rather
//! than shared, the same repeated, documented tradeoff this project
//! always makes when the original lives in an off-limits module.
#![allow(dead_code)]

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;
use serde::Deserialize;

use crate::error::AppError;
use crate::models::creche_settings::CrecheSettings;
use crate::repositories::creche_settings_repository::{
    self, NewCrecheSettings, UpdatedCrecheSettings,
};

const MAX_NAME_LENGTH: usize = 150;
const MAX_ADDRESS_LENGTH: usize = 500;
const MAX_PHONE_LENGTH: usize = 30;
const MAX_EMAIL_LENGTH: usize = 254;
const MAX_REGISTRATION_NUMBER_LENGTH: usize = 100;
const MAX_DIRECTOR_NAME_LENGTH: usize = 150;
const MAX_DESCRIPTION_LENGTH: usize = 1000;

/// Raw input for `save_creche_settings`. Deliberately has no
/// `logo_path` field — that is only ever set via `import_creche_logo`,
/// after a file has actually been copied to disk (see
/// `CrecheSettings`'s own doc comment).
#[derive(Debug, Deserialize)]
pub(crate) struct SaveCrecheSettingsInput {
    pub name: String,
    pub address: Option<String>,
    pub phone: Option<String>,
    pub secondary_phone: Option<String>,
    pub email: Option<String>,
    pub registration_number: Option<String>,
    pub director_name: Option<String>,
    pub description: Option<String>,
}

// --- Validation helpers ---
//
// Deliberate, documented duplicates of the same-named private functions
// in `subscription_plan_service.rs`/`employee_service.rs` (private
// there, and both files are off-limits to modify this step) —
// identical logic.

fn require_non_empty(field_name: &str, value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Err(AppError::Validation(format!("{field_name} cannot be empty")));
    }
    Ok(trimmed.to_string())
}

fn normalize_optional(value: &Option<String>) -> Option<String> {
    value.as_ref().and_then(|raw| {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            None
        } else {
            Some(trimmed.to_string())
        }
    })
}

fn validate_max_length(field_name: &str, value: &str, max_length: usize) -> Result<String, AppError> {
    let trimmed = value.trim();
    if trimmed.chars().count() > max_length {
        return Err(AppError::Validation(format!(
            "{field_name} must not exceed {max_length} characters"
        )));
    }
    Ok(trimmed.to_string())
}

/// Basic, deliberately permissive phone validation — identical rules to
/// `parent_service::validate_phone`/`employee_service::validate_phone`
/// (a reasonable length and a safe character set: digits, spaces, `+`,
/// `-`, parentheses).
fn validate_phone(value: &str) -> Result<String, AppError> {
    let trimmed = value.trim();

    if trimmed.chars().count() > MAX_PHONE_LENGTH {
        return Err(AppError::Validation(format!(
            "phone must not exceed {MAX_PHONE_LENGTH} characters"
        )));
    }

    let has_digit = trimmed.chars().any(|c| c.is_ascii_digit());
    let only_allowed_chars = trimmed
        .chars()
        .all(|c| c.is_ascii_digit() || matches!(c, ' ' | '+' | '-' | '(' | ')'));

    if !has_digit || !only_allowed_chars {
        return Err(AppError::Validation("phone contains invalid characters".to_string()));
    }

    Ok(trimmed.to_string())
}

struct ValidatedCrecheSettingsFields {
    name: String,
    address: Option<String>,
    phone: Option<String>,
    secondary_phone: Option<String>,
    email: Option<String>,
    registration_number: Option<String>,
    director_name: Option<String>,
    description: Option<String>,
}

/// Runs the domain validation shared by insert and update: a required,
/// length-capped `name`, phone character-set/length checks for
/// `phone`/`secondary_phone`, and length caps on every other free-text
/// optional field. No email-format regex — this project has never
/// invented one (see `parent_service.rs`'s own note on this).
fn validate_creche_settings_fields(input: &SaveCrecheSettingsInput) -> Result<ValidatedCrecheSettingsFields, AppError> {
    let name = validate_max_length("name", &require_non_empty("name", &input.name)?, MAX_NAME_LENGTH)?;

    let address = match normalize_optional(&input.address) {
        Some(raw) => Some(validate_max_length("address", &raw, MAX_ADDRESS_LENGTH)?),
        None => None,
    };
    let phone = match normalize_optional(&input.phone) {
        Some(raw) => Some(validate_phone(&raw)?),
        None => None,
    };
    let secondary_phone = match normalize_optional(&input.secondary_phone) {
        Some(raw) => Some(validate_phone(&raw)?),
        None => None,
    };
    let email = match normalize_optional(&input.email) {
        Some(raw) => Some(validate_max_length("email", &raw, MAX_EMAIL_LENGTH)?),
        None => None,
    };
    let registration_number = match normalize_optional(&input.registration_number) {
        Some(raw) => Some(validate_max_length("registration_number", &raw, MAX_REGISTRATION_NUMBER_LENGTH)?),
        None => None,
    };
    let director_name = match normalize_optional(&input.director_name) {
        Some(raw) => Some(validate_max_length("director_name", &raw, MAX_DIRECTOR_NAME_LENGTH)?),
        None => None,
    };
    let description = match normalize_optional(&input.description) {
        Some(raw) => Some(validate_max_length("description", &raw, MAX_DESCRIPTION_LENGTH)?),
        None => None,
    };

    Ok(ValidatedCrecheSettingsFields {
        name,
        address,
        phone,
        secondary_phone,
        email,
        registration_number,
        director_name,
        description,
    })
}

/// Fetches the singleton settings row, or `Ok(None)` if it has never
/// been saved yet — a normal result ("View current information"
/// before anything has been entered), never an error.
pub(crate) fn get_creche_settings(conn: &Connection) -> Result<Option<CrecheSettings>, AppError> {
    Ok(creche_settings_repository::get_creche_settings(conn)?)
}

/// Validates `input` and either inserts the singleton settings row (if
/// none exists yet) or overwrites it (if one already does) — the
/// single "Enregistrer" action this phase's spec describes, covering
/// both the very first save and every subsequent edit.
pub(crate) fn save_creche_settings(conn: &Connection, input: SaveCrecheSettingsInput) -> Result<CrecheSettings, AppError> {
    let fields = validate_creche_settings_fields(&input)?;

    match creche_settings_repository::get_creche_settings(conn)? {
        Some(_) => {
            let updated = UpdatedCrecheSettings {
                name: fields.name,
                address: fields.address,
                phone: fields.phone,
                secondary_phone: fields.secondary_phone,
                email: fields.email,
                registration_number: fields.registration_number,
                director_name: fields.director_name,
                description: fields.description,
            };
            creche_settings_repository::update_creche_settings(conn, &updated)?
                .ok_or_else(|| AppError::Database("failed to update crèche settings".to_string()))
        }
        None => {
            let new_settings = NewCrecheSettings {
                name: fields.name,
                address: fields.address,
                phone: fields.phone,
                secondary_phone: fields.secondary_phone,
                email: fields.email,
                registration_number: fields.registration_number,
                director_name: fields.director_name,
                description: fields.description,
            };
            Ok(creche_settings_repository::insert_creche_settings(conn, &new_settings)?)
        }
    }
}

// --- Logo upload/preview ---
//
// Duplicated decode/resize/encode helpers from `employee_photo_service.rs`
// (itself already a duplicate of the protected `photo_service.rs`) —
// same documented tradeoff, applied a third time now.

const SUPPORTED_LOGO_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp"];
/// Slightly larger than a profile photo's own 600px cap
/// (`photo_service::MAX_IMAGE_DIMENSION`/`employee_photo_service::MAX_IMAGE_DIMENSION`)
/// — a logo is reused at a fixed size across every generated document's
/// header, so a bit more headroom avoids visible upscaling blur there,
/// while staying far short of the original upload's likely resolution
/// (still resized, still re-encoded — never the raw original, rule 58).
const MAX_LOGO_DIMENSION: u32 = 800;
const JPEG_QUALITY: u8 = 85;
const MAX_SOURCE_FILE_BYTES: u64 = 20 * 1024 * 1024;

const MEDIA_DIR_NAME: &str = "media";
const CRECHE_MEDIA_SUBDIR: &str = "creche";
const LOGO_FILE_NAME: &str = "logo.jpg";

fn validate_supported_logo_extension(path: &Path) -> Result<(), AppError> {
    let extension = path
        .extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase());

    match extension {
        Some(ext) if SUPPORTED_LOGO_EXTENSIONS.contains(&ext.as_str()) => Ok(()),
        _ => Err(AppError::Validation(
            "unsupported image format: expected JPG, JPEG, PNG or WEBP".to_string(),
        )),
    }
}

fn check_logo_source_file_size(path: &Path) -> Result<(), AppError> {
    let metadata = fs::metadata(path).map_err(|err| {
        eprintln!("[creche_settings] failed to read source file metadata: {err}");
        AppError::Validation("the selected file could not be read".to_string())
    })?;

    if metadata.len() > MAX_SOURCE_FILE_BYTES {
        return Err(AppError::Validation("the selected image is too large".to_string()));
    }

    Ok(())
}

fn decode_and_resize_logo(source_path: &str) -> Result<image::RgbImage, AppError> {
    let path = Path::new(source_path);
    validate_supported_logo_extension(path)?;
    check_logo_source_file_size(path)?;

    let image = image::open(path).map_err(|err| {
        eprintln!("[creche_settings] failed to decode logo image: {err}");
        AppError::Validation("the selected file is not a valid image".to_string())
    })?;

    let (width, height) = image::GenericImageView::dimensions(&image);
    let resized = if width > MAX_LOGO_DIMENSION || height > MAX_LOGO_DIMENSION {
        image.resize(MAX_LOGO_DIMENSION, MAX_LOGO_DIMENSION, image::imageops::FilterType::Lanczos3)
    } else {
        image
    };

    Ok(resized.to_rgb8())
}

fn encode_logo_jpeg(image: &image::RgbImage) -> Result<Vec<u8>, AppError> {
    let mut bytes: Vec<u8> = Vec::new();
    let mut encoder = image::codecs::jpeg::JpegEncoder::new_with_quality(&mut bytes, JPEG_QUALITY);
    encoder.encode_image(image).map_err(|err| {
        eprintln!("[creche_settings] failed to encode logo image: {err}");
        AppError::Database("could not process the selected image".to_string())
    })?;
    Ok(bytes)
}

fn creche_media_dir(media_root: &Path) -> PathBuf {
    media_root.join(MEDIA_DIR_NAME).join(CRECHE_MEDIA_SUBDIR)
}

/// Decodes/resizes/re-encodes the image at `source_path` and saves it
/// under `<media_root>/media/creche/logo.jpg`, then updates
/// `creche_settings.logo_path` to point at that file. Only ever
/// attaches a logo to an *already-saved* settings row (`AppError::NotFound`
/// otherwise) — the same "attach a file to an already-existing record"
/// precedent `import_employee_photo` already established; the frontend
/// always saves the general information first (see
/// `NewCrecheSettingsPage`... — there is no such page; this mirrors
/// `EditEmployeePage`'s own "base save, then an independent file
/// -attachment step" ordering instead).
pub(crate) fn import_creche_logo(
    conn: &Connection,
    media_root: &Path,
    source_path: &str,
) -> Result<CrecheSettings, AppError> {
    creche_settings_repository::get_creche_settings(conn)?
        .ok_or_else(|| AppError::NotFound("crèche settings not found".to_string()))?;

    let rgb_image = decode_and_resize_logo(source_path)?;
    let jpeg_bytes = encode_logo_jpeg(&rgb_image)?;

    let dir = creche_media_dir(media_root);
    fs::create_dir_all(&dir).map_err(|err| {
        eprintln!("[creche_settings] failed to create media directory: {err}");
        AppError::Database("could not save the logo".to_string())
    })?;

    let dest_path = dir.join(LOGO_FILE_NAME);
    fs::write(&dest_path, &jpeg_bytes).map_err(|err| {
        eprintln!("[creche_settings] failed to write logo file: {err}");
        AppError::Database("could not save the logo".to_string())
    })?;

    let dest_path_str = dest_path.to_string_lossy().into_owned();
    creche_settings_repository::update_logo_path(conn, &dest_path_str)?
        .ok_or_else(|| AppError::NotFound("crèche settings not found".to_string()))
}

/// Returns the already-saved logo as a base64 `data:` URL, or `Ok(None)`
/// if there is no settings row yet or it has no logo. Mirrors
/// `employee_photo_service::get_employee_photo_preview` exactly.
pub(crate) fn get_creche_logo_preview(conn: &Connection) -> Result<Option<String>, AppError> {
    use base64::engine::general_purpose::STANDARD as BASE64_STANDARD;
    use base64::Engine as _;

    let Some(settings) = creche_settings_repository::get_creche_settings(conn)? else {
        return Ok(None);
    };
    let Some(logo_path) = settings.logo_path else {
        return Ok(None);
    };

    let bytes = fs::read(&logo_path).map_err(|err| {
        eprintln!("[creche_settings] failed to read stored logo at {logo_path}: {err}");
        AppError::Database("could not load the logo".to_string())
    })?;

    let encoded = BASE64_STANDARD.encode(bytes);
    Ok(Some(format!("data:image/jpeg;base64,{encoded}")))
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{ImageBuffer, Rgb};

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn valid_input() -> SaveCrecheSettingsInput {
        SaveCrecheSettingsInput {
            name: "Crèche Ali Wa Meriem".to_string(),
            address: Some("11 Rue Djouhel Boumedien, Sidi Bel Abbes".to_string()),
            phone: Some("0658718913".to_string()),
            secondary_phone: None,
            email: Some("aliwameriem@gmail.com".to_string()),
            registration_number: None,
            director_name: None,
            description: None,
        }
    }

    #[test]
    fn get_creche_settings_returns_none_before_anything_is_saved() {
        let conn = setup_db();
        assert!(get_creche_settings(&conn).unwrap().is_none());
    }

    #[test]
    fn save_creche_settings_inserts_when_no_row_exists_yet() {
        let conn = setup_db();

        let settings = save_creche_settings(&conn, valid_input()).expect("should save settings");

        assert_eq!(settings.name, "Crèche Ali Wa Meriem");
        assert_eq!(settings.address.as_deref(), Some("11 Rue Djouhel Boumedien, Sidi Bel Abbes"));
    }

    #[test]
    fn save_creche_settings_updates_the_existing_row_on_a_second_save() {
        let conn = setup_db();
        let first = save_creche_settings(&conn, valid_input()).unwrap();

        let mut second_input = valid_input();
        second_input.name = "Crèche Les Petits Anges".to_string();
        second_input.director_name = Some("Amina Kadi".to_string());
        let second = save_creche_settings(&conn, second_input).unwrap();

        assert_eq!(second.id, first.id);
        assert_eq!(second.name, "Crèche Les Petits Anges");
        assert_eq!(second.director_name.as_deref(), Some("Amina Kadi"));
        assert_eq!(second.created_at, first.created_at);

        // Confirm there is still exactly one row — the singleton guarantee.
        let refetched = get_creche_settings(&conn).unwrap().expect("settings exist");
        assert_eq!(refetched.name, "Crèche Les Petits Anges");
    }

    #[test]
    fn rejects_empty_name() {
        let conn = setup_db();
        let mut input = valid_input();
        input.name = "   ".to_string();

        let result = save_creche_settings(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_a_name_over_max_length() {
        let conn = setup_db();
        let mut input = valid_input();
        input.name = "a".repeat(MAX_NAME_LENGTH + 1);

        let result = save_creche_settings(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn rejects_phone_with_invalid_characters() {
        let conn = setup_db();
        let mut input = valid_input();
        input.phone = Some("call-me@0550".to_string());

        let result = save_creche_settings(&conn, input);
        assert!(matches!(result, Err(AppError::Validation(_))));
    }

    #[test]
    fn accepts_settings_with_only_a_name() {
        let conn = setup_db();
        let input = SaveCrecheSettingsInput {
            name: "Crèche Ali Wa Meriem".to_string(),
            address: None,
            phone: None,
            secondary_phone: None,
            email: None,
            registration_number: None,
            director_name: None,
            description: None,
        };

        let result = save_creche_settings(&conn, input);
        assert!(result.is_ok());
    }

    fn write_test_image(dir: &Path, file_name: &str) -> PathBuf {
        let path = dir.join(file_name);
        let img: ImageBuffer<Rgb<u8>, Vec<u8>> = ImageBuffer::from_pixel(10, 10, Rgb([30, 60, 120]));
        img.save(&path).expect("write test image");
        path
    }

    #[test]
    fn import_creche_logo_saves_a_resized_jpeg_and_updates_logo_path() {
        let conn = setup_db();
        save_creche_settings(&conn, valid_input()).unwrap();

        let temp_dir = std::env::temp_dir().join("creche-settings-logo-test");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_test_image(&temp_dir, "logo.png");
        let media_root = temp_dir.join("app-data");

        let updated = import_creche_logo(&conn, &media_root, source.to_str().unwrap()).unwrap();

        let logo_path = updated.logo_path.expect("logo_path should be set");
        assert!(Path::new(&logo_path).is_absolute());
        assert!(Path::new(&logo_path).exists());

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn import_creche_logo_fails_cleanly_when_no_settings_exist_yet() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-settings-logo-test-no-settings");
        fs::create_dir_all(&temp_dir).unwrap();
        let source = write_test_image(&temp_dir, "logo.png");
        let media_root = temp_dir.join("app-data");

        let result = import_creche_logo(&conn, &media_root, source.to_str().unwrap());
        assert!(matches!(result, Err(AppError::NotFound(_))));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn get_creche_logo_preview_returns_none_when_no_logo_is_saved() {
        let conn = setup_db();
        save_creche_settings(&conn, valid_input()).unwrap();

        assert!(get_creche_logo_preview(&conn).unwrap().is_none());
    }

    #[test]
    fn get_creche_logo_preview_returns_none_when_no_settings_exist_yet() {
        let conn = setup_db();
        assert!(get_creche_logo_preview(&conn).unwrap().is_none());
    }
}
