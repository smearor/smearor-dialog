use glib::Object;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Widget;

mod imp {
    pub use crate::imp::backdrop::SmearorDialogBackdropImpl;
}

glib::wrapper! {
    /// The dimming, click-swallowing backdrop behind a
    /// [`crate::SmearorDialog`]'s surface (`smearor-dialog-backdrop` CSS
    /// node, dimmed by `css/default.css`).
    pub struct SmearorDialogBackdrop(ObjectSubclass<imp::SmearorDialogBackdropImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorDialogBackdrop {
    /// A backdrop.
    pub fn new() -> Self {
        Object::new()
    }
}

impl Default for SmearorDialogBackdrop {
    fn default() -> Self {
        Self::new()
    }
}
