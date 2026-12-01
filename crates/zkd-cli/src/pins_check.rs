// SPDX-License-Identifier: Apache-2.0
//! `zkd pins check`: the adapters' git revs must equal `pins/zk-diff-harness/verifiers.json`, and each adapter's
//! `VERIFIER_REV` constant must equal its Cargo.toml rev. Nothing else may pin a verifier.

use sik_zkd_core::pins;
use std::path::Path;

/// Extract the value of `<key> = "<value>"` from the first line that has it.
fn quoted_value(text: &str, key: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let l = l.trim();
        let rest = l
            .strip_prefix(key)?
            .trim_start()
            .strip_prefix('=')?
            .trim_start();
        Some(rest.strip_prefix('"')?.split('"').next()?.to_string())
    })
}

/// `rev = "..."` inside the `ultrahonk_soroban_verifier = { git = ..., rev = ... }` line.
fn cargo_rev(cargo_toml: &str) -> Option<String> {
    let line = cargo_toml
        .lines()
        .find(|l| l.trim_start().starts_with("ultrahonk_soroban_verifier"))?;
    let after = line.split("rev").nth(1)?;
    Some(after.split('"').nth(1)?.to_string())
}

/// Returns human-readable problems; empty means consistent.
pub fn check(root: &Path) -> Result<Vec<String>, Box<dyn std::error::Error>> {
    let pins = pins::verifiers()?;
    let mut problems = Vec::new();
    for v in &pins.active {
        let dir = root.join("adapters").join(v.id.replace('_', "-"));
        let cargo = match std::fs::read_to_string(dir.join("Cargo.toml")) {
            Ok(s) => s,
            Err(e) => {
                problems.push(format!("{}: cannot read adapter Cargo.toml: {e}", v.id));
                continue;
            }
        };
        match cargo_rev(&cargo) {
            Some(r) if r == v.rev => {}
            other => problems.push(format!(
                "{}: Cargo.toml rev {:?} != pinned {}",
                v.id, other, v.rev
            )),
        }
        if !cargo.contains(&v.repo) {
            problems.push(format!(
                "{}: Cargo.toml does not use pinned repo {}",
                v.id, v.repo
            ));
        }
        let main = std::fs::read_to_string(dir.join("src/main.rs")).unwrap_or_default();
        match quoted_value(&main, "const VERIFIER_REV: &str") {
            Some(r) if r == v.rev => {}
            other => problems.push(format!(
                "{}: main.rs VERIFIER_REV {:?} != pinned {}",
                v.id, other, v.rev
            )),
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extracts_revs() {
        let t = r#"ultrahonk_soroban_verifier = { git = "https://x", rev = "abc123" }"#;
        assert_eq!(cargo_rev(t).as_deref(), Some("abc123"));
        assert_eq!(
            quoted_value(
                r#"const VERIFIER_REV: &str = "abc";"#,
                "const VERIFIER_REV: &str"
            )
            .as_deref(),
            Some("abc")
        );
        assert_eq!(cargo_rev("nothing"), None);
    }

    #[test]
    fn repository_adapters_agree_with_the_pins() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let problems = check(&root).unwrap();
        assert!(problems.is_empty(), "{problems:?}");
    }
}
