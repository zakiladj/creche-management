use printpdf::{
    BuiltinFont, Color, Mm, Op, PaintMode, PdfFontHandle, PdfPage, Point, Pt, RawImage, Rect, Rgb,
    TextItem, XObjectId,
};

use crate::models::subscription_plan::SubscriptionType;

use super::image_placement::fit_within_box;
use super::text_layout::{centered_x_mm, estimate_text_width_mm};

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;

const TEXT_COLOR: (f32, f32, f32) = (0.10, 0.10, 0.10);
const MUTED_COLOR: (f32, f32, f32) = (0.40, 0.40, 0.40);
const RULE_COLOR: (f32, f32, f32) = (0.80, 0.80, 0.80);

const MARGIN_MM: f32 = 20.0;

/// Same French-label convention `SUBSCRIPTION_TYPE_LABELS` uses in
/// `subscription-format.ts` (rule 45/52) — necessarily duplicated here
/// rather than shared, since PDF generation runs entirely in Rust and
/// cannot import a `.ts` module (the same "necessary duplication across
/// the Rust/TS boundary" tradeoff already accepted for `CrecheInfo`).
fn subscription_type_label_fr(value: SubscriptionType) -> &'static str {
    match value {
        SubscriptionType::Monthly => "Mensuel",
        SubscriptionType::Quarterly => "Trimestriel",
        SubscriptionType::Biannual => "Semestriel",
        SubscriptionType::Annual => "Annuel",
        SubscriptionType::Other => "Autre",
    }
}

/// Every already-resolved, already-formatted value the receipt page
/// needs. Assembled by `pdf_service::generate_child_subscription_receipt_pdf`
/// from several repositories (child, class, parent, plan, subscription) —
/// this module only ever lays out already-fetched data, never queries the
/// database itself (rule 35: SQL stays in repositories).
pub(crate) struct ReceiptData {
    /// Resolved from `creche_settings` (Phase 10.5) when the
    /// administrator has configured it, falling back to the hardcoded
    /// `CRECHE_INFO` defaults otherwise — see
    /// `pdf_service::resolve_creche_header`. Never read directly from
    /// `CRECHE_INFO` in this module anymore, so a future Settings
    /// change needs no change here at all.
    pub creche_name: String,
    pub creche_address: String,
    pub creche_contact_line: String,
    /// "Director name if available" (this phase's own spec) — `None`
    /// omits the line entirely rather than printing an empty one.
    pub creche_director_name: Option<String>,
    pub reference_number: String,
    pub generated_date_fr: String,
    pub child_subscription_id: i64,
    pub child_full_name: String,
    pub class_name: Option<String>,
    pub parent_name: Option<String>,
    pub parent_phone: Option<String>,
    pub plan_title: String,
    pub subscription_type: SubscriptionType,
    pub description: Option<String>,
    pub start_date_fr: String,
    pub end_date_fr: String,
    pub duration_days: i64,
    pub status_label: String,
    pub price: f64,
    pub registration_fee: Option<f64>,
    pub books_fee: Option<f64>,
    pub subtotal: f64,
    /// `None` when the subscription predates Phase 10.4.1's discount
    /// input (its own `amount_paid` was never recorded) — the receipt
    /// then honestly prints "—" rather than fabricating a discount.
    pub discount: Option<f64>,
    pub final_amount: Option<f64>,
    pub amount_paid: Option<f64>,
    pub remaining_amount: Option<f64>,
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

fn amount_or_dash(value: Option<f64>) -> String {
    match value {
        Some(amount) => format!("{amount:.2} DA"),
        None => "\u{2014}".to_string(),
    }
}

fn horizontal_rule(ops: &mut Vec<Op>, top_mm: f32, left_mm: f32, right_mm: f32) {
    set_color(ops, RULE_COLOR);
    ops.push(Op::DrawRectangle {
        rectangle: Rect {
            x: Pt(super::image_placement::mm_to_pt(left_mm)),
            y: Pt(super::image_placement::mm_to_pt(y_from_top(top_mm))),
            width: Pt(super::image_placement::mm_to_pt(right_mm - left_mm)),
            height: Pt(0.6),
            mode: Some(PaintMode::Fill),
            winding_order: None,
        },
    });
    set_color(ops, TEXT_COLOR);
}

/// A single row of the financial table: description on the left,
/// quantity/unit price/total right-aligned in their own columns.
fn table_row(ops: &mut Vec<Op>, label: &str, qty: &str, unit_price: &str, total: &str, top_mm: f32, bold: bool) {
    let font = if bold { BuiltinFont::HelveticaBold } else { BuiltinFont::Helvetica };
    let right_edge = PAGE_WIDTH_MM - MARGIN_MM;
    text_at(ops, label, font, 10.5, MARGIN_MM, top_mm);
    right_text(ops, qty, font, 10.5, MARGIN_MM + 95.0, top_mm);
    right_text(ops, unit_price, font, 10.5, MARGIN_MM + 130.0, top_mm);
    right_text(ops, total, font, 10.5, right_edge, top_mm);
}

/// Builds the single A4 "Reçu de paiement" page for one
/// `child_subscriptions` row. Mirrors `attestation::build_attestation_page`'s
/// overall shape (centered header with the crèche's identity, a title,
/// then a left-aligned body) extended with a client-information block, a
/// financial table, and a two-column signature area.
pub(crate) fn build_receipt_page(data: &ReceiptData, logo: Option<(&RawImage, XObjectId)>) -> PdfPage {
    let mut ops: Vec<Op> = Vec::new();
    set_color(&mut ops, TEXT_COLOR);

    // --- Header: logo + crèche identity, centered (same structure as the attestation) ---
    let mut top_mm = 15.0;
    if let Some((image, xobject_id)) = logo {
        let box_w_mm = 26.0;
        let box_h_mm = 18.0;
        let box_x_mm = (PAGE_WIDTH_MM - box_w_mm) / 2.0;
        let placement = fit_within_box(
            image.width,
            image.height,
            super::image_placement::mm_to_pt(box_x_mm),
            super::image_placement::mm_to_pt(PAGE_HEIGHT_MM - top_mm - box_h_mm),
            super::image_placement::mm_to_pt(box_w_mm),
            super::image_placement::mm_to_pt(box_h_mm),
        );
        ops.push(Op::UseXobject { id: xobject_id, transform: placement });
        top_mm += box_h_mm + 5.0;
    }

    centered_text(&mut ops, &data.creche_name, BuiltinFont::HelveticaBold, 14.0, top_mm);
    set_color(&mut ops, MUTED_COLOR);
    centered_text(&mut ops, &data.creche_address, BuiltinFont::Helvetica, 8.5, top_mm + 5.5);
    centered_text(&mut ops, &data.creche_contact_line, BuiltinFont::Helvetica, 8.5, top_mm + 10.0);
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 18.0;

    if let Some(director_name) = &data.creche_director_name {
        set_color(&mut ops, MUTED_COLOR);
        centered_text(&mut ops, &format!("Responsable : {director_name}"), BuiltinFont::Helvetica, 8.5, top_mm);
        set_color(&mut ops, TEXT_COLOR);
        top_mm += 5.5;
    }

    horizontal_rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM);
    top_mm += 8.0;

