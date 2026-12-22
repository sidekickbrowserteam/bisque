use proptest::prelude::*;

use super::*;
use crate::collection::Item;
use crate::listbox::Key as L;
use crate::selection::SelectionBehavior;

struct T {
    tags: Collection<usize>,
    mode: SelectionMode,
    actions: bool,
    removable: bool,
    selection: Selection<usize>,
    group: Tags<usize>,
}

fn tags(n: usize, off: &[usize]) -> Collection<usize> {
    Collection::new((0..n).map(|i| Item::new(i, format!("Tag {i}")).disabled(off.contains(&i))).collect())
}

impl T {
    fn new(n: usize, off: &[usize]) -> Self {
        let mut t =
            T { tags: tags(n, off), mode: SelectionMode::Multiple, actions: false, removable: true, selection: Selection::new(), group: Tags::default() };
        t.focus_in();
        t
    }

    fn with<R>(&mut self, f: impl FnOnce(&mut Tags<usize>, &Props<'_, usize>, &mut Selection<usize>) -> R) -> R {
        let selection = SelectionConfig { mode: self.mode, behavior: SelectionBehavior::Toggle, disallow_empty: false };
        let props = Props { tags: &self.tags, selection, actions: self.actions, removable: self.removable, wrap: Wrap::Wrap };
        f(&mut self.group, &props, &mut self.selection)
    }

    fn focus_in(&mut self) {
        self.with(|g, p, s| {
            g.sync(p);
            g.focus_in(p, s);
        });
    }

    fn key(&mut self, key: Key) -> Outcome<usize> {
        self.with(|g, p, s| g.key(p, s, key, Modifiers::default()))
    }

    /// Take the removed tags out, as an app does.
    fn take(&mut self, removed: &[usize]) {
        self.tags = Collection::new(self.tags.items().iter().filter(|t| !removed.contains(&t.key)).cloned().collect());
        self.with(|g, p, _| g.sync(p));
    }

    fn at(&self) -> Option<usize> {
        self.group.active().copied()
    }
}

#[test]
fn react_aria_moving_goes_round_and_skips_disabled_tags() {
    let mut t = T::new(4, &[0]);
    assert_eq!(t.at(), Some(1));
    t.key(Key::List(L::Prev));
    assert_eq!(t.at(), Some(3));
    t.key(Key::List(L::Next));
    assert_eq!(t.at(), Some(1));
}

#[test]
fn react_aria_removing_goes_to_the_next_tag_else_the_one_before() {
    let mut t = T::new(3, &[]);
    t.key(Key::List(L::Next));
    let out = t.key(Key::Remove);
    assert_eq!((out.handled, out.removed.as_slice()), (true, &[1][..]));
    assert_eq!(t.at(), Some(1), "until it is gone");
    t.take(&out.removed);
    assert_eq!(t.at(), Some(2));
    let out = t.key(Key::Remove);
    t.take(&out.removed);
    assert_eq!(t.at(), Some(0));
    let out = t.key(Key::Remove);
    t.take(&out.removed);
    assert_eq!((t.at(), t.key(Key::Remove).handled), (None, false));
}

#[test]
fn react_aria_a_selected_tag_takes_all_selected_ones_along() {
    let mut t = T::new(5, &[]);
    t.selection = Selection::from_keys([4, 0, 2]);
    assert_eq!(t.key(Key::Remove).removed, [0, 2, 4]);
    let mut t = T::new(5, &[]);
    t.selection = Selection::from_keys([2, 4]);
    t.with(|g, p, _| g.activate(p, &1));
    assert_eq!(t.key(Key::Remove).removed, [1], "not a selected one");
    let one = t.with(|g, p, _| g.remove(p, &2));
    assert_eq!(one.removed, [2], "a button removes its own");
}

#[test]
fn several_removals_before_the_tags_change_take_one_after_the_other() {
    let mut t = T::new(4, &[2]);
    let removed: Vec<usize> = (0..5).flat_map(|_| t.key(Key::Remove).removed).collect();
    assert_eq!(removed, [0, 1, 3], "never the disabled one, never one twice");
    assert!(t.with(|g, p, _| g.is_empty(p)));
    let mut t = T::new(4, &[]);
    t.key(Key::Remove);
    t.key(Key::List(L::Next));
    assert_eq!(t.at(), Some(2), "from the tag that is in its place");
}

#[test]
fn a_second_removal_before_the_tags_change_takes_the_next_not_the_previous() {
    let mut t = T::new(5, &[]);
    t.key(Key::List(L::Next));
    t.key(Key::List(L::Next));
    assert_eq!(t.key(Key::Remove).removed, [2]);
    assert_eq!(t.key(Key::Remove).removed, [3]);
    assert_eq!(t.key(Key::Remove).removed, [4]);
    assert_eq!(t.key(Key::Remove).removed, [1], "none after it: the one before");
}

#[test]
fn an_app_that_keeps_the_tag_keeps_it_current() {
    let mut t = T::new(3, &[]);
    t.key(Key::Remove);
    t.take(&[]);
    assert_eq!((t.at(), t.key(Key::Remove).removed.as_slice()), (Some(0), &[0][..]));
}

#[test]
fn react_aria_nothing_is_removed_from_disabled_tags_or_a_fixed_group() {
    let mut t = T::new(2, &[0, 1]);
    assert_eq!((t.at(), t.key(Key::Remove)), (None, Outcome::default()));
    assert_eq!(t.with(|g, p, _| g.remove(p, &1)), Outcome::default());
    let mut t = T::new(2, &[]);
    t.removable = false;
    assert_eq!(t.key(Key::Remove), Outcome::default());
    assert_eq!(t.with(|g, p, _| g.remove(p, &1)), Outcome::default());
}

#[test]
fn space_and_enter_are_left_alone_where_a_press_does_nothing() {
    let mut t = T::new(2, &[]);
    t.mode = SelectionMode::None;
    assert_eq!((t.key(Key::List(L::Space)), t.key(Key::List(L::Enter))), (Outcome::default(), Outcome::default()));
    let press = |t: &mut T| t.with(|g, p, s| g.press(p, s, &1, PointerType::Mouse, Modifiers::default(), false));
    assert_eq!((press(&mut t).action, t.at()), (None, Some(1)), "it only becomes current");
    t.actions = true;
    assert_eq!((press(&mut t).action, t.key(Key::List(L::Enter)).action), (Some(1), Some(1)));
}

#[test]
fn the_last_tag_is_the_last_usable_one() {
    let mut t = T::new(4, &[3]);
    let last = |t: &mut T| t.with(|g, p, _| g.is_last(p));
    assert!(!last(&mut t));
    t.with(|g, p, _| g.activate(p, &2));
    assert!(last(&mut t));
}

proptest! {
    /// Whatever is pressed, only usable tags are removed, none twice, and while one is left there
    /// is a current one.
    #[test]
    fn any_keys_remove_only_what_can_go(
        n in 0usize..7,
        off in prop::collection::vec(0usize..7, 0..4),
        steps in prop::collection::vec((0usize..8, any::<bool>()), 1..40),
    ) {
        let mut t = T::new(n, &off);
        let mut removed: Vec<usize> = Vec::new();
        for (what, apply) in steps {
            let keys = [L::Next, L::Prev, L::Home, L::End, L::Space, L::SelectAll, L::Escape];
            let out = t.key(keys.get(what).map_or(Key::Remove, |k| Key::List(*k)));
            for k in &out.removed {
                prop_assert!(!off.contains(k) && !removed.contains(k), "{} again or disabled", k);
            }
            removed.extend(&out.removed);
            if apply {
                t.take(&removed);
                prop_assert_eq!(t.at().is_some(), t.tags.items().iter().any(|i| !i.disabled));
            }
            prop_assert!(t.at().is_none_or(|k| !t.tags.item(&k).unwrap().disabled));
        }
    }
}
