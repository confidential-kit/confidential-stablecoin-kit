// SPDX-License-Identifier: Apache-2.0
//! Strict readers for the SPEC tables used by the CSK-003 S4 tests (AC5, C9).
//!
//! Loaded with `#[path = "support/spec_tables.rs"] mod spec_tables;` from `expectation_table_spec.rs`
//! and `prover_profile.rs`. Files in a subdirectory of `tests/` are not test targets of their own.
//!
//! The readers are strict on purpose (C10 applied to the spec): a row with the wrong number of cells,
//! an identifier cell that is not exactly one code span, a missing header or a missing separator row
//! panics instead of being skipped, so a malformed spec edit cannot silently drop a row.
#![allow(dead_code)]

/// `docs/zk-diff-harness/SPEC.md`, embedded at compile time.
pub const SPEC: &str = include_str!("../../../../docs/zk-diff-harness/SPEC.md");
/// `pins/zk-diff-harness/toolchain.json`, embedded at compile time.
pub const TOOLCHAIN_JSON: &str = include_str!("../../../../pins/zk-diff-harness/toolchain.json");

/// Column names of the SPEC 3.3 expectation table, in order.
pub const EXPECTATION_COLUMNS: [&str; 5] =
    ["verifier", "flavour", "prover_profile", "expected", "label"];

/// One data row of the SPEC 3.3 expectation table, identifiers without their backticks.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpectationRow {
    /// Verifier id, e.g. `nethermind_pr38`.
    pub verifier: String,
    /// Proof flavour, e.g. `ultra_keccak_zk`.
    pub flavour: String,
    /// Prover profile, e.g. `oz`.
    pub profile: String,
    /// `accept`, `reject` or `none`.
    pub expected: String,
    /// Free-text label, verbatim.
    pub label: String,
}

impl ExpectationRow {
    /// `(verifier, flavour, profile)`.
    pub fn key(&self) -> (String, String, String) {
        (
            self.verifier.clone(),
            self.flavour.clone(),
            self.profile.clone(),
        )
    }
}

/// The text of the SPEC section whose heading line starts with `heading` (for example `"### 3.3 "`),
/// up to the next heading line of any level.
pub fn section(heading: &str) -> &'static str {
    let at = SPEC
        .find(&format!("\n{heading}"))
        .unwrap_or_else(|| panic!("SPEC.md has no heading starting with {heading:?}"))
        + 1;
    let body = &SPEC[at..];
    let first_line_end = body.find('\n').unwrap_or(body.len());
    let end = body[first_line_end..]
        .find("\n#")
        .map_or(body.len(), |i| first_line_end + i);
    &body[..end]
}

fn cells(line: &str) -> Vec<String> {
    let inner = line
        .strip_prefix('|')
        .and_then(|l| l.strip_suffix('|'))
        .unwrap_or_else(|| panic!("table row must start and end with '|': {line:?}"));
    inner.split('|').map(|c| c.trim().to_string()).collect()
}

/// The first Markdown table in `text` after the first occurrence of `marker` (`""` = the first
/// table in `text`): `(header cells, data rows)`. Every row must have as many cells as the header.
pub fn table_after(text: &str, marker: &str) -> (Vec<String>, Vec<Vec<String>>) {
    let from = text
        .find(marker)
        .unwrap_or_else(|| panic!("marker {marker:?} not found"))
        + marker.len();
    let mut lines = text[from..]
        .lines()
        .map(str::trim)
        .skip_while(|l| !l.starts_with('|'));
    let header = cells(lines.next().expect("a table after the marker"));
    let separator = cells(lines.next().expect("a separator row after the header"));
    assert!(
        separator.len() == header.len()
            && separator
                .iter()
                .all(|c| !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':')),
        "second table line is not a separator row: {separator:?}"
    );
    let rows: Vec<Vec<String>> = lines
        .take_while(|l| l.starts_with('|'))
        .map(cells)
        .collect();
    for r in &rows {
        assert_eq!(
            r.len(),
            header.len(),
            "row has {} cells, header has {}: {r:?}",
            r.len(),
            header.len()
        );
    }
    (header, rows)
}

/// A cell that is exactly one non-empty code span: `` `x` `` gives `x`. Anything else panics.
pub fn code(cell: &str) -> String {
    cell.strip_prefix('`')
        .and_then(|c| c.strip_suffix('`'))
        .filter(|c| !c.is_empty() && !c.contains('`') && c.trim() == *c)
        .unwrap_or_else(|| panic!("expected exactly one code span, got {cell:?}"))
        .to_string()
}

/// SPEC 2.2 toolchain profiles in table order: `(id, is_default)`. The default row reads
/// `` `oz` (default) ``.
pub fn spec_profiles() -> Vec<(String, bool)> {
    let (header, rows) = table_after(section("### 2.2 "), "");
    assert_eq!(header[0], "profile", "SPEC 2.2 first column");
    let out: Vec<(String, bool)> = rows
        .iter()
        .map(|r| match r[0].strip_suffix(" (default)") {
            Some(id) => (code(id), true),
            None => (code(&r[0]), false),
        })
        .collect();
    assert!(!out.is_empty(), "no rows parsed from SPEC 2.2");
    out
}

/// SPEC 2.3 verifier ids in table order.
pub fn spec_verifier_ids() -> Vec<String> {
    let (header, rows) = table_after(section("### 2.3 "), "");
    assert_eq!(header[0], "id", "SPEC 2.3 first column");
    let out: Vec<String> = rows.iter().map(|r| code(&r[0])).collect();
    assert!(!out.is_empty(), "no rows parsed from SPEC 2.3");
    out
}

/// The SPEC 3.3 expectation table `expected_for_valid_proof(verifier, flavour, prover_profile)`.
pub fn expectation_table() -> Vec<ExpectationRow> {
    let s33 = section("### 3.3 ");
    let marker =
        "**Expectation table** `expected_for_valid_proof(verifier, flavour, prover_profile)`";
    let (header, rows) = table_after(s33, marker);
    assert_eq!(
        header, EXPECTATION_COLUMNS,
        "SPEC 3.3 expectation table columns"
    );
    let out: Vec<ExpectationRow> = rows
        .iter()
        .map(|r| ExpectationRow {
            verifier: code(&r[0]),
            flavour: code(&r[1]),
            profile: code(&r[2]),
            expected: code(&r[3]),
            label: r[4].clone(),
        })
        .collect();
    assert!(
        !out.is_empty(),
        "no rows parsed from the SPEC 3.3 expectation table"
    );
    out
}

/// Profile ids in `pins/zk-diff-harness/toolchain.json` (`profiles` object keys).
pub fn toolchain_profiles() -> Vec<String> {
    let v: serde_json::Value = serde_json::from_str(TOOLCHAIN_JSON).expect("toolchain.json parses");
    v["profiles"]
        .as_object()
        .expect("toolchain.json has a `profiles` object")
        .keys()
        .cloned()
        .collect()
}
