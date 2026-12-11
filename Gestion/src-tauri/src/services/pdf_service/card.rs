use printpdf::{
    BuiltinFont, Color, Op, PaintMode, PdfFontHandle, PdfPage, Point, Pt, RawImage, Rect, Rgb,
    TextItem, XObjectId,
};

use crate::config::creche_info::{CRECHE_INFO, CURRENT_SCHOOL_YEAR};
use crate::error::AppError;
use crate::models::child::Child;

use super::barcode::{code128_ops, code128_width};
use super::image_placement::fit_within_box;
use super::text_layout::centered_x_pt;

/// The exact printable card size this project was given: 85.6 x 54 mm
/// (ISO/IEC 7810 ID-1), expressed in the precise PDF points requested —
/// **not** rounded through millimeters, and never auto-scaled to A4. Both
/// front and back pages use this exact size.
pub(crate) const CARD_WIDTH_PT: f32 = 242.65;
pub(crate) const CARD_HEIGHT_PT: f32 = 153.06;

const PRIMARY_BLUE: (f32, f32, f32) = (0.141, 0.400, 0.765); // matches the app's --primary token
const ACCENT_PINK: (f32, f32, f32) = (0.850, 0.451, 0.600);
const WHITE: (f32, f32, f32) = (1.0, 1.0, 1.0);
const TEXT_DARK: (f32, f32, f32) = (0.15, 0.15, 0.15);
const MUTED: (f32, f32, f32) = (0.45, 0.45, 0.45);

const HEADER_HEIGHT_PT: f32 = 24.0;
const MARGIN_PT: f32 = 8.0;

fn fill_color(rgb: (f32, f32, f32)) -> Op {
    Op::SetFillColor {
        col: Color::Rgb(Rgb::new(rgb.0, rgb.1, rgb.2, None)),
    }
}

fn filled_rect(x: f32, y: f32, w: f32, h: f32) -> Op {
    Op::DrawRectangle {
        rectangle: Rect {
            x: Pt(x),
            y: Pt(y),
            width: Pt(w),
            height: Pt(h),
            mode: Some(PaintMode::Fill),
            winding_order: None,
        },
    }
}

/// A single line of text is its own, self-contained text object
/// (`BT`...`ET`) — path/XObject operators are not valid PDF inside a text
/// object, and this file interleaves rectangles/images with text
/// throughout, so each call opens and closes its own text section rather
/// than sharing one long block with the graphics ops in between.
fn text(ops: &mut Vec<Op>, value: &str, font: BuiltinFont, size: f32, x: f32, y: f32) {
    ops.push(Op::StartTextSection);
    ops.push(Op::SetFont {
        font: PdfFontHandle::Builtin(font),
        size: Pt(size),
    });
    ops.push(Op::SetTextCursor {
        pos: Point { x: Pt(x), y: Pt(y) },
    });
    ops.push(Op::ShowText {
        items: vec![TextItem::Text(value.to_string())],
    });
    ops.push(Op::EndTextSection);
}

