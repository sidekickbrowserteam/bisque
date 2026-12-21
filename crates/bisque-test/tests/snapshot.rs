//! Snapshot files and the line diff.

use std::fs;
use std::path::PathBuf;

use bisque_test::snapshot::{check, diff, diff_ops};
use proptest::prelude::*;

fn dir(name: &str) -> PathBuf {
    let d = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("snapshots").join(name);
    let _ = fs::remove_dir_all(&d);
    d
}

#[test]
fn a_missing_snapshot_is_written_and_then_matches() {
    let d = dir("missing");
    check(&d, "tree", "a\nb", false, false).unwrap();
    assert_eq!(fs::read_to_string(d.join("tree.snap")).unwrap(), "a\nb\n");
    check(&d, "tree", "a\nb\n", false, false).unwrap();
    check(&d, "tree", "a\r\nb\r\n", false, false).expect("CRLF checkouts match");
}

#[test]
fn a_missing_snapshot_fails_on_ci() {
    let d = dir("ci");
    let e = check(&d, "tree", "a", false, true).unwrap_err();
    assert!(e.contains("missing"), "{e}");
    assert!(!d.join("tree.snap").exists());
}

#[test]
fn a_difference_fails_with_a_diff_and_writes_the_new_text_aside() {
    let d = dir("differs");
    check(&d, "tree", "Button \"OK\"\nButton \"Cancel\"\n", false, false).unwrap();
    let e = check(&d, "tree", "Button \"OK\"\nButton \"Close\"\n", false, false).unwrap_err();
    assert!(e.contains("- Button \"Cancel\"") && e.contains("+ Button \"Close\""), "{e}");
    assert_eq!(fs::read_to_string(d.join("tree.snap.new")).unwrap(), "Button \"OK\"\nButton \"Close\"\n");
    assert_eq!(fs::read_to_string(d.join("tree.snap")).unwrap(), "Button \"OK\"\nButton \"Cancel\"\n", "the reviewed file is untouched");
    // Accepting it.
    check(&d, "tree", "Button \"OK\"\nButton \"Close\"\n", true, false).unwrap();
    assert!(!d.join("tree.snap.new").exists());
    check(&d, "tree", "Button \"OK\"\nButton \"Close\"\n", false, false).unwrap();
}

#[test]
fn a_match_removes_a_stale_new_file() {
    let d = dir("stale");
    check(&d, "t", "x", false, false).unwrap();
    let _ = check(&d, "t", "y", false, false);
    assert!(d.join("t.snap.new").exists());
    check(&d, "t", "x", false, false).unwrap();
    assert!(!d.join("t.snap.new").exists());
}

#[test]
#[should_panic(expected = "snapshot name")]
fn names_cannot_escape_the_folder() {
    let _ = check(&dir("names"), "../evil", "x", false, false);
}

#[test]
fn the_diff_shows_context_and_skips_the_rest() {
    let old: String = (0..20).map(|i| format!("line {i}\n")).collect();
    let new = old.replace("line 10\n", "line ten\n");
    let d = diff(&old, &new);
    assert_eq!(d, "...\n  line 8\n  line 9\n- line 10\n+ line ten\n  line 11\n  line 12\n...\n");
    assert_eq!(diff(&old, &old), "");
}

fn lines() -> impl Strategy<Value = String> {
    prop::collection::vec(prop::sample::select(vec!["a", "b", "c", "dialog", "button", ""]), 0..30).prop_map(|v| v.iter().map(|l| format!("{l}\n")).collect())
}

proptest! {
    /// The edit script rebuilds both sides: kept + removed lines are the old text, kept +
    /// added lines the new one. And it is minimal: kept lines are a longest common subsequence,
    /// so diffing a text with itself changes nothing.
    #[test]
    fn the_diff_rebuilds_both_sides(old in lines(), new in lines()) {
        let ops = diff_ops(&old, &new);
        let side = |keep: char| ops.iter().filter(|(op, _)| *op == ' ' || *op == keep).map(|(_, l)| format!("{l}\n")).collect::<String>();
        prop_assert_eq!(side('-'), old.clone());
        prop_assert_eq!(side('+'), new.clone());
        prop_assert!(diff_ops(&old, &old).iter().all(|(op, _)| *op == ' '));
        prop_assert_eq!(diff(&old, &new).is_empty(), old == new);
    }

    #[test]
    fn the_diff_is_never_longer_than_both_texts(old in lines(), new in lines()) {
        let ops = diff_ops(&old, &new);
        prop_assert!(ops.len() <= old.lines().count() + new.lines().count());
    }
}
