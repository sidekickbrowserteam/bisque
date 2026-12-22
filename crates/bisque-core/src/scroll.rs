//! Scroll geometry (thumb, track, keys) and when scroll bars show.
//!
//! The thumb math follows Radix `scroll-area.tsx` and Base UI `ScrollAreaScrollbar`; the
//! visibility rules are Radix's `type` (`auto`, `always`, `hover`, `scroll`) and its hide delay.
//! See PORTED.md. Offsets, sizes and positions are in points, times in seconds.

/// The shortest thumb (Radix 18, Base UI 16; 24 is easier to hit).
pub const MIN_THUMB: f32 = 24.0;
/// How far an arrow key scrolls (browsers: 40).
pub const LINE: f32 = 40.0;
/// How long a bar stays after the last reason to show it (Radix `scrollHideDelay`).
pub const HIDE_DELAY: f64 = 0.6;
/// How long after the last movement the area still counts as scrolling (Base UI).
pub const SCROLLING: f64 = 0.5;

/// One direction of a scroll area.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Axis {
    /// How much of the content shows.
    pub viewport: f32,
    /// How long the content is.
    pub content: f32,
    /// How long the bar's track is.
    pub track: f32,
    /// The shortest thumb, unless the track is shorter.
    pub min_thumb: f32,
}

/// The thumb: where it starts on the track, and how long it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Thumb {
    /// Distance from the start of the track.
    pub start: f32,
    /// Its length.
    pub size: f32,
}

/// A keyboard or assistive-technology move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Move {
    /// This many lines on (negative: back).
    Lines(i32),
    /// This many pages on (negative: back).
    Pages(i32),
    /// To the start.
    Start,
    /// To the end.
    End,
}

impl Axis {
    /// The largest offset. Less than a point of overflow is rounding, not something to scroll.
    pub fn max_offset(&self) -> f32 {
        let max = self.content - self.viewport;
        if max >= 1.0 && max.is_finite() {
            max
        } else {
            0.0
        }
    }

    /// Is there anything to scroll?
    pub fn overflows(&self) -> bool {
        self.max_offset() > 0.0
    }

    /// The nearest possible offset.
    pub fn clamp(&self, offset: f32) -> f32 {
        if offset.is_nan() {
            0.0
        } else {
            offset.clamp(0.0, self.max_offset())
        }
    }

    /// The thumb, if there is something to scroll and a track to show it on. Past an end
    /// (rubber banding) it stays at that end.
    pub fn thumb(&self, offset: f32) -> Option<Thumb> {
        if !self.overflows() || self.track.is_nan() || self.track <= 0.0 {
            return None;
        }
        let size = (self.track * self.viewport.max(0.0) / self.content).max(self.min_thumb).min(self.track);
        Some(Thumb { start: (self.track - size) * self.clamp(offset) / self.max_offset(), size })
    }

    /// The primary button went down `at` this distance along the track. Returns where on the
    /// thumb it holds, and the offset: on the thumb nothing moves; elsewhere the thumb jumps
    /// under the pointer (Radix, Base UI) and can be dragged on.
    pub fn press(&self, at: f32, offset: f32) -> Option<(f32, f32)> {
        let thumb = self.thumb(offset)?;
        if (thumb.start..=thumb.start + thumb.size).contains(&at) {
            return Some((at - thumb.start, offset));
        }
        let hold = thumb.size / 2.0;
        Some((hold, self.drag(at, hold, offset)))
    }

    /// The offset while the thumb is held at `hold` and the pointer is `at` along the track. A
    /// thumb that fills the track has nowhere to go and leaves the offset alone (Base UI).
    pub fn drag(&self, at: f32, hold: f32, offset: f32) -> f32 {
        match self.thumb(offset) {
            Some(thumb) if self.track - thumb.size > 0.0 => self.clamp((at - hold) / (self.track - thumb.size) * self.max_offset()),
            _ => offset,
        }
    }

    /// A page: what shows, less a little to keep one's place (Chromium: an eighth, at most 40).
    pub fn page(&self) -> f32 {
        (self.viewport * 0.875).max(self.viewport - 40.0).max(1.0)
    }

    /// The offset after a move, `line` points being a line.
    pub fn moved(&self, offset: f32, by: Move, line: f32) -> f32 {
        let from = self.clamp(offset);
        self.clamp(match by {
            Move::Lines(n) => from + n as f32 * line,
            Move::Pages(n) => from + n as f32 * self.page(),
            Move::Start => 0.0,
            Move::End => self.max_offset(),
        })
    }

    /// How much content is hidden before and after what shows. Less than a point counts as none
    /// (Base UI treats a near edge as the edge).
    pub fn hidden(&self, offset: f32) -> (f32, f32) {
        let before = self.clamp(offset);
        let after = self.max_offset() - before;
        let round = |v: f32| if v < 1.0 { 0.0 } else { v };
        (round(before), round(after))
    }
}

/// When scroll bars show.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ShowBars {
    /// While there is something to scroll.
    #[default]
    Auto,
    /// Always, also with nothing to scroll.
    Always,
    /// While the pointer is over the area or it scrolls, and a moment longer.
    Hover,
    /// While it scrolls, and a moment longer.
    Scroll,
}

impl ShowBars {
    /// Do the bars come and go? Then they lie over the content instead of taking room.
    pub fn is_overlay(self) -> bool {
        matches!(self, ShowBars::Hover | ShowBars::Scroll)
    }
}

/// What happens to a scroll area this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Signals {
    /// The user scrolled it.
    pub scrolled: bool,
    /// The user holds a thumb.
    pub dragging: bool,
    /// The pointer is over the area.
    pub over_area: bool,
    /// The pointer is over a bar.
    pub over_bar: bool,
}

/// Remembers why the bars show.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bars {
    until: Option<f64>,
    scrolling_until: Option<f64>,
}

impl Bars {
    /// One frame. Afterwards ask [`Bars::visible`] and [`Bars::is_scrolling`], and repaint at
    /// [`Bars::next_deadline`].
    pub fn update(&mut self, show: ShowBars, now: f64, s: Signals) {
        let live = |until: Option<f64>| until.filter(|&t| t > now);
        self.until = live(self.until);
        self.scrolling_until = live(self.scrolling_until);
        // A hidden bar isn't there to be hovered (Radix `type="scroll"`).
        let shown = self.until.is_some();
        if s.scrolled || s.dragging || (shown && s.over_bar) || (show == ShowBars::Hover && s.over_area) {
            self.until = Some(now + HIDE_DELAY);
        }
        if s.scrolled || s.dragging {
            self.scrolling_until = Some(now + SCROLLING);
        }
    }

    /// Does the bar of an axis show?
    pub fn visible(&self, show: ShowBars, overflows: bool) -> bool {
        match show {
            ShowBars::Always => true,
            ShowBars::Auto => overflows,
            ShowBars::Hover | ShowBars::Scroll => overflows && self.until.is_some(),
        }
    }

    /// The user is scrolling, or did a moment ago.
    pub fn is_scrolling(&self) -> bool {
        self.scrolling_until.is_some()
    }

    /// When something changes without input.
    pub fn next_deadline(&self, show: ShowBars) -> Option<f64> {
        let hide = self.until.filter(|_| show.is_overlay());
        [hide, self.scrolling_until].into_iter().flatten().reduce(f64::min)
    }
}

#[cfg(test)]
mod tests;
