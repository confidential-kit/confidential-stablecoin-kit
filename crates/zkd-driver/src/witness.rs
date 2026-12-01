// SPDX-License-Identifier: Apache-2.0
//! Witness source (ZKD-005 decision, option B): read the happy-path fixture tuple that OpenZeppelin
//! pinned in each circuit's own `src/tests.nr` (`fn matches_fixture`) and write it as a nargo
//! `Prover.toml`.
//!
//! Why this source: the values are OZ's published synthetic test vectors (for example
//! `sk = 0xdead`, `addr_f = 0xbeef`), already asserted by OZ's own Noir tests against the lib
//! primitives; `nargo execute` then re-checks every constraint. No cryptography is computed here
//! (G-CRYPTO), no key is ever real (G-SECRETS), and nothing from OZ is copied into this repo: the
//! file is parsed from the pinned read-only checkout at run time.
//!
//! The parser understands exactly the shapes used at OZ `v0.8.0`:
//! - `global NAME: Field = <hex or decimal literal>;` (value may be on the next line; `//` comments)
//! - `fn matches_fixture() { main(ARGS); }` or `{ run_fixture(); }` with
//!   `fn run_fixture() { run_main(ARGS); }` and `fn run_main(p1: Field, ...) { main(p_i, ...); }`
//! - `fn main(name: [pub] Field, ...)` in `src/main.nr`.
//!
//! Anything else is an error that names what was not understood, never a guess.

use sik_zkd_core::circuit::CircuitId;
use sik_zkd_core::error::{Result, ZkdError};
use std::collections::BTreeMap;
use std::path::Path;

fn err(msg: impl Into<String>) -> ZkdError {
    ZkdError::Witness(msg.into())
}

/// Remove `//` line comments.
fn strip_comments(src: &str) -> String {
    src.lines()
        .map(|l| match l.find("//") {
            Some(i) => &l[..i],
            None => l,
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Parse `global NAME: Field = literal;` declarations.
pub fn parse_globals(tests_nr: &str) -> Result<BTreeMap<String, String>> {
    let src = strip_comments(tests_nr);
    let mut out = BTreeMap::new();
    for stmt in src.split(';') {
        let s = stmt.trim();
        let Some(rest) = s.rsplit("global ").next().filter(|_| s.contains("global ")) else {
            continue;
        };
        let Some((lhs, rhs)) = rest.split_once('=') else {
            continue;
        };
        let Some((name, ty)) = lhs.split_once(':') else {
            continue;
        };
        if ty.trim() != "Field" {
            continue;
        }
        let value = rhs.split_whitespace().collect::<String>();
        if !is_literal(&value) {
            return Err(err(format!(
                "global {} is not a literal: {value}",
                name.trim()
            )));
        }
        out.insert(name.trim().to_string(), value);
    }
    Ok(out)
}

fn is_literal(v: &str) -> bool {
    if let Some(h) = v.strip_prefix("0x") {
        !h.is_empty() && h.chars().all(|c| c.is_ascii_hexdigit())
    } else {
        !v.is_empty() && v.chars().all(|c| c.is_ascii_digit())
    }
}

/// Body of `fn <name>(...) { ... }` (brace-matched), if present.
fn fn_body<'a>(src: &'a str, name: &str) -> Option<&'a str> {
    let start = src.find(&format!("fn {name}("))?;
    let open = start + src[start..].find('{')?;
    let mut depth = 0usize;
    for (i, c) in src[open..].char_indices() {
        match c {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(&src[open + 1..open + i]);
                }
            }
            _ => {}
        }
    }
    None
}

/// Parameter list text of `fn <name>(...)`.
fn fn_params<'a>(src: &'a str, name: &str) -> Option<&'a str> {
    let start = src.find(&format!("fn {name}("))? + "fn ".len() + name.len() + 1;
    let end = start + src[start..].find(')')?;
    Some(&src[start..end])
}

/// Arguments of the first call `callee(...)` in `body`, split on top-level commas.
fn call_args(body: &str, callee: &str) -> Option<Vec<String>> {
    let pat = format!("{callee}(");
    let mut from = 0;
    let start = loop {
        let i = from + body[from..].find(&pat)?;
        // must not be part of a longer identifier (e.g. `run_main(` when looking for `main(`)
        let prev = body[..i].chars().last();
        if prev.is_none_or(|c| !(c.is_alphanumeric() || c == '_')) {
            break i + pat.len();
        }
        from = i + pat.len();
    };
    let mut depth = 1usize;
    let mut cur = String::new();
    let mut args = Vec::new();
    for c in body[start..].chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                if depth == 0 {
                    if !cur.trim().is_empty() {
                        args.push(cur.trim().to_string());
                    }
                    return Some(args);
                }
                cur.push(c);
            }
            ',' if depth == 1 => {
                args.push(cur.trim().to_string());
                cur.clear();
            }
            _ => cur.push(c),
        }
    }
    None
}

