//! What the probe found: the verdicts, the report as text and as Markdown, and the exit code.
//! No window and no operating system here, so all of it is tested on any machine.

use std::fmt::Write as _;

/// Every check, in the order they run (rows in spec/test-matrix.md). One that is missing from a finished report couldn't be made.
pub const CHECKS: [&str; 37] = [
    "P0", "P1", "P2", "P3", "P4", "P5", "P6", "P7", "P8", "P9", "P10", "P11", "P12", "P13", "P14", "P15", "P16", "P17", "P18", "P19", "P20", "P21", "P22",
    "P23", "P24", "P25", "P26", "P27", "P28", "P29", "P30", "P31", "P32", "P33", "P34", "P35", "P36",
];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Verdict {
    Passed,
    /// The component is wrong.
    Failed,
    /// Nothing is known about the component: the machine didn't let the probe look.
    Unchecked,
}

impl Verdict {
    fn word(self) -> &'static str {
        match self {
            Self::Passed => "PASS",
            Self::Failed => "FAIL",
            Self::Unchecked => "NOT CHECKED",
        }
    }
}

/// One check: its id, what it asserts, and what was seen.
#[derive(Clone)]
pub struct Row {
    pub id: &'static str,
    pub what: String,
    pub verdict: Verdict,
    pub detail: String,
}

/// How the run ended.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub enum End {
    /// It hasn't: what a crash leaves behind.
    #[default]
    Running,
    Finished,
    NoWindow(String),
    /// Before the last check: the window was closed, or the probe itself broke.
    Stopped(String),
    /// After this many seconds.
    TimeUp(u64),
}

#[derive(Clone, Default)]
pub struct Report {
    /// The accessibility API the probe asked.
    pub api: &'static str,
    /// The machine: what draws the window, the session, whether the window came to the front.
    pub about: Vec<String>,
    pub rows: Vec<Row>,
    /// What the API doesn't show of the components, as seen in this run, and the checks that had to leave it out.
    pub gaps: Vec<(&'static str, Vec<&'static str>)>,
    pub end: End,
}

/// What a check found, with what is known about the keyboard focus of the window while it ran.
/// - `unseen`: where the focus should have been when the window wasn't in front, so nobody could say where it was.
/// - `lost`: the window lost the focus during the check. Menus close then, as they should, so a failure proves nothing.
pub fn judge(found: Result<String, String>, unseen: &[String], lost: bool) -> (Verdict, String) {
    match found {
        Err(why) if lost => (Verdict::Unchecked, format!("the window lost the focus to another one meanwhile; then: {why}")),
        Err(why) => (Verdict::Failed, why),
        Ok(seen) if unseen.is_empty() => (Verdict::Passed, seen),
        Ok(_) => (
            Verdict::Unchecked,
            format!("all but the focus is right; the probe's window wasn't in front, so it is unknown whether the focus was {}", unseen.join(", then ")),
        ),
    }
}

impl Report {
    /// Check `id` saw that the API doesn't show `what`.
    #[cfg_attr(windows, allow(dead_code, reason = "UI Automation shows all that is asked"))]
    pub fn gap(&mut self, id: &'static str, what: &'static str) {
        match self.gaps.iter_mut().find(|g| g.0 == what) {
            Some((_, ids)) if ids.contains(&id) => {}
            Some((_, ids)) => ids.push(id),
            None => self.gaps.push((what, vec![id])),
        }
    }

    fn count(&self, verdict: Verdict) -> usize {
        self.rows.iter().filter(|r| r.verdict == verdict).count()
    }

