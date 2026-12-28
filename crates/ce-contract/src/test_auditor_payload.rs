// SPDX-License-Identifier: Apache-2.0
//! CSK-006, security review S4: a version-2 payment payload always has the `auditor` key, void
//! when no auditor is named. A payload without the key, the version-1 form, is refused, so one
//! payment has one encoding (SPEC.md 3.4). DEMO-ONLY. Bug class: C10 (strict parsing).
extern crate std;

use soroban_sdk::testutils::Address as _;
use soroban_sdk::xdr::{FromXdr, ToXdr};
use soroban_sdk::{Address, Bytes, Map, Symbol, Val};

use super::test::{build_transfer, client, err_of, fund, register, world};

#[test]
fn payload_must_carry_the_auditor_key_even_when_void() {
    let w = world();
    let (env, c) = (&w.env, client(&w));
    let (alice, bob) = (Address::generate(env), Address::generate(env));
    let (ak, bk) = (register(&w, &alice), register(&w, &bob));
    fund(&w, &alice, 1_000);
    c.wrap(&alice, &alice, &1_000);
    c.merge(&alice, &Bytes::new(env));
    let version = c.account_state(&alice).version;
    let built = build_transfer(&w, &alice, &bob, &ak, &bk, 10, version, 1_000);

    let auditor = Symbol::new(env, "auditor");
    let mut payload: Map<Symbol, Val> = Map::from_xdr(env, &built.data).unwrap();
    assert_eq!(payload.len(), 9);
    assert!(payload.get(auditor.clone()).unwrap().is_void());

    payload.remove(auditor.clone()).unwrap();
    assert_eq!(payload.len(), 8);
    let before = (c.account_state(&alice), c.account_state(&bob), c.log_head());
    let r = c.try_confidential_transfer(&alice, &bob, &payload.clone().to_xdr(env));
    let e = err_of(r);
    assert!(
        e.contains("Contract, #100") && e.contains("BadEncoding"),
        "{e}"
    );
    let after = (c.account_state(&alice), c.account_state(&bob), c.log_head());
    assert!(before == after, "a refused payment changed state");

    payload.set(auditor, Val::VOID.to_val());
    let data = payload.to_xdr(env);
    assert_eq!(data, built.data);
    c.confidential_transfer(&alice, &bob, &data);
    assert_eq!(c.account_state(&alice).version, version + 1);
}
