//! The docs keep up with the code:
//!
//! - Every test that `spec/test-matrix.md` and `spec/standards.md` name exists. A name ending
//!   in `…` is a prefix; `module::tests::name` is checked by its last part.
//! - No two rows of the test matrix have the same ID.
//! - Every reference test in `spec/ported/*.tsv` has a verdict, and the tests it names exist.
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

/// What is wrong with a ledger of reference tests (tab-separated: library, file, group, test,
/// verdict), and how many of its tests are open. A verdict is `test <name>`, `n/a <why>`,
/// `differs <why>` or `open <why>`.
fn ledger(text: &str, fns: &BTreeSet<String>) -> (Vec<String>, usize) {
    let (mut problems, mut open) = (Vec::new(), 0);
    for (i, line) in text.lines().enumerate().skip(1) {
        let cells: Vec<&str> = line.split('\t').collect();
        let (kind, about) = cells.get(4).and_then(|v| v.split_once(' ')).unwrap_or_default();
        let fine = cells.len() == 5
            && match kind {
                "test" => resolves(about, fns),
                "n/a" | "differs" | "open" => !about.trim().is_empty(),
                _ => false,
            };
        if !fine {
            problems.push(format!("line {}: no such verdict or test: {:?}", i + 1, cells.last().unwrap_or(&"")));
        }
        open += usize::from(kind == "open");
    }
    (problems, open)
}

/// The IDs of the rows of the test matrix that more than one row has.
fn repeated_ids(matrix: &str) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let id = |line: &str| {
        let cell = line.strip_prefix("| ")?.split(" |").next()?.to_owned();
        let digits = cell.trim_start_matches(|c: char| c.is_ascii_uppercase());
        (digits.len() < cell.len() && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())).then_some(cell)
    };
    matrix.lines().filter_map(id).filter(|i| !seen.insert(i.clone())).collect()
}

pub fn check(root: &Path) -> Vec<String> {
    let mut problems = Vec::new();
    for id in repeated_ids(&fs::read_to_string(root.join("spec/test-matrix.md")).unwrap_or_default()) {
        problems.push(format!("spec/test-matrix.md: more than one row is {id}"));
    }
    let fns = functions(root);
    for doc in ["spec/test-matrix.md", "spec/standards.md"] {
        let text = fs::read_to_string(root.join(doc)).unwrap_or_default();
        for r in test_refs(&text) {
            if !resolves(&r, &fns) {
                problems.push(format!("{doc}: names a test that doesn't exist: `{r}`"));
            }
        }
    }
    if let Ok(entries) = fs::read_dir(root.join("spec/ported")) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            let text = fs::read_to_string(e.path()).unwrap_or_default();
            let (wrong, open) = ledger(&text, &fns);
            problems.extend(wrong.into_iter().map(|p| format!("spec/ported/{name}, {p}")));
            println!("spec/ported/{name}: {open} of {} reference tests open", text.lines().count().saturating_sub(1));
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
    fn a_ledger_names_real_tests_and_gives_reasons() {
        let fns = BTreeSet::from(["it_opens".to_owned()]);
        let row = |v: &str| format!("head\nBU\tf.tsx\tgroup\tname\t{v}\n");
        for good in ["test it_opens", "n/a a React ref", "differs APG says so", "open to do"] {
            let (problems, open) = ledger(&row(good), &fns);
            assert!(problems.is_empty(), "{good}: {problems:?}");
            assert_eq!(open, usize::from(good.starts_with("open")));
        }
        for bad in ["test it_closes", "n/a ", "open", "", "done it"] {
            assert_eq!(ledger(&row(bad), &fns).0.len(), 1, "{bad}");
        }
    }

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
    fn an_id_is_one_row() {
        let matrix = "| ID | Case |\n|---|---|\n| O1 | see O2 |\n| O2 | x |\n| BN1 | x |\n| O12 | x |\n| Kind | x |\n";
        assert!(repeated_ids(matrix).is_empty());
        assert_eq!(repeated_ids(&format!("{matrix}\n| O1 | y |\n| Kind | y |\n")), ["O1"]);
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
