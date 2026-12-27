use crate::backdrop::SmearorDialogBackdrop;
use crate::contents::SmearorDialogContents;
use crate::css::ensure_default_css;
use crate::dialog::SmearorDialog;
use crate::overlay::SmearorOverlay;
use crate::surface::SmearorDialogSurface;
use glib::Propagation;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Allocation;
use gtk4::EventControllerKey;
use gtk4::GestureClick;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::gdk::Key;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::marker::PhantomData;
use std::sync::LazyLock;

/// Implementation details of [`SmearorDialog`].
///
/// Two stacked children: the full-area [`SmearorDialogBackdrop`] below
/// and the centered [`SmearorDialogSurface`] on top. A `Gtk.Widget`
/// without a layout manager does not allocate children by itself, hence
/// the explicit `measure`/`size_allocate`.
#[derive(Properties)]
#[properties(wrapper_type = SmearorDialog)]
pub struct SmearorDialogImpl {
    /// The widget shown on the centered surface.
    #[property(get = Self::child, set = Self::set_child, nullable, name = "child")]
    pub child_property: PhantomData<Option<Widget>>,
    /// Whether a backdrop click or Escape closes the dialog.
    #[property(get, set, name = "can-close")]
    pub can_close: Cell<bool>,

    /// The centered surface (`popover.background` CSS node), created
    /// lazily by `contents()`.
    surface: RefCell<Option<SmearorDialogSurface>>,
    /// The `contents` box inside `surface` hosting the `child` widget,
    /// created lazily by `contents()`.
    contents: RefCell<Option<SmearorDialogContents>>,
}

impl Default for SmearorDialogImpl {
    fn default() -> Self {
        Self {
            child_property: PhantomData,
            can_close: Cell::new(true),
            surface: RefCell::new(None),
            contents: RefCell::new(None),
        }
    }
}

impl SmearorDialogImpl {
    fn child(&self) -> Option<Widget> {
        self.contents.borrow().as_ref().and_then(|contents| contents.first_child())
    }

    /// Puts `child` on the dialog surface, removing a previous one.
    fn set_child(&self, child: Option<&Widget>) {
        let contents = self.contents();
        if let Some(previous) = contents.first_child() {
            contents.remove(&previous);
        }
        if let Some(child) = child {
            contents.append(child);
        }
    }

    fn contents(&self) -> SmearorDialogContents {
        let mut slot = self.contents.borrow_mut();
        if let Some(contents) = slot.as_ref() {
            return contents.clone();
        }
        let contents = SmearorDialogContents::new();
        let surface = SmearorDialogSurface::new();
        surface.set_can_focus(true);
        surface.append(&contents);
        surface.set_parent(self.obj().upcast_ref::<Widget>());
        *slot = Some(contents.clone());
        *self.surface.borrow_mut() = Some(surface);
        contents
    }

    /// Adds the dialog to its host overlay.
    pub fn present_within(&self, widget: &Widget) -> bool {
        let Some(overlay) = SmearorOverlay::find(widget) else {
            return false;
        };
        overlay.add_dialog(&self.obj());
        if let Some(surface) = self.surface.borrow().as_ref() {
            surface.grab_focus();
        }
        true
    }

    /// Removes the dialog and emits `closed`.
    pub fn close(&self) {
        if self.obj().parent().is_some() {
            self.obj().unparent();
        }
        self.obj().emit_by_name::<()>(crate::signal_name::CLOSED, &[]);
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorDialogImpl {
    const NAME: &'static str = "SmearorDialog";
    type Type = SmearorDialog;
    type ParentType = Widget;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-dialog");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorDialogImpl {
    fn signals() -> &'static [Signal] {
        static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| vec![Signal::builder(crate::signal_name::CLOSED).build()]);
        SIGNALS.as_ref()
    }

    fn constructed(&self) {
        self.parent_constructed();

        let backdrop = SmearorDialogBackdrop::new();
        backdrop.set_parent(self.obj().upcast_ref::<Widget>());

        let click = GestureClick::new();
        let dialog = self.obj().downgrade();
        click.connect_released(move |_, _, _, _| {
            if let Some(dialog) = dialog.upgrade()
                && dialog.can_close()
            {
                dialog.close();
            }
        });
        backdrop.add_controller(click);

        let key = EventControllerKey::new();
        let dialog = self.obj().downgrade();
        key.connect_key_pressed(move |_, keyval, _, _| {
            if let Some(dialog) = dialog.upgrade()
                && dialog.can_close()
                && keyval == Key::Escape
            {
                dialog.close();
                return Propagation::Stop;
            }
            Propagation::Proceed
        });
        self.obj().add_controller(key);
    }

    fn dispose(&self) {
        let mut child = self.obj().first_child();
        while let Some(current) = child {
            child = current.next_sibling();
            current.unparent();
        }
    }
}

impl WidgetImpl for SmearorDialogImpl {
    fn map(&self) {
        self.parent_map();
        ensure_default_css();
    }

    /// Largest size across children (the surface's natural size).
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

    /// Backdrop covers the whole area; the surface gets its natural size,
    /// centered.
    fn size_allocate(&self, width: i32, height: i32, baseline: i32) {
        self.parent_size_allocate(width, height, baseline);
        let mut child = self.obj().first_child();
        while let Some(widget) = child {
            if widget.is_visible() {
                if widget.is::<SmearorDialogSurface>() {
                    let (_, natural_width, _, _) = widget.measure(Orientation::Horizontal, -1);
                    let (_, natural_height, _, _) = widget.measure(Orientation::Vertical, natural_width);
                    let surface_width = natural_width.clamp(0, width);
                    let surface_height = natural_height.clamp(0, height);
                    let x = (width - surface_width).max(0) / 2;
                    let y = (height - surface_height).max(0) / 2;
                    widget.size_allocate(&Allocation::new(x, y, surface_width, surface_height), baseline);
                } else {
                    widget.allocate(width, height, baseline, None);
                }
            }
            child = widget.next_sibling();
        }
    }
}
