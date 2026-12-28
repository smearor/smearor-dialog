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

mod imp {
    pub use crate::imp::text_picker::SmearorTextPickerImpl;
}

glib::wrapper! {
    /// A single-line text-input dialog content: an `Entry` plus the
    /// shared `_Cancel`/accept chrome - "save as" or "rename"
    /// prompts, say.
    ///
    /// `text` mirrors the entry live (host preview, validation); the
    /// confirmed value is readable through `text()` from `activated`
    /// handlers on. `show-header` (default true) renders the `title`
    /// strip; off, the actions drop into a footer row - for hosts
    /// supplying their own title bar, e.g. a floating-board `Card`
    /// embedding the picker as its content.
    ///
    /// `activated` fires on accept or the entry's `activate` (Enter),
    /// `cancelled` on `_Cancel` - the host decides what to close.
    /// While `requires-text` is on (default) an empty entry keeps
    /// accept insensitive.
    pub struct SmearorTextPicker(ObjectSubclass<imp::SmearorTextPickerImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorTextPicker {
    /// An empty text input - set `title`, `text`/`placeholder-text`
    /// and optionally `accept-label`.
    pub fn new() -> Self {
        Object::new()
    }

    /// A text input preset with `title` and `text`.
    pub fn with_content(title: &str, text: &str) -> Self {
        Object::builder()
            .property(crate::property_name::TITLE.as_str(), title)
            .property(crate::property_name::TEXT.as_str(), text)
            .build()
    }

    /// Runs `f` when the user confirms (accept or Enter).
    pub fn connect_activated(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::ACTIVATED, true, closure_local!(move |picker: Self| f(&picker)))
    }

    /// Runs `f` when the user cancels (`_Cancel`).
    pub fn connect_cancelled(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CANCELLED, true, closure_local!(move |picker: Self| f(&picker)))
    }
}

impl Default for SmearorTextPicker {
    fn default() -> Self {
        Self::new()
    }
}
