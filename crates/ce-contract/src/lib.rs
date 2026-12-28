// SPDX-License-Identifier: Apache-2.0
//! confidential-engine stage-1 wrapper contract (interface version 2).
//!
//! # DEMO-ONLY
//!
//! * Unaudited. Not for value. Gates G-CRYPTO, G-VALUE, G-ZK, G-LEGAL are closed. Testnet only.
//! * Amounts are encrypted from the public; visible to the issuer; not zero-knowledge (G-ZK).
//!   The issuer reads every amount and co-signs every transfer, unwrap and registration.
//! * Validity (range, affordability) is the issuer's attestation, not a proof.
//!
//! Implemented (SPEC.md section 5): constructor, views, `register_key` (Schnorr PoK + issuer
//! co-signature), `wrap`, `merge`, `confidential_transfer` (sigma proof on the host, one MSM),
//! `unwrap` (issuer co-signature), velocity cap, `set_paused`, `set_frozen`, `extend_ttl`,
//! `log_head`. Interface version 2 (SPEC.md section 14) adds the payer-chosen auditor:
//! `register_auditor`, `grant_auditor`, `revoke_auditor` and payments that name one auditor.
//! Not in this build, reverting `FeatureDisabled` (#5): operators (CE-024), the contract-wide
//! auditor key and issuer key scheduling (CE-025), key rotation (CE-020), delayed unwraps,
//! clawback and range modes 1/2 (CE-026).
#![no_std]

mod errors;
mod events;
pub mod host;
mod types;

pub use errors::Error;
pub use events::*;
pub use types::*;

use host::{from_host, to_host, HostBackend};
use sik_ce_crypto::context::{context_hash, log_next, AttestOp, AttestationContext};
use sik_ce_crypto::encoding::G1Point;
use sik_ce_crypto::params::GEN_G;
use sik_ce_crypto::sigma::{
    check_point, verify_auditor_key_pok, verify_key_pok, verify_transfer_validity,
    AuditorKeyPokStatement, KeyPokStatement, TransferContext, TransferValidityStatement,
    KEY_POK_LEN, TRANSFER_PROOF_LEN, TRANSFER_PROOF_LEN_AUDITED,
};
use sik_ce_crypto::types::{
    TransferCiphertexts, TRANSFER_CT_LEN_NO_AUDITOR, TRANSFER_CT_LEN_WITH_AUDITOR,
};
use sik_ce_crypto::CryptoError;
use soroban_sdk::crypto::bn254::{Bn254Fr, Bn254G1Affine};
use soroban_sdk::xdr::{FromXdr, ToXdr};
use soroban_sdk::{
    contract, contractimpl, panic_with_error, token, vec, Address, Bytes, BytesN, Env, IntoVal,
    String, Vec, U256,
};

/// Interface version (SPEC.md section 11).
pub const INTERFACE_VERSION: u32 = 2;
/// Minimum delay for oversight-key activation (SPEC.md 5.1), about one day at 5 s.
pub const MIN_KEY_ACTIVATION_DELAY: u32 = 17_280;
const LIMB_WEIGHTS: [u64; 4] = [1, 1 << 16, 1 << 32, 1 << 48];
const AMOUNT_BOUND: i128 = 1i128 << 64;
const MAX_ADDR_XDR: usize = 128;

/// The wrapper contract.
#[contract]
pub struct ConfidentialWrapper;

// ---------------------------------------------------------------- helpers

fn fail(env: &Env, e: Error) -> ! {
    panic_with_error!(env, e)
}

fn map_crypto(e: CryptoError) -> Error {
    match e {
        CryptoError::NonCanonicalScalar => Error::NonCanonicalScalar,
        CryptoError::NonCanonicalFieldElement | CryptoError::BadPointFlags => {
            Error::NonCanonicalPoint
        }
        CryptoError::BadLength => Error::BadEncoding,
        // Identity is never a valid user-supplied point (rule T7).
        CryptoError::PointNotOnCurve | CryptoError::IdentityNotAllowed => Error::PointNotOnCurve,
        CryptoError::FeatureUnsupported => Error::FeatureDisabled,
        _ => Error::ProofInvalid,
    }
}

fn ok<T>(env: &Env, r: Result<T, CryptoError>) -> T {
    match r {
        Ok(v) => v,
        Err(e) => fail(env, map_crypto(e)),
    }
}

fn bump_instance(env: &Env) {
    let max = env.storage().max_ttl();
    env.storage().instance().extend_ttl(max / 2, max);
}

fn config(env: &Env) -> InitParams {
    match env.storage().instance().get(&DataKey::Config) {
        Some(c) => c,
        None => fail(env, Error::NotInitialized),
    }
}

fn require_not_paused(env: &Env) {
    if env
        .storage()
        .instance()
        .get(&DataKey::Paused)
        .unwrap_or(false)
    {
        fail(env, Error::Paused);
    }
}

