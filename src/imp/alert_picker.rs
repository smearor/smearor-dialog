use crate::alert_picker::ResponseAppearance;
use crate::header::DialogHeader;
use glib::Properties;
use glib::derived_properties;
use glib::prelude::*;
use glib::subclass::Signal;
use glib::subclass::prelude::*;
use gtk4::Align;
use gtk4::Box;
use gtk4::Button;
use gtk4::Justification;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::Window;
use gtk4::glib::GString;
use gtk4::prelude::*;
use gtk4::subclass::prelude::*;
use std::cell::Cell;
use std::cell::RefCell;
use std::sync::LazyLock;

/// Implementation details of [`SmearorAlertPicker`].
///
/// An `AdwAlertDialog`-style content: a `body` message plus a row of
/// response buttons - each `id`-keyed (`add_response`,
/// `set_response_appearance`, `set_default_response`,
/// `set_close_response`). The pressed id is readable through the
/// `response` property from `activated`/`cancelled` handlers on;
/// the response `id` matching `close-response` emits `cancelled`,
/// every other emits `activated` - the dialog-card contract closes
/// the host either way.
#[derive(Properties)]
#[properties(wrapper_type = crate::alert_picker::SmearorAlertPicker)]
pub struct SmearorAlertPickerImpl {
    /// The chrome title (`DialogHeader` while `show-header` is on).
    #[property(get, set, nullable)]
    title: RefCell<Option<GString>>,

    /// The alert's message text; wraps and centers.
    #[property(get, set = Self::set_body, nullable)]
    body: RefCell<Option<GString>>,

    /// Whether `body` is parsed as Pango markup.
    #[property(get, set = Self::set_body_use_markup)]
    body_use_markup: Cell<bool>,

    /// The response id the last confirm/dismiss stands for - `None`
    /// until a response fired; matches `close-response` on
    /// `cancelled`.
    #[property(get)]
    response: RefCell<Option<GString>>,

    /// Whether the picker carries the `DialogHeader` (true, default)
    /// or leaves the title bar to the host card.
    #[property(get, set = Self::set_show_header)]
    show_header: Cell<bool>,

    /// The message label mirroring `body`/`body-use-markup`.
    body_label: Label,
    /// The response buttons row - appended in `add_response` order.
    response_row: Box,
    /// Each response's id and button.
    responses: RefCell<Vec<Response>>,
    /// The response grabbed as the toplevel default on map.
    default_response: RefCell<Option<GString>>,
    /// The response emitting `cancelled` instead of `activated`.
    close_response: RefCell<Option<GString>>,
    /// The toplevel's default widget before `default-response` took
    /// it - restored on unmap.
    previous_default: RefCell<Option<Widget>>,
    /// The `DialogHeader` strip while `show-header` is on.
    header: RefCell<Option<DialogHeader>>,
}

/// A response button's wiring - the id `respond` reports.
struct Response {
    /// The response's public id.
    id: GString,
    /// The rendered button.
    button: Button,
}

impl Default for SmearorAlertPickerImpl {
    fn default() -> Self {
        let body_label = Label::new(None);
        body_label.set_wrap(true);
        body_label.set_justify(Justification::Center);
        body_label.set_margin_top(18);
        body_label.set_margin_bottom(12);
        body_label.set_margin_start(18);
        body_label.set_margin_end(18);
        let response_row = Box::new(Orientation::Horizontal, 6);
        response_row.set_halign(Align::End);
        response_row.set_margin_bottom(12);
        response_row.set_margin_end(12);
        response_row.set_visible(false);
        Self {
            title: RefCell::new(None),
            body: RefCell::new(None),
            body_use_markup: Cell::new(false),
            response: RefCell::new(None),
            show_header: Cell::new(true),
            body_label,
            response_row,
            responses: RefCell::new(Vec::new()),
            default_response: RefCell::new(None),
            close_response: RefCell::new(None),
            previous_default: RefCell::new(None),
            header: RefCell::new(None),
        }
    }
}

