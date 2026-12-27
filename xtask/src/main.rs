//! `cargo xtask`: the local gate for Bisque. `.github/workflows/check.yml` runs the same on GitHub, by hand only.
//!
//! - `check [--lint | --tests]`: fmt, clippy (warnings are errors), every test, docs (warnings are errors), and
//!   the docs' own consistency: every test the test matrix and standards name exists, and
//!   every change record has its sections. `check --full` also runs the mutants. `--lint` leaves the tests
//!   out and `--tests` runs only them, for two machines side by side.
//! - `mutants [--group G[,G2]] [--name TEXT] [--list] [--jobs N | --shard I/N]`: plant each bug from `xtask/mutants.txt`,
//!   run its group's tests, and require a failure. Stale mutants (code not found) fail too. `--jobs N` splits them over N
//!   private copies of the workspace (`target/mutants/`) running at once; `check --full` does so.
//!
//!   `--changed COMMIT` takes only the ones a change since then can affect (not with `--jobs`).
//!   `mutants --save-hints` notes in `xtask/mutants-first.txt` which test caught each one, which makes the next run fast.
//!
//! - `release TAG`: prints what `CHANGELOG.md` tells about the version of that tag, if everything names this version.
//!
//! Run it inside the MSVC environment: `vc cargo xtask check`.

mod docs;
mod mutants;
mod release;

use std::process::{Command, ExitCode};
use std::time::Instant;

fn usage() -> ExitCode {
    eprintln!("usage: cargo xtask check [--full | --lint | --tests] | mutants [--group G[,G2]] [--name TEXT] [--changed COMMIT] [--list] [--jobs N | --shard I/N | --save-hints] | release TAG");
    ExitCode::from(2)
}

/// Run `cargo <args>` (with extra env), echoing the command; true on success.
pub fn cargo(args: &[&str], env: &[(&str, &str)]) -> bool {
    eprintln!("$ cargo {}", args.join(" "));
    let mut cmd = Command::new(std::env::var("CARGO").unwrap_or_else(|_| "cargo".into()));
    cmd.args(args).current_dir(root());
    for (k, v) in env {
        cmd.env(k, v);
    }
    cmd.status().map(|s| s.success()).unwrap_or(false)
}

/// The workspace root.
pub fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent().expect("xtask sits in the workspace").to_path_buf()
}

/// Tests with a time limit have names that start with this. They run alone, one by one, and never judge a planted bug:
/// on a busy machine they fail with nothing wrong.
pub const SPEED: &str = "speed_";

/// Copies `check --full` runs the mutants in at once: each needs about 4 threads and 1.5 GB.
const FULL_JOBS: usize = 3;

#[derive(Clone, Copy, PartialEq)]
enum Part {
    All,
    Lint,
    Tests,
    Full,
}

fn check(part: Part) -> ExitCode {
    let (full, lint, tests) = (part == Part::Full, part != Part::Tests, part != Part::Lint);
    let mut results: Vec<(&str, bool, f32)> = Vec::new();
    let mut step = |name: &'static str, f: &mut dyn FnMut() -> bool| {
        let start = Instant::now();
        let ok = f();
        results.push((name, ok, start.elapsed().as_secs_f32()));
    };
    if lint {
        step("fmt", &mut || cargo(&["fmt", "--all", "--check"], &[]));
        step("clippy", &mut || {
            cargo(&["clippy", "--offline", "--workspace", "--all-targets", "--keep-going", "--profile", "fast", "--", "-D", "warnings"], &[])
        });
    }
    if tests {
        step("tests", &mut || cargo(&["test", "--offline", "--workspace", "--no-fail-fast", "--profile", "fast", "--", "--skip", SPEED], &[]));
        step("speed", &mut || cargo(&["test", "--offline", "--workspace", "--profile", "fast", "--tests", "--", SPEED, "--test-threads=1"], &[]));
    }
    if lint {
        step("docs", &mut || cargo(&["doc", "--offline", "--workspace", "--no-deps", "--profile", "fast"], &[("RUSTDOCFLAGS", "-D warnings")]));
        step("docs consistency", &mut || {
            let mut problems = docs::check(&root());
            problems.extend(release::check(&root()));
            for p in &problems {
                eprintln!("  {p}");
            }
            problems.is_empty()
        });
    }
    if full {
        step("mutants", &mut || mutants::run_parallel(&mutants::Filter::default(), FULL_JOBS));
    }
    eprintln!("\n--- check ---");
    for (name, ok, secs) in &results {
        eprintln!("{} {name:<18} {secs:>7.1} s", if *ok { "ok  " } else { "FAIL" });
    }
    if !full {
        eprintln!("(mutants skipped: `cargo xtask check --full` runs them)");
    }
    if results.iter().all(|(_, ok, _)| *ok) {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("check") => match &args[1..] {
            [] => check(Part::All),
            [f] if f == "--full" => check(Part::Full),
            [f] if f == "--lint" => check(Part::Lint),
            [f] if f == "--tests" => check(Part::Tests),
            _ => usage(),
        },
        Some("release") if args.len() == 2 => match release::notes(&root(), &args[1]) {
            Ok(text) => {
                print!("{text}");
                ExitCode::SUCCESS
            }
            Err(why) => {
                eprintln!("{why}");
                ExitCode::FAILURE
            }
        },
        Some("mutants") if args[1..] == ["--save-hints"] => {
            if mutants::save_hints() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        Some("mutants") => {
            let mut filter = mutants::Filter::default();
            let mut jobs = 1;
            let mut rest = args[1..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    "--group" => filter.group = rest.next().cloned(),
                    "--name" => filter.name = rest.next().cloned(),
                    "--changed" => match rest.next() {
                        Some(base) => filter.changed = Some(base.clone()),
                        None => return usage(),
                    },
                    "--list" => filter.list = true,
                    "--jobs" => match rest.next().and_then(|n| n.parse().ok()).filter(|n| (1..=16).contains(n)) {
                        Some(n) => jobs = n,
                        None => return usage(),
                    },
                    "--shard" => match rest.next().and_then(|s| mutants::parse_shard(s)) {
                        Some(s) => filter.shard = Some(s),
                        None => return usage(),
                    },
                    _ => return usage(),
                }
            }
            let ok = if jobs > 1 && !filter.list { mutants::run_parallel(&filter, jobs) } else { mutants::run(&filter) };
            if ok {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            }
        }
        _ => usage(),
    }
}
