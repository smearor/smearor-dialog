use crate::surface::SmearorDialogSurface;
use glib::subclass::prelude::*;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;

/// Implementation details of [`SmearorDialogSurface`].
#[derive(Debug, Default)]
pub struct SmearorDialogSurfaceImpl;

#[glib::object_subclass]
impl ObjectSubclass for SmearorDialogSurfaceImpl {
    const NAME: &'static str = "SmearorDialogSurface";
    type Type = SmearorDialogSurface;
    type ParentType = gtk4::Box;

    fn class_init(class: &mut Self::Class) {
        // Adwaita (and other themes) style `popover.background > contents`;
        // reusing that contract makes the dialog surface look like an
        // elevated card without shipping own rules.
        class.set_css_name("popover");
    }
}

impl ObjectImpl for SmearorDialogSurfaceImpl {
    fn constructed(&self) {
        self.parent_constructed();
        self.obj().add_css_class("background");
    }
}

impl WidgetImpl for SmearorDialogSurfaceImpl {}
impl BoxImpl for SmearorDialogSurfaceImpl {}
