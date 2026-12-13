//! AJS fork: the few controls the AI assistant's windows draw. PdfCraft 0.22 replaced its own
//! `widgets` and `theme` modules with the craft framework's components; the assistant keeps its
//! plain egui windows and takes the framework's buttons and pictures where they exist.

use craft::behavior::IconId;
use craft::ui::buttons::IconButton;
use craft::ui::contract::{Props as _, Show as _, clicked};
use craft::ui::display::PictureSize;

/// The colours the windows use, read from the current egui style.
pub(crate) struct Tokens {
    /// Secondary text: hints and empty states.
    pub text_muted: egui::Color32,
}

impl Tokens {
    pub(crate) fn get(ctx: &egui::Context) -> Self {
        Self { text_muted: ctx.global_style().visuals.weak_text_color() }
    }
}

/// The height the windows' fields and buttons share.
const FIELD_MIN_HEIGHT: f32 = 30.0;

/// Sizes the window's fields like the app's dialogs.
pub(crate) fn begin_dialog(ui: &mut egui::Ui) {
    ui.spacing_mut().interact_size.y = FIELD_MIN_HEIGHT;
}

/// A radio button.
pub(crate) fn radio<'a>(selected: bool, atoms: impl egui::IntoAtoms<'a>) -> impl egui::Widget + 'a {
    #[expect(clippy::disallowed_methods, reason = "the AI windows are plain egui, outside the framework's forms")]
    egui::RadioButton::new(selected, atoms)
}

/// A radio button that sets `current` to `alternative` when chosen.
pub(crate) fn radio_value<'a, V: PartialEq>(ui: &mut egui::Ui, current: &mut V, alternative: V, atoms: impl egui::IntoAtoms<'a>) -> egui::Response {
    let mut response = ui.add(radio(*current == alternative, atoms));
    if response.clicked() && *current != alternative {
        *current = alternative;
        response.mark_changed();
    }
    response
}

/// A check box.
pub(crate) fn checkbox<'a>(checked: &'a mut bool, atoms: impl egui::IntoAtoms<'a>) -> impl egui::Widget + 'a {
    #[expect(clippy::disallowed_methods, reason = "the AI windows are plain egui, outside the framework's forms")]
    egui::Checkbox::new(checked, atoms)
}

/// The AJS logo, about `size` points square.
pub(crate) fn ajs_mark(ui: &mut egui::Ui, _size: f32) {
    crate::brand::mark(ui, PictureSize::Icon);
}

pub(crate) mod icons {
    use super::*;

    /// An icon button with `tip` as its name and tooltip; `true` when clicked.
    pub(crate) fn button(ui: &mut egui::Ui, icon: &'static str, _size: f32, _selected: bool, tip: &str) -> Clicked {
        Clicked(clicked(&IconButton::new(IconId::new(icon)).label(tip.to_string()).show(ui)))
    }

    /// Whether the button was clicked, read as egui's `Response::clicked`.
    pub(crate) struct Clicked(bool);

    impl Clicked {
        pub(crate) fn clicked(&self) -> bool {
            self.0
        }
    }
}
