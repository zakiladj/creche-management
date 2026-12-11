use printpdf::{
    BuiltinFont, Color, Mm, Op, PaintMode, PdfFontHandle, PdfPage, Point, Pt, RawImage, Rect, Rgb,
    TextItem, XObjectId,
};

use crate::config::creche_info::CURRENT_SCHOOL_YEAR;
use crate::models::child::Child;
use crate::models::child_parent::ChildParent;
use crate::models::class::Class;
use crate::models::parent::Parent;

use super::image_placement::{fit_within_box, mm_to_pt};
use super::text_layout::{centered_x_mm, estimate_text_width_mm, wrap_text_to_width};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;
const MARGIN_MM: f32 = 20.0;

const TEXT_COLOR: (f32, f32, f32) = (0.10, 0.10, 0.10);
const MUTED_COLOR: (f32, f32, f32) = (0.40, 0.40, 0.40);
/// Navy accent — this phase's own "professional administrative document"
/// requirement (navy/dark blue accent + neutral gray + black text,
/// replacing the old design's plain black-only header/title).
const ACCENT_COLOR: (f32, f32, f32) = (0.06, 0.18, 0.40);
const RULE_COLOR: (f32, f32, f32) = (0.80, 0.80, 0.80);

/// A single resolved parent/guardian line for the attestation. `label` is
/// already a French display label (see `relation_label_fr`) — never the
/// raw internal `relation` value.
pub(crate) struct ParentInfo {
    pub label: String,
    pub full_name: String,
    pub phone: Option<String>,
    /// Currently resolved but not yet printed on the page (see this
    /// phase's own report: the body already fits comfortably within one
    /// page without it, and the parent's phone is the more useful
    /// "contact" line for this document's purpose) — kept on the struct
    /// so a future layout revision can surface it with zero data-layer
    /// change.
    #[allow(dead_code)]
    pub address: Option<String>,
}

/// Every already-resolved, already-formatted value the attestation page
/// needs. Assembled by `attestation::resolve_attestation_data` (a pure,
/// directly-unit-testable function — no database access) from data
/// `pdf_service::generate_attestation_pdf` has already fetched via the
/// child/class/parent/creche-settings repositories. This module only ever
/// lays out already-resolved data, never queries the database itself (rule
/// 35: SQL stays in repositories) — the same split `receipt::ReceiptData`
/// already established.
pub(crate) struct AttestationData {
    pub creche_name: String,
    pub creche_address: String,
    pub creche_contact_line: String,
    pub creche_director_name: Option<String>,
    /// See `pdf_service::generate_attestation_pdf`'s own comment: there is
    /// currently no dedicated "city" field on `creche_settings` (only a
    /// combined `address` string), so this always resolves to the
    /// `CRECHE_INFO` default city today — a disclosed limitation, not a
    /// hardcoded value masquerading as a real setting.
    pub creche_city: String,
    pub registration_number: String,
    pub issue_date_fr: String,
    pub child_full_name: String,
    pub date_of_birth_fr: String,
    pub place_of_birth: Option<String>,
    pub enrollment_date_fr: String,
    pub class_name: Option<String>,
    pub school_year: String,
    /// Every parent/guardian linked to this specific child, in whatever
    /// order `child_parent_repository::get_child_parents` returned them —
    /// zero, one, or many, never assuming exactly one father and one
    /// mother (this phase's own explicit requirement).
    pub parents: Vec<ParentInfo>,
}

/// Maps a child-parent relationship's free-text `relation` value (rule: it
/// is deliberately unconstrained `TEXT`, see `models::child_parent`) to a
/// French display label. The two values the current UI actually creates
/// ("Father"/"Mother") get their natural French labels; anything else
/// (a historical/manually-entered relation, or a future relation type) is
/// printed as-is rather than guessed at or dropped — gracefully handling
/// an arbitrary relation string without assuming a closed set.
fn relation_label_fr(relation: &str) -> String {
    match relation {
        "Father" => "Père".to_string(),
        "Mother" => "Mère".to_string(),
        "Guardian" => "Tuteur/Tutrice légal(e)".to_string(),
        other => other.to_string(),
    }
}

