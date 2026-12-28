use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Box;
use gtk4::Button;
use gtk4::Entry;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::glib::GString;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;
use std::sync::LazyLock;

/// Implementation details of [`SmearorTextPicker`].
///
/// A single-line text input: an `Entry` plus the shared `_Cancel`/
/// accept chrome (`show-header`, default) or a footer action row for
/// hosts supplying their own title bar - a floating-board card, say.
/// `text` mirrors the entry live; `activated` fires on accept or the
/// entry's `activate` (Enter), `cancelled` on `_Cancel`. While
/// `requires-text` is on (default) an empty entry keeps accept
/// insensitive.
#[derive(Properties)]
#[properties(wrapper_type = crate::text_picker::SmearorTextPicker)]
pub struct SmearorTextPickerImpl {
    /// The chrome title; falls back to the localized default.
    #[property(get, set = Self::set_title, nullable)]
    title: RefCell<Option<GString>>,

    /// The entered text; mirrors the entry.
    #[property(get = Self::text, set = Self::set_text)]
    text: RefCell<GString>,

    /// The entry's placeholder text.
    #[property(get, set = Self::set_placeholder_text, nullable)]
    placeholder_text: RefCell<Option<GString>>,

    /// Label of the accept button; defaults to the localized
    /// `_Select`.
    #[property(get, set = Self::set_accept_label, nullable)]
    accept_label: RefCell<Option<GString>>,

    /// Whether a non-empty text is required before accept applies
    /// (default true).
    #[property(get, set = Self::set_requires_text)]
    requires_text: Cell<bool>,

    /// Whether the picker carries the `DialogHeader` (true, default)
    /// or the footer action row (false).
    #[property(get, set = Self::set_show_header)]
    show_header: Cell<bool>,

    /// The single-line input.
    entry: Entry,
    /// The `DialogHeader` strip while `show-header` is on.
    header: RefCell<Option<DialogHeader>>,
    /// The footer action row while `show-header` is off.
    footer: RefCell<Option<Box>>,
    /// Recursion guard between the `text` property and the entry's
    /// `changed` notification.
    syncing: Cell<bool>,
}

impl Default for SmearorTextPickerImpl {
    fn default() -> Self {
        let entry = Entry::new();
        entry.set_margin_top(18);
        entry.set_margin_bottom(12);
        entry.set_margin_start(18);
        entry.set_margin_end(18);
        Self {
            title: RefCell::new(None),
            text: RefCell::new(GString::new()),
            placeholder_text: RefCell::new(None),
            accept_label: RefCell::new(None),
            requires_text: Cell::new(true),
            show_header: Cell::new(true),
            entry,
            header: RefCell::new(None),
            footer: RefCell::new(None),
            syncing: Cell::new(false),
        }
    }
}

impl SmearorTextPickerImpl {
    fn text(&self) -> GString {
        self.text.borrow().clone()
    }

    fn set_text(&self, text: GString) {
        if self.syncing.replace(true) {
            return;
        }
        *self.text.borrow_mut() = text.clone();
        self.entry.set_text(&text);
        self.syncing.set(false);
        self.refresh_accept_sensitivity();
    }

    fn set_title(&self, title: Option<GString>) {
        *self.title.borrow_mut() = title;
        self.rebuild_chrome();
    }

    fn set_placeholder_text(&self, placeholder_text: Option<GString>) {
        *self.placeholder_text.borrow_mut() = placeholder_text.clone();
        self.entry.set_placeholder_text(placeholder_text.as_deref());
    }

    fn set_accept_label(&self, accept_label: Option<GString>) {
        *self.accept_label.borrow_mut() = accept_label;
        self.rebuild_chrome();
    }

    fn set_requires_text(&self, requires_text: bool) {
        self.requires_text.set(requires_text);
        self.refresh_accept_sensitivity();
    }

    fn set_show_header(&self, show_header: bool) {
        self.show_header.set(show_header);
        self.rebuild_chrome();
    }

    /// Whether the entry's content currently permits a confirm.
    fn acceptable(&self) -> bool {
        !self.requires_text.get() || !self.entry.text().is_empty()
    }

    /// Accept sensitivity follows `requires-text` and the entry's
    /// content.
    fn refresh_accept_sensitivity(&self) {
        let sensitive = self.acceptable();
        if let Some(header) = self.header.borrow().as_ref()
            && let Some(accept) = header.accept.as_ref()
        {
            accept.set_sensitive(sensitive);
        }
        if let Some(footer) = self.footer.borrow().as_ref()
            && let Some(accept) = footer.last_child().and_downcast::<Button>()
        {
            accept.set_sensitive(sensitive);
        }
    }

