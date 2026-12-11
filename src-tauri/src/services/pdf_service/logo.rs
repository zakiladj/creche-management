use std::fs;
use std::path::Path;

use printpdf::RawImage;

/// Where the crèche logo is expected inside the app's bundled resource
/// directory (see `resources/branding/README.md` for the one-time setup
/// this depends on: the PNG file itself, plus the `bundle.resources` entry
/// in `tauri.conf.json`).
const LOGO_RESOURCE_PATH: &str = "branding/creche-logo.png";

/// Loads the crèche logo from the app's bundled resources, for use on
/// generated official documents (attestation, child card).
///
/// Returns `None` — logging a clear, specific warning — if the resource is
/// missing, unreadable, or not a decodable image, instead of failing PDF
/// generation entirely or embedding a broken/placeholder image: a document
/// without a logo is still fully usable, whereas blocking the whole
/// attestation/card feature on a purely decorative asset would not be.
pub(crate) fn load_logo(resource_dir: &Path) -> Option<RawImage> {
    let logo_path = resource_dir.join(LOGO_RESOURCE_PATH);

    let bytes = match fs::read(&logo_path) {
        Ok(bytes) => bytes,
        Err(err) => {
            eprintln!(
                "[pdf] crèche logo not found at {}: {err}. Generated documents will omit it \
                 until it is added — see src-tauri/resources/branding/README.md.",
                logo_path.display()
            );
            return None;
        }
    };

    let mut warnings = Vec::new();
    match RawImage::decode_from_bytes(&bytes, &mut warnings) {
        Ok(image) => Some(image),
        Err(err) => {
            eprintln!("[pdf] crèche logo at {} could not be decoded: {err}", logo_path.display());
            None
        }
    }
}
