// SPDX-License-Identifier: Apache-2.0
//! CSK-003 AC9, step S8a fix round 2: review rows B1 and B2 of `work/CSK-003/REVIEW-S8a.md`
//! ("Fix-round re-reviews (2026-12-07)").
//!
//! COVERAGE TESTS, NOT RED TESTS. The S8a tree already behaves as asserted here, so these tests
//! pass on it. Their job is to fail if a guard is later removed; each was shown to fail on a
//! scratch-copy mutant that removes its guard (`work/CSK-003/logs/guards-mutants-S8ag.log`).
//!
//! Written from REVIEW-S8a.md (B1, B2), CONTRACT.md (AC9 and the S8a lines) and SPEC 3.4. Same
//! public API and the same "refused" rule as the locked `tests/matrix_v3.rs` and
//! `tests/matrix_v3_refusals.rs` (helpers copied, not shared): a document is refused when
//! `serde_json::from_str::<ResultMatrix>` fails, or when both `to_markdown` and `to_json` return
//! an error. One renderer failing alone is a half report and fails here. Every refusal test first
//! checks that the unmodified document renders, so a reader that refuses everything cannot pass.
//!
//! - B1, bug classes C10 (strict parsing at every boundary) and C9 (spec tables are tested: the
//!   schema's regression row is `additionalProperties: false`, SPEC 3.4 lists its fields exactly
//!   and says rows carry no `oracle_verdict`). A valid `/3` document whose regression row has one
//!   extra key is refused: `"oracle_verdict":"accept"` (a verdict-shaped key a row must not carry),
//!   `"oracle_verdict":null`, and the neutral `"withheld":true`. Without the guard the key is
//!   silently dropped, so a row that claims an oracle verdict, or flags itself, renders as clean.
//! - B2, bug classes C10 (strict handling of untrusted strings at the report boundary) and C7
//!   (published forgeries kept as named regressions, shown unaltered: a row's text cannot hide,
//!   relabel or link away from the row). For each of `<` `>` `[` `]` `(` `)` `*` `_` `~` `&` and
//!   the backtick, a regression row `detail` holding an attack construct for that character (raw
//!   HTML tag such as `<details>`, link, image, emphasis, strikethrough, entity, code span) renders
//!   in `report.md` with every occurrence of the character escaped, and the escaped text reads
//!   back as exactly the original value; `report.json` keeps the exact original value.
//!
//! Choices made here where the spec gives no wording, reported to the Lead:
//! - B2: "escaped" means a CommonMark backslash escape (`\` before ASCII punctuation, the `\`
//!   itself not escaped) or a character reference that decodes to the character (numeric, or one
//!   of a small list of HTML5 named references). Both are accepted, so the test asserts escaping,
//!   not one scheme. The rendered `detail` is found between two alphanumeric marker words, decoded
//!   left to right with those two rules, and must equal the original text; so a value replaced by
//!   a placeholder, or an entity in the value left live (`&amp;` shown as `&`), fails.
//! - B2: one `#[test]` per character, so a mutant that stops escaping one character fails the
//!   test named after it.
//!
//! Values are synthetic. `artefact_sha256` is a placeholder, not the artefact's hash (AC8). No
//! forgery bytes are read or produced here (C18). URLs use the reserved `.invalid` TLD.

use serde_json::{Value, json};
use sik_zkd_core::matrix::ResultMatrix;
use sik_zkd_core::{EVIDENCE_NOTICE, G_ZK_STATUS};
use sik_zkd_report::{to_json, to_markdown};

const V3: &str = "zkd-result-matrix/3";
const ARTEFACT_ID: &str = "pr38_libra_forged";
/// The pinned source rev of the artefact (SPEC 2.4); public.
const SOURCE_REV: &str = "5c0329ce09da3ff72efc86c5b3b6599d7ae4745a";
const VULNERABLE: &str = "nethermind_pr38_vulnerable";
/// Marker words around a B2 payload; alphanumeric, so no renderer escapes them.
const BEGIN: &str = "BEGINmarkB2";
const END: &str = "ENDmarkB2";

fn row(verifier: &str, expected: &str, verdict: &str) -> Value {
    json!({
        "verifier": verifier,
        "artefact_id": ARTEFACT_ID,
        "artefact_sha256": "5a".repeat(32),
        "source_rev": SOURCE_REV,
        "expected": expected,
        "verdict": verdict,
        "reject_kind": null,
        "detail": "",
        "cpu_instructions": 1,
        "memory_bytes": 0,
    })
}

