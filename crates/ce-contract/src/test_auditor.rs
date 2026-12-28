// SPDX-License-Identifier: Apache-2.0
//! CSK-006: contract tests for the payer-chosen auditor (SPEC.md section 14). DEMO-ONLY.
//!
//! Each refusal test also shows the unchanged call succeeding, so it cannot pass because the
//! contract refuses everything. Bug classes: C1 and C13 (a value the contract should derive or
//! bind is taken from the payload), C5 (statement lines), C10 (strict shapes), C14 (revoke works
//! while paused). Keys are random and made here (G-SECRETS).
extern crate std;

use std::string::String as StdString;
use std::vec::Vec as StdVec;

use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::keys::{AuditorKey, HolderKey};
use sik_ce_client::transfer::{
    auditor_decrypt_transfer, holder_check_balance, holder_decrypt_point, prove_transfer_audited,
};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::context::{context_hash, AttestOp, AttestationContext};
use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::types::TransferCiphertexts;
use soroban_sdk::testutils::{
    Address as _, AuthorizedFunction, Events as _, Ledger as _, MockAuth, MockAuthInvoke,
};
use soroban_sdk::xdr::{ContractEventBody, FromXdr, ToXdr};
use soroban_sdk::{Address, Bytes, BytesN, IntoVal, Map, Symbol, TryFromVal, Val};

use super::test::{avail, build_transfer, client, err_of, fund, register, sha, world, xdr, World};
use super::{AccountState, DataKey, TransferPayload};

const PAUSED: Option<u32> = Some(4);
const BAD_ENCODING: Option<u32> = Some(100);
const POINT_NOT_ON_CURVE: Option<u32> = Some(103);
const PROOF_INVALID: Option<u32> = Some(200);
const STALE_VERSION: Option<u32> = Some(202);
const ACCOUNT_NOT_REGISTERED: Option<u32> = Some(300);
const ACCOUNT_FROZEN: Option<u32> = Some(400);
const AUDITOR_NOT_REGISTERED: Option<u32> = Some(600);
const AUDITOR_ALREADY_REGISTERED: Option<u32> = Some(601);
const AUDITOR_NOT_GRANTED: Option<u32> = Some(602);

const VALID_UNTIL: u32 = 1_000;
const FUNDS: u64 = 1_000_000;

// ---------------------------------------------------------------- helpers

/// The contract error code of a refused call; `None` for a host error such as a missing
/// authorisation. Panics if the call succeeded.
fn code<T, E: core::fmt::Debug>(r: Result<T, E>) -> Option<u32> {
    let e = err_of(r);
    assert_ne!(e, "ok", "the call was accepted");
    e.split("Contract, #")
        .nth(1)
        .and_then(|t| t.split(')').next())
        .and_then(|t| t.parse().ok())
}

/// The context hash of SPEC.md 7 and 14.4, as an off-chain tool computes it.
#[allow(clippy::too_many_arguments)]
fn ctx_for(
    w: &World,
    contract: &Address,
    op: AttestOp,
    from: &Address,
    to: Option<&Address>,
    versions: (u32, u32),
    valid_until: u32,
    ct: &[u8],
    auditor: Option<&Address>,
) -> [u8; 32] {
    let a = auditor.map(|a| xdr(&w.env, a)).unwrap_or_default();
    context_hash(
        &NativeBackend,
        &AttestationContext {
            contract: &xdr(&w.env, contract),
            network_id: &w.env.ledger().network_id().to_array(),
            op,
            from: &xdr(&w.env, from),
            to: &to.map(|t| xdr(&w.env, t)).unwrap_or_default(),
            operator: &[],
            from_version: versions.0,
            issuer_epoch: versions.1,
            auditor_epoch: auditor.is_some() as u32,
            range_mode: 0,
            valid_until,
            ct_hash: &sha(ct),
            amount: 0,
            auditor: &a,
        },
    )
    .expect("context hash")
}

fn key_bytes(w: &World, k: &G1Point) -> BytesN<64> {
    BytesN::from_array(&w.env, &k.to_be_bytes())
}

/// Context of `register_auditor` (SPEC.md 14.2): op 7, versions, epochs and deadline 0.
fn auditor_ctx(
    w: &World,
    contract: &Address,
    op: AttestOp,
    who: &Address,
    k: &G1Point,
) -> [u8; 32] {
    ctx_for(
        w,
        contract,
        op,
        who,
        None,
        (0, 0),
        0,
        &k.to_be_bytes(),
        None,
    )
}

