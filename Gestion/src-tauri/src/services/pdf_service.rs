mod attestation;
mod barcode;
mod card;
mod image_placement;
mod logo;
mod receipt;
mod text_layout;

use std::fs;
use std::path::{Path, PathBuf};

use printpdf::{PdfDocument, PdfSaveOptions, RawImage};
use rusqlite::Connection;

use crate::config::creche_info::CRECHE_INFO;
use crate::error::AppError;
use crate::models::child::Child;
use crate::models::child_subscription::{ChildSubscription, ChildSubscriptionStatus};
use crate::models::creche_settings::CrecheSettings;
use crate::repositories::{
    child_parent_repository, child_repository, child_subscription_repository, class_repository,
    creche_settings_repository, parent_repository, subscription_plan_repository,
};

const DOCUMENTS_DIR_NAME: &str = "documents";
const CHILDREN_DOCUMENTS_SUBDIR: &str = "children";
const GENERATED_DIR_NAME: &str = "generated";
const ATTESTATION_FILE_NAME: &str = "attestation-inscription.pdf";
const CARD_FILE_NAME: &str = "carte-enfant.pdf";
/// Prefixed with the `child_subscriptions.id`, not a fixed name like the
/// attestation/card — unlike those (one per child), a child can have many
/// subscriptions over time (Phase 10.4's own "real history" design), so
/// each one gets its own receipt file rather than overwriting the last.
const RECEIPT_FILE_PREFIX: &str = "recu-abonnement-";

fn child_generated_dir(documents_root: &Path, child_id: i64) -> PathBuf {
    documents_root
        .join(DOCUMENTS_DIR_NAME)
        .join(CHILDREN_DOCUMENTS_SUBDIR)
        .join(child_id.to_string())
        .join(GENERATED_DIR_NAME)
}

/// "YYYY-MM-DD" -> "DD/MM/YYYY". Inputs are always already-validated ISO
/// dates coming from the database, so this only reslices the string.
fn format_date_fr(iso_date: &str) -> String {
    if iso_date.len() != 10 {
        return iso_date.to_string();
    }
    format!("{}/{}/{}", &iso_date[8..10], &iso_date[5..7], &iso_date[0..4])
}

/// Today's date as SQLite's own clock sees it — the same approach
/// `child_service::is_in_the_future` already uses elsewhere in this
/// codebase, so no date/time crate is introduced just for this.
fn today_iso_date(conn: &Connection) -> Result<String, AppError> {
    Ok(conn.query_row("SELECT date('now')", [], |row| row.get(0))?)
}

fn load_child(conn: &Connection, child_id: i64) -> Result<Child, AppError> {
    child_repository::find_by_id(conn, child_id)?
        .ok_or_else(|| AppError::NotFound(format!("child {child_id} not found")))
}

fn write_pdf_bytes(path: &Path, bytes: &[u8]) -> Result<(), AppError> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|err| {
            eprintln!("[pdf] failed to create the generated documents directory: {err}");
            AppError::Database("could not generate the document".to_string())
        })?;
    }
    fs::write(path, bytes).map_err(|err| {
        eprintln!("[pdf] failed to write the generated PDF: {err}");
        AppError::Database("could not generate the document".to_string())
    })
}

/// Reads and decodes the child's already-saved, already-compressed profile
/// photo (see `photo_service.rs`) for embedding in the card PDF. Never the
/// original high-resolution upload — that is never kept on disk at all.
/// Returns `None` (never an error) if the child has no photo, or if it
/// cannot be read/decoded for any reason: a missing photo must never block
/// card generation.
fn load_child_photo(child: &Child) -> Option<RawImage> {
    let path = child.photo_path.as_deref()?;
    let bytes = fs::read(path)
        .map_err(|err| eprintln!("[pdf] failed to read stored child photo at {path}: {err}"))
        .ok()?;
    let mut warnings = Vec::new();
    RawImage::decode_from_bytes(&bytes, &mut warnings)
        .map_err(|err| eprintln!("[pdf] failed to decode stored child photo at {path}: {err}"))
        .ok()
}