impl SmearorAlertPickerImpl {
    /// Registers a response: a button labelled `label` appended to the
    /// response row, reporting `id` on click.
    pub fn add_response(&self, id: &str, label: &str) {
        let button = Button::with_mnemonic(label);
        let picker = self.obj().downgrade();
        let id = GString::from(id);
        button.connect_clicked({
            let id = id.clone();
            move |_| {
                if let Some(picker) = picker.upgrade() {
                    picker.imp().respond(&id);
                }
            }
        });
        self.response_row.append(&button);
        self.response_row.set_visible(true);
        self.responses.borrow_mut().push(Response { id, button });
    }

    /// Applies the appearance's CSS class to `id`'s button.
    pub fn set_response_appearance(&self, id: &str, appearance: ResponseAppearance) {
        if let Some(response) = self.responses.borrow().iter().find(|response| response.id == id) {
            for class in ["suggested-action", "destructive-action"] {
                response.button.remove_css_class(class);
            }
            if let Some(class) = appearance.css_class() {
                response.button.add_css_class(class);
            }
        }
    }

    /// Marks `id` as the default response - grabbed on map so Enter
    /// confirms it.
    pub fn set_default_response(&self, id: Option<&str>) {
        *self.default_response.borrow_mut() = id.map(GString::from);
    }

    /// Marks `id` as the dismiss response - it emits `cancelled`.
    pub fn set_close_response(&self, id: Option<&str>) {
        *self.close_response.borrow_mut() = id.map(GString::from);
    }

    /// A response fired: record it and emit `cancelled` for the
    /// close response, `activated` for everything else - either way
    /// the host's dialog/card wiring closes the picker.
    fn respond(&self, id: &GString) {
        *self.response.borrow_mut() = Some(id.clone());
        self.obj().notify(crate::property_name::RESPONSE.as_str());
        if self.close_response.borrow().as_ref() == Some(id) {
            self.obj().emit_by_name::<()>(crate::signal_name::CANCELLED, &[]);
        } else {
            self.obj().emit_by_name::<()>(crate::signal_name::ACTIVATED, &[]);
        }
    }

    fn set_body(&self, body: Option<GString>) {
        *self.body.borrow_mut() = body;
        self.refresh_body();
    }

    fn set_body_use_markup(&self, use_markup: bool) {
        self.body_use_markup.set(use_markup);
        self.refresh_body();
    }

    /// Mirrors `body`/`body-use-markup` onto the label.
    fn refresh_body(&self) {
        match self.body.borrow().as_ref() {
            Some(body) if self.body_use_markup.get() => self.body_label.set_markup(body),
            Some(body) => self.body_label.set_text(body),
            None => self.body_label.set_text(""),
        }
    }

    fn set_show_header(&self, show_header: bool) {
        self.show_header.set(show_header);
        self.rebuild_chrome();
    }

    /// Swaps the `DialogHeader` strip in and out - the body and the
    /// response row stay put.
    fn rebuild_chrome(&self) {
        let picker = self.obj();
        if let Some(header) = self.header.borrow_mut().take() {
            picker.remove(&header.widget);
        }
        if self.show_header.get() {
            let title = self.title.borrow().clone().unwrap_or_default();
            let header = DialogHeader::new(&title, None);
            header
                .widget
                .insert_before(picker.upcast_ref::<Widget>(), Some(self.body_label.upcast_ref::<Widget>()));
            let weak = picker.downgrade();
            header.cancel.connect_clicked(move |_| {
                if let Some(picker) = weak.upgrade() {
                    picker.imp().cancel();
                }
            });
            *self.header.borrow_mut() = Some(header);
        }
    }

    /// Registers the default response's button as the toplevel's
    /// default widget so Enter confirms it - the same mechanism the
    /// file picker uses for its accept chrome.
    fn update_default_widget(&self) {
        let Some(window) = self.obj().root().and_downcast::<Window>() else {
            return;
        };
        let default = self.default_response.borrow().clone();
        let button = default.and_then(|id| {
            self.responses
                .borrow()
                .iter()
                .find(|response| response.id == id)
                .map(|response| response.button.clone())
        });
        if let Some(button) = button {
            *self.previous_default.borrow_mut() = window.default_widget();
            window.set_default_widget(Some(&button));
        }
    }

