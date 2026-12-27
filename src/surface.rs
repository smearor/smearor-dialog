use glib::Object;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Orientation;
use gtk4::Widget;

mod imp {
    pub use crate::imp::surface::SmearorDialogSurfaceImpl;
}

glib::wrapper! {
    /// The centered surface inside a [`crate::SmearorDialog`]. Carries
    /// the `popover` CSS node name and `background` class so themes
    /// render it like an elevated card (`popover.background > contents`).
    pub struct SmearorDialogSurface(ObjectSubclass<imp::SmearorDialogSurfaceImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorDialogSurface {
    /// A vertical surface.
    pub fn new() -> Self {
        Object::builder().property("orientation", Orientation::Vertical).build()
    }
}

impl Default for SmearorDialogSurface {
    fn default() -> Self {
        Self::new()
    }
}
