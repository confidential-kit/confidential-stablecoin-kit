// SPDX-License-Identifier: Apache-2.0
//! Contract tests. Proofs and ciphertexts are made by `sik-ce-client` (arkworks, off-chain) and
//! verified by the contract on the Soroban host (differential check of the two backends that
//! share the verifier code in `sik-ce-crypto`). DEMO-ONLY.
extern crate std;

use super::*;
use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::keys::{HolderKey, IssuerKey};
use sik_ce_client::transfer::{holder_check_balance, holder_decrypt_point, prove_transfer};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::HashBackend;
use soroban_sdk::testutils::{Address as _, AuthorizedFunction, Ledger as _};
use soroban_sdk::token::StellarAssetClient;
use soroban_sdk::{Env, IntoVal, Symbol};
use std::vec::Vec as StdVec;

pub(super) struct World {
    pub(super) env: Env,
    pub(super) id: Address,
    pub(super) token: Address,
    pub(super) admin: Address,
    pub(super) issuer: Address,
    pub(super) issuer_key: IssuerKey,
}

pub(super) fn params(
    env: &Env,
    admin: &Address,
    issuer: &Address,
    token: &Address,
    ik: &IssuerKey,
) -> InitParams {
    InitParams {
        admin: admin.clone(),
        issuer: issuer.clone(),
        underlying: token.clone(),
        issuer_key: BytesN::from_array(env, &ik.public().to_be_bytes()),
        max_pending_credits: 255,
        max_total_wrapped: 1_000_000_000_000,
        unwrap_window_ledgers: 0,
        max_unwrap_per_window: 0,
        large_unwrap_threshold: 0,
        large_unwrap_delay_ledgers: 0,
        key_activation_delay_ledgers: MIN_KEY_ACTIVATION_DELAY,
        clawback_enabled: false,
    }
}

pub(super) fn world() -> World {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();
    let admin = Address::generate(&env);
    let issuer = Address::generate(&env);
    let sac = env.register_stellar_asset_contract_v2(issuer.clone());
    let token = sac.address();
    let issuer_key = IssuerKey::generate();
    let id = env.register(
        ConfidentialWrapper,
        (params(&env, &admin, &issuer, &token, &issuer_key),),
    );
    World {
        env,
        id,
        token,
        admin,
        issuer,
        issuer_key,
    }
}

pub(super) fn client(w: &World) -> ConfidentialWrapperClient<'_> {
    ConfidentialWrapperClient::new(&w.env, &w.id)
}

pub(super) fn xdr(env: &Env, a: &Address) -> StdVec<u8> {
    let b = a.clone().to_xdr(env);
    let mut v = std::vec![0u8; b.len() as usize];
    b.copy_into_slice(&mut v);
    v
}

pub(super) fn sha(b: &[u8]) -> [u8; 32] {
    NativeBackend.sha256(&[b]).unwrap()
}

/// Off-chain recomputation of the context hash, as the issuer tool does.
#[allow(clippy::too_many_arguments)]
pub(super) fn ctx_off(
    w: &World,
    op: AttestOp,
    from: &Address,
    to: Option<&Address>,
    from_version: u32,
    valid_until: u32,
    ct: &[u8],
    amount: i128,
) -> [u8; 32] {
    let c = xdr(&w.env, &w.id);
    let f = xdr(&w.env, from);
    let t = to.map(|t| xdr(&w.env, t)).unwrap_or_default();
    let n = w.env.ledger().network_id().to_array();
    context_hash(
        &NativeBackend,
        &AttestationContext {
            contract: &c,
            network_id: &n,
            op,
            from: &f,
            to: &t,
            operator: &[],
            from_version,
            issuer_epoch: 1,
            auditor_epoch: 0,
            range_mode: 0,
            valid_until,
            ct_hash: &sha(ct),
            amount,
            auditor: &[],
        },
    )
    .unwrap()
}

