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
    /// Groups, separated by commas.
    pub group: Option<String>,
    pub name: Option<String>,
    pub list: bool,
    /// Only every `n`th mutant, starting at the `i`th (from 0).
    pub shard: Option<(usize, usize)>,
    /// Only mutants in files that differ from this commit, and mutants it doesn't have.
    pub changed: Option<String>,
}

/// Parse `--shard I/N` (I from 1).
pub fn parse_shard(s: &str) -> Option<(usize, usize)> {
    let (i, n) = s.split_once('/')?;
    let (i, n) = (i.parse::<usize>().ok()?, n.parse::<usize>().ok()?);
    (1..=n).contains(&i).then(|| (i - 1, n))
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

/// Where runs note which test target caught each mutant (its name, a tab, `cargo test` arguments; the
/// last line wins). Shared by the parallel copies through this variable.
const HINTS: &str = "BISQUE_MUTANT_HINTS";

fn hints_path() -> std::path::PathBuf {
    std::env::var_os(HINTS).map_or_else(|| crate::root().join("target").join("mutants-first.txt"), Into::into)
}

/// The same notes, kept in the repository, so a fresh checkout (GitHub, a new contributor) starts with them.
/// `mutants --save-hints` brings them up to date. A wrong or missing one only costs time.
fn saved_hints_path() -> std::path::PathBuf {
    crate::root().join("xtask").join("mutants-first.txt")
}

fn read_hints() -> std::collections::HashMap<String, Vec<String>> {
    let mut hints = std::collections::HashMap::new();
    for path in [saved_hints_path(), hints_path()] {
        hints.extend(parse_hints(&fs::read_to_string(path).unwrap_or_default()));
    }
    hints
}

/// The hints of the mutants there are, one per line in the file's own order, so that diffs stay small.
fn hint_lines(all: &[Mutant], hints: &std::collections::HashMap<String, Vec<String>>) -> String {
    all.iter().filter_map(|m| Some(format!("{}\t{}\n", m.name, hints.get(&m.name)?.join(" ")))).collect()
}

/// Write what this machine learnt into the repository's file.
pub fn save_hints() -> bool {
    let all = fs::read_to_string(crate::root().join("xtask").join("mutants.txt")).map_err(|e| e.to_string()).and_then(|t| parse(&t));
    match all.and_then(|all| fs::write(saved_hints_path(), hint_lines(&all, &read_hints())).map_err(|e| e.to_string())) {
        Ok(()) => true,
        Err(e) => {
            eprintln!("{e}");
            false
        }
    }
}

fn parse_hints(text: &str) -> std::collections::HashMap<String, Vec<String>> {
    text.lines().filter_map(|l| l.split_once('\t')).map(|(name, args)| (name.to_owned(), args.split_whitespace().map(str::to_owned).collect())).collect()
}

/// The first test target cargo says to rerun (``error: 1 target failed: `-p a --test b` ``).
fn failed_target(output: &str) -> Option<String> {
    output.lines().find_map(|l| l.trim().strip_prefix('`')?.strip_suffix('`').filter(|a| a.starts_with("-p ")).map(str::to_owned))
}

fn note_hint(name: &str, target: &str) {
    use std::io::Write;
    // Only a shortcut for the next run: failing to write it changes no result.
    if let Ok(mut f) = fs::OpenOptions::new().create(true).append(true).open(hints_path()) {
        let _ = f.write_all(format!("{name}\t{target}\n").as_bytes());
    }
}

enum Outcome {
    Caught(Vec<String>),
    Missed,
    Stale(String),
    CompileError,
    /// Cargo or the tests were cut short: this says nothing about the mutant.
    NotRun(String),
}

/// Run one mutant. `first` is the test target that caught it last time: if that still catches it,
/// the rest of the group need not be built. Only the whole group can say "not caught".
fn run_one(m: &Mutant, first: Option<&Vec<String>>) -> Outcome {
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
    if let Some(first) = first.filter(|f| **f != m.tests) {
        if let Outcome::Caught(by) = test(&root, m, first) {
            return Outcome::Caught(by);
        }
    }
    test(&root, m, &m.tests)
}

fn test(root: &Path, m: &Mutant, tests: &[String]) -> Outcome {
    let mut args = vec!["test".to_owned(), "--offline".into(), "--no-fail-fast".into(), "--profile".into(), "fast".into()];
    args.extend(tests.iter().cloned());
    args.extend(["--".to_owned(), "--skip".to_owned(), crate::SPEED.to_owned()]);
    let out = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into())).args(&args).current_dir(root).output();
    let out = match out {
        Ok(out) => out,
        Err(e) => return Outcome::NotRun(format!("can't start cargo: {e}")),
    };
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    let outcome = judge(out.status.success(), &text);
    if matches!(outcome, Outcome::CompileError) {
        // Why: the code may not compile without the mutant either.
        for line in text.lines().skip_while(|l| !l.starts_with("error")).take(12) {
            eprintln!("    {line}");
        }
    }
    if let (Outcome::Caught(_), Some(target)) = (&outcome, failed_target(&text)) {
        note_hint(&m.name, &target);
    }
    outcome
}

