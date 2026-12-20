//! A requested value change and the reason for it.
//!
//! Every component reports changes as a [`Change`] instead of writing the value itself.
//! The caller owns the value (egui's `&mut T`), so a change can be applied, rewritten or
//! ignored; the next frame's props carry whatever the caller decided (Zag's controlled rule,
//! Base UI's `eventDetails.reason`, Downshift's `stateReducer`; PLAN.md D4).

/// A value change a component asks for, with why it happened.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change<T, R> {
    /// The value the component wants.
    pub value: T,
    /// What caused it.
    pub reason: R,
}

impl<T, R> Change<T, R> {
    /// A change to `value` caused by `reason`.
    pub fn new(value: T, reason: R) -> Self {
        Self { value, reason }
    }
}
