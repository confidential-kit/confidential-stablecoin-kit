// SPDX-License-Identifier: Apache-2.0
//! `ce`: JSON-in, JSON-out command line for the confidential-engine client (CE-032/CE-033
//! subset). DEMO-ONLY; unaudited; amounts are encrypted from the public, visible to the issuer,
//! not zero-knowledge.
//!
//! Usage: `ce <op> < request.json > response.json`. Every byte string is lowercase hex.
//! Secrets (`secret`, `issuer_secret`) are accepted and returned only through the pipe; this
//! program never writes a file and never logs a secret (G-SECRETS). It makes no network calls.
//!
//! Ops: `keygen`, `context-hash`, `register`, `transfer`, `verify`, `issuer-check`,
//! `holder-decrypt`, `holder-check`, `holder-pending`, `derive-h`, `auditor-register`,
//! `auditor-decrypt`. `transfer` and `issuer-check` take an optional `auditor_key`, together with
//! the auditor's address in `ctx.auditor` and `ctx.auditor_epoch` 1. `verify` takes an optional
//! `auditor_key`, and an optional `ctx` that must hash to `context_hash`.

use std::io::Read;

use serde::Deserialize;
use serde_json::{json, Value};
use sik_ce_client::bsgs::Bsgs;
use sik_ce_client::issuer::check_transfer_audited;
use sik_ce_client::keys::{AuditorKey, HolderKey, IssuerKey};
use sik_ce_client::transfer::{
    auditor_decrypt_transfer, holder_check_balance, holder_decrypt_point, holder_decrypt_transfer,
    prove_transfer, prove_transfer_audited, Side,
};
use sik_ce_client::NativeBackend;
use sik_ce_crypto::backend::HashBackend;
use sik_ce_crypto::context::{context_hash, AttestOp, AttestationContext};
use sik_ce_crypto::encoding::{G1Point, Scalar};
use sik_ce_crypto::sigma::{verify_transfer_validity, TransferContext, TransferValidityStatement};
use sik_ce_crypto::types::TransferCiphertexts;

type Res<T> = Result<T, String>;

fn unhex(s: &str) -> Res<Vec<u8>> {
    hex::decode(s.trim_start_matches("0x")).map_err(|e| format!("bad hex: {e}"))
}
fn point(s: &str) -> Res<G1Point> {
    G1Point::from_slice_wellformed(&unhex(s)?).map_err(|e| format!("bad point: {e:?}"))
}
fn scalar(s: &str) -> Res<Scalar> {
    Scalar::from_slice_canonical(&unhex(s)?).map_err(|e| format!("bad scalar: {e:?}"))
}
fn h32(s: &str) -> Res<[u8; 32]> {
    unhex(s)?
        .try_into()
        .map_err(|_| "expected 32 bytes".to_string())
}

/// Context fields shared by every op that is attested (SPEC.md section 7).
#[derive(Deserialize)]
struct Ctx {
    contract: String,
    network: String,
    from: String,
    #[serde(default)]
    to: String,
    #[serde(default)]
    operator: String,
    #[serde(default)]
    from_version: u32,
    issuer_epoch: u32,
    #[serde(default)]
    auditor_epoch: u32,
    #[serde(default)]
    range_mode: u8,
    #[serde(default)]
    valid_until: u32,
    /// i128 as a decimal string.
    #[serde(default)]
    amount: Option<String>,
    /// `XDR(ScVal::Address(auditor))`, or empty.
    #[serde(default)]
    auditor: String,
}

fn op_of(s: &str) -> Res<AttestOp> {
    Ok(match s {
        "register" => AttestOp::Register,
        "transfer" => AttestOp::Transfer,
        "unwrap" => AttestOp::Unwrap,
        "auditor-register" => AttestOp::AuditorRegister,
        _ => return Err(format!("unsupported op {s}")),
    })
}

