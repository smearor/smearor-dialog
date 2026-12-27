use glib::Object;
use glib::SignalHandlerId;
use glib::closure_local;
use glib::prelude::*;
use gtk4::Accessible;
use gtk4::Box;
use gtk4::Buildable;
use gtk4::ConstraintTarget;
use gtk4::Orientable;
use gtk4::Widget;
use gtk4::gdk::RGBA;
#[cfg(feature = "smearor-commons-color")]
use smearor_commons_color::Color;

mod imp {
    pub use crate::imp::color_picker::SmearorColorPickerImpl;
}

glib::wrapper! {
    /// The reusable color-picking content [`SmearorColorDialogButton`]
    /// wraps in a [`crate::SmearorDialog`]: a `GtkColorChooserWidget`
    /// plus wired `_Cancel`/`_Select` actions.
    ///
    /// `show-header` (default true) renders the picker title bar;
    /// with `show-header` off the actions drop into a footer row - for
    /// hosts supplying their own title bar, e.g. a floating-board
    /// `Card` embedding the picker as its content.
    ///
    /// `rgba` mirrors the chooser's live selection (preview while
    /// picking); `activated` fires on `_Select`, `cancelled` on
    /// `_Cancel` - the host decides what to close.
    pub struct SmearorColorPicker(ObjectSubclass<imp::SmearorColorPickerImpl>)
        @extends Box, Widget,
        @implements Accessible, Buildable, ConstraintTarget, Orientable;
}

impl SmearorColorPicker {
    /// A picker preset to `rgba`.
    pub fn new(rgba: &RGBA) -> Self {
        Object::builder().property(crate::property_name::RGBA.as_str(), rgba).build()
    }

    /// A picker preset to `color` (feature `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn with_color(color: &Color<f32>) -> Self {
        Self::new(&RGBA::from(color))
    }

    /// The picked color as `Color<f32>` (feature
    /// `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn color(&self) -> Color<f32> {
        Color::<f32>::from(self.rgba())
    }

    /// Sets the picked `color` (feature `smearor-commons-color`).
    #[cfg(feature = "smearor-commons-color")]
    pub fn set_color(&self, color: &Color<f32>) {
        self.set_rgba(RGBA::from(*color));
    }

    /// Runs `f` when the user confirms a pick (`_Select`).
    pub fn connect_activated(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::ACTIVATED, true, closure_local!(move |picker: Self| f(&picker)))
    }

    /// Runs `f` when the user cancels (`_Cancel`).
    pub fn connect_cancelled(&self, f: impl Fn(&Self) + 'static) -> SignalHandlerId {
        self.connect_closure(crate::signal_name::CANCELLED, true, closure_local!(move |picker: Self| f(&picker)))
    }
}
