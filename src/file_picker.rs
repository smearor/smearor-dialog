use glib::Object;
use glib::SignalHandlerId;
use glib::closure_local;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::FileChooserAction;
use gtk4::Orientable;
use gtk4::Widget;
use gtk4::gio::File;

mod imp {
    pub use crate::imp::file_picker::SmearorFilePickerImpl;
}

glib::wrapper! {
    /// The reusable file-picking content [`crate::SmearorFileDialog`]
    /// wraps in a [`crate::SmearorDialog`]: a `GtkFileChooserWidget`
    /// plus a title bar with `_Cancel` (and an optional custom accept
    /// button - without `accept-label` the chooser's own action
    /// button, labelled per action by GTK, applies).
    ///
    /// `show-header` (default true) renders the picker title bar;
    /// with `show-header` off the actions drop into a footer row - for
    /// hosts supplying their own title bar, e.g. a floating-board
    /// `Card` embedding the picker as its content.
    ///
    /// `activated` fires on a confirmed selection; `cancelled` on
    /// `_Cancel` - the host decides what to close. The chosen file(s)
    /// are readable via `file()`/`files()` from `activated` handlers
    /// on.
    pub struct SmearorFilePicker(ObjectSubclass<imp::SmearorFilePickerImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorFilePicker {
    /// A picker for `action` (`FileChooserAction::Open`/`Save`/
    /// `SelectFolder`).
    pub fn new(action: FileChooserAction) -> Self {
        Object::builder().property(crate::property_name::ACTION.as_str(), action).build()
    }

    /// The chosen file - `files().first()`.
    pub fn file(&self) -> Option<File> {
        self.files().into_iter().next()
    }

    /// The files chosen on the latest `activated` emission.
    pub fn files(&self) -> Vec<File> {
        self.imp().selected()
    }

    /// The folder the chooser currently browses - `None` in
    /// folder-less views (recent/search). Hosts read this when a
    /// picker card closes to remember the browsed directory (there
    /// is no `notify` on browse, so poll on demand).
    pub fn current_folder(&self) -> Option<File> {
        self.imp().current_folder()
    }

    /// Runs `f` when the user confirms a selection.
    pub fn connect_activated(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::ACTIVATED, true, closure_local!(move |picker: Self| f(&picker)))
    }

    /// Runs `f` when the user cancels (`_Cancel`).
    pub fn connect_cancelled(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CANCELLED, true, closure_local!(move |picker: Self| f(&picker)))
    }
}
