//! Interactive demo: a GTK4 window hosting every picker as an
//! in-window `SmearorDialog` - the dialogs present inside the
//! `SmearorOverlay` wrapping the content instead of opening toplevel
//! windows.
//!
//! Run with `cargo run --example interactive_demo`; add
//! `--features adwaita` for libadwaita dialog chrome.

use glib::prelude::*;
use gtk4::Align;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Box;
use gtk4::Button;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::gdk::RGBA;
use gtk4::prelude::*;
use smearor_dialog::SmearorColorDialogButton;
use smearor_dialog::SmearorDialog;
use smearor_dialog::SmearorFileDialog;
use smearor_dialog::SmearorFontDialogButton;
use smearor_dialog::SmearorOverlay;

fn main() -> glib::ExitCode {
    #[cfg(feature = "adwaita")]
    if let Err(error) = smearor_dialog::adw::init() {
        glib::g_warning!("demo", "libadwaita init failed: {error}");
    }
    let app = Application::new(Some("io.smearor.dialog.InteractiveDemo"), Default::default());
    app.connect_activate(|app| {
        let window = ApplicationWindow::new(app);
        window.set_title(Some("smearor-dialog interactive demo"));
        window.set_default_size(420, 320);

        // The dialog host: widgets inside present in-window dialogs.
        let overlay = SmearorOverlay::new();
        window.set_child(Some(&overlay));

        let content = Box::new(Orientation::Vertical, 12);
        content.set_halign(Align::Center);
        content.set_valign(Align::Center);
        overlay.set_child(Some(content.upcast_ref()));

        // Color + font pickers are drop-in buttons presenting their
        // dialog in the overlay ancestor.
        let color_button = SmearorColorDialogButton::new();
        color_button.set_rgba(RGBA::new(0.3, 0.5, 0.9, 1.0));
        let font_button = SmearorFontDialogButton::new();
        // File pickers are service objects like `GtkFileDialog` - the
        // `parent` widget locates the overlay ancestor.
        let open_button = Button::with_label("Open File…");
        let folder_button = Button::with_label("Select Folder…");
        // Any widget content can be a dialog.
        let custom_button = Button::with_label("Custom Content…");
        let status = Label::new(Some("Pick something…"));
        status.add_css_class("dim-label");

        for widget in [
            color_button.upcast_ref::<Widget>(),
            font_button.upcast_ref(),
            open_button.upcast_ref(),
            folder_button.upcast_ref(),
            custom_button.upcast_ref(),
            status.upcast_ref(),
        ] {
            content.append(widget);
        }

        color_button.connect_rgba_notify({
            let status = status.clone();
            move |button| status.set_text(&format!("Color: {}", button.rgba().to_str()))
        });
        font_button.connect_font_desc_notify({
            let status = status.clone();
            move |button| status.set_text(&format!("Font: {}", button.font_desc()))
        });
        open_button.connect_clicked({
            let status = status.clone();
            move |button| {
                let dialog = SmearorFileDialog::new();
                let button = button.clone();
                let status = status.clone();
                gtk4::glib::MainContext::default().spawn_local(async move {
                    let text = match dialog.open_future(Some(&button)).await {
                        Ok(file) => format!("Opened: {}", file.parse_name()),
                        Err(error) => format!("Open dialog: {error}"),
                    };
                    status.set_text(&text);
                });
            }
        });
        folder_button.connect_clicked({
            let status = status.clone();
            move |button| {
                let dialog = SmearorFileDialog::new();
                let button = button.clone();
                let status = status.clone();
                gtk4::glib::MainContext::default().spawn_local(async move {
                    let text = match dialog.select_folder_future(Some(&button)).await {
                        Ok(file) => format!("Folder: {}", file.parse_name()),
                        Err(error) => format!("Folder dialog: {error}"),
                    };
                    status.set_text(&text);
                });
            }
        });
        custom_button.connect_clicked(move |button| {
            let content = Box::new(Orientation::Vertical, 12);
            content.set_margin_top(18);
            content.set_margin_bottom(18);
            content.set_margin_start(24);
            content.set_margin_end(24);
            content.append(&Label::new(Some("Any widget content works as a dialog.")));
            let actions = Box::new(Orientation::Horizontal, 8);
            actions.set_halign(Align::End);
            let cancel = Button::with_label("Cancel");
            let ok = Button::with_label("OK");
            ok.add_css_class("suggested-action");
            actions.append(&cancel);
            actions.append(&ok);
            content.append(&actions);

            let dialog = SmearorDialog::with_child(&content);
            cancel.connect_clicked({
                let dialog = dialog.downgrade();
                move |_| {
                    if let Some(dialog) = dialog.upgrade() {
                        dialog.close();
                    }
                }
            });
            ok.connect_clicked({
                let dialog = dialog.downgrade();
                let status = status.clone();
                move |_| {
                    if let Some(dialog) = dialog.upgrade() {
                        dialog.close();
                    }
                    status.set_text("Custom dialog: OK");
                }
            });
            dialog.present_within(button.upcast_ref::<Widget>());
        });

        window.present();
    });
    app.run()
}
