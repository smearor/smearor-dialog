# Styling

## CSS nodes

| Selector | Widget | Notes |
|----------|--------|-------|
| `smearor-overlay` | `SmearorOverlay` | The host area. |
| `smearor-dialog` | `SmearorDialog` | Dialog container (unstyled by default). |
| `smearor-dialog-backdrop` | `SmearorDialogBackdrop` | The dim layer. Default: `alpha(black, 0.4)`. |
| `popover` `.background` | `SmearorDialogSurface` | GTK's own popover node names - see below. |
| `popover.background > contents` | `SmearorDialogContents` | Inner content box. |
| `smearor-color-swatch` | `SmearorColorSwatch` | The color chip inside the color button. |
| `smearor-color-picker` | `SmearorColorPicker` | Picker root. |
| `smearor-font-picker` | `SmearorFontPicker` | Picker root. |
| `smearor-file-picker` | `SmearorFilePicker` | Picker root. |

Action buttons carry `suggested-action` for the suggested accept
button in footers and custom-accept headers.

## Why `popover` + `contents`

The surface deliberately reuses GTK's own node names instead of
`smearor-dialog-surface`: both Adwaita and the GTK default theme style
`popover > contents` / `popover.background > contents`. By carrying
the same contract, dialogs get the native popover look - background,
border, rounding, shadow - with zero custom CSS. Renaming the nodes
would lose exactly that.

## Theme override order

The crate's default stylesheet is installed once per process
(`ensure_default_css`) at `STYLE_PROVIDER_PRIORITY_FALLBACK` - the
lowest priority GTK offers. Every theme stylesheet and every consumer
provider therefore wins by default:

```css
/* Example: lighter backdrop, wider surface border */
smearor-dialog-backdrop {
    background-color: alpha(black, 0.25);
}
```

Only when nothing else styles a node does the crate's fallback apply
(currently just the backdrop dim).