pub(super) fn register(w: &World, who: &Address) -> HolderKey {
    let k = HolderKey::generate();
    let key = k.public().to_be_bytes();
    let ctx = ctx_off(w, AttestOp::Register, who, None, 0, 0, &key, 0);
    let pok = k.prove_pok(&ctx).unwrap();
    client(w).register_key(
        who,
        &BytesN::from_array(&w.env, &key),
        &Bytes::from_slice(&w.env, &pok),
    );
    // The issuer authorised exactly `register_key([context_hash])`.
    let auths = w.env.auths();
    let issuer_auth = auths
        .iter()
        .find(|(a, _)| *a == w.issuer)
        .expect("issuer auth");
    match &issuer_auth.1.function {
        AuthorizedFunction::Contract((cid, f, args)) => {
            assert_eq!(*cid, w.id);
            assert_eq!(*f, Symbol::new(&w.env, "register_key"));
            let want: soroban_sdk::Vec<soroban_sdk::Val> =
                vec![&w.env, BytesN::from_array(&w.env, &ctx).into_val(&w.env)];
            assert_eq!(args.len(), 1);
            let got: BytesN<32> = args.get(0).unwrap().into_val(&w.env);
            let want0: BytesN<32> = want.get(0).unwrap().into_val(&w.env);
            assert_eq!(got, want0);
        }
        _ => panic!("unexpected auth"),
    }
    k
}

pub(super) fn fund(w: &World, who: &Address, amount: i128) {
    StellarAssetClient::new(&w.env, &w.token).mint(who, &amount);
}

pub(super) struct Built {
    pub(super) data: Bytes,
    pub(super) ct: StdVec<u8>,
    pub(super) ctx: [u8; 32],
}

#[allow(clippy::too_many_arguments)]
pub(super) fn build_transfer(
    w: &World,
    from: &Address,
    to: &Address,
    fk: &HolderKey,
    tk: &HolderKey,
    amount: u64,
    from_version: u32,
    valid_until: u32,
) -> Built {
    let f = |wire: &[u8]| {
        Ok(ctx_off(
            w,
            AttestOp::Transfer,
            from,
            Some(to),
            from_version,
            valid_until,
            wire,
            0,
        ))
    };
    let pt = prove_transfer(
        &f,
        &fk.public(),
        &tk.public(),
        &w.issuer_key.public(),
        amount,
    )
    .unwrap();
    let payload = TransferPayload {
        ciphertexts: Bytes::from_slice(&w.env, &pt.ciphertexts_wire),
        proof: Bytes::from_slice(&w.env, &pt.proof),
        range_proof: Bytes::new(&w.env),
        from_version,
        issuer_epoch: 1,
        auditor_epoch: 0,
        valid_until_ledger: valid_until,
        new_sender_hint: Bytes::new(&w.env),
        auditor: None,
    };
    Built {
        data: payload.to_xdr(&w.env),
        ct: pt.ciphertexts_wire,
        ctx: pt.context_hash,
    }
}

pub(super) fn avail(w: &World, who: &Address) -> (G1Point, G1Point) {
    let st = client(w).account_state(who);
    let mut a = [0u8; 128];
    st.available.copy_into_slice(&mut a);
    (
        G1Point::from_slice_wellformed(&a[..64]).unwrap(),
        G1Point::from_slice_wellformed(&a[64..]).unwrap(),
    )
}

pub(super) fn unwrap_data(w: &World, from_version: u32, valid_until: u32) -> Bytes {
    UnwrapPayload {
        from_version,
        valid_until_ledger: valid_until,
        new_hint: Bytes::new(&w.env),
        range_proof: Bytes::new(&w.env),
    }
    .to_xdr(&w.env)
}

pub(super) fn err_of<T, E: core::fmt::Debug>(r: Result<T, E>) -> std::string::String {
    match r {
        Ok(_) => "ok".into(),
        Err(e) => {
            let raw = std::format!("{e:?}");
            // Contract errors surface as `Error(Contract, #N)`; append the variant name.
            let code = raw
                .split('#')
                .nth(1)
                .and_then(|t| t.split(')').next())
                .and_then(|t| t.parse::<u32>().ok());
            match code.and_then(error_name) {
                Some(n) => std::format!("{raw} {n}"),
                None => raw,
            }
        }
    }
}