/// What cargo's output says about the mutant. Only a run in which every test passed misses it.
fn judge(success: bool, text: &str) -> Outcome {
    // A compiler that was killed "could not compile" either, but not "due to" an error it found.
    if text.contains("error[E") || text.lines().any(|l| l.starts_with("error: could not compile") && l.contains(" due to ")) {
        return Outcome::CompileError;
    }
    let failed: Vec<String> = text.lines().filter_map(|l| l.strip_prefix("test ")?.strip_suffix(" ... FAILED").map(str::to_owned)).collect();
    if !failed.is_empty() {
        return Outcome::Caught(failed);
    }
    if success && text.contains("test result: ok") {
        return Outcome::Missed;
    }
    let why = text.lines().rev().find(|l| l.starts_with("error")).unwrap_or("no test results");
    Outcome::NotRun(why.to_owned())
}

/// The first of `groups` (separated by commas) that has no mutants: a typo would otherwise run
/// nothing and pass.
fn unknown_group<'a>(all: &[Mutant], groups: &'a str) -> Option<&'a str> {
    groups.split(',').find(|g| !all.iter().any(|m| m.group == *g))
}

/// The files that differ between `base` and what is checked out, and the names of the mutants `base` has.
fn changed_since(base: &str) -> Result<(Vec<String>, Vec<String>), String> {
    let git = |args: &[&str]| -> Result<String, String> {
        let out = Command::new("git").args(args).current_dir(crate::root()).output().map_err(|e| format!("git: {e}"))?;
        if !out.status.success() {
            return Err(format!("git {}: {}", args.join(" "), String::from_utf8_lossy(&out.stderr).trim()));
        }
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    };
    let files = git(&["diff", "--name-only", base, "--"])?.lines().map(str::to_owned).collect();
    let known = parse(&git(&["show", &format!("{base}:xtask/mutants.txt")])?)?.into_iter().map(|m| m.name).collect();
    Ok((files, known))
}

