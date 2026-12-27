use glib::Object;
use gtk4::Accessible;
use gtk4::Actionable;
use gtk4::Buildable;
use gtk4::Button;
use gtk4::ConstraintTarget;
use gtk4::Widget;
#[cfg(feature = "smearor-commons-color")]
use gtk4::gdk::RGBA;
#[cfg(feature = "smearor-commons-color")]
use smearor_commons_color::Color;

mod imp {
    pub use crate::imp::color_button::SmearorColorDialogButtonImpl;
}

glib::wrapper! {
    /// `Gtk.ColorDialogButton` drop-in replacement: a button with a
    /// color swatch presenting a `GtkColorChooserWidget` inside a
    /// [`crate::SmearorDialog`] on the nearest
    /// [`crate::SmearorOverlay`] ancestor - the picker stays inside the
    /// window tree and follows ancestor transformations instead of
    /// opening a separate toplevel. Falls back to the native
    /// `GtkColorDialog` when no overlay host exists.
    pub struct SmearorColorDialogButton(ObjectSubclass<imp::SmearorColorDialogButtonImpl>)
        @extends Button, Widget,
        @implements Accessible, Actionable, Buildable, ConstraintTarget;
}

impl SmearorColorDialogButton {
    /// A color dialog button.
    pub fn new() -> Self {
        Object::new()
    }

    /// A color dialog button starting with `color` (feature
    /// `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn with_color(color: &Color<f32>) -> Self {
        Object::builder().property(crate::property_name::RGBA.as_str(), RGBA::from(color)).build()
    }

    /// The selected color as `Color<f32>` (feature
    /// `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn color(&self) -> Color<f32> {
        Color::<f32>::from(self.rgba())
    }

    /// Sets the selected `color` (feature `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn set_color(&self, color: &Color<f32>) {
        self.set_rgba(RGBA::from(*color));
    }
}

impl Default for SmearorColorDialogButton {
    fn default() -> Self {
        Self::new()
    }
}
