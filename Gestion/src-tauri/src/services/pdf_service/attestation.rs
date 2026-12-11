use printpdf::{
    BuiltinFont, Color, Mm, Op, PdfFontHandle, PdfPage, Point, Pt, RawImage, Rgb, TextItem,
    XObjectId,
};

use crate::config::creche_info::{CRECHE_INFO, CURRENT_SCHOOL_YEAR};
use crate::models::child::Child;

use super::image_placement::fit_within_box;
use super::text_layout::centered_x_mm;

const PAGE_WIDTH_MM: f32 = 210.0;
const PAGE_HEIGHT_MM: f32 = 297.0;

const TEXT_COLOR: (f32, f32, f32) = (0.10, 0.10, 0.10);
const MUTED_COLOR: (f32, f32, f32) = (0.40, 0.40, 0.40);

fn y_from_top(top_mm: f32) -> f32 {
    PAGE_HEIGHT_MM - top_mm
}

fn set_color(ops: &mut Vec<Op>, rgb: (f32, f32, f32)) {
    ops.push(Op::SetFillColor {
        col: Color::Rgb(Rgb::new(rgb.0, rgb.1, rgb.2, None)),
    });
}

fn centered_line(ops: &mut Vec<Op>, text: &str, font: BuiltinFont, size: f32, top_mm: f32) {
    let x = centered_x_mm(text, size, PAGE_WIDTH_MM);
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(font),
        size: Pt(size),
    });
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(x), Mm(y_from_top(top_mm))),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(text.to_string())],
    });
}

fn left_line(ops: &mut Vec<Op>, text: &str, font: BuiltinFont, size: f32, left_mm: f32, top_mm: f32) {
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(font),
        size: Pt(size),
    });
    ops.push(Op::SetTextCursor {
        pos: Point::new(Mm(left_mm), Mm(y_from_top(top_mm))),
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(text.to_string())],
    });
}

/// Builds the single A4 "Attestation d'inscription" page for `child`, using
/// only fields already on the real record — nothing here is hard-coded per
/// child. `logo` is `None` when the bundled crèche logo resource is
/// missing (see `logo.rs`); the header simply omits it in that case.
pub(crate) fn build_attestation_page(
    child: &Child,
    logo: Option<(&RawImage, XObjectId)>,
    issue_date_fr: &str,
    date_of_birth_fr: &str,
) -> PdfPage {
    let mut ops: Vec<Op> = vec![Op::StartTextSection];
    set_color(&mut ops, TEXT_COLOR);

    // --- Header: logo + crèche identity, centered ---
    let mut header_top_mm = 15.0;
    if let Some((image, xobject_id)) = logo {
        let box_w_mm = 30.0;
        let box_h_mm = 22.0;
        let box_x_mm = (PAGE_WIDTH_MM - box_w_mm) / 2.0;
        let box_y_top_mm = header_top_mm;
        let placement = fit_within_box(
            image.width,
            image.height,
            super::image_placement::mm_to_pt(box_x_mm),
            super::image_placement::mm_to_pt(PAGE_HEIGHT_MM - box_y_top_mm - box_h_mm),
            super::image_placement::mm_to_pt(box_w_mm),
            super::image_placement::mm_to_pt(box_h_mm),
        );
        ops.push(Op::EndTextSection);
        ops.push(Op::UseXobject {
            id: xobject_id,
            transform: placement,
        });
        ops.push(Op::StartTextSection);
        set_color(&mut ops, TEXT_COLOR);
        header_top_mm += box_h_mm + 6.0;
    }

    centered_line(&mut ops, CRECHE_INFO.name, BuiltinFont::HelveticaBold, 14.0, header_top_mm);
    set_color(&mut ops, MUTED_COLOR);
    centered_line(&mut ops, CRECHE_INFO.address_line, BuiltinFont::Helvetica, 9.0, header_top_mm + 6.0);
    let contact_line = format!(
        "Tél : {} · Email : {}",
        CRECHE_INFO.phones.join(" / "),
        CRECHE_INFO.email
    );
    centered_line(&mut ops, &contact_line, BuiltinFont::Helvetica, 9.0, header_top_mm + 11.0);
    set_color(&mut ops, TEXT_COLOR);

    // --- Title ---
    let title_top_mm = header_top_mm + 26.0;
    centered_line(
        &mut ops,
        "ATTESTATION D'INSCRIPTION",
        BuiltinFont::HelveticaBold,
        18.0,
        title_top_mm,
    );

    // --- Body ---
    let full_name = format!("{} {}", child.first_name, child.last_name);
    let place_of_birth = child.place_of_birth.as_deref().unwrap_or("\u{2014}");

    let mut body_top_mm = title_top_mm + 20.0;
    let line_height_mm = 8.0;
    let margin_mm = 25.0;

    left_line(
        &mut ops,
        &format!("Nous soussignés, {}, attestons que :", CRECHE_INFO.name),
        BuiltinFont::Helvetica,
        12.0,
        margin_mm,
        body_top_mm,
    );
    body_top_mm += line_height_mm + 4.0;

    centered_line(&mut ops, &full_name, BuiltinFont::HelveticaBold, 15.0, body_top_mm);
    body_top_mm += line_height_mm + 4.0;

    left_line(
        &mut ops,
        &format!("Né(e) le {date_of_birth_fr} à {place_of_birth},"),
        BuiltinFont::Helvetica,
        12.0,
        margin_mm,
        body_top_mm,
    );
    body_top_mm += line_height_mm;

    left_line(
        &mut ops,
        &format!(
            "est inscrit(e) dans notre crèche pour l'année scolaire {CURRENT_SCHOOL_YEAR}."
        ),
        BuiltinFont::Helvetica,
        12.0,
        margin_mm,
        body_top_mm,
    );
    body_top_mm += line_height_mm + 6.0;

    left_line(
        &mut ops,
        "Cette attestation est délivrée à la demande des parents",
        BuiltinFont::Helvetica,
        12.0,
        margin_mm,
        body_top_mm,
    );
    body_top_mm += line_height_mm;

    left_line(
        &mut ops,
        "pour servir et valoir ce que de droit.",
        BuiltinFont::Helvetica,
        12.0,
        margin_mm,
        body_top_mm,
    );

    // --- Bottom-right: issue date + signature line ---
    let issue_line = format!("Fait à {}, le {issue_date_fr}", CRECHE_INFO.city);
    let signature_top_mm = PAGE_HEIGHT_MM - 55.0;
    let right_margin_mm = margin_mm;

    let issue_x = PAGE_WIDTH_MM - right_margin_mm
        - super::text_layout::estimate_text_width_mm(&issue_line, 11.0);
    left_line(&mut ops, &issue_line, BuiltinFont::Helvetica, 11.0, issue_x, signature_top_mm);

    let signature_text = "Signature et Cachet de la Crèche";
    let signature_x = PAGE_WIDTH_MM - right_margin_mm
        - super::text_layout::estimate_text_width_mm(signature_text, 11.0);
    set_color(&mut ops, MUTED_COLOR);
    left_line(
        &mut ops,
        signature_text,
        BuiltinFont::Helvetica,
        11.0,
        signature_x,
        signature_top_mm + 18.0,
    );

    ops.push(Op::EndTextSection);

    PdfPage::new(Mm(PAGE_WIDTH_MM), Mm(PAGE_HEIGHT_MM), ops)
}