    /// Gives the toplevel's previous default widget back once the
    /// picker leaves the window.
    fn restore_default_widget(&self) {
        let Some(window) = self.obj().root().and_downcast::<Window>() else {
            return;
        };
        let previous = self.previous_default.borrow_mut().take();
        let default = self.default_response.borrow().clone();
        let button = default.and_then(|id| {
            self.responses
                .borrow()
                .iter()
                .find(|response| response.id == id)
                .map(|response| response.button.clone())
        });
        if let Some(button) = button
            && window.default_widget().as_ref() == Some(button.upcast_ref())
        {
            window.set_default_widget(previous.as_ref());
        }
    }

    /// The header's `_Cancel` stands for the close response (plain
    /// `cancelled` when none was declared).
    fn cancel(&self) {
        let id = self.close_response.borrow().clone();
        match id {
            Some(id) => self.respond(&id),
            None => self.obj().emit_by_name::<()>(crate::signal_name::CANCELLED, &[]),
        }
    }
}

#[glib::object_subclass]
impl ObjectSubclass for SmearorAlertPickerImpl {
    const NAME: &'static str = "SmearorAlertPicker";
    type Type = crate::alert_picker::SmearorAlertPicker;
    type ParentType = Box;

    fn class_init(class: &mut Self::Class) {
        class.set_css_name("smearor-alert-picker");
    }
}

#[derived_properties]
impl ObjectImpl for SmearorAlertPickerImpl {
    fn signals() -> &'static [Signal] {
        static SIGNALS: LazyLock<Vec<Signal>> = LazyLock::new(|| {
            vec![
                Signal::builder(crate::signal_name::ACTIVATED).build(),
                Signal::builder(crate::signal_name::CANCELLED).build(),
            ]
        });
        SIGNALS.as_ref()
    }

    fn constructed(&self) {
        self.parent_constructed();
        let picker = self.obj();
        picker.set_orientation(Orientation::Vertical);
        picker.set_spacing(0);
        picker.append(&self.body_label);
        picker.append(&self.response_row);
        self.rebuild_chrome();
        // Enter activates the declared default response.
        picker.connect_map(|picker| picker.imp().update_default_widget());
        picker.connect_unmap(|picker| picker.imp().restore_default_widget());
    }
}

impl WidgetImpl for SmearorAlertPickerImpl {}

impl BoxImpl for SmearorAlertPickerImpl {}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::alert_picker::SmearorAlertPicker;
    use std::rc::Rc;

    /// A response click reports its id through `response` and emits
    /// `activated`.
    #[test]
    fn response_emits_activated_with_id() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorAlertPicker::with_content("Delete?", "Really?");
        picker.add_response("cancel", "_Cancel");
        picker.add_response("delete", "_Delete");
        picker.set_close_response(Some("cancel"));
        let fired = Rc::new(Cell::new(false));
        let flag = fired.clone();
        picker.connect_activated(move |picker| {
            flag.set(true);
            assert_eq!(picker.response().as_deref(), Some("delete"));
        });
        let row = picker.last_child().and_downcast::<Box>().expect("response row missing");
        row.last_child()
            .and_downcast::<Button>()
            .expect("delete missing")
            .emit_by_name::<()>("clicked", &[]);
        assert!(fired.get(), "activated not emitted");
    }

    /// The close response emits `cancelled` with its id recorded.
    #[test]
    fn close_response_emits_cancelled() {
        let Some(_guard) = crate::test_support::gtk_guard() else {
            return;
        };
        let picker = SmearorAlertPicker::with_content("Delete?", "Really?");
        picker.add_response("cancel", "_Cancel");
        picker.add_response("delete", "_Delete");
        picker.set_close_response(Some("cancel"));
        let fired = Rc::new(Cell::new(false));
        let flag = fired.clone();
        picker.connect_cancelled(move |picker| {
            flag.set(true);
            assert_eq!(picker.response().as_deref(), Some("cancel"));
        });
        let row = picker.last_child().and_downcast::<Box>().expect("response row missing");
        row.first_child()
            .and_downcast::<Button>()
            .expect("cancel missing")
            .emit_by_name::<()>("clicked", &[]);
        assert!(fired.get(), "cancelled not emitted");
    }
}
