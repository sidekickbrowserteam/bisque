//! Planted bugs: parse `xtask/mutants.txt`, plant each one, run its tests, restore.

use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

#[derive(Debug, Clone, PartialEq)]
pub struct Mutant {
    pub group: String,
    pub tests: Vec<String>,
    pub name: String,
    pub file: String,
    pub old: String,
    pub new: String,
}

#[derive(Default)]
pub struct Filter {
    pub group: Option<String>,
    pub name: Option<String>,
    pub list: bool,
}

/// Parse the mutants file (format in its header).
pub fn parse(text: &str) -> Result<Vec<Mutant>, String> {
    let mut out: Vec<Mutant> = Vec::new();
    let (mut group, mut tests) = (String::new(), Vec::new());
    // The body being collected: None, Some(false) old, Some(true) new.
    let mut body: Option<bool> = None;
    for (n, line) in text.lines().enumerate() {
        let err = |m: &str| format!("mutants.txt:{}: {m}", n + 1);
        if let Some(g) = line.strip_prefix("## group: ") {
            group = g.trim().to_owned();
            body = None;
        } else if line.starts_with("## about: ") {
            body = None;
        } else if let Some(t) = line.strip_prefix("## tests: ") {
            tests = t.split_whitespace().map(str::to_owned).collect();
            body = None;
        } else if let Some(name) = line.strip_prefix("### ") {
            if group.is_empty() || tests.is_empty() {
                return Err(err("a mutant before its group's `## group:` and `## tests:`"));
            }
            out.push(Mutant {
                group: group.clone(),
                tests: tests.clone(),
                name: name.trim().to_owned(),
                file: String::new(),
                old: String::new(),
                new: String::new(),
            });
            body = None;
        } else if let Some(f) = line.strip_prefix("file: ").filter(|_| body.is_none()) {
            out.last_mut().ok_or_else(|| err("`file:` outside a mutant"))?.file = f.trim().to_owned();
        } else if line == "--- old" {
            body = Some(false);
        } else if line == "--- new" {
            body = Some(true);
        } else if let Some(is_new) = body {
            let m = out.last_mut().ok_or_else(|| err("code outside a mutant"))?;
            let b = if is_new { &mut m.new } else { &mut m.old };
            b.push_str(line);
            b.push('\n');
        } else if !(line.is_empty() || line.starts_with('#')) {
            return Err(err(&format!("unexpected line {line:?}")));
        }
    }
    for m in &mut out {
        m.old = m.old.trim_end_matches('\n').to_owned();
        m.new = m.new.trim_end_matches('\n').to_owned();
        if m.file.is_empty() || m.old.trim().is_empty() {
            return Err(format!("mutant {:?}: needs `file:` and `--- old` code", m.name));
        }
    }
    let mut names: Vec<&str> = out.iter().map(|m| m.name.as_str()).collect();
    names.sort_unstable();
    if let Some(w) = names.windows(2).find(|w| w[0] == w[1]) {
        return Err(format!("two mutants are named {:?}", w[0]));
    }
    Ok(out)
}

/// Where `pattern` occurs in `source`, ignoring all whitespace: the byte ranges in `source`
/// (from the first to the last non-whitespace character of each match).
pub fn find(source: &str, pattern: &str) -> Vec<(usize, usize)> {
    let src: Vec<(usize, char)> = source.char_indices().filter(|(_, c)| !c.is_whitespace()).collect();
    let pat: Vec<char> = pattern.chars().filter(|c| !c.is_whitespace()).collect();
    if pat.is_empty() || pat.len() > src.len() {
        return Vec::new();
    }
    let mut hits = Vec::new();
    for start in 0..=src.len() - pat.len() {
        if src[start..start + pat.len()].iter().map(|(_, c)| *c).eq(pat.iter().copied()) {
            let (first, _) = src[start];
            let (last, c) = src[start + pat.len() - 1];
            hits.push((first, last + c.len_utf8()));
        }
    }
    hits
}

/// `source` with the one match of `old` replaced by `new`.
pub fn plant(source: &str, old: &str, new: &str) -> Result<String, String> {
    match find(source, old).as_slice() {
        [(a, b)] => Ok(format!("{}{}{}", &source[..*a], new.trim(), &source[*b..])),
        [] => Err("stale: the code isn't there any more".into()),
        many => Err(format!("ambiguous: the code occurs {} times", many.len())),
    }
}

/// Puts a file back when dropped, even if the test run panics or is interrupted by an error.
struct Restore<'a> {
    path: &'a Path,
    original: String,
}

impl Drop for Restore<'_> {
    fn drop(&mut self) {
        if let Err(e) = fs::write(self.path, &self.original) {
            eprintln!("!! could not restore {}: {e}", self.path.display());
        }
    }
}

enum Outcome {
    Caught(Vec<String>),
    Missed,
    Stale(String),
    CompileError,
}