    // --- Title + receipt info ---
    centered_text(&mut ops, "REÇU DE PAIEMENT", BuiltinFont::HelveticaBold, 17.0, top_mm);
    top_mm += 9.0;
    set_color(&mut ops, MUTED_COLOR);
    let receipt_meta = format!(
        "Référence : {} · Émis le {} · Abonnement n° {}",
        data.reference_number, data.generated_date_fr, data.child_subscription_id
    );
    centered_text(&mut ops, &receipt_meta, BuiltinFont::Helvetica, 9.5, top_mm);
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 12.0;

    // --- Client information ---
    text_at(&mut ops, "Informations client", BuiltinFont::HelveticaBold, 11.5, MARGIN_MM, top_mm);
    top_mm += 6.5;
    text_at(&mut ops, &format!("Enfant : {}", data.child_full_name), BuiltinFont::Helvetica, 10.5, MARGIN_MM, top_mm);
    if let Some(class_name) = &data.class_name {
        right_text(&mut ops, &format!("Classe : {class_name}"), BuiltinFont::Helvetica, 10.5, PAGE_WIDTH_MM - MARGIN_MM, top_mm);
    }
    top_mm += 6.0;
    let parent_name = data.parent_name.as_deref().unwrap_or("\u{2014}");
    text_at(&mut ops, &format!("Parent : {parent_name}"), BuiltinFont::Helvetica, 10.5, MARGIN_MM, top_mm);
    if let Some(parent_phone) = &data.parent_phone {
        right_text(&mut ops, &format!("Téléphone : {parent_phone}"), BuiltinFont::Helvetica, 10.5, PAGE_WIDTH_MM - MARGIN_MM, top_mm);
    }
    top_mm += 10.0;

