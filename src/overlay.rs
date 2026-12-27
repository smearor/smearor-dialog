use crate::SmearorDialog;
use glib::Object;
use glib::prelude::*;
use glib::subclass::types::ObjectSubclassIsExt;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Widget;
use gtk4::prelude::IsA;
use gtk4::prelude::WidgetExt;

mod imp {
    pub use crate::imp::overlay::SmearorOverlayImpl;
}

glib::wrapper! {
    /// Dialog host: wraps a window's (or dialog's) content in a
    /// `GtkOverlay`. [`SmearorDialog`]s present into their nearest
    /// `SmearorOverlay` ancestor via [`SmearorDialog::present_within`],
    /// so they render as regular in-window overlays that follow all
    /// ancestor transformations.
    pub struct SmearorOverlay(ObjectSubclass<imp::SmearorOverlayImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl SmearorOverlay {
    /// An overlay hosting no dialogs yet.
    pub fn new() -> Self {
        Object::new()
    }

    /// The nearest `SmearorOverlay` ancestor of `widget`, if any.
    pub fn find(widget: &impl IsA<Widget>) -> Option<Self> {
        widget.as_ref().ancestor(Self::static_type()).and_then(|ancestor| ancestor.downcast().ok())
    }

    /// Shows `dialog` covering the overlay's content.
    pub fn add_dialog(&self, dialog: &SmearorDialog) {
        self.imp().add_dialog(dialog.upcast_ref::<Widget>());
    }

    /// Removes `dialog` from the overlay.
    pub fn remove_dialog(&self, dialog: &SmearorDialog) {
        dialog.unparent();
    }
}

impl Default for SmearorOverlay {
    fn default() -> Self {
        Self::new()
    }
}
