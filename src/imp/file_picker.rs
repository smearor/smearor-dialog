use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use glib::GString;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Align;
use gtk4::Box;
use gtk4::Button;
use gtk4::FileChooserAction;
#[allow(deprecated)]
use gtk4::FileChooserWidget;
use gtk4::FileFilter;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::Window;
use gtk4::gio::Cancellable;
use gtk4::gio::File;
use gtk4::gio::FileQueryInfoFlags;
use gtk4::gio::FileType;
use gtk4::gio::ListModel;
use gtk4::gio::SimpleAction;
use gtk4::gio::SimpleActionGroup;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;
use std::sync::LazyLock;

/// Implementation details of [`SmearorFilePicker`].
///
/// Two chrome layouts around the same `GtkFileChooserWidget`: the
/// [`DialogHeader`] title bar carrying `_Cancel` (plus an optional
/// custom accept button) - or a footer action row for hosts supplying
/// their own title bar - a floating-board card, say
/// (`show-header`, default true). On `activated` the chosen file(s)
/// are readable through `file()`/`files()`. `GtkFileChooserWidget` is
/// deprecated since GTK 4.10 but still the only reusable in-process
/// file chooser GTK ships.
#[derive(Properties)]
#[properties(wrapper_type = crate::file_picker::SmearorFilePicker)]
pub struct SmearorFilePickerImpl {
    /// The chooser action (open/save/select-folder); fixed at
    /// construction - the chooser widget cannot switch modes.
    #[property(get, construct_only, builder(FileChooserAction::Open))]
    action: Cell<FileChooserAction>,

    /// Whether multiple files can be selected (open/select-folder).
    #[property(get, set = Self::set_select_multiple)]
    select_multiple: Cell<bool>,

    /// Picker title; falls back to the localized default title per
    /// action (`file-dialog-title-*`, see `i18n/`).
    #[property(get, set = Self::set_title, nullable)]
    title: RefCell<Option<GString>>,

    /// Label of the chrome's accept button; defaults to the localized
    /// `_Select`. The chooser widget ships no accept button of its
    /// own, so the chrome always provides one.
    #[property(get, set = Self::set_accept_label, nullable)]
    accept_label: RefCell<Option<GString>>,

    /// Pre-selected file for open/save.
    #[property(get, set, nullable)]
    initial_file: RefCell<Option<File>>,

    /// Folder the chooser starts in.
    #[property(get, set, nullable)]
    initial_folder: RefCell<Option<File>>,

    /// Pre-filled name for the save action.
    #[property(get, set, nullable)]
    initial_name: RefCell<Option<GString>>,

    /// Filters offered to the user.
    #[property(get, set, nullable)]
    filters: RefCell<Option<ListModel>>,

    /// The filter active on presentation.
    #[property(get, set, nullable)]
    default_filter: RefCell<Option<FileFilter>>,

    /// Whether the picker carries the `DialogHeader` (true, default)
    /// or the footer action row (false).
    #[property(get, set = Self::set_show_header)]
    show_header: Cell<bool>,

    /// The embedded GTK chooser widget, built in `constructed` once
    /// the construct-only `action` is known.
    #[allow(deprecated)]
    chooser: RefCell<Option<FileChooserWidget>>,
    /// The `DialogHeader` strip while `show-header` is on.
    header: RefCell<Option<DialogHeader>>,
    /// The footer action row while `show-header` is off.
    footer: RefCell<Option<Box>>,
    /// The currently installed accept button - registered as the
    /// toplevel's default widget while presented so the chooser's
    /// `gtk_widget_activate_default` path (row activation) reaches it.
    accept: RefCell<Option<Button>>,
    /// The toplevel's default widget before presentation hijacked it.
    previous_default: RefCell<Option<Widget>>,
    /// The file(s) collected on the latest `activated` emission.
    selected: RefCell<Vec<File>>,
}

impl SmearorFilePickerImpl {
    /// The file(s) collected on the latest `activated` emission.
    pub fn selected(&self) -> Vec<File> {
        self.selected.borrow().clone()
    }
}

impl Default for SmearorFilePickerImpl {
    fn default() -> Self {
        Self {
            action: Cell::new(FileChooserAction::Open),
            select_multiple: Cell::new(false),
            title: RefCell::new(None),
            accept_label: RefCell::new(None),
            initial_file: RefCell::new(None),
            initial_folder: RefCell::new(None),
            initial_name: RefCell::new(None),
            filters: RefCell::new(None),
            default_filter: RefCell::new(None),
            show_header: Cell::new(true),
            chooser: RefCell::new(None),
            header: RefCell::new(None),
            footer: RefCell::new(None),
            accept: RefCell::new(None),
            previous_default: RefCell::new(None),
            selected: RefCell::new(Vec::new()),
        }
    }
}

