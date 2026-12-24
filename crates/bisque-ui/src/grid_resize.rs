//! Resizing columns: the handle at the end of a header, and what the pointer, the keys and an
//! assistive technology do with it. How wide the columns get is [`bisque_core::grid::resize`]'s.

use bisque_core::grid::resize::{self as machine, handle_at, Columns, Resizer, Step, LARGE_STEP, STEP};
use bisque_core::grid::ColumnWidths;
use bisque_core::number::{self, Separators};
use egui::{accesskit, Context, CursorIcon, Event, FocusDirection, Id, Key, LayerId, PointerButton, Pos2, Rect, Response, Sense, Ui, UiBuilder};

/// The handle at the end of a header while you draw it ([`crate::Column::resizable`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GridHandle {
    /// Where it can be pressed. The column ends where its header does, which is in here.
    pub rect: Rect,
    /// The pointer is over it, and nothing is pressed.
    pub hovered: bool,
    /// It is being dragged.
    pub dragged: bool,
    /// Keys resize the column.
    pub focused: bool,
    /// Show a focus ring on it.
    pub focus_visible: bool,
}

/// What a grid remembers of it between frames.
#[derive(Clone, Default)]
pub(super) struct Memory {
    pub resizer: Resizer,
    /// Where the pointer was last, and whether it is a finger.
    at: Pos2,
    touch: bool,
    /// How far the view is from the start of the first column.
    pub from_start: f32,
    /// Bring the edge into view.
    pub reveal: bool,
}

/// What this frame's input did.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Did {
    /// A resize ended with other widths than it began with.
    pub resized: bool,
    /// Make this column fit what is in it.
    pub fit: Option<usize>,
    /// The handle was left: the grid gets the focus.
    pub left: bool,
    /// The pointer held a handle, if only for a moment.
    pub held: bool,
}

/// Where the header is.
#[derive(Clone, Copy, Debug)]
pub(super) struct Place {
    pub layer: LayerId,
    pub header: Rect,
    /// The part of it that shows.
    pub clip: Rect,
    pub rtl: bool,
}

impl Place {
    /// Is `at` on the header, with nothing over it?
    fn is_on(&self, ctx: &Context, at: Pos2) -> bool {
        self.clip.contains(self.local(ctx, at)) && ctx.layer_id_at(at) == Some(self.layer)
    }

    fn local(&self, ctx: &Context, at: Pos2) -> Pos2 {
        ctx.layer_transform_from_global(self.layer).map_or(at, |t| t * at)
    }

    /// How far `at` is from the start of the first column.
    fn along(&self, ctx: &Context, from_start: f32, at: Pos2) -> f32 {
        let x = self.local(ctx, at).x;
        from_start + if self.rtl { self.header.right() - x } else { x - self.header.left() }
    }
}

/// Where each column starts, and the end of the last one.
pub(super) fn edges(widths: &[f32]) -> Vec<f32> {
    let mut edges = vec![0.0];
    for w in widths {
        edges.push(edges[edges.len() - 1] + w);
    }
    edges
}

impl Memory {
    /// The column whose handle is at `at`.
    pub fn handle_at(&self, ctx: &Context, place: &Place, columns: &Columns<'_>, edges: &[f32], at: Pos2) -> Option<usize> {
        let end = edges[edges.len() - 1].max(columns.room);
        place.is_on(ctx, at).then(|| handle_at(edges, columns.resizable, end, place.along(ctx, self.from_start, at))).flatten()
    }

    /// The pointer presses, drags and lets go, in the order it did. Escape gives up a drag, and is
    /// taken out of the input.
    pub fn pointer(&mut self, ctx: &Context, place: &Place, columns: &Columns<'_>, given: &mut ColumnWidths) -> Did {
        let held = self.resizer.dragged().is_some();
        let mut did = Did { resized: self.resizer.sync(columns, given), held, ..Did::default() };
        if self.resizer.dragged().is_none() && !ctx.input(|i| i.pointer.button_pressed(PointerButton::Primary)) {
            return did;
        }
        let (mut events, touch, down, double) = ctx.input(|i| {
            let p = &i.pointer;
            (i.events.clone(), i.any_touches(), p.primary_down(), p.button_double_clicked(PointerButton::Primary))
        });
        let before = events.len();
        let from_start = self.from_start;
        let along = move |at: Pos2| place.along(ctx, from_start, at);
        events.retain(|event| {
            let over = match event {
                Event::PointerButton { pos, button: PointerButton::Primary, pressed: true, modifiers: m } if !(m.ctrl || m.command || m.mac_cmd) => {
                    let edges = edges(&columns.widths(given));
                    if let Some(column) = self.handle_at(ctx, place, columns, &edges, *pos) {
                        did.resized |= self.resizer.leave(given);
                        self.resizer.press(columns, given, column, along(*pos));
                        (self.at, self.touch, did.held) = (*pos, touch, true);
                    }
                    false
                }
                Event::PointerMoved(pos) => {
                    self.at = *pos;
                    false
                }
                Event::PointerButton { pos, button: PointerButton::Primary, pressed: false, .. } => {
                    self.at = *pos;
                    true
                }
                // A touch that the platform took away.
                Event::PointerGone => self.touch,
                // It may be let go in another window, and we never hear of it.
                Event::WindowFocused(false) => true,
                Event::Key { key: Key::Escape, pressed: true, .. } if self.resizer.dragged().is_some() => {
                    self.resizer.cancel(given);
                    return false;
                }
                _ => false,
            };
            if over {
                did.end(&mut self.resizer, columns, given, along(self.at), double);
            }
            true
        });
        if events.len() != before {
            ctx.input_mut(|i| i.events = events);
        }
        if down {
            // Also without a move of the pointer: the columns may have moved under it.
            self.resizer.drag(columns, given, along(self.at));
        } else {
            did.end(&mut self.resizer, columns, given, along(self.at), false);
        }
        did
    }

