use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Align;
use gtk4::Box;
use gtk4::Button;
#[allow(deprecated)]
use gtk4::ColorChooserWidget;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::gdk::RGBA;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;
use std::sync::LazyLock;

/// Implementation details of [`SmearorColorPicker`].
///
/// Two chrome layouts around the same `GtkColorChooserWidget`: the
/// [`DialogHeader`] title bar carrying the `_Cancel`/`_Select` actions
/// (`show-header`, default) or a footer action row for hosts supplying
/// their own title bar - a floating-board card, say. `rgba` mirrors the
/// chooser's live selection so hosts can preview while the user picks.
/// `GtkColorChooserWidget` is deprecated since GTK 4.10 but still the
/// only reusable in-process chooser widget GTK ships.
#[derive(Properties)]
#[properties(wrapper_type = crate::color_picker::SmearorColorPicker)]
pub struct SmearorColorPickerImpl {
    /// The picked color; mirrors the chooser's selection.
    #[property(get = Self::rgba, set = Self::set_rgba)]
    pub rgba: RefCell<RGBA>,
    /// Whether the picker carries the `DialogHeader` (true, default)
    /// or the footer action row (false).
    #[property(get, set = Self::set_show_header)]
    show_header: Cell<bool>,

    /// The embedded GTK chooser widget.
    #[allow(deprecated)]
    chooser: ColorChooserWidget,
    /// The `DialogHeader` strip while `show-header` is on.
    header: RefCell<Option<DialogHeader>>,
    /// The footer action row while `show-header` is off.
    footer: RefCell<Option<Box>>,
    /// Recursion guard between the `rgba` property and the chooser's
    /// `rgba` notification.
    syncing: Cell<bool>,
}

#[allow(deprecated)]
impl Default for SmearorColorPickerImpl {
    fn default() -> Self {
        Self {
            rgba: RefCell::new(RGBA::new(0.0, 0.0, 0.0, 1.0)),
            show_header: Cell::new(true),
            chooser: ColorChooserWidget::new(),
            header: RefCell::new(None),
            footer: RefCell::new(None),
            syncing: Cell::new(false),
        }
    }
}

impl SmearorColorPickerImpl {
    fn rgba(&self) -> RGBA {
        *self.rgba.borrow()
    }

    #[allow(deprecated)]
    fn set_rgba(&self, rgba: RGBA) {
        if self.syncing.replace(true) {
            return;
        }
        *self.rgba.borrow_mut() = rgba;
        self.chooser.set_rgba(&rgba);
        self.syncing.set(false);
    }

    fn set_show_header(&self, show_header: bool) {
        self.show_header.set(show_header);
        self.rebuild_chrome();
    }

    /// Swaps the action chrome: `DialogHeader` inserted before the
    /// chooser vs. a footer row appended after it. Runs during
    /// `constructed` and whenever `show-header` flips.
    fn rebuild_chrome(&self) {
        let picker = self.obj();
        if let Some(header) = self.header.borrow_mut().take() {
            picker.remove(&header.widget);
        }
        if let Some(footer) = self.footer.borrow_mut().take() {
            picker.remove(&footer);
        }
        let (cancel, accept) = if self.show_header.get() {
            let header = DialogHeader::new(&fl!(l10n(), Labels::ColorDialogTitle), Some(&fl!(l10n(), Labels::DialogSelect)));
            header
                .widget
                .insert_before(picker.upcast_ref::<Widget>(), Some(self.chooser.upcast_ref::<Widget>()));
            let bar = (header.cancel.clone(), header.accept.clone());
            *self.header.borrow_mut() = Some(header);
            bar
        } else {
            let footer = Box::new(Orientation::Horizontal, 6);
            footer.set_halign(Align::End);
            footer.set_margin_top(6);
            let cancel = Button::with_mnemonic(&fl!(l10n(), Labels::DialogCancel));
            let select = Button::with_mnemonic(&fl!(l10n(), Labels::DialogSelect));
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
        if let Some(select) = accept {
            let weak = picker.downgrade();
            select.connect_clicked(move |_| {
                if let Some(picker) = weak.upgrade() {
                    picker.emit_by_name::<()>(crate::signal_name::ACTIVATED, &[]);
                }
            });
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorColorPickerImpl {
    const NAME: &'static str = "SmearorColorPicker";
    type Type = crate::color_picker::SmearorColorPicker;
    type ParentType = Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-color-picker");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorColorPickerImpl {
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
        self.chooser.set_rgba(&self.rgba());
        self.chooser.set_vexpand(true);
        picker.append(&self.chooser);
        self.rebuild_chrome();
        // Mirror the live selection onto the `rgba` property so hosts
        // can preview while the user picks.
        let weak = picker.downgrade();
        self.chooser.connect_rgba_notify(move |chooser| {
            if let Some(picker) = weak.upgrade() {
                picker.set_rgba(chooser.rgba());
            }
        });
    }
}

impl WidgetImpl for SmearorColorPickerImpl {}

impl BoxImpl for SmearorColorPickerImpl {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color_picker::SmearorColorPicker;

    /// `_Select` in the footer layout emits `activated`.
    #[test]
    fn footer_select_emits_activated() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorColorPicker::new(&RGBA::new(1.0, 0.0, 0.0, 1.0));
        picker.set_show_header(false);
        let fired = std::rc::Rc::new(Cell::new(false));
        let flag = fired.clone();
        picker.connect_activated(move |_| flag.set(true));
        let footer = picker.last_child().and_downcast::<Box>().expect("footer missing");
        footer
            .last_child()
            .and_downcast::<Button>()
            .expect("select missing")
            .emit_by_name::<()>("clicked", &[]);
        assert!(fired.get(), "activated not emitted");
    }

    /// `_Cancel` in the footer layout emits `cancelled`.
    #[test]
    fn footer_cancel_emits_cancelled() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorColorPicker::new(&RGBA::new(1.0, 0.0, 0.0, 1.0));
        picker.set_show_header(false);
        let fired = std::rc::Rc::new(Cell::new(false));
        let flag = fired.clone();
        picker.connect_cancelled(move |_| flag.set(true));
        let footer = picker.last_child().and_downcast::<Box>().expect("footer missing");
        footer
            .first_child()
            .and_downcast::<Button>()
            .expect("cancel missing")
            .emit_by_name::<()>("clicked", &[]);
        assert!(fired.get(), "cancelled not emitted");
    }
}
