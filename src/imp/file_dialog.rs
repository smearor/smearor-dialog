use crate::dialog::SmearorDialog;
use crate::file_picker::SmearorFilePicker;
use crate::l10n::l10n;
use crate::labels::Labels;
use crate::overlay::SmearorOverlay;
use glib::Error;
use glib::GString;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::DialogError;
use gtk4::FileChooserAction;
use gtk4::FileFilter;
use gtk4::Widget;
use gtk4::Window;
use gtk4::gio::Cancellable;
use gtk4::gio::File;
use gtk4::gio::ListModel;
use gtk4::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;
use std::rc::Rc;

/// Implementation details of [`SmearorFileDialog`].
#[derive(Properties)]
#[properties(wrapper_type = crate::file_dialog::SmearorFileDialog)]
pub struct SmearorFileDialogImpl {
    /// Dialog title; falls back to the localized default title per
    /// action (`file-dialog-title-*`, see `i18n/`).
    #[property(get, set, nullable)]
    pub title: RefCell<Option<GString>>,

    /// Whether the dialog is presented modally (backdrop blocks the
    /// rest of the host overlay - the in-window equivalent of
    /// `GtkFileDialog:modal`).
    #[property(get, set)]
    pub modal: Cell<bool>,

    /// Label of an additional accept button in the header; without it
    /// the chooser's own action button (GTK's label per action)
    /// applies.
    #[property(get, set, nullable)]
    pub accept_label: RefCell<Option<GString>>,

    /// Pre-selected file for open/save.
    #[property(get, set, nullable)]
    pub initial_file: RefCell<Option<File>>,

    /// Folder the chooser starts in.
    #[property(get, set, nullable)]
    pub initial_folder: RefCell<Option<File>>,

    /// Pre-filled name for the save action.
    #[property(get, set, nullable)]
    pub initial_name: RefCell<Option<GString>>,

    /// Filters offered to the user.
    #[property(get, set, nullable)]
    pub filters: RefCell<Option<ListModel>>,

    /// The filter active on presentation.
    #[property(get, set, nullable)]
    pub default_filter: RefCell<Option<FileFilter>>,
}

impl Default for SmearorFileDialogImpl {
    fn default() -> Self {
        Self {
            title: RefCell::new(None),
            modal: Cell::new(true),
            accept_label: RefCell::new(None),
            initial_file: RefCell::new(None),
            initial_folder: RefCell::new(None),
            initial_name: RefCell::new(None),
            filters: RefCell::new(None),
            default_filter: RefCell::new(None),
        }
    }
}

impl SmearorFileDialogImpl {
    /// Resolves to `Ok(files)` on accept or `Err(Dismissed)` when the
    /// dialog closed any other way.
    ///
    /// When the parent sits inside a `SmearorOverlay` the chooser is a
    /// `GtkFileChooserWidget` (deprecated since GTK 4.10 but still the
    /// only reusable in-process file chooser GTK ships) inside a
    /// [`SmearorDialog`]; otherwise it falls back to the native
    /// `GtkFileDialog` toplevel.
    #[allow(deprecated)]
    pub fn choose<P>(&self, parent: Option<&Widget>, action: FileChooserAction, select_multiple: bool, cancellable: Option<&Cancellable>, callback: P)
    where
        P: FnOnce(Result<Vec<File>, Error>) + 'static,
    {
        let Some(parent) = parent else {
            self.present_native(None, action, select_multiple, cancellable, callback);
            return;
        };
        if SmearorOverlay::find(parent).is_none() {
            self.present_native(Some(parent), action, select_multiple, cancellable, callback);
            return;
        }

        let picker = SmearorFilePicker::new(action);
        picker.set_select_multiple(select_multiple);
        picker.set_title(self.title.borrow().clone());
        picker.set_accept_label(self.accept_label.borrow().clone());
        picker.set_initial_file(self.initial_file.borrow().as_ref());
        picker.set_initial_folder(self.initial_folder.borrow().as_ref());
        picker.set_initial_name(self.initial_name.borrow().clone());
        picker.set_filters(self.filters.borrow().as_ref());
        picker.set_default_filter(self.default_filter.borrow().as_ref());

        let dialog = SmearorDialog::with_child(&picker);

        let callback = Rc::new(RefCell::new(Some(callback)));
        let dismissed = || Error::new(DialogError::Dismissed, fl!(l10n(), Labels::DialogDismissed).as_str());

        let weak = dialog.downgrade();
        picker.connect_cancelled(move |_| {
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
        });
        if let Some(cancellable) = cancellable {
            let weak = dialog.downgrade();
            cancellable.connect_cancelled_local(move |_| {
                if let Some(dialog) = weak.upgrade() {
                    dialog.close();
                }
            });
        }

        let dialog_weak = dialog.downgrade();
        let cb = callback.clone();
        picker.connect_activated(move |picker| {
            let files = picker.files();
            // Take before `close` - `closed` resolves `Dismissed` only
            // when nothing took the callback first.
            let callback = cb.borrow_mut().take();
            if let Some(dialog) = dialog_weak.upgrade() {
                dialog.close();
            }
            if let Some(callback) = callback {
                callback(Ok(files));
            }
        });
        dialog.connect_closed(move |_| {
            if let Some(callback) = callback.borrow_mut().take() {
                callback(Err(dismissed()));
            }
        });

        dialog.present_within(parent);
    }

