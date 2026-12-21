//! The docs keep up with the code:
//!
//! - Every test that `spec/test-matrix.md` and `spec/standards.md` name exists. A name ending
//!   in `…` is a prefix; `module::tests::name` is checked by its last part.
//! - Every change record in `docs/changes/` has What, Why, How and Follow-ups, plus Tested
//!   from 0004 on (0001–0003 predate it), and the numbers have no gaps or duplicates.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

/// All function names in the workspace's Rust files.
fn functions(root: &Path) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut dirs = vec![root.join("crates"), root.join("xtask")];
    while let Some(dir) = dirs.pop() {
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            let p = e.path();
            if p.is_dir() {
                if p.file_name().is_some_and(|n| n != "target") {
                    dirs.push(p);
                }
            } else if p.extension().is_some_and(|x| x == "rs") {
                let text = fs::read_to_string(&p).unwrap_or_default();
                for line in text.lines() {
                    let t = line.trim_start();
                    let t = t.strip_prefix("pub ").unwrap_or(t);
                    let t = t.strip_prefix("async ").unwrap_or(t);
                    if let Some(rest) = t.strip_prefix("fn ") {
                        let name: String = rest.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect();
                        names.insert(name);
                    }
                }
            }
        }
    }
    names
}

/// Backticked tokens that look like test names: lower snake case with at least two
/// underscores (so `controls` or `Lint::allow` aren't mistaken for tests).
pub fn test_refs(markdown: &str) -> Vec<String> {
    let mut out = Vec::new();
    for (i, part) in markdown.split('`').enumerate() {
        if i % 2 == 0 {
            continue;
        }
        let last = part.rsplit("::").next().unwrap_or(part);
        let core = last.trim_end_matches('…');
        let looks = !core.is_empty() && core.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') && core.matches('_').count() >= 2;
        if looks {
            out.push(last.to_owned());
        }
    }
    out
}

fn resolves(name: &str, fns: &BTreeSet<String>) -> bool {
    match name.strip_suffix('…') {
        Some(prefix) => fns.range(prefix.to_owned()..).next().is_some_and(|f| f.starts_with(prefix)),
        None => fns.contains(name),
    }
}

/// Problems with a change record's sections (`number`, text).
pub fn record_problems(number: u32, text: &str) -> Vec<String> {
    let headings: Vec<&str> = text.lines().filter_map(|l| l.strip_prefix("## ")).collect();
    let mut required = vec!["What", "Why", "How", "Follow-ups"];
    if number >= 4 {
        required.push("Tested");
    }
    required.into_iter().filter(|r| !headings.iter().any(|h| h.starts_with(r))).map(|r| format!("missing `## {r}`")).collect()
}

pub fn check(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    let fns = functions(root);
    for doc in ["spec/test-matrix.md", "spec/standards.md"] {
        let text = fs::read_to_string(root.join(doc)).unwrap_or_default();
        for r in test_refs(&text) {
            if !resolves(&r, &fns) {
                problems.push(format!("{doc}: names a test that doesn't exist: `{r}`"));
            }
        }
    }
    let mut numbers = Vec::new();
    if let Ok(entries) = fs::read_dir(root.join("docs/changes")) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let Some(n) = name.split('-').next().and_then(|n| n.parse::<u32>().ok()) else { continue };
            numbers.push(n);
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            for p in record_problems(n, &text) {
                problems.push(format!("docs/changes/{name}: {p}"));
            }
        }
    }
    numbers.sort_unstable();
    for (i, n) in numbers.iter().enumerate() {
        if *n != i as u32 + 1 {
            problems.push(format!("docs/changes: record numbers jump or repeat at {n:04} (expected {:04})", i + 1));
            break;
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_names_are_picked_out_of_markdown() {
        let md =
            "| O1 | x | `apg_dialog_moves_focus…`, `a11y::tests::every_property_lands_on_the_node` | `Lint::allow` `controls` `bisque-test/tests/lint.rs` |";
        assert_eq!(test_refs(md), ["apg_dialog_moves_focus…", "every_property_lands_on_the_node"]);
    }

    #[test]
    fn prefixes_and_exact_names_resolve() {
        let fns: BTreeSet<String> = ["apg_dialog_moves_focus_inside_on_open".to_owned(), "zeta".to_owned()].into();
        assert!(resolves("apg_dialog_moves_focus…", &fns));
        assert!(resolves("apg_dialog_moves_focus_inside_on_open", &fns));
        assert!(!resolves("apg_dialog_moves_focus", &fns), "exact names must be exact");
        assert!(!resolves("apg_dialog_traps…", &fns));
    }

    #[test]
    fn records_need_their_sections() {
        let full = "## What\n## Why\n## How\n## Tested\n## Learned\n## Follow-ups\n";
        assert!(record_problems(12, full).is_empty());
        assert_eq!(record_problems(12, "## What\n## Why\n## How\n## Follow-ups\n"), ["missing `## Tested`"]);
        assert!(record_problems(3, "## What\n## Why\n## How\n## Follow-ups\n").is_empty(), "plan records predate Tested");
        assert!(record_problems(7, "## What\n## Why\n## How\n## Tested\n## Learned (egui)\n## Follow-ups\n").is_empty());
    }
}
