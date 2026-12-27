use crate::dialog::SmearorDialog;
use crate::header::DialogHeader;
use crate::l10n::l10n;
use crate::labels::Labels;
use crate::swatch::SmearorColorSwatch;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Button;
use gtk4::ColorChooserWidget;
use gtk4::ColorDialog;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::Window;
use gtk4::gdk::RGBA;
use gtk4::gio::Cancellable;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use smearor_commons_i18n::fl;
use std::cell::RefCell;

/// Implementation details of [`SmearorColorDialogButton`].
#[derive(Properties)]
#[properties(wrapper_type = crate::color_button::SmearorColorDialogButton)]
pub struct SmearorColorDialogButtonImpl {
    /// The currently selected color.
    #[property(get = Self::rgba, set = Self::set_rgba)]
    pub rgba: RefCell<RGBA>,

    /// The color chip shown inside the button.
    swatch: SmearorColorSwatch,
}

impl Default for SmearorColorDialogButtonImpl {
    fn default() -> Self {
        Self {
            rgba: RefCell::new(RGBA::new(0.0, 0.0, 0.0, 1.0)),
            swatch: SmearorColorSwatch::new(&RGBA::new(0.0, 0.0, 0.0, 1.0)),
        }
    }
}

impl SmearorColorDialogButtonImpl {
    fn rgba(&self) -> RGBA {
        *self.rgba.borrow()
    }

    fn set_rgba(&self, rgba: RGBA) {
        *self.rgba.borrow_mut() = rgba;
        self.swatch.set_rgba(rgba);
    }

    /// Presents a `GtkColorChooserWidget` inside a [`SmearorDialog`] on
    /// the nearest `SmearorOverlay` ancestor; falls back to the native
    /// `GtkColorDialog` toplevel when there is none.
    /// `GtkColorChooserWidget` is deprecated since GTK 4.10 but still the
    /// only reusable in-process chooser widget GTK ships.
    #[allow(deprecated)]
    fn present_picker(&self) {
        let button = self.obj();

        let content = gtk4::Box::new(Orientation::Vertical, 0);
        let header = DialogHeader::new(&fl!(l10n(), Labels::ColorDialogTitle), Some(&fl!(l10n(), Labels::DialogSelect)));
        content.append(&header.widget);

        let chooser = ColorChooserWidget::new();
        chooser.set_rgba(&self.rgba());
        content.append(&chooser);

        let dialog = SmearorDialog::with_child(&content);

        let weak = dialog.downgrade();
        header.cancel.connect_clicked(move |_| {
            if let Some(dialog) = weak.upgrade() {
                dialog.close();
            }
        });
        if let Some(select) = header.accept {
            let weak = dialog.downgrade();
            let button_weak = button.downgrade();
            select.connect_clicked(move |_| {
                if let Some(button) = button_weak.upgrade() {
                    button.set_rgba(chooser.rgba());
                }
                if let Some(dialog) = weak.upgrade() {
                    dialog.close();
                }
            });
        }

        if !dialog.present_within(button.upcast_ref::<Widget>()) {
            self.present_native();
        }
    }

    /// Fallback: the real `GtkColorDialog` toplevel (used when the
    /// button is not inside a `SmearorOverlay` host).
    fn present_native(&self) {
        let native = ColorDialog::new();
        let window = self.obj().root().and_downcast::<Window>();
        let button = self.obj().downgrade();
        let initial = self.rgba();
        native.choose_rgba(window.as_ref(), Some(&initial), None::<&Cancellable>, move |result| {
            if let (Some(button), Ok(rgba)) = (button.upgrade(), result) {
                button.set_rgba(rgba);
            }
        });
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorColorDialogButtonImpl {
    const NAME: &'static str = "SmearorColorDialogButton";
    type Type = crate::color_button::SmearorColorDialogButton;
    type ParentType = Button;
}

#[derived_properties]
impl ObjectImpl for SmearorColorDialogButtonImpl {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_child(Some(&self.swatch));
    }
}

impl WidgetImpl for SmearorColorDialogButtonImpl {}

impl ButtonImpl for SmearorColorDialogButtonImpl {
    fn clicked(&self) {
        self.parent_clicked();
        self.present_picker();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color_button::SmearorColorDialogButton;
    use crate::overlay::SmearorOverlay;

    /// Clicking the button presents a `SmearorDialog` covering the
    /// nearest `SmearorOverlay` ancestor.
    #[test]
    fn click_presents_dialog_in_overlay() {
        if gtk4::init().is_err() {
            return;
        }
        let overlay = SmearorOverlay::new();
        let button = SmearorColorDialogButton::new();
        overlay.set_child(Some(button.upcast_ref::<Widget>()));
        assert!(SmearorOverlay::find(&button).is_some(), "overlay ancestor not found");
        button.emit_by_name::<()>("clicked", &[]);
        let mut count = 0;
        let mut child = overlay.first_child();
        while let Some(current) = child {
            count += 1;
            child = current.next_sibling();
        }
        assert_eq!(count, 2); // button child + dialog overlay
    }

    /// Without an overlay host the click must not panic (native
    /// `GtkColorDialog` fallback path).
    #[test]
    fn click_without_overlay_falls_back() {
        if gtk4::init().is_err() {
            return;
        }
        let button = SmearorColorDialogButton::new();
        button.emit_by_name::<()>("clicked", &[]);
    }
}