fn auditor_pok(w: &World, who: &Address, k: &AuditorKey) -> Bytes {
    let ctx = auditor_ctx(w, &w.id, AttestOp::AuditorRegister, who, &k.public());
    Bytes::from_slice(&w.env, &k.prove_pok(&ctx).expect("auditor key proof"))
}

fn register_auditor(w: &World, who: &Address, k: &AuditorKey) {
    client(w).register_auditor(who, &key_bytes(w, &k.public()), &auditor_pok(w, who, k));
}

fn new_auditor(w: &World) -> (Address, AuditorKey) {
    let (who, k) = (Address::generate(&w.env), AuditorKey::generate());
    register_auditor(w, &who, &k);
    (who, k)
}

/// Name, topics after the name, and data fields of the single event of the last call.
fn event(w: &World) -> (Symbol, StdVec<Val>, Map<Symbol, Val>) {
    let all = w.env.events().all().filter_by_contract(&w.id);
    assert_eq!(all.events().len(), 1, "one event expected");
    let ContractEventBody::V0(body) = &all.events()[0].body;
    let topics: StdVec<Val> = body
        .topics
        .iter()
        .map(|t| Val::try_from_val(&w.env, t).unwrap())
        .collect();
    let data = Val::try_from_val(&w.env, &body.data).unwrap();
    (
        topics[0].into_val(&w.env),
        topics[1..].to_vec(),
        Map::try_from_val(&w.env, &data).unwrap(),
    )
}

/// The event has this name and these addresses as its topics.
fn assert_event(w: &World, name: &str, topics: &[&Address]) {
    let (got, found, _) = event(w);
    assert_eq!(got, Symbol::new(&w.env, name));
    let found: StdVec<Address> = found.iter().map(|t| t.into_val(&w.env)).collect();
    assert_eq!(found.iter().collect::<StdVec<_>>(), topics);
}

/// Did `who` authorise a call of `f` in the last invocation?
fn authorised(w: &World, who: &Address, f: &str) -> bool {
    w.env.auths().iter().any(|(a, inv)| {
        a == who
            && matches!(&inv.function, AuthorizedFunction::Contract((id, name, _))
                if *id == w.id && *name == Symbol::new(&w.env, f))
    })
}

/// Alice (funded) and Bob, registered, and an auditor `x`.
struct Pay {
    w: World,
    alice: Address,
    bob: Address,
    ak: HolderKey,
    bk: HolderKey,
    x: Address,
    xk: AuditorKey,
}

/// `x` has a key but is neither registered nor granted.
fn funded_world() -> Pay {
    let w = world();
    let (alice, bob) = (Address::generate(&w.env), Address::generate(&w.env));
    let (ak, bk) = (register(&w, &alice), register(&w, &bob));
    fund(&w, &alice, FUNDS as i128);
    client(&w).wrap(&alice, &alice, &(FUNDS as i128));
    client(&w).merge(&alice, &Bytes::new(&w.env));
    let (x, xk) = (Address::generate(&w.env), AuditorKey::generate());
    Pay {
        w,
        alice,
        bob,
        ak,
        bk,
        x,
        xk,
    }
}

/// As `funded_world`, with `x` registered and granted by Alice.
fn pay_world() -> Pay {
    let p = funded_world();
    register_auditor(&p.w, &p.x, &p.xk);
    client(&p.w).grant_auditor(&p.alice, &p.x);
    p
}

type Snapshot = (AccountState, AccountState, BytesN<32>, i128);

impl Pay {
    fn state(&self) -> Snapshot {
        let c = client(&self.w);
        (
            c.account_state(&self.alice),
            c.account_state(&self.bob),
            c.log_head(),
            c.total_wrapped(),
        )
    }

    /// Alice pays Bob, naming `auditor`, with the copy encrypted to `key`.
    fn build_to(&self, auditor: &Address, key: &G1Point, amount: u64) -> TransferPayload {
        self.build_from(true, auditor, key, amount)
    }

    fn build(&self, amount: u64) -> TransferPayload {
        self.build_to(&self.x, &self.xk.public(), amount)
    }

