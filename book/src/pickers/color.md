# Color

## `SmearorColorDialogButton`

Drop-in for `Gtk.ColorDialogButton`: a button showing the current
color (`SmearorColorSwatch`) that presents a `GtkColorChooserWidget`
in a `SmearorDialog`. Falls back to the native `Gtk.ColorDialog`
toplevel without an overlay ancestor.

![Button presenting the in-window color chooser](img/color.svg)

The dialog wraps the full GTK chooser - color plane, hue slider and
swatch preview - as the contents of an overlay dialog, so picking a
color dims and rotates along with the desk instead of popping a
separate toplevel.

```rust
let button = SmearorColorDialogButton::new();
button.set_rgba(RGBA::new(0.3, 0.5, 0.9, 1.0));
button.connect_rgba_notify(|button| {
    let color = button.rgba();
});
```

- `rgba` - the selected color, `GdkRGBA` like the native button
  (drop-in compatible).
- `with_color`/`color`/`set_color` - `Color<f32>` accessors behind
  `smearor-commons-color` (lossless both ways: `GdkRGBA` stores `f32`).

## `SmearorColorSwatch`

The little color chip, public for custom chrome. `rgba` property,
CSS node `smearor-color-swatch`.

## `SmearorColorPicker`

The dialog's content as a standalone widget - see
[Embedding](./embedding.md).
