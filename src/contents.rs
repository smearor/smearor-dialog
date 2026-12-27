use glib::Object;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Orientation;
use gtk4::Widget;

mod imp {
    pub use crate::imp::contents::SmearorDialogContentsImpl;
}

glib::wrapper! {
    /// The `contents` CSS node inside a [`crate::SmearorDialog`]'s
    /// surface - deliberately GTK's own node name (the inner box a
    /// `GtkPopover` builds): Adwaita's `popover > contents` /
    /// `popover.background > contents` rules (padding, background)
    /// apply unmodified, no extra stylesheet needed.
    pub struct SmearorDialogContents(ObjectSubclass<imp::SmearorDialogContentsImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorDialogContents {
    /// A vertical contents box.
    pub fn new() -> Self {
        Object::builder().property("orientation", Orientation::Vertical).build()
    }
}

impl Default for SmearorDialogContents {
    fn default() -> Self {
        Self::new()
    }
}