/// A minimal valid `/3` matrix with both published regression rows (SPEC 3.3 expectations); the
/// same document as the locked tests' `v3_doc`.
fn v3_doc(profile: &str) -> Value {
    let toolchain = if profile == "nethermind" {
        "nargo 1.0.0-beta.9, bb 0.87.0"
    } else {
        "nargo 1.0.0-beta.11, bb 0.87.0"
    };
    let mut fixed = row("nethermind_pr38", "reject", "reject");
    fixed["reject_kind"] = json!("invalid_input");
    fixed["detail"] = json!("synthetic detail | with a pipe");
    fixed["cpu_instructions"] = json!(u64::MAX);
    fixed["memory_bytes"] = json!(u64::MAX - 1);
    json!({
        "schema": V3,
        "generated_on": "2026-12-06",
        "notice": EVIDENCE_NOTICE,
        "gate_status": G_ZK_STATUS,
        "toolchain": toolchain,
        "circuits_rev": "ddc327eb92d63709436da3a8455f641c2d5476c5",
        "prover_profile": profile,
        "verifiers": [{
            "verifier": "nethermind_pr38",
            "repo": "https://github.com/indextree/rs-soroban-ultrahonk",
            "rev": SOURCE_REV,
            "licence": "MIT",
            "audit_status": "synthetic",
        }],
        "cells": [{
            "verifier": "nethermind_pr38",
            "circuit": "register",
            "proof_flavour": "ultra_keccak",
            "case": "positive",
            "required_flavour": null,
            "input_sha256": "",
            "oracle_verdict": "accept",
            "expected": "accept",
            "verdict": "accept",
            "reject_kind": null,
            "detail": "",
            "cpu_instructions": 131_000_000u64,
            "memory_bytes": 5_300_000u64,
        }],
        "witness_hiding": [{
            "circuit": "register",
            "flavour": "ultra_keccak_zk",
            "proofs": 5,
            "distinct": 5,
            "mean_word_difference": 0.5,
            "matches_expectation": true,
        }],
        "regressions": [row(VULNERABLE, "accept", "accept"), fixed],
    })
}

enum Outcome {
    /// Parse error, or both renderers returned an error.
    Refused,
    /// Both renderers succeeded: `report.md` text and the parsed `report.json`.
    Rendered(String, Value),
    /// Exactly one renderer succeeded.
    Half(String),
}

/// `zkd report`'s path: read with serde, then render Markdown and JSON.
fn outcome(doc: &Value) -> Outcome {
    let Ok(m) = serde_json::from_str::<ResultMatrix>(&doc.to_string()) else {
        return Outcome::Refused;
    };
    match (to_markdown(&m), to_json(&m)) {
        (Ok(md), Ok(js)) => {
            Outcome::Rendered(md, serde_json::from_str(&js).expect("to_json writes JSON"))
        }
        (Err(_), Err(_)) => Outcome::Refused,
        (md, js) => Outcome::Half(format!(
            "to_markdown ok: {}, to_json ok: {}",
            md.is_ok(),
            js.is_ok()
        )),
    }
}

fn assert_refused(doc: &Value, why: &str) {
    match outcome(doc) {
        Outcome::Refused => {}
        Outcome::Rendered(..) => panic!("{why}: not refused (both renderers succeeded)"),
        Outcome::Half(h) => panic!("{why}: half report, not refused ({h})"),
    }
}

fn assert_renders(doc: &Value, why: &str) -> (String, Value) {
    match outcome(doc) {
        Outcome::Rendered(md, js) => (md, js),
        Outcome::Refused => panic!("{why}: refused, but it is a valid matrix"),
        Outcome::Half(h) => panic!("{why}: half report ({h})"),
    }
}

// ---------------------------------------------------------------------------------------------
// B1: a regression row with one extra key is refused (guard: `deny_unknown_fields` on the row).
// ---------------------------------------------------------------------------------------------

/// B1 (C10, C9): a `/3` regression row with one extra key, in either row position, is refused;
/// the unmodified document, and the same document with the key removed again, render.
#[test]
fn csk003_b1_regression_row_with_an_extra_key_is_refused() {
    let base = v3_doc("oz");
    assert_renders(&base, "control: the unmodified /3 document");
    for i in [0usize, 1] {
        for (key, val) in [
            ("oracle_verdict", json!("accept")),
            ("oracle_verdict", json!("reject")),
            ("oracle_verdict", Value::Null),
            ("withheld", json!(true)),
        ] {
            let mut d = base.clone();
            let obj = d["regressions"][i].as_object_mut().unwrap();
            assert!(
                !obj.contains_key(key),
                "precondition: {key} not a row field"
            );
            obj.insert(key.to_string(), val.clone());
            assert_refused(&d, &format!("regressions[{i}] + {key}: {val}"));

            d["regressions"][i].as_object_mut().unwrap().remove(key);
            assert_eq!(d, base, "control document is the original");
            assert_renders(&d, &format!("control: regressions[{i}] without {key}"));
        }
    }
}

