# smearor-dialog

In-window modal dialogs for GTK4.

`SmearorOverlay` is the dialog host: placed around a window's (or
dialog's) content, it hands an overlay area to `SmearorDialog`
instances that cover it with a dimming backdrop and a centered surface —
the in-window equivalent of a modal toplevel. Because the dialog is a
regular widget inside the same tree it follows whatever transformation
ancestors apply — most notably `smearor-wrot-rotation`'s
`RotationWidget`.

Drop-in replacements for GTK4's async dialog family:

- `SmearorColorDialogButton` replaces `Gtk.ColorDialogButton`:
  presents a `GtkColorChooserWidget` instead of the separate
  `GtkColorChooserDialog` toplevel `Gtk.ColorDialog` opens.
- `SmearorFontDialogButton` replaces `Gtk.FontDialogButton`:
  presents a `GtkFontChooserWidget`.
- `SmearorFileDialog` replaces `Gtk.FileDialog`: presents a
  `GtkFileChooserWidget` with the same callback/future API (`open`,
  `save`, `select_folder`, `*_multiple`, `*_future`).

Each drop-in falls back to its native toplevel counterpart when the
parent is not inside a `SmearorOverlay` host. See `PATCHING.md` for
the per-dialog patching recipes.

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

- `adwaita` — the picker dialogs' header strip switches from
  `GtkHeaderBar` to `adw::HeaderBar` + `adw::WindowTitle` (slim
  `default-decoration` variant). The crate re-exports
  `smearor_dialog::adw` so consumers can call `adw::init()` (or use an
  `adw::Application`) without pinning the libadwaita version.
- `smearor-commons-color` — `Color<f32>` accessors
  (`with_color`/`color`/`set_color`) on `SmearorColorSwatch` and
  `SmearorColorDialogButton`, bridging
  [`smearor-commons-color`](https://github.com/smearor/smearor-commons)'s
  `Color<T>` to the `rgba` property.

## License

MIT
