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

/// Greedily wraps `text` into lines whose estimated width never exceeds
/// `max_width_mm`, breaking only at whitespace (never mid-word) — added for
/// Phase 16.3's attestation, which must gracefully handle long child/parent/
/// crèche names and addresses without clipping or overlapping content. A
/// single word wider than `max_width_mm` on its own is still kept on one
/// line unsplit (this project's formal document text never contains a
/// pathologically long unbroken token, so a hard mid-word break is not
/// worth the added complexity). Returns a single empty-string line for an
/// empty/whitespace-only input, so a caller can always advance its cursor
/// by `lines.len()` without special-casing "nothing to print."
pub(crate) fn wrap_text_to_width(text: &str, font_size_pt: f32, max_width_mm: f32) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_string()
        } else {
            format!("{current} {word}")
        };

        if current.is_empty() || estimate_text_width_mm(&candidate, font_size_pt) <= max_width_mm {
            current = candidate;
        } else {
            lines.push(current);
            current = word.to_string();
        }
    }

    if !current.is_empty() || lines.is_empty() {
        lines.push(current);
    }

    lines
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

    #[test]
    fn wrap_text_to_width_keeps_short_text_on_one_line() {
        let lines = wrap_text_to_width("Attestation d'inscription", 11.0, 170.0);
        assert_eq!(lines.len(), 1);
        assert_eq!(lines[0], "Attestation d'inscription");
    }

    #[test]
    fn wrap_text_to_width_splits_long_text_into_several_lines() {
        let long_sentence = "Nous soussignés attestons par la présente que cet enfant est bel et bien régulièrement inscrit dans notre établissement";
        let lines = wrap_text_to_width(long_sentence, 11.0, 80.0);

        assert!(lines.len() > 1, "a long sentence at a narrow width must wrap");
        for line in &lines {
            assert!(
                estimate_text_width_mm(line, 11.0) <= 80.0 + 1.0,
                "line '{line}' exceeds the requested width"
            );
        }
        assert_eq!(lines.join(" "), long_sentence, "wrapping must not lose or reorder any word");
    }

    #[test]
    fn wrap_text_to_width_never_splits_a_single_word() {
        let lines = wrap_text_to_width("Supercalifragilisticexpialidocious", 11.0, 5.0);
        assert_eq!(lines.len(), 1, "one over-wide word must stay on its own line, never hard-split");
    }

    #[test]
    fn wrap_text_to_width_returns_one_empty_line_for_empty_input() {
        let lines = wrap_text_to_width("", 11.0, 170.0);
        assert_eq!(lines, vec![String::new()]);
    }

    #[test]
    fn wrap_text_to_width_preserves_accented_french_characters() {
        let lines = wrap_text_to_width("Crèche Ali Wa Meriem — Sidi Bel Abbès", 11.0, 170.0);
        assert_eq!(lines.join(" "), "Crèche Ali Wa Meriem — Sidi Bel Abbès");
    }
}
