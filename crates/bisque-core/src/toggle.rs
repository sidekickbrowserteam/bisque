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

/// "Select all": one checkbox for several (APG mixed checkbox; Base UI `useCheckboxGroupParent`).
///
/// It goes round: all, none, and the mix there was before, if there was one. Locked ones keep
/// their state, and only the others count for what comes next. Any other change starts it anew.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct All {
    /// The mix to come back to.
    mix: Vec<bool>,
    /// How this left the values, or saw them last.
    last: Vec<bool>,
}

impl All {
    /// What the one checkbox shows.
    pub fn state(values: &[bool]) -> Checked {
        match values.iter().filter(|v| **v).count() {
            0 => Checked::False,
            n if n == values.len() => Checked::True,
            _ => Checked::Mixed,
        }
    }

    /// Call every frame: a change that isn't its own gives it a new mix to come back to.
    pub fn sync(&mut self, values: &[bool]) {
        if self.last != values {
            self.last = values.to_vec();
            self.mix = values.to_vec();
        }
    }

    /// It was pressed. `locked`: which can't be changed (missing ones can). Says whether anything
    /// changed.
    pub fn press(&mut self, values: &mut [bool], locked: &[bool]) -> bool {
        self.sync(values);
        let open: Vec<usize> = (0..values.len()).filter(|i| !locked.get(*i).copied().unwrap_or(false)).collect();
        let all = open.iter().all(|i| values[*i]);
        let none = !open.iter().any(|i| values[*i]);
        let mixed = |on: usize| on > 0 && on < open.len();
        let back = none && mixed(open.iter().filter(|i| self.mix[**i]).count());
        for i in open {
            values[i] = !all && (!back || self.mix[i]);
        }
        let changed = self.last != values;
        self.last = values.to_vec();
        changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cycle(from: &[bool], locked: &[bool], presses: usize) -> Vec<Vec<bool>> {
        let (mut all, mut v) = (All::default(), from.to_vec());
        (0..presses)
            .map(|_| {
                all.press(&mut v, locked);
                v.clone()
            })
            .collect()
    }

    const T: bool = true;
    const F: bool = false;

    #[test]
    fn all_goes_from_a_mix_to_all_none_and_back() {
        assert_eq!(cycle(&[T, F, F], &[], 4), [[T, T, T], [F, F, F], [T, F, F], [T, T, T]]);
        assert_eq!(cycle(&[F, F, F], &[], 3), [[T, T, T], [F, F, F], [T, T, T]], "no mix to come back to");
        assert_eq!(cycle(&[T, T], &[], 2), [[F, F], [T, T]]);
        assert_eq!(All::state(&[T, F]), Checked::Mixed);
        assert_eq!((All::state(&[T, T]), All::state(&[F]), All::state(&[])), (Checked::True, Checked::False, Checked::False));
    }

    #[test]
    fn all_leaves_locked_ones_and_goes_on_around_them() {
        assert_eq!(cycle(&[F, F, F], &[T], 2), [[F, T, T], [F, F, F]]);
        assert_eq!(cycle(&[T, F, F], &[T], 3), [[T, T, T], [T, F, F], [T, T, T]], "only the locked one is as unchecked as it gets");
        assert_eq!(cycle(&[T, T, F], &[T], 3), [[T, T, T], [T, F, F], [T, T, F]]);
        assert_eq!(cycle(&[T, F], &[T, T], 2), [[T, F], [T, F]]);
        assert!(!All::default().press(&mut [T, F], &[T, T]));
        assert!(!All::default().press(&mut [], &[]));
    }

    #[test]
    fn all_starts_anew_after_any_other_change() {
        let (mut all, mut v) = (All::default(), vec![T, F, F]);
        all.press(&mut v, &[]);
        all.press(&mut v, &[]);
        // One is checked and unchecked again.
        all.sync(&[F, F, T]);
        all.sync(&v);
        all.press(&mut v, &[]);
        assert_eq!(v, [T, T, T], "that mix is forgotten");
        // Checked by hand, then one more item.
        let (mut all, mut v) = (All::default(), vec![T, F, F]);
        all.press(&mut v, &[]);
        v[0] = F;
        all.press(&mut v, &[]);
        all.press(&mut v, &[]);
        all.press(&mut v, &[]);
        assert_eq!(v, [F, T, T]);
        v.push(F);
        all.press(&mut v, &[]);
        assert_eq!(v, [T, T, T, T]);
        v.truncate(1);
        all.press(&mut v, &[]);
        assert_eq!(v, [F]);
    }

    #[test]
    fn all_may_be_locked_and_unlocked_between_presses() {
        let (mut all, mut v) = (All::default(), vec![F, F, F]);
        all.press(&mut v, &[T]);
        assert_eq!(v, [F, T, T]);
        all.press(&mut v, &[]);
        assert_eq!(v, [T, T, T], "the one unlocked now is checked too");
        all.press(&mut v, &[F, T]);
        assert_eq!(v, [F, T, F]);
    }

    #[test]
    fn mixed_goes_to_checked() {
        assert_eq!(Checked::Mixed.toggled(), Checked::True);
        assert_eq!(Checked::True.toggled(), Checked::False);
        assert_eq!(Checked::False.toggled(), Checked::True);
    }
}
