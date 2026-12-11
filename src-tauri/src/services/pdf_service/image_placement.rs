use printpdf::{Pt, XObjectRotation, XObjectTransform};

/// Computes the `XObjectTransform` that fits an image of `image_w_px` x
/// `image_h_px` pixels, preserving aspect ratio ("contain"), inside a box
/// `box_w_pt` x `box_h_pt` PDF points whose bottom-left corner sits at
/// `(box_x_pt, box_y_pt)`, centering the image within that box on
/// whichever axis has slack.
///
/// `printpdf` places an image via a single `dpi` value that maps pixels to
/// points uniformly on both axes (`target = px * 72 / dpi`); computing the
/// larger of the two per-axis "exact fit" dpis guarantees neither
/// dimension overflows the box.
pub(crate) fn fit_within_box(
    image_w_px: usize,
    image_h_px: usize,
    box_x_pt: f32,
    box_y_pt: f32,
    box_w_pt: f32,
    box_h_pt: f32,
) -> XObjectTransform {
    let dpi_for_width = image_w_px as f32 * 72.0 / box_w_pt;
    let dpi_for_height = image_h_px as f32 * 72.0 / box_h_pt;
    let dpi = dpi_for_width.max(dpi_for_height).max(1.0);

    let actual_w_pt = image_w_px as f32 * 72.0 / dpi;
    let actual_h_pt = image_h_px as f32 * 72.0 / dpi;

    let translate_x_pt = box_x_pt + (box_w_pt - actual_w_pt) / 2.0;
    let translate_y_pt = box_y_pt + (box_h_pt - actual_h_pt) / 2.0;

    XObjectTransform {
        translate_x: Some(Pt(translate_x_pt)),
        translate_y: Some(Pt(translate_y_pt)),
        rotate: None::<XObjectRotation>,
        scale_x: None,
        scale_y: None,
        dpi: Some(dpi),
        no_auto_scale: false,
    }
}

/// millimeters -> PDF points (72 pt = 1 inch = 25.4 mm).
pub(crate) fn mm_to_pt(mm: f32) -> f32 {
    mm * 72.0 / 25.4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn square_image_in_square_box_fills_it_exactly() {
        let box_w_pt = mm_to_pt(20.0);
        let transform = fit_within_box(100, 100, 0.0, 0.0, box_w_pt, box_w_pt);
        let dpi = transform.dpi.unwrap();
        let actual_w_pt = 100.0 * 72.0 / dpi;
        assert!((actual_w_pt - box_w_pt).abs() < 0.01);
    }

    #[test]
    fn wide_image_is_centered_vertically_in_a_tall_box() {
        // 200x100 image (2:1) inside a 20x20mm square box: width is the
        // binding constraint, so the image is centered vertically with
        // slack above and below.
        let box_pt = mm_to_pt(20.0);
        let transform = fit_within_box(200, 100, 0.0, 0.0, box_pt, box_pt);
        let dpi = transform.dpi.unwrap();
        let actual_h_pt = 100.0 * 72.0 / dpi;
        assert!(actual_h_pt < box_pt);
        let translate_y = transform.translate_y.unwrap().0;
        assert!(translate_y > 0.0);
    }

    #[test]
    fn mm_to_pt_matches_the_standard_conversion_factor() {
        assert!((mm_to_pt(25.4) - 72.0).abs() < 0.001);
    }
}
