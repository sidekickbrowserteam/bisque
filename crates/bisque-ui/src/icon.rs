//! The few small signs the components need, as lines: sharp at any size, in any colour, without a font.
//!
//! The shapes are those of [Lucide](https://lucide.dev) (see `NOTICE`), drawn in a square of 24 by 24.

use egui::{vec2, Painter, Pos2, Rect, Shape, Stroke, Vec2};

/// A sign.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Icon {
    /// Chosen, ticked.
    Check,
    /// Some of them.
    Minus,
    /// Two lines across.
    Plus,
    /// A list opens here.
    ChevronDown,
    /// Something opens to the right.
    ChevronRight,
    /// Something opens to the left.
    ChevronLeft,
    /// Empty it, close it.
    Close,
    /// A password can be read.
    Eye,
    /// It can't.
    EyeOff,
    /// A search.
    Search,
    /// Something is wrong.
    Alert,
    /// It takes a moment.
    More,
}

impl Icon {
    /// All of them.
    pub const ALL: [Self; 12] = [
        Self::Check,
        Self::Minus,
        Self::Plus,
        Self::ChevronDown,
        Self::ChevronRight,
        Self::ChevronLeft,
        Self::Close,
        Self::Eye,
        Self::EyeOff,
        Self::Search,
        Self::Alert,
        Self::More,
    ];

    /// Paints it in the middle of `rect`, `size` points large. A line 1.5 wide suits 16 points.
    pub fn paint(self, painter: &Painter, rect: Rect, size: f32, line: Stroke) {
        let (scale, middle) = (size / 24.0, rect.center());
        let at = |x: f32, y: f32| middle + vec2(x - 12.0, y - 12.0) * scale;
        let open = |points: &[(f32, f32)]| painter.extend(rounded(points.iter().map(|&(x, y)| at(x, y)).collect(), line));
        let circle = |x: f32, y: f32, r: f32| {
            painter.circle_stroke(at(x, y), r * scale, line);
        };
        let dot = |x: f32, y: f32| {
            painter.circle_filled(at(x, y), line.width * 0.6, line.color);
        };
        // The lids of the eye are parts of two circles.
        let above = |from: f32, to: f32| arc(12.0, 15.75, 10.75, from, to);
        let below = |from: f32, to: f32| arc(12.0, 8.25, 10.75, from, to);
        match self {
            Self::Check => open(&[(20.0, 6.0), (9.0, 17.0), (4.0, 12.0)]),
            Self::Minus => open(&[(5.0, 12.0), (19.0, 12.0)]),
            Self::Plus => {
                open(&[(5.0, 12.0), (19.0, 12.0)]);
                open(&[(12.0, 5.0), (12.0, 19.0)]);
            }
            Self::ChevronDown => open(&[(6.0, 9.0), (12.0, 15.0), (18.0, 9.0)]),
            Self::ChevronRight => open(&[(9.0, 6.0), (15.0, 12.0), (9.0, 18.0)]),
            Self::ChevronLeft => open(&[(15.0, 6.0), (9.0, 12.0), (15.0, 18.0)]),
            Self::Close => {
                open(&[(18.0, 6.0), (6.0, 18.0)]);
                open(&[(6.0, 6.0), (18.0, 18.0)]);
            }
            Self::Eye => {
                let lids = [above(-157.6, -22.4), below(22.4, 157.6)].concat();
                painter.add(Shape::closed_line(lids.into_iter().map(|(x, y)| at(x, y)).collect(), line));
                circle(12.0, 12.0, 3.0);
            }
            Self::EyeOff => {
                open(&[above(-96.8, -22.4), below(22.4, 34.7)].concat());
                open(&[below(59.4, 157.6), above(-157.6, -120.7)].concat());
                open(&arc(12.0, 12.0, 3.0, 46.0, 224.0));
                open(&[(2.0, 2.0), (22.0, 22.0)]);
            }
            Self::Search => {
                circle(11.0, 11.0, 8.0);
                open(&[(16.66, 16.66), (21.0, 21.0)]);
            }
            Self::Alert => {
                circle(12.0, 12.0, 10.0);
                open(&[(12.0, 7.5), (12.0, 12.5)]);
                dot(12.0, 16.25);
            }
            Self::More => [5.0, 12.0, 19.0].into_iter().for_each(|x| dot(x, 12.0)),
        }
    }
}

/// Points along a circle, between two angles in degrees (clockwise from the right).
fn arc(x: f32, y: f32, r: f32, from: f32, to: f32) -> Vec<(f32, f32)> {
    let steps = ((to - from).abs() / 12.0).ceil() as usize;
    let angle = |i: usize| (from + (to - from) * i as f32 / steps as f32).to_radians();
    (0..=steps).map(|i| (x + r * angle(i).cos(), y + r * angle(i).sin())).collect()
}

/// A line with round ends. A straight one is one shape. The ends of another reach a hair into it, or a gap would show.
fn rounded(points: Vec<Pos2>, line: Stroke) -> Vec<Shape> {
    let r = line.width / 2.0;
    let half = |tip: Pos2, before: Pos2| {
        let angle = (tip - before).angle();
        (0..=6).map(move |i| tip + Vec2::angled(angle + (i as f32 / 6.0 - 0.5) * std::f32::consts::PI) * r)
    };
    let filled = |shape: Vec<Pos2>| Shape::convex_polygon(shape, line.color, Stroke::NONE);
    if let &[a, b] = points.as_slice() {
        return vec![filled(half(a, b).chain(half(b, a)).collect())];
    }
    let end = |tip: Pos2, before: Pos2| {
        let back = (before - tip).normalized() * 0.4;
        let shape: Vec<_> = half(tip, before).collect();
        let (first, last) = (shape[0], shape[shape.len() - 1]);
        filled(shape.into_iter().chain([last + back, first + back]).collect())
    };
    let n = points.len();
    let ends = [end(points[0], points[1]), end(points[n - 1], points[n - 2])];
    ends.into_iter().chain([Shape::line(points, line)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    #[test]
    fn every_icon_stays_in_its_square() {
        let ctx = egui::Context::default();
        let rect = Rect::from_min_size(pos2(10.0, 10.0), Vec2::splat(16.0));
        for icon in Icon::ALL {
            let out = ctx.run_ui(egui::RawInput::default(), |ui| icon.paint(ui.painter(), rect, 16.0, Stroke::new(1.5, egui::Color32::RED)));
            let drawn = out.shapes.iter().map(|s| s.shape.visual_bounding_rect()).filter(|r| r.is_positive());
            let drawn = drawn.fold(Rect::NOTHING, Rect::union);
            assert!(rect.expand(0.5).contains_rect(drawn), "{icon:?}: {drawn:?}");
            assert!(drawn.size().max_elem() > 8.0, "{icon:?}: {drawn:?}");
            assert!((drawn.center() - rect.center()).length() < 1.0, "{icon:?} is in the middle: {drawn:?}");
        }
    }
}
