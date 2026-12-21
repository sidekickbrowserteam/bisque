//! Two- and three-state toggles (checkbox, switch, toggle button).

/// A checkbox's state. `Mixed` is the "some of the children are checked" state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Checked {
    /// Not checked.
    #[default]
    False,
    /// Checked.
    True,
    /// Indeterminate.
    Mixed,
}

impl Checked {
    /// The state after one activation: checked becomes unchecked, and both unchecked and mixed
    /// become checked (APG checkbox; React Aria `useToggleState`).
    pub fn toggled(self) -> Self {
        match self {
            Self::True => Self::False,
            Self::False | Self::Mixed => Self::True,
        }
    }
}

impl From<bool> for Checked {
    fn from(checked: bool) -> Self {
        if checked {
            Self::True
        } else {
            Self::False
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mixed_goes_to_checked() {
        assert_eq!(Checked::Mixed.toggled(), Checked::True);
        assert_eq!(Checked::True.toggled(), Checked::False);
        assert_eq!(Checked::False.toggled(), Checked::True);
    }
}
