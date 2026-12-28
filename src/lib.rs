//! In-window modal dialogs for GTK4.
//!
//! [`SmearorOverlay`] is the dialog host: placed around a window's (or
//! dialog's) content, it hands an overlay area to [`SmearorDialog`]
//! instances that cover it with a dimming
//! backdrop and a centered surface - the in-window equivalent of a
//! modal toplevel. Because the dialog is a regular widget inside the
//! same tree it follows whatever transformation ancestors apply - most
//! notably `smearor_wrot_rotation::RotationWidget`.
//!
//! Drop-in replacements for GTK4's async dialog family:
//!
//! - [`SmearorColorDialogButton`] replaces `Gtk.ColorDialogButton`:
//!   presents a `GtkColorChooserWidget` instead of the separate
//!   `GtkColorChooserDialog` toplevel `Gtk.ColorDialog` opens.
//! - [`SmearorFontDialogButton`] replaces `Gtk.FontDialogButton`:
//!   presents a `GtkFontChooserWidget`.
//! - [`SmearorFileDialog`] replaces `Gtk.FileDialog`: presents a
//!   `GtkFileChooserWidget` with the same callback/future API
//!   (`open`, `save`, `select_folder`, `*_multiple`, `*_future`).
//!
//! Each drop-in falls back to its native toplevel counterpart when
//! the parent is not inside a [`SmearorOverlay`] host.

mod alert_picker;
mod backdrop;
mod color_button;
mod color_picker;
mod contents;
mod css;
mod dialog;
mod file_dialog;
mod file_picker;
mod font_button;
mod font_picker;
mod header;
mod imp;
mod l10n;
mod labels;
mod overlay;
pub mod property_name;
pub mod signal_name;
mod surface;
mod swatch;
#[cfg(test)]
mod test_support;
mod text_picker;

pub use alert_picker::ResponseAppearance;
pub use alert_picker::SmearorAlertPicker;
pub use color_button::SmearorColorDialogButton;
pub use color_picker::SmearorColorPicker;
pub use dialog::SmearorDialog;
pub use file_dialog::SmearorFileDialog;
pub use file_picker::SmearorFilePicker;
pub use font_button::SmearorFontDialogButton;
pub use font_picker::SmearorFontPicker;
pub use overlay::SmearorOverlay;
pub use swatch::SmearorColorSwatch;
pub use text_picker::SmearorTextPicker;

/// libadwaita, re-exported for consumers building with the `adwaita`
/// feature so they can call `adw::init()` without depending on the
/// exact libadwaita version this crate builds against.
#[cfg(feature = "adwaita")]
pub use libadwaita as adw;
