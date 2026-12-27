//! `cargo gesso`: copies the files of `gesso-ui` into an app, where they are the app's own.
//!
//! ```text
//! cargo gesso init            # gesso.toml, src/ui/mod.rs and src/ui/theme.rs
//! cargo gesso add select      # src/ui/select.rs, and what it needs
//! cargo gesso list            # what there is, and what the app has
//! cargo gesso diff            # what is different here
//! ```
//!
//! A file that somebody changed is never written over, unless it is named and `--overwrite` is given.

pub mod copy;
pub mod files;

use copy::State;
use files::{with_needs, Component, ALL};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::{fs, io};

const CONFIG: &str = "gesso.toml";
const HELP: &str = "\
Copies Gesso, a finished look for bisque-ui, into your app.

cargo gesso init [--dir src/ui]        sets it up: gesso.toml, mod.rs and the theme
cargo gesso add NAME… [--overwrite]    copies components, and what they need
cargo gesso list                       what there is, and what you have
cargo gesso diff [NAME…]               your files (-) beside the ones here (+)

The files are yours. One that you changed is only written over with --overwrite.
";

/// Runs the command `args` in the folder `app` and returns what to print.
///
/// # Errors
/// What to tell the user when it can't be done. Nothing was written then, unless writing itself failed.
pub fn run(app: &Path, args: &[String]) -> Result<String, String> {
    // Cargo gives the name of the command first.
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let args = args.strip_prefix(&["gesso"]).unwrap_or(&args);
    match args {
        [] | ["help" | "--help" | "-h", ..] => Ok(HELP.to_owned()),
        ["--version" | "-V"] => Ok(format!("cargo-gesso {}\n", env!("CARGO_PKG_VERSION"))),
        ["init"] => init(app, "src/ui"),
        ["init", "--dir", dir] => init(app, dir),
        ["add", rest @ ..] => {
            let names: Vec<&str> = rest.iter().copied().filter(|a| *a != "--overwrite").collect();
            add(app, &named(&names)?, names.len() < rest.len())
        }
        ["list"] => list(app),
        ["diff", names @ ..] => diff(app, &named(names)?),
        _ => Err(format!("I don't know `{}`.\n\n{HELP}", args.join(" "))),
    }
}

fn named(names: &[&str]) -> Result<Vec<Component>, String> {
    let find = |name: &&str| {
        let all = || ALL.iter().map(|c| c.name).collect::<Vec<_>>().join(", ");
        Component::find(name).ok_or_else(|| format!("There is no `{name}`. There are: {}.", all()))
    };
    names.iter().map(find).collect()
}

/// The text of a file, or nothing when there is none.
fn read(path: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("Can't read {}: {e}", path.display())),
    }
}

fn write(path: &Path, text: &str) -> Result<(), String> {
    let made = path.parent().map_or(Ok(()), fs::create_dir_all);
    made.and_then(|()| fs::write(path, text)).map_err(|e| format!("Can't write {}: {e}", path.display()))
}

/// The folder for the files, as it is in `gesso.toml`: inside of the app, with `/`.
fn folder(dir: &str) -> Result<String, String> {
    let dir = dir.replace('\\', "/");
    let dir = dir.trim_end_matches('/');
    let fine = |part: &str| !part.is_empty() && part != "." && part != ".." && !part.contains([':', '"']);
    if dir.split('/').all(fine) {
        Ok(dir.to_owned())
    } else {
        Err(format!("`{dir}` is no folder inside of the app, such as `src/ui`."))
    }
}

/// Where the app has its files.
fn place(app: &Path) -> Result<(String, PathBuf), String> {
    let text = read(&app.join(CONFIG))?.ok_or("There is no gesso.toml here. Run `cargo gesso init` in the folder of your app first.")?;
    let value = text.lines().find_map(|l| l.trim().strip_prefix("dir")?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.split('"').next());
    let dir = folder(value.ok_or("gesso.toml has no line such as `dir = \"src/ui\"`.")?)?;
    let path = app.join(&dir);
    Ok((dir, path))
}