/// Can a change to `files` alter what this mutant's tests say? Its own file, one of its test files, or it is new.
fn is_affected(m: &Mutant, files: &[String], known: &[String]) -> bool {
    let test_file = |f: &String| m.tests.windows(2).any(|w| w[0] == "--test" && f.ends_with(&format!("/tests/{}.rs", w[1])));
    !known.contains(&m.name) || files.iter().any(|f| *f == m.file || test_file(f))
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
    if let Some(g) = filter.group.as_ref().and_then(|g| unknown_group(&all, g)) {
        eprintln!("no group {g:?} in {}", file.display());
        return false;
    }
    let (files, known) = match filter.changed.as_deref().map(changed_since).transpose() {
        Ok(c) => c.unwrap_or_default(),
        Err(e) => {
            eprintln!("{e}");
            return false;
        }
    };
    let chosen: Vec<&Mutant> = all
        .iter()
        .filter(|m| filter.changed.is_none() || is_affected(m, &files, &known))
        .filter(|m| filter.group.as_ref().is_none_or(|g| g.split(',').any(|g| m.group == g)))
        .filter(|m| filter.name.as_ref().is_none_or(|n| m.name.contains(n.as_str())))
        .enumerate()
        .filter(|(i, _)| filter.shard.is_none_or(|(k, n)| i % n == k))
        .map(|(_, m)| m)
        .collect();
    if filter.list {
        for m in &chosen {
            let state = fs::read_to_string(crate::root().join(&m.file)).map(|s| find(&s, &m.old).len()).unwrap_or(0);
            eprintln!("{:<10} {:<45} {}", m.group, m.name, if state == 1 { "ok" } else { "STALE" });
        }
        return chosen.iter().all(|m| fs::read_to_string(crate::root().join(&m.file)).map(|s| find(&s, &m.old).len() == 1).unwrap_or(false));
    }
    let hints = read_hints();
    let start = Instant::now();
    let (mut caught, mut bad) = (0, Vec::new());
    for (i, m) in chosen.iter().enumerate() {
        let t = Instant::now();
        let outcome = run_one(m, hints.get(&m.name));
        let secs = t.elapsed().as_secs_f32();
        let line = match &outcome {
            Outcome::Caught(f) => {
                caught += 1;
                format!("caught by {}: {}", f.len(), f.iter().take(2).cloned().collect::<Vec<_>>().join(", "))
            }
            Outcome::Missed => "NOT CAUGHT".into(),
            Outcome::Stale(e) => format!("STALE ({e})"),
            Outcome::CompileError => "COMPILE ERROR (the mutant no longer fits the code)".into(),
            Outcome::NotRun(e) => format!("NOT RUN ({e})"),
        };
        eprintln!("[{}/{}] {}: {} ({secs:.0} s)", i + 1, chosen.len(), m.name, line);
        if !matches!(outcome, Outcome::Caught(_)) {
            bad.push(format!("{} / {}: {line}", m.group, m.name));
        }
        if matches!(outcome, Outcome::NotRun(_)) {
            eprintln!("stopped: the tests were cut short, so {} mutants have no result", chosen.len() - i);
            break;
        }
    }
    eprintln!("\nmutants: {caught}/{} caught in {:.0} s", chosen.len(), start.elapsed().as_secs_f32());
    for b in &bad {
        eprintln!("  {b}");
    }
    bad.is_empty()
}

/// Bring `to` in line with the workspace's own files (tracked and new, not ignored). Files that
/// are already equal aren't touched, so the copy's incremental builds stay warm.
fn mirror(from: &Path, to: &Path) -> Result<(), String> {
    let list = |dir: &Path, args: &[&str]| -> Result<Vec<String>, String> {
        let out = Command::new("git").args(args).current_dir(dir).output().map_err(|e| format!("git: {e}"))?;
        if !out.status.success() {
            return Err(String::from_utf8_lossy(&out.stderr).into_owned());
        }
        Ok(String::from_utf8_lossy(&out.stdout).split('\0').filter(|f| !f.is_empty()).map(str::to_owned).collect())
    };
    let files = list(from, &["ls-files", "-z", "--cached", "--others", "--exclude-standard"])?;
    let manifest = to.join("target").join("mirrored.txt");
    let before = fs::read_to_string(&manifest).unwrap_or_default();
    // A file that went away here goes away there (only files an earlier mirror put there).
    for gone in before.lines().filter(|f| !files.iter().any(|x| x == f) || !from.join(f).exists()) {
        let _ = fs::remove_file(to.join(gone));
    }
    for f in files.iter().filter(|f| from.join(f).is_file()) {
        let (src, dst) = (from.join(f), to.join(f));
        let bytes = fs::read(&src).map_err(|e| format!("{f}: {e}"))?;
        if fs::read(&dst).is_ok_and(|b| b == bytes) {
            continue;
        }
        if let Some(dir) = dst.parent() {
            fs::create_dir_all(dir).map_err(|e| format!("{f}: {e}"))?;
        }
        fs::write(&dst, bytes).map_err(|e| format!("{f}: {e}"))?;
    }
    fs::create_dir_all(to.join("target")).map_err(|e| e.to_string())?;
    fs::write(&manifest, files.join("\n")).map_err(|e| e.to_string())
}

