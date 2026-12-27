use glib::Object;
use gtk4::Accessible;
use gtk4::Actionable;
use gtk4::Buildable;
use gtk4::Button;
use gtk4::ConstraintTarget;
use gtk4::Widget;

mod imp {
    pub use crate::imp::font_button::SmearorFontDialogButtonImpl;
}

glib::wrapper! {
    /// `Gtk.FontDialogButton` drop-in replacement: a button displaying
    /// the current font that presents a `GtkFontChooserWidget` inside a
    /// [`crate::SmearorDialog`] on the nearest
    /// [`crate::SmearorOverlay`] ancestor - the picker stays inside the
    /// window tree and follows ancestor transformations instead of
    /// opening a separate toplevel. Falls back to the native
    /// `GtkFontDialog` when no overlay host exists.
    pub struct SmearorFontDialogButton(ObjectSubclass<imp::SmearorFontDialogButtonImpl>)
        @extends Button, Widget,
        @implements Accessible, Actionable, Buildable, ConstraintTarget;
}

impl SmearorFontDialogButton {
    /// A font dialog button.
    pub fn new() -> Self {
        Object::new()
    }
}

impl Default for SmearorFontDialogButton {
    fn default() -> Self {
        Self::new()
    }
}