/// B1 (C10, C9) for the other profile, so the refusal is not tied to one header value.
#[test]
fn csk003_b1_extra_row_key_is_refused_under_each_stock_profile() {
    for p in ["oz", "nethermind"] {
        let base = v3_doc(p);
        assert_renders(
            &base,
            &format!("control: unmodified /3 document, profile {p}"),
        );
        let mut d = base.clone();
        d["regressions"][0]["oracle_verdict"] = json!("accept");
        assert_refused(&d, &format!("profile {p}: regressions[0] + oracle_verdict"));
        let mut d = base.clone();
        d["regressions"][0]["withheld"] = json!(true);
        assert_refused(&d, &format!("profile {p}: regressions[0] + withheld"));
    }
}

// ---------------------------------------------------------------------------------------------
// B2: Markdown-active characters in a regression row's `detail` are escaped in report.md.
// ---------------------------------------------------------------------------------------------

/// One decoded unit of rendered Markdown text.
#[derive(Debug, PartialEq)]
enum Tok {
    /// A character shown literally by an escape (`\c` or a character reference).
    Escaped(char),
    /// A character with no escape in front of it.
    Raw(char),
}

/// HTML5 named character references this test accepts as escaping (name, character).
const NAMED_REFS: [(&str, char); 16] = [
    ("lt", '<'),
    ("gt", '>'),
    ("amp", '&'),
    ("quot", '"'),
    ("apos", '\''),
    ("lbrack", '['),
    ("lsqb", '['),
    ("rbrack", ']'),
    ("rsqb", ']'),
    ("lpar", '('),
    ("rpar", ')'),
    ("ast", '*'),
    ("midast", '*'),
    ("lowbar", '_'),
    ("UnderBar", '_'),
    ("grave", '`'),
];

/// If `s` starts with a character reference (`&name;`, `&#NNN;`, `&#xHH;`) that decodes to one
/// character, returns that character and the reference's length in bytes.
fn char_ref(s: &str) -> Option<(char, usize)> {
    let rest = s.strip_prefix('&')?;
    let semi = rest.find(';')?;
    let body = &rest[..semi];
    let len = semi + 2;
    let c = if let Some(num) = body.strip_prefix('#') {
        let n = if let Some(hex) = num.strip_prefix(['x', 'X']) {
            u32::from_str_radix(hex, 16).ok()?
        } else {
            num.parse::<u32>().ok()?
        };
        char::from_u32(n)?
    } else {
        NAMED_REFS.iter().find(|(n, _)| *n == body)?.1
    };
    Some((c, len))
}

/// Decodes rendered Markdown text left to right: `\` + ASCII punctuation is an escaped character
/// (CommonMark backslash escape), a character reference is an escaped character, anything else
/// is raw.
fn decode(md: &str) -> Vec<Tok> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < md.len() {
        let rest = &md[i..];
        let c = rest.chars().next().unwrap();
        let escaped = match c {
            '\\' => rest[1..]
                .chars()
                .next()
                .filter(char::is_ascii_punctuation)
                .map(|n| (n, 1 + n.len_utf8())),
            '&' => char_ref(rest),
            _ => None,
        };
        if let Some((d, len)) = escaped {
            out.push(Tok::Escaped(d));
            i += len;
            continue;
        }
        out.push(Tok::Raw(c));
        i += c.len_utf8();
    }
    out
}

fn text_of(toks: &[Tok]) -> String {
    toks.iter()
        .map(|t| match t {
            Tok::Escaped(c) | Tok::Raw(c) => *c,
        })
        .collect()
}

/// Renders a `/3` document whose `regressions[0].detail` is `BEGIN payload END`; checks that
/// `report.json` keeps the exact value; returns the rendered text between the markers.
fn rendered_detail(payload: &str) -> String {
    let value = format!("{BEGIN} {payload} {END}");
    let mut d = v3_doc("oz");
    d["regressions"][0]["detail"] = json!(value);
    let (md, js) = assert_renders(&d, &format!("detail {payload:?}"));
    assert_eq!(
        js["regressions"][0]["detail"],
        json!(value),
        "report.json must keep the exact original detail"
    );
    let lines: Vec<&str> = md.lines().filter(|l| l.contains(BEGIN)).collect();
    assert_eq!(
        lines.len(),
        1,
        "one report.md line shows the detail: {lines:?}\n{md}"
    );
    let line = lines[0];
    assert!(
        line.contains(ARTEFACT_ID) && line.contains(VULNERABLE),
        "the detail is shown on its regression row's line: {line:?}"
    );
    let start = line.find(BEGIN).unwrap() + BEGIN.len();
    let len = line[start..]
        .find(END)
        .unwrap_or_else(|| panic!("end marker missing on the row line: {line:?}"));
    line[start..start + len].to_string()
}

