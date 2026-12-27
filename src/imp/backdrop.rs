use crate::backdrop::SmearorDialogBackdrop;
use glib::subclass::prelude::*;
use gtk4::subclass::prelude::*;

/// Implementation details of [`SmearorDialogBackdrop`].
#[derive(Debug, Default)]
pub struct SmearorDialogBackdropImpl;

#[glib::object_subclass]
impl ObjectSubclass for SmearorDialogBackdropImpl {
    const NAME: &'static str = "SmearorDialogBackdrop";
    type Type = SmearorDialogBackdrop;
    type ParentType = gtk4::Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-dialog-backdrop");
    }
}

impl ObjectImpl for SmearorDialogBackdropImpl {}
impl WidgetImpl for SmearorDialogBackdropImpl {}
impl BoxImpl for SmearorDialogBackdropImpl {}
