//! What a copied file says about itself, and whether somebody changed it since.

use crate::files::{unix, Component};

/// How a file in the app compares with the one here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Missing,
    /// The same as here.
    Same,
    /// As it was copied, and it is different here now.
    Older,
    /// Changed since it was copied, or never copied.
    Changed,
}

/// FNV-1a. The standard library's hash may be another one in the next version of Rust, and this one is stored in files.
pub fn hash(text: &str) -> u64 {
    text.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3))
}

const START: &str = "// Gesso ";

/// The whole file, as it is written into the app.
pub fn file(c: Component) -> String {
    let body = c.body();
    format!("{START}{} {} {:016x}. This file is yours: change it.\n{body}", env!("CARGO_PKG_VERSION"), c.name, hash(&body))
}

/// The hash in the first line, and the rest.
fn split(text: &str) -> (Option<u64>, &str) {
    let Some((first, body)) = text.split_once('\n') else { return (None, text) };
    let Some(said) = first.strip_prefix(START) else { return (None, text) };
    let hash = said.split(' ').nth(2).and_then(|h| u64::from_str_radix(h.trim_end_matches('.'), 16).ok());
    (hash, body)
}

/// What the app has below the first line.
pub fn body(text: &str) -> String {
    split(&unix(text)).1.to_owned()
}

/// Compares `text`, the file in the app, with `c`.
pub fn state(c: Component, text: Option<&str>) -> State {
    let Some(text) = text else { return State::Missing };
    let text = unix(text);
    let (said, body) = split(&text);
    if body == c.body() {
        State::Same
    } else if said == Some(hash(body)) {
        State::Older
    } else {
        State::Changed
    }
}

/// The lines of both: with `-` those that only `old` has, with `+` those that only `new` has, as few as possible.
fn compare<'a>(old: &'a str, new: &'a str) -> Vec<(char, &'a str)> {
    let (a, b): (Vec<_>, Vec<_>) = (old.lines().collect(), new.lines().collect());
    let start = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let end = a[start..].iter().rev().zip(b[start..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (left, right) = (&a[start..a.len() - end], &b[start..b.len() - end]);
    // The longest common part of the rests from each place on.
    let wide = right.len() + 1;
    let mut common = vec![0_u32; (left.len() + 1) * wide];
    for i in (0..left.len()).rev() {
        for j in (0..right.len()).rev() {
            let (down, across) = (common[(i + 1) * wide + j], common[i * wide + j + 1]);
            common[i * wide + j] = if left[i] == right[j] { common[(i + 1) * wide + j + 1] + 1 } else { down.max(across) };
        }
    }
    let mut lines: Vec<(char, &str)> = a[..start].iter().map(|l| (' ', *l)).collect();
    let (mut i, mut j) = (0, 0);
    while i < left.len() || j < right.len() {
        if i < left.len() && j < right.len() && left[i] == right[j] {
            lines.push((' ', left[i]));
            (i, j) = (i + 1, j + 1);
        } else if j == right.len() || i < left.len() && common[(i + 1) * wide + j] >= common[i * wide + j + 1] {
            lines.push(('-', left[i]));
            i += 1;
        } else {
            lines.push(('+', right[j]));
            j += 1;
        }
    }
    lines.extend(a[a.len() - end..].iter().map(|l| (' ', *l)));
    lines
}

/// The lines that differ between `old` and `new`, with two lines around them. Empty when nothing does.
pub fn diff(old: &str, new: &str) -> String {
    let lines = compare(old, new);
    let near = |at: usize| lines[at.saturating_sub(2)..(at + 3).min(lines.len())].iter().any(|(sign, _)| *sign != ' ');
    let (mut out, mut last) = (String::new(), None);
    for (at, (sign, line)) in lines.iter().enumerate().filter(|(at, _)| near(*at)) {
        if last.is_some_and(|l| l + 1 != at) {
            out.push_str("  …\n");
        }
        out.push_str(format!("{sign} {line}").trim_end());
        out.push('\n');
        last = Some(at);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_hash_is_the_published_one() {
        assert_eq!(hash(""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(hash("a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(hash("foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn a_file_knows_whether_it_was_changed() {
        let c = Component::find("button").unwrap();
        let copied = file(c);
        assert_eq!(state(c, None), State::Missing);
        assert_eq!(state(c, Some(&copied)), State::Same);
        assert_eq!(state(c, Some(&copied.replace('\n', "\r\n"))), State::Same, "git on Windows");
        assert_eq!(state(c, Some(&format!("{copied}// mine\n"))), State::Changed);
        assert_eq!(state(c, Some("pub fn button() {}\n")), State::Changed, "a file of somebody else");
        assert_eq!(state(c, Some("")), State::Changed);
        let old = "//! Buttons, last year.\n";
        let old = format!("{START}0.0.0 button {:016x}. This file is yours: change it.\n{old}", hash(old));
        assert_eq!(state(c, Some(&old)), State::Older);
        assert_eq!(state(c, Some(&old.replace("last", "this"))), State::Changed);
    }

    #[test]
    fn a_diff_shows_what_differs_and_what_is_around_it() {
        assert_eq!(diff("a\nb\n", "a\nb\n"), "");
        assert_eq!(diff("1\n2\n3\n4\n5\n6\n7\n", "1\n2\n3\nfour\n5\n6\n7\n"), "  2\n  3\n- 4\n+ four\n  5\n  6\n");
        assert_eq!(diff("", "a\n"), "+ a\n");
        assert_eq!(diff("a\n", ""), "- a\n");
        let far = diff("a\n1\n2\n3\n4\n5\n6\nb\n", "A\n1\n2\n3\n4\n5\n6\nB\n");
        assert_eq!(far, "- a\n+ A\n  1\n  2\n  …\n  5\n  6\n- b\n+ B\n");
    }

    /// Whatever two texts are: without the lines with `+` it is the old one, without those with `-` the new one.
    #[test]
    fn a_comparison_has_both_texts_and_finds_what_is_the_same() {
        let mut seed = 7_u64;
        let mut next = |n: u64| {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed % n
        };
        for _ in 0..5000 {
            let mut old: Vec<String> = (0..next(9)).map(|_| next(4).to_string()).collect();
            let new = old.join("\n");
            // Take some lines out: then nothing has to be taken away, only added.
            let before = old.len();
            old.retain(|_| next(3) > 0);
            let taken = before - old.len();
            let old = old.join("\n");
            for (a, b, sign) in [(&old, &new, '+'), (&new, &old, '-')] {
                let lines = compare(a, b);
                let side = |sign: char| lines.iter().filter(|(s, _)| *s != sign).map(|(_, l)| *l).collect::<Vec<_>>();
                assert_eq!(side('+'), a.lines().collect::<Vec<_>>());
                assert_eq!(side('-'), b.lines().collect::<Vec<_>>());
                assert_eq!(lines.iter().filter(|(s, _)| *s != ' ').count(), taken, "{lines:?}");
                assert!(lines.iter().all(|(s, _)| *s == ' ' || *s == sign), "{lines:?}");
            }
        }
    }
}
