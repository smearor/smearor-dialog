# Font

## `SmearorFontDialogButton`

Drop-in for `Gtk.FontDialogButton`: presents a
`GtkFontChooserWidget` in a `SmearorDialog`. Falls back to the native
`Gtk.FontDialog` toplevel without an overlay ancestor.

```rust
let button = SmearorFontDialogButton::new();
button.connect_font_desc_notify(|button| {
    let desc = button.font_desc();
});
```

- `font-desc` — the selected `PangoFontDescription` (drop-in
  compatible).
- `level` — `GtkFontLevel`: family / face / font / features; mapped
  onto the chooser's `FontChooserLevel` mask.
- `language` — `PangoLanguage` string for font selection.
- `use-features` — offer OpenType feature selection.

## `SmearorFontPicker`

The dialog's content as a standalone widget - see
[Embedding](./embedding.md). `font-desc` mirrors the chooser's live
selection; activating a font in the list (double click, Enter) emits
`activated` immediately.