    horizontal_rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM);
    top_mm += 8.0;

    // --- Subscription details ---
    text_at(&mut ops, "Détails de l'abonnement", BuiltinFont::HelveticaBold, 11.5, MARGIN_MM, top_mm);
    top_mm += 6.5;
    text_at(
        &mut ops,
        &format!("Formule : {} ({})", data.plan_title, subscription_type_label_fr(data.subscription_type)),
        BuiltinFont::Helvetica,
        10.5,
        MARGIN_MM,
        top_mm,
    );
    right_text(&mut ops, &format!("Statut : {}", data.status_label), BuiltinFont::Helvetica, 10.5, PAGE_WIDTH_MM - MARGIN_MM, top_mm);
    top_mm += 6.0;
    text_at(
        &mut ops,
        &format!("Période : du {} au {} ({} jours)", data.start_date_fr, data.end_date_fr, data.duration_days),
        BuiltinFont::Helvetica,
        10.5,
        MARGIN_MM,
        top_mm,
    );
    top_mm += 6.0;
    if let Some(description) = &data.description {
        text_at(&mut ops, &format!("Description : {description}"), BuiltinFont::Helvetica, 9.5, MARGIN_MM, top_mm);
        top_mm += 6.0;
    }
    top_mm += 4.0;

    horizontal_rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM);
    top_mm += 9.0;

    // --- Financial table ---
    set_color(&mut ops, MUTED_COLOR);
    table_row(&mut ops, "Description", "Qté", "Prix unitaire", "Total", top_mm, true);
    set_color(&mut ops, TEXT_COLOR);
    top_mm += 5.0;
    horizontal_rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM);
    top_mm += 7.0;

    table_row(&mut ops, "Abonnement", "1", &format!("{:.2} DA", data.price), &format!("{:.2} DA", data.price), top_mm, false);
    top_mm += 6.5;
    if let Some(registration_fee) = data.registration_fee {
        table_row(
            &mut ops,
            "Frais d'inscription",
            "1",
            &format!("{registration_fee:.2} DA"),
            &format!("{registration_fee:.2} DA"),
            top_mm,
            false,
        );
        top_mm += 6.5;
    }
    if let Some(books_fee) = data.books_fee {
        table_row(&mut ops, "Frais de livres", "1", &format!("{books_fee:.2} DA"), &format!("{books_fee:.2} DA"), top_mm, false);
        top_mm += 6.5;
    }
    top_mm += 3.0;
    horizontal_rule(&mut ops, top_mm, MARGIN_MM, PAGE_WIDTH_MM - MARGIN_MM);
    top_mm += 8.0;

    // --- Summary ---
    let right_edge = PAGE_WIDTH_MM - MARGIN_MM;
    let summary_label_x = MARGIN_MM + 110.0;
    let summary_line = |ops: &mut Vec<Op>, label: &str, value: &str, top: f32, bold: bool| {
        let font = if bold { BuiltinFont::HelveticaBold } else { BuiltinFont::Helvetica };
        text_at(ops, label, font, 10.5, summary_label_x, top);
        right_text(ops, value, font, 10.5, right_edge, top);
    };

    summary_line(&mut ops, "Sous-total", &format!("{:.2} DA", data.subtotal), top_mm, false);
    top_mm += 6.0;
    summary_line(&mut ops, "Remise", &amount_or_dash(data.discount), top_mm, false);
    top_mm += 6.0;
    summary_line(&mut ops, "Total facturé", &amount_or_dash(data.final_amount), top_mm, true);
    top_mm += 6.0;
    summary_line(&mut ops, "Montant payé", &amount_or_dash(data.amount_paid), top_mm, false);
    top_mm += 6.0;
    summary_line(&mut ops, "Reste à payer", &amount_or_dash(data.remaining_amount), top_mm, false);
    top_mm += 18.0;

    // --- Signature area ---
    let signature_line_y = top_mm + 14.0;
    text_at(&mut ops, "Signature du parent", BuiltinFont::Helvetica, 10.0, MARGIN_MM, top_mm);
    horizontal_rule(&mut ops, signature_line_y, MARGIN_MM, MARGIN_MM + 65.0);

    let creche_signature_label = "Signature et cachet de la crèche";
    let creche_signature_x = right_edge - estimate_text_width_mm(creche_signature_label, 10.0);
    text_at(&mut ops, creche_signature_label, BuiltinFont::Helvetica, 10.0, creche_signature_x, top_mm);
    horizontal_rule(&mut ops, signature_line_y, right_edge - 65.0, right_edge);

    // --- Footer ---
    set_color(&mut ops, MUTED_COLOR);
    centered_text(
        &mut ops,
        "Document généré automatiquement — Creche Manager",
        BuiltinFont::Helvetica,
        8.0,
        PAGE_HEIGHT_MM - 15.0,
    );

    PdfPage::new(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), ops)
}
