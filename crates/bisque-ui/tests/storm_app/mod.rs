//! A small app of most components, for tests of what they do to each other: menus, dialogs and popovers opened from
//! one another, the same controls with the same names on the page and in a dialog, and an app that removes, disables
//! and moves them at any time. `runner` plays input to it and checks every frame.

#![allow(dead_code)]

pub mod runner;

use bisque_ui::core::locale::Direction;
use bisque_ui::wireframe::Wireframe;
use bisque_ui::*;
use egui::{Align, Align2, Layout, Response, Ui, UiBuilder, Vec2};

/// The parts of a form.
pub const PARTS: [&str; 26] = [
    "ask", "select", "search", "combobox", "chips", "note", "number", "slider", "checkbox", "radio", "menu", "popover", "tags", "tree", "grid", "list", "more",
    "toolbar", "tabs", "find", "plain", "password", "code", "color", "files", "tasks",
];

/// Where a form is: on the page, once more right below it, and in the Settings dialog.
pub const PAGE: usize = 0;
pub const TWIN: usize = 1;
pub const SETTINGS: usize = 2;

/// What the user can change in a form.
#[derive(Clone, Debug)]
pub struct Form {
    pub size: Option<usize>,
    pub toppings: Selection<usize>,
    pub fruit: Option<usize>,
    pub basket: Selection<usize>,
    pub note: String,
    pub count: Option<f64>,
    pub volume: f64,
    pub agree: bool,
    pub speed: Option<usize>,
    pub mark: bool,
    pub share: bool,
    pub person: Option<usize>,
    pub tags: Vec<usize>,
    pub about_tag: bool,
    pub tag: usize,
    pub files: Vec<usize>,
    pub expanded: Expanded<usize>,
    pub file: Option<usize>,
    pub rows: Vec<usize>,
    pub copies: [Option<f64>; 6],
    pub cell: Option<usize>,
    pub row: Option<usize>,
    pub order: Option<Sort>,
    pub item: Option<usize>,
    pub more: bool,
    pub bold: bool,
    pub align: Option<usize>,
    pub tab: Option<usize>,
    pub find: String,
    pub secret: String,
    pub shown: bool,
    pub code: String,
    pub color: Color,
    /// The folder of each file.
    pub folders: [usize; 3],
    pub jobs: Vec<usize>,
    /// Things that were run: menu items, buttons, options of the search.
    pub ran: usize,
    /// How often its dialog made it start again.
    pub again: usize,
}

impl Default for Form {
    fn default() -> Self {
        Self {
            size: None,
            toppings: Selection::from_keys([1]),
            fruit: Some(1),
            basket: Selection::from_keys([0, 3]),
            note: String::new(),
            count: Some(3.0),
            volume: 30.0,
            agree: false,
            speed: None,
            mark: false,
            share: false,
            person: None,
            tags: (0..5).collect(),
            about_tag: false,
            tag: 0,
            files: vec![1, 2, 11, 12],
            expanded: Expanded::from_keys([0]),
            file: None,
            rows: (0..6).collect(),
            copies: [Some(1.0); 6],
            cell: None,
            row: None,
            order: None,
            item: None,
            more: false,
            bold: false,
            align: None,
            tab: Some(0),
            find: String::new(),
            secret: String::new(),
            shown: false,
            code: "12".to_owned(),
            color: Color::from_rgb([40, 120, 200]),
            folders: [0, 0, 1],
            jobs: (0..4).collect(),
            ran: 0,
            again: 0,
        }
    }
}