pub(super) fn error_name(code: u32) -> Option<&'static str> {
    use crate::errors::Error as E;
    let all: [(E, &str); 29] = [
        (E::NotInitialized, "NotInitialized"),
        (E::AlreadyInitialized, "AlreadyInitialized"),
        (E::Unauthorized, "Unauthorized"),
        (E::Paused, "Paused"),
        (E::FeatureDisabled, "FeatureDisabled"),
        (E::BadEncoding, "BadEncoding"),
        (E::NonCanonicalScalar, "NonCanonicalScalar"),
        (E::NonCanonicalPoint, "NonCanonicalPoint"),
        (E::PointNotOnCurve, "PointNotOnCurve"),
        (E::ProofInvalid, "ProofInvalid"),
        (E::AttestationMissing, "AttestationMissing"),
        (E::StaleVersion, "StaleVersion"),
        (E::RangeModeViolation, "RangeModeViolation"),
        (E::DeadlineExpired, "DeadlineExpired"),
        (E::AuditorEpochMismatch, "AuditorEpochMismatch"),
        (E::IssuerEpochMismatch, "IssuerEpochMismatch"),
        (E::AccountNotRegistered, "AccountNotRegistered"),
        (E::AlreadyRegistered, "AlreadyRegistered"),
        (E::PendingFull, "PendingFull"),
        (E::PendingNotEmpty, "PendingNotEmpty"),
        (E::InsufficientPool, "InsufficientPool"),
        (E::AmountInvalid, "AmountInvalid"),
        (E::SelfTransfer, "SelfTransfer"),
        (E::AccountFrozen, "AccountFrozen"),
        (E::PolicyDenied, "PolicyDenied"),
        (E::PoolCapExceeded, "PoolCapExceeded"),
        (E::VelocityCapExceeded, "VelocityCapExceeded"),
        (E::UnwrapNotReady, "UnwrapNotReady"),
        (E::ActivationTooSoon, "ActivationTooSoon"),
    ];
    all.into_iter()
        .find(|(e, _)| *e as u32 == code)
        .map(|(_, n)| n)
}

#[test]
fn constructor_validates_and_reads_metadata() {
    let w = world();
    let c = client(&w);
    assert_eq!(c.version(), INTERFACE_VERSION);
    assert_eq!(c.total_wrapped(), 0);
    assert_eq!(c.range_mode(), 0);
    assert_eq!(c.decimals(), 7);
    assert_eq!(c.issuer_key().epoch, 1);
    assert_eq!(c.log_head(), BytesN::from_array(&w.env, &[0u8; 32]));
    assert!(c.auditor_key().is_none());

    // clawback enabled -> FeatureDisabled; identity issuer key -> PointNotOnCurve
    let env = &w.env;
    let mut p = params(env, &w.admin, &w.issuer, &w.token, &w.issuer_key);
    p.clawback_enabled = true;
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        env.register(ConfidentialWrapper, (p.clone(),))
    }));
    assert!(r.is_err());
    let mut p = params(env, &w.admin, &w.issuer, &w.token, &w.issuer_key);
    p.issuer_key = BytesN::from_array(env, &[0u8; 64]);
    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        env.register(ConfidentialWrapper, (p.clone(),))
    }));
    assert!(r.is_err());
}

