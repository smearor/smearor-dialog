//! The signal names of the smearor-dialog widgets, shared between the
//! `Signal::builder` declarations and the `connect_closure` /
//! `emit_by_name` call sites. `PspecName` is deliberately not used
//! here: GObject *signal* names are a different contract than
//! *property* names.

/// `activated` - the pickers' confirm signal; the selection is
/// readable through the picker's state afterwards.
pub const ACTIVATED: &str = "activated";
/// `cancelled` - the pickers' cancel action (`_Cancel` in the chrome).
pub const CANCELLED: &str = "cancelled";
/// `closed` - emitted by `SmearorDialog::close` / backdrop dismiss.
pub const CLOSED: &str = "closed";