/// Parameter names (and whether each is `pub`) of a `fn` parameter list.
fn param_names(params: &str) -> Vec<(String, bool)> {
    params
        .split(',')
        .filter_map(|p| {
            let (name, ty) = p.split_once(':')?;
            Some((name.trim().to_string(), ty.trim().starts_with("pub ")))
        })
        .filter(|(n, _)| !n.is_empty())
        .collect()
}

/// One input of `main`, resolved to a literal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WitnessInput {
    /// Parameter name in `main`.
    pub name: String,
    /// Whether the parameter is `pub` (a public input of the proof).
    pub public: bool,
    /// Literal value (hex `0x..` or decimal), as written by OZ.
    pub value: String,
    /// The OZ global the value came from (provenance), or `literal`.
    pub from: String,
}

/// Resolve `main`'s inputs from the `matches_fixture` happy path.
pub fn fixture_inputs(main_nr: &str, tests_nr: &str) -> Result<Vec<WitnessInput>> {
    let main_src = strip_comments(main_nr);
    let tests = strip_comments(tests_nr);
    let globals = parse_globals(tests_nr)?;
    let main_params =
        param_names(fn_params(&main_src, "main").ok_or_else(|| err("no `fn main(` in main.nr"))?);
    let happy =
        fn_body(&tests, "matches_fixture").ok_or_else(|| err("no `fn matches_fixture` test"))?;

    // Expressions passed to main, in main's parameter order, written in terms of OZ globals.
    let exprs: Vec<String> = if let Some(a) = call_args(happy, "main") {
        a
    } else if call_args(happy, "run_fixture").is_some() {
        let rf = fn_body(&tests, "run_fixture").ok_or_else(|| err("no `fn run_fixture`"))?;
        let outer = call_args(rf, "run_main").ok_or_else(|| err("run_fixture: no run_main(..)"))?;
        let rm_params =
            param_names(fn_params(&tests, "run_main").ok_or_else(|| err("no `fn run_main(`"))?);
        if rm_params.len() != outer.len() {
            return Err(err(format!(
                "run_main takes {} parameters but run_fixture passes {}",
                rm_params.len(),
                outer.len()
            )));
        }
        let by_param: BTreeMap<&str, &String> = rm_params
            .iter()
            .map(|(n, _)| n.as_str())
            .zip(outer.iter())
            .collect();
        let rm_body = fn_body(&tests, "run_main").ok_or_else(|| err("run_main has no body"))?;
        call_args(rm_body, "main")
            .ok_or_else(|| err("run_main: no main(..)"))?
            .into_iter()
            .map(|a| {
                by_param
                    .get(a.as_str())
                    .map(|s| (*s).clone())
                    .ok_or_else(|| err(format!("run_main passes `{a}` which is not a parameter")))
            })
            .collect::<Result<_>>()?
    } else {
        return Err(err(
            "matches_fixture calls neither main(..) nor run_fixture()",
        ));
    };

    if exprs.len() != main_params.len() {
        return Err(err(format!(
            "main takes {} inputs but the fixture passes {}",
            main_params.len(),
            exprs.len()
        )));
    }
    main_params
        .into_iter()
        .zip(exprs)
        .map(|((name, public), e)| {
            let (value, from) = if let Some(v) = globals.get(&e) {
                (v.clone(), e)
            } else if is_literal(&e) {
                (e, "literal".to_string())
            } else {
                return Err(err(format!(
                    "input `{name}` is the expression `{e}`, not a global or literal"
                )));
            };
            Ok(WitnessInput {
                name,
                public,
                value,
                from,
            })
        })
        .collect()
}