/// What the app decides from outside, and what is open above the page.
#[derive(Default)]
pub struct App {
    pub forms: [Form; 3],
    /// Why this frame is drawn a second time.
    pub twice: Vec<String>,
    /// Which parts the page has, and which the Settings dialog.
    pub page: Vec<usize>,
    pub dialog: Vec<usize>,
    /// Parts that are gone or disabled, as bits.
    pub gone: u32,
    pub off: u32,
    /// Room above the form.
    pub push: f32,
    /// The parts are shown the other way round.
    pub reversed: bool,
    pub twin: bool,
    pub rtl: bool,
    pub seconds: f32,
    pub settings: bool,
    pub palette: bool,
    pub ask: [bool; 3],
    pub text: String,
    /// Scroll the page to its top.
    pub top: bool,
    /// How often it closed everything.
    pub closed: usize,
    /// Of the two dialogs the app opens, the palette opened last.
    palette_last: bool,
    was: (bool, bool),
    pub toasts: Option<Toasts<()>>,
    /// Toasts to add.
    pub tell: usize,
    /// Controls that show as pressed.
    pub held: usize,
}

/// What a part asks of the app.
enum Ask {
    Settings,
    Palette,
    Gone(usize),
    Toast,
    Close,
}

impl App {
    /// Is a modal dialog open above the page, or above Settings?
    pub fn inert(&self, form: usize) -> bool {
        let shown = |f: usize| self.ask[f] && self.has(f, 0);
        match form {
            SETTINGS => self.settings && shown(SETTINGS) || self.palette && self.palette_last,
            _ => self.settings || self.palette || shown(PAGE) || shown(TWIN),
        }
    }

    pub fn has(&self, form: usize, part: usize) -> bool {
        let list = if form == SETTINGS { &self.dialog } else { &self.page };
        self.gone & (1 << part) == 0 && list.contains(&part) && (form != TWIN || self.twin) && (form != SETTINGS || self.settings)
    }

    pub fn close_all(&mut self) {
        self.closed += 1;
        (self.settings, self.palette, self.ask) = (false, false, [false; 3]);
        for f in &mut self.forms {
            (f.share, f.about_tag) = (false, false);
        }
    }

    fn answer(&mut self, ask: Ask) {
        match ask {
            Ask::Settings => self.settings = true,
            Ask::Palette => self.palette = true,
            Ask::Gone(part) => self.gone |= 1 << part,
            Ask::Toast => self.tell += 1,
            Ask::Close => self.close_all(),
        }
    }
}

fn face(ui: &mut Ui, text: &str) {
    egui::Frame::new().inner_margin(4).show(ui, |ui| ui.label(text));
}

fn button(ui: &mut Ui, label: &str) -> (Response, bool) {
    let out = Button::new(label).show(ui, |ui, _| face(ui, label));
    let pressed = out.pressed.is_some();
    (out.response, pressed)
}

fn items(names: &[&str]) -> Collection<usize> {
    Collection::new(names.iter().enumerate().map(|(i, n)| Item::new(i, *n).disabled(i == 2)).collect())
}

fn sizes() -> Collection<usize> {
    items(&["Small", "Medium", "Large", "Huge"])
}

fn fruits() -> Collection<usize> {
    items(&["Apple", "Banana", "Cherry", "Date", "Elderberry", "Fig", "Grape", "Honeydew"])
}