impl SmearorFilePickerImpl {
    fn default_title(&self) -> String {
        let key = match self.action.get() {
            FileChooserAction::Open if self.select_multiple.get() => Labels::FileDialogTitleOpenMultiple,
            FileChooserAction::Open => Labels::FileDialogTitleOpen,
            FileChooserAction::Save => Labels::FileDialogTitleSave,
            _ => Labels::FileDialogTitleSelectFolders,
        };
        fl!(l10n(), key)
    }

    /// The chrome title: the `title` property or the localized
    /// default per action.
    fn resolved_title(&self) -> String {
        self.title
            .borrow()
            .as_ref()
            .map(|title| title.to_string())
            .unwrap_or_else(|| self.default_title())
    }

    #[allow(deprecated)]
    fn set_select_multiple(&self, select_multiple: bool) {
        self.select_multiple.set(select_multiple);
        if let Some(chooser) = self.chooser.borrow().as_ref() {
            chooser.set_select_multiple(select_multiple);
        }
        // The default title depends on it (`*-open` vs `*-open-multiple`).
        self.rebuild_chrome();
    }

    fn set_title(&self, title: Option<GString>) {
        *self.title.borrow_mut() = title;
        self.rebuild_chrome();
    }

    fn set_accept_label(&self, accept_label: Option<GString>) {
        *self.accept_label.borrow_mut() = accept_label;
        self.rebuild_chrome();
    }

    fn set_show_header(&self, show_header: bool) {
        self.show_header.set(show_header);
        self.rebuild_chrome();
    }

    /// Confirms the current selection: collects the chooser's file(s)
    /// and emits `activated`. Called from the `response.activate`
    /// action (GTK's internal confirm paths) and from the accept
    /// chrome.
    #[allow(deprecated)]
    fn respond(&self) {
        let Some(chooser) = self.chooser.borrow().clone() else {
            return;
        };
        *self.selected.borrow_mut() = collect_files(&chooser, self.action.get(), self.select_multiple.get());
        self.obj().emit_by_name::<()>(crate::signal_name::ACTIVATED, &[]);
    }

    /// The accept chrome's response: with a single folder selected in
    /// open mode it navigates into the folder instead of confirming -
    /// the minimal viable part of the native dialog's `should_respond`.
    #[allow(deprecated)]
    fn accept(&self) {
        let Some(chooser) = self.chooser.borrow().clone() else {
            return;
        };
        let folder = chooser
            .file()
            .is_some_and(|file| file.query_file_type(FileQueryInfoFlags::NONE, Cancellable::NONE) == FileType::Directory);
        if self.action.get() == FileChooserAction::Open && !self.select_multiple.get() && folder {
            let _ = chooser.set_current_folder(chooser.file().as_ref());
            return;
        }
        self.respond();
    }

    /// Registers the accept button as the toplevel's default widget so
    /// the chooser's `gtk_widget_activate_default` (double click and
    /// Enter on a file row) lands on it. `GtkFileChooserDialog` does
    /// the same for its response buttons.
    fn update_default_widget(&self) {
        let Some(window) = self.obj().root().and_downcast::<Window>() else {
            return;
        };
        if let Some(accept) = self.accept.borrow().as_ref() {
            *self.previous_default.borrow_mut() = window.default_widget();
            window.set_default_widget(Some(accept));
        }
    }

    /// Gives the toplevel's previous default widget back once the
    /// picker leaves the window.
    fn restore_default_widget(&self) {
        let Some(window) = self.obj().root().and_downcast::<Window>() else {
            return;
        };
        let previous = self.previous_default.borrow_mut().take();
        if let Some(accept) = self.accept.borrow().as_ref()
            && window.default_widget().as_ref() == Some(accept.upcast_ref())
        {
            window.set_default_widget(previous.as_ref());
        }
    }