    /// The keys, while the handle of `column` has the focus; used ones are taken out of the input,
    /// and those after the one that leaves it are the grid's.
    pub fn keys(&mut self, ctx: &Context, columns: &Columns<'_>, given: &mut ColumnWidths, column: usize, rtl: bool) -> Did {
        let mut did = Did::default();
        let mut events = ctx.input(|i| i.events.clone());
        let before = events.len();
        let mut arrows = false;
        events.retain(|event| {
            let Event::Key { key, pressed: true, repeat, modifiers: m, .. } = event else { return true };
            if did.left || m.alt || m.ctrl || m.command || m.mac_cmd {
                return true;
            }
            let by = if m.shift { LARGE_STEP } else { STEP };
            let step = match key {
                Key::ArrowRight => Step::By(if rtl { -by } else { by }),
                Key::ArrowLeft => Step::By(if rtl { by } else { -by }),
                Key::ArrowUp => Step::By(by),
                Key::ArrowDown => Step::By(-by),
                Key::PageUp => Step::By(LARGE_STEP),
                Key::PageDown => Step::By(-LARGE_STEP),
                Key::Home => Step::Least,
                Key::End => Step::Most,
                // Held down it does nothing more.
                Key::Space | Key::Enter | Key::F2 | Key::Escape if *repeat => return false,
                Key::Space => {
                    did.fit = Some(column);
                    return false;
                }
                Key::Enter | Key::F2 => {
                    did.resized |= self.resizer.leave(given);
                    did.left = true;
                    return false;
                }
                Key::Escape => {
                    self.resizer.give_up(given);
                    (did.left, did.fit) = (true, None);
                    return false;
                }
                _ => return true,
            };
            arrows = true;
            self.reveal |= columns.step(given, column, step);
            false
        });
        if events.len() != before {
            ctx.input_mut(|i| i.events = events);
        }
        if arrows && !ctx.input(|i| i.key_pressed(Key::Tab)) {
            // Until the handle was drawn with the focus, egui takes the arrows for its own.
            ctx.memory_mut(|m| m.move_focus(FocusDirection::None));
        }
        did
    }

    /// An assistive technology changes a width, whatever has the focus.
    pub fn assistive(&mut self, ctx: &Context, columns: &Columns<'_>, given: &mut ColumnWidths, id: impl Fn(usize) -> Id) -> Did {
        let mut did = Did::default();
        if !ctx.input(|i| i.events.iter().any(|e| matches!(e, Event::AccessKitActionRequest(_)))) {
            return did;
        }
        for column in (0..columns.keys.len()).filter(|&c| columns.resizable[c]) {
            let at = crate::AtActions::read(ctx, id(column));
            let steps = at.increment as f32 - at.decrement as f32;
            let mut changed = steps != 0.0 && columns.step(given, column, Step::By(steps * STEP));
            let to = match &at.set_value {
                Some(crate::SetValue::Number(v)) => Some(*v),
                Some(crate::SetValue::Text(t)) => number::parse(t, Separators::of(crate::locale(ctx).tag()), false),
                None => None,
            };
            changed |= to.is_some_and(|to| columns.resize(given, column, to as f32));
            // With the focus on it, it can still be given back.
            did.resized |= changed && !self.resizer.entered(columns, column);
            if at.click {
                did.fit = Some(column);
            }
        }
        did
    }
}

impl Did {
    fn end(&mut self, resizer: &mut Resizer, columns: &Columns<'_>, given: &mut ColumnWidths, x: f32, double: bool) {
        resizer.drag(columns, given, x);
        if let Some(r) = resizer.release(given) {
            self.resized |= r.resized;
            self.fit = double.then_some(r.column).or(self.fit);
        }
    }

    pub fn add(&mut self, other: Did) {
        self.resized |= other.resized;
        self.left |= other.left;
        self.held |= other.held;
        self.fit = other.fit.or(self.fit);
    }
}

