//! What a version needs before it can be released: `CHANGELOG.md` tells what is in it, and the README names it.

use std::fs;
use std::path::Path;

/// The version of every crate, from the workspace's `Cargo.toml`.
fn version(manifest: &str) -> Option<&str> {
    let package = manifest.split("[workspace.package]").nth(1)?;
    package.lines().find_map(|l| l.strip_prefix("version = \"")?.strip_suffix('"'))
}

/// What `CHANGELOG.md` tells about `version`, without its heading `## 0.1.0 (2026-12-27)`.
fn section(changelog: &str, version: &str) -> Option<String> {
    let mut lines = changelog.lines().skip_while(|l| l.strip_prefix("## ").and_then(|h| h.split(' ').next()) != Some(version));
    lines.next()?;
    let text = lines.take_while(|l| !l.starts_with("## ")).collect::<Vec<_>>().join("\n");
    let text = text.trim();
    (!text.is_empty()).then(|| format!("{text}\n"))
}

/// What is wrong with the changelog and the README for the version in `manifest`.
fn compare(manifest: &str, changelog: &str, readme: &str) -> Vec<String> {
    let Some(version) = version(manifest) else { return vec!["Cargo.toml: no version in [workspace.package]".into()] };
    let mut problems = Vec::new();
    if !changelog.lines().any(|l| l == "## Unreleased") {
        problems.push("CHANGELOG.md: no `## Unreleased`".into());
    }
    if section(changelog, version).is_none() {
        problems.push(format!("CHANGELOG.md: nothing about {version}"));
    }
    let after = ["tag = \"v", "--tag v"].into_iter().flat_map(|start| readme.split(start).skip(1));
    let named: Vec<_> = after.filter_map(|t| t.split(['"', ' ', '\r', '\n']).next()).collect();
    if named.is_empty() || named.iter().any(|n| *n != version) {
        problems.push(format!("README.md: should name `tag = \"v{version}\"`, and no other version"));
    }
    problems
}

fn read(root: &Path, name: &str) -> String {
    fs::read_to_string(root.join(name)).unwrap_or_default()
}

pub fn check(root: &Path) -> Vec<String> {
    compare(&read(root, "Cargo.toml"), &read(root, "CHANGELOG.md"), &read(root, "README.md"))
}

/// The text of the release `tag`, or why it can't be one.
pub fn notes(root: &Path, tag: &str) -> Result<String, String> {
    let manifest = read(root, "Cargo.toml");
    let version = version(&manifest).unwrap_or_default();
    if tag.strip_prefix('v') != Some(version) {
        return Err(format!("The tag is {tag}, the version in Cargo.toml is {version}"));
    }
    let problems = check(root);
    if !problems.is_empty() {
        return Err(problems.join("\n"));
    }
    section(&read(root, "CHANGELOG.md"), version).ok_or_else(|| format!("CHANGELOG.md: nothing about {version}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const MANIFEST: &str = "[workspace]\nversion = \"9.9.9\"\n\n[workspace.package]\nversion = \"0.2.0\"\nedition = \"2021\"\n";
    const LOG: &str = "# Changes\n\n## Unreleased\n\n## 0.2.0 (2027-01-02)\n\n### Fixed\n\n- A thing.\n\n## 0.1.0 (2026-12-27)\n\nThe first.\n";

    #[test]
    fn a_section_ends_where_the_next_begins() {
        assert_eq!(section(LOG, "0.2.0").as_deref(), Some("### Fixed\n\n- A thing.\n"));
        assert_eq!(section(LOG, "0.1.0").as_deref(), Some("The first.\n"));
        assert_eq!(section(LOG, "0.1"), None, "part of a version is another one");
        assert_eq!(section(LOG, "Unreleased"), None, "empty");
    }

    #[test]
    fn a_version_that_was_forgotten_somewhere_is_found() {
        let readme = "bisque-ui = { git = \"…\", tag = \"v0.2.0\" }";
        assert!(compare(MANIFEST, LOG, readme).is_empty());
        assert_eq!(compare(MANIFEST, LOG, "").len(), 1);
        assert_eq!(compare(MANIFEST, LOG, &format!("{readme} tag = \"v0.1.0\"")).len(), 1, "an old one is left");
        assert_eq!(compare(MANIFEST, LOG, &format!("{readme}\ncargo install --tag v0.1.0 cargo-gesso")).len(), 1);
        assert_eq!(compare(MANIFEST, &LOG.replace("0.2.0", "0.1.9"), readme).len(), 1);
        assert_eq!(compare(MANIFEST, &LOG.replace("## Unreleased", ""), readme).len(), 1);
        assert_eq!(compare("", LOG, readme).len(), 1);
    }

    #[test]
    fn only_the_tag_of_this_version_has_notes() {
        let root = crate::root();
        let manifest = read(&root, "Cargo.toml");
        let version = version(&manifest).expect("a version");
        assert!(notes(&root, &format!("v{version}")).expect("notes").len() > 20);
        for wrong in [version, "v99.0.0", "v", ""] {
            assert!(notes(&root, wrong).is_err(), "{wrong}");
        }
    }
}
