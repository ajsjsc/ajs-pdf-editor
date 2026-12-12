//! AJS fork: the AJS logo (`assets/ajs/`, 128 px RGBA decoded at build time) in place of the
//! ArtCraft marks, which may not appear in modified versions (upstream `docs/brand/LICENSE-brand.txt`).

use craft::ui::contract::Show as _;
use craft::ui::display::{Picture, PictureSize};

const AJS_LOGO_RGBA: &[u8] = include_bytes!("../../../assets/ajs/ajs-logo-128.rgba");
const AJS_LOGO_SIZE: usize = 128;
/// The picture cache's key for the logo.
const AJS_LOGO_KEY: u64 = 0x414a_535f_6c6f_676f;

fn logo() -> egui::ColorImage {
    egui::ColorImage::from_rgba_unmultiplied([AJS_LOGO_SIZE, AJS_LOGO_SIZE], AJS_LOGO_RGBA)
}

/// The square AJS logo at `size` (works on light and dark).
pub(crate) fn mark(ui: &mut egui::Ui, size: PictureSize) {
    let _ = Picture::new("AJS".to_string(), AJS_LOGO_KEY, &logo).extent(size).show(ui);
}