/// Front page: crèche identity, child identity/enrollment fields, photo,
/// and a Code128 barcode encoding `registration_number`. Deliberately
/// carries no allergy/medical/certificate/parent data — only what the
/// spec's front-card layout lists.
pub(crate) fn build_card_front_page(
    child: &Child,
    logo: Option<(&RawImage, XObjectId)>,
    photo: Option<(&RawImage, XObjectId)>,
    date_of_birth_fr: &str,
) -> Result<PdfPage, AppError> {
    let mut ops: Vec<Op> = Vec::new();

    // --- Header band ---
    ops.push(fill_color(PRIMARY_BLUE));
    ops.push(filled_rect(0.0, CARD_HEIGHT_PT - HEADER_HEIGHT_PT, CARD_WIDTH_PT, HEADER_HEIGHT_PT));

    let mut header_text_x = MARGIN_PT;
    if let Some((image, xobject_id)) = logo {
        let logo_box = 18.0;
        let logo_y = CARD_HEIGHT_PT - HEADER_HEIGHT_PT + (HEADER_HEIGHT_PT - logo_box) / 2.0;
        let placement = fit_within_box(image.width, image.height, MARGIN_PT, logo_y, logo_box, logo_box);
        ops.push(Op::UseXobject { id: xobject_id, transform: placement });
        header_text_x = MARGIN_PT + logo_box + 4.0;
    }

    ops.push(fill_color(WHITE));
    text(
        &mut ops,
        CRECHE_INFO.name,
        BuiltinFont::HelveticaBold,
        8.5,
        header_text_x,
        CARD_HEIGHT_PT - HEADER_HEIGHT_PT / 2.0 - 3.0,
    );

    // --- Photo (top-right, below header) ---
    let photo_w = 42.0;
    let photo_h = 52.0;
    let photo_x = CARD_WIDTH_PT - MARGIN_PT - photo_w;
    let photo_y = CARD_HEIGHT_PT - HEADER_HEIGHT_PT - 6.0 - photo_h;

    ops.push(fill_color((0.90, 0.90, 0.92)));
    ops.push(filled_rect(photo_x, photo_y, photo_w, photo_h));
    if let Some((image, xobject_id)) = photo {
        let placement = fit_within_box(image.width, image.height, photo_x, photo_y, photo_w, photo_h);
        ops.push(Op::UseXobject { id: xobject_id, transform: placement });
    }

    // --- Identity fields (left column) ---
    let fields_x = MARGIN_PT;
    let mut field_y = CARD_HEIGHT_PT - HEADER_HEIGHT_PT - 14.0;
    let line_height = 12.5;
    let label_size = 7.0;

    let phone = child.primary_phone.as_deref().unwrap_or("\u{2014}");
    let field_lines = [
        format!("Nom : {}", child.last_name),
        format!("Prénom : {}", child.first_name),
        format!("Date de naissance : {date_of_birth_fr}"),
        format!("Téléphone : {phone}"),
        format!("Année scolaire : {CURRENT_SCHOOL_YEAR}"),
    ];
    ops.push(fill_color(TEXT_DARK));
    for line in &field_lines {
        text(&mut ops, line, BuiltinFont::Helvetica, label_size, fields_x, field_y);
        field_y -= line_height;
    }

    // --- Bottom: code + barcode ---
    let code_label = format!("Code Enfant : {}", child.registration_number);
    ops.push(fill_color(MUTED));
    text(&mut ops, &code_label, BuiltinFont::Helvetica, 6.5, MARGIN_PT, 32.0);

    let module_width = 0.6;
    let barcode_height = 20.0;
    let barcode_width = code128_width(&child.registration_number, module_width)?;
    let barcode_x = ((CARD_WIDTH_PT - barcode_width) / 2.0).max(MARGIN_PT);
    let barcode_y = 8.0;
    ops.extend(code128_ops(
        &child.registration_number,
        Pt(barcode_x),
        Pt(barcode_y),
        module_width,
        barcode_height,
    )?);

    // --- Thin accent trim ---
    ops.push(fill_color(ACCENT_PINK));
    ops.push(filled_rect(0.0, 0.0, CARD_WIDTH_PT, 3.0));

    Ok(build_card_page(ops))
}

/// Back page: crèche branding and contact information only — no child
/// data of any kind, sensitive or otherwise.
pub(crate) fn build_card_back_page(logo: Option<(&RawImage, XObjectId)>) -> PdfPage {
    let mut ops: Vec<Op> = Vec::new();

    ops.push(fill_color(PRIMARY_BLUE));
    ops.push(filled_rect(0.0, 0.0, CARD_WIDTH_PT, 6.0));
    ops.push(filled_rect(0.0, CARD_HEIGHT_PT - 6.0, CARD_WIDTH_PT, 6.0));

    if let Some((image, xobject_id)) = logo {
        let logo_box_w = 60.0;
        let logo_box_h = 40.0;
        let logo_x = (CARD_WIDTH_PT - logo_box_w) / 2.0;
        let logo_y = CARD_HEIGHT_PT - 20.0 - logo_box_h;
        let placement = fit_within_box(image.width, image.height, logo_x, logo_y, logo_box_w, logo_box_h);
        ops.push(Op::UseXobject { id: xobject_id, transform: placement });
    }

    let address_lines = ["11 Rue Djouhel Boumedien,", "1er / 2ème étage,", "Sidi Bel Abbes"];
    let mut y = CARD_HEIGHT_PT - 78.0;
    for line in address_lines {
        let x = centered_x_pt(line, 7.5, CARD_WIDTH_PT);
        text(&mut ops, line, BuiltinFont::Helvetica, 7.5, x, y);
        y -= 10.0;
    }

    y -= 4.0;
    for &phone in CRECHE_INFO.phones {
        let x = centered_x_pt(phone, 7.5, CARD_WIDTH_PT);
        text(&mut ops, phone, BuiltinFont::Helvetica, 7.5, x, y);
        y -= 10.0;
    }

    build_card_page(ops)
}

fn build_card_page(ops: Vec<Op>) -> PdfPage {
    // Built manually (not via `PdfPage::new`, which takes `Mm` and would
    // round-trip through a unit conversion) so the page's media/trim/crop
    // boxes are the exact requested points, not an `Mm`-rounded
    // approximation of them.
    let media_box = Rect::from_wh(Pt(CARD_WIDTH_PT), Pt(CARD_HEIGHT_PT));
    PdfPage {
        media_box: media_box.clone(),
        trim_box: media_box.clone(),
        crop_box: media_box,
        ops,
    }
}