    fn build_from(
        &self,
        alice_pays: bool,
        auditor: &Address,
        key: &G1Point,
        amount: u64,
    ) -> TransferPayload {
        let w = &self.w;
        let (a, b) = ((&self.alice, &self.ak), (&self.bob, &self.bk));
        let ((from, fk), (to, tk)) = if alice_pays { (a, b) } else { (b, a) };
        let version = client(w).account_state(from).version;
        let ctx = |wire: &[u8]| {
            Ok(ctx_for(
                w,
                &w.id,
                AttestOp::Transfer,
                from,
                Some(to),
                (version, 1),
                VALID_UNTIL,
                wire,
                Some(auditor),
            ))
        };
        let pt = prove_transfer_audited(
            &ctx,
            &fk.public(),
            &tk.public(),
            &w.issuer_key.public(),
            key,
            amount,
        )
        .expect("audited transfer");
        TransferPayload {
            ciphertexts: Bytes::from_slice(&w.env, &pt.ciphertexts_wire),
            proof: Bytes::from_slice(&w.env, &pt.proof),
            range_proof: Bytes::new(&w.env),
            from_version: version,
            issuer_epoch: 1,
            auditor_epoch: 1,
            valid_until_ledger: VALID_UNTIL,
            new_sender_hint: Bytes::new(&w.env),
            auditor: Some(auditor.clone()),
        }
    }

    /// The payload of an ordinary payment, built by the version-1 helper.
    fn build_unaudited(&self, amount: u64) -> TransferPayload {
        let w = &self.w;
        let v = client(w).account_state(&self.alice).version;
        let b = build_transfer(
            w,
            &self.alice,
            &self.bob,
            &self.ak,
            &self.bk,
            amount,
            v,
            VALID_UNTIL,
        );
        TransferPayload::from_xdr(&w.env, &b.data).unwrap()
    }

    fn send(&self, p: &TransferPayload) {
        let data = p.clone().to_xdr(&self.w.env);
        client(&self.w).confidential_transfer(&self.alice, &self.bob, &data);
    }

    /// Alice's payment is refused; returns the code. Nothing may have changed.
    fn refused(&self, p: &TransferPayload) -> Option<u32> {
        let before = self.state();
        let data = p.clone().to_xdr(&self.w.env);
        let r = client(&self.w).try_confidential_transfer(&self.alice, &self.bob, &data);
        let c = code(r);
        assert!(before == self.state(), "a refused payment changed state");
        c
    }

    /// Alice signs this payload; the issuer signs only `ctx`.
    fn sign_only(&self, p: &TransferPayload, ctx: &[u8; 32]) {
        let env = &self.w.env;
        let data = p.clone().to_xdr(env);
        env.mock_auths(&[
            MockAuth {
                address: &self.alice,
                invoke: &MockAuthInvoke {
                    contract: &self.w.id,
                    fn_name: "confidential_transfer",
                    args: (self.alice.clone(), self.bob.clone(), data).into_val(env),
                    sub_invokes: &[],
                },
            },
            MockAuth {
                address: &self.w.issuer,
                invoke: &MockAuthInvoke {
                    contract: &self.w.id,
                    fn_name: "confidential_transfer",
                    args: (BytesN::from_array(env, ctx),).into_val(env),
                    sub_invokes: &[],
                },
            },
        ]);
    }

    /// The hash the issuer signs for this payload.
    fn ctx_of(&self, p: &TransferPayload) -> [u8; 32] {
        ctx_for(
            &self.w,
            &self.w.id,
            AttestOp::Transfer,
            &self.alice,
            Some(&self.bob),
            (p.from_version, p.issuer_epoch),
            p.valid_until_ledger,
            &bytes(&p.ciphertexts),
            p.auditor.as_ref(),
        )
    }
}

fn bytes(b: &Bytes) -> StdVec<u8> {
    b.iter().collect()
}

// ---------------------------------------------------------------- interface

#[test]
fn interface_version_is_2() {
    assert_eq!(client(&world()).version(), 2);
}

/// SPEC.md 14.5: numbers are part of the interface.
#[test]
fn auditor_error_codes() {
    use super::Error;
    assert_eq!(
        Some(Error::AuditorNotRegistered as u32),
        AUDITOR_NOT_REGISTERED
    );
    assert_eq!(
        Some(Error::AuditorAlreadyRegistered as u32),
        AUDITOR_ALREADY_REGISTERED
    );
    assert_eq!(Some(Error::AuditorNotGranted as u32), AUDITOR_NOT_GRANTED);
}

// ---------------------------------------------------------------- register_auditor

