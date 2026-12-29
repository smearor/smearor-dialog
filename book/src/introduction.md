# Introduction

`smearor-dialog` provides in-window modal dialogs for GTK4. Instead of
opening a separate toplevel window, a `SmearorDialog` presents inside a
`SmearorOverlay` ancestor: a dimming backdrop plus a centered surface
styled like a `GtkPopover`.

The motivation is the Smearor tabletop stack: boards rotate, scale and
fade their content (`smearor-wrot-rotation`,
`smearor-translucency`, floating-board cards). A native
`Gtk.AlertDialog` or `Gtk.FileDialog` opens a second toplevel that
ignores all of that - it stays upright and opaque while the card it
belongs to turns underneath. An in-window dialog follows every
transform its ancestors apply.

```mermaid
graph TB
    subgraph window["ApplicationWindow"]
        subgraph overlay["SmearorOverlay"]
            content["app content"]
            subgraph dialog["SmearorDialog"]
                backdrop["backdrop (dims the area)"]
                surface["surface (centered, popover-style)"]
            end
        end
    end
```

## Two presentation modes

- **In a host** - `SmearorDialog::present_within` presents modally in
  the nearest `SmearorOverlay` ancestor: the backdrop dims the host
  area and blocks its input until the dialog closes. The host can be
  a whole window or a single widget subtree (a floating-board card).
- **As content** - the standalone pickers (`SmearorColorPicker`,
  `SmearorFontPicker`, `SmearorFilePicker`) embed into any chrome:
  with `show-header` off the dialog's title bar drops to a footer
  action row, and `activated`/`cancelled` signals tell the host when
  to close. On a `FloatingBoard` this is
  `FloatingBoard::add_dialog_card` - the dialog *is* a non-modal card.

## Drop-in pickers

| GTK4 native              | `smearor-dialog`              | Chooser widget           |
|--------------------------|-------------------------------|--------------------------|
| `Gtk.ColorDialogButton`  | `SmearorColorDialogButton`    | `GtkColorChooserWidget`  |
| `Gtk.FontDialogButton`   | `SmearorFontDialogButton`     | `GtkFontChooserWidget`   |
| `Gtk.FileDialog`         | `SmearorFileDialog`           | `GtkFileChooserWidget`   |

Each drop-in falls back to its native toplevel counterpart when the
parent is not inside a `SmearorOverlay` host, so patched widgets keep
working everywhere.