#[test]
fn full_flow_register_wrap_merge_transfer_unwrap() {
    let w = world();
    let c = client(&w);
    let (alice, bob) = (Address::generate(&w.env), Address::generate(&w.env));
    let ak = register(&w, &alice);
    let bk = register(&w, &bob);
    fund(&w, &alice, 5_000_000);

    c.wrap(&alice, &alice, &1_000_000);
    assert_eq!(c.total_wrapped(), 1_000_000);
    assert_eq!(c.account_state(&alice).pending_public, 1_000_000);
    c.merge(&alice, &Bytes::new(&w.env));
    let (ac, ad) = avail(&w, &alice);
    assert!(holder_check_balance(&ak, &ac, &ad, 1_000_000).unwrap());

    let v = c.account_state(&alice).version;
    let b = build_transfer(&w, &alice, &bob, &ak, &bk, 300_123, v, 1_000);
    w.env.cost_estimate().budget().reset_default();
    w.env.cost_estimate().budget().reset_unlimited();
    c.confidential_transfer(&alice, &bob, &b.data);
    let cpu = w.env.cost_estimate().budget().cpu_instruction_cost();
    std::println!("local-host CPU for confidential_transfer (native contract, not Wasm): {cpu}");

    // issuer co-signed exactly the context hash it can recompute off-chain
    let auths = w.env.auths();
    assert!(auths.iter().any(|(a, inv)| *a == w.issuer
        && matches!(&inv.function, AuthorizedFunction::Contract((_, f, args))
            if *f == Symbol::new(&w.env, "confidential_transfer")
            && args.len() == 1
            && args.get(0).map(|x| { let h: BytesN<32> = x.into_val(&w.env); h.to_array() == b.ctx }).unwrap_or(false))));
    assert_ne!(c.log_head(), BytesN::from_array(&w.env, &[0u8; 32]));

    let (ac, ad) = avail(&w, &alice);
    assert!(holder_check_balance(&ak, &ac, &ad, 1_000_000 - 300_123).unwrap());
    // bob decrypts his pending limbs
    let st = c.account_state(&bob);
    assert_eq!(st.pending_credits, 1);
    let mut pend = [0u8; 512];
    st.pending.copy_into_slice(&mut pend);
    let t = Bsgs::new(24);
    let mut total = 0u64;
    for i in 0..4 {
        let cp = G1Point::from_slice_wellformed(&pend[128 * i..128 * i + 64]).unwrap();
        let dp = G1Point::from_slice_wellformed(&pend[128 * i + 64..128 * i + 128]).unwrap();
        total += holder_decrypt_point(&bk, &cp, &dp, &t).unwrap().unwrap() << (16 * i);
    }
    assert_eq!(total, 300_123);
    c.merge(&bob, &Bytes::new(&w.env));
    let (bc, bd) = avail(&w, &bob);
    assert!(holder_check_balance(&bk, &bc, &bd, 300_123).unwrap());
    assert_eq!(c.account_state(&bob).pending_credits, 0);

    // bob unwraps 100_000 to a public address
    let carol = Address::generate(&w.env);
    let bv = c.account_state(&bob).version;
    c.unwrap(&bob, &carol, &100_000, &unwrap_data(&w, bv, 1_000));
    let (bc, bd) = avail(&w, &bob);
    assert!(holder_check_balance(&bk, &bc, &bd, 200_123).unwrap());
    assert_eq!(c.total_wrapped(), 900_000);
    let tok = soroban_sdk::token::TokenClient::new(&w.env, &w.token);
    assert_eq!(tok.balance(&carol), 100_000);
    assert_eq!(tok.balance(&w.id), 900_000);
    let _ = (
        ctx_off(
            &w,
            AttestOp::Unwrap,
            &bob,
            Some(&carol),
            bv,
            1_000,
            &[],
            100_000,
        ),
        b.ct,
    );
}