#[test]
fn register_auditor_stores_the_key_and_gives_no_access() {
    let w = world();
    let c = client(&w);
    let (who, k) = (Address::generate(&w.env), AuditorKey::generate());
    let alice = Address::generate(&w.env);
    register(&w, &alice);
    assert!(c.auditor_info(&who).is_none());

    w.env.ledger().with_mut(|l| l.sequence_number = 17);
    register_auditor(&w, &who, &k);
    assert_event(&w, "auditor_registered", &[&who]);
    let key: BytesN<64> = event(&w)
        .2
        .get(Symbol::new(&w.env, "key"))
        .expect("event key")
        .into_val(&w.env);
    assert_eq!(key, key_bytes(&w, &k.public()));
    // The auditor signs for itself; no issuer approval is asked for.
    assert!(authorised(&w, &who, "register_auditor"));
    assert_eq!(w.env.auths().len(), 1);

    let info = c.auditor_info(&who).expect("registered");
    assert_eq!(info.key, key_bytes(&w, &k.public()));
    assert_eq!(info.registered_at_ledger, 17);
    assert!(!c.is_auditor_granted(&alice, &who));
}

#[test]
fn an_auditor_registers_once() {
    let w = world();
    let (who, k) = new_auditor(&w);
    for again in [k, AuditorKey::generate()] {
        let r = client(&w).try_register_auditor(
            &who,
            &key_bytes(&w, &again.public()),
            &auditor_pok(&w, &who, &again),
        );
        assert_eq!(code(r), AUDITOR_ALREADY_REGISTERED);
    }
}

#[test]
fn register_auditor_refuses_bad_keys_and_proofs() {
    let w = world();
    let c = client(&w);
    let (who, other) = (Address::generate(&w.env), Address::generate(&w.env));
    let (k, k2) = (AuditorKey::generate(), AuditorKey::generate());
    let key = key_bytes(&w, &k.public());
    let good = auditor_pok(&w, &who, &k);
    let attempt = |key: &BytesN<64>, pok: &Bytes| {
        let r = code(c.try_register_auditor(&who, key, pok));
        assert!(c.auditor_info(&who).is_none(), "a refused key was stored");
        r
    };

    // Identity key, and a point that is not on the curve: (1, 3).
    assert_eq!(
        attempt(&key_bytes(&w, &G1Point::IDENTITY), &good),
        POINT_NOT_ON_CURVE
    );
    let mut off = [0u8; 64];
    off[31] = 1;
    off[63] = 3;
    let off = BytesN::from_array(&w.env, &off);
    assert_eq!(attempt(&off, &good), POINT_NOT_ON_CURVE);

    // A proof made for another account, for another key, or by another key's owner.
    assert_eq!(attempt(&key, &auditor_pok(&w, &other, &k)), PROOF_INVALID);
    assert_eq!(attempt(&key, &auditor_pok(&w, &who, &k2)), PROOF_INVALID);
    assert_eq!(attempt(&key_bytes(&w, &k2.public()), &good), PROOF_INVALID);
    // C4: a proof made for the holder operation, or for another contract.
    for ctx in [
        auditor_ctx(&w, &w.id, AttestOp::Register, &who, &k.public()),
        auditor_ctx(&w, &w.token, AttestOp::AuditorRegister, &who, &k.public()),
    ] {
        let pok = Bytes::from_slice(&w.env, &k.prove_pok(&ctx).unwrap());
        assert_eq!(attempt(&key, &pok), PROOF_INVALID);
    }
    // C10: wrong proof length.
    let mut long = good.clone();
    long.push_back(0);
    assert_eq!(attempt(&key, &long), BAD_ENCODING);
    assert_eq!(attempt(&key, &good.slice(0..95)), BAD_ENCODING);

    c.register_auditor(&who, &key, &good);
    assert!(c.auditor_info(&who).is_some());
}

#[test]
fn register_auditor_needs_the_auditors_signature() {
    let w = world();
    let c = client(&w);
    let (who, k) = (Address::generate(&w.env), AuditorKey::generate());
    let (key, pok) = (key_bytes(&w, &k.public()), auditor_pok(&w, &who, &k));
    w.env.set_auths(&[]);
    assert_eq!(code(c.try_register_auditor(&who, &key, &pok)), None);
    assert!(c.auditor_info(&who).is_none());
    w.env.mock_all_auths();
    c.register_auditor(&who, &key, &pok);
}

#[test]
fn register_auditor_is_blocked_while_paused() {
    let w = world();
    let c = client(&w);
    let (who, k) = (Address::generate(&w.env), AuditorKey::generate());
    let (key, pok) = (key_bytes(&w, &k.public()), auditor_pok(&w, &who, &k));
    c.set_paused(&true);
    assert_eq!(code(c.try_register_auditor(&who, &key, &pok)), PAUSED);
    c.set_paused(&false);
    c.register_auditor(&who, &key, &pok);
}