    /// A confirmed input - from accept or the entry's `activate`.
    fn respond(&self) {
        if self.acceptable() {
            self.obj().emit_by_name::<()>(crate::signal_name::ACTIVATED, &[]);
        }
    }

    /// Swaps the action chrome: `DialogHeader` inserted before the
    /// entry vs. a footer row appended after it. Runs during
    /// `constructed` and whenever `show-header`/`title`/
    /// `accept-label` change.
    fn rebuild_chrome(&self) {
        let picker = self.obj();
        if let Some(header) = self.header.borrow_mut().take() {
            picker.remove(&header.widget);
        }
        if let Some(footer) = self.footer.borrow_mut().take() {
            picker.remove(&footer);
        }
        let title = self.title.borrow().clone().unwrap_or_else(|| fl!(l10n(), Labels::TextDialogTitle).into());
        let accept_label = self.accept_label.borrow().clone().unwrap_or_else(|| fl!(l10n(), Labels::DialogSelect).into());
        let (cancel, accept) = if self.show_header.get() {
            let header = DialogHeader::new(&title, Some(&accept_label));
            header
                .widget
                .insert_before(picker.upcast_ref::<Widget>(), Some(self.entry.upcast_ref::<Widget>()));
            let bar = (header.cancel.clone(), header.accept.clone());
            *self.header.borrow_mut() = Some(header);
            bar
        } else {
            let footer = Box::new(Orientation::Horizontal, 6);
            footer.set_halign(gtk4::Align::End);
            footer.set_margin_bottom(12);
            footer.set_margin_end(12);
            let cancel = Button::with_mnemonic(&fl!(l10n(), Labels::DialogCancel));
            let select = Button::with_mnemonic(&accept_label);
            select.add_css_class("suggested-action");
            footer.append(&cancel);
            footer.append(&select);
            picker.append(&footer);
            let bar = (cancel, Some(select));
            *self.footer.borrow_mut() = Some(footer);
            bar
        };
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
                    picker.imp().respond();
                }
            });
        }
        self.refresh_accept_sensitivity();
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorTextPickerImpl {
    const NAME: &'static str = "SmearorTextPicker";
    type Type = crate::text_picker::SmearorTextPicker;
    type ParentType = Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-text-picker");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorTextPickerImpl {
    fn signals() -> &'static [Signal] {
        static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| {
            vec![
                Signal::builder(crate::signal_name::ACTIVATED).build(),
                Signal::builder(crate::signal_name::CANCELLED).build(),
            ]
        });
        SIGNALS.as_ref()
    }

    fn constructed(&self) {
        self.parent_constructed();
        let picker = self.obj();
        picker.set_orientation(Orientation::Vertical);
        picker.set_spacing(0);
        picker.append(&self.entry);
        self.rebuild_chrome();
        // Mirror edits onto `text`, Enter confirms.
        let weak = picker.downgrade();
        self.entry.connect_changed(move |entry| {
            if let Some(picker) = weak.upgrade() {
                let imp = picker.imp();
                if imp.syncing.replace(true) {
                    return;
                }
                *imp.text.borrow_mut() = entry.text();
                imp.syncing.set(false);
                picker.notify(crate::property_name::TEXT.as_str());
                imp.refresh_accept_sensitivity();
            }
        });
        let weak = picker.downgrade();
        self.entry.connect_activate(move |_| {
            if let Some(picker) = weak.upgrade() {
                picker.imp().respond();
            }
        });
        // Focus lands in the entry.
        let entry = self.entry.clone();
        picker.connect_map(move |_| {
            entry.grab_focus();
        });
    }
}

impl WidgetImpl for SmearorTextPickerImpl {}

impl BoxImpl for SmearorTextPickerImpl {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text_picker::SmearorTextPicker;
    use std::rc::Rc;

    /// An empty entry keeps `activated` silent while `requires-text`
    /// is on; entering text confirms it.
    #[test]
    fn requires_text_gates_activated() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorTextPicker::with_content("Save as", "");
        picker.set_show_header(false);
        let fired = Rc::new(Cell::new(false));
        let flag = fired.clone();
        picker.connect_activated(move |picker| {
            flag.set(true);
            assert_eq!(picker.text().as_str(), "fauna");
        });
        let footer = picker.last_child().and_downcast::<Box>().expect("footer missing");
        let accept = footer.last_child().and_downcast::<Button>().expect("accept missing");
        assert!(!accept.is_sensitive(), "accept should start insensitive");
        accept.emit_by_name::<()>("clicked", &[]);
        assert!(!fired.get(), "empty text must not emit activated");
        picker.set_text("fauna");
        accept.emit_by_name::<()>("clicked", &[]);
        assert!(fired.get(), "entered text should emit activated");
    }
}