/// How wide a cell must be for what was drawn in it as `shown`: with the room before it, and the
/// space between two things after it.
pub(super) fn needed(ui: &Ui, cell: Rect, shown: &Response) -> f32 {
    let before = if ui.layout().prefer_right_to_left() { cell.right() - shown.rect.right() } else { shown.rect.left() - cell.left() };
    before.max(0.0) + shown.intrinsic_size().unwrap_or(shown.rect.size()).x + ui.spacing().item_spacing.x
}

/// The columns of a grid whose widths can be changed, this frame.
#[derive(Clone, Copy)]
pub(super) struct Sizing<'e> {
    pub columns: Columns<'e>,
    pub place: Place,
    /// The columns whose handle the pointer is over, is dragged, has the focus.
    pub pointed: Option<usize>,
    pub dragged: Option<usize>,
    pub focused: Option<usize>,
    /// The pointer is a handle's: nothing else is pressed or pointed at.
    pub busy: bool,
    /// Measure what is in this column.
    pub fit: Option<usize>,
}

impl Sizing<'_> {
    /// The handle under a pointer that isn't pressing something else.
    fn hovered(&self, ctx: &Context) -> Option<usize> {
        self.pointed.filter(|_| self.dragged.is_none() && !ctx.input(|i| i.pointer.any_down()))
    }

    /// The handle of `column` as it looks. `line` is the whole header, as it is scrolled.
    pub fn look(&self, ctx: &Context, column: usize, edge: f32, line: Rect) -> Option<GridHandle> {
        if self.columns.resizable.get(column) != Some(&true) {
            return None;
        }
        let (from, to) = machine::handle(edge, line.width());
        let x = if self.place.rtl { line.right() - to..=line.right() - from } else { line.left() + from..=line.left() + to };
        let focused = self.focused == Some(column);
        Some(GridHandle {
            rect: Rect::from_x_y_ranges(x, line.y_range()),
            hovered: self.hovered(ctx) == Some(column),
            dragged: self.dragged == Some(column),
            focused,
            focus_visible: focused && crate::modality::focus_visible(ctx),
        })
    }

    /// The pointer over a handle, and wherever it is while it drags one. It says which way the edge
    /// can go (React Spectrum).
    pub fn cursor(&self, ctx: &Context, edges: &[f32]) -> Option<CursorIcon> {
        let column = self.dragged.or(self.hovered(ctx))?;
        let width = edges[column + 1] - edges[column];
        let (_, least, most) = self.columns.sizes[column];
        let sides = [CursorIcon::ResizeEast, CursorIcon::ResizeWest];
        Some(match (width > least + 0.01, width < most - 0.01) {
            (false, true) => sides[usize::from(self.place.rtl)],
            (true, false) => sides[usize::from(!self.place.rtl)],
            _ => CursorIcon::ResizeColumn,
        })
    }

    /// Put the handle in its header: a slider, as in React Aria. Call it last in the header.
    pub fn add(&self, ui: &mut Ui, id: Id, column: usize, width: f32, label: &str, look: &GridHandle) {
        let ctx = ui.ctx().clone();
        let disabled = !ui.is_enabled();
        let stop = crate::rove::begin(&ctx, Some(id), disabled).is_some_and(|s| s.stop);
        // It reaches a little over the next header, out of this one.
        let mut wide = ui.new_child(UiBuilder::new().max_rect(look.rect));
        wide.set_clip_rect(self.place.clip);
        let response = wide.interact(look.rect, id, if stop { Sense::drag() } else { Sense::DRAG });
        crate::press::hold_focus(&response);
        if !disabled && crate::AtActions::read(&ctx, id).focus {
            response.request_focus();
        }
        let header = self.place.header;
        let seen = look.rect.intersect(header);
        crate::reveal_focus(&wide, id, if seen.is_positive() { seen } else { header });
        let (_, least, most) = self.columns.sizes[column];
        let (locale, points) = (crate::locale(&ctx), width.round());
        crate::a11y(&ctx, id, |n| {
            n.set_role(accesskit::Role::Slider);
            n.set_label(locale.text().resize_column(label));
            n.set_value(locale.text().column_width(points as u32));
            n.set_numeric_value(points.into());
            n.set_min_numeric_value(least.into());
            // Windows takes no limit for a limit of 0; this is React Aria's for none.
            n.set_max_numeric_value(if most.is_finite() { most.into() } else { 9_007_199_254_740_991.0 });
            n.set_numeric_value_step(STEP.into());
            n.set_numeric_value_jump(LARGE_STEP.into());
            n.set_orientation(accesskit::Orientation::Horizontal);
            n.set_bounds(crate::bounds(look.rect));
            if disabled {
                n.set_disabled();
            } else {
                use accesskit::Action;
                [Action::Focus, Action::Increment, Action::Decrement, Action::SetValue, Action::Click].into_iter().for_each(|a| n.add_action(a));
            }
        });
        crate::rove::end_item(&ctx, crate::rove::Entry { focus: id, ids: vec![id], disabled });
    }
}
