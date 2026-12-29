# Alert

## `SmearorAlertPicker`

The `AdwAlertDialog` counterpart - a title and body message over a
row of id-keyed response buttons. There is no drop-in variant: an
alert has no result widget to put on a button.

![Title, body and the response row](img/alert.svg)

Every button carries a caller-chosen id, not a fixed enum - the
clicked id lands in `response` before `activated` fires, so the
handler dispatches on the id instead of guessing from labels.

```rust
let picker = SmearorAlertPicker::with_content("Delete photo card?", "The card leaves the desk.");
picker.add_response("cancel", "_Cancel");
picker.add_response("delete", "_Delete");
picker.set_response_appearance("delete", ResponseAppearance::Destructive);
picker.set_default_response(Some("delete"));
picker.set_close_response(Some("cancel"));
picker.connect_activated(|picker| {
    let id = picker.response(); // Some("delete")
});
```

Properties: `title`, `body`, `body-use-markup` (Pango markup in the
body), `response` (the clicked response's id, `None` before).

- `add_response(id, label)` - appends a button, rendered in call
  order. Mnemonics (`_`) work as usual.
- `set_response_appearance(id, appearance)` - `Default` /
  `Suggested` / `Destructive` (`AdwResponseAppearance` mapping onto
  the same CSS classes).
- `set_default_response(id)` - the Enter default: while the picker
  is mapped it becomes the toplevel's default widget.
- `set_close_response(id)` - the dismiss response: its click emits
  `cancelled` instead of `activated`, like the header's `_Cancel`.