#[test]
fn rejections() {
    let w = world();
    let c = client(&w);
    let (alice, bob, mallory) = (
        Address::generate(&w.env),
        Address::generate(&w.env),
        Address::generate(&w.env),
    );
    let ak = register(&w, &alice);
    let bk = register(&w, &bob);
    fund(&w, &alice, 10_000);
    c.wrap(&alice, &alice, &10_000);
    c.merge(&alice, &Bytes::new(&w.env));
    let v = c.account_state(&alice).version;

    // tampered proof: one bit flipped after the issuer saw it
    let b = build_transfer(&w, &alice, &bob, &ak, &bk, 50, v, 1_000);
    let mut p = TransferPayload::from_xdr(&w.env, &b.data).unwrap();
    let mut proof = [0u8; TRANSFER_PROOF_LEN];
    p.proof.copy_into_slice(&mut proof);
    let last = proof.len() - 1;
    proof[last] ^= 1;
    p.proof = Bytes::from_slice(&w.env, &proof);
    let r = c.try_confidential_transfer(&alice, &bob, &p.to_xdr(&w.env));
    let e = err_of(r);
    assert!(e.contains("ProofInvalid"), "got {e}");

    // valid transfer, then replay of the same payload: StaleVersion
    c.confidential_transfer(&alice, &bob, &b.data);
    let r = c.try_confidential_transfer(&alice, &bob, &b.data);
    assert!(err_of(r).contains("StaleVersion"));

    // unregistered sender
    let r = c.try_confidential_transfer(&mallory, &bob, &b.data);
    assert!(err_of(r).contains("AccountNotRegistered"));
    // self transfer
    let r = c.try_confidential_transfer(&alice, &alice, &b.data);
    assert!(err_of(r).contains("SelfTransfer"));
    // expired deadline
    w.env.ledger().with_mut(|l| l.sequence_number = 2_000);
    let v = c.account_state(&alice).version;
    let b2 = build_transfer(&w, &alice, &bob, &ak, &bk, 5, v, 1_999);
    assert!(err_of(c.try_confidential_transfer(&alice, &bob, &b2.data)).contains("DeadlineExpired"));
    // trailing byte after the XDR payload
    let b3 = build_transfer(&w, &alice, &bob, &ak, &bk, 5, v, 3_000);
    let mut data = b3.data.clone();
    data.push_back(0);
    let e = err_of(c.try_confidential_transfer(&alice, &bob, &data));
    // The host rejects trailing bytes during XDR deserialisation (Context/InvalidAction) before
    // our strict re-encode check can run; either way the call reverts.
    assert!(
        e.contains("BadEncoding") || e.contains("InvalidAction"),
        "got {e}"
    );
    // register twice
    let key = BytesN::from_array(&w.env, &ak.public().to_be_bytes());
    assert!(err_of(c.try_register_key(
        &alice,
        &key,
        &Bytes::from_slice(&w.env, &[0u8; KEY_POK_LEN])
    ))
    .contains("AlreadyRegistered"));
    // bad PoK for a new account
    let k = HolderKey::generate();
    let key = BytesN::from_array(&w.env, &k.public().to_be_bytes());
    let bad_pok = k.prove_pok(&[1u8; 32]).unwrap();
    assert!(
        err_of(c.try_register_key(&mallory, &key, &Bytes::from_slice(&w.env, &bad_pok)))
            .contains("ProofInvalid")
    );
    // features outside this build
    assert!(
        err_of(c.try_clawback(&alice, &1, &bob, &Bytes::new(&w.env))).contains("FeatureDisabled")
    );
    assert!(err_of(c.try_set_operator(&alice, &bob, &10)).contains("FeatureDisabled"));
    assert!(err_of(c.try_set_range_mode(&1, &None)).contains("FeatureDisabled"));
    // pool cap
    fund(&w, &alice, 2_000_000_000_000);
    assert!(err_of(c.try_wrap(&alice, &alice, &1_000_000_000_000)).contains("PoolCapExceeded"));
    // freeze blocks receiving; pause blocks wrap but not merge
    c.set_frozen(&bob, &true);
    assert!(err_of(c.try_wrap(&alice, &bob, &1)).contains("AccountFrozen"));
    c.set_frozen(&bob, &false);
    c.set_paused(&true);
    assert!(err_of(c.try_wrap(&alice, &bob, &1)).contains("Paused"));
    c.merge(&bob, &Bytes::new(&w.env));
    c.set_paused(&false);
    // unwrap more than the pool
    let bv = c.account_state(&bob).version;
    assert!(
        err_of(c.try_unwrap(&bob, &mallory, &20_000, &unwrap_data(&w, bv, 3_000)))
            .contains("InsufficientPool")
    );
}

/// Without the issuer's authorisation the transfer fails in the host's auth check.
#[test]
fn transfer_without_issuer_cosignature_fails() {
    let w = world();
    let c = client(&w);
    let (alice, bob) = (Address::generate(&w.env), Address::generate(&w.env));
    let ak = register(&w, &alice);
    let bk = register(&w, &bob);
    fund(&w, &alice, 1_000);
    c.wrap(&alice, &alice, &1_000);
    c.merge(&alice, &Bytes::new(&w.env));
    let v = c.account_state(&alice).version;
    let b = build_transfer(&w, &alice, &bob, &ak, &bk, 10, v, 1_000);
    // only the sender authorises
    w.env.set_auths(&[]);
    w.env.mock_auths(&[soroban_sdk::testutils::MockAuth {
        address: &alice,
        invoke: &soroban_sdk::testutils::MockAuthInvoke {
            contract: &w.id,
            fn_name: "confidential_transfer",
            args: (alice.clone(), bob.clone(), b.data.clone()).into_val(&w.env),
            sub_invokes: &[],
        },
    }]);
    let r = c.try_confidential_transfer(&alice, &bob, &b.data);
    let e = err_of(r);
    std::println!("transfer without issuer auth: {e}");
    assert!(
        e != "ok" && !e.contains("ProofInvalid"),
        "expected host auth failure, got {e}"
    );
}