/// Pure DTO builder: combines one child's already-fetched record with its
/// already-fetched class, parent links, and resolved crèche header into
/// one `AttestationData`. Takes no `Connection` and performs no I/O, so it
/// is directly unit-testable with plain in-memory structs — the same
/// "pure decision function" pattern Phase 16.2's audit helpers
/// established — and is the main surface this phase's child-isolation
/// tests exercise: two calls built from two different children's data can
/// never influence one another, because nothing here is global or cached.
#[allow(clippy::too_many_arguments)]
pub(crate) fn resolve_attestation_data(
    child: &Child,
    creche_name: String,
    creche_address: String,
    creche_contact_line: String,
    creche_director_name: Option<String>,
    creche_city: String,
    class: Option<&Class>,
    parent_rows: &[(ChildParent, Option<Parent>)],
    issue_date_fr: String,
    date_of_birth_fr: String,
    enrollment_date_fr: String,
) -> AttestationData {
    let class_name = class.map(|class| class.name.clone());
    // The child's own *current* class carries a per-class `school_year`
    // (migration 0007) — a genuinely child-specific value, unlike the
    // temporary, hardcoded `CURRENT_SCHOOL_YEAR` placeholder
    // (`config/creche_info.rs`'s own doc comment names it exactly that).
    // A child with no class assigned has no such value to read, so this
    // falls back to the existing placeholder rather than fabricating one
    // — the "current safe convention," documented here as this phase's
    // own resolution strategy.
    let school_year = class
        .map(|class| class.school_year.clone())
        .unwrap_or_else(|| CURRENT_SCHOOL_YEAR.to_string());

    let parents = parent_rows
        .iter()
        .filter_map(|(link, parent)| {
            parent.as_ref().map(|parent| ParentInfo {
                label: relation_label_fr(&link.relation),
                full_name: format!("{} {}", parent.first_name, parent.last_name),
                phone: Some(parent.phone.clone()).filter(|value| !value.trim().is_empty()),
                address: parent.address.clone(),
            })
        })
        .collect();

    AttestationData {
        creche_name,
        creche_address,
        creche_contact_line,
        creche_director_name,
        creche_city,
        registration_number: child.registration_number.clone(),
        issue_date_fr,
        child_full_name: format!("{} {}", child.first_name, child.last_name),
        date_of_birth_fr,
        place_of_birth: child.place_of_birth.clone().filter(|value| !value.trim().is_empty()),
        enrollment_date_fr,
        class_name,
        school_year,
        parents,
    }
}

fn set_color(ops: &mut Vec<Op>, rgb: (f32, f32, f32)) {
    ops.push(Op::SetFillColor {
        col: Color::Rgb(Rgb::new(rgb.0, rgb.1, rgb.2, None)),
    });
}

fn y_from_top(top_mm: f32) -> f32 {
    PAGE_HEIGHT_MM - top_mm
}

fn text_at(ops: &mut Vec<Op>, value: &str, font: BuiltinFont, size: f32, x_mm: f32, top_mm: f32) {
    ops.push(Op::StartTextSection);
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(font),
        size: Pt(size),
    });
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(x_mm), Mm(y_from_top(top_mm))),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(value.to_string())],
    });
    ops.push(Op::EndTextSection);
}

fn centered_text(ops: &mut Vec<Op>, value: &str, font: BuiltinFont, size: f32, top_mm: f32) {
    let x = centered_x_mm(value, size, PAGE_WIDTH_MM);
    text_at(ops, value, font, size, x, top_mm);
}

fn right_text(ops: &mut Vec<Op>, value: &str, font: BuiltinFont, size: f32, right_edge_mm: f32, top_mm: f32) {
    let x = right_edge_mm - estimate_text_width_mm(value, size);
    text_at(ops, value, font, size, x, top_mm);
}