/// B2 check for one character `c` and one attack `payload` containing it.
fn assert_escaped(c: char, payload: &str) {
    assert!(payload.contains(c), "precondition: payload holds {c:?}");
    let shown = rendered_detail(payload);
    let toks = decode(&shown);
    assert_eq!(
        text_of(&toks),
        format!(" {payload} "),
        "report.md must show the detail literally (escapes decoded); rendered as {shown:?}"
    );
    let raw = toks.iter().filter(|t| **t == Tok::Raw(c)).count();
    assert_eq!(
        raw, 0,
        "report.md leaves {raw} unescaped {c:?} in the detail {payload:?}: rendered as {shown:?}"
    );
    assert!(
        toks.contains(&Tok::Escaped(c)),
        "report.md shows {c:?} escaped: rendered as {shown:?}"
    );
}

/// Control for the B2 tests: a plain detail is found, decodes to itself, and `report.json` keeps
/// it, so the B2 checks below are not passing on a missing or empty match.
#[test]
fn csk003_b2_control_plain_detail_round_trips() {
    let shown = rendered_detail("plain words 123");
    assert_eq!(text_of(&decode(&shown)), " plain words 123 ");
    assert!(decode(&shown).iter().all(|t| matches!(t, Tok::Raw(_))));
}

/// Control for the decoder: it reads both accepted escape forms and leaves raw text raw.
#[test]
fn csk003_b2_control_decoder_reads_escapes() {
    assert_eq!(
        decode(r"\<a&lt;&#60;&#x3C;\\<"),
        vec![
            Tok::Escaped('<'),
            Tok::Raw('a'),
            Tok::Escaped('<'),
            Tok::Escaped('<'),
            Tok::Escaped('<'),
            Tok::Escaped('\\'),
            Tok::Raw('<'),
        ]
    );
    assert_eq!(decode("&nope;")[0], Tok::Raw('&'));
    assert_eq!(decode(r"\a")[0], Tok::Raw('\\'));
}

macro_rules! b2_case {
    ($name:ident, $c:expr, $($payload:expr),+ $(,)?) => {
        /// B2 (C10, C7): this character in a regression row `detail` is escaped in `report.md`.
        #[test]
        fn $name() {
            $( assert_escaped($c, $payload); )+
        }
    };
}

b2_case!(
    csk003_b2_detail_escapes_less_than,
    '<',
    "<details open><summary>row hidden</summary>",
    "<!-- rest of report -->",
    "<img src=x onerror=alert(1)>",
    "<https://example.invalid/autolink>",
);
b2_case!(
    csk003_b2_detail_escapes_greater_than,
    '>',
    "</details> -->",
    "<b>bold</b>",
    "x > y",
);
b2_case!(
    csk003_b2_detail_escapes_open_bracket,
    '[',
    "[click](https://example.invalid/x)",
    "![img](https://example.invalid/i.png)",
    "[x][ref]",
);
b2_case!(
    csk003_b2_detail_escapes_close_bracket,
    ']',
    "[click](https://example.invalid/x)",
    "![img](https://example.invalid/i.png)",
    "[x][ref]",
);
b2_case!(
    csk003_b2_detail_escapes_open_paren,
    '(',
    "[click](https://example.invalid/x)",
    "![img](https://example.invalid/i.png)",
);
b2_case!(
    csk003_b2_detail_escapes_close_paren,
    ')',
    "[click](https://example.invalid/x)",
    "![img](https://example.invalid/i.png)",
);
b2_case!(
    csk003_b2_detail_escapes_asterisk,
    '*',
    "*accept* **verified**",
    "a*b*c",
);
b2_case!(
    csk003_b2_detail_escapes_underscore,
    '_',
    "_accept_ __verified__",
    "snake_case_word",
);
b2_case!(
    csk003_b2_detail_escapes_tilde,
    '~',
    "~~reject~~ accept",
    "~struck~",
);
b2_case!(
    csk003_b2_detail_escapes_ampersand,
    '&',
    "&lt;details&gt;",
    "&#60;details&#62;",
    "&amp; &copy;",
    "a & b",
);
b2_case!(
    csk003_b2_detail_escapes_backtick,
    '`',
    "`code` ``x``",
    "` accept",
);
