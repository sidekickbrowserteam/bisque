//! Drag and drop without a pointer (React Aria `DragManager`): from one place to the next where something
//! can be dropped, and to where it came from, round and round.

use crate::geometry::Rect;

/// A place that takes what is dragged.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Target<K> {
    /// Which one.
    pub id: K,
    /// Where it is.
    pub rect: Rect,
}

/// The place under `(x, y)`: of several inside each other, the innermost.
pub fn under<K: Copy>(targets: &[Target<K>], x: f32, y: f32) -> Option<K> {
    let there = targets.iter().filter(|t| t.rect.x <= x && x < t.rect.x + t.rect.width && t.rect.y <= y && y < t.rect.y + t.rect.height);
    there.min_by(|a, b| area(a.rect).total_cmp(&area(b.rect))).map(|t| t.id)
}

/// The place a drag by the keyboard begins with: the innermost that `source` is in, else the nearest one.
pub fn first<K: Copy>(targets: &[Target<K>], source: Rect) -> Option<K> {
    let around = |t: &&Target<K>| {
        let r = t.rect;
        r.x <= source.x && r.y <= source.y && source.x + source.width <= r.x + r.width && source.y + source.height <= r.y + r.height
    };
    let inner = targets.iter().filter(around).min_by(|a, b| area(a.rect).total_cmp(&area(b.rect)));
    let far = |t: &Target<K>| (t.rect.x - source.x).powi(2) + (t.rect.y - source.y).powi(2);
    inner.or_else(|| targets.iter().min_by(|a, b| far(a).total_cmp(&far(b)))).map(|t| t.id)
}

/// Where Tab goes from `now` (`None`: where it came from), or Shift+Tab with `back`: through `order`, then to where
/// it came from if that is still `there`, and on from the start.
pub fn next<K: Copy + PartialEq>(order: &[K], now: Option<K>, back: bool, there: bool) -> Option<K> {
    let end = if back { order.first() } else { order.last() }.copied();
    let start = if back { order.last() } else { order.first() }.copied();
    let Some(at) = now.and_then(|n| order.iter().position(|k| *k == n)) else { return start };
    if now == end {
        return if there { None } else { start };
    }
    order.get(if back { at - 1 } else { at + 1 }).copied()
}

fn area(r: Rect) -> f32 {
    r.width * r.height
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(id: u8, x: f32, y: f32, w: f32, h: f32) -> Target<u8> {
        Target { id, rect: Rect { x, y, width: w, height: h } }
    }

    #[test]
    fn the_innermost_is_under_the_pointer() {
        let targets = [at(1, 0.0, 0.0, 100.0, 100.0), at(2, 10.0, 10.0, 20.0, 20.0), at(3, 200.0, 0.0, 10.0, 10.0)];
        assert_eq!(under(&targets, 15.0, 15.0), Some(2));
        assert_eq!(under(&targets, 50.0, 50.0), Some(1));
        assert_eq!(under(&targets, 100.0, 50.0), None, "the far edge is not in it");
        assert_eq!(under(&targets, 205.0, 5.0), Some(3));
        assert_eq!(under::<u8>(&[], 0.0, 0.0), None);
    }

    #[test]
    fn it_begins_around_the_source_or_near_it() {
        let targets = [at(1, 300.0, 0.0, 10.0, 10.0), at(2, 0.0, 60.0, 10.0, 10.0), at(3, 0.0, 0.0, 50.0, 50.0)];
        let source = |x, y| Rect { x, y, width: 10.0, height: 10.0 };
        assert_eq!(first(&targets, source(5.0, 5.0)), Some(3));
        assert_eq!(first(&targets, source(280.0, 0.0)), Some(1));
        assert_eq!(first(&targets, source(0.0, 90.0)), Some(2));
        let near = [at(4, 0.0, 0.0, 400.0, 400.0), at(5, 215.0, 200.0, 10.0, 10.0)];
        assert_eq!(first(&near, source(200.0, 200.0)), Some(4), "around it wins over nearer");
        assert_eq!(first::<u8>(&[], source(0.0, 0.0)), None);
    }

    #[test]
    fn it_goes_round_by_way_of_the_source() {
        let order = [1, 2, 3];
        let walk = |back, there| {
            let mut now = None;
            (0..5)
                .map(|_| {
                    now = next(&order, now, back, there);
                    now
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(walk(false, true), [Some(1), Some(2), Some(3), None, Some(1)]);
        assert_eq!(walk(true, true), [Some(3), Some(2), Some(1), None, Some(3)]);
        assert_eq!(walk(false, false), [Some(1), Some(2), Some(3), Some(1), Some(2)], "the source is gone");
        assert_eq!(next(&order, Some(9), false, true), Some(1), "one that went");
        assert_eq!(next::<u8>(&[], None, false, true), None);
        assert_eq!(next(&[7], Some(7), false, false), Some(7));
    }
}