pub fn app(ui: &mut Ui, s: &mut App) {
    let ctx = ui.ctx().clone();
    let direction = if s.rtl { Direction::Rtl } else { Direction::Ltr };
    set_locale(&ctx, Locale::new("en").direction(direction));
    let mut asks = Vec::new();
    s.held = 0;
    if s.palette && !s.was.1 {
        s.palette_last = true;
    } else if s.settings && !s.was.0 {
        s.palette_last = false;
    }
    s.was = (s.settings, s.palette);
    let side = if s.rtl { Align::Max } else { Align::Min };
    ui.with_layout(Layout::top_down(side), |ui| {
        Menubar::new("App").show(ui, |ui, bar| {
            bar.menu(
                ui,
                "File",
                false,
                |ui, _| face(ui, "File"),
                |ui, m| {
                    for (name, ask) in [("Settings", Ask::Settings), ("Palette", Ask::Palette), ("Tell me", Ask::Toast)] {
                        if m.item(ui, name, false, |ui, _| face(ui, name)).chosen.is_some() {
                            asks.push(ask);
                        }
                    }
                },
            );
            bar.menu(
                ui,
                "View",
                false,
                |ui, _| face(ui, "View"),
                |ui, m| {
                    m.checkbox(ui, &mut s.rtl, "Right to left", false, |ui, _| face(ui, "Right to left"));
                    m.checkbox(ui, &mut s.twin, "Twice", false, |ui, _| face(ui, "Twice"));
                },
            );
        });
        ui.add_space(s.push);
        let mut area = ScrollArea::vertical("Page");
        if std::mem::take(&mut s.top) {
            area = area.scroll_to(Vec2::ZERO);
        }
        area.show(ui, Wireframe::scroll_bar, |ui| {
            let parts = s.page.clone();
            form(ui, s, &parts, PAGE, &mut asks);
        });
    });

    let mut open = s.settings;
    Dialog::new("settings", &mut open).animation(s.seconds).show(&ctx, |ui, d| {
        d.title(ui, "Settings", |ui| face(ui, "Settings"));
        let parts = s.dialog.clone();
        form(ui, s, &parts, SETTINGS, &mut asks);
        d.close(ui, "Done", |ui, _| face(ui, "Done"));
    });
    s.settings = open && s.settings;

    let mut open = s.palette;
    Dialog::new("palette", &mut open).label("Commands").animation(s.seconds).show(&ctx, |ui, d| {
        ui.set_width(200.0);
        let commands = items(&["Open settings", "Tell me", "Never", "Leave"]);
        let list = SearchList::new("Command", &commands, &mut s.text).rows(24.0, 100.0);
        if let Some((key, _)) = list.show(ui, |ui, edit| ui.add(edit), |ui, i, _| drop(ui.label(&i.label))).chosen {
            d.request_close();
            match key {
                0 => asks.push(Ask::Settings),
                1 => asks.push(Ask::Toast),
                _ => {}
            }
        }
    });
    s.palette = open;

    let mut toasts = s.toasts.take().unwrap_or_else(|| Toasts::new("toasts", 2));
    for _ in 0..std::mem::take(&mut s.tell) {
        toasts.add(&ctx, "It is done", (), ToastOptions::default());
    }
    toasts.show(&ctx, Align2::RIGHT_BOTTOM, Vec2::splat(-8.0), |ui, t| {
        ui.label("It is done");
        if t.action(ui, "Close everything", |ui, _| face(ui, "Close everything")).pressed.is_some() {
            asks.push(Ask::Close);
        }
        t.close(ui, |ui, _| face(ui, "x"));
    });
    s.toasts = Some(toasts);
    for ask in asks {
        s.answer(ask);
        ctx.request_repaint();
    }
    if ctx.current_pass_index() == 0 {
        s.twice = ctx.output(|o| o.request_discard_reasons.iter().map(ToString::to_string).collect());
    }
}

/// The `parts` of a form, and on the page those of its twin: the same names in the same place.
fn form(ui: &mut Ui, s: &mut App, parts: &[usize], which: usize, asks: &mut Vec<Ask>) {
    let mut parts = parts.to_vec();
    if s.reversed {
        parts.reverse();
    }
    for i in parts {
        if s.gone & (1 << i) != 0 {
            continue;
        }
        // An id of its own: what comes and goes above it changes nothing here.
        let builder = UiBuilder::new().scope_id(ui.scope_id().with((which, i)));
        ui.scope_builder(builder, |ui| {
            if s.off & (1 << i) != 0 {
                ui.disable();
            }
            part(ui, s, which, i, asks);
            if which == PAGE && s.twin {
                part(ui, s, TWIN, i, asks);
            }
        });
    }
}

