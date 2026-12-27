//! The tool in folders of its own: what it writes, and above all what it leaves alone.

use cargo_gesso::copy::{self, State};
use cargo_gesso::files::{with_needs, Component, ALL, LIB};
use cargo_gesso::run;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::{fs, process::Command};

/// A folder with an app in it, empty at the start of each test.
struct App(PathBuf);

impl App {
    fn new(name: &str) -> Self {
        let at = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("gesso-{name}"));
        let _ = fs::remove_dir_all(&at);
        fs::create_dir_all(at.join("src")).unwrap();
        let app = Self(at);
        app.write("Cargo.toml", "[package]\nname = \"app\"\n\n[dependencies]\n");
        app
    }

    fn ready(name: &str) -> Self {
        let app = Self::new(name);
        app.run("init").unwrap();
        app
    }

    fn run(&self, line: &str) -> Result<String, String> {
        run(&self.0, &line.split_whitespace().map(str::to_owned).collect::<Vec<_>>())
    }

    fn read(&self, path: &str) -> String {
        fs::read_to_string(self.0.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"))
    }

    fn write(&self, path: &str, text: &str) {
        fs::write(self.0.join(path), text).unwrap();
    }

    fn has(&self, path: &str) -> bool {
        self.0.join(path).exists()
    }

    /// Every file and what is in it.
    fn all(&self) -> BTreeMap<PathBuf, String> {
        let (mut all, mut open) = (BTreeMap::new(), vec![self.0.clone()]);
        while let Some(folder) = open.pop() {
            for entry in fs::read_dir(folder).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    open.push(path);
                } else {
                    all.insert(path.clone(), fs::read_to_string(path).unwrap());
                }
            }
        }
        all
    }

    /// Runs `line`, which must fail with `says` in its message and write nothing.
    fn refuses(&self, line: &str, says: &str) {
        let before = self.all();
        let error = self.run(line).expect_err(line);
        assert!(error.contains(says), "{line}: {error}");
        assert_eq!(self.all(), before, "{line} wrote something");
    }
}

#[test]
fn every_file_of_gesso_can_be_copied_and_says_what_it_is() {
    let here: Vec<_> = LIB.lines().filter_map(|l| l.strip_prefix("pub mod ")?.strip_suffix(';')).collect();
    assert_eq!(ALL.iter().map(|c| c.name).collect::<Vec<_>>(), here);
    for c in ALL {
        assert!(c.about().len() > 10, "{}: {}", c.name, c.about());
        // What is needed is found at the top of a file. Anywhere else it would be missed, and `crate` is another one in an app.
        let body = c.body();
        for line in body.lines().filter(|l| l.contains("super::") || l.contains("crate::") || l.contains("gesso_ui")) {
            let name = line.strip_prefix("use super::").and_then(|l| l.split("::").next());
            assert!(name.is_some_and(|n| Component::find(n).is_some()), "{}: {line}", c.name);
        }
    }
}

#[test]
fn what_is_needed_comes_first_and_once() {
    let names = |named: &[&str]| with_needs(&named.iter().map(|n| Component::find(n).unwrap()).collect::<Vec<_>>()).iter().map(|c| c.name).collect::<Vec<_>>();
    assert_eq!(names(&["select"]), ["theme", "field", "select"]);
    assert_eq!(names(&["checkbox", "button", "theme"]), ["theme", "button", "checkbox"]);
}

#[test]
fn init_sets_an_app_up() {
    let app = App::new("init");
    let says = app.run("gesso init").unwrap();
    assert!(
        says.contains("cargo add egui\n") && says.contains(concat!("bisque --tag v", env!("CARGO_PKG_VERSION"), "\n")) && says.contains("mod ui;"),
        "{says}"
    );
    assert_eq!(copy::state(Component::find("theme").unwrap(), Some(&app.read("src/ui/theme.rs"))), State::Same);
    assert!(app.read("src/ui/mod.rs").ends_with("\n\npub mod theme;\npub use theme::{Colors, Theme};\n"));
    app.refuses("init", "set up already");

    // What the app has isn't asked for.
    let app = App::new("init-has");
    app.write("Cargo.toml", "[dependencies]\negui = \"0.38\"\nbisque-ui.workspace = true\n");
    assert!(!app.run("init").unwrap().contains("cargo add"));
    // Something that only begins like it is another crate.
    let app = App::new("init-like");
    app.write("Cargo.toml", "[dependencies]\negui_extras = \"0.38\"\n[dependencies.bisque-ui]\npath = \"x\"\n");
    let says = app.run("init").unwrap();
    assert!(says.contains("cargo add egui\n") && !says.contains("cargo add bisque-ui"), "{says}");
}

#[test]
fn init_takes_another_folder_and_touches_nothing_that_is_there() {
    let app = App::new("folder");
    app.write("src/ui.rs", "// mine");
    app.refuses("init", "src/ui.rs is there already");
    app.refuses("init --dir ../other", "no folder inside");
    app.refuses("init --dir /other", "no folder inside");
    app.refuses("init --dir C:other", "no folder inside");
    assert!(app.run("init --dir src\\look\\").unwrap().contains("mod look;"));
    assert!(app.read("gesso.toml").contains("dir = \"src/look\"\n"));
    app.run("add button").unwrap();
    assert!(app.has("src/look/button.rs") && !app.has("src/ui"));

    let app = App::new("mod");
    fs::create_dir_all(app.0.join("src/ui")).unwrap();
    app.write("src/ui/mod.rs", "// mine");
    app.refuses("init", "src/ui/mod.rs is there already");
}