fn issuer_key_info(env: &Env) -> IssuerKeyInfo {
    match env.storage().instance().get(&DataKey::IssuerKey) {
        Some(k) => k,
        None => fail(env, Error::NotInitialized),
    }
}

fn load_account(env: &Env, a: &Address) -> AccountState {
    match env.storage().persistent().get(&DataKey::Account(a.clone())) {
        Some(s) => s,
        None => fail(env, Error::AccountNotRegistered),
    }
}

fn save_account(env: &Env, a: &Address, s: &AccountState) {
    let key = DataKey::Account(a.clone());
    env.storage().persistent().set(&key, s);
    bump_persistent(env, &key);
}

fn bump_persistent(env: &Env, key: &DataKey) {
    let max = env.storage().max_ttl();
    env.storage().persistent().extend_ttl(key, max / 2, max);
}

/// The record of a registered auditor, or `AuditorNotRegistered`.
fn load_auditor(env: &Env, a: &Address) -> AuditorInfo {
    match env.storage().persistent().get(&DataKey::Auditor(a.clone())) {
        Some(i) => i,
        None => fail(env, Error::AuditorNotRegistered),
    }
}

/// The auditor key for a payment from `from` that names `a`: registered and granted by `from`
/// (SPEC.md 14.3), always from this contract's own state.
fn granted_auditor_key(env: &Env, from: &Address, a: &Address) -> G1Point {
    let info = load_auditor(env, a);
    let grant = DataKey::AuditorGrant(from.clone(), a.clone());
    if !env.storage().persistent().has(&grant) {
        fail(env, Error::AuditorNotGranted);
    }
    bump_persistent(env, &DataKey::Auditor(a.clone()));
    bump_persistent(env, &grant);
    ok(env, G1Point::from_be_bytes_wellformed(&info.key.to_array()))
}

fn total_wrapped_get(env: &Env) -> i128 {
    env.storage()
        .instance()
        .get(&DataKey::TotalWrapped)
        .unwrap_or(0)
}

/// `XDR(ScVal::Address)` bytes of an address in a fixed buffer (SPEC.md section 7).
fn addr_xdr(env: &Env, a: &Address) -> ([u8; MAX_ADDR_XDR], usize) {
    let b = a.clone().to_xdr(env);
    let n = b.len() as usize;
    if n > MAX_ADDR_XDR {
        fail(env, Error::BadEncoding);
    }
    let mut buf = [0u8; MAX_ADDR_XDR];
    b.copy_into_slice(&mut buf[..n]);
    (buf, n)
}

fn sha256_bytes(env: &Env, b: &Bytes) -> [u8; 32] {
    env.crypto().sha256(b).to_array()
}

#[allow(clippy::too_many_arguments)]
fn compute_context(
    env: &Env,
    op: AttestOp,
    from: &Address,
    to: Option<&Address>,
    from_version: u32,
    issuer_epoch: u32,
    valid_until: u32,
    ct_hash: &[u8; 32],
    amount: i128,
    auditor: Option<&Address>,
) -> [u8; 32] {
    let (cbuf, cn) = addr_xdr(env, &env.current_contract_address());
    let (fbuf, fnn) = addr_xdr(env, from);
    let (tbuf, tn) = match to {
        Some(t) => addr_xdr(env, t),
        None => ([0u8; MAX_ADDR_XDR], 0),
    };
    let (abuf, an) = match auditor {
        Some(a) => addr_xdr(env, a),
        None => ([0u8; MAX_ADDR_XDR], 0),
    };
    let network = env.ledger().network_id().to_array();
    let ctx = AttestationContext {
        contract: &cbuf[..cn],
        network_id: &network,
        op,
        from: &fbuf[..fnn],
        to: &tbuf[..tn],
        operator: &[],
        from_version,
        issuer_epoch,
        auditor_epoch: auditor_epoch(auditor),
        range_mode: 0,
        valid_until,
        ct_hash,
        amount,
        auditor: &abuf[..an],
    };
    ok(env, context_hash(&HostBackend::new(env), &ctx))
}

/// The auditor epoch of a payment: 1 if it names an auditor, else 0 (SPEC.md 14.3).
fn auditor_epoch(auditor: Option<&Address>) -> u32 {
    auditor.is_some() as u32
}

/// Issuer co-signature: `issuer.require_auth_for_args([context_hash])` (SPEC.md 7).
fn require_issuer(env: &Env, issuer: &Address, ctx: &[u8; 32]) {
    let h = BytesN::from_array(env, ctx);
    issuer.require_auth_for_args(vec![env, h.into_val(env)]);
}

fn point_at(env: &Env, b: &Bytes, off: u32) -> Bn254G1Affine {
    let mut a = [0u8; 64];
    b.slice(off..off + 64).copy_into_slice(&mut a);
    Bn254G1Affine::from_array(env, &a)
}

