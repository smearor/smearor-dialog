use glib::Object;
use glib::SignalHandlerId;
use glib::closure_local;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Widget;

mod imp {
    pub use crate::imp::alert_picker::SmearorAlertPickerImpl;
}

/// How a response button presents - the `AdwResponseAppearance`
/// counterpart mapping onto `suggested-action`/`destructive-action`.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ResponseAppearance {
    /// The plain default button.
    #[default]
    Default,
    /// `suggested-action` - the encouraged response.
    Suggested,
    /// `destructive-action` - an irreversible response.
    Destructive,
}

impl ResponseAppearance {
    /// The CSS class rendering the appearance - `None` for the plain
    /// default.
    pub(crate) fn css_class(&self) -> Option<&'static str> {
        match self {
            Self::Default => None,
            Self::Suggested => Some("suggested-action"),
            Self::Destructive => Some("destructive-action"),
        }
    }
}

glib::wrapper! {
    /// The `AdwAlertDialog` counterpart: a `body` message over a row of
    /// id-keyed response buttons. Add responses via `add_response`,
    /// style them with `set_response_appearance`, name the Enter
    /// default via `set_default_response` and the dismiss response via
    /// `set_close_response`.
    ///
    /// A response click records its id in `response` and emits
    /// `activated` - the close response and the chrome's `_Cancel`
    /// emit `cancelled` instead. `show-header` (default true) renders
    /// the `title` strip; off, a floating-board `Card`'s own title bar
    /// replaces it (`add_dialog_card` suppresses it automatically).
    ///
    /// Wrap in [`crate::SmearorDialog::with_child`] for a modal
    /// in-window alert or hand to a floating board's
    /// `add_dialog_card` for a non-modal alert card.
    pub struct SmearorAlertPicker(ObjectSubclass<imp::SmearorAlertPickerImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorAlertPicker {
    /// An empty alert - set `title`/`body` and add responses.
    pub fn new() -> Self {
        Object::new()
    }

    /// An alert with `title` and `body`.
    pub fn with_content(title: &str, body: &str) -> Self {
        Object::builder()
            .property(crate::property_name::TITLE.as_str(), title)
            .property(crate::property_name::BODY.as_str(), body)
            .build()
    }

    /// Appends a response button labelled `label` reporting `id` -
    /// rendered in call order.
    pub fn add_response(&self, id: &str, label: &str) {
        self.imp().add_response(id, label);
    }

    /// Styles `id`'s button (`Suggested`/`Destructive`).
    pub fn set_response_appearance(&self, id: &str, appearance: ResponseAppearance) {
        self.imp().set_response_appearance(id, appearance);
    }

    /// Declares `id` the Enter default.
    pub fn set_default_response(&self, id: Option<&str>) {
        self.imp().set_default_response(id);
    }

    /// Declares `id` the dismiss response - it emits `cancelled`.
    pub fn set_close_response(&self, id: Option<&str>) {
        self.imp().set_close_response(id);
    }

    /// Runs `f` when a response other than the close response fired.
    pub fn connect_activated(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::ACTIVATED, true, closure_local!(move |picker: Self| f(&picker)))
    }

    /// Runs `f` when the alert was dismissed (close response or
    /// `_Cancel`).
    pub fn connect_cancelled(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CANCELLED, true, closure_local!(move |picker: Self| f(&picker)))
    }
}

impl Default for SmearorAlertPicker {
    fn default() -> Self {
        Self::new()
    }
}