    /// Checks the run never came to.
    fn missing(&self) -> Vec<&'static str> {
        CHECKS.into_iter().filter(|id| self.rows.iter().all(|r| r.id != *id)).collect()
    }

    /// 0 only if every check was made and passed. 1: a component is wrong, whatever else happened. 2: no window.
    /// 3: closed or broken before the end. 4: some checks couldn't be made. 5: out of time.
    pub fn exit_code(&self) -> i32 {
        if self.count(Verdict::Failed) > 0 {
            return 1;
        }
        match self.end {
            End::NoWindow(_) => 2,
            End::Running | End::Stopped(_) => 3,
            End::TimeUp(_) => 5,
            End::Finished if self.count(Verdict::Passed) == CHECKS.len() => 0,
            End::Finished => 4,
        }
    }

    fn headline(&self) -> String {
        let mut s = format!("{} of {} checks passed", self.count(Verdict::Passed), CHECKS.len());
        if self.count(Verdict::Failed) > 0 {
            let _ = write!(s, ", {} failed", self.count(Verdict::Failed));
        }
        let open = self.count(Verdict::Unchecked) + self.missing().len();
        if open > 0 {
            let _ = write!(s, ", {open} couldn't be made");
        }
        s
    }

    fn ending(&self) -> Option<String> {
        match &self.end {
            End::Finished => None,
            End::Running => Some("UNFINISHED: the probe is running, or crashed.".into()),
            End::NoWindow(why) => Some(format!("UNFINISHED: no window: {why}")),
            End::Stopped(why) => Some(format!("UNFINISHED: {why}")),
            End::TimeUp(secs) => Some(format!("UNFINISHED: stopped after {secs} s, the time limit.")),
        }
    }

    /// The whole report.
    pub fn text(&self) -> String {
        let mut s = String::new();
        if let Some(ending) = self.ending() {
            let _ = writeln!(s, "{ending}");
        }
        let _ = writeln!(s, "bisque-probe ({}): {}", self.api, self.headline());
        for line in &self.about {
            let _ = writeln!(s, "  {line}");
        }
        s.push('\n');
        for r in &self.rows {
            let _ = writeln!(s, "{:<11} {:<4} {}\n                 {}", r.verdict.word(), r.id, r.what, r.detail);
        }
        if !self.missing().is_empty() {
            let _ = writeln!(s, "{:<11} {}: the run didn't get there", Verdict::Unchecked.word(), self.missing().join(", "));
        }
        if !self.gaps.is_empty() {
            let _ = writeln!(s, "\nNot shown by {}, so not checked:", self.api);
            for (what, ids) in &self.gaps {
                let _ = writeln!(s, "  {what} ({})", ids.join(", "));
            }
        }
        s
    }

    /// The summary of a workflow run, in Markdown: what needs a look in a table, the rest in a line.
    pub fn summary(&self) -> String {
        let mut s = format!("### bisque-probe ({}): {}\n\n", self.api, self.headline());
        if let Some(ending) = self.ending() {
            let _ = writeln!(s, "**{}**\n", cell(&ending));
        }
        let open: Vec<&Row> = self.rows.iter().filter(|r| r.verdict != Verdict::Passed).collect();
        if !open.is_empty() {
            s.push_str("| | Check | What was seen |\n|---|---|---|\n");
            for r in open {
                let _ = writeln!(s, "| {} | {} {} | {} |", r.verdict.word(), r.id, cell(&r.what), cell(&r.detail));
            }
            s.push('\n');
        }
        let passed: Vec<&str> = self.rows.iter().filter(|r| r.verdict == Verdict::Passed).map(|r| r.id).collect();
        for (title, ids) in [("Passed", passed), ("Never reached", self.missing())] {
            if !ids.is_empty() {
                let _ = writeln!(s, "{title}: {}\n", ids.join(", "));
            }
        }
        for line in &self.about {
            let _ = writeln!(s, "- {}", cell(line));
        }
        if !self.gaps.is_empty() {
            let _ = writeln!(s, "\nNot shown by {}, so not checked:\n", self.api);
            for (what, ids) in &self.gaps {
                let _ = writeln!(s, "- {} ({})", cell(what), ids.join(", "));
            }
        }
        s
    }
}