fn ctx_hash(c: &Ctx, op: AttestOp, ct_bytes: &[u8]) -> Res<[u8; 32]> {
    let contract = unhex(&c.contract)?;
    let network = h32(&c.network)?;
    let from = unhex(&c.from)?;
    let to = unhex(&c.to)?;
    let operator = unhex(&c.operator)?;
    let auditor = unhex(&c.auditor)?;
    let ct_hash = NativeBackend
        .sha256(&[ct_bytes])
        .map_err(|e| format!("{e:?}"))?;
    let amount: i128 = match &c.amount {
        Some(a) => a.parse().map_err(|_| "bad amount".to_string())?,
        None => 0,
    };
    context_hash(
        &NativeBackend,
        &AttestationContext {
            contract: &contract,
            network_id: &network,
            op,
            from: &from,
            to: &to,
            operator: &operator,
            from_version: c.from_version,
            issuer_epoch: c.issuer_epoch,
            auditor_epoch: c.auditor_epoch,
            range_mode: c.range_mode,
            valid_until: c.valid_until,
            ct_hash: &ct_hash,
            amount,
            auditor: &auditor,
        },
    )
    .map_err(|e| format!("{e:?}"))
}

fn s<'a>(v: &'a Value, k: &str) -> Res<&'a str> {
    v.get(k)
        .and_then(Value::as_str)
        .ok_or_else(|| format!("missing string field {k}"))
}
fn u(v: &Value, k: &str) -> Res<u64> {
    match v.get(k) {
        Some(Value::String(x)) => x.parse().map_err(|_| format!("bad integer {k}")),
        Some(x) => x.as_u64().ok_or_else(|| format!("bad integer {k}")),
        None => Err(format!("missing integer field {k}")),
    }
}
fn ctx(v: &Value) -> Res<Ctx> {
    serde_json::from_value(v.get("ctx").cloned().ok_or("missing ctx")?)
        .map_err(|e| format!("bad ctx: {e}"))
}
fn cts(v: &Value) -> Res<TransferCiphertexts> {
    TransferCiphertexts::from_wire(&unhex(s(v, "ciphertexts")?)?)
        .map_err(|e| format!("bad ciphertexts: {e:?}"))
}

/// The optional `auditor_key` of a payment.
fn given_auditor_key(v: &Value) -> Res<Option<G1Point>> {
    match v.get("auditor_key") {
        Some(_) => Ok(Some(point(s(v, "auditor_key")?)?)),
        None => Ok(None),
    }
}

/// As [`given_auditor_key`], checked against the context: the key and the address come together,
/// with auditor epoch 1 (SPEC.md 14.3).
fn auditor_key(v: &Value, c: &Ctx) -> Res<Option<G1Point>> {
    let key = given_auditor_key(v)?;
    if key.is_some() == c.auditor.is_empty() {
        return Err("auditor_key and ctx.auditor must be given together".into());
    }
    if key.is_some() && c.auditor_epoch != 1 {
        return Err("ctx.auditor_epoch must be 1 when an auditor is named".into());
    }
    Ok(key)
}