    /// Fallback: the real `GtkFileDialog` toplevel (used when `parent`
    /// is not inside a `SmearorOverlay` host).
    fn present_native<P>(&self, parent: Option<&Widget>, action: FileChooserAction, select_multiple: bool, cancellable: Option<&Cancellable>, callback: P)
    where
        P: FnOnce(Result<Vec<File>, Error>) + 'static,
    {
        let native = gtk4::FileDialog::new();
        native.set_modal(self.modal.get());
        if let Some(title) = self.title.borrow().as_ref() {
            native.set_title(title);
        }
        if let Some(label) = self.accept_label.borrow().as_ref() {
            native.set_accept_label(Some(label.as_str()));
        }
        if let Some(folder) = self.initial_folder.borrow().as_ref() {
            native.set_initial_folder(Some(folder));
        }
        if let Some(file) = self.initial_file.borrow().as_ref() {
            native.set_initial_file(Some(file));
        }
        if let Some(name) = self.initial_name.borrow().as_ref() {
            native.set_initial_name(Some(name.as_str()));
        }
        if let Some(filters) = self.filters.borrow().as_ref() {
            native.set_filters(Some(filters));
        }
        if let Some(filter) = self.default_filter.borrow().as_ref() {
            native.set_default_filter(Some(filter));
        }

        let window = parent.and_then(|widget| widget.root()).and_downcast::<Window>();
        match action {
            FileChooserAction::Open if select_multiple => {
                native.open_multiple(window.as_ref(), cancellable, move |result| {
                    callback(result.map(|model| model_to_files(&model)));
                });
            }
            FileChooserAction::Open => {
                native.open(window.as_ref(), cancellable, move |result| {
                    callback(result.map(|file| vec![file]));
                });
            }
            FileChooserAction::Save => {
                native.save(window.as_ref(), cancellable, move |result| {
                    callback(result.map(|file| vec![file]));
                });
            }
            _ if select_multiple => {
                native.select_multiple_folders(window.as_ref(), cancellable, move |result| {
                    callback(result.map(|model| model_to_files(&model)));
                });
            }
            _ => {
                native.select_folder(window.as_ref(), cancellable, move |result| {
                    callback(result.map(|file| vec![file]));
                });
            }
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorFileDialogImpl {
    const NAME: &'static str = "SmearorFileDialog";
    type Type = crate::file_dialog::SmearorFileDialog;
}

/// Collects a `ListModel` of `gio::File` into a `Vec` (the native
/// fallback's multi-selection results).
fn model_to_files(model: &ListModel) -> Vec<File> {
    (0..model.n_items()).filter_map(|index| model.item(index).and_downcast::<File>()).collect()
}

#[derived_properties]
impl ObjectImpl for SmearorFileDialogImpl {}

#[cfg(test)]
mod tests {
    use crate::file_dialog::SmearorFileDialog;
    use gtk4::Window;

    /// A missing overlay host must not panic; the native path runs
    /// (its async result never lands without a window, which is fine
    /// for this smoke test).
    #[test]
    fn choose_without_overlay_falls_back() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let dialog = SmearorFileDialog::new();
        let window = Window::new();
        drop(dialog.open_future(Some(&window)));
    }
}
