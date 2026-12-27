# Widget Anatomy

Five widgets make up a presented dialog; each owns one concern.

![Widget tree](img/widget-tree.svg)

| Widget | CSS node | Role |
|--------|----------|------|
| `SmearorOverlay` | `smearor-overlay` | The host. Measures and allocates presented dialogs over its `child`. |
| `SmearorDialog` | `smearor-dialog` | The dialog container: owns the backdrop, the surface, `child`, `can-close` and the `closed` signal. |
| `SmearorDialogBackdrop` | `smearor-dialog-backdrop` | Covers the whole overlay area: dims it, swallows input, closes on click when `can-close`. |
| `SmearorDialogSurface` | `popover` (+ `.background`) | The centered card the content sits on. Carries GTK's popover node names on purpose - see [Styling](./styling.md). |
| `SmearorDialogContents` | `contents` | The inner box receiving `child` - same contract as `GtkPopover`'s own contents node. |

Both `surface` and `contents` are created lazily the first time a
`child` is set, so an empty `SmearorDialog` costs nothing.

## Layering

![Layers](img/layers.svg)

The overlay stacks children in insertion order: the consumer's content
first, then each presented dialog on top. Within a dialog, the
backdrop fills the entire overlay allocation while the surface gets
its natural size, centered.