fn run(op: &str, v: &Value) -> Res<Value> {
    match op {
        "keygen" => match s(v, "kind")? {
            "holder" => {
                let k = HolderKey::generate();
                Ok(json!({"secret": hex::encode(k.secret().to_be_bytes()),
                          "public": hex::encode(k.public().to_be_bytes())}))
            }
            "issuer" => {
                let k = IssuerKey::generate();
                Ok(json!({"secret": hex::encode(k.secret().to_be_bytes()),
                          "public": hex::encode(k.public().to_be_bytes())}))
            }
            "auditor" => {
                let k = AuditorKey::generate();
                Ok(json!({"secret": hex::encode(k.secret().to_be_bytes()),
                          "public": hex::encode(k.public().to_be_bytes())}))
            }
            k => Err(format!("unknown kind {k}")),
        },
        "derive-h" => {
            let (ctr, h) = sik_ce_client::params::derive_h();
            Ok(json!({"counter": ctr, "h": hex::encode(h.to_be_bytes())}))
        }
        "context-hash" => {
            let c = ctx(v)?;
            let ct = unhex(v.get("ct").and_then(Value::as_str).unwrap_or(""))?;
            let h = ctx_hash(&c, op_of(s(v, "op")?)?, &ct)?;
            Ok(json!({"context_hash": hex::encode(h)}))
        }
        "register" => {
            let k =
                HolderKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let key = k.public().to_be_bytes();
            let c = ctx(v)?;
            let h = ctx_hash(&c, AttestOp::Register, &key)?;
            let pok = k.prove_pok(&h).map_err(|e| format!("{e:?}"))?;
            Ok(
                json!({"key": hex::encode(key), "context_hash": hex::encode(h),
                      "pok": hex::encode(pok)}),
            )
        }
        "auditor-register" => {
            let k =
                AuditorKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let key = k.public().to_be_bytes();
            let c = ctx(v)?;
            let h = ctx_hash(&c, AttestOp::AuditorRegister, &key)?;
            let pok = k.prove_pok(&h).map_err(|e| format!("{e:?}"))?;
            Ok(
                json!({"key": hex::encode(key), "context_hash": hex::encode(h),
                      "pok": hex::encode(pok)}),
            )
        }
        "auditor-decrypt" => {
            let k =
                AuditorKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let t = Bsgs::new(16);
            let a = auditor_decrypt_transfer(&k, &cts(v)?, &t).map_err(|e| format!("{e:?}"))?;
            Ok(json!({"amount": a.map(|x| x.to_string())}))
        }
        "transfer" => {
            let c = ctx(v)?;
            let ak = auditor_key(v, &c)?;
            let (sk, rk, ik) = (
                point(s(v, "sender_key")?)?,
                point(s(v, "receiver_key")?)?,
                point(s(v, "issuer_key")?)?,
            );
            let amount = u(v, "amount")?;
            let f = |wire: &[u8]| {
                ctx_hash(&c, AttestOp::Transfer, wire)
                    .map_err(|_| sik_ce_crypto::CryptoError::BackendFailure)
            };
            let pt = match &ak {
                Some(ak) => prove_transfer_audited(&f, &sk, &rk, &ik, ak, amount),
                None => prove_transfer(&f, &sk, &rk, &ik, amount),
            }
            .map_err(|e| format!("{e:?}"))?;
            Ok(json!({"ciphertexts": hex::encode(&pt.ciphertexts_wire),
                      "proof": hex::encode(&pt.proof),
                      "context_hash": hex::encode(pt.context_hash)}))
        }
        "verify" => {
            let c = cts(v)?;
            let (sk, rk, ik) = (
                point(s(v, "sender_key")?)?,
                point(s(v, "receiver_key")?)?,
                point(s(v, "issuer_key")?)?,
            );
            let h = h32(s(v, "context_hash")?)?;
            let ak = if v.get("ctx").is_some() {
                let x = ctx(v)?;
                if ctx_hash(&x, AttestOp::Transfer, &unhex(s(v, "ciphertexts")?)?)? != h {
                    return Err("context_hash is not the hash of ctx and ciphertexts".into());
                }
                auditor_key(v, &x)?
            } else {
                given_auditor_key(v)?
            };
            let st = TransferValidityStatement {
                context: TransferContext {
                    context_hash: &h,
                    sender_key: &sk,
                    receiver_key: &rk,
                    issuer_key: &ik,
                    auditor_key: ak.as_ref(),
                },
                ciphertexts: &c,
            };
            let r = verify_transfer_validity(&NativeBackend, &st, &unhex(s(v, "proof")?)?);
            Ok(json!({"ok": r.is_ok(), "error": r.err().map(|e| format!("{e:?}"))}))
        }
        "issuer-check" => {
            let ik = IssuerKey::from_secret(&scalar(s(v, "issuer_secret")?)?)
                .map_err(|e| format!("{e:?}"))?;
            let c = ctx(v)?;
            let ak = auditor_key(v, &c)?;
            let wire = unhex(s(v, "ciphertexts")?)?;
            // The issuer recomputes the hash it will sign from the bytes it was shown.
            let h = ctx_hash(&c, AttestOp::Transfer, &wire)?;
            let bundle = cts(v)?;
            let t = Bsgs::new(16);
            let d = check_transfer_audited(
                &ik,
                &h,
                &point(s(v, "sender_key")?)?,
                &point(s(v, "receiver_key")?)?,
                &bundle,
                &unhex(s(v, "proof")?)?,
                u(v, "sender_shadow_balance")?,
                &t,
                ak.as_ref(),
            )
            .map_err(|e| format!("{e:?}"))?;
            Ok(json!({
                "context_hash": hex::encode(h),
                "auditor": (!c.auditor.is_empty()).then_some(&c.auditor),
                "auditor_key": v.get("auditor_key"),
                "proof_ok": d.proof_ok,
                "limbs": d.limbs.to_vec(),
                "limbs_in_range": d.limbs_in_range,
                "amount": d.amount.map(|a| a.to_string()),
                "sender_shadow_balance": d.sender_shadow_balance.to_string(),
                "sufficient": d.sufficient,
                "approve": d.approve,
                "reasons": d.reasons,
            }))
        }
        "holder-decrypt" => {
            let k =
                HolderKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let side = match s(v, "side")? {
                "sender" => Side::Sender,
                "receiver" => Side::Receiver,
                x => return Err(format!("bad side {x}")),
            };
            let t = Bsgs::new(16);
            let a =
                holder_decrypt_transfer(&k, &cts(v)?, side, &t).map_err(|e| format!("{e:?}"))?;
            Ok(json!({"amount": a.map(|x| x.to_string())}))
        }
        "holder-check" => {
            let k =
                HolderKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let av = unhex(s(v, "available")?)?;
            if av.len() != 128 {
                return Err("available must be 128 bytes".into());
            }
            let c = G1Point::from_slice_wellformed(&av[..64]).map_err(|e| format!("{e:?}"))?;
            let d = G1Point::from_slice_wellformed(&av[64..]).map_err(|e| format!("{e:?}"))?;
            let ok =
                holder_check_balance(&k, &c, &d, u(v, "balance")?).map_err(|e| format!("{e:?}"))?;
            Ok(json!({"ok": ok}))
        }
        "holder-pending" => {
            let k =
                HolderKey::from_secret(&scalar(s(v, "secret")?)?).map_err(|e| format!("{e:?}"))?;
            let p = unhex(s(v, "pending")?)?;
            if p.len() != 512 {
                return Err("pending must be 512 bytes".into());
            }
            let t = Bsgs::new(24);
            let mut limbs = Vec::new();
            for i in 0..4 {
                let c = G1Point::from_slice_wellformed(&p[128 * i..128 * i + 64])
                    .map_err(|e| format!("{e:?}"))?;
                let d = G1Point::from_slice_wellformed(&p[128 * i + 64..128 * i + 128])
                    .map_err(|e| format!("{e:?}"))?;
                limbs.push(
                    holder_decrypt_point(&k, &c, &d, &t)
                        .map_err(|e| format!("{e:?}"))?
                        .map(|x| x.to_string()),
                );
            }
            Ok(json!({"limbs": limbs}))
        }
        _ => Err(format!("unknown op {op}")),
    }
}

fn main() {
    let op = std::env::args().nth(1).unwrap_or_default();
    let mut input = String::new();
    let parsed = std::io::stdin()
        .read_to_string(&mut input)
        .map_err(|e| e.to_string())
        .and_then(|_| {
            if input.trim().is_empty() {
                Ok(Value::Object(Default::default()))
            } else {
                serde_json::from_str::<Value>(&input).map_err(|e| e.to_string())
            }
        });
    let out = parsed.and_then(|v| run(&op, &v));
    match out {
        Ok(v) => println!("{v}"),
        Err(e) => {
            println!("{}", json!({ "error": e }));
            std::process::exit(2);
        }
    }
}