// ---------------------------------------------------------------- grant and revoke

#[test]
fn grant_and_revoke() {
    let w = world();
    let c = client(&w);
    let (alice, bob) = (Address::generate(&w.env), Address::generate(&w.env));
    register(&w, &alice);
    register(&w, &bob);
    let (x, _) = new_auditor(&w);
    let (y, _) = new_auditor(&w);
    assert!(!c.is_auditor_granted(&alice, &x));

    c.grant_auditor(&alice, &x);
    assert_event(&w, "auditor_granted", &[&alice, &x]);
    assert!(authorised(&w, &alice, "grant_auditor"));
    // Exactly this account and this auditor.
    assert!(c.is_auditor_granted(&alice, &x));
    assert!(!c.is_auditor_granted(&alice, &y));
    assert!(!c.is_auditor_granted(&bob, &x));

    c.revoke_auditor(&alice, &x);
    assert_event(&w, "auditor_revoked", &[&alice, &x]);
    assert!(authorised(&w, &alice, "revoke_auditor"));
    assert!(!c.is_auditor_granted(&alice, &x));
    assert_eq!(code(c.try_revoke_auditor(&alice, &x)), AUDITOR_NOT_GRANTED);
    // A revoked auditor stays registered and can be granted again.
    assert!(c.auditor_info(&x).is_some());
    c.grant_auditor(&alice, &x);
    assert!(c.is_auditor_granted(&alice, &x));
}

/// SPEC.md 14.2: granting twice succeeds and keeps the ledger of the first grant.
#[test]
fn granting_twice_keeps_the_first_ledger() {
    let w = world();
    let c = client(&w);
    let alice = Address::generate(&w.env);
    register(&w, &alice);
    let (x, _) = new_auditor(&w);
    let stored = || -> Option<u32> {
        let k = DataKey::AuditorGrant(alice.clone(), x.clone());
        w.env
            .as_contract(&w.id, || w.env.storage().persistent().get(&k))
    };
    assert_eq!(stored(), None);
    w.env.ledger().with_mut(|l| l.sequence_number = 20);
    c.grant_auditor(&alice, &x);
    assert_eq!(stored(), Some(20));
    w.env.ledger().with_mut(|l| l.sequence_number = 30);
    c.grant_auditor(&alice, &x);
    assert_eq!(stored(), Some(20));
    // One revoke is enough after two grants.
    c.revoke_auditor(&alice, &x);
    assert_eq!(stored(), None);
}

#[test]
fn grant_refusals() {
    let w = world();
    let c = client(&w);
    let (alice, nobody) = (Address::generate(&w.env), Address::generate(&w.env));
    register(&w, &alice);
    let (x, _) = new_auditor(&w);
    let refused = |account: &Address, auditor: &Address| {
        let r = code(c.try_grant_auditor(account, auditor));
        assert!(!c.is_auditor_granted(account, auditor));
        r
    };
    assert_eq!(refused(&alice, &nobody), AUDITOR_NOT_REGISTERED);
    assert_eq!(refused(&nobody, &x), ACCOUNT_NOT_REGISTERED);
    c.set_frozen(&alice, &true);
    assert_eq!(refused(&alice, &x), ACCOUNT_FROZEN);
    c.set_frozen(&alice, &false);
    c.set_paused(&true);
    assert_eq!(refused(&alice, &x), PAUSED);
    c.set_paused(&false);
    c.grant_auditor(&alice, &x);
}

/// Only the account itself can grant or revoke: not the auditor, not nobody.
#[test]
fn grant_and_revoke_need_the_accounts_signature() {
    let w = world();
    let c = client(&w);
    let alice = Address::generate(&w.env);
    register(&w, &alice);
    let (x, _) = new_auditor(&w);
    let only_the_auditor_signs = |f: &str| {
        w.env.mock_auths(&[MockAuth {
            address: &x,
            invoke: &MockAuthInvoke {
                contract: &w.id,
                fn_name: f,
                args: (alice.clone(), x.clone()).into_val(&w.env),
                sub_invokes: &[],
            },
        }]);
    };

    w.env.set_auths(&[]);
    assert_eq!(code(c.try_grant_auditor(&alice, &x)), None);
    only_the_auditor_signs("grant_auditor");
    assert_eq!(code(c.try_grant_auditor(&alice, &x)), None);
    assert!(!c.is_auditor_granted(&alice, &x));

    w.env.mock_all_auths();
    c.grant_auditor(&alice, &x);

    w.env.set_auths(&[]);
    assert_eq!(code(c.try_revoke_auditor(&alice, &x)), None);
    only_the_auditor_signs("revoke_auditor");
    assert_eq!(code(c.try_revoke_auditor(&alice, &x)), None);
    assert!(c.is_auditor_granted(&alice, &x));
}