fn fr_u64(env: &Env, v: u64) -> Bn254Fr {
    Bn254Fr::from_u256(U256::from_u128(env, v as u128))
}

fn fr_neg_u64(env: &Env, v: u64) -> Bn254Fr {
    let bn = env.crypto().bn254();
    bn.fr_sub(&fr_u64(env, 0), &fr_u64(env, v))
}

fn zero_ct(env: &Env, n: u32) -> Bytes {
    let mut b = Bytes::new(env);
    for _ in 0..n {
        b.push_back(0);
    }
    b
}

fn check_hint(env: &Env, h: &Bytes) {
    // CE-006: the AEAD hint scheme is not in this build; it is stored unverified, 0 or 36 B.
    if !(h.is_empty() || h.len() == HINT_LEN) {
        fail(env, Error::BadEncoding);
    }
}

fn check_amount(env: &Env, amount: i128) {
    if !(1..AMOUNT_BOUND).contains(&amount) {
        fail(env, Error::AmountInvalid);
    }
}

/// Strict XDR decode: undecodable or non-canonical (re-encoding differs) payloads revert.
fn decode_strict<T>(env: &Env, data: &Bytes) -> T
where
    T: FromXdr + ToXdr + Clone,
{
    let v = match T::from_xdr(env, data) {
        Ok(v) => v,
        Err(_) => fail(env, Error::BadEncoding),
    };
    if v.clone().to_xdr(env) != *data {
        fail(env, Error::BadEncoding);
    }
    v
}

// ---------------------------------------------------------------- contract

#[contractimpl]
impl ConfidentialWrapper {
    /// One-shot configuration (SPEC.md section 5.1).
    pub fn __constructor(env: Env, params: InitParams) {
        if env.storage().instance().has(&DataKey::Config) {
            fail(&env, Error::AlreadyInitialized);
        }
        if params.max_pending_credits == 0 || params.max_pending_credits > 65_535 {
            fail(&env, Error::AmountInvalid);
        }
        if params.max_total_wrapped <= 0 || params.max_total_wrapped >= AMOUNT_BOUND {
            fail(&env, Error::AmountInvalid);
        }
        if params.key_activation_delay_ledgers < MIN_KEY_ACTIVATION_DELAY {
            fail(&env, Error::ActivationTooSoon);
        }
        if params.unwrap_window_ledgers > 0 && params.max_unwrap_per_window <= 0 {
            fail(&env, Error::AmountInvalid);
        }
        // Not in this build (CE-026): clawback and the delayed large-unwrap path.
        if params.clawback_enabled || params.large_unwrap_threshold != 0 {
            fail(&env, Error::FeatureDisabled);
        }
        let ik = ok(
            &env,
            G1Point::from_be_bytes_wellformed(&params.issuer_key.to_array()),
        );
        ok(&env, check_point(&HostBackend::new(&env), &ik));
        let t = token::TokenClient::new(&env, &params.underlying);
        let meta = TokenMeta {
            name: t.name(),
            symbol: t.symbol(),
            decimals: t.decimals(),
        };
        let st = env.storage().instance();
        st.set(
            &DataKey::IssuerKey,
            &IssuerKeyInfo {
                epoch: 1,
                key: params.issuer_key.clone(),
            },
        );
        st.set(&DataKey::Meta, &meta);
        st.set(&DataKey::Paused, &false);
        st.set(&DataKey::TotalWrapped, &0i128);
        st.set(&DataKey::LogHead, &BytesN::from_array(&env, &[0u8; 32]));
        st.set(&DataKey::Config, &params);
        bump_instance(&env);
    }

    // ---- metadata (SEP-41 read-only subset; there is intentionally no `balance`/`transfer`) ----

    /// Interface version.
    pub fn version(_env: Env) -> u32 {
        INTERFACE_VERSION
    }
    /// Token name, copied from the underlying token.
    pub fn name(env: Env) -> String {
        Self::meta(&env).name
    }
    /// Token symbol.
    pub fn symbol(env: Env) -> String {
        Self::meta(&env).symbol
    }
    /// Decimals (equal to the underlying token's).
    pub fn decimals(env: Env) -> u32 {
        Self::meta(&env).decimals
    }
    /// The wrapped public token.
    pub fn underlying(env: Env) -> Address {
        config(&env).underlying
    }
    /// Public pool backing: total wrapped in minus total unwrapped out (SPEC.md section 6).
    pub fn total_wrapped(env: Env) -> i128 {
        config(&env);
        total_wrapped_get(&env)
    }
    /// Active range mode. Always 0 (issuer-attested) in this build.
    pub fn range_mode(env: Env) -> u32 {
        config(&env);
        0
    }

    // ---- key registry ----

