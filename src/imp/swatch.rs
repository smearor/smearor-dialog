use crate::swatch::SmearorColorSwatch;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Orientation;
use gtk4::Overflow;
use gtk4::Snapshot;
use gtk4::Widget;
use gtk4::gdk::RGBA;
use gtk4::graphene::Rect;
use gtk4::gsk::RoundedRect;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::RefCell;

/// Implementation details of [`SmearorColorSwatch`].
#[derive(Debug, Properties)]
#[properties(wrapper_type = SmearorColorSwatch)]
pub struct SmearorColorSwatchImpl {
    /// The displayed color.
    #[property(get = Self::rgba, set = Self::set_rgba)]
    pub rgba: RefCell<RGBA>,
}

impl Default for SmearorColorSwatchImpl {
    fn default() -> Self {
        Self {
            rgba: RefCell::new(RGBA::new(0.0, 0.0, 0.0, 1.0)),
        }
    }
}

impl SmearorColorSwatchImpl {
    fn rgba(&self) -> RGBA {
        *self.rgba.borrow()
    }

    fn set_rgba(&self, rgba: RGBA) {
        *self.rgba.borrow_mut() = rgba;
        self.obj().queue_draw();
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorColorSwatchImpl {
    const NAME: &'static str = "SmearorColorSwatch";
    type Type = SmearorColorSwatch;
    type ParentType = Widget;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-color-swatch");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorColorSwatchImpl {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().set_overflow(Overflow::Hidden);
    }
}

impl WidgetImpl for SmearorColorSwatchImpl {
    fn measure(&self, orientation: Orientation, _for_size: i32) -> (i32, i32, i32, i32) {
        match orientation {
            Orientation::Horizontal => (24, 36, -1, -1),
            Orientation::Vertical => (16, 16, -1, -1),
            _ => (-1, -1, -1, -1),
        }
    }

    fn snapshot(&self, snapshot: &Snapshot) {
        let width = self.obj().width() as f32;
        let height = self.obj().height() as f32;
        if width <= 0.0 || height <= 0.0 {
            return;
        }
        let bounds = Rect::new(0.0, 0.0, width, height);
        let outline = RoundedRect::from_rect(bounds, 6.0);
        let border = RGBA::new(0.0, 0.0, 0.0, 0.25);
        snapshot.push_rounded_clip(&outline);
        snapshot.append_color(&self.rgba(), &bounds);
        snapshot.pop();
        snapshot.append_border(&outline, &[1.0, 1.0, 1.0, 1.0], &[border, border, border, border]);
    }
}