/// Resolves the crèche's own identity for a generated document's
/// header (Phase 10.5) — name/address/contact line/director name —
/// preferring the administrator-configured `creche_settings` row
/// (falling back to the `CRECHE_INFO` hardcoded default for any field
/// left blank, or for all of them if the settings row does not exist
/// yet at all) — the "no settings configured yet" state must never
/// block or degrade receipt generation, only make it read from the
/// same defaults it always has. Deliberately scoped to the receipt
/// only, per this phase's own spec — `attestation.rs`/`card.rs` keep
/// reading `CRECHE_INFO` directly, unmodified.
fn resolve_creche_header(settings: &Option<CrecheSettings>) -> (String, String, String, Option<String>) {
    let name = settings
        .as_ref()
        .map(|settings| settings.name.clone())
        .unwrap_or_else(|| CRECHE_INFO.name.to_string());
    let address = settings
        .as_ref()
        .and_then(|settings| settings.address.clone())
        .unwrap_or_else(|| CRECHE_INFO.address_line.to_string());
    let phone = settings
        .as_ref()
        .and_then(|settings| settings.phone.clone())
        .unwrap_or_else(|| CRECHE_INFO.phones.join(" / "));
    let secondary_phone = settings.as_ref().and_then(|settings| settings.secondary_phone.clone());
    let phone_line = match secondary_phone {
        Some(secondary) => format!("{phone} / {secondary}"),
        None => phone,
    };
    let email = settings
        .as_ref()
        .and_then(|settings| settings.email.clone())
        .unwrap_or_else(|| CRECHE_INFO.email.to_string());
    let contact_line = format!("Tél : {phone_line} · Email : {email}");
    let director_name = settings.as_ref().and_then(|settings| settings.director_name.clone());

    (name, address, contact_line, director_name)
}

/// Reads and decodes the administrator-uploaded crèche logo (Phase
/// 10.5), if one has been saved — same "missing/unreadable is never a
/// generation failure" contract as `load_child_photo`. `None` here
/// (either no settings row, no logo saved, or a decode failure) means
/// the caller should fall back to the bundled resource logo
/// (`logo::load_logo`), preserving this project's pre-Phase-10.5
/// behavior until the administrator configures one.
fn load_creche_settings_logo(settings: &Option<CrecheSettings>) -> Option<RawImage> {
    let path = settings.as_ref()?.logo_path.as_deref()?;
    let bytes = fs::read(path)
        .map_err(|err| eprintln!("[pdf] failed to read stored crèche logo at {path}: {err}"))
        .ok()?;
    let mut warnings = Vec::new();
    RawImage::decode_from_bytes(&bytes, &mut warnings)
        .map_err(|err| eprintln!("[pdf] failed to decode stored crèche logo at {path}: {err}"))
        .ok()
}

/// (Re)generates the A4 "Attestation d'inscription" PDF for `child_id` from
/// its *current* data and saves it under
/// `<documents_root>/documents/children/<child_id>/generated/attestation-inscription.pdf`,
/// returning that absolute path. Always regenerated on demand (Open/Save
/// As both call this first) so it never goes stale relative to the child's
/// record; nothing is cached or diffed.
pub(crate) fn generate_attestation_pdf(
    conn: &Connection,
    documents_root: &Path,
    resource_dir: Option<&Path>,
    child_id: i64,
) -> Result<PathBuf, AppError> {
    let child = load_child(conn, child_id)?;
    let issue_date_fr = format_date_fr(&today_iso_date(conn)?);
    let date_of_birth_fr = format_date_fr(&child.date_of_birth);

    let logo_image = resource_dir.and_then(logo::load_logo);
    let mut doc = PdfDocument::new("Attestation d'inscription");
    let logo_ref = logo_image
        .as_ref()
        .map(|image| (image, doc.add_image(image)));

    let page = attestation::build_attestation_page(&child, logo_ref, &issue_date_fr, &date_of_birth_fr);

    let mut warnings = Vec::new();
    let bytes = doc
        .with_pages(vec![page])
        .save(&PdfSaveOptions::default(), &mut warnings);

    let dest = child_generated_dir(documents_root, child_id).join(ATTESTATION_FILE_NAME);
    write_pdf_bytes(&dest, &bytes)?;
    Ok(dest)
}

