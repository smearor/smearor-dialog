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
#[allow(deprecated)]
use gtk4::FontChooserLevel;
#[allow(deprecated)]
use gtk4::FontChooserWidget;
use gtk4::FontLevel;
use gtk4::ListView;
use gtk4::Orientation;
use gtk4::ScrolledWindow;
use gtk4::Widget;
use gtk4::pango::FontDescription;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;
use std::sync::LazyLock;

/// Minimum height the chooser's family list requests.
///
/// The list's `GtkScrolledWindow` reports almost no natural height,
/// so a picker laid out at natural size (a dialog card, say)
/// collapses it to a single row. Pinning a floor gives roughly six
/// visible families without preventing further expansion.
const FAMILY_LIST_MIN_HEIGHT: i32 = 180;

/// Implementation details of [`SmearorFontPicker`].
///
/// Two chrome layouts around the same `GtkFontChooserWidget`: the
/// [`DialogHeader`] title bar carrying the `_Cancel`/`_Select` actions
/// (`show-header`, default) or a footer action row for hosts supplying
/// their own title bar - a floating-board card, say. `font-desc`
/// mirrors the chooser's live selection so hosts can preview while the
/// user picks. `GtkFontChooserWidget` is deprecated since GTK 4.10 but
/// still the only reusable in-process chooser widget GTK ships.
#[derive(Properties)]
#[properties(wrapper_type = crate::font_picker::SmearorFontPicker)]
pub struct SmearorFontPickerImpl {
    /// The picked font; mirrors the chooser's selection.
    #[property(get = Self::font_desc, set = Self::set_font_desc)]
    pub font_desc: RefCell<FontDescription>,

    /// Which aspect of the font the user picks (`GtkFontLevel`),
    /// mapped onto the chooser's `FontChooserLevel` mask.
    #[property(get, set = Self::set_level, builder(FontLevel::Font))]
    pub level: Cell<FontLevel>,

    /// Language used for font selection (`PangoLanguage` as string).
    #[property(get, set = Self::set_language, nullable)]
    pub language: RefCell<Option<GString>>,

    /// Whether the picker also offers OpenType feature selection.
    #[property(get, set = Self::set_use_features)]
    pub use_features: Cell<bool>,

    /// Whether the picker carries the `DialogHeader` (true, default)
    /// or the footer action row (false).
    #[property(get, set = Self::set_show_header)]
    show_header: Cell<bool>,

    /// The embedded GTK chooser widget.
    #[allow(deprecated)]
    chooser: FontChooserWidget,
    /// The `DialogHeader` strip while `show-header` is on.
    header: RefCell<Option<DialogHeader>>,
    /// The footer action row while `show-header` is off.
    footer: RefCell<Option<Box>>,
    /// Recursion guard between the `font-desc` property and the
    /// chooser's `font-desc` notification.
    syncing: Cell<bool>,
}

#[allow(deprecated)]
impl Default for SmearorFontPickerImpl {
    fn default() -> Self {
        Self {
            font_desc: RefCell::new(FontDescription::from_string("Sans 11")),
            level: Cell::new(FontLevel::Font),
            language: RefCell::new(None),
            use_features: Cell::new(false),
            show_header: Cell::new(true),
            chooser: FontChooserWidget::new(),
            header: RefCell::new(None),
            footer: RefCell::new(None),
            syncing: Cell::new(false),
        }
    }
}

impl SmearorFontPickerImpl {
    fn font_desc(&self) -> FontDescription {
        self.font_desc.borrow().clone()
    }

    #[allow(deprecated)]
    fn set_font_desc(&self, font_desc: FontDescription) {
        if self.syncing.replace(true) {
            return;
        }
        // `GtkFontChooserWidget` defers `font-desc` notification via
        // `queue_emit` on every set - even for an unchanged value - so
        // re-applying the chooser's own desc would ping-pong through
        // idle handlers forever. Skip no-op writes on both directions.
        if *self.font_desc.borrow() != font_desc {
            *self.font_desc.borrow_mut() = font_desc.clone();
            if self.chooser.font_desc().as_ref() != Some(&font_desc) {
                self.chooser.set_font_desc(&font_desc);
            }
        }
        self.syncing.set(false);
    }

    #[allow(deprecated)]
    fn set_level(&self, level: FontLevel) {
        self.level.set(level);
        self.chooser.set_level(self.chooser_level());
    }