    /// Register the holder's encryption key with a Schnorr proof of knowledge (single use),
    /// co-signed by the issuer (op REGISTER, SPEC.md 5.2).
    pub fn register_key(env: Env, account: Address, key: BytesN<64>, pok: Bytes) {
        let cfg = config(&env);
        require_not_paused(&env);
        if env
            .storage()
            .persistent()
            .has(&DataKey::Account(account.clone()))
        {
            fail(&env, Error::AlreadyRegistered);
        }
        if pok.len() as usize != KEY_POK_LEN {
            fail(&env, Error::BadEncoding);
        }
        let kp = ok(&env, G1Point::from_be_bytes_wellformed(&key.to_array()));
        account.require_auth();
        let ik = issuer_key_info(&env);
        let ct_hash = sha256_bytes(&env, &key.clone().into());
        let ctx = compute_context(
            &env,
            AttestOp::Register,
            &account,
            None,
            0,
            ik.epoch,
            0,
            &ct_hash,
            0,
            None,
        );
        require_issuer(&env, &cfg.issuer, &ctx);
        let mut pk = [0u8; KEY_POK_LEN];
        pok.copy_into_slice(&mut pk);
        ok(
            &env,
            verify_key_pok(
                &HostBackend::new(&env),
                &KeyPokStatement {
                    context_hash: &ctx,
                    key: &kp,
                },
                &pk,
            ),
        );
        let st = AccountState {
            key: key.clone(),
            available: zero_ct(&env, TWISTED_CT_LEN),
            pending: zero_ct(&env, PENDING_LEN),
            pending_public: 0,
            pending_credits: 0,
            version: 0,
            balance_hint: Bytes::new(&env),
            frozen: false,
        };
        save_account(&env, &account, &st);
        bump_instance(&env);
        KeyRegistered { account, key }.publish(&env);
    }
    /// Key rotation is not in this build (CE-020): reverts `FeatureDisabled`.
    pub fn rotate_key(env: Env, _account: Address, _new_key: BytesN<64>, _data: Bytes) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Registered key, if any.
    pub fn get_key(env: Env, account: Address) -> Option<BytesN<64>> {
        env.storage()
            .persistent()
            .get::<_, AccountState>(&DataKey::Account(account))
            .map(|s| s.key)
    }
    /// Full public account state (reverts `AccountNotRegistered`).
    pub fn account_state(env: Env, account: Address) -> AccountState {
        load_account(&env, &account)
    }

    // ---- value movement ----

    /// Pull `amount` of the underlying token from `from` and credit `to`'s pending balance with
    /// a public amount (SPEC.md 5.4). No issuer co-signature: the issuer's veto is registration
    /// and freeze.
    pub fn wrap(env: Env, from: Address, to: Address, amount: i128) {
        let cfg = config(&env);
        require_not_paused(&env);
        check_amount(&env, amount);
        let mut st = load_account(&env, &to);
        if st.frozen {
            fail(&env, Error::AccountFrozen);
        }
        let total = total_wrapped_get(&env);
        if total + amount > cfg.max_total_wrapped {
            fail(&env, Error::PoolCapExceeded);
        }
        from.require_auth();
        let this = env.current_contract_address();
        let t = token::TokenClient::new(&env, &cfg.underlying);
        let before = t.balance(&this);
        t.transfer(&from, &this, &amount);
        if t.balance(&this) - before != amount {
            fail(&env, Error::AmountInvalid);
        }
        st.pending_public = match st.pending_public.checked_add(amount as u64) {
            Some(v) => v,
            None => fail(&env, Error::AmountInvalid),
        };
        save_account(&env, &to, &st);
        env.storage()
            .instance()
            .set(&DataKey::TotalWrapped, &(total + amount));
        bump_instance(&env);
        Wrapped { from, to, amount }.publish(&env);
    }

