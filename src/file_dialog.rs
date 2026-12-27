use crate::l10n::l10n;
use crate::labels::Labels;
use futures_channel::oneshot::Sender;
use futures_channel::oneshot::channel;
use glib::Error;
use glib::Object;
use glib::object::Cast;
use glib::subclass::types::ObjectSubclassIsExt;
use gtk4::DialogError;
use gtk4::FileChooserAction;
use gtk4::Widget;
use gtk4::gio::Cancellable;
use gtk4::gio::File;
use gtk4::gio::ListModel;
use gtk4::gio::ListStore;
use gtk4::prelude::IsA;
use smearor_commons_i18n::fl;
use std::pin::Pin;

mod imp {
    pub use crate::imp::file_dialog::SmearorFileDialogImpl;
}

glib::wrapper! {
    /// `Gtk.FileDialog` drop-in replacement: presents a
    /// `GtkFileChooserWidget` inside a [`crate::SmearorDialog`] on the
    /// `SmearorOverlay` ancestor of the given parent widget - the
    /// chooser stays inside the window tree and follows ancestor
    /// transformations instead of opening a separate toplevel (or the
    /// portal dialog `GtkFileDialog` may hand off to). Falls back to
    /// the native `GtkFileDialog` when no overlay host exists.
    ///
    /// Async result contract matches `GtkFileDialog`: `Ok` on accept,
    /// `Err(DialogError::Dismissed)` on cancel/backdrop/Escape.
    pub struct SmearorFileDialog(ObjectSubclass<imp::SmearorFileDialogImpl>);
}

impl SmearorFileDialog {
    /// A file dialog object.
    pub fn new() -> Self {
        Object::new()
    }

    /// Presents an open-file chooser; the callback receives the
    /// selected file or a `Dismissed` error.
    pub fn open<P>(&self, parent: Option<&impl IsA<Widget>>, cancellable: Option<&impl IsA<Cancellable>>, callback: P)
    where
        P: FnOnce(Result<File, Error>) + 'static,
    {
        self.choose_files(parent, FileChooserAction::Open, false, cancellable, single_file, callback);
    }

    /// Future variant of [`SmearorFileDialog::open`].
    pub fn open_future(&self, parent: Option<&impl IsA<Widget>>) -> Pin<Box<dyn Future<Output = Result<File, Error>>>> {
        boxed_future(|sender| {
            self.open(parent, None::<&Cancellable>, move |result| {
                let _ = sender.send(result);
            });
        })
    }

    /// Presents an open-files chooser allowing multiple selection.
    pub fn open_multiple<P>(&self, parent: Option<&impl IsA<Widget>>, cancellable: Option<&impl IsA<Cancellable>>, callback: P)
    where
        P: FnOnce(Result<ListModel, Error>) + 'static,
    {
        self.choose_files(parent, FileChooserAction::Open, true, cancellable, all_files, callback);
    }

    /// Future variant of [`SmearorFileDialog::open_multiple`].
    pub fn open_multiple_future(&self, parent: Option<&impl IsA<Widget>>) -> Pin<Box<dyn Future<Output = Result<ListModel, Error>>>> {
        boxed_future(|sender| {
            self.open_multiple(parent, None::<&Cancellable>, move |result| {
                let _ = sender.send(result);
            });
        })
    }

    /// Presents a save-file chooser; resolves to the target file
    /// (selected or `current-folder/typed-name`).
    pub fn save<P>(&self, parent: Option<&impl IsA<Widget>>, cancellable: Option<&impl IsA<Cancellable>>, callback: P)
    where
        P: FnOnce(Result<File, Error>) + 'static,
    {
        self.choose_files(parent, FileChooserAction::Save, false, cancellable, single_file, callback);
    }

    /// Future variant of [`SmearorFileDialog::save`].
    pub fn save_future(&self, parent: Option<&impl IsA<Widget>>) -> Pin<Box<dyn Future<Output = Result<File, Error>>>> {
        boxed_future(|sender| {
            self.save(parent, None::<&Cancellable>, move |result| {
                let _ = sender.send(result);
            });
        })
    }

    /// Presents a select-folder chooser.
    pub fn select_folder<P>(&self, parent: Option<&impl IsA<Widget>>, cancellable: Option<&impl IsA<Cancellable>>, callback: P)
    where
        P: FnOnce(Result<File, Error>) + 'static,
    {
        self.choose_files(parent, FileChooserAction::SelectFolder, false, cancellable, single_file, callback);
    }

    /// Future variant of [`SmearorFileDialog::select_folder`].
    pub fn select_folder_future(&self, parent: Option<&impl IsA<Widget>>) -> Pin<Box<dyn Future<Output = Result<File, Error>>>> {
        boxed_future(|sender| {
            self.select_folder(parent, None::<&Cancellable>, move |result| {
                let _ = sender.send(result);
            });
        })
    }

    /// Presents a select-folders chooser allowing multiple selection.
    pub fn select_multiple_folders<P>(&self, parent: Option<&impl IsA<Widget>>, cancellable: Option<&impl IsA<Cancellable>>, callback: P)
    where
        P: FnOnce(Result<ListModel, Error>) + 'static,
    {
        self.choose_files(parent, FileChooserAction::SelectFolder, true, cancellable, all_files, callback);
    }

    /// Future variant of [`SmearorFileDialog::select_multiple_folders`].
    pub fn select_multiple_folders_future(&self, parent: Option<&impl IsA<Widget>>) -> Pin<Box<dyn Future<Output = Result<ListModel, Error>>>> {
        boxed_future(|sender| {
            self.select_multiple_folders(parent, None::<&Cancellable>, move |result| {
                let _ = sender.send(result);
            });
        })
    }

    /// The `GtkFileDialog`-shaped call every public entry point shares:
    /// presentation parameters plus the `Result<Vec<File>, _>` →
    /// `Result<T, _>` projection the callback signature wants.
    fn choose_files<T: 'static, P>(
        &self,
        parent: Option<&impl IsA<Widget>>,
        action: FileChooserAction,
        select_multiple: bool,
        cancellable: Option<&impl IsA<Cancellable>>,
        wrap: fn(Vec<File>) -> Result<T, Error>,
        callback: P,
    ) where
        P: FnOnce(Result<T, Error>) + 'static,
    {
        self.imp()
            .choose(parent.map(|w| w.as_ref()), action, select_multiple, cancellable.map(|c| c.as_ref()), move |result| {
                callback(result.and_then(wrap))
            });
    }
}

impl Default for SmearorFileDialog {
    fn default() -> Self {
        Self::new()
    }
}

/// The `*_future` plumbing every future entry point shares: a oneshot
/// channel wired into the callback-shaped method; a dropped sender
/// (dialog gone before any signal) resolves to `Dismissed`.
fn boxed_future<T: 'static, P>(register: P) -> Pin<Box<dyn Future<Output = Result<T, Error>>>>
where
    P: FnOnce(Sender<Result<T, Error>>),
{
    let (sender, receiver) = channel();
    register(sender);
    Box::pin(async move { receiver.await.unwrap_or_else(|_| Err(dismissed())) })
}

fn single_file(mut files: Vec<File>) -> Result<File, Error> {
    files.pop().ok_or_else(|| Error::new(DialogError::Failed, "no file selected"))
}

fn all_files(files: Vec<File>) -> Result<ListModel, Error> {
    let store = ListStore::new::<File>();
    store.extend_from_slice(&files);
    Ok(store.upcast())
}

fn dismissed() -> Error {
    Error::new(DialogError::Dismissed, fl!(l10n(), Labels::DialogDismissed).as_str())
}
