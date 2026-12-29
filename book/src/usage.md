# Usage

## Adding the crate

```toml
[dependencies]
smearor-dialog = "0.1"
```

Optional integrations stay off until you name the feature - features
are named after the dependency they enable:

```toml
[dependencies]
smearor-dialog = { version = "0.1", features = ["adwaita", "smearor-commons-color"] }
```

## Hosting dialogs

Wrap the content once - typically the window's child, but any widget
subtree works (a floating-board card, a panel):

```rust
let overlay = smearor_dialog::SmearorOverlay::new();
overlay.set_child(Some(&content));
window.set_child(Some(&overlay));
```

Any widget inside can now present dialogs:

```rust
let dialog = smearor_dialog::SmearorDialog::with_child(&content);
dialog.present_within(&some_widget); // false when no overlay ancestor
dialog.connect_closed(|_| { /* … */ });
```

`present_within` returns `false` when `widget` has no `SmearorOverlay`
ancestor - the drop-ins use that to fall back to their native
toplevels.

## Trying it

```sh
cargo run --example interactive_demo
cargo run --example interactive_demo --features adwaita
```

The demo window exercises every picker plus a `SmearorDialog` with
custom content.

## Cargo features

- `adwaita` - the pickers' header strip switches from `GtkHeaderBar`
  to `adw::HeaderBar` + `adw::WindowTitle` (slim `default-decoration`
  variant). The crate re-exports `smearor_dialog::adw` so consumers
  can call `adw::init()` (or use an `adw::Application`) without
  pinning the libadwaita version.
- `smearor-commons-color` - `Color<f32>` accessors
  (`with_color`/`color`/`set_color`) on `SmearorColorSwatch`,
  `SmearorColorDialogButton` and `SmearorColorPicker`, bridging
  [`smearor-commons-color`](https://github.com/smearor/smearor-commons)'s
  `Color<T>` to the `rgba` property.