    /// Debit `from`'s available balance by a public `amount` and pay `to` in the underlying
    /// token, co-signed by the issuer (op UNWRAP, SPEC.md 5.5). Nothing on-chain proves
    /// `available >= amount` in stage 1: the issuer attests it.
    pub fn unwrap(env: Env, from: Address, to: Address, amount: i128, data: Bytes) {
        let cfg = config(&env);
        require_not_paused(&env);
        check_amount(&env, amount);
        let p: UnwrapPayload = decode_strict(&env, &data);
        if p.valid_until_ledger < env.ledger().sequence() {
            fail(&env, Error::DeadlineExpired);
        }
        let mut st = load_account(&env, &from);
        if st.frozen {
            fail(&env, Error::AccountFrozen);
        }
        if p.from_version != st.version {
            fail(&env, Error::StaleVersion);
        }
        if !p.range_proof.is_empty() {
            fail(&env, Error::RangeModeViolation);
        }
        check_hint(&env, &p.new_hint);
        let total = total_wrapped_get(&env);
        if amount > total {
            fail(&env, Error::InsufficientPool);
        }
        Self::charge_velocity(&env, &cfg, amount);
        from.require_auth();
        let ik = issuer_key_info(&env);
        let empty = sha256_bytes(&env, &Bytes::new(&env));
        let ctx = compute_context(
            &env,
            AttestOp::Unwrap,
            &from,
            Some(&to),
            p.from_version,
            ik.epoch,
            p.valid_until_ledger,
            &empty,
            amount,
            None,
        );
        require_issuer(&env, &cfg.issuer, &ctx);

        // available.C := available.C - amount*G ; D unchanged.
        let bn = env.crypto().bn254();
        let c = point_at(&env, &st.available, 0);
        let g = to_host(&env, &GEN_G);
        let c2 = bn.g1_add(&c, &bn.g1_mul(&g, &fr_neg_u64(&env, amount as u64)));
        let mut avail = Bytes::from_array(&env, &from_host(&c2).to_be_bytes());
        avail.append(&st.available.slice(64..128));
        st.available = avail;
        st.version += 1;
        st.balance_hint = p.new_hint;
        save_account(&env, &from, &st);
        env.storage()
            .instance()
            .set(&DataKey::TotalWrapped, &(total - amount));
        let this = env.current_contract_address();
        token::TokenClient::new(&env, &cfg.underlying).transfer(&this, &to, &amount);
        bump_instance(&env);
        Unwrapped { from, to, amount }.publish(&env);
    }

    /// Delayed unwraps are not in this build (CE-026): reverts `FeatureDisabled`.
    pub fn request_unwrap(
        env: Env,
        _from: Address,
        _to: Address,
        _amount: i128,
        _data: Bytes,
    ) -> u32 {
        fail(&env, Error::FeatureDisabled)
    }
    /// Not in this build (CE-026): reverts `FeatureDisabled`.
    pub fn execute_unwrap(env: Env, _request_id: u32) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Not in this build (CE-026): reverts `FeatureDisabled`.
    pub fn cancel_unwrap(env: Env, _request_id: u32) {
        fail(&env, Error::FeatureDisabled)
    }

    /// Fold pending into available (SPEC.md 5.6). Allowed while paused or frozen. No proof, no
    /// issuer authorisation: a public homomorphic sum of ciphertexts already checked at receipt.
    pub fn merge(env: Env, account: Address, new_hint: Bytes) {
        config(&env);
        check_hint(&env, &new_hint);
        let mut st = load_account(&env, &account);
        account.require_auth();
        let bn = env.crypto().bn254();
        let mut pc = Vec::new(&env);
        let mut pd = Vec::new(&env);
        let mut sc = Vec::new(&env);
        let mut sd = Vec::new(&env);
        pc.push_back(point_at(&env, &st.available, 0));
        sc.push_back(fr_u64(&env, 1));
        pd.push_back(point_at(&env, &st.available, 64));
        sd.push_back(fr_u64(&env, 1));
        pc.push_back(to_host(&env, &GEN_G));
        sc.push_back(fr_u64(&env, st.pending_public));
        for (i, w) in LIMB_WEIGHTS.iter().enumerate() {
            let off = 128 * i as u32;
            pc.push_back(point_at(&env, &st.pending, off));
            sc.push_back(fr_u64(&env, *w));
            pd.push_back(point_at(&env, &st.pending, off + 64));
            sd.push_back(fr_u64(&env, *w));
        }
        let c = bn.g1_msm(pc, sc);
        let d = bn.g1_msm(pd, sd);
        let mut avail = Bytes::from_array(&env, &c.to_array());
        avail.append(&Bytes::from_array(&env, &d.to_array()));
        st.available = avail;
        st.pending = zero_ct(&env, PENDING_LEN);
        st.pending_public = 0;
        st.pending_credits = 0;
        st.version += 1;
        st.balance_hint = new_hint;
        save_account(&env, &account, &st);
        bump_instance(&env);
        Merged {
            account,
            version: st.version,
        }
        .publish(&env);
    }

