// SPDX-License-Identifier: Apache-2.0
//! CSK-003 step S8a, review line "S8a (S4 review): the matrix header and rows parse profile and
//! verifier ids from strings only (negative test for `{"oz":null}`)", at the type boundary.
//!
//! serde's derived `Deserialize` for a unit-variant enum also accepts the externally tagged form
//! `{"oz": null}` (and similar one-key objects). These tests require `ProverProfile` and
//! `VerifierId` to read from a JSON string only, wherever they are parsed: the matrix header and
//! rows (`crates/zkd-report/tests/matrix_v3.rs` checks those through `zkd report`'s path), the
//! adapter protocol's `info.verifier` and the pins files. The type-level choice follows C10 ("strict
//! parsing at every boundary"); a fix applied only to the matrix fields would leave the others open.
//!
//! Written before the implementation from CONTRACT.md and SPEC 3.2, 3.4. Compiles at HEAD
//! `176067c`; fails at run time while the derived form is in place.
//!
//! The domain is finite: every id in `ProverProfile::ALL` and `VerifierId::KNOWN` is checked
//! against every non-string JSON shape (null, bool, number, array, empty object, one-key objects
//! with each value kind, two-key object), plus near-miss strings.
//!
//! Bug classes guarded (ENGINEERING section 6):
//! - C10 (strict parsing at every boundary): a non-canonical encoding of an id is accepted, so two
//!   different byte strings name the same profile or verifier.
//! - C15 (versioned proof formats): a matrix header whose proof format is not a plain profile id
//!   is read as one.

use serde_json::{Map, Value, json};
use sik_zkd_core::profile::ProverProfile;
use sik_zkd_core::verifier::VerifierId;

fn one_key(key: &str, v: Value) -> Value {
    let mut m = Map::new();
    m.insert(key.to_string(), v);
    Value::Object(m)
}

/// Every non-string JSON shape that could carry `key`.
fn non_string_shapes(key: &str) -> Vec<Value> {
    let mut two = Map::new();
    two.insert(key.to_string(), Value::Null);
    two.insert("x".to_string(), Value::Null);
    vec![
        one_key(key, Value::Null),
        one_key(key, json!({})),
        one_key(key, json!([])),
        one_key(key, json!(key)),
        one_key(key, json!(0)),
        Value::Object(two),
        json!([key]),
        json!({}),
        Value::Null,
        json!(true),
        json!(0),
        json!(1),
        json!(u64::MAX),
    ]
}

fn near_misses(key: &str) -> Vec<String> {
    vec![
        key.to_ascii_uppercase(),
        format!(" {key}"),
        format!("{key} "),
        format!("{key}\0"),
        key[..key.len() - 1].to_string(),
        format!("{key}x"),
        String::new(),
    ]
}

/// `{"oz":null}` and every other non-string shape is refused as a `ProverProfile`, also inside an
/// `Option` (the likely header type for files that may predate `/3`); the string form still reads.
#[test]
fn csk003_s8a_prover_profile_deserialises_from_a_json_string_only() {
    for p in ProverProfile::ALL {
        let k = p.key();
        assert_eq!(
            serde_json::from_value::<ProverProfile>(json!(k)).ok(),
            Some(p),
            "string {k:?}"
        );
        for bad in non_string_shapes(k) {
            assert!(
                serde_json::from_value::<ProverProfile>(bad.clone()).is_err(),
                "ProverProfile accepted {bad}"
            );
            if !bad.is_null() {
                assert!(
                    serde_json::from_value::<Option<ProverProfile>>(bad.clone()).is_err(),
                    "Option<ProverProfile> accepted {bad}"
                );
            }
        }
        for s in near_misses(k) {
            assert!(
                serde_json::from_value::<ProverProfile>(json!(s)).is_err(),
                "ProverProfile accepted near miss {s:?}"
            );
        }
    }
}

/// `{"perch_zk":null}` and every other non-string shape is refused as a `VerifierId`, for every
/// known id including `nethermind_pr38_vulnerable`; the string form still reads.
#[test]
fn csk003_s8a_verifier_id_deserialises_from_a_json_string_only() {
    for v in VerifierId::KNOWN {
        let k = v.key();
        assert_eq!(
            serde_json::from_value::<VerifierId>(json!(k)).ok(),
            Some(v),
            "string {k:?}"
        );
        for bad in non_string_shapes(k) {
            assert!(
                serde_json::from_value::<VerifierId>(bad.clone()).is_err(),
                "VerifierId accepted {bad}"
            );
            if !bad.is_null() {
                assert!(
                    serde_json::from_value::<Option<VerifierId>>(bad.clone()).is_err(),
                    "Option<VerifierId> accepted {bad}"
                );
            }
        }
        for s in near_misses(k) {
            assert!(
                serde_json::from_value::<VerifierId>(json!(s)).is_err(),
                "VerifierId accepted near miss {s:?}"
            );
        }
    }
}

/// The same from text, as the matrix and adapter readers see it (`serde_json::from_str`), so a
/// fix that only covers `from_value` does not pass.
#[test]
fn csk003_s8a_ids_from_text_refuse_the_one_key_object_form() {
    for p in ProverProfile::ALL {
        let text = format!("{{\"{}\":null}}", p.key());
        assert!(
            serde_json::from_str::<ProverProfile>(&text).is_err(),
            "ProverProfile accepted {text}"
        );
    }
    for v in VerifierId::KNOWN {
        let text = format!("{{\"{}\":null}}", v.key());
        assert!(
            serde_json::from_str::<VerifierId>(&text).is_err(),
            "VerifierId accepted {text}"
        );
    }
}