/// Renders `text`, word-wrapped to `max_width_mm`, as one left-aligned
/// Font/size/line-spacing for one wrapped paragraph — bundled into one
/// struct (rather than three separate parameters) purely to keep
/// `render_wrapped_left`/`render_wrapped_centered` under clippy's
/// `too_many_arguments` threshold; it carries no behavior of its own.
struct ParagraphStyle {
    font: BuiltinFont,
    size: f32,
    line_height_mm: f32,
}

/// paragraph starting at `x_mm`/`top_mm`. Returns the new `top_mm` just
/// below the last line, so callers chain calls without tracking line
/// counts themselves — the mechanism behind this layout's "long content
/// never overlaps/clips" guarantee.
fn render_wrapped_left(ops: &mut Vec<Op>, text: &str, style: &ParagraphStyle, x_mm: f32, top_mm: f32, max_width_mm: f32) -> f32 {
    let mut top = top_mm;
    for line in wrap_text_to_width(text, style.size, max_width_mm) {
        text_at(ops, &line, style.font, style.size, x_mm, top);
        top += style.line_height_mm;
    }
    top
}

/// Same as [`render_wrapped_left`], but each wrapped line is individually
/// centered on the page — used for the crèche name/address and the
/// child's own name, where a single very long value should still read as
/// a centered block rather than a left-pinned paragraph.
fn render_wrapped_centered(ops: &mut Vec<Op>, text: &str, style: &ParagraphStyle, top_mm: f32, max_width_mm: f32) -> f32 {
    let mut top = top_mm;
    for line in wrap_text_to_width(text, style.size, max_width_mm) {
        centered_text(ops, &line, style.font, style.size, top);
        top += style.line_height_mm;
    }
    top
}

fn rule(ops: &mut Vec<Op>, top_mm: f32, left_mm: f32, right_mm: f32, color: (f32, f32, f32), height_pt: f32) {
    set_color(ops, color);
    ops.push(Op::DrawRectangle {
        rectangle: Rect {
            x: Pt(mm_to_pt(left_mm)),
            y: Pt(mm_to_pt(y_from_top(top_mm))),
            width: Pt(mm_to_pt(right_mm - left_mm)),
            height: Pt(height_pt),
            mode: Some(PaintMode::Fill),
            winding_order: None,
        },
    });
    set_color(ops, TEXT_COLOR);
}

