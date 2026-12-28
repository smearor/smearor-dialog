//! Interactive demo: a GTK4 window hosting every picker as an
//! in-window `SmearorDialog` - the dialogs present inside the
//! `SmearorOverlay` wrapping the content instead of opening toplevel
//! windows.
//!
//! Run with `cargo run --example interactive_demo`; add
//! `--features adwaita` for libadwaita dialog chrome.

use glib::UserDirectory;
use glib::home_dir;
use glib::prelude::*;
use glib::user_special_dir;
use gtk4::Align;
use gtk4::Application;
use gtk4::ApplicationWindow;
use gtk4::Box;
use gtk4::Button;
use gtk4::FileChooserAction;
use gtk4::Label;
use gtk4::Orientation;
use gtk4::Widget;
use gtk4::gdk::RGBA;
use gtk4::gio::File;
use gtk4::prelude::*;
use smearor_dialog::ResponseAppearance;
use smearor_dialog::SmearorAlertPicker;
use smearor_dialog::SmearorColorDialogButton;
use smearor_dialog::SmearorDialog;
use smearor_dialog::SmearorFileDialog;
use smearor_dialog::SmearorFilePicker;
use smearor_dialog::SmearorFontDialogButton;
use smearor_dialog::SmearorOverlay;
use smearor_dialog::SmearorTextPicker;
use std::cell::RefCell;
use std::rc::Rc;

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
        // The picker widget directly (no service object): browsing
        // remembers `current_folder` and reopens where the user left
        // off - cancel included.
        let browse_button = Button::with_label("Browse (remembers folder)…");
        // The alert type: body + id-keyed responses.
        let alert_button = Button::with_label("Alert…");
        // The text input: a single-line name prompt.
        let name_button = Button::with_label("Name…");
        // Any widget content can be a dialog.
        let custom_button = Button::with_label("Custom Content…");
        let status = Label::new(Some("Pick something…"));
        status.add_css_class("dim-label");

        for widget in [
            color_button.upcast_ref::<Widget>(),
            font_button.upcast_ref(),
            open_button.upcast_ref(),
            folder_button.upcast_ref(),
            browse_button.upcast_ref(),
            alert_button.upcast_ref(),
            name_button.upcast_ref(),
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
        let last_folder = Rc::new(RefCell::new(Option::<File>::None));
        browse_button.connect_clicked({
            let status = status.clone();
            let last_folder = last_folder.clone();
            move |button| {
                let picker = SmearorFilePicker::new(FileChooserAction::Open);
                picker.set_show_preview(true);
                let start = last_folder
                    .borrow()
                    .clone()
                    .or_else(|| Some(File::for_path(user_special_dir(UserDirectory::Pictures).unwrap_or_else(home_dir))));
                picker.set_initial_folder(start.as_ref());
                let dialog = SmearorDialog::with_child(&picker);
                let remember = {
                    let last_folder = last_folder.clone();
                    move |picker: &SmearorFilePicker| {
                        if let Some(folder) = picker.current_folder() {
                            *last_folder.borrow_mut() = Some(folder);
                        }
                    }
                };
                picker.connect_activated({
                    let dialog = dialog.downgrade();
                    let status = status.clone();
                    let remember = remember.clone();
                    move |picker| {
                        remember(picker);
                        if let Some(dialog) = dialog.upgrade() {
                            dialog.close();
                        }
                        let name = picker.file().map(|file| file.parse_name().to_string()).unwrap_or_else(|| "nothing".to_string());
                        status.set_text(&format!("Opened: {name}"));
                    }
                });
                picker.connect_cancelled({
                    let dialog = dialog.downgrade();
                    let status = status.clone();
                    move |picker| {
                        let browsed = picker.current_folder().map(|folder| folder.parse_name().to_string());
                        remember(picker);
                        if let Some(dialog) = dialog.upgrade() {
                            dialog.close();
                        }
                        status.set_text(&match browsed {
                            Some(folder) => format!("Cancelled; reopens in {folder}"),
                            None => "Cancelled".to_string(),
                        });
                    }
                });
                dialog.present_within(button.upcast_ref::<Widget>());
            }
        });
        alert_button.connect_clicked({
            let status = status.clone();
            move |button| {
                let picker = SmearorAlertPicker::with_content("Delete photo card?", "The card leaves the desk - the photo stays on disk.");
                picker.add_response("cancel", "_Cancel");
                picker.add_response("delete", "_Delete");
                picker.set_response_appearance("delete", ResponseAppearance::Destructive);
                picker.set_default_response(Some("delete"));
                picker.set_close_response(Some("cancel"));
                let dialog = SmearorDialog::with_child(&picker);
                for connect in [true, false] {
                    let dialog = dialog.downgrade();
                    let status = status.clone();
                    if connect {
                        picker.connect_activated(move |picker| {
                            status.set_text(&format!("Alert: {}", picker.response().map(|id| id.to_string()).unwrap_or_default()));
                            if let Some(dialog) = dialog.upgrade() {
                                dialog.close();
                            }
                        });
                    } else {
                        picker.connect_cancelled(move |picker| {
                            status.set_text(&format!(
                                "Alert dismissed: {}",
                                picker.response().map(|id| id.to_string()).unwrap_or_else(|| "cancel".to_string())
                            ));
                            if let Some(dialog) = dialog.upgrade() {
                                dialog.close();
                            }
                        });
                    }
                }
                dialog.present_within(button.upcast_ref::<Widget>());
            }
        });
        name_button.connect_clicked({
            let status = status.clone();
            move |button| {
                let picker = SmearorTextPicker::with_content("Save as", "Fauna");
                picker.set_placeholder_text(Some("Profile name"));
                let dialog = SmearorDialog::with_child(&picker);
                picker.connect_activated({
                    let dialog = dialog.downgrade();
                    let status = status.clone();
                    move |picker| {
                        status.set_text(&format!("Name: {}", picker.text()));
                        if let Some(dialog) = dialog.upgrade() {
                            dialog.close();
                        }
                    }
                });
                picker.connect_cancelled({
                    let dialog = dialog.downgrade();
                    let status = status.clone();
                    move |_| {
                        status.set_text("Name: cancelled");
                        if let Some(dialog) = dialog.upgrade() {
                            dialog.close();
                        }
                    }
                });
                dialog.present_within(button.upcast_ref::<Widget>());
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
