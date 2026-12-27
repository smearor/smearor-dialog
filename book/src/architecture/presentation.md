# Presentation

## `SmearorDialog`

```rust
let dialog = SmearorDialog::with_child(&content); // or ::new() + set_child
if !dialog.present_within(&anchor_widget) {
    // no SmearorOverlay ancestor - present a native toplevel instead
}
dialog.connect_closed(|_| { /* … */ });
```

```mermaid
flowchart TD
    present["present_within(widget)"] --> find{"SmearorOverlay::find(widget)<br/>walks up ancestors"}
    find -->|found| add["overlay.add_dialog(dialog)<br/>backdrop + centered surface"]
    find -->|none| native["native toplevel fallback<br/>(GtkFileDialog, GtkFontDialog, GtkColorDialog)"]
    add --> close{"close()"}
    close --> emit["emit 'closed'<br/>backdrop click / Escape honor 'can-close'"]
```

- `can-close` (default `true`) gates dismissal by backdrop click or
  Escape - programmatic `close()` always works.
- `closed` fires once per `close()`, regardless of the trigger.
- `SmearorOverlay::add_dialog`/`remove_dialog` manage the dialog list
  directly when you drive the lifecycle yourself.

## Picker signals

The pickers report results through the `activated`/`cancelled`
contract - the host decides what to close:

```mermaid
sequenceDiagram
    participant User
    participant Picker
    participant Host
    User->>Picker: _Select / activate entry
    Picker->>Host: activated (result mirrored on a property)
    Host->>Picker: close host (dialog/card)
    User->>Picker: _Cancel
    Picker->>Host: cancelled
    Host->>Picker: close host (dialog/card)
```

The drop-ins wire this internally: `SmearorColorDialogButton` closes
its `SmearorDialog` on `activated`/`cancelled`; a floating-board card
closes via `FloatingBoard::add_dialog_card`. See
[Embedding](../pickers/embedding.md).
