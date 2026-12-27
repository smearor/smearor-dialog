use glib::Object;
use glib::SignalHandlerId;
use glib::closure_local;
use glib::prelude::*;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Widget;
use gtk4::pango::FontDescription;

mod imp {
    pub use crate::imp::font_picker::SmearorFontPickerImpl;
}

glib::wrapper! {
    /// The reusable font-picking content [`SmearorFontDialogButton`]
    /// wraps in a [`crate::SmearorDialog`]: a `GtkFontChooserWidget`
    /// plus wired `_Cancel`/`_Select` actions.
    ///
    /// `show-header` (default true) renders the picker title bar;
    /// with `show-header` off the actions drop into a footer row - for
    /// hosts supplying their own title bar, e.g. a floating-board
    /// `Card` embedding the picker as its content.
    ///
    /// `font-desc` mirrors the chooser's live selection (preview while
    /// picking); `activated` fires on `_Select` or font activation,
    /// `cancelled` on `_Cancel` - the host decides what to close.
    pub struct SmearorFontPicker(ObjectSubclass<imp::SmearorFontPickerImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorFontPicker {
    /// A picker preset to `font_desc`.
    pub fn new(font_desc: &FontDescription) -> Self {
        Object::builder().property(crate::property_name::FONT_DESC.as_str(), font_desc).build()
    }

    /// Runs `f` when the user confirms a pick (`_Select` or activating
    /// a font in the list).
    pub fn connect_activated(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::ACTIVATED, true, closure_local!(move |picker: Self| f(&picker)))
    }

    /// Runs `f` when the user cancels (`_Cancel`).
    pub fn connect_cancelled(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CANCELLED, true, closure_local!(move |picker: Self| f(&picker)))
    }
}