fn run_one(m: &Mutant) -> Outcome {
    let root = crate::root();
    let path = root.join(&m.file);
    let original = match fs::read_to_string(&path) {
        Ok(s) => s,
        Err(e) => return Outcome::Stale(format!("can't read {}: {e}", m.file)),
    };
    let planted = match plant(&original, &m.old, &m.new) {
        Ok(s) => s,
        Err(e) => return Outcome::Stale(e),
    };
    let _restore = Restore { path: &path, original };
    if let Err(e) = fs::write(&path, planted) {
        return Outcome::Stale(format!("can't write {}: {e}", m.file));
    }
    let mut args = vec!["test".to_owned(), "--offline".into(), "--no-fail-fast".into(), "--profile".into(), "fast".into()];
    args.extend(m.tests.iter().cloned());
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())).args(&args).current_dir(&root).output();
    let Ok(out) = out else { return Outcome::CompileError };
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    if text.contains("error[E") || text.contains("error: could not compile") {
        return Outcome::CompileError;
    }
    let failed: Vec<String> = text.lines().filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED").map(str::to_owned)).collect();
    if failed.is_empty() {
        Outcome::Missed
    } else {
        Outcome::Caught(failed)
    }
}

/// Plant every selected mutant; true if all are caught.
pub fn run(filter: &Filter) -> bool {
    let file = crate::root().join("xtask").join("mutants.txt");
    let all = match fs::read_to_string(&file).map_err(|e| e.to_string()).and_then(|t| parse(&t)) {
        Ok(m) => m,
        Err(e) => {
            eprintln!("{e}");
            return false;
        }
    };
    let chosen: Vec<&Mutant> = all
        .iter()
        .filter(|m| filter.group.as_ref().is_none_or(|g| &m.group == g))
        .filter(|m| filter.name.as_ref().is_none_or(|n| m.name.contains(n.as_str())))
        .collect();
    if filter.list {
        for m in &chosen {
            let state = fs::read_to_string(crate::root().join(&m.file)).map(|s| find(&s, &m.old).len()).unwrap_or(0);
            eprintln!("{:<10} {:<45} {}", m.group, m.name, if state == 1 { "ok" } else { "STALE" });
        }
        return chosen.iter().all(|m| fs::read_to_string(crate::root().join(&m.file)).map(|s| find(&s, &m.old).len() == 1).unwrap_or(false));
    }
    let start = Instant::now();
    let (mut caught, mut bad) = (0, Vec::new());
    for (i, m) in chosen.iter().enumerate() {
        let t = Instant::now();
        let outcome = run_one(m);
        let secs = t.elapsed().as_secs_f32();
        let line = match &outcome {
            Outcome::Caught(f) => {
                caught += 1;
                format!("caught by {}: {}", f.len(), f.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
            }
            Outcome::Missed => "NOT CAUGHT".into(),
            Outcome::Stale(e) => format!("STALE ({e})"),
            Outcome::CompileError => "COMPILE ERROR (the mutant no longer fits the code)".into(),
        };
        eprintln!("[{}/{}] {}: {} ({secs:.0} s)", i + 1, chosen.len(), m.name, line);
        if !matches!(outcome, Outcome::Caught(_)) {
            bad.push(format!("{} / {}: {line}", m.group, m.name));
        }
    }
    eprintln!("\nmutants: {caught}/{} caught in {:.0} s", chosen.len(), start.elapsed().as_secs_f32());
    for b in &bad {
        eprintln!("  {b}");
    }
    bad.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whitespace_is_ignored_when_matching() {
        let src = "fn f() {\n    if a &&\n        b {\n        go();\n    }\n}\n";
        assert_eq!(find(src, "if a && b {").len(), 1);
        assert_eq!(plant(src, "if a && b {", "if a {").unwrap(), "fn f() {\n    if a {\n        go();\n    }\n}\n");
    }

    #[test]
    fn stale_and_ambiguous_mutants_are_reported() {
        assert!(plant("a(); a();", "b();", "").unwrap_err().starts_with("stale"));
        assert!(plant("a(); a();", "a();", "").unwrap_err().starts_with("ambiguous"));
    }

    #[test]
    fn the_file_format_parses() {
        let text = "# c\n## group: g\n## about: x\n## tests: -p a --test b\n\n### one\nfile: f.rs\n--- old\nx();\n  y();\n--- new\n\n### two\nfile: g.rs\n--- old\nz\n--- new\nw\n";
        let m = parse(text).unwrap();
        assert_eq!(m.len(), 2);
        assert_eq!(m[0].tests, ["-p", "a", "--test", "b"]);
        assert_eq!((m[0].old.as_str(), m[0].new.as_str()), ("x();\n  y();", ""));
        assert_eq!((m[1].file.as_str(), m[1].new.as_str()), ("g.rs", "w"));
        assert!(parse("### x\n").is_err(), "a mutant needs a group");
        assert!(parse("## group: g\n## tests: t\n### a\nfile: f\n--- old\nx\n### a\nfile: f\n--- old\ny\n").unwrap_err().contains("two mutants"));
    }

    #[test]
    fn the_real_mutants_file_parses_and_none_is_stale() {
        let text = fs::read_to_string(crate::root().join("xtask/mutants.txt")).unwrap();
        let all = parse(&text).unwrap();
        assert!(all.len() >= 50);
        for m in &all {
            let src = fs::read_to_string(crate::root().join(&m.file)).unwrap_or_default();
            assert_eq!(find(&src, &m.old).len(), 1, "{} / {}: stale or ambiguous in {}", m.group, m.name, m.file);
        }
    }
}