fn part(ui: &mut Ui, s: &mut App, which: usize, i: usize, asks: &mut Vec<Ask>) {
    let ctx = ui.ctx().clone();
    let App { forms, ask, held, seconds, .. } = s;
    let f = &mut forms[which];
    let ask = &mut ask[which];
    match PARTS[i] {
        "ask" => {
            let out = Button::new("Ask").show(ui, |ui, b| {
                face(ui, "Ask");
                b.pressed
            });
            *held += usize::from(out.inner);
            *ask |= out.pressed.is_some();
            alert(ui, ask, (which, "ask"), f, *seconds, &out.response);
        }
        "select" => drop(Select::single("Size", &sizes(), &mut f.size).placeholder("None").rows(24.0, 100.0).show(
            ui,
            |ui, v| face(ui, if v.text.is_empty() { "None" } else { &v.text }),
            |ui, i, _| drop(ui.label(&i.label)),
        )),
        "search" => {
            let fruits = fruits();
            let select = Select::multiple("Toppings", &fruits, &mut f.toppings).placeholder("None").rows(24.0, 100.0).width(140.0);
            select.search(|ui, edit| ui.add(edit)).show(ui, |ui, _| face(ui, "Toppings"), |ui, i, _| drop(ui.label(&i.label)));
        }
        "combobox" => drop(Combobox::new("Fruit", fruits().items(), &mut f.fruit).clearable(true).show(ui, &mut Wireframe)),
        "chips" => {
            let fruits = fruits();
            Combobox::multiple("Basket", &fruits, &mut f.basket).chips(|ui, i, _| face(ui, &i.label)).show(ui, &mut Wireframe);
        }
        "note" => drop(Autocomplete::new("Note", fruits().items(), &mut f.note).inline(true).show(ui, &mut Wireframe)),
        "number" => drop(NumberField::new("Count", &mut f.count).range(Some(0.0), Some(20.0), Some(1.0)).show(ui, |ui, p| {
            ui.horizontal(|ui| {
                p.decrement(ui, |ui, _| face(ui, "-"));
                p.input(ui, 60.0);
                p.increment(ui, |ui, _| face(ui, "+"));
            });
        })),
        "slider" => {
            let dragged = |ui: &mut Ui, v: &SliderState| {
                ui.painter().rect_filled(v.track, 2.0, egui::Color32::GRAY);
                *held += usize::from(v.thumbs.iter().any(|t| t.dragging));
            };
            Slider::single("Volume", &mut f.volume).show(ui, Vec2::new(140.0, 20.0), dragged);
        }
        "checkbox" => {
            let out = Checkbox::new(&mut f.agree, "Agree").show(ui, |ui, c| {
                face(ui, "Agree");
                c.pressed
            });
            *held += usize::from(out.inner);
            tip(&ctx, &out.response, "You have to");
        }
        "radio" => drop(RadioGroup::new("Speed", items(&["Slow", "Fast"]).items(), &mut f.speed).show(ui, |ui, i, _| face(ui, &i.label))),
        "menu" => actions(ui, "Actions", f, ask, i, asks, which),
        "popover" => share(ui, f, ask, asks, which, *seconds),
        "tags" => {
            let tags = Collection::new(f.tags.iter().map(|t| Item::new(*t, format!("Tag {t}"))).collect());
            let out = TagGroup::new("Tags", &tags).removable(true).actions(true).show(ui, |ui, i, tag| {
                face(ui, &i.label);
                tag.remove(ui, |ui, _| face(ui, "x"));
            });
            f.tags.retain(|t| !out.removed.contains(t));
            if let Some((t, _)) = out.action {
                (f.tag, f.about_tag) = (t, true);
            }
            let mut open = f.about_tag;
            Dialog::popover((which, "tag"), &mut open).label("About the tag").trigger(&out.response).show(&ctx, |ui, d| {
                if d.close(ui, "Drop it", |ui, _| face(ui, "Drop it")).pressed.is_some() {
                    f.tags.retain(|t| *t != f.tag);
                }
                Select::single("Kind", &sizes(), &mut f.size).show(ui, |ui, _| face(ui, "Kind"), |ui, i, _| drop(ui.label(&i.label)));
            });
            f.about_tag = open;
        }
        "tree" => {
            let under = |folder: usize| f.files.iter().filter(move |n| **n / 10 == folder).map(|n| TreeNode::new(*n, format!("File {n}")));
            let data = TreeData::new([TreeNode::new(0, "Home").children(under(0)), TreeNode::new(10, "Work").children(under(1))]);
            let out = Tree::single("Files", &data, &mut f.expanded, &mut f.file).show(ui, |ui, i, row| {
                ui.horizontal(|ui| {
                    ui.add_space(12.0 * row.level as f32);
                    row.toggle(ui, |ui, _| face(ui, ">"));
                    ui.label(&i.label);
                });
            });
            let node = out.active;
            ContextMenu::new("Context").show(&out.response, |ui, m| {
                if m.item(ui, "Delete", node.is_none(), |ui, _| face(ui, "Delete")).chosen.is_some() {
                    f.files.retain(|n| Some(*n) != node);
                }
                if m.item(ui, "Rename", false, |ui, _| face(ui, "Rename")).chosen.is_some() {
                    asks.push(Ask::Palette);
                }
            });
        }
        "grid" => grid(ui, f),
        "list" => drop(ListBox::single("Items", &fruits(), &mut f.item).show_rows(ui, 22.0, 70.0, |ui, i, _| drop(ui.label(&i.label)))),
        "more" => {
            let t = Disclosure::new("More", &mut f.more).trigger(ui, |ui, _| face(ui, "More"));
            t.panel(ui, |ui| {
                Switch::new(&mut f.mark, "Marked").show(ui, |ui, _| face(ui, "Marked"));
                let link = Link::new("Help").show(ui, |ui, _| face(ui, "Help"));
                HoverCard::new("About help").show(&ctx, &link.response, |ui, _| {
                    f.ran += usize::from(button(ui, "Call us").1);
                    Select::single("Topic", &sizes(), &mut f.size).show(ui, |ui, _| face(ui, "Topic"), |ui, i, _| drop(ui.label(&i.label)));
                });
            });
        }
        "toolbar" => drop(Toolbar::new("Format").show(ui, |ui| {
            ui.horizontal(|ui| {
                let bold = ToggleButton::new(&mut f.bold, "Bold").show(ui, |ui, _| face(ui, "Bold"));
                tip(&ctx, &bold.response, "Ctrl+B");
                ToggleGroup::one("Align", items(&["Left", "Right"]).items(), &mut f.align).show(ui, |ui, i, _| face(ui, &i.label));
                actions(ui, "Style", f, ask, i, asks, which);
                Select::single("Font", &sizes(), &mut f.size).show(ui, |ui, _| face(ui, "Font"), |ui, i, _| drop(ui.label(&i.label)));
            });
        })),
        "tabs" => {
            let out = Tabs::new("Views", &mut f.tab).show(ui, |list, ui| {
                ui.horizontal(|ui| {
                    for (i, name) in ["Table", "Tree view"].into_iter().enumerate() {
                        list.tab(ui, i, name, false, |ui, _| face(ui, name));
                    }
                });
            });
            out.panel(ui, |ui, tab| {
                if *tab == 0 {
                    grid(ui, f);
                } else {
                    Combobox::new("Owner", fruits().items(), &mut f.person).show(ui, &mut Wireframe);
                }
            });
        }
        "find" => {
            let fruits = fruits();
            let out = SearchList::new("Find", &fruits, &mut f.find).rows(22.0, 70.0).show(ui, |ui, e| ui.add(e), |ui, i, _| drop(ui.label(&i.label)));
            f.ran += usize::from(out.chosen.is_some());
        }
        "password" => {
            let field = TextField::new("Password", &mut f.secret).password(&mut f.shown);
            ui.horizontal(|ui| {
                field.show(ui, |ui, p| {
                    p.input(ui, 100.0);
                    p.reveal(ui, |ui, _| face(ui, "o"));
                });
            });
        }
        "code" => {
            let slot = |ui: &mut Ui, slot: &CodeSlot| {
                let (rect, _) = ui.allocate_exact_size(Vec2::new(24.0, 28.0), egui::Sense::hover());
                let text = slot.character.map(String::from).unwrap_or_default();
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, text, egui::FontId::proportional(14.0), ui.visuals().text_color());
            };
            ui.horizontal(|ui| {
                CodeField::new("Code", &mut f.code, 4).show(ui, |ui, p| {
                    for i in 0..4 {
                        p.slot(ui, i, slot);
                    }
                });
            });
        }
        "color" => {
            ColorArea::new("Paint", &mut f.color).show(ui, Vec2::new(120.0, 60.0), |_, a| *held += usize::from(a.dragging));
            ColorSlider::new(Channel::Hue, &mut f.color).show(ui, Vec2::new(120.0, 20.0), |_, _| {});
            ColorField::new("Hex", &mut f.color).show(ui, |ui, p| drop(p.input(ui, 90.0)));
        }
        "files" => {
            let mut moved = None;
            for (folder, name) in ["In", "Out"].into_iter().enumerate() {
                let target = DropTarget::<(usize, usize)>::new(name).accepts(move |(form, _)| *form == which);
                let out = target.show(ui, |ui, _| {
                    face(ui, name);
                    for file in (0..3).filter(|i| f.folders[*i] == folder) {
                        let name = format!("Paper {file}");
                        Draggable::new(name.as_str(), (which, file)).show(ui, |ui, d| {
                            *held += usize::from(d.dragging);
                            face(ui, &name);
                        });
                    }
                });
                moved = moved.or(out.dropped.map(|d| (d.1, folder)));
            }
            if let Some((file, folder)) = moved {
                f.folders[file] = folder;
            }
        }
        "tasks" => {
            Sortable::new("Jobs").show(
                ui,
                &mut f.jobs,
                |j| format!("Job {j}"),
                |ui, j, d| {
                    *held += usize::from(d.dragging);
                    face(ui, &format!("Job {j}"));
                },
            );
        }
        // egui's own.
        "plain" => {
            ui.horizontal(|ui| {
                f.ran += usize::from(ui.button("Plain").clicked());
                let name = ui.label("Amount");
                ui.add(egui::DragValue::new(&mut f.volume)).labelled_by(name.id);
                ui.checkbox(&mut f.agree, "Plainly");
                let name = ui.label("Words");
                ui.add(egui::TextEdit::singleline(&mut f.note).desired_width(60.0)).labelled_by(name.id);
            });
        }
        other => unreachable!("{other}"),
    }
}

