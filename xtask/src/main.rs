//! `cargo xtask`: the local gate for Bisque. `.github/workflows/check.yml` runs the same on GitHub, by hand only.
//!
//! - `check`: fmt, clippy (warnings are errors), every test, docs (warnings are errors), and
//!   the docs' own consistency: every test the test matrix and standards name exists, and
//!   every change record has its sections. `check --full` also runs the mutants.
//! - `mutants [--group G[,G2]] [--name TEXT] [--list] [--jobs N | --shard I/N]`: plant each bug from `xtask/mutants.txt`,
//!   run its group's tests, and require a failure. Stale mutants (code not found) fail too. `--jobs N` splits them over N
//!   private copies of the workspace (`target/mutants/`) running at once; `check --full` does so.
//!
//! Run it inside the MSVC environment: `vc cargo xtask check`.

mod docs;
mod mutants;

use std::process::{Command, ExitCode};
use std::time::Instant;

fn usage() -> ExitCode {
    eprintln!("usage: cargo xtask check [--full] | mutants [--group G[,G2]] [--name TEXT] [--list] [--jobs N | --shard I/N]");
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

/// Copies `check --full` runs the mutants in at once: each needs about 4 threads and 1.5 GB.
const FULL_JOBS: usize = 3;

fn check(full: bool) -> ExitCode {
    let mut results: Vec<(&str, bool, f32)> = Vec::new();
    let mut step = |name: &'static str, f: &mut dyn FnMut() -> bool| {
        let start = Instant::now();
        let ok = f();
        results.push((name, ok, start.elapsed().as_secs_f32()));
    };
    step("fmt", &mut || cargo(&["fmt", "--all", "--check"], &[]));
    step("clippy", &mut || cargo(&["clippy", "--offline", "--workspace", "--all-targets", "--profile", "fast", "--", "-D", "warnings"], &[]));
    step("tests", &mut || cargo(&["test", "--offline", "--workspace", "--profile", "fast"], &[]));
    step("docs", &mut || cargo(&["doc", "--offline", "--workspace", "--no-deps", "--profile", "fast"], &[("RUSTDOCFLAGS", "-D warnings")]));
    step("docs consistency", &mut || {
        let problems = docs::check(&root());
        for p in &problems {
            eprintln!("  {p}");
        }
        problems.is_empty()
    });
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
            [] => check(false),
            [f] if f == "--full" => check(true),
            _ => usage(),
        },
        Some("mutants") => {
            let mut filter = mutants::Filter::default();
            let mut jobs = 1;
            let mut rest = args[1..].iter();
            while let Some(a) = rest.next() {
                match a.as_str() {
                    "--group" => filter.group = rest.next().cloned(),
                    "--name" => filter.name = rest.next().cloned(),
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
