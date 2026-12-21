//! Text snapshots for trees and speech logs (PLAN §6.2 item 3).
//!
//! [`assert_snapshot!`](crate::assert_snapshot) compares a text with
//! `<crate>/tests/snapshots/<name>.snap`:
//!
//! - **Missing:** the file is written and the test passes. Review it in the diff like code.
//!   With `CI` set, a missing snapshot fails instead.
//! - **Different:** the test fails with a line diff, and the new text is written next to the
//!   file as `<name>.snap.new`.
//! - **Accepting a change:** run with `BISQUE_UPDATE=1` and the file is overwritten.
//!
//! Line endings are normalised, so a checkout with CRLF matches.
//!
//! This is our own small replacement for `insta`, which isn't vendored. The file format is
//! plain text, so moving to `insta` later is a rename.

use std::fs;
use std::path::{Path, PathBuf};

/// Compare `value` with the snapshot `name` under `<manifest_dir>/tests/snapshots`. Use the
/// [`assert_snapshot!`](crate::assert_snapshot) macro, which fills in the calling crate.
#[track_caller]
pub fn assert_matches(manifest_dir: &str, name: &str, value: &str) {
    let dir = Path::new(manifest_dir).join("tests").join("snapshots");
    let update = std::env::var_os("BISQUE_UPDATE").is_some_and(|v| v != "0");
    let ci = std::env::var_os("CI").is_some();
    if let Err(e) = check(&dir, name, value, update, ci) {
        panic!("{e}");
    }
}

fn normalize(text: &str) -> String {
    let mut s = text.replace("\r\n", "\n");
    if !s.ends_with('\n') {
        s.push('\n');
    }
    s
}

fn paths(dir: &Path, name: &str) -> (PathBuf, PathBuf) {
    assert!(
        !name.is_empty() && name.chars().all(|c| c.is_ascii_alphanumeric() || matches!(c, '_' | '-' | '.')) && !name.starts_with('.'),
        "snapshot name {name:?}: use letters, digits, '_', '-', '.'"
    );
    (dir.join(format!("{name}.snap")), dir.join(format!("{name}.snap.new")))
}

/// The snapshot logic, without the environment: `Err` is the failure message.
pub fn check(dir: &Path, name: &str, value: &str, update: bool, ci: bool) -> Result<(), String> {
    let (file, new_file) = paths(dir, name);
    let value = normalize(value);
    let old = fs::read_to_string(&file).ok().map(|s| normalize(&s));
    let write = |path: &Path| {
        fs::create_dir_all(dir).map_err(|e| format!("can't create {}: {e}", dir.display()))?;
        fs::write(path, &value).map_err(|e| format!("can't write {}: {e}", path.display()))
    };
    match old {
        Some(old) if old == value => {
            let _ = fs::remove_file(&new_file);
            Ok(())
        }
        _ if update => {
            write(&file)?;
            let _ = fs::remove_file(&new_file);
            Ok(())
        }
        None if ci => Err(format!("snapshot {name} is missing (CI): run the test locally and commit {}", file.display())),
        None => {
            write(&file)?;
            eprintln!("bisque-test: new snapshot written: {}", file.display());
            Ok(())
        }
        Some(old) => {
            write(&new_file)?;
            Err(format!(
                "snapshot {name} differs ({}):\n{}\nthe new text is in {}; accept it with BISQUE_UPDATE=1",
                file.display(),
                diff(&old, &value),
                new_file.display()
            ))
        }
    }
}

/// A line diff of `old` to `new`: `-` removed, `+` added, two lines of context around changes,
/// `...` for skipped stretches. Empty when equal.
pub fn diff(old: &str, new: &str) -> String {
    let ops = diff_ops(old, new);
    if ops.iter().all(|(op, _)| *op == ' ') {
        return String::new();
    }
    let near_change = |i: usize| ops[i.saturating_sub(2)..(i + 3).min(ops.len())].iter().any(|(op, _)| *op != ' ');
    let mut out = String::new();
    let mut skipped = false;
    for (i, (op, line)) in ops.iter().enumerate() {
        if *op == ' ' && !near_change(i) {
            skipped = true;
            continue;
        }
        if skipped {
            out.push_str("...\n");
            skipped = false;
        }
        out.push(*op);
        out.push(' ');
        out.push_str(line);
        out.push('\n');
    }
    if skipped {
        out.push_str("...\n");
    }
    out
}

/// The edit script, line by line: (' ' kept | '-' removed | '+' added, line). Longest common
/// subsequence; snapshots are small.
pub fn diff_ops<'a>(old: &'a str, new: &'a str) -> Vec<(char, &'a str)> {
    let a: Vec<&str> = old.lines().collect();
    let b: Vec<&str> = new.lines().collect();
    let (n, m) = (a.len(), b.len());
    // lcs[i][j]: length of the LCS of a[i..] and b[j..].
    let mut lcs = vec![vec![0u32; m + 1]; n + 1];
    for i in (0..n).rev() {
        for j in (0..m).rev() {
            lcs[i][j] = if a[i] == b[j] { lcs[i + 1][j + 1] + 1 } else { lcs[i + 1][j].max(lcs[i][j + 1]) };
        }
    }
    let (mut i, mut j) = (0, 0);
    let mut ops = Vec::with_capacity(n + m);
    while i < n || j < m {
        if i < n && j < m && a[i] == b[j] {
            ops.push((' ', a[i]));
            i += 1;
            j += 1;
        } else if i < n && (j == m || lcs[i + 1][j] >= lcs[i][j + 1]) {
            // Removals first on a tie, as diff tools print them.
            ops.push(('-', a[i]));
            i += 1;
        } else {
            ops.push(('+', b[j]));
            j += 1;
        }
    }
    ops
}

/// Compare a text with its snapshot file `tests/snapshots/<name>.snap` in the calling crate.
/// See the [module docs](crate::snapshot).
#[macro_export]
macro_rules! assert_snapshot {
    ($name:expr, $value:expr $(,)?) => {
        $crate::snapshot::assert_matches(env!("CARGO_MANIFEST_DIR"), $name, &$value)
    };
}