/// C14: withdrawing consent is never blocked.
#[test]
fn revoke_works_while_paused_or_frozen() {
    let w = world();
    let c = client(&w);
    let alice = Address::generate(&w.env);
    register(&w, &alice);
    let (x, _) = new_auditor(&w);

    c.grant_auditor(&alice, &x);
    c.set_paused(&true);
    c.revoke_auditor(&alice, &x);
    assert!(!c.is_auditor_granted(&alice, &x));
    assert_eq!(code(c.try_revoke_auditor(&alice, &x)), AUDITOR_NOT_GRANTED);
    c.set_paused(&false);

    c.grant_auditor(&alice, &x);
    c.set_frozen(&alice, &true);
    c.revoke_auditor(&alice, &x);
    assert!(!c.is_auditor_granted(&alice, &x));
}

// ---------------------------------------------------------------- payments

/// The payment works as before, the event names the auditor, the issuer signed the hash that
/// covers the auditor, and the auditor reads the amount from the event alone.
#[test]
fn audited_payment() {
    let p = pay_world();
    let (w, c) = (&p.w, client(&p.w));
    let amount = 300_123u64;
    let payload = p.build(amount);
    p.send(&payload);

    let (name, topics, data) = event(w);
    let ctx = p.ctx_of(&payload);
    let issuer_signed: StdVec<[u8; 32]> = w
        .env
        .auths()
        .iter()
        .filter(|(a, _)| *a == w.issuer)
        .map(|(_, inv)| match &inv.function {
            AuthorizedFunction::Contract((id, f, args)) => {
                assert_eq!(*id, w.id);
                assert_eq!(*f, Symbol::new(&w.env, "confidential_transfer"));
                assert_eq!(args.len(), 1);
                let h: BytesN<32> = args.get(0).unwrap().into_val(&w.env);
                h.to_array()
            }
            _ => panic!("unexpected authorisation"),
        })
        .collect();
    assert_eq!(issuer_signed, [ctx]);

    assert_eq!(name, Symbol::new(&w.env, "confidential_transfer"));
    let parties: StdVec<Address> = topics.iter().map(|t| t.into_val(&w.env)).collect();
    assert_eq!(parties, [p.alice.clone(), p.bob.clone()]);
    let field = |k: &str| data.get(Symbol::new(&w.env, k)).expect("event field");
    let auditor: Option<Address> = field("auditor").into_val(&w.env);
    assert_eq!(auditor, Some(p.x.clone()));
    let epoch: u32 = field("auditor_epoch").into_val(&w.env);
    assert_eq!(epoch, 1);
    let published: Bytes = field("ciphertexts").into_val(&w.env);
    assert_eq!(published, payload.ciphertexts);
    let cts = TransferCiphertexts::from_wire(&bytes(&published)).unwrap();
    let t16 = Bsgs::new(16);
    assert_eq!(
        auditor_decrypt_transfer(&p.xk, &cts, &t16),
        Ok(Some(amount))
    );
    let stranger = AuditorKey::generate();
    assert_eq!(auditor_decrypt_transfer(&stranger, &cts, &t16), Ok(None));

    let (ac, ad) = avail(w, &p.alice);
    assert!(holder_check_balance(&p.ak, &ac, &ad, FUNDS - amount).unwrap());
    let bob = c.account_state(&p.bob);
    assert_eq!(bob.pending_credits, 1);
    let pending = bytes(&bob.pending);
    let mut total = 0;
    for (i, ct) in pending.chunks(128).enumerate() {
        let point = |b: &[u8]| G1Point::from_slice_wellformed(b).unwrap();
        let limb = holder_decrypt_point(&p.bk, &point(&ct[..64]), &point(&ct[64..]), &t16);
        total += limb.unwrap().unwrap() << (16 * i);
    }
    assert_eq!(total, amount);
    c.merge(&p.bob, &Bytes::new(&w.env));
    let (bc, bd) = avail(w, &p.bob);
    assert!(holder_check_balance(&p.bk, &bc, &bd, amount).unwrap());

    // The same payload does not work twice.
    assert_eq!(p.refused(&payload), STALE_VERSION);
}