fn tip(ctx: &egui::Context, on: &Response, text: &str) {
    Tooltip::new(text).show(ctx, on, |ui, _| face(ui, text));
}

/// A question about the form, over all else.
fn alert(ui: &Ui, open: &mut bool, id: (usize, &str), f: &mut Form, seconds: f32, trigger: &Response) {
    Dialog::alert(id, open).trigger(trigger).animation(seconds).show(ui.ctx(), |ui, d| {
        d.title(ui, "Start again?", |ui| face(ui, "Start again?"));
        d.description(ui, "All is lost.", |ui| face(ui, "All is lost."));
        d.cancel(ui, "Cancel", |ui, _| face(ui, "Cancel"));
        if d.close(ui, "Start again", |ui, _| face(ui, "Start again")).pressed.is_some() {
            *f = Form { share: f.share, about_tag: f.about_tag, again: f.again + 1, ..Form::default() };
        }
    });
}

/// A menu with items that take away what it belongs to, open dialogs and more menus.
fn actions(ui: &mut Ui, name: &str, f: &mut Form, ask: &mut bool, part: usize, asks: &mut Vec<Ask>, which: usize) {
    MenuButton::new(name).show(
        ui,
        |ui, _| face(ui, name),
        |ui, m| {
            if m.item(ui, "Remove this", false, |ui, _| face(ui, "Remove this")).chosen.is_some() {
                asks.push(Ask::Gone(part));
            }
            if m.item(ui, "Settings", which == SETTINGS, |ui, _| face(ui, "Settings")).chosen.is_some() {
                asks.push(Ask::Settings);
            }
            *ask |= m.item(ui, "Start again", false, |ui, _| face(ui, "Start again")).chosen.is_some();
            m.checkbox(ui, &mut f.mark, "Mark", false, |ui, _| face(ui, "Mark"));
            let ran = &mut f.ran;
            m.submenu(
                ui,
                "Send to",
                false,
                |ui, _| face(ui, "Send to"),
                |ui, m| {
                    for name in ["Ann", "Bo"] {
                        *ran += usize::from(m.item(ui, name, false, |ui, _| face(ui, name)).chosen.is_some());
                    }
                },
            );
        },
    );
}