#[test]
fn add_copies_what_is_needed_too() {
    let app = App::ready("add");
    let says = app.run("gesso add select").unwrap();
    assert_eq!(says, "src/ui/theme.rs is up to date\nsrc/ui/field.rs added\nsrc/ui/select.rs added\n");
    assert!(!app.has("src/ui/button.rs"));
    // Again: nothing to do.
    let before = app.all();
    app.run("add select").unwrap();
    assert_eq!(app.all(), before);

    // With all of them `mod.rs` gives what `gesso-ui` gives.
    for c in ALL {
        app.run(&format!("add {}", c.name)).unwrap();
    }
    let given = |text: &str| {
        let mut lines: Vec<_> = text.lines().filter(|l| l.starts_with("pub ")).map(str::to_owned).collect();
        lines.sort();
        lines
    };
    assert_eq!(given(&app.read("src/ui/mod.rs")), given(LIB));
}

#[test]
fn a_changed_file_is_never_lost() {
    let app = App::ready("changed");
    app.run("add button checkbox").unwrap();
    let mine = app.read("src/ui/button.rs").replace("Large", "Huge");
    app.write("src/ui/button.rs", &mine);
    app.refuses("add button", "You changed button");
    // Not even another one that could be written is.
    app.refuses("add field button", "You changed button");
    // One that is only needed stays, also with `--overwrite`.
    for line in ["add checkbox", "add checkbox --overwrite"] {
        assert!(app.run(line).unwrap().contains("src/ui/button.rs is changed by you and stays"), "{line}");
        assert_eq!(app.read("src/ui/button.rs"), mine);
    }
    let shown = app.run("diff").unwrap();
    assert!(shown.contains("src/ui/button.rs: yours (-), here (+)") && shown.contains("-     Huge,\n+     Large,\n"), "{shown}");
    assert!(!shown.contains("checkbox.rs"), "{shown}");
    assert!(app.run("add --overwrite button").unwrap().contains("replaced"));
    assert_eq!(app.run("diff").unwrap(), "Nothing is different.\n");
}

#[test]
fn an_older_file_that_nobody_changed_is_updated() {
    let app = App::ready("older");
    app.run("add button").unwrap();
    // As an older version of the tool wrote it, on Windows.
    let old = "//! Buttons, last year.\r\n";
    app.write("src/ui/button.rs", &format!("// Gesso 0.0.0 button {:016x}. This file is yours: change it.\r\n{old}", copy::hash("//! Buttons, last year.\n")));
    assert!(app.run("list").unwrap().lines().any(|l| l.starts_with("button") && l.contains("newer here")));
    assert!(app.run("add checkbox").unwrap().contains("src/ui/button.rs updated"));
    assert_eq!(app.read("src/ui/button.rs"), copy::file(Component::find("button").unwrap()));
}

#[test]
fn mod_rs_is_only_added_to() {
    let app = App::ready("register");
    app.write("src/ui/mod.rs", "// mine\npub mod theme; // the colours\nmod own;");
    app.run("add button").unwrap();
    let text = app.read("src/ui/mod.rs");
    assert!(text.starts_with("// mine\npub mod theme; // the colours\nmod own;\npub mod button;\npub use button::"), "{text}");
    // What the app took out stays out.
    app.write("src/ui/mod.rs", "pub mod theme;\nmod button;\n");
    app.run("add button").unwrap();
    assert_eq!(app.read("src/ui/mod.rs"), "pub mod theme;\nmod button;\n");
}

#[test]
fn it_says_what_is_wrong() {
    let app = App::new("wrong");
    app.refuses("add button", "cargo gesso init");
    app.refuses("diff", "cargo gesso init");
    app.refuses("add buton", "There is no `buton`. There are: accordion, button, ");
    app.refuses("paint", "I don't know `paint`");
    app.refuses("list all", "I don't know `list all`");
    assert!(app.run("").unwrap().contains("cargo gesso add"));
    assert!(app.run("list").unwrap().contains("theme"));
    app.run("init").unwrap();
    app.refuses("add", "Which one?");
    app.refuses("add --overwrite", "Which one?");
    app.refuses("diff select", "cargo gesso add select");
    app.write("gesso.toml", "folder = 1\n");
    app.refuses("add button", "has no line");
    app.write("gesso.toml", "dir = \"../../other\"\n");
    app.refuses("add button", "no folder inside");
    fs::remove_file(app.0.join("gesso.toml")).unwrap();
    fs::remove_file(app.0.join("Cargo.toml")).unwrap();
    app.refuses("init --dir src/new", "There is no Cargo.toml here");
}

/// Files that can't be read as text are in the way too, and are not taken for missing ones.
#[test]
fn a_file_that_cant_be_read_is_not_replaced() {
    let app = App::ready("unreadable");
    fs::write(app.0.join("src/ui/button.rs"), [0xff, 0xfe, 0x00]).unwrap();
    assert!(app.run("add button --overwrite").unwrap_err().contains("Can't read"));
    assert_eq!(fs::read(app.0.join("src/ui/button.rs")).unwrap(), [0xff, 0xfe, 0x00]);
}

/// The program itself, as cargo starts it.
#[test]
fn cargo_can_start_it() {
    let app = App::new("program");
    let start = |line: &[&str]| Command::new(env!("CARGO_BIN_EXE_cargo-gesso")).args(line).current_dir(&app.0).output().unwrap();
    let out = start(&["gesso", "init"]);
    assert!(out.status.success() && out.stderr.is_empty() && app.has("src/ui/theme.rs"));
    let out = start(&["gesso", "init"]);
    assert!(!out.status.success() && out.stdout.is_empty());
    assert!(String::from_utf8(out.stderr).unwrap().contains("set up already"));
}