/// (Re)generates the two-page (front/back) child card PDF for `child_id`,
/// at the exact 242.65 x 153.06 pt card size, and saves it under
/// `<documents_root>/documents/children/<child_id>/generated/carte-enfant.pdf`.
/// Always regenerated on demand, same as the attestation.
pub(crate) fn generate_child_card_pdf(
    conn: &Connection,
    documents_root: &Path,
    resource_dir: Option<&Path>,
    child_id: i64,
) -> Result<PathBuf, AppError> {
    let child = load_child(conn, child_id)?;
    let date_of_birth_fr = format_date_fr(&child.date_of_birth);

    let logo_image = resource_dir.and_then(logo::load_logo);
    let photo_image = load_child_photo(&child);

    let mut doc = PdfDocument::new("Carte enfant");
    let logo_ref = logo_image
        .as_ref()
        .map(|image| (image, doc.add_image(image)));
    let photo_ref = photo_image
        .as_ref()
        .map(|image| (image, doc.add_image(image)));

    let front = card::build_card_front_page(&child, logo_ref.clone(), photo_ref, &date_of_birth_fr)?;
    let back = card::build_card_back_page(logo_ref);

    let mut warnings = Vec::new();
    let bytes = doc
        .with_pages(vec![front, back])
        .save(&PdfSaveOptions::default(), &mut warnings);

    let dest = child_generated_dir(documents_root, child_id).join(CARD_FILE_NAME);
    write_pdf_bytes(&dest, &bytes)?;
    Ok(dest)
}

/// French status label for a child subscription's receipt, mirroring
/// `subscription-format.ts`'s own `statusLabel` logic exactly: a
/// `CANCELLED` row always shows "Annulé"; otherwise "Expiré" is purely
/// *derived* from `end_date` vs. today (never stored — same "don't store
/// what can be computed" rule already applied to a child's age), and
/// anything else is "Actif". Necessarily duplicated here (not imported)
/// since PDF generation runs entirely in Rust and cannot call into the
/// frontend's TypeScript.
fn subscription_status_label_fr(subscription: &ChildSubscription, today_iso: &str) -> String {
    if subscription.status == ChildSubscriptionStatus::Cancelled {
        return "Annulé".to_string();
    }
    if subscription.end_date.as_str() < today_iso {
        return "Expiré".to_string();
    }
    "Actif".to_string()
}

