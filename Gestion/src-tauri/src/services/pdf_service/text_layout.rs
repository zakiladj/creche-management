/// Rough average-character-width heuristic for the Helvetica built-in font
/// (~0.5em per character). This build deliberately skips printpdf's
/// heavier `text_layout` feature (real glyph-width shaping) to stay
/// lightweight — good enough for visually centering/right-aligning short,
/// known, fixed French headings on an administrative document, not meant
/// to be pixel-perfect typography.
const AVERAGE_CHAR_WIDTH_EM: f32 = 0.5;

/// One PDF point in millimeters (72 pt = 1 inch = 25.4 mm).
const PT_TO_MM: f32 = 25.4 / 72.0;

pub(crate) fn estimate_text_width_pt(text: &str, font_size_pt: f32) -> f32 {
    text.chars().count() as f32 * font_size_pt * AVERAGE_CHAR_WIDTH_EM
}

pub(crate) fn estimate_text_width_mm(text: &str, font_size_pt: f32) -> f32 {
    estimate_text_width_pt(text, font_size_pt) * PT_TO_MM
}

/// The left-edge x position (in mm) that visually centers `text` within a
/// page/area of `container_width_mm`, never going further left than a
/// small safety margin.
pub(crate) fn centered_x_mm(text: &str, font_size_pt: f32, container_width_mm: f32) -> f32 {
    let width_mm = estimate_text_width_mm(text, font_size_pt);
    ((container_width_mm - width_mm) / 2.0).max(5.0)
}

/// Same as [`centered_x_mm`], but for layouts already working in points
/// (e.g. the child card, whose exact point dimensions matter).
pub(crate) fn centered_x_pt(text: &str, font_size_pt: f32, container_width_pt: f32) -> f32 {
    let width_pt = estimate_text_width_pt(text, font_size_pt);
    ((container_width_pt - width_pt) / 2.0).max(2.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn centers_short_text_near_the_middle() {
        let x = centered_x_mm("ABC", 12.0, 210.0);
        assert!(x > 90.0 && x < 105.0, "expected x near center, got {x}");
    }

    #[test]
    fn never_centers_past_the_left_margin() {
        let x = centered_x_mm(&"A".repeat(500), 40.0, 210.0);
        assert!(x >= 5.0);
    }
}