    /// Confidential transfer (SPEC.md 5.7). `data` is an XDR `TransferPayload`. Order: cheap
    /// checks, then sender and issuer authorisation, then the sigma proof, then state.
    pub fn confidential_transfer(env: Env, from: Address, to: Address, data: Bytes) {
        let cfg = config(&env);
        require_not_paused(&env);
        if from == to {
            fail(&env, Error::SelfTransfer);
        }
        let p: TransferPayload = decode_strict(&env, &data);
        // The named auditor, its epoch and both lengths must agree (SPEC.md 14.3).
        let (ct_len, proof_len) = match p.auditor {
            Some(_) => (TRANSFER_CT_LEN_WITH_AUDITOR, TRANSFER_PROOF_LEN_AUDITED),
            None => (TRANSFER_CT_LEN_NO_AUDITOR, TRANSFER_PROOF_LEN),
        };
        if p.ciphertexts.len() as usize != ct_len
            || p.proof.len() as usize != proof_len
            || p.auditor_epoch != auditor_epoch(p.auditor.as_ref())
        {
            fail(&env, Error::BadEncoding);
        }
        if p.valid_until_ledger < env.ledger().sequence() {
            fail(&env, Error::DeadlineExpired);
        }
        let mut sender = load_account(&env, &from);
        let mut receiver = load_account(&env, &to);
        if sender.frozen || receiver.frozen {
            fail(&env, Error::AccountFrozen);
        }
        if p.from_version != sender.version {
            fail(&env, Error::StaleVersion);
        }
        let ik = issuer_key_info(&env);
        if p.issuer_epoch != ik.epoch {
            fail(&env, Error::IssuerEpochMismatch);
        }
        if !p.range_proof.is_empty() {
            fail(&env, Error::RangeModeViolation);
        }
        check_hint(&env, &p.new_sender_hint);
        if receiver.pending_credits >= cfg.max_pending_credits {
            fail(&env, Error::PendingFull);
        }
        let ak = p
            .auditor
            .as_ref()
            .map(|a| granted_auditor_key(&env, &from, a));

        from.require_auth();
        let ct_hash = sha256_bytes(&env, &p.ciphertexts);
        let ctx = compute_context(
            &env,
            AttestOp::Transfer,
            &from,
            Some(&to),
            p.from_version,
            ik.epoch,
            p.valid_until_ledger,
            &ct_hash,
            0,
            p.auditor.as_ref(),
        );
        require_issuer(&env, &cfg.issuer, &ctx);

        // Parse and verify (the expensive step).
        let mut ctw = [0u8; TRANSFER_CT_LEN_WITH_AUDITOR];
        p.ciphertexts.copy_into_slice(&mut ctw[..ct_len]);
        let bundle = ok(&env, TransferCiphertexts::from_wire(&ctw[..ct_len]));
        let mut prw = [0u8; TRANSFER_PROOF_LEN_AUDITED];
        p.proof.copy_into_slice(&mut prw[..proof_len]);
        let sk = ok(
            &env,
            G1Point::from_be_bytes_wellformed(&sender.key.to_array()),
        );
        let rk = ok(
            &env,
            G1Point::from_be_bytes_wellformed(&receiver.key.to_array()),
        );
        let ikp = ok(&env, G1Point::from_be_bytes_wellformed(&ik.key.to_array()));
        ok(
            &env,
            verify_transfer_validity(
                &HostBackend::new(&env),
                &TransferValidityStatement {
                    context: TransferContext {
                        context_hash: &ctx,
                        sender_key: &sk,
                        receiver_key: &rk,
                        issuer_key: &ikp,
                        auditor_key: ak.as_ref(),
                    },
                    ciphertexts: &bundle,
                },
                &prw[..proof_len],
            ),
        );

        // Effects.
        let bn = env.crypto().bn254();
        let mut pc = Vec::new(&env);
        let mut pd = Vec::new(&env);
        let mut sc = Vec::new(&env);
        pc.push_back(point_at(&env, &sender.available, 0));
        pd.push_back(point_at(&env, &sender.available, 64));
        sc.push_back(fr_u64(&env, 1));
        for (i, w) in LIMB_WEIGHTS.iter().enumerate() {
            pc.push_back(to_host(&env, &bundle.commitments[i]));
            pd.push_back(to_host(&env, &bundle.sender_handles[i]));
            sc.push_back(fr_neg_u64(&env, *w));
        }
        let c = bn.g1_msm(pc, sc.clone());
        let d = bn.g1_msm(pd, sc);
        let mut avail = Bytes::from_array(&env, &c.to_array());
        avail.append(&Bytes::from_array(&env, &d.to_array()));
        sender.available = avail;
        sender.version += 1;
        sender.balance_hint = p.new_sender_hint;

        let mut pending = Bytes::new(&env);
        for i in 0..4u32 {
            let off = 128 * i;
            let pc = bn.g1_add(
                &point_at(&env, &receiver.pending, off),
                &to_host(&env, &bundle.commitments[i as usize]),
            );
            let pd = bn.g1_add(
                &point_at(&env, &receiver.pending, off + 64),
                &to_host(&env, &bundle.receiver_handles[i as usize]),
            );
            pending.append(&Bytes::from_array(&env, &pc.to_array()));
            pending.append(&Bytes::from_array(&env, &pd.to_array()));
        }
        receiver.pending = pending;
        receiver.pending_credits += 1;
        save_account(&env, &from, &sender);
        save_account(&env, &to, &receiver);

        let head: BytesN<32> = env
            .storage()
            .instance()
            .get(&DataKey::LogHead)
            .unwrap_or(BytesN::from_array(&env, &[0u8; 32]));
        let (fbuf, fnn) = addr_xdr(&env, &from);
        let (tbuf, tn) = addr_xdr(&env, &to);
        let next = ok(
            &env,
            log_next(
                &HostBackend::new(&env),
                &head.to_array(),
                AttestOp::Transfer,
                &fbuf[..fnn],
                &tbuf[..tn],
                &ct_hash,
                p.from_version,
            ),
        );
        let next = BytesN::from_array(&env, &next);
        env.storage().instance().set(&DataKey::LogHead, &next);
        bump_instance(&env);
        ConfidentialTransfer {
            from,
            to,
            ciphertexts: p.ciphertexts,
            from_version: p.from_version,
            issuer_epoch: ik.epoch,
            auditor_epoch: p.auditor_epoch,
            log_head: next,
            auditor: p.auditor,
        }
        .publish(&env);
    }