/// (Re)generates the "Reçu de paiement" A4 receipt for one
/// `child_subscriptions` row and saves it under
/// `<documents_root>/documents/children/<child_id>/generated/recu-abonnement-<child_subscription_id>.pdf`,
/// returning that absolute path. Always regenerated on demand (Open/Save
/// As both call this first), same convention as the attestation/card.
///
/// Reuses the exact same "reusable template vs. concrete assignment"
/// data already on record — no new table, no new column: the plan's
/// *current* `price`/`registration_fee`/`books_fee` back the "Sous-total"
/// line (a plan's price could have changed since this subscription was
/// assigned — a disclosed, documented limitation, the same class of
/// tradeoff already accepted for `ClassForm`'s teacher-dropdown), while
/// `child_subscriptions.amount_paid` (this subscription's own recorded
/// "Total final") backs every other financial line — "Remise"/"Total
/// facturé"/"Montant payé" print "—" instead of a fabricated number for
/// the handful of pre-Phase-10.4.1 rows that predate that column being
/// populated.
pub(crate) fn generate_child_subscription_receipt_pdf(
    conn: &Connection,
    documents_root: &Path,
    resource_dir: Option<&Path>,
    child_subscription_id: i64,
) -> Result<PathBuf, AppError> {
    let subscription = child_subscription_repository::get_child_subscription_by_id(conn, child_subscription_id)?
        .ok_or_else(|| AppError::NotFound(format!("child subscription {child_subscription_id} not found")))?;
    let plan = subscription_plan_repository::get_subscription_plan_by_id(conn, subscription.subscription_id)?
        .ok_or_else(|| AppError::NotFound(format!("subscription plan {} not found", subscription.subscription_id)))?;
    let child = load_child(conn, subscription.child_id)?;

    let class_name = match child.class_id {
        Some(class_id) => class_repository::get_class_by_id(conn, class_id)?.map(|class| class.name),
        None => None,
    };

    // The first linked parent/guardian, if any — "Parent information if
    // available" (this phase's own spec). A missing/unresolvable parent
    // is a normal state ("—" on the receipt), never a generation failure.
    let (parent_name, parent_phone) = child_parent_repository::get_child_parents(conn, child.id)?
        .into_iter()
        .next()
        .and_then(|link| parent_repository::get_parent_by_id(conn, link.parent_id).ok().flatten())
        .map(|parent| (Some(format!("{} {}", parent.first_name, parent.last_name)), Some(parent.phone)))
        .unwrap_or((None, None));

    let today = today_iso_date(conn)?;
    let status_label = subscription_status_label_fr(&subscription, &today);

    let subtotal = plan.price + plan.registration_fee.unwrap_or(0.0) + plan.books_fee.unwrap_or(0.0);
    let final_amount = subscription.amount_paid;
    let discount = final_amount.map(|amount| (subtotal - amount).max(0.0));
    // Phase 10.7: "Montant payé"/"Reste à payer" now read the real,
    // atomically-tracked `paid_amount`/`remaining_amount` columns
    // (migration 0011) instead of the old placeholder that always
    // pretended the full final amount had already been received —
    // exactly the "future Payments module" this comment used to name
    // as out of scope. `subtotal`/`discount`/`final_amount` above are
    // completely unchanged: the discount-at-assignment-time math this
    // phase was told not to touch.
    let amount_paid_so_far = subscription.paid_amount;
    let remaining_amount = subscription.remaining_amount;

    let creche_settings = creche_settings_repository::get_creche_settings(conn)?;
    let (creche_name, creche_address, creche_contact_line, creche_director_name) =
        resolve_creche_header(&creche_settings);

    let data = receipt::ReceiptData {
        creche_name,
        creche_address,
        creche_contact_line,
        creche_director_name,
        reference_number: format!("REC-{child_subscription_id:06}"),
        generated_date_fr: format_date_fr(&today),
        child_subscription_id,
        child_full_name: format!("{} {}", child.first_name, child.last_name),
        class_name,
        parent_name,
        parent_phone,
        plan_title: plan.title.clone(),
        subscription_type: plan.subscription_type,
        description: plan.description.clone(),
        start_date_fr: format_date_fr(&subscription.start_date),
        end_date_fr: format_date_fr(&subscription.end_date),
        duration_days: plan.duration_days,
        status_label,
        price: plan.price,
        registration_fee: plan.registration_fee,
        books_fee: plan.books_fee,
        subtotal,
        discount,
        final_amount,
        amount_paid: amount_paid_so_far,
        remaining_amount,
    };

    // Prefer the administrator-uploaded logo (Phase 10.5); fall back to
    // the bundled resource logo — the exact pre-Phase-10.5 behavior —
    // whenever no settings row exists yet, no logo has been uploaded,
    // or the saved file can no longer be read/decoded.
    let logo_image = load_creche_settings_logo(&creche_settings).or_else(|| resource_dir.and_then(logo::load_logo));
    let mut doc = PdfDocument::new("Reçu de paiement");
    let logo_ref = logo_image.as_ref().map(|image| (image, doc.add_image(image)));

    let page = receipt::build_receipt_page(&data, logo_ref);

    let mut warnings = Vec::new();
    let bytes = doc.with_pages(vec![page]).save(&PdfSaveOptions::default(), &mut warnings);

    let dest = child_generated_dir(documents_root, child.id)
        .join(format!("{RECEIPT_FILE_PREFIX}{child_subscription_id}.pdf"));
    write_pdf_bytes(&dest, &bytes)?;
    Ok(dest)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup_db() -> Connection {
        let mut conn = Connection::open_in_memory().expect("open in-memory database");
        crate::database::run_pending_migrations_for_tests(&mut conn).expect("run migrations");
        conn
    }

    fn insert_sample_child(conn: &mut Connection) -> Child {
        let new_child = child_repository::NewChild {
            first_name: "Lina".to_string(),
            last_name: "Benali".to_string(),
            date_of_birth: "2021-05-12".to_string(),
            gender: crate::models::child::Gender::Female,
            place_of_birth: Some("Tlemcen".to_string()),
            enrollment_date: "2026-01-01".to_string(),
            group_name: Some("Papillons".to_string()),
            status: crate::models::child::ChildStatus::Active,
            notes: None,
            primary_phone: Some("0550 00 00 00".to_string()),
            allergies: None,
            medical_notes: None,
            class_id: None,
        };
        child_repository::insert_child(conn, &new_child).expect("insert sample child")
    }

    #[test]
    fn generates_a4_attestation_pdf_that_exists_and_is_a_valid_pdf() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-attestation-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_attestation_pdf(&conn, &temp_dir, None, child.id).unwrap();

        assert!(path.exists());
        assert!(path.starts_with(&temp_dir), "generated file must live under the child's documents directory");
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "generated file must be a valid PDF");

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn attestation_generation_fails_cleanly_for_a_nonexistent_child() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-pdf-test-attestation-no-child");
        let result = generate_attestation_pdf(&conn, &temp_dir, None, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn generates_a_two_page_card_pdf_with_the_exact_card_dimensions() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-card-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_child_card_pdf(&conn, &temp_dir, None, child.id).unwrap();

        assert!(path.exists());
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF-"));

        let doc = lopdf::Document::load_mem(&bytes).expect("re-parse the generated card PDF");
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 2, "the card PDF must have exactly front and back pages");

        for (_, page_id) in pages.iter() {
            let page_dict = doc.get_object(*page_id).unwrap().as_dict().unwrap();
            let media_box = page_dict.get(b"MediaBox").unwrap().as_array().unwrap();
            let w = media_box[2].as_float().unwrap();
            let h = media_box[3].as_float().unwrap();
            assert!((w - card::CARD_WIDTH_PT).abs() < 0.5, "width was {w}");
            assert!((h - card::CARD_HEIGHT_PT).abs() < 0.5, "height was {h}");
        }

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn card_generation_works_without_a_child_photo() {
        let mut conn = setup_db();
        let new_child = child_repository::NewChild {
            first_name: "Sami".to_string(),
            last_name: "Kaci".to_string(),
            date_of_birth: "2022-02-02".to_string(),
            gender: crate::models::child::Gender::Male,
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
        let child = child_repository::insert_child(&mut conn, &new_child).unwrap();
        assert_eq!(child.photo_path, None);

        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-card-nophoto-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_child_card_pdf(&conn, &temp_dir, None, child.id).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"%PDF-"));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn card_generation_fails_cleanly_for_a_nonexistent_child() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-pdf-test-card-no-child");
        let result = generate_child_card_pdf(&conn, &temp_dir, None, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn generated_pdf_paths_live_under_the_correct_child_directory() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-paths-{}", child.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let expected_dir = child_generated_dir(&temp_dir, child.id);
        let attestation_path = generate_attestation_pdf(&conn, &temp_dir, None, child.id).unwrap();
        let card_path = generate_child_card_pdf(&conn, &temp_dir, None, child.id).unwrap();

        assert_eq!(attestation_path.parent().unwrap(), expected_dir);
        assert_eq!(card_path.parent().unwrap(), expected_dir);

        fs::remove_dir_all(&temp_dir).ok();
    }

    fn insert_sample_plan(conn: &Connection) -> crate::models::subscription_plan::SubscriptionPlan {
        subscription_plan_repository::create_subscription_plan(
            conn,
            &subscription_plan_repository::NewSubscriptionPlan {
                title: "Abonnement Mensuel Standard".to_string(),
                subscription_type: crate::models::subscription_plan::SubscriptionType::Monthly,
                duration_days: 30,
                price: 8000.0,
                registration_fee: Some(2000.0),
                books_fee: Some(1500.0),
                description: Some("Formule standard".to_string()),
                status: crate::models::subscription_plan::SubscriptionPlanStatus::Active,
                day_type: crate::models::subscription_plan::DayType::FullDay,
            },
        )
        .unwrap()
    }

    fn insert_sample_child_subscription(
        conn: &Connection,
        child_id: i64,
        subscription_id: i64,
        amount_paid: Option<f64>,
    ) -> ChildSubscription {
        child_subscription_repository::create_child_subscription(
            conn,
            &child_subscription_repository::NewChildSubscription {
                child_id,
                subscription_id,
                start_date: "2026-09-01".to_string(),
                end_date: "2026-10-01".to_string(),
                amount_paid,
                status: ChildSubscriptionStatus::Active,
            },
        )
        .unwrap()
    }

    #[test]
    fn generates_a_valid_receipt_pdf_with_a_recorded_amount_paid() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let plan = insert_sample_plan(&conn);
        let subscription = insert_sample_child_subscription(&conn, child.id, plan.id, Some(10500.0));
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-receipt-{}", subscription.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_child_subscription_receipt_pdf(&conn, &temp_dir, None, subscription.id).unwrap();

        assert!(path.exists());
        let bytes = fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF-"), "generated file must be a valid PDF");

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn generates_a_valid_receipt_pdf_when_amount_paid_was_never_recorded() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let plan = insert_sample_plan(&conn);
        // Simulates a Phase-10.4 (pre-10.4.1) row: no discount/total was
        // ever entered, so `amount_paid` stayed `NULL` — the receipt must
        // still generate cleanly, printing "—" rather than fabricating a
        // paid amount.
        let subscription = insert_sample_child_subscription(&conn, child.id, plan.id, None);
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-receipt-legacy-{}", subscription.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_child_subscription_receipt_pdf(&conn, &temp_dir, None, subscription.id).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"%PDF-"));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn resolve_creche_header_falls_back_to_hardcoded_defaults_when_no_settings_exist() {
        let (name, address, contact_line, director_name) = resolve_creche_header(&None);

        assert_eq!(name, CRECHE_INFO.name);
        assert_eq!(address, CRECHE_INFO.address_line);
        assert!(contact_line.contains(CRECHE_INFO.email));
        assert_eq!(director_name, None);
    }

    #[test]
    fn resolve_creche_header_prefers_configured_settings_over_defaults() {
        use crate::repositories::creche_settings_repository::{self, NewCrecheSettings};

        let conn = setup_db();
        creche_settings_repository::insert_creche_settings(
            &conn,
            &NewCrecheSettings {
                name: "Crèche Les Petits Anges".to_string(),
                address: Some("Nouvelle adresse".to_string()),
                phone: Some("0550000000".to_string()),
                secondary_phone: Some("0660000000".to_string()),
                email: Some("contact@example.com".to_string()),
                registration_number: None,
                director_name: Some("Amina Kadi".to_string()),
                description: None,
            },
        )
        .unwrap();
        let settings = creche_settings_repository::get_creche_settings(&conn).unwrap();

        let (name, address, contact_line, director_name) = resolve_creche_header(&settings);

        assert_eq!(name, "Crèche Les Petits Anges");
        assert_eq!(address, "Nouvelle adresse");
        assert!(contact_line.contains("0550000000 / 0660000000"));
        assert!(contact_line.contains("contact@example.com"));
        assert_eq!(director_name.as_deref(), Some("Amina Kadi"));
    }

    #[test]
    fn receipt_generation_succeeds_when_creche_settings_are_configured() {
        use crate::repositories::creche_settings_repository::{self, NewCrecheSettings};

        let mut conn = setup_db();
        creche_settings_repository::insert_creche_settings(
            &conn,
            &NewCrecheSettings {
                name: "Crèche Les Petits Anges".to_string(),
                address: Some("Nouvelle adresse".to_string()),
                phone: Some("0550000000".to_string()),
                secondary_phone: None,
                email: Some("contact@example.com".to_string()),
                registration_number: None,
                director_name: Some("Amina Kadi".to_string()),
                description: None,
            },
        )
        .unwrap();

        let child = insert_sample_child(&mut conn);
        let plan = insert_sample_plan(&conn);
        let subscription = insert_sample_child_subscription(&conn, child.id, plan.id, Some(8000.0));
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-receipt-settings-{}", subscription.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let path = generate_child_subscription_receipt_pdf(&conn, &temp_dir, None, subscription.id).unwrap();
        assert!(fs::read(&path).unwrap().starts_with(b"%PDF-"));

        fs::remove_dir_all(&temp_dir).ok();
    }

    #[test]
    fn receipt_generation_fails_cleanly_for_a_nonexistent_child_subscription() {
        let conn = setup_db();
        let temp_dir = std::env::temp_dir().join("creche-pdf-test-receipt-no-subscription");
        let result = generate_child_subscription_receipt_pdf(&conn, &temp_dir, None, 999_999);
        assert!(matches!(result, Err(AppError::NotFound(_))));
    }

    #[test]
    fn receipt_path_lives_under_the_correct_child_directory() {
        let mut conn = setup_db();
        let child = insert_sample_child(&mut conn);
        let plan = insert_sample_plan(&conn);
        let subscription = insert_sample_child_subscription(&conn, child.id, plan.id, Some(8000.0));
        let temp_dir = std::env::temp_dir().join(format!("creche-pdf-test-receipt-path-{}", subscription.id));
        fs::create_dir_all(&temp_dir).unwrap();

        let expected_dir = child_generated_dir(&temp_dir, child.id);
        let path = generate_child_subscription_receipt_pdf(&conn, &temp_dir, None, subscription.id).unwrap();

        assert_eq!(path.parent().unwrap(), expected_dir);

        fs::remove_dir_all(&temp_dir).ok();
    }
}