/// A popover with a list of its own, from which a dialog can be opened.
fn share(ui: &mut Ui, f: &mut Form, ask: &mut bool, asks: &mut Vec<Ask>, which: usize, seconds: f32) {
    let ctx = ui.ctx().clone();
    let (trigger, pressed) = button(ui, "Share");
    let mut open = f.share ^ pressed;
    Dialog::popover((which, "share"), &mut open).label("Share it").trigger(&trigger).animation(seconds).show(&ctx, |ui, d| {
        Combobox::new("Person", fruits().items(), &mut f.person).show(ui, &mut Wireframe);
        Select::single("Role", &sizes(), &mut f.size).show(ui, |ui, _| face(ui, "Role"), |ui, i, _| drop(ui.label(&i.label)));
        *ask |= button(ui, "Ask first").1;
        if button(ui, "Commands").1 {
            asks.push(Ask::Palette);
        }
        d.close(ui, "Send", |ui, _| face(ui, "Send"));
    });
    f.share = open;
}

/// Rows with a number to edit, a list to choose from and a button that removes the row.
fn grid(ui: &mut Ui, f: &mut Form) {
    let ctx = ui.ctx().clone();
    let columns = [Column::new("Name").sortable(true).width(70.0), Column::new("Copies").width(70.0), Column::new("Tools").width(130.0)];
    let mut rows = f.rows.clone();
    if f.order.is_some_and(|o| o.descending) {
        rows.reverse();
    }
    let rows = Collection::new(rows.iter().map(|r| Item::new(*r, format!("Row {r}"))).collect());
    let mut gone = None;
    let (copies, kind) = (&mut f.copies, &mut f.cell);
    Grid::single("Rows", &columns, &rows, &mut f.row).sort(&mut f.order).max_height(90.0).show(
        ui,
        |ui, h| drop(ui.label(h.label)),
        |ui, c| {
            let key = c.row.key;
            let edit = c.column == 1 && c.edit();
            match c.column {
                0 => drop(c.text(ui, format!("Row {key}"))),
                1 if edit => {
                    let field = NumberField::new(format!("Copies of {key}"), &mut copies[key]).range(Some(0.0), Some(9.0), None);
                    field.show(ui, |ui, p| drop(p.input(ui, 48.0)));
                }
                1 => drop(c.text(ui, copies[key].map_or("-".to_owned(), |n| n.to_string()))),
                _ => {
                    c.name("Tools");
                    ui.horizontal(|ui| {
                        let drop_it = Button::new(format!("Drop {key}")).show(ui, |ui, _| ui.label("Drop"));
                        tip(&ctx, &drop_it.response, "For good");
                        if drop_it.pressed.is_some() {
                            gone = Some(key);
                        }
                        let sizes = sizes();
                        let select = Select::single(format!("Kind of {key}"), &sizes, kind);
                        select.show(ui, |ui, _| drop(ui.label("Kind")), |ui, i, _| drop(ui.label(&i.label)));
                    });
                }
            }
        },
    );
    f.rows.retain(|r| Some(*r) != gone);
}
