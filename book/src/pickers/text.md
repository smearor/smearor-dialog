# Text

## `SmearorTextPicker`

A single-line text input - "save as" or "rename" prompts.

![Entry with focus ring and the footer actions](img/text.svg)

`text` mirrors the entry live while typing, so an `activated` handler
reads the confirmed value straight from the property - Enter inside
the entry activates the default response like a native dialog.

```rust
let picker = SmearorTextPicker::with_content("Save as", "Fauna");
picker.set_placeholder_text(Some("Profile name"));
picker.connect_activated(|picker| {
    let name = picker.text();
});
```

Properties: `title`, `text` (mirrors the entry live - read it from
`activated` handlers for the confirmed value), `placeholder-text`,
`requires-text` (default `true`: an empty entry keeps the accept
button insensitive).

`activated` fires on accept or the entry's `activate` (Enter),
`cancelled` on `_Cancel` - the host decides what to close.
