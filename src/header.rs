//! `DialogHeader` - the picker dialogs' shared header strip: title
//! plus wired `_Cancel` / accept buttons.
//!
//! The `adwaita` feature swaps the chrome for `adw::HeaderBar` +
//! `adw::WindowTitle` (slim `default-decoration` variant) - same
//! wiring, libadwaita look. Requires `adw::init()` (or an
//! `adw::Application`) in the consumer.

use crate::l10n::l10n;
use crate::labels::Labels;
use glib::prelude::Cast;
use gtk4::Button;
#[cfg(not(feature = "adwaita"))]
use gtk4::HeaderBar;
#[cfg(not(feature = "adwaita"))]
use gtk4::Label;
use gtk4::Widget;
use gtk4::prelude::WidgetExt;
#[cfg(feature = "adwaita")]
use libadwaita::HeaderBar;
#[cfg(feature = "adwaita")]
use libadwaita::WindowTitle;
use smearor_commons_i18n::fl;

/// The header strip the in-window picker dialogs carry.
pub(crate) struct DialogHeader {
    /// The header bar widget; append it to the dialog's content box.
    pub widget: Widget,
    /// The `_Cancel` button; wire it to `SmearorDialog::close`.
    pub cancel: Button,
    /// The accept button (`suggested-action` styled) when
    /// `accept_label` was passed; the file dialog omits it by default -
    /// the chooser's built-in action button already offers the GTK
    /// default label.
    pub accept: Option<Button>,
}

impl DialogHeader {
    /// Builds the picker chrome: title + `_Cancel` (leading) +
    /// optional `accept` (trailing, `suggested-action`).
    pub(crate) fn new(title: &str, accept_label: Option<&str>) -> Self {
        let cancel = Button::with_mnemonic(&fl!(l10n(), Labels::DialogCancel));
        let accept = accept_label.map(|label| {
            let accept = Button::with_mnemonic(label);
            accept.add_css_class("suggested-action");
            accept
        });
        let header = header_bar(title);
        header.pack_start(&cancel);
        if let Some(accept) = accept.as_ref() {
            header.pack_end(accept);
        }
        Self {
            widget: header.upcast(),
            cancel,
            accept,
        }
    }
}

#[cfg(feature = "adwaita")]
fn header_bar(title: &str) -> HeaderBar {
    if !libadwaita::is_initialized() {
        glib::g_debug!(
            "smearor-dialog",
            "the `adwaita` feature is enabled - call `adw::init()` (or use `adw::Application`) for themed styling"
        );
    }
    let header = HeaderBar::new();
    header.set_show_start_title_buttons(false);
    header.set_show_end_title_buttons(false);
    // Real Adwaita *window* titlebars carry `default-decoration`: the
    // stylesheet shrinks them to the slim titlebar variant a dialog
    // wants - a plain `adw::HeaderBar` renders at app-header height.
    header.add_css_class("default-decoration");
    header.set_title_widget(Some(&WindowTitle::new(title, "")));
    header
}

#[cfg(not(feature = "adwaita"))]
fn header_bar(title: &str) -> HeaderBar {
    let header = HeaderBar::new();
    header.set_show_title_buttons(false);
    header.set_title_widget(Some(&Label::new(Some(title))));
    header
}