/// A payment without an auditor behaves as in version 1: sizes, hash, balances.
fn check_unaudited_payment(p: &Pay) {
    let payload = p.build_unaudited(1_234);
    assert_eq!(payload.auditor, None);
    assert_eq!(
        (payload.ciphertexts.len(), payload.proof.len()),
        (1_280, 1_664)
    );
    let ctx = p.ctx_of(&payload);
    // The issuer's signature over any other hash does not cover the payment.
    let mut other = ctx;
    other[0] ^= 1;
    p.sign_only(&payload, &other);
    assert_eq!(
        p.refused(&payload),
        None,
        "expected a missing authorisation"
    );
    p.sign_only(&payload, &ctx);
    p.send(&payload);

    let (_, _, data) = event(&p.w);
    let field = |k: &str| data.get(Symbol::new(&p.w.env, k)).expect("event field");
    // soroban-sdk 28 and later leave a field that is `None` out of the event map.
    let auditor: Option<Address> = data
        .get(Symbol::new(&p.w.env, "auditor"))
        .and_then(|v| v.into_val(&p.w.env));
    assert_eq!(auditor, None);
    let epoch: u32 = field("auditor_epoch").into_val(&p.w.env);
    assert_eq!(epoch, 0);
    let (c, d) = avail(&p.w, &p.alice);
    assert!(holder_check_balance(&p.ak, &c, &d, FUNDS - 1_234).unwrap());
}

/// Guard: nobody uses the auditor feature.
#[test]
fn unaudited_payment_still_works() {
    check_unaudited_payment(&funded_world());
}

/// The payer has granted an auditor but does not name it in this payment.
#[test]
fn a_grant_does_not_change_unaudited_payments() {
    check_unaudited_payment(&pay_world());
}

#[test]
fn unregistered_ungranted_and_revoked_auditors_are_refused() {
    let p = pay_world();
    let c = client(&p.w);
    let (nobody, nk) = (Address::generate(&p.w.env), AuditorKey::generate());
    assert_eq!(
        p.refused(&p.build_to(&nobody, &nk.public(), 10)),
        AUDITOR_NOT_REGISTERED
    );
    let (y, yk) = new_auditor(&p.w);
    assert_eq!(
        p.refused(&p.build_to(&y, &yk.public(), 10)),
        AUDITOR_NOT_GRANTED
    );
    // Built while the grant existed, revoked before it lands.
    let payload = p.build(10);
    c.revoke_auditor(&p.alice, &p.x);
    assert_eq!(p.refused(&payload), AUDITOR_NOT_GRANTED);
    // SPEC.md 14.3: decided before any authorisation is asked for.
    p.w.env.set_auths(&[]);
    assert_eq!(p.refused(&payload), AUDITOR_NOT_GRANTED);
    p.w.env.mock_all_auths();
    // Granted again, the same payload is good.
    c.grant_auditor(&p.alice, &p.x);
    p.send(&payload);
}

/// Company B cannot use company A's grant, as payer or as receiver.
#[test]
fn a_grant_counts_for_its_own_account_only() {
    let p = pay_world();
    let c = client(&p.w);
    let payload = p.build_from(false, &p.x, &p.xk.public(), 10);
    let before = p.state();
    let data = payload.to_xdr(&p.w.env);
    let r = c.try_confidential_transfer(&p.bob, &p.alice, &data);
    assert_eq!(code(r), AUDITOR_NOT_GRANTED);
    assert!(before == p.state());

    let (y, yk) = new_auditor(&p.w);
    c.grant_auditor(&p.bob, &y);
    assert_eq!(
        p.refused(&p.build_to(&y, &yk.public(), 10)),
        AUDITOR_NOT_GRANTED
    );
    p.send(&p.build(10));
}

/// SPEC.md 14.3 table: 2 of the 16 combinations are allowed; the other 14 are `BadEncoding`.
#[test]
fn inconsistent_auditor_encodings_are_refused() {
    let p = pay_world();
    let (with, without) = (p.build(10), p.build_unaudited(10));
    let mut refused = 0;
    for bits in 0..16u32 {
        let pick = |b: u32| if bits >> b & 1 == 1 { &with } else { &without };
        if bits == 0 || bits == 15 {
            continue;
        }
        let mixed = TransferPayload {
            auditor: pick(0).auditor.clone(),
            auditor_epoch: pick(1).auditor_epoch,
            ciphertexts: pick(2).ciphertexts.clone(),
            proof: pick(3).proof.clone(),
            ..with.clone()
        };
        assert_eq!(p.refused(&mixed), BAD_ENCODING, "combination {bits:04b}");
        refused += 1;
    }
    assert_eq!(refused, 14);
    // Epochs other than the one in the table, and lengths of neither shape.
    for epoch in [2, u32::MAX] {
        for base in [&with, &without] {
            let mut odd = base.clone();
            odd.auditor_epoch = epoch;
            assert_eq!(p.refused(&odd), BAD_ENCODING);
        }
    }
    let mut odd = with.clone();
    odd.ciphertexts.push_back(0);
    assert_eq!(p.refused(&odd), BAD_ENCODING);
    let mut odd = with.clone();
    odd.proof.push_back(0);
    assert_eq!(p.refused(&odd), BAD_ENCODING);
    p.send(&with);
}