/// Text that can't end a table's cell or row, or become a tag.
fn cell(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('|', "\\|").split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &'static str, verdict: Verdict) -> Row {
        Row { id, what: "a thing".into(), verdict, detail: "seen".into() }
    }

    fn all_passed() -> Report {
        Report { api: "an API", rows: CHECKS.map(|id| row(id, Verdict::Passed)).to_vec(), end: End::Finished, ..Report::default() }
    }

    #[test]
    fn a_check_that_could_not_be_made_is_neither_passed_nor_failed() {
        let focus = ["on \"Cancel\"".to_owned()];
        assert_eq!(judge(Ok("fine".into()), &[], false), (Verdict::Passed, "fine".into()));
        assert_eq!(judge(Err("no Button".into()), &[], false), (Verdict::Failed, "no Button".into()));
        let (verdict, why) = judge(Ok("fine".into()), &focus, false);
        assert_eq!(verdict, Verdict::Unchecked);
        assert!(why.contains("on \"Cancel\"") && why.contains("wasn't in front"), "{why}");
        // Whatever doesn't depend on the focus is still the component's own fault.
        assert_eq!(judge(Err("no Button".into()), &focus, false).0, Verdict::Failed);
        // The window lost the focus: its menus close.
        let (verdict, why) = judge(Err("no Menu".into()), &[], true);
        assert_eq!(verdict, Verdict::Unchecked);
        assert!(why.contains("no Menu"), "{why}");
        assert_eq!(judge(Ok("fine".into()), &[], true).0, Verdict::Passed);
    }

    #[test]
    fn only_a_run_with_every_check_passed_exits_with_0() {
        assert_eq!(all_passed().exit_code(), 0);
        let with = |change: &dyn Fn(&mut Report)| {
            let mut r = all_passed();
            change(&mut r);
            r.exit_code()
        };
        assert_eq!(with(&|r| r.rows[7].verdict = Verdict::Failed), 1);
        assert_eq!(with(&|r| r.rows[7].verdict = Verdict::Unchecked), 4);
        assert_eq!(with(&|r| drop(r.rows.pop())), 4, "a check that is missing");
        assert_eq!(with(&|r| r.end = End::NoWindow("no adapter".into())), 2);
        assert_eq!(with(&|r| r.end = End::Stopped("closed".into())), 3);
        assert_eq!(with(&|r| r.end = End::Running), 3);
        assert_eq!(with(&|r| r.end = End::TimeUp(240)), 5);
        // A component that is wrong is said first.
        let failed_and = |end: End| {
            with(&|r| {
                r.rows[7].verdict = Verdict::Failed;
                r.rows[8].verdict = Verdict::Unchecked;
                r.end = end.clone();
            })
        };
        assert_eq!([failed_and(End::Finished), failed_and(End::TimeUp(240)), failed_and(End::Stopped("closed".into()))], [1; 3]);
    }

    #[test]
    fn the_report_names_what_failed_and_what_was_not_checked() {
        let mut r = all_passed();
        r.about.push("drawn by a test".into());
        assert!(r.text().starts_with("bisque-probe (an API): 37 of 37 checks passed\n  drawn by a test\n"), "{}", r.text());
        r.rows[3].verdict = Verdict::Failed;
        r.rows[5].verdict = Verdict::Unchecked;
        r.rows.truncate(35);
        r.end = End::TimeUp(240);
        let text = r.text();
        assert!(text.starts_with("UNFINISHED: stopped after 240 s"), "{text}");
        for line in [
            "33 of 37 checks passed, 1 failed, 3 couldn't be made\n",
            "\nFAIL        P3   a thing\n",
            "\nNOT CHECKED P5   a thing\n",
            "\nPASS        P6   a thing\n",
            "\nNOT CHECKED P35, P36: the run didn't get there\n",
        ] {
            assert!(text.contains(line), "{line:?} in:\n{text}");
        }
    }

    #[test]
    fn the_summary_is_a_short_table_that_no_text_can_break() {
        let mut r = all_passed();
        assert!(!r.summary().contains("| |"), "nothing to look at, no table:\n{}", r.summary());
        assert!(r.summary().contains("\nPassed: P0, P1, P2, "), "{}", r.summary());
        r.rows[3] = Row { id: "P3", what: "a | b".into(), verdict: Verdict::Failed, detail: "<b>\n| x".into() };
        r.rows[4].verdict = Verdict::Unchecked;
        let summary = r.summary();
        assert!(summary.starts_with("### bisque-probe (an API): 35 of 37 checks passed, 1 failed, 1 couldn't be made\n\n| | Check |"), "{summary}");
        assert!(summary.contains("\n| FAIL | P3 a \\| b | &lt;b> \\| x |\n| NOT CHECKED | P4 a thing | seen |\n\nPassed: P0, P1, P2, P5, "), "{summary}");
        assert_eq!(summary.lines().filter(|l| l.starts_with('|')).count(), 4, "{summary}");
    }

    #[test]
    fn what_the_platform_does_not_show_is_listed_once_and_is_no_failure() {
        let mut r = all_passed();
        assert!(!r.text().contains("Not shown") && !r.summary().contains("Not shown"));
        for (id, what) in [("P3", "whether it is open"), ("P5", "a <level>"), ("P15", "whether it is open"), ("P15", "whether it is open")] {
            r.gap(id, what);
        }
        assert_eq!(r.exit_code(), 0);
        assert!(r.text().ends_with("\nNot shown by an API, so not checked:\n  whether it is open (P3, P15)\n  a <level> (P5)\n"), "{}", r.text());
        assert!(r.summary().ends_with("\nNot shown by an API, so not checked:\n\n- whether it is open (P3, P15)\n- a &lt;level> (P5)\n"), "{}", r.summary());
    }
}
