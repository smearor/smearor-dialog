use crate::dialog::SmearorDialog;
use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Button;
#[allow(deprecated)]
use gtk4::FontChooserLevel;
#[allow(deprecated)]
use gtk4::FontChooserWidget;
use gtk4::FontDialog;
use gtk4::FontLevel;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::Window;
use gtk4::gio::Cancellable;
use gtk4::pango::AttrFontDesc;
use gtk4::pango::AttrList;
use gtk4::pango::FontDescription;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::Cell;
use std::cell::RefCell;

/// Implementation details of [`SmearorFontDialogButton`].
#[derive(Properties)]
#[properties(wrapper_type = crate::font_button::SmearorFontDialogButton)]
pub struct SmearorFontDialogButtonImpl {
    /// The font the button displays and starts the chooser with.
    #[property(get = Self::font_desc, set = Self::set_font_desc)]
    pub font_desc: RefCell<FontDescription>,

    /// Which aspect of the font the user picks (`GtkFontLevel`),
    /// mapped onto the chooser's `FontChooserLevel` mask.
    #[property(get, set, builder(FontLevel::Font))]
    pub level: Cell<FontLevel>,

    /// Language used for font selection (`PangoLanguage` as string).
    #[property(get, set, nullable)]
    pub language: RefCell<Option<glib::GString>>,

    /// Whether the picker also offers OpenType feature selection.
    #[property(get, set)]
    pub use_features: Cell<bool>,

    /// The sample label shown inside the button.
    label: Label,
}

impl Default for SmearorFontDialogButtonImpl {
    fn default() -> Self {
        let font_desc = RefCell::new(FontDescription::from_string("Sans 11"));
        let label = Label::new(None);
        let attrs = AttrList::new();
        attrs.insert(AttrFontDesc::new(&font_desc.borrow()));
        label.set_attributes(Some(&attrs));
        label.set_label(&font_desc.borrow().to_string());
        Self {
            font_desc,
            level: Cell::new(FontLevel::Font),
            language: RefCell::new(None),
            use_features: Cell::new(false),
            label,
        }
    }
}

impl SmearorFontDialogButtonImpl {
    fn font_desc(&self) -> FontDescription {
        self.font_desc.borrow().clone()
    }

    fn set_font_desc(&self, font_desc: FontDescription) {
        self.label.set_label(&font_desc.to_string());
        let attrs = AttrList::new();
        attrs.insert(AttrFontDesc::new(&font_desc));
        self.label.set_attributes(Some(&attrs));
        *self.font_desc.borrow_mut() = font_desc;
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

    /// Presents a `GtkFontChooserWidget` inside a [`SmearorDialog`] on
    /// the nearest `SmearorOverlay` ancestor; falls back to the native
    /// `GtkFontDialog` toplevel when there is none.
    /// `GtkFontChooserWidget` is deprecated since GTK 4.10 but still the
    /// only reusable in-process chooser widget GTK ships.
    #[allow(deprecated)]
    fn present_picker(&self) {
        let button = self.obj();

        let content = gtk4::Box::new(Orientation::Vertical, 0);
        let header = DialogHeader::new(&fl!(l10n(), Labels::FontDialogTitle), Some(&fl!(l10n(), Labels::DialogSelect)));
        content.append(&header.widget);

        let chooser = FontChooserWidget::new();
        chooser.set_level(self.chooser_level());
        chooser.set_font_desc(&self.font_desc());
        if let Some(language) = self.language.borrow().as_ref() {
            chooser.set_language(language);
        }
        content.append(&chooser);

        let dialog = SmearorDialog::with_child(&content);

        let weak = dialog.downgrade();
        header.cancel.connect_clicked(move |_| {
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
        });

        let weak = dialog.downgrade();
        let button_weak = button.downgrade();
        let accept = move |chooser: &FontChooserWidget| {
            if let (Some(button), Some(desc)) = (button_weak.upgrade(), chooser.font_desc()) {
                button.set_font_desc(&desc);
            }
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
        };
        if let Some(select) = header.accept {
            select.connect_clicked({
                let chooser = chooser.clone();
                let accept = accept.clone();
                move |_| accept(&chooser)
            });
        }
        chooser.connect_font_activated(move |chooser, _font| accept(chooser));

        if !dialog.present_within(button.upcast_ref::<Widget>()) {
            self.present_native();
        }
    }

    /// Fallback: the real `GtkFontDialog` toplevel (used when the
    /// button is not inside a `SmearorOverlay` host).
    fn present_native(&self) {
        let native = FontDialog::new();
        let window = self.obj().root().and_downcast::<Window>();
        let button = self.obj().downgrade();
        let initial = self.font_desc();
        native.choose_font(window.as_ref(), Some(&initial), None::<&Cancellable>, move |result| {
            if let (Some(button), Ok(font_desc)) = (button.upgrade(), result) {
                button.set_font_desc(&font_desc);
            }
        });
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorFontDialogButtonImpl {
    const NAME: &'static str = "SmearorFontDialogButton";
    type Type = crate::font_button::SmearorFontDialogButton;
    type ParentType = Button;
}

#[derived_properties]
impl ObjectImpl for SmearorFontDialogButtonImpl {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_child(Some(&self.label));
    }
}

impl WidgetImpl for SmearorFontDialogButtonImpl {}

impl ButtonImpl for SmearorFontDialogButtonImpl {
    fn clicked(&self) {
        self.parent_clicked();
        self.present_picker();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::font_button::SmearorFontDialogButton;
    use crate::overlay::SmearorOverlay;

    /// Clicking the button presents a `SmearorDialog` covering the
    /// nearest `SmearorOverlay` ancestor.
    #[test]
    fn click_presents_dialog_in_overlay() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let overlay = SmearorOverlay::new();
        let button = SmearorFontDialogButton::new();
        overlay.set_child(Some(button.upcast_ref::<Widget>()));
        assert!(SmearorOverlay::find(&button).is_some(), "overlay ancestor not found");
        button.emit_by_name::<()>("clicked", &[]);
        let mut count = 0;
        let mut child = overlay.first_child();
        while let Some(current) = child {
            count += 1;
            child = current.next_sibling();
        }
        assert_eq!(count, 2);
    }
}