/// C13: the issuer signed a payment that names `x`. With any other auditor the contract
/// recomputes another hash, so the issuer's signature does not cover it.
#[test]
fn auditor_swapped_after_the_issuer_signed_is_refused() {
    let p = pay_world();
    let c = client(&p.w);
    let (y, _) = new_auditor(&p.w);
    // A second account that registered the very same key: only the address differs.
    let twin = Address::generate(&p.w.env);
    register_auditor(&p.w, &twin, &p.xk);
    c.grant_auditor(&p.alice, &y);
    c.grant_auditor(&p.alice, &twin);

    let payload = p.build(10);
    let signed = p.ctx_of(&payload);
    for other in [&y, &twin] {
        let mut swapped = payload.clone();
        swapped.auditor = Some(other.clone());
        assert_ne!(p.ctx_of(&swapped), signed);
        p.sign_only(&swapped, &signed);
        assert_eq!(
            p.refused(&swapped),
            None,
            "expected a missing authorisation"
        );
        // Even if the issuer signs whatever it is asked to, the proof is bound to `x`.
        p.w.env.mock_all_auths();
        assert_eq!(p.refused(&swapped), PROOF_INVALID);
    }
    // The auditor removed, shaped as an unaudited payment.
    let mut removed = payload.clone();
    removed.auditor = None;
    removed.auditor_epoch = 0;
    removed.ciphertexts = payload.ciphertexts.slice(0..1_280);
    removed.proof = payload.proof.slice(0..1_664);
    p.sign_only(&removed, &signed);
    assert_eq!(
        p.refused(&removed),
        None,
        "expected a missing authorisation"
    );

    p.sign_only(&payload, &signed);
    p.send(&payload);
}

/// C5, C13: on the host's curve functions too, the copy must hold the payment's amount and be
/// encrypted to the key in the contract's own state.
#[test]
fn wrong_copy_is_refused_on_chain() {
    let p = pay_world();
    let payload = p.build(0x0001_0002);
    let other = p.build(0x0003_0004);
    for limb in 0..4u32 {
        let at = 1_280 + 128 * limb;
        let mut bad = payload.clone();
        bad.ciphertexts = payload.ciphertexts.slice(0..at);
        bad.ciphertexts
            .append(&other.ciphertexts.slice(at..at + 128));
        bad.ciphertexts
            .append(&payload.ciphertexts.slice(at + 128..1_792));
        assert_eq!(bad.ciphertexts.len(), 1_792);
        assert_eq!(p.refused(&bad), PROOF_INVALID, "limb {limb}");
    }
    let stranger = AuditorKey::generate().public();
    assert_eq!(p.refused(&p.build_to(&p.x, &stranger, 10)), PROOF_INVALID);

    // First commitment of the auditor equations, and the last response (`z_sig`, limb 3).
    let mut swapped = bytes(&payload.proof);
    let (a, b) = (64 * 5, 64 * 6);
    let first: StdVec<u8> = swapped[a..a + 64].to_vec();
    swapped.copy_within(b..b + 64, a);
    swapped[b..b + 64].copy_from_slice(&first);
    let mut last = bytes(&payload.proof);
    *last.last_mut().unwrap() ^= 1;
    for proof in [swapped, last] {
        let mut bad = payload.clone();
        bad.proof = Bytes::from_slice(&p.w.env, &proof);
        assert_eq!(p.refused(&bad), PROOF_INVALID);
    }
    p.send(&payload);
}

/// `err_of` must keep telling contract errors from host errors, or `code` above is meaningless.
#[test]
fn error_helper_reads_contract_codes() {
    let w = world();
    let nobody = Address::generate(&w.env);
    let e: StdString = err_of(client(&w).try_merge(&nobody, &Bytes::new(&w.env)));
    assert!(e.contains("Contract, #300"), "{e}");
}
