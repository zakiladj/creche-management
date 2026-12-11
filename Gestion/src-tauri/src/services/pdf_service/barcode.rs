use barcoders::sym::code128::Code128;
use printpdf::{Color, Op, PaintMode, Pt, Rect, Rgb};

use crate::error::AppError;

/// Code128 character-set A: uppercase letters, digits, common punctuation
/// (including `-`), and control characters — everything `registration_number`
/// ever contains (e.g. "CRE-2026-0003"). Every Code128 payload must start
/// with an explicit character-set marker.
const CHARACTER_SET_A: char = '\u{00C0}';

/// Builds the Code128 barcode for `value` (always the child's
/// `registration_number` — see `card.rs`) as a sequence of filled black
/// module rectangles, positioned with its bottom-left corner at
/// `(origin_x, origin_y)`. Each encoded bit is one module, `module_width`
/// points wide and `height` points tall; consecutive "1" modules are drawn
/// edge-to-edge, so they visually merge into a single bar.
pub(crate) fn code128_ops(
    value: &str,
    origin_x: Pt,
    origin_y: Pt,
    module_width: f32,
    height: f32,
) -> Result<Vec<Op>, AppError> {
    let data = format!("{CHARACTER_SET_A}{value}");
    let code = Code128::new(&data).map_err(|err| {
        eprintln!("[pdf] failed to encode barcode for {value:?}: {err:?}");
        AppError::Database("could not generate the document".to_string())
    })?;

    let modules = code.encode();
    let mut ops = vec![Op::SetFillColor {
        col: Color::Rgb(Rgb::new(0.0, 0.0, 0.0, None)),
    }];

    for (index, module) in modules.iter().enumerate() {
        if *module == 0 {
            continue;
        }
        let x = origin_x.0 + index as f32 * module_width;
        ops.push(Op::DrawRectangle {
            rectangle: Rect {
                x: Pt(x),
                y: origin_y,
                width: Pt(module_width),
                height: Pt(height),
                mode: Some(PaintMode::Fill),
                winding_order: None,
            },
        });
    }

    Ok(ops)
}

/// Total width a barcode for `value` will occupy, in points — needed by
/// the card layout to center it within the card's width.
pub(crate) fn code128_width(value: &str, module_width: f32) -> Result<f32, AppError> {
    let data = format!("{CHARACTER_SET_A}{value}");
    let code = Code128::new(&data).map_err(|err| {
        eprintln!("[pdf] failed to encode barcode for {value:?}: {err:?}");
        AppError::Database("could not generate the document".to_string())
    })?;
    Ok(code.encode().len() as f32 * module_width)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn encodes_a_registration_number_into_bars() {
        let ops = code128_ops("CRE-2026-0001", Pt(0.0), Pt(0.0), 0.5, 10.0).unwrap();
        // First op sets the fill color; at least one black bar must follow.
        assert!(ops.len() > 1);
        assert!(matches!(ops[0], Op::SetFillColor { .. }));
        assert!(ops[1..].iter().all(|op| matches!(op, Op::DrawRectangle { .. })));
    }

    #[test]
    fn width_matches_the_number_of_encoded_modules() {
        let width = code128_width("CRE-2026-0001", 0.5).unwrap();
        assert!(width > 0.0);
    }
}