    /// Operators are not in this build (CE-024): reverts `FeatureDisabled`.
    pub fn confidential_transfer_from(
        env: Env,
        _operator: Address,
        _from: Address,
        _to: Address,
        _data: Bytes,
    ) {
        fail(&env, Error::FeatureDisabled)
    }

    // ---- operators (CE-024, not in this build) ----

    /// Not in this build (CE-024): reverts `FeatureDisabled`.
    pub fn set_operator(env: Env, _account: Address, _operator: Address, _live_until_ledger: u32) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Not in this build (CE-024): reverts `FeatureDisabled`.
    pub fn revoke_operator(env: Env, _account: Address, _operator: Address) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Always `false`: no operator can be set in this build (CE-024).
    pub fn is_operator(_env: Env, _account: Address, _operator: Address) -> bool {
        false
    }

    // ---- payer-chosen auditor (SPEC.md section 14) ----

    /// Register the auditor's own encryption key with a Schnorr proof of knowledge, once per
    /// auditor (op AUDITOR_REGISTER, SPEC.md 14.2). Gives no access by itself, so the issuer does
    /// not co-sign.
    pub fn register_auditor(env: Env, auditor: Address, key: BytesN<64>, pok: Bytes) {
        config(&env);
        require_not_paused(&env);
        auditor.require_auth();
        let entry = DataKey::Auditor(auditor.clone());
        if env.storage().persistent().has(&entry) {
            fail(&env, Error::AuditorAlreadyRegistered);
        }
        if pok.len() as usize != KEY_POK_LEN {
            fail(&env, Error::BadEncoding);
        }
        let kp = ok(&env, G1Point::from_be_bytes_wellformed(&key.to_array()));
        let ct_hash = sha256_bytes(&env, &key.clone().into());
        let ctx = compute_context(
            &env,
            AttestOp::AuditorRegister,
            &auditor,
            None,
            0,
            0,
            0,
            &ct_hash,
            0,
            None,
        );
        let mut pk = [0u8; KEY_POK_LEN];
        pok.copy_into_slice(&mut pk);
        ok(
            &env,
            verify_auditor_key_pok(
                &HostBackend::new(&env),
                &AuditorKeyPokStatement {
                    context_hash: &ctx,
                    key: &kp,
                },
                &pk,
            ),
        );
        let info = AuditorInfo {
            key: key.clone(),
            registered_at_ledger: env.ledger().sequence(),
        };
        env.storage().persistent().set(&entry, &info);
        bump_persistent(&env, &entry);
        bump_instance(&env);
        AuditorRegistered { auditor, key }.publish(&env);
    }
    /// Allow `auditor` to be named in payments from `account`. Granting again keeps the ledger of
    /// the first grant.
    pub fn grant_auditor(env: Env, account: Address, auditor: Address) {
        config(&env);
        require_not_paused(&env);
        account.require_auth();
        if load_account(&env, &account).frozen {
            fail(&env, Error::AccountFrozen);
        }
        load_auditor(&env, &auditor);
        let entry = DataKey::AuditorGrant(account.clone(), auditor.clone());
        if !env.storage().persistent().has(&entry) {
            env.storage()
                .persistent()
                .set(&entry, &env.ledger().sequence());
        }
        bump_persistent(&env, &entry);
        bump_instance(&env);
        AuditorGranted { account, auditor }.publish(&env);
    }
    /// Withdraw a grant. Allowed while paused or frozen. Affects future payments only: the
    /// auditor can still open payments that already named it.
    pub fn revoke_auditor(env: Env, account: Address, auditor: Address) {
        config(&env);
        account.require_auth();
        let entry = DataKey::AuditorGrant(account.clone(), auditor.clone());
        if !env.storage().persistent().has(&entry) {
            fail(&env, Error::AuditorNotGranted);
        }
        env.storage().persistent().remove(&entry);
        bump_instance(&env);
        AuditorRevoked { account, auditor }.publish(&env);
    }
    /// Registered auditor record, if any.
    pub fn auditor_info(env: Env, auditor: Address) -> Option<AuditorInfo> {
        env.storage().persistent().get(&DataKey::Auditor(auditor))
    }
    /// Whether payments from `account` may currently name `auditor`.
    pub fn is_auditor_granted(env: Env, account: Address, auditor: Address) -> bool {
        env.storage()
            .persistent()
            .has(&DataKey::AuditorGrant(account, auditor))
    }

