use glib::Object;
use glib::SignalHandlerId;
use glib::closure_local;
use glib::prelude::*;
use glib::subclass::types::ObjectSubclassIsExt;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Widget;
use gtk4::prelude::IsA;

mod imp {
    pub use crate::imp::dialog::SmearorDialogImpl;
}

glib::wrapper! {
    /// The in-window equivalent of a modal dialog: covers its host
    /// [`crate::SmearorOverlay`] with a dimming backdrop and centers a
    /// surface (`popover.background > contents` theme contract) holding
    /// `child`. Because it is a regular widget inside the host's tree it
    /// follows all ancestor transformations.
    ///
    /// Present with [`SmearorDialog::present_within`] (finds the nearest
    /// `SmearorOverlay` ancestor of the given widget); `close()` or a
    /// backdrop click / Escape (when `can-close`) emits `closed`.
    pub struct SmearorDialog(ObjectSubclass<imp::SmearorDialogImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl SmearorDialog {
    /// An empty dialog.
    pub fn new() -> Self {
        Object::new()
    }

    /// A dialog showing `child` on its surface.
    pub fn with_child(child: &impl IsA<Widget>) -> Self {
        Object::builder().property(crate::property_name::CHILD.as_str(), child).build()
    }

    /// Adds the dialog to the nearest `SmearorOverlay` ancestor of
    /// `widget`. `false` when there is none - callers can then fall back
    /// to presenting a real toplevel.
    pub fn present_within(&self, widget: &impl IsA<Widget>) -> bool {
        self.imp().present_within(widget.as_ref())
    }

    /// Removes the dialog from its host overlay and emits `closed`.
    pub fn close(&self) {
        self.imp().close();
    }

    /// Runs `f` when the dialog closed (any way).
    pub fn connect_closed(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CLOSED, true, closure_local!(move |dialog: Self| f(&dialog)))
    }
}

impl Default for SmearorDialog {
    fn default() -> Self {
        Self::new()
    }
}
