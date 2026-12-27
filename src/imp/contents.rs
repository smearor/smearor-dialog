use crate::contents::SmearorDialogContents;
use glib::subclass::prelude::*;
use gtk4::subclass::prelude::*;

/// Implementation details of [`SmearorDialogContents`].
#[derive(Debug, Default)]
pub struct SmearorDialogContentsImpl;

#[glib::object_subclass]
impl ObjectSubclass for SmearorDialogContentsImpl {
    const NAME: &'static str = "SmearorDialogContents";
    type Type = SmearorDialogContents;
    type ParentType = gtk4::Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("contents");
    }
}

impl ObjectImpl for SmearorDialogContentsImpl {}
impl WidgetImpl for SmearorDialogContentsImpl {}
impl BoxImpl for SmearorDialogContentsImpl {}