    /// Swaps the action chrome: `DialogHeader` inserted before the
    /// chooser vs. a footer row appended after it. Runs during
    /// `constructed` and whenever `show-header`/`accept-label` flip.
    #[allow(deprecated)]
    fn rebuild_chrome(&self) {
        let picker = self.obj();
        let Some(chooser) = self.chooser.borrow().clone() else {
            return;
        };
        if picker.is_mapped() {
            self.restore_default_widget();
        }
        if let Some(header) = self.header.borrow_mut().take() {
            picker.remove(&header.widget);
        }
        if let Some(footer) = self.footer.borrow_mut().take() {
            picker.remove(&footer);
        }
        // `GtkFileChooserWidget` ships no accept button of its own -
        // without one there is no way to confirm at all, so the
        // localized `_Select` applies unless `accept-label` overrides.
        let accept_label = self.accept_label.borrow().clone().unwrap_or_else(|| fl!(l10n(), Labels::DialogSelect).into());
        let (cancel, accept) = if self.show_header.get() {
            let header = DialogHeader::new(&self.resolved_title(), Some(&accept_label));
            header.widget.insert_before(picker.upcast_ref::<Widget>(), Some(chooser.upcast_ref::<Widget>()));
            let bar = (header.cancel.clone(), header.accept.clone());
            *self.header.borrow_mut() = Some(header);
            bar
        } else {
            let footer = Box::new(Orientation::Horizontal, 6);
            footer.set_halign(Align::End);
            footer.set_margin_top(6);
            let cancel = Button::with_mnemonic(&fl!(l10n(), Labels::DialogCancel));
            let accept = Button::with_mnemonic(&accept_label);
            accept.add_css_class("suggested-action");
            footer.append(&cancel);
            footer.append(&accept);
            picker.append(&footer);
            let bar = (cancel, Some(accept));
            *self.footer.borrow_mut() = Some(footer);
            bar
        };
        *self.accept.borrow_mut() = accept.clone();
        let weak = picker.downgrade();
        cancel.connect_clicked(move |_| {
            if let Some(picker) = weak.upgrade() {
                picker.emit_by_name::<()>(crate::signal_name::CANCELLED, &[]);
            }
        });
        if let Some(accept) = accept {
            let weak = picker.downgrade();
            accept.connect_clicked(move |_| {
                if let Some(picker) = weak.upgrade() {
                    picker.imp().accept();
                }
            });
        }
        if picker.is_mapped() {
            self.update_default_widget();
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorFilePickerImpl {
    const NAME: &'static str = "SmearorFilePicker";
    type Type = crate::file_picker::SmearorFilePicker;
    type ParentType = Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-file-picker");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorFilePickerImpl {
    fn signals() -> &'static [Signal] {
        static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| {
            vec![
                Signal::builder(crate::signal_name::ACTIVATED).build(),
                Signal::builder(crate::signal_name::CANCELLED).build(),
            ]
        });
        SIGNALS.as_ref()
    }

    #[allow(deprecated)]
    fn constructed(&self) {
        self.parent_constructed();
        let picker = self.obj();
        picker.set_orientation(Orientation::Vertical);
        picker.set_spacing(0);
        let chooser = FileChooserWidget::new(self.action.get());
        chooser.set_select_multiple(self.select_multiple.get());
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
        chooser.set_vexpand(true);
        picker.append(&chooser);
        *self.chooser.borrow_mut() = Some(chooser.clone());
        self.rebuild_chrome();
        // GTK's internal confirm paths (save/location entry activation)
        // request a response through the `response.activate` action,
        // which propagates up to ancestors - `GtkFileChooserDialog`
        // installs it the same way. Row activation in the file list
        // reaches the accept button via the window's default widget
        // instead (see `update_default_widget`).
        let actions = SimpleActionGroup::new();
        let activate = SimpleAction::new("activate", None);
        let weak = picker.downgrade();
        activate.connect_activate(move |_, _| {
            if let Some(picker) = weak.upgrade() {
                picker.imp().respond();
            }
        });
        actions.add_action(&activate);
        picker.insert_action_group("response", Some(&actions));
        picker.connect_map(|picker| picker.imp().update_default_widget());
        picker.connect_unmap(|picker| picker.imp().restore_default_widget());
    }
}

impl WidgetImpl for SmearorFilePickerImpl {}

impl BoxImpl for SmearorFilePickerImpl {}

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
    let name = chooser.current_name().map(|name| name.to_string()).unwrap_or_default();
    if action == FileChooserAction::Save
        && let Some(folder) = chooser.current_folder()
        && !name.is_empty()
    {
        return vec![folder.child(&name)];
    }
    Vec::new()
}

fn model_to_files(model: &ListModel) -> Vec<File> {
    (0..model.n_items()).filter_map(|index| model.item(index).and_downcast::<File>()).collect()
}