/// Builds the single A4 "Attestation d'inscription" page from already
/// -resolved `data`. Structure: centered header (logo + crèche identity),
/// a navy accent divider, the title + administrative reference, a formal
/// body paragraph naming the child/class/school year, an optional
/// parent/guardian block, the closing legal phrase, a right-aligned
/// place/date line, and a reserved signature/stamp area near the bottom —
/// everything long-content-aware via `render_wrapped_left`/
/// `render_wrapped_centered` so a long name/address wraps instead of
/// clipping or overlapping the signature area.
pub(crate) fn build_attestation_page(data: &AttestationData, logo: Option<(&RawImage, XObjectId)>) -> PdfPage {
    let mut ops: Vec<Op> = Vec::new();
    set_color(&mut ops, TEXT_COLOR);

    let content_width_mm = PAGE_WIDTH_MM - 2.0 * MARGIN_MM;

    // --- Header: logo + crèche identity, centered ---
    let mut top_mm = 15.0;
    if let Some((image, xobject_id)) = logo {
        let box_w_mm = 24.0;
        let box_h_mm = 18.0;
        let box_x_mm = (PAGE_WIDTH_MM - box_w_mm) / 2.0;
        let placement = fit_within_box(
            image.width,
            image.height,
            mm_to_pt(box_x_mm),
            mm_to_pt(PAGE_HEIGHT_MM - top_mm - box_h_mm),
            mm_to_pt(box_w_mm),
            mm_to_pt(box_h_mm),
        );
        ops.push(Op::UseXobject { id: xobject_id, transform: placement });
        top_mm += box_h_mm + 4.0;
    }

    let creche_name_style = ParagraphStyle { font: BuiltinFont::HelveticaBold, size: 14.0, line_height_mm: 5.5 };
    let creche_meta_style = ParagraphStyle { font: BuiltinFont::Helvetica, size: 8.5, line_height_mm: 4.2 };

    set_color(&mut ops, ACCENT_COLOR);
    top_mm = render_wrapped_centered(&mut ops, &data.creche_name, &creche_name_style, top_mm, content_width_mm);
    set_color(&mut ops, MUTED_COLOR);
    top_mm = render_wrapped_centered(&mut ops, &data.creche_address, &creche_meta_style, top_mm + 1.5, content_width_mm);
    top_mm = render_wrapped_centered(&mut ops, &data.creche_contact_line, &creche_meta_style, top_mm, content_width_mm);
    if let Some(director_name) = &data.creche_director_name {
        top_mm = render_wrapped_centered(&mut ops, &format!("Responsable : {director_name}"), &creche_meta_style, top_mm, content_width_mm);
    }
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 5.0;

    rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM, ACCENT_COLOR, 1.1);
    top_mm += 10.0;

    // --- Title + administrative reference ---
    set_color(&mut ops, ACCENT_COLOR);
    centered_text(&mut ops, "ATTESTATION D'INSCRIPTION", BuiltinFont::HelveticaBold, 17.0, top_mm);
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 8.0;
    set_color(&mut ops, MUTED_COLOR);
    centered_text(
        &mut ops,
        &format!("N° {} · Délivrée le {}", data.registration_number, data.issue_date_fr),
        BuiltinFont::Helvetica,
        9.0,
        top_mm,
    );
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 6.0;
    rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM, RULE_COLOR, 0.5);
    top_mm += 12.0;

    // --- Body ---
    let body_style = ParagraphStyle { font: BuiltinFont::Helvetica, size: 11.0, line_height_mm: 6.0 };
    let body_bold_style = ParagraphStyle { font: BuiltinFont::HelveticaBold, size: 11.0, line_height_mm: 6.0 };
    let child_name_style = ParagraphStyle { font: BuiltinFont::HelveticaBold, size: 15.0, line_height_mm: 6.5 };

    top_mm = render_wrapped_left(
        &mut ops,
        &format!("Nous soussignés, {}, attestons par la présente que l'enfant :", data.creche_name),
        &body_style,
        MARGIN_MM,
        top_mm,
        content_width_mm,
    );
    top_mm += 4.0;

    top_mm = render_wrapped_centered(&mut ops, &data.child_full_name, &child_name_style, top_mm, content_width_mm);
    top_mm += 4.0;

    let place_of_birth = data.place_of_birth.as_deref().unwrap_or("\u{2014}");
    top_mm = render_wrapped_left(
        &mut ops,
        &format!("Né(e) le {} à {place_of_birth},", data.date_of_birth_fr),
        &body_style,
        MARGIN_MM,
        top_mm,
        content_width_mm,
    );

    let enrollment_sentence = match &data.class_name {
        Some(class_name) => format!(
            "est régulièrement inscrit(e) dans notre établissement depuis le {}, au titre de l'année scolaire {}, dans le groupe « {} ».",
            data.enrollment_date_fr, data.school_year, class_name
        ),
        None => format!(
            "est régulièrement inscrit(e) dans notre établissement depuis le {}, au titre de l'année scolaire {}.",
            data.enrollment_date_fr, data.school_year
        ),
    };
    top_mm = render_wrapped_left(&mut ops, &enrollment_sentence, &body_style, MARGIN_MM, top_mm, content_width_mm);
    top_mm += 6.0;

    if !data.parents.is_empty() {
        top_mm = render_wrapped_left(&mut ops, "Responsable(s) légal(aux) :", &body_bold_style, MARGIN_MM, top_mm, content_width_mm);
        for parent in &data.parents {
            let line = match &parent.phone {
                Some(phone) => format!("{} : {} — Tél : {phone}", parent.label, parent.full_name),
                None => format!("{} : {}", parent.label, parent.full_name),
            };
            top_mm = render_wrapped_left(&mut ops, &line, &body_style, MARGIN_MM + 4.0, top_mm, content_width_mm - 4.0);
        }
        top_mm += 4.0;
    }

    top_mm = render_wrapped_left(
        &mut ops,
        "Cette attestation est délivrée à la demande de la famille, pour servir et valoir ce que de droit.",
        &body_style,
        MARGIN_MM,
        top_mm,
        content_width_mm,
    );

    // --- Place / date, then signature/stamp area — pinned near the
    // bottom (never above the body) so normal-length content leaves a
    // clean, balanced block of whitespace above them, matching this
    // phase's "professional administrative document" requirement.
    let place_date_top = top_mm.max(250.0) + 4.0;
    let place_date_line = format!("Fait à {}, le {}", data.creche_city, data.issue_date_fr);
    right_text(&mut ops, &place_date_line, BuiltinFont::Helvetica, 10.5, PAGE_WIDTH_MM - MARGIN_MM, place_date_top);

    let signature_label = "La Direction";
    let signature_top = place_date_top + 14.0;
    let signature_x = PAGE_WIDTH_MM - MARGIN_MM - estimate_text_width_mm(signature_label, 10.5);
    text_at(&mut ops, signature_label, BuiltinFont::HelveticaBold, 10.5, signature_x, signature_top);

    let signature_line_top = signature_top + 15.0;
    rule(&mut ops, signature_line_top, PAGE_WIDTH_MM - MARGIN_MM - 65.0, PAGE_WIDTH_MM - MARGIN_MM, RULE_COLOR, 0.6);

    let stamp_label = "Signature et cachet de la crèche";
    let stamp_x = PAGE_WIDTH_MM - MARGIN_MM - estimate_text_width_mm(stamp_label, 9.0);
    set_color(&mut ops, MUTED_COLOR);
    text_at(&mut ops, stamp_label, BuiltinFont::Helvetica, 9.0, stamp_x, signature_line_top + 4.5);
    set_color(&mut ops, TEXT_COLOR);

    PdfPage::new(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), ops)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::child::{ChildStatus, Gender};

    fn sample_child(id: i64, registration_number: &str, first_name: &str, last_name: &str) -> Child {
        Child {
            id,
            registration_number: registration_number.to_string(),
            first_name: first_name.to_string(),
            last_name: last_name.to_string(),
            date_of_birth: "2020-03-15".to_string(),
            gender: Gender::Female,
            place_of_birth: Some("Tlemcen".to_string()),
            enrollment_date: "2026-09-01".to_string(),
            group_name: None,
            status: ChildStatus::Active,
            photo_path: None,
            notes: None,
            primary_phone: None,
            allergies: None,
            medical_notes: None,
            medical_certificate_path: None,
            medical_certificate_name: None,
            created_at: "2026-09-01T00:00:00.000Z".to_string(),
            updated_at: "2026-09-01T00:00:00.000Z".to_string(),
            class_id: None,
        }
    }

    fn sample_class(id: i64, name: &str, school_year: &str) -> Class {
        Class {
            id,
            teacher_id: 1,
            name: name.to_string(),
            level: "Petite section".to_string(),
            capacity: 20,
            description: None,
            school_year: school_year.to_string(),
            created_by: None,
            updated_by: None,
            created_at: "2026-09-01T00:00:00.000Z".to_string(),
            updated_at: "2026-09-01T00:00:00.000Z".to_string(),
        }
    }

    fn sample_parent(id: i64, first_name: &str, last_name: &str, phone: &str) -> Parent {
        Parent {
            id,
            first_name: first_name.to_string(),
            last_name: last_name.to_string(),
            phone: phone.to_string(),
            secondary_phone: None,
            email: None,
            address: Some("12 Rue Example".to_string()),
            profession: None,
            created_at: "2026-09-01T00:00:00.000Z".to_string(),
            updated_at: "2026-09-01T00:00:00.000Z".to_string(),
        }
    }

    fn sample_link(id: i64, child_id: i64, parent_id: i64, relation: &str) -> ChildParent {
        ChildParent {
            id,
            child_id,
            parent_id,
            relation: relation.to_string(),
            created_at: "2026-09-01T00:00:00.000Z".to_string(),
        }
    }

    fn default_header() -> (String, String, String, Option<String>) {
        ("Crèche Les Petits Anges".to_string(), "1 Rue Example".to_string(), "Tél : 0550000000".to_string(), None)
    }

    #[test]
    fn relation_label_fr_translates_the_two_known_values() {
        assert_eq!(relation_label_fr("Father"), "Père");
        assert_eq!(relation_label_fr("Mother"), "Mère");
    }

    #[test]
    fn relation_label_fr_passes_through_an_unknown_relation_unchanged() {
        assert_eq!(relation_label_fr("Oncle"), "Oncle");
        assert_eq!(relation_label_fr("Guardian"), "Tuteur/Tutrice légal(e)");
    }

    #[test]
    fn resolve_attestation_data_fills_in_child_identity_fields() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.child_full_name, "Amel Haddad");
        assert_eq!(data.registration_number, "CRE-2026-0001");
        assert_eq!(data.date_of_birth_fr, "15/03/2020");
        assert_eq!(data.place_of_birth.as_deref(), Some("Tlemcen"));
        assert_eq!(data.enrollment_date_fr, "01/09/2026");
    }

    #[test]
    fn resolve_attestation_data_never_fabricates_a_missing_place_of_birth() {
        let mut child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        child.place_of_birth = None;
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.place_of_birth, None);
    }

    #[test]
    fn resolve_attestation_data_treats_a_blank_place_of_birth_as_missing() {
        let mut child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        child.place_of_birth = Some("   ".to_string());
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.place_of_birth, None);
    }

    #[test]
    fn resolve_attestation_data_uses_the_class_school_year_when_a_class_is_assigned() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let class = sample_class(10, "Les Papillons", "2026-2027");
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), Some(&class), &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.school_year, "2026-2027");
        assert_eq!(data.class_name.as_deref(), Some("Les Papillons"));
    }

    #[test]
    fn resolve_attestation_data_falls_back_to_the_placeholder_school_year_without_a_class() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.school_year, CURRENT_SCHOOL_YEAR);
        assert_eq!(data.class_name, None);
    }

    #[test]
    fn resolve_attestation_data_handles_zero_linked_parents() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert!(data.parents.is_empty());
    }

    #[test]
    fn resolve_attestation_data_resolves_both_a_father_and_a_mother_without_assuming_the_order() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();
        let father = sample_parent(100, "Karim", "Haddad", "0550111111");
        let mother = sample_parent(101, "Samira", "Haddad", "0550222222");
        let rows = vec![
            (sample_link(1, child.id, father.id, "Father"), Some(father)),
            (sample_link(2, child.id, mother.id, "Mother"), Some(mother)),
        ];

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &rows,
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.parents.len(), 2);
        assert!(data.parents.iter().any(|p| p.label == "Père" && p.full_name == "Karim Haddad"));
        assert!(data.parents.iter().any(|p| p.label == "Mère" && p.full_name == "Samira Haddad"));
    }

    #[test]
    fn resolve_attestation_data_skips_a_dangling_parent_link_whose_parent_row_is_gone() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();
        let rows = vec![(sample_link(1, child.id, 999, "Father"), None)];

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &rows,
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert!(data.parents.is_empty(), "a dangling link with no resolvable parent must be skipped, not fabricated");
    }

    #[test]
    fn resolve_attestation_data_treats_a_blank_parent_phone_as_missing() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();
        let father = sample_parent(100, "Karim", "Haddad", "   ");
        let rows = vec![(sample_link(1, child.id, father.id, "Father"), Some(father))];

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &rows,
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        assert_eq!(data.parents[0].phone, None);
    }

    #[test]
    fn resolve_attestation_data_keeps_two_different_childrens_data_fully_isolated() {
        let (name_a, address_a, contact_a, director_a) = default_header();
        let child_a = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let parent_a = sample_parent(100, "Karim", "Haddad", "0550111111");
        let rows_a = vec![(sample_link(1, child_a.id, parent_a.id, "Father"), Some(parent_a))];
        let data_a = resolve_attestation_data(
            &child_a, name_a, address_a, contact_a, director_a, "Alger".to_string(), None, &rows_a,
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        let (name_b, address_b, contact_b, director_b) = default_header();
        let child_b = sample_child(2, "CRE-2026-0002", "Yacine", "Belkacem");
        let parent_b = sample_parent(200, "Nadia", "Belkacem", "0550999999");
        let rows_b = vec![(sample_link(2, child_b.id, parent_b.id, "Mother"), Some(parent_b))];
        let data_b = resolve_attestation_data(
            &child_b, name_b, address_b, contact_b, director_b, "Alger".to_string(), None, &rows_b,
            "11/10/2026".to_string(), "20/06/2021".to_string(), "01/09/2026".to_string(),
        );

        assert_ne!(data_a.child_full_name, data_b.child_full_name);
        assert_ne!(data_a.registration_number, data_b.registration_number);
        assert_eq!(data_a.parents.len(), 1);
        assert_eq!(data_b.parents.len(), 1);
        assert_ne!(data_a.parents[0].full_name, data_b.parents[0].full_name);
        assert!(!data_a.parents.iter().any(|p| p.full_name == "Nadia Belkacem"), "child A must never see child B's parent");
        assert!(!data_b.parents.iter().any(|p| p.full_name == "Karim Haddad"), "child B must never see child A's parent");
    }

    #[test]
    fn build_attestation_page_does_not_panic_with_minimal_data() {
        let child = sample_child(1, "CRE-2026-0001", "Amel", "Haddad");
        let (name, address, contact, director) = default_header();
        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Alger".to_string(), None, &[],
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        let _page = build_attestation_page(&data, None);
    }

    #[test]
    fn build_attestation_page_does_not_panic_with_long_names_and_two_parents() {
        let child = sample_child(
            1,
            "CRE-2026-0001",
            "Jean-Alexandre-Maximilien",
            "De La Fontaine-Bourguiba-Zaidi El Hadji Mohammed Abderrahmane",
        );
        let class = sample_class(10, "Grande Section Internationale Francophone Multilingue", "2026-2027");
        let (name, address, contact, director) = (
            "Crèche Internationale Francophone Les Petits Génies de Demain".to_string(),
            "123 Avenue Très Longue Du Boulevard Principal, Quartier Administratif, Sidi Bel Abbès".to_string(),
            contact_line_sample(),
            Some("Mohammed Abderrahmane El Haddad Bourguiba".to_string()),
        );
        let father = sample_parent(100, "Jean-Alexandre", "De La Fontaine-Bourguiba", "0550111111");
        let mother = sample_parent(101, "Samira-Nadia", "De La Fontaine-Bourguiba", "0550222222");
        let rows = vec![
            (sample_link(1, child.id, father.id, "Father"), Some(father)),
            (sample_link(2, child.id, mother.id, "Mother"), Some(mother)),
        ];

        let data = resolve_attestation_data(
            &child, name, address, contact, director, "Sidi Bel Abbès".to_string(), Some(&class), &rows,
            "11/10/2026".to_string(), "15/03/2020".to_string(), "01/09/2026".to_string(),
        );

        let _page = build_attestation_page(&data, None);
    }

    fn contact_line_sample() -> String {
        "Tél : 0550000000 / 0660000000 · Email : contact@example.com".to_string()
    }
}
