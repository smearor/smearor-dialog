use crate::dialog::SmearorDialog;
use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use crate::overlay::SmearorOverlay;
use glib::Error;
use glib::GString;
use glib::Properties;
use glib::closure_local;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::DialogError;
use gtk4::FileChooserAction;
#[allow(deprecated)]
use gtk4::FileChooserWidget;
use gtk4::FileFilter;
use gtk4::Orientation;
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
    fn default_title(&self, action: FileChooserAction, select_multiple: bool) -> String {
        let key = match action {
            FileChooserAction::Open if select_multiple => Labels::FileDialogTitleOpenMultiple,
            FileChooserAction::Open => Labels::FileDialogTitleOpen,
            FileChooserAction::Save => Labels::FileDialogTitleSave,
            _ => Labels::FileDialogTitleSelectFolders,
        };
        fl!(l10n(), key)
    }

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

        let title = self
            .title
            .borrow()
            .as_ref()
            .map(|t| t.to_string())
            .unwrap_or_else(|| self.default_title(action, select_multiple));
        let content = gtk4::Box::new(Orientation::Vertical, 0);
        // The chooser's built-in action button follows GTK's own label;
        // a custom accept-label gets an explicit header button that
        // activates the chooser (resolving the call).
        let header = DialogHeader::new(&title, self.accept_label.borrow().as_ref().map(|label| label.as_str()));
        content.append(&header.widget);

        let chooser = FileChooserWidget::new(action);
        chooser.set_select_multiple(select_multiple);
        if let Some(filters) = self.filters.borrow().as_ref() {
            for index in 0..filters.n_items() {
                if let Some(filter) = filters.item(index).and_downcast::<FileFilter>() {
                    chooser.add_filter(&filter);
                }
            }
        }
        if let Some(filter) = self.default_filter.borrow().as_ref() {
            chooser.set_filter(filter);
        }
        if let Some(folder) = self.initial_folder.borrow().as_ref() {
            let _ = chooser.set_current_folder(Some(folder));
        }
        if let Some(file) = self.initial_file.borrow().as_ref() {
            let _ = chooser.set_file(file);
        }
        if let Some(name) = self.initial_name.borrow().as_ref() {
            chooser.set_current_name(name.as_str());
        }
        content.append(&chooser);

        let dialog = SmearorDialog::with_child(&content);
        if let Some(accept) = header.accept {
            let chooser_weak = chooser.downgrade();
            accept.connect_clicked(move |_| {
                if let Some(chooser) = chooser_weak.upgrade() {
                    chooser.activate();
                }
            });
        }

        let callback = Rc::new(RefCell::new(Some(callback)));
        let dismissed = || Error::new(DialogError::Dismissed, fl!(l10n(), Labels::DialogDismissed).as_str());

        let weak = dialog.downgrade();
        header.cancel.connect_clicked(move |_| {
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

        let chooser_weak = chooser.downgrade();
        let cb = callback.clone();
        let dialog_weak = dialog.downgrade();
        chooser.connect_closure(
            "activate",
            false,
            closure_local!(move |_: FileChooserWidget| {
                let files = chooser_weak
                    .upgrade()
                    .map(|chooser| collect_files(&chooser, action, select_multiple))
                    .unwrap_or_default();
                if let Some(dialog) = dialog_weak.upgrade() {
                    dialog.close();
                }
                if let Some(callback) = cb.borrow_mut().take() {
                    callback(Ok(files));
                }
            }),
        );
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

/// Reads the selected file(s) off the embedded chooser; for save mode
/// a typed name resolves against the current folder.
#[allow(deprecated)]
fn collect_files(chooser: &FileChooserWidget, action: FileChooserAction, select_multiple: bool) -> Vec<File> {
    if select_multiple {
        return model_to_files(&chooser.files());
    }
    if let Some(file) = chooser.file() {
        return vec![file];
    }
    if action == FileChooserAction::Save
        && let (Some(folder), Some(name)) = (chooser.current_folder(), chooser.current_name())
        && !name.is_empty()
    {
        return vec![folder.child(&name)];
    }
    Vec::new()
}

fn model_to_files(model: &ListModel) -> Vec<File> {
    (0..model.n_items()).filter_map(|index| model.item(index).and_downcast::<File>()).collect()
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorFileDialogImpl {
    const NAME: &'static str = "SmearorFileDialog";
    type Type = crate::file_dialog::SmearorFileDialog;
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
