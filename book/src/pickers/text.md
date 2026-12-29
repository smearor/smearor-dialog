# Text

## `SmearorTextPicker`

A single-line text input - "save as" or "rename" prompts.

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
