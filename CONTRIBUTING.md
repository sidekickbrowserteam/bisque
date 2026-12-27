# Working on Bisque

Nothing reaches `main` without a pull request, green checks and the approval of a person who didn't write it.
Most code is written by Claude, an AI, at the owner's request. So the reviewer is the only person who has
looked at it: ask about anything that isn't clear.

## Setting up (Windows)

1. Install [Rust](https://rustup.rs), Git, and the Visual Studio Build Tools with "Desktop development with C++".
2. `git clone https://github.com/sidekickbrowserteam/bisque` and, inside it, `cargo t`. The first build takes minutes, later ones seconds.
3. If cargo can't find the linker, put `.\vc.cmd` before the command: it opens the Visual Studio environment first.

On Linux: `sudo apt install libwayland-dev libxkbcommon-dev`, then the same.

## Every day

| Command | What it does |
|---|---|
| `cargo t -p bisque-ui --test menu` | The tests of one component: the file in `crates/bisque-ui/tests` |
| `cargo xtask check` | Everything a pull request must pass: format, lints, all tests, docs |
| `cargo xtask mutants --changed origin/main` | Plants the known bugs your change can affect. A test must catch each |
| `cargo t -p bisque-probe` | What the platform probe expects of the components, without a window |
| `gallery` | Every component, to try by hand: the newest from `main`, downloaded, nothing to compile |
| `gallery --build` | The same, built from what you have checked out |

## A change

1. **Issue first**, for a bug or a wish. One thing per issue.
2. **Branch** from `main`, named after what it does: `feat/tree-drag`, `fix/select-clear`, `test/...`, `build/...`,
   `docs/...`. Small ones are reviewed sooner. It is deleted after the merge.
3. **Pull request.** The form asks what, why and how it was tested. A change of behaviour also needs a record in
   `docs/changes` (copy the newest), a test, and a bug planted in `xtask/mutants.txt` that the test catches.
4. **Checks** start by themselves. If a planted bug is "NOT CAUGHT", a test is missing or no longer tests anything.
5. **Review**, then merge.

**The platform probe** (`.github/workflows/probe.yml`) opens a window on a GitHub machine and checks it as a screen reader reads
it: through UI Automation on Windows, through AT-SPI on Linux. It runs on `main`, on pull requests that change the probe, and on any branch with
`gh workflow run probe.yml --ref BRANCH`. It isn't a required check. Its summary tells "FAIL", a component is wrong, from
"NOT CHECKED", the machine didn't let the probe look, most often because another window had the focus: run it again. On your
own computer, `cargo run -p bisque-probe --profile fast` takes the focus for a few seconds.

**More storms** (`.github/workflows/storms.yml`): the gate plays a little random input to a whole app; this plays much more, by
hand: `gh workflow run storms.yml --ref BRANCH -f seeds=20000`. A fault is in the log as the fewest steps that show it.

A check that fails belongs in a comment on its pull request. A bug you find while using Bisque is a new issue.

## Branches and history

- `main` always passes every check. Nobody pushes to it directly.
- A pull request becomes **one commit** on `main` (squash), named after its title, with its number. So `git log` reads as a list of
  changes, and a fix can be taken over to an older version. One thing per pull request, then.
- What an app notices gets a line in `CHANGELOG.md` under "Unreleased", in the same pull request.

## Releases

A release is a tag, `v0.1.0`, that never moves (GitHub refuses it). Apps name it in their `Cargo.toml` (README, "Use it").

| Number | When |
|---|---|
| `0.1.0` to `0.1.1` | Only fixes. An app can take it without changing its code |
| `0.1.0` to `0.2.0` | Something new, or something that apps have to change. A new version of egui is always one |

**A new version:**

1. A pull request with the new number in `Cargo.toml`, both `Cargo.lock` and README.md, and "Unreleased" in `CHANGELOG.md` renamed to
   `0.2.0 (date)`, with an empty "Unreleased" above it. `cargo xtask check` finds what was forgotten.
2. After the merge, everything on that commit: `gh workflow run check.yml --ref main -f shards=12`, and the same with
   `-f mutants=false -f runner=windows-latest`.
3. The tag: `git tag v0.2.0 COMMIT && git push origin v0.2.0`. If step 2 passed there and all numbers agree, GitHub builds the
   gallery and writes a draft of the release from the changelog. If not, it says what is missing and makes nothing; such a tag may be
   deleted, as nobody uses it yet.
4. A person reads the draft and publishes it.

**A bug in a version that apps use:**

1. An issue, with the version it is in, then a pull request to `main` as for any bug.
2. If `main` has nothing but fixes since that version, release it from there.
3. If not, the fix goes to the branch of the version, `release/0.1`: made from its newest tag when it is first needed
   (`git push origin v0.1.0^{commit}:refs/heads/release/0.1`). `git cherry-pick -x COMMIT` on a branch from there, a pull request to `release/0.1`, and a new version as above.

Fixes always go to `main` first, or the next version has the bug again. Only the newest `0.x` gets fixes.

Before 1.0: the screen reader issue (#1) closed. Until then every release says that nobody has tried it with one.

## Reviewing

You needn't understand every line. Useful, in this order:

1. Read the description and the record. Does it make sense? What does it say is *not* tested?
2. Check out the branch (`gh pr checkout 19`), start `gallery --build` and try the component: mouse, keyboard, a small window.
3. Look at the tests: do they check what the description promises?

## Please

- Keep names, paths, mail addresses and keys out of commits: everything here is public.
- Don't connect your computer to this repository as a runner: anyone's pull request could run code on it.
