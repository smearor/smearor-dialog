# Embedding

The standalone pickers decouple *what the dialog contains* from *how
it is presented*. `SmearorDialog` uses them one way; any other chrome
can reuse them directly.

![Picker inside a floating-board card](img/card-host.svg)

## The contract

| Member | Meaning |
|--------|---------|
| `show-header` (default `true`) | `true`: the picker carries the `DialogHeader` title bar. `false`: the actions drop into a footer row - the host supplies the title. |
| `activated` signal | Selection confirmed (`_Select`, or activating an entry). The result is readable right away. |
| `cancelled` signal | `_Cancel` pressed. |
| result | `rgba` / `font-desc` mirror the live selection (preview while picking); the file picker exposes `file()`/`files()` on `activated`, the alert picker `response`, the text picker `text`. |

## Cards on a `FloatingBoard`

`FloatingBoard::add_dialog_card(content, config)` hosts a dialog as a
non-modal card: it probes the contract - `show-header` off,
`activated`/`cancelled` close the card via `close_card` (veto-capable
through `card-close-request`, honoring `CardConfig::close_action`).

```rust
let picker = SmearorColorPicker::new(&RGBA::new(0.3, 0.5, 0.9, 1.0));
picker.connect_activated(|picker| {
    let color = picker.rgba();
});
let id = board.add_dialog_card(&picker, CardConfig {
    title: Some("ColorDialog".into()),
    ..Default::default()
});
```

```mermaid
flowchart LR
    btn["Pick… button"] --> adc["board.add_dialog_card(picker, config)"]
    adc --> probe{"contract probe"}
    probe -->|"has 'show-header'"| hdr["show-header = false<br/>(footer actions)"]
    probe -->|"has signals"| sig["connect activated / cancelled"]
    adc --> card["non-modal card on the board"]
    sig --> act["close_card(id)"]
```

Unlike `SmearorDialog::present_within` this is non-modal: the card
neither blocks nor dims its siblings, and the card chrome (close
button, minimize) doubles as the in-chrome cancel.

## Custom content

`SmearorDialog::with_child` accepts any widget - the same contract the
pickers use internally:

```rust
let dialog = SmearorDialog::with_child(&my_content);
dialog.present_within(&anchor);
```

Only dialogs whose UI you build yourself can go through this path:
native dialog *services* that own a toplevel (`GtkAlertDialog`,
`GtkPrintDialog`, portal-based choosers) live in other windows and are
not embeddable.