/// Render inputs as a nargo `Prover.toml`.
pub fn to_prover_toml(circuit: CircuitId, inputs: &[WitnessInput]) -> String {
    let mut s = format!(
        "# Generated by zk-diff-harness (sik-zkd-driver::witness) from OZ's `matches_fixture` happy\n\
         # path in {}/src/tests.nr at the pinned commit. Synthetic test vectors only (G-SECRETS).\n",
        circuit.stem()
    );
    for i in inputs {
        s.push_str(&format!(
            "{} = \"{}\" # {}{}\n",
            i.name,
            i.value,
            if i.public { "pub, " } else { "" },
            i.from
        ));
    }
    s
}

/// Read `main.nr` and `tests.nr` for `circuit` from a circuits directory.
pub fn fixture_inputs_from_dir(
    circuits_dir: &Path,
    circuit: CircuitId,
) -> Result<Vec<WitnessInput>> {
    let dir = circuits_dir.join(circuit.stem()).join("src");
    let main_nr = std::fs::read_to_string(dir.join("main.nr"))?;
    let tests_nr = std::fs::read_to_string(dir.join("tests.nr"))?;
    fixture_inputs(&main_nr, &tests_nr)
}

#[cfg(test)]
mod tests {
    use super::*;

    const MAIN_DIRECT: &str = "use x;\nfn main(\n    sk: Field, // secret\n    y_x: pub Field,\n    addr_f: pub Field,\n) {\n    assert(sk != 0);\n}\n";
    const TESTS_DIRECT: &str = "global SK: Field = 0xdead;\nglobal Y_X: Field =\n    0x1b46; // wrapped\nglobal ADDR_F: Field = 48879;\n#[test]\nfn matches_fixture() {\n    main(SK, Y_X, ADDR_F);\n}\n#[test(should_fail)]\nfn other() { main(0, 1, 2); }\n";

    #[test]
    fn parses_globals_including_wrapped_lines_and_comments() {
        let g = parse_globals(TESTS_DIRECT).unwrap();
        assert_eq!(g["SK"], "0xdead");
        assert_eq!(g["Y_X"], "0x1b46");
        assert_eq!(g["ADDR_F"], "48879");
    }

    #[test]
    fn direct_main_call_resolves_in_parameter_order() {
        let w = fixture_inputs(MAIN_DIRECT, TESTS_DIRECT).unwrap();
        let names: Vec<_> = w.iter().map(|i| (i.name.as_str(), i.public)).collect();
        assert_eq!(names, [("sk", false), ("y_x", true), ("addr_f", true)]);
        assert_eq!(w[0].value, "0xdead");
        assert_eq!(w[0].from, "SK");
    }

    #[test]
    fn run_main_indirection_follows_the_reordering() {
        // run_main's parameter order differs from main's (as in OZ transfer): addr_f moves.
        let main = "fn main(sk: Field, addr_f: pub Field, y_x: pub Field) {}";
        let tests = "global SK: Field = 1;\nglobal ADDR: Field = 2;\nglobal YX: Field = 3;\n\
            fn run_main(sk_in: Field, y_x_in: Field, addr_f_in: Field) { main(sk_in, addr_f_in, y_x_in); }\n\
            fn run_fixture() { run_main(SK, YX, ADDR); }\n\
            #[test] fn matches_fixture() { run_fixture(); }";
        let w = fixture_inputs(main, tests).unwrap();
        let got: Vec<_> = w
            .iter()
            .map(|i| (i.name.as_str(), i.value.as_str()))
            .collect();
        assert_eq!(got, [("sk", "1"), ("addr_f", "2"), ("y_x", "3")]);
    }

    #[test]
    fn expressions_are_refused_not_guessed() {
        let tests = "global SK: Field = 1;\nfn matches_fixture() { main(SK, SK + 1, 3); }";
        let e = fixture_inputs(MAIN_DIRECT, tests).unwrap_err();
        assert!(e.to_string().contains("SK + 1"), "{e}");
    }

    #[test]
    fn arity_mismatch_is_an_error() {
        let tests = "global SK: Field = 1;\nfn matches_fixture() { main(SK, 2); }";
        assert!(fixture_inputs(MAIN_DIRECT, tests).is_err());
    }

    #[test]
    fn prover_toml_quotes_values_and_marks_public_inputs() {
        let w = fixture_inputs(MAIN_DIRECT, TESTS_DIRECT).unwrap();
        let t = to_prover_toml(CircuitId::Register, &w);
        assert!(t.contains("sk = \"0xdead\" # SK\n"));
        assert!(t.contains("y_x = \"0x1b46\" # pub, Y_X\n"));
        assert!(t.contains("G-SECRETS"));
    }
}
