use crate::overlay::SmearorOverlay;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::prelude::*;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::marker::PhantomData;

/// Implementation details of [`SmearorOverlay`].
///
/// Children stack like a `GtkOverlay`: the `child` content sits at the
/// bottom, [`crate::SmearorDialog`]s added via `add_dialog` paint above
/// it. A `Gtk.Widget` without a layout manager does not allocate
/// children by itself, hence the explicit `measure`/`size_allocate`.
#[derive(Properties)]
#[properties(wrapper_type = SmearorOverlay)]
pub struct SmearorOverlayImpl {
    /// The content dialogs cover - always the first (bottom-most) child.
    #[property(get = Self::child, set = Self::set_child, nullable, name = "child")]
    pub child_property: PhantomData<Option<Widget>>,
}

impl Default for SmearorOverlayImpl {
    fn default() -> Self {
        Self { child_property: PhantomData }
    }
}

impl SmearorOverlayImpl {
    fn child(&self) -> Option<Widget> {
        self.obj().first_child()
    }

    fn set_child(&self, child: Option<&Widget>) {
        if let Some(previous) = self.obj().first_child() {
            previous.unparent();
        }
        if let Some(child) = child {
            // Below every already-presented dialog.
            child.insert_before(self.obj().upcast_ref::<Widget>(), None::<&Widget>);
        }
    }

    /// Appends `widget` on top of the content (and earlier dialogs).
    pub fn add_dialog(&self, widget: &Widget) {
        widget.set_parent(self.obj().upcast_ref::<Widget>());
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorOverlayImpl {
    const NAME: &'static str = "SmearorOverlay";
    type Type = SmearorOverlay;
    type ParentType = Widget;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-overlay");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorOverlayImpl {
    fn dispose(&self) {
        let mut child = self.obj().first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            current.unparent();
        }
    }
}

impl WidgetImpl for SmearorOverlayImpl {
    /// Largest minimum/natural size across visible children.
    fn measure(&self, orientation: Orientation, for_size: i32) -> (i32, i32, i32, i32) {
        let mut minimum = 0;
        let mut natural = 0;
        let mut child = self.obj().first_child();
        while let Some(widget) = child {
            if widget.is_visible() {
                let (child_minimum, child_natural, _, _) = widget.measure(orientation, for_size);
                minimum = minimum.max(child_minimum);
                natural = natural.max(child_natural);
            }
            child = widget.next_sibling();
        }
        (minimum, natural, -1, -1)
    }

    /// Every visible child covers the full area; later siblings (dialogs)
    /// paint on top.
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        let mut child = self.obj().first_child();
        while let Some(widget) = child {
            if widget.is_visible() {
                widget.allocate(width, height, baseline, None);
            }
            child = widget.next_sibling();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use glib::MainContext;
    use gtk4::Label;
    use gtk4::Window;
    use gtk4::prelude::WidgetExt;

    #[test]
    #[allow(deprecated)]
    fn children_get_allocated() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let window = Window::new();
        window.set_default_size(400, 300);
        let overlay = SmearorOverlay::new();
        let label = Label::new(Some("x"));
        overlay.set_child(Some(label.upcast_ref::<Widget>()));
        window.set_child(Some(&overlay));
        window.present();
        let context = MainContext::default();
        for _ in 0..50 {
            context.iteration(false);
        }
        eprintln!(
            "smearor {}x{} child {:?} label {}x{}",
            overlay.allocated_width(),
            overlay.allocated_height(),
            overlay.first_child().map(|w| w.type_().name()),
            label.allocated_width(),
            label.allocated_height()
        );
        window.destroy();
    }
}