    // ---- oversight keys and modes ----

    /// Contract-wide auditor key not in this build (CE-025): reverts `FeatureDisabled`. Payers
    /// name their own auditor instead (`grant_auditor`).
    pub fn schedule_auditor_key(
        env: Env,
        _key: Option<BytesN<64>>,
        _activate_at_ledger: u32,
        _pok: Bytes,
    ) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Always `None` in this build (no contract-wide auditor key, CE-025).
    pub fn auditor_key(_env: Env) -> Option<AuditorKeyInfo> {
        None
    }
    /// Always `None` in this build (CE-025).
    pub fn pending_auditor_key(_env: Env) -> Option<AuditorKeyInfo> {
        None
    }
    /// Active issuer encryption key.
    pub fn issuer_key(env: Env) -> IssuerKeyInfo {
        issuer_key_info(&env)
    }
    /// Issuer key scheduling not in this build (CE-025): reverts `FeatureDisabled`.
    pub fn schedule_issuer_key(env: Env, _key: BytesN<64>, _activate_at_ledger: u32, _pok: Bytes) {
        fail(&env, Error::FeatureDisabled)
    }
    /// Extend the TTL of an account entry and the instance (callable by anyone).
    pub fn extend_ttl(env: Env, account: Address) {
        let key = DataKey::Account(account);
        if !env.storage().persistent().has(&key) {
            fail(&env, Error::AccountNotRegistered);
        }
        let max = env.storage().max_ttl();
        env.storage().persistent().extend_ttl(&key, max / 2, max);
        bump_instance(&env);
    }
    /// Range modes 1 and 2 are not in this build (CE-026, CE-036). Mode 0 is a no-op.
    pub fn set_range_mode(env: Env, mode: u32, _range_verifier: Option<Address>) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        if mode != 0 {
            fail(&env, Error::FeatureDisabled);
        }
    }
    /// Pause all state-changing entry points except `merge`, `revoke_auditor`, `set_frozen` and
    /// `extend_ttl` (admin).
    pub fn set_paused(env: Env, paused: bool) {
        let cfg = config(&env);
        cfg.admin.require_auth();
        env.storage().instance().set(&DataKey::Paused, &paused);
        bump_instance(&env);
    }
    /// Freeze or unfreeze an account (issuer policy; G-LEGAL).
    pub fn set_frozen(env: Env, account: Address, frozen: bool) {
        let cfg = config(&env);
        cfg.issuer.require_auth();
        let mut st = load_account(&env, &account);
        st.frozen = frozen;
        save_account(&env, &account, &st);
        bump_instance(&env);
    }
    /// Clawback is disabled in this build (CE-026, G-LEGAL): reverts `FeatureDisabled`.
    pub fn clawback(
        env: Env,
        _account: Address,
        _amount: i128,
        _destination: Address,
        _data: Bytes,
    ) {
        fail(&env, Error::FeatureDisabled)
    }

    /// Rolling hash over published ciphertext envelopes (SPEC.md 8.2).
    pub fn log_head(env: Env) -> BytesN<32> {
        config(&env);
        env.storage()
            .instance()
            .get(&DataKey::LogHead)
            .unwrap_or(BytesN::from_array(&env, &[0u8; 32]))
    }
}

impl ConfidentialWrapper {
    fn meta(env: &Env) -> TokenMeta {
        match env.storage().instance().get(&DataKey::Meta) {
            Some(m) => m,
            None => fail(env, Error::NotInitialized),
        }
    }

    fn charge_velocity(env: &Env, cfg: &InitParams, amount: i128) {
        if cfg.unwrap_window_ledgers == 0 {
            return;
        }
        let now = env.ledger().sequence();
        let mut w: UnwrapWindow = env
            .storage()
            .instance()
            .get(&DataKey::UnwrapWindow)
            .unwrap_or(UnwrapWindow {
                window_start_ledger: now,
                total: 0,
            });
        if w.window_start_ledger
            .saturating_add(cfg.unwrap_window_ledgers)
            <= now
        {
            w = UnwrapWindow {
                window_start_ledger: now,
                total: 0,
            };
        }
        if w.total + amount > cfg.max_unwrap_per_window {
            fail(env, Error::VelocityCapExceeded);
        }
        w.total += amount;
        env.storage().instance().set(&DataKey::UnwrapWindow, &w);
    }
}

#[cfg(test)]
mod test;
#[cfg(test)]
mod test_auditor;
#[cfg(test)]
mod test_auditor_payload;
