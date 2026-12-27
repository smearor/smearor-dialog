use glib::Object;
use gtk4::Accessible;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Widget;
use gtk4::gdk::RGBA;
#[cfg(feature = "smearor-commons-color")]
use smearor_commons_color::Color;

mod imp {
    pub use crate::imp::swatch::SmearorColorSwatchImpl;
}

glib::wrapper! {
    /// A small rounded chip showing an `GdkRGBA`, like the swatch inside
    /// `GtkColorDialogButton`.
    pub struct SmearorColorSwatch(ObjectSubclass<imp::SmearorColorSwatchImpl>)
        @extends Widget,
        @implements Accessible, Buildable, ConstraintTarget;
}

impl SmearorColorSwatch {
    /// A swatch for `rgba`.
    pub fn new(rgba: &RGBA) -> Self {
        Object::builder().property(crate::property_name::RGBA.as_str(), rgba).build()
    }

    /// A swatch for `color` (feature `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn with_color(color: &Color<f32>) -> Self {
        Self::new(&RGBA::from(color))
    }

    /// The displayed color as `Color<f32>` (feature
    /// `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn color(&self) -> Color<f32> {
        Color::<f32>::from(self.rgba())
    }

    /// Sets the displayed `color` (feature `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn set_color(&self, color: &Color<f32>) {
        self.set_rgba(RGBA::from(*color));
    }
}