/// Run the selected mutants in `jobs` private copies of the workspace at once
/// (`target/mutants/<n>`): each plants its bugs in its own files, so they can't see each other's
/// and the working tree isn't touched. True if all are caught in every copy.
pub fn run_parallel(filter: &Filter, jobs: usize) -> bool {
    let root = crate::root();
    let threads = std::thread::available_parallelism().map_or(4, |n| n.get());
    let build_jobs = (threads / jobs).max(1).to_string();
    let mut running = Vec::new();
    let mut ok = true;
    for i in 1..=jobs {
        let copy = root.join("target").join("mutants").join(i.to_string());
        let log = root.join("target").join(format!("mutants-{i}.log"));
        let started = fs::create_dir_all(&copy).map_err(|e| e.to_string()).and_then(|()| mirror(&root, &copy)).and_then(|()| {
            let file = fs::File::create(&log).map_err(|e| e.to_string())?;
            let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
            cmd.args(["run", "--offline", "--quiet", "--profile", "fast", "-p", "xtask", "--", "mutants", "--shard", &format!("{i}/{jobs}")]);
            if let Some(g) = &filter.group {
                cmd.args(["--group", g]);
            }
            if let Some(n) = &filter.name {
                cmd.args(["--name", n]);
            }
            // Cargo sets these for this process; the copy must find its own.
            cmd.env_remove("CARGO_MANIFEST_DIR")
                .env_remove("CARGO_TARGET_DIR")
                .env("CARGO_BUILD_JOBS", &build_jobs)
                .env("RUST_TEST_THREADS", &build_jobs)
                .env(HINTS, hints_path());
            cmd.current_dir(&copy).stdout(file.try_clone().map_err(|e| e.to_string())?).stderr(file).spawn().map_err(|e| e.to_string())
        });
        match started {
            Ok(child) => running.push((i, log, child)),
            Err(e) => {
                eprintln!("copy {i}: {e}");
                ok = false;
            }
        }
    }
    for (i, log, mut child) in running {
        let passed = child.wait().is_ok_and(|s| s.success());
        let text = fs::read_to_string(&log).unwrap_or_default();
        let summary = text.rfind("\nmutants: ").map_or("no summary: it didn't finish", |at| text[at..].trim());
        eprintln!("copy {i}/{jobs}: {summary} (log: {})", log.display());
        ok &= passed;
    }
    ok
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
    fn a_run_cut_short_is_not_a_missed_mutant() {
        assert!(matches!(judge(true, "test a ... ok\ntest result: ok. 1 passed"), Outcome::Missed));
        assert!(matches!(judge(false, "test a ... FAILED\ntest result: FAILED."), Outcome::Caught(f) if f == ["a"]));
        assert!(matches!(judge(false, "error: could not compile `x` (lib) due to 1 previous error"), Outcome::CompileError));
        let killed = "error: could not compile `x` (lib)\n\nCaused by:\n  process didn't exit successfully";
        for (ok, text) in [(false, ""), (true, ""), (false, killed), (false, "test a ... ok\nerror: test failed, to rerun pass `--lib`")] {
            assert!(matches!(judge(ok, text), Outcome::NotRun(_)), "{text:?}");
        }
    }

    #[test]
    fn a_misspelt_group_is_reported() {
        let all = parse(&fs::read_to_string(crate::root().join("xtask").join("mutants.txt")).unwrap()).unwrap();
        assert_eq!(unknown_group(&all, "xtask,overlay"), None);
        assert_eq!(unknown_group(&all, "xtask,overlays"), Some("overlays"));
        assert_eq!(unknown_group(&all, ""), Some(""));
    }

    #[test]
    fn only_mutants_a_change_can_affect_are_chosen() {
        let all = parse("## group: g\n## tests: -p a --test b\n\n### one\nfile: src/f.rs\n--- old\nx\n--- new\ny\n").unwrap();
        let known = vec!["one".to_owned()];
        let affected = |file: &str, known: &[String]| is_affected(&all[0], &[file.to_owned()], known);
        assert!(affected("src/f.rs", &known), "its own file");
        assert!(affected("crates/a/tests/b.rs", &known), "a test that should catch it");
        assert!(!affected("crates/a/tests/c.rs", &known) && !affected("README.md", &known), "anything else");
        assert!(affected("README.md", &[]), "it is new");
    }

    #[test]
    fn saved_hints_keep_the_order_of_the_mutants_and_drop_old_names() {
        let all = parse("## group: g\n## tests: -p a\n\n### one\nfile: f\n--- old\nx\n--- new\ny\n\n### two\nfile: f\n--- old\nx\n--- new\ny\n").unwrap();
        let hints = parse_hints("two\t-p a --test b\ngone\t-p a --lib\none\t-p a --lib\n");
        assert_eq!(hint_lines(&all, &hints), "one\t-p a --lib\ntwo\t-p a --test b\n");
    }

    #[test]
    fn hints_name_the_target_that_failed_and_the_last_one_wins() {
        let out = "error: test failed, to rerun pass `-p bisque-ui --test menu`\nerror: 2 targets failed:\n    `-p bisque-ui --test menu`\n    `-p bisque-core --lib`\n";
        assert_eq!(failed_target(out).as_deref(), Some("-p bisque-ui --test menu"));
        assert_eq!(failed_target("test result: ok"), None);
        let h = parse_hints("a\t-p x --lib\nb: c\t-p y\na\t-p z --test t\nbroken line\n");
        assert_eq!(h["a"], ["-p", "z", "--test", "t"]);
        assert_eq!((h.len(), h["b: c"].len()), (2, 2));
    }

    #[test]
    fn shards_parse_and_are_counted_from_one() {
        assert_eq!(parse_shard("1/3"), Some((0, 3)));
        assert_eq!(parse_shard("3/3"), Some((2, 3)));
        for bad in ["0/3", "4/3", "3", "a/b", "1/0", ""] {
            assert_eq!(parse_shard(bad), None, "{bad:?}");
        }
    }

    #[test]
    fn a_mirror_follows_edits_new_files_and_removals_and_leaves_equal_files_alone() {
        let base = std::env::temp_dir().join(format!("bisque-mirror-{}", std::process::id()));
        let (from, to) = (base.join("from"), base.join("to"));
        fs::create_dir_all(from.join("d")).unwrap();
        assert!(Command::new("git").args(["init", "-q"]).current_dir(&from).status().unwrap().success());
        fs::write(from.join("a.txt"), "a").unwrap();
        fs::write(from.join("d/b.txt"), "b").unwrap();
        fs::write(from.join("skip.log"), "x").unwrap();
        fs::write(from.join(".gitignore"), "*.log\n").unwrap();
        mirror(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(to.join("d/b.txt")).unwrap(), "b");
        assert!(!to.join("skip.log").exists(), "ignored files stay behind");
        let stamp = fs::metadata(to.join("a.txt")).unwrap().modified().unwrap();
        fs::write(from.join("d/b.txt"), "changed").unwrap();
        fs::write(from.join("c.txt"), "c").unwrap();
        fs::remove_file(from.join(".gitignore")).unwrap();
        fs::remove_file(from.join("skip.log")).unwrap();
        mirror(&from, &to).unwrap();
        assert_eq!(fs::read_to_string(to.join("d/b.txt")).unwrap(), "changed");
        assert!(to.join("c.txt").exists() && !to.join(".gitignore").exists());
        assert_eq!(fs::metadata(to.join("a.txt")).unwrap().modified().unwrap(), stamp, "an equal file isn't rewritten");
        fs::remove_dir_all(&base).unwrap();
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