#[test]
fn velocity_cap() {
    let env = Env::default();
    env.mock_all_auths();
    env.cost_estimate().budget().reset_unlimited();
    let (admin, issuer) = (Address::generate(&env), Address::generate(&env));
    let token = env
        .register_stellar_asset_contract_v2(issuer.clone())
        .address();
    let ik = IssuerKey::generate();
    let mut p = params(&env, &admin, &issuer, &token, &ik);
    p.unwrap_window_ledgers = 100;
    p.max_unwrap_per_window = 500;
    let id = env.register(ConfidentialWrapper, (p,));
    let w = World {
        env,
        id,
        token,
        admin,
        issuer,
        issuer_key: ik,
    };
    let c = client(&w);
    let alice = Address::generate(&w.env);
    register(&w, &alice);
    fund(&w, &alice, 1_000);
    c.wrap(&alice, &alice, &1_000);
    c.merge(&alice, &Bytes::new(&w.env));
    let v = c.account_state(&alice).version;
    c.unwrap(&alice, &alice, &400, &unwrap_data(&w, v, 1_000));
    let v = c.account_state(&alice).version;
    assert!(
        err_of(c.try_unwrap(&alice, &alice, &200, &unwrap_data(&w, v, 1_000)))
            .contains("VelocityCapExceeded")
    );
    w.env.ledger().with_mut(|l| l.sequence_number += 100);
    c.unwrap(&alice, &alice, &200, &unwrap_data(&w, v, 1_000));
}

#[test]
fn generator_h_is_on_curve_on_the_host() {
    let env = Env::default();
    let b = host::HostBackend::new(&env);
    use sik_ce_crypto::backend::G1Backend;
    assert!(b.is_on_curve(&sik_ce_crypto::params::GEN_H).unwrap());
    assert!(b.is_on_curve(&GEN_G).unwrap());
}

#[test]
fn host_and_native_backends_agree() {
    use sik_ce_crypto::backend::{FrBackend, G1Backend};
    let env = Env::default();
    env.cost_estimate().budget().reset_unlimited();
    let h = host::HostBackend::new(&env);
    let n = NativeBackend;
    let a = sik_ce_crypto::encoding::Scalar::from_u64(123_456_789);
    let bb = sik_ce_crypto::encoding::Scalar::from_u64(987_654_321);
    assert_eq!(FrBackend::mul(&h, &a, &bb), FrBackend::mul(&n, &a, &bb));
    assert_eq!(FrBackend::sub(&h, &a, &bb), FrBackend::sub(&n, &a, &bb));
    assert_eq!(FrBackend::inv(&h, &a), FrBackend::inv(&n, &a));
    let hi = [0xab; 32];
    let lo = [0xff; 32];
    assert_eq!(h.reduce_wide(&hi, &lo), n.reduce_wide(&hi, &lo));
    let p = G1Backend::mul(&n, &GEN_G, &a).unwrap();
    assert_eq!(G1Backend::mul(&h, &GEN_G, &a).unwrap(), p);
    assert_eq!(
        G1Backend::msm(&h, &[GEN_G, p], &[bb, a]),
        G1Backend::msm(&n, &[GEN_G, p], &[bb, a])
    );
    assert_eq!(h.sha256(&[b"abc"]), n.sha256(&[b"abc"]));
    // identity handling on the host
    assert_eq!(G1Backend::add(&h, &G1Point::IDENTITY, &p).unwrap(), p);
}

#[test]
fn interface_version_is_stable() {
    let env = Env::default();
    assert_eq!(ConfidentialWrapper::version(env), INTERFACE_VERSION);
    assert_eq!(INTERFACE_VERSION, 2);
}

#[test]
fn error_codes_are_unique() {
    use Error::*;
    let all = [
        NotInitialized,
        AlreadyInitialized,
        Unauthorized,
        Paused,
        FeatureDisabled,
        BadEncoding,
        NonCanonicalScalar,
        NonCanonicalPoint,
        PointNotOnCurve,
        ProofInvalid,
        AttestationMissing,
        StaleVersion,
        RangeModeViolation,
        DeadlineExpired,
        AuditorEpochMismatch,
        IssuerEpochMismatch,
        AccountNotRegistered,
        AlreadyRegistered,
        PendingFull,
        PendingNotEmpty,
        InsufficientPool,
        AmountInvalid,
        SelfTransfer,
        AccountFrozen,
        NotOperator,
        OperatorExpired,
        PolicyDenied,
        InvalidModeTransition,
        PoolCapExceeded,
        VelocityCapExceeded,
        DelayedPathRequired,
        UnwrapNotReady,
        UnwrapRequestNotFound,
        ActivationTooSoon,
    ];
    for (i, a) in all.iter().enumerate() {
        for b in all.iter().skip(i + 1) {
            assert_ne!(*a as u32, *b as u32);
        }
    }
}
