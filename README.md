# smearor-dialog

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/smearor-dialog)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![GTK4](https://img.shields.io/badge/GTK4-v4__12-dc0073.svg)](https://gtk-rs.org/gtk4-rs/stable/latest/docs/gtk4/)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Book](https://img.shields.io/badge/book-mdBook-89fc00.svg)](https://smearor.github.io/smearor-dialog/book/)
[![Docs](https://img.shields.io/badge/docs-rustdoc-04e762.svg)](https://smearor.github.io/smearor-dialog/docs/)

In-window modal dialogs for GTK4.

`SmearorOverlay` is the dialog host: placed around a window's (or
dialog's) content, it hands an overlay area to `SmearorDialog`
instances that cover it with a dimming backdrop and a centered surface -
the in-window equivalent of a modal toplevel. Because the dialog is a
regular widget inside the same tree it follows whatever transformation
ancestors apply - most notably `smearor-wrot-rotation`'s
`RotationWidget`.

<p align="center">
  <img src="book/src/architecture/img/layers.svg" alt="Backdrop dims the whole overlay area, the dialog surface centers at natural size" width="85%">
</p>

Drop-in replacements for GTK4's async dialog family:

- `SmearorColorDialogButton` replaces `Gtk.ColorDialogButton`:
  presents a `GtkColorChooserWidget` instead of the separate
  `GtkColorChooserDialog` toplevel `Gtk.ColorDialog` opens.
- `SmearorFontDialogButton` replaces `Gtk.FontDialogButton`:
  presents a `GtkFontChooserWidget`.
- `SmearorFileDialog` replaces `Gtk.FileDialog`: presents a
  `GtkFileChooserWidget` with the same callback/future API (`open`,
  `save`, `select_folder`, `*_multiple`, `*_future`).

<p align="center">
  <img src="book/src/pickers/img/color.svg" alt="A color dialog button presenting the in-window GtkColorChooserWidget" width="85%">
</p>

<p align="center">
  <img src="book/src/pickers/img/file.svg" alt="File chooser with sidebar, path bar, file list and image preview pane" width="85%">
</p>

Each drop-in falls back to its native toplevel counterpart when the
parent is not inside a `SmearorOverlay` host. See `PATCHING.md` for
the per-dialog patching recipes.

The picker contents are also available standalone - `SmearorColorPicker`,
`SmearorFontPicker`, `SmearorFilePicker`, `SmearorAlertPicker`,
`SmearorTextPicker` - for hosts that supply their
own chrome: a floating-board `Card` embedding the picker via
`FloatingBoard::add_dialog_card`, say. Each mirrors its live selection
(`rgba`/`font-desc`, `file()`/`files()` on `activated`), emits
`activated`/`cancelled`, and drops the `DialogHeader` for a footer
action row when `show-header` is off.

<p align="center">
  <img src="book/src/pickers/img/alert.svg" alt="Alert picker: title, body and id-keyed response buttons" width="75%">
</p>

<p align="center">
  <img src="book/src/pickers/img/text.svg" alt="Text picker: a single-line entry with Cancel and Accept actions" width="75%">
</p>

<p align="center">
  <img src="book/src/pickers/img/card-host.svg" alt="A picker embedded in a floating-board card - the card supplies the chrome" width="85%">
</p>

## Usage

Wrap the content once:

```rust
let overlay = smearor_dialog::SmearorOverlay::new();
overlay.set_child(Some(&content));
window.set_content(Some(&overlay));
```

then any widget inside can present dialogs:

```rust
let dialog = smearor_dialog::SmearorDialog::with_child(&content);
dialog.present_within(&some_widget); // false when no overlay ancestor
dialog.connect_closed(|_| { /* … */ });
```

## Cargo features

- `adwaita` - the picker dialogs' header strip switches from
  `GtkHeaderBar` to `adw::HeaderBar` + `adw::WindowTitle` (slim
  `default-decoration` variant). The crate re-exports
  `smearor_dialog::adw` so consumers can call `adw::init()` (or use an
  `adw::Application`) without pinning the libadwaita version.
- `smearor-commons-color` - `Color<f32>` accessors
  (`with_color`/`color`/`set_color`) on `SmearorColorSwatch` and
  `SmearorColorDialogButton`, bridging
  [`smearor-commons-color`](https://github.com/smearor/smearor-commons)'s
  `Color<T>` to the `rgba` property.

## License

MIT
