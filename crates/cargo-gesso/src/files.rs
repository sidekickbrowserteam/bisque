//! The files that can be copied. They are the ones of the crate `gesso-ui`, which compiles and tests them.

/// A file that can be copied.
#[derive(Clone, Copy, Debug)]
pub struct Component {
    pub name: &'static str,
    source: &'static str,
}

macro_rules! components {
    ($($name:literal),+ $(,)?) => {
        /// Every file, in the order of their names.
        pub const ALL: &[Component] = &[$(Component { name: $name, source: include_str!(concat!("../../gesso-ui/src/", $name, ".rs")) }),+];
    };
}

components!(
    "accordion",
    "button",
    "card",
    "checkbox",
    "code",
    "color",
    "combobox",
    "date",
    "dialog",
    "field",
    "grid",
    "link",
    "list",
    "menu",
    "number",
    "progress",
    "radio",
    "select",
    "separator",
    "slider",
    "switch",
    "tabs",
    "tag",
    "theme",
    "toast",
    "toggle",
    "tooltip",
    "tree"
);

/// The crate that has the files. It says what each of them gives to `mod.rs`.
pub const LIB: &str = include_str!("../../gesso-ui/src/lib.rs");

/// `text` with the ends of lines of Unix: git changes them on Windows, which is no change by a person.
pub fn unix(text: &str) -> String {
    text.replace("\r\n", "\n")
}

impl Component {
    pub fn find(name: &str) -> Option<Self> {
        ALL.iter().copied().find(|c| c.name == name)
    }

    /// What is copied, without the line that says where it is from.
    pub fn body(self) -> String {
        unix(self.source)
    }

    /// Its first line: what it is for.
    pub fn about(self) -> &'static str {
        self.source.lines().next().unwrap_or_default().trim_start_matches("//!").trim()
    }

    /// The files that it names at its top.
    pub fn needs(self) -> Vec<Self> {
        let names = self.source.lines().filter_map(|l| l.strip_prefix("use super::")?.split("::").next());
        names.filter_map(Self::find).collect()
    }

    /// Its lines in `mod.rs`.
    pub fn lines(self) -> Vec<String> {
        let own = [format!("pub mod {};", self.name), format!("pub use {}::", self.name)];
        LIB.lines().filter(|l| own.iter().any(|o| l.starts_with(o.as_str()))).map(str::to_owned).collect()
    }
}

/// `named` and all that they need, each once, what is needed before what needs it.
pub fn with_needs(named: &[Component]) -> Vec<Component> {
    fn visit(c: Component, seen: &mut Vec<&'static str>, all: &mut Vec<Component>) {
        if !seen.contains(&c.name) {
            seen.push(c.name);
            c.needs().into_iter().for_each(|n| visit(n, seen, all));
            all.push(c);
        }
    }
    let (mut seen, mut all) = (Vec::new(), Vec::new());
    named.iter().for_each(|c| visit(*c, &mut seen, &mut all));
    all
}