    #[allow(deprecated)]
    fn set_language(&self, language: Option<GString>) {
        if let Some(language) = language.as_deref() {
            self.chooser.set_language(language);
        }
        *self.language.borrow_mut() = language;
    }

    #[allow(deprecated)]
    fn set_use_features(&self, use_features: bool) {
        self.use_features.set(use_features);
        self.chooser.set_level(self.chooser_level());
    }

    /// Maps the `GtkFontLevel` + `use-features` contract onto the
    /// `FontChooserLevel` mask the embedded chooser understands.
    #[allow(deprecated)]
    fn chooser_level(&self) -> FontChooserLevel {
        let mut level = match self.level.get() {
            FontLevel::Family => FontChooserLevel::FAMILY,
            FontLevel::Face => FontChooserLevel::FAMILY | FontChooserLevel::STYLE,
            FontLevel::Features => FontChooserLevel::FAMILY | FontChooserLevel::STYLE | FontChooserLevel::SIZE | FontChooserLevel::FEATURES,
            _ => FontChooserLevel::FAMILY | FontChooserLevel::STYLE | FontChooserLevel::SIZE,
        };
        if self.use_features.get() {
            level |= FontChooserLevel::FEATURES;
        }
        level
    }

    fn set_show_header(&self, show_header: bool) {
        self.show_header.set(show_header);
        self.rebuild_chrome();
    }

    /// Finds the family list's `GtkScrolledWindow` inside the
    /// chooser's private template: the only scroller requesting
    /// vertical expansion (`vexpand`), holding a `GtkListView`.
    /// Returns `None` if the internals ever change — the floor
    /// simply stays unset.
    #[allow(deprecated)]
    fn family_list_scroller(&self) -> Option<ScrolledWindow> {
        fn find(widget: &Widget) -> Option<ScrolledWindow> {
            if let Some(scrolled) = widget.downcast_ref::<ScrolledWindow>()
                && scrolled.is_vexpand_set()
                && scrolled.child().is_some_and(|child| child.is::<ListView>())
            {
                return Some(scrolled.clone());
            }
            let mut child = widget.first_child();
            while let Some(widget) = child {
                if let Some(found) = find(&widget) {
                    return Some(found);
                }
                child = widget.next_sibling();
            }
            None
        }
        find(self.chooser.upcast_ref())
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
            let header = DialogHeader::new(&fl!(l10n(), Labels::FontDialogTitle), Some(&fl!(l10n(), Labels::DialogSelect)));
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
impl ObjectSubclass for SmearorFontPickerImpl {
    const NAME: &'static str = "SmearorFontPicker";
    type Type = crate::font_picker::SmearorFontPicker;
    type ParentType = Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-font-picker");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorFontPickerImpl {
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
        self.chooser.set_font_desc(&self.font_desc());
        self.chooser.set_level(self.chooser_level());
        if let Some(language) = self.language.borrow().as_ref() {
            self.chooser.set_language(language);
        }
        self.chooser.set_vexpand(true);
        picker.append(&self.chooser);
        if let Some(scroller) = self.family_list_scroller() {
            scroller.set_min_content_height(FAMILY_LIST_MIN_HEIGHT);
        }
        self.rebuild_chrome();
        // Mirror the live selection onto the `font-desc` property so
        // hosts can preview while the user picks.
        let weak = picker.downgrade();
        self.chooser.connect_font_desc_notify(move |chooser| {
            if let (Some(picker), Some(font_desc)) = (weak.upgrade(), chooser.font_desc()) {
                picker.set_font_desc(&font_desc);
            }
        });
        // Activating a font in the list (double click, Enter) is an
        // immediate pick - same as pressing `_Select`.
        let weak = picker.downgrade();
        self.chooser.connect_font_activated(move |chooser, _font| {
            if let (Some(picker), Some(font_desc)) = (weak.upgrade(), chooser.font_desc()) {
                picker.set_font_desc(&font_desc);
                picker.emit_by_name::<()>(crate::signal_name::ACTIVATED, &[]);
            }
        });
    }
}

impl WidgetImpl for SmearorFontPickerImpl {}

impl BoxImpl for SmearorFontPickerImpl {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font_picker::SmearorFontPicker;

    /// `_Select` in the footer layout emits `activated`.
    #[test]
    fn footer_select_emits_activated() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorFontPicker::new(&FontDescription::from_string("Serif 12"));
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
}