fn init(app: &Path, dir: &str) -> Result<String, String> {
    let dir = folder(dir)?;
    let manifest = read(&app.join("Cargo.toml"))?.ok_or("There is no Cargo.toml here. Run this in the folder of your app.")?;
    if read(&app.join(CONFIG))?.is_some() {
        return Err("This app is set up already. `cargo gesso add NAME` copies components, `cargo gesso list` shows them.".to_owned());
    }
    for taken in [format!("{dir}/mod.rs"), format!("{dir}/theme.rs"), format!("{dir}.rs")] {
        if app.join(&taken).exists() {
            return Err(format!("{taken} is there already. Choose another folder: `cargo gesso init --dir src/gesso`."));
        }
    }
    let head = "//! The look of this app, from Gesso. `cargo gesso add NAME` copies more; all of it is yours to change.\n\
        // Not everything that is copied is used at once.\n#![allow(dead_code, unused_imports)]\n\n";
    write(&app.join(&dir).join("mod.rs"), head)?;
    write(&app.join(CONFIG), &format!("# Where `cargo gesso` puts its files.\ndir = \"{dir}\"\n"))?;
    let mut out = add(app, &named(&["theme"])?, false)?;

    let module = dir.rsplit('/').next().unwrap_or(&dir);
    let has = |name: &str| {
        let own = format!("[dependencies.{name}]");
        manifest.lines().any(|l| l.trim() == own || l.trim().strip_prefix(name).is_some_and(|rest| rest.trim_start().starts_with(['=', '.'])))
    };
    out.push_str("\nNow:\n");
    if !has("egui") {
        out.push_str("  cargo add egui\n");
    }
    if !has("bisque-ui") {
        // The version that these files were tested with.
        let _ = writeln!(out, "  cargo add bisque-ui --git https://github.com/sidekickbrowserteam/bisque --tag v{}", env!("CARGO_PKG_VERSION"));
    }
    let _ = write!(
        out,
        "  mod {module};   beside the other modules of your app\n  {module}::theme::install(&ctx, {module}::Theme::default());   once, at its start\n"
    );
    Ok(out)
}

fn add(app: &Path, named: &[Component], overwrite: bool) -> Result<String, String> {
    let (dir, path) = place(app)?;
    if named.is_empty() {
        return Err("Which one? `cargo gesso list` shows what there is.".to_owned());
    }
    // First look at all, then write: nothing is half done when one of them is in the way.
    let mut found = Vec::new();
    for c in with_needs(named) {
        let state = copy::state(c, read(&path.join(format!("{}.rs", c.name)))?.as_deref());
        found.push((c, state, named.iter().any(|n| n.name == c.name)));
    }
    let own: Vec<_> = found.iter().filter(|(_, state, named)| *named && *state == State::Changed).map(|(c, ..)| c.name).collect();
    if !own.is_empty() && !overwrite {
        let names = own.join(" ");
        return Err(format!(
            "You changed {names}, so nothing was written.\n`cargo gesso diff {names}` shows what is different here, `--overwrite` replaces yours."
        ));
    }
    let mut out = String::new();
    let mut lines = Vec::new();
    for (c, state, named) in found {
        let name = format!("{dir}/{}.rs", c.name);
        let says = match state {
            State::Same => "is up to date",
            State::Changed if !named => "is changed by you and stays",
            State::Missing => "added",
            State::Older => "updated",
            State::Changed => "replaced",
        };
        if state != State::Same && (state != State::Changed || named) {
            write(&path.join(format!("{}.rs", c.name)), &copy::file(c))?;
        }
        let _ = writeln!(out, "{name} {says}");
        // Only what is new: a line that the app took out of `mod.rs` stays out.
        if state == State::Missing {
            lines.extend(c.lines());
        }
    }
    register(&path.join("mod.rs"), &lines)?;
    Ok(out)
}

/// Adds those of `lines` to `mod.rs` that it doesn't have.
fn register(path: &Path, lines: &[String]) -> Result<(), String> {
    let old = read(path)?.unwrap_or_default();
    let new: Vec<_> = lines.iter().filter(|l| !old.lines().any(|o| o.trim() == l.as_str())).collect();
    if new.is_empty() {
        return Ok(());
    }
    let mut text = old;
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for line in new {
        text.push_str(line);
        text.push('\n');
    }
    write(path, &text)
}

fn list(app: &Path) -> Result<String, String> {
    // Also useful before the app is set up.
    let path = if read(&app.join(CONFIG))?.is_some() { Some(place(app)?.1) } else { None };
    let mut out = String::new();
    for c in ALL {
        let text = path.as_ref().map_or(Ok(None), |p| read(&p.join(format!("{}.rs", c.name))))?;
        let says = match copy::state(*c, text.as_deref()) {
            State::Missing => "-",
            State::Same => "up to date",
            State::Older => "newer here",
            State::Changed => "yours",
        };
        let _ = writeln!(out, "{:<10} {says:<10} {}", c.name, c.about());
    }
    Ok(out)
}

fn diff(app: &Path, named: &[Component]) -> Result<String, String> {
    let (dir, path) = place(app)?;
    let mut out = String::new();
    for c in if named.is_empty() { ALL } else { named } {
        let name = format!("{dir}/{}.rs", c.name);
        match read(&path.join(format!("{}.rs", c.name)))? {
            Some(text) => {
                let lines = copy::diff(&copy::body(&text), &c.body());
                if !lines.is_empty() {
                    let _ = writeln!(out, "{name}: yours (-), here (+)\n{lines}");
                }
            }
            None if named.is_empty() => {}
            None => return Err(format!("{name} isn't there. `cargo gesso add {}` copies it.", c.name)),
        }
    }
    Ok(if out.is_empty() { "Nothing is different.\n".to_owned() } else { out })
}
