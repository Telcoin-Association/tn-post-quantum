//! Sign/verify micro-benchmark: BLS12-381 min-sig (blst) against post-quantum signature schemes.
//!
//! Every operation is timed one call at a time with `Instant` (wall clock) and, for the blst
//! aggregate calls that fan out to a thread pool, also with the process CPU clock.
//! Percentiles are nearest-rank. The message is 35 bytes: a 3-byte intent prefix and a
//! 32-byte digest, the shape of a consensus vote message.

use std::hint::black_box;
use std::time::Instant;

use rand::{rngs::StdRng, RngCore, SeedableRng};

struct Stats {
    median: f64,
    p95: f64,
}

fn percentile(sorted: &[f64], p: f64) -> f64 {
    let n = sorted.len();
    let rank = ((p / 100.0) * n as f64).ceil() as usize;
    sorted[rank.clamp(1, n) - 1]
}

fn summarise(mut v: Vec<f64>) -> Stats {
    v.sort_by(|a, b| a.partial_cmp(b).unwrap());
    Stats { median: percentile(&v, 50.0), p95: percentile(&v, 95.0) }
}

fn cpu_now_ns() -> f64 {
    let mut ts = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: valid pointer to a timespec owned by this frame.
    unsafe { libc::clock_gettime(libc::CLOCK_PROCESS_CPUTIME_ID, &mut ts) };
    ts.tv_sec as f64 * 1e9 + ts.tv_nsec as f64
}

/// Time `f` `iters` times after a warm-up and print one table row (microseconds).
fn measure<F: FnMut()>(scheme: &str, lib: &str, op: &str, iters: usize, with_cpu: bool, mut f: F) {
    let warm = (iters / 10).max(2);
    for _ in 0..warm {
        f();
    }
    let mut wall = Vec::with_capacity(iters);
    let mut cpu = Vec::with_capacity(iters);
    for _ in 0..iters {
        let c0 = if with_cpu { cpu_now_ns() } else { 0.0 };
        let t = Instant::now();
        f();
        let w = t.elapsed().as_nanos() as f64 / 1000.0;
        if with_cpu {
            cpu.push((cpu_now_ns() - c0) / 1000.0);
        }
        wall.push(w);
    }
    let w = summarise(wall);
    let cpu_cols = if with_cpu {
        let c = summarise(cpu);
        format!("{:.1} | {:.1}", c.median, c.p95)
    } else {
        "- | -".to_string()
    };
    println!("| {scheme} | {lib} | {op} | {iters} | {:.1} | {:.1} | {cpu_cols} |", w.median, w.p95);
}

/// A fresh 35-byte message per signing call (counter written into the digest bytes), so that
/// ML-DSA's rejection-sampling loop count varies as it would across real votes.
struct MsgStream {
    buf: [u8; 35],
    ctr: u64,
}
impl MsgStream {
    fn new(base: &[u8]) -> Self {
        let mut buf = [0u8; 35];
        buf.copy_from_slice(base);
        Self { buf, ctr: 0 }
    }
    fn next(&mut self) -> &[u8] {
        self.ctr += 1;
        self.buf[3..11].copy_from_slice(&self.ctr.to_le_bytes());
        &self.buf
    }
}

fn size_row(scheme: &str, lib: &str, pk: usize, sig: usize, sk: usize) {
    println!("| {scheme} | {lib} | {pk} | {sig} | {sk} |");
}

fn message(rng: &mut StdRng) -> [u8; 35] {
    let mut m = [0u8; 35];
    m[0] = 2; // intent scope byte; value does not affect timing
    rng.fill_bytes(&mut m[3..]);
    m
}

// ---------------------------------------------------------------- BLS (blst min-sig) --------

fn bls(rng: &mut StdRng, msg: &[u8]) {
    use blst::min_sig::{AggregateSignature, PublicKey, SecretKey, Signature};
    use blst::BLST_ERROR::BLST_SUCCESS;
    const DST: &[u8] = b"BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_";
    let (s, l) = ("BLS12-381 min-sig", "blst 0.3.16");

    let mut ikm = [0u8; 32];
    rng.fill_bytes(&mut ikm);
    measure(s, l, "keygen", 2000, false, || {
        black_box(SecretKey::key_gen(black_box(&ikm), &[]).unwrap().sk_to_pk());
    });
    let sk = SecretKey::key_gen(&ikm, &[]).unwrap();
    let pk = sk.sk_to_pk();
    measure(s, l, "sign", 2000, false, || {
        black_box(sk.sign(black_box(msg), DST, &[]));
    });
    let sig = sk.sign(msg, DST, &[]);
    // Same flags as the node: signature group check and public-key validation on.
    measure(s, l, "verify (sig+pk checks)", 2000, false, || {
        assert!(sig.verify(true, black_box(msg), DST, &[], &pk, true) == BLST_SUCCESS);
    });
    let sig_bytes = sig.to_bytes();
    measure(s, l, "decode 48-byte signature", 2000, false, || {
        black_box(Signature::from_bytes(black_box(&sig_bytes)).unwrap());
    });
    size_row(s, l, pk.to_bytes().len(), sig_bytes.len(), sk.to_bytes().len());

    let sks: Vec<SecretKey> = (0..67)
        .map(|_| {
            let mut ikm = [0u8; 32];
            rng.fill_bytes(&mut ikm);
            SecretKey::key_gen(&ikm, &[]).unwrap()
        })
        .collect();
    let pks: Vec<PublicKey> = sks.iter().map(|k| k.sk_to_pk()).collect();
    let sigs: Vec<Signature> = sks.iter().map(|k| k.sign(msg, DST, &[])).collect();
    for q in [7usize, 17, 34, 67] {
        let sig_refs: Vec<&Signature> = sigs[..q].iter().collect();
        measure(s, l, &format!("aggregate {q} signatures"), 1000, false, || {
            black_box(AggregateSignature::aggregate(black_box(&sig_refs), true).unwrap());
        });
        let agg = AggregateSignature::aggregate(&sig_refs, true).unwrap().to_signature();
        let pk_refs: Vec<&PublicKey> = pks[..q].iter().collect();
        let msgs: Vec<&[u8]> = vec![msg; q];
        assert!(agg.aggregate_verify(true, &msgs, DST, &pk_refs, true) == BLST_SUCCESS);
        let iters = if q <= 17 { 1000 } else { 500 };
        // The node's certificate check: aggregate_verify, same message repeated per signer.
        measure(s, l, &format!("aggregate_verify q={q} (node's call)"), iters, true, || {
            assert!(
                agg.aggregate_verify(true, black_box(&msgs), DST, &pk_refs, true) == BLST_SUCCESS
            );
        });
        // Contrast: same-message fast path (aggregate keys, two pairings).
        measure(s, l, &format!("fast_aggregate_verify q={q} (contrast)"), iters, true, || {
            assert!(agg.fast_aggregate_verify(true, black_box(msg), DST, &pk_refs) == BLST_SUCCESS);
        });
    }
}

// ---------------------------------------------------------------- ML-DSA, RustCrypto ---------

fn rustcrypto_mldsa<P: ml_dsa::MlDsaParams>(rng: &mut StdRng, msg: &[u8], s: &str) {
    use ml_dsa::{Keypair, Signer, SigningKey, Verifier};
    let l = "ml-dsa 0.1.2";
    let mut seed = [0u8; 32];
    rng.fill_bytes(&mut seed);
    let seed: ml_dsa::B32 = seed.into();
    measure(s, l, "keygen", 1000, false, || {
        black_box(SigningKey::<P>::from_seed(black_box(&seed)));
    });
    let sk = SigningKey::<P>::from_seed(&seed);
    let vk = sk.verifying_key();
    let mut ms = MsgStream::new(msg);
    measure(s, l, "sign (deterministic, fresh digest per call)", 2000, false, || {
        let sig: ml_dsa::Signature<P> = sk.sign(black_box(ms.next()));
        black_box(sig);
    });
    let sig: ml_dsa::Signature<P> = sk.sign(msg);
    measure(s, l, "verify", 2000, false, || {
        assert!(vk.verify(black_box(msg), &sig).is_ok());
    });
    size_row(s, l, vk.encode().len(), sig.encode().len(), 32);
}

// ---------------------------------------------------------------- ML-DSA, fips204 ------------

macro_rules! fips204_set {
    ($rng:expr, $msg:expr, $m:ident, $s:expr) => {{
        use fips204::traits::{KeyGen, SerDes, Signer, Verifier};
        use fips204::$m as m;
        let l = "fips204 0.5.0";
        let mut seed = [0u8; 32];
        $rng.fill_bytes(&mut seed);
        measure($s, l, "keygen", 1000, false, || {
            black_box(m::KG::keygen_from_seed(black_box(&seed)));
        });
        let (pk, sk) = m::KG::keygen_from_seed(&seed);
        let mut srng = StdRng::seed_from_u64(1);
        let mut ms = MsgStream::new($msg);
        measure($s, l, "sign (hedged, fresh digest per call)", 2000, false, || {
            black_box(sk.try_sign_with_rng(&mut srng, black_box(ms.next()), &[]).unwrap());
        });
        let sig = sk.try_sign_with_rng(&mut srng, $msg, &[]).unwrap();
        measure($s, l, "verify", 2000, false, || {
            assert!(pk.verify(black_box($msg), &sig, &[]));
        });
        size_row($s, l, pk.clone().into_bytes().len(), sig.len(), sk.clone().into_bytes().len());
    }};
}

// ---------------------------------------------------------------- ML-DSA, libcrux -----------

macro_rules! libcrux_set {
    ($rng:expr, $msg:expr, $m:ident, $s:expr) => {{
        use libcrux_ml_dsa::$m as m;
        let l = "libcrux-ml-dsa 0.0.12 (simd256)";
        let mut r = [0u8; 32];
        $rng.fill_bytes(&mut r);
        measure($s, l, "keygen", 1000, false, || {
            black_box(m::generate_key_pair(black_box(r)));
        });
        let kp = m::generate_key_pair(r);
        let mut sr = [0u8; 32];
        $rng.fill_bytes(&mut sr);
        let mut ms = MsgStream::new($msg);
        measure($s, l, "sign (hedged, fresh digest per call)", 2000, false, || {
            sr[0] = sr[0].wrapping_add(1);
            black_box(m::sign(&kp.signing_key, black_box(ms.next()), b"", sr).unwrap());
        });
        let sig = m::sign(&kp.signing_key, $msg, b"", sr).unwrap();
        measure($s, l, "verify", 2000, false, || {
            assert!(m::verify(&kp.verification_key, black_box($msg), b"", &sig).is_ok());
        });
        size_row(
            $s,
            l,
            kp.verification_key.as_slice().len(),
            sig.as_slice().len(),
            kp.signing_key.as_slice().len(),
        );
    }};
}

// ---------------------------------------------------------------- ML-DSA, aws-lc-rs ---------

fn awslc_mldsa(
    msg: &[u8],
    s: &str,
    signing: &'static aws_lc_rs::signature::PqdsaSigningAlgorithm,
    verif: &'static aws_lc_rs::signature::PqdsaVerificationAlgorithm,
) {
    use aws_lc_rs::signature::{KeyPair, ParsedPublicKey, PqdsaKeyPair};
    let l = "aws-lc-rs 1.19.0";
    measure(s, l, "keygen", 1000, false, || {
        black_box(PqdsaKeyPair::generate(signing).unwrap());
    });
    let kp = PqdsaKeyPair::generate(signing).unwrap();
    let mut sig = vec![0u8; signing.signature_len()];
    let mut ms = MsgStream::new(msg);
    measure(s, l, "sign (hedged, fresh digest per call)", 2000, false, || {
        kp.sign(black_box(ms.next()), &mut sig).unwrap();
    });
    kp.sign(msg, &mut sig).unwrap();
    let pk_bytes = kp.public_key().as_ref().to_vec();
    let parsed = ParsedPublicKey::new(verif, &pk_bytes).unwrap();
    measure(s, l, "verify (parsed key)", 2000, false, || {
        assert!(parsed.verify_sig(black_box(msg), &sig).is_ok());
    });
    size_row(s, l, pk_bytes.len(), sig.len(), 32);
}

// ---------------------------------------------------------------- Falcon / FN-DSA -----------

fn falcon(rng: &mut StdRng, msg: &[u8], logn: u32, s: &str, kg_iters: usize) {
    use fn_dsa::{
        sign_key_size, signature_size, vrfy_key_size, KeyPairGenerator, KeyPairGeneratorStandard,
        SigningKey, SigningKeyStandard, VerifyingKey, VerifyingKeyStandard, DOMAIN_NONE,
        HASH_ID_RAW,
    };
    let l = "fn-dsa 0.4.0";
    let mut kg = KeyPairGeneratorStandard::default();
    let mut sign_key = vec![0u8; sign_key_size(logn)];
    let mut vrfy_key = vec![0u8; vrfy_key_size(logn)];
    measure(s, l, "keygen", kg_iters, false, || {
        kg.keygen(logn, rng, &mut sign_key, &mut vrfy_key);
    });
    let mut sk = SigningKeyStandard::decode(&sign_key).unwrap();
    let vk = VerifyingKeyStandard::decode(&vrfy_key).unwrap();
    let mut sig = vec![0u8; signature_size(logn)];
    let mut srng = StdRng::seed_from_u64(2);
    let mut ms = MsgStream::new(msg);
    measure(s, l, "sign (fresh digest per call)", 2000, false, || {
        sk.sign(&mut srng, &DOMAIN_NONE, &HASH_ID_RAW, black_box(ms.next()), &mut sig);
    });
    sk.sign(&mut srng, &DOMAIN_NONE, &HASH_ID_RAW, msg, &mut sig);
    measure(s, l, "verify", 2000, false, || {
        assert!(vk.verify(&sig, &DOMAIN_NONE, &HASH_ID_RAW, black_box(msg)));
    });
    size_row(s, l, vrfy_key.len(), sig.len(), sign_key.len());
}

// ---------------------------------------------------------------- SLH-DSA, fips205 ----------

macro_rules! fips205_set {
    ($rng:expr, $msg:expr, $m:ident, $s:expr, $kg:expr, $sg:expr, $vf:expr) => {{
        use fips205::traits::{SerDes, Signer, Verifier};
        use fips205::$m as m;
        let l = "fips205 0.5.0";
        measure($s, l, "keygen", $kg, false, || {
            black_box(m::try_keygen_with_rng($rng).unwrap());
        });
        let (pk, sk) = m::try_keygen_with_rng($rng).unwrap();
        let mut srng = StdRng::seed_from_u64(3);
        measure($s, l, "sign (hedged)", $sg, false, || {
            black_box(sk.try_sign_with_rng(&mut srng, black_box($msg), &[], true).unwrap());
        });
        let sig = sk.try_sign_with_rng(&mut srng, $msg, &[], true).unwrap();
        measure($s, l, "verify", $vf, false, || {
            assert!(pk.verify(black_box($msg), &sig, &[]));
        });
        size_row($s, l, pk.clone().into_bytes().len(), sig.len(), sk.clone().into_bytes().len());
    }};
}

fn main() {
    let only: Vec<String> = std::env::args().skip(1).collect();
    let want = |k: &str| only.is_empty() || only.iter().any(|a| a == k);
    let mut rng = StdRng::seed_from_u64(0x7a3);
    let msg = message(&mut rng);
    println!("message length: {} bytes", msg.len());
    println!();
    println!("Timing rows: | scheme | library | op | iters | wall median us | wall p95 us | cpu median us | cpu p95 us |");
    println!("Size rows:   | scheme | library | public key B | signature B | secret key B (as stored by the library) |");
    println!();

    if want("bls") {
        bls(&mut rng, &msg);
    }
    if want("mldsa") {
        rustcrypto_mldsa::<ml_dsa::MlDsa44>(&mut rng, &msg, "ML-DSA-44");
        rustcrypto_mldsa::<ml_dsa::MlDsa65>(&mut rng, &msg, "ML-DSA-65");
        rustcrypto_mldsa::<ml_dsa::MlDsa87>(&mut rng, &msg, "ML-DSA-87");
        fips204_set!(&mut rng, &msg, ml_dsa_44, "ML-DSA-44");
        fips204_set!(&mut rng, &msg, ml_dsa_65, "ML-DSA-65");
        fips204_set!(&mut rng, &msg, ml_dsa_87, "ML-DSA-87");
        libcrux_set!(&mut rng, &msg, ml_dsa_44, "ML-DSA-44");
        libcrux_set!(&mut rng, &msg, ml_dsa_65, "ML-DSA-65");
        libcrux_set!(&mut rng, &msg, ml_dsa_87, "ML-DSA-87");
        use aws_lc_rs::signature as a;
        awslc_mldsa(&msg, "ML-DSA-44", &a::ML_DSA_44_SIGNING, &a::ML_DSA_44);
        awslc_mldsa(&msg, "ML-DSA-65", &a::ML_DSA_65_SIGNING, &a::ML_DSA_65);
        awslc_mldsa(&msg, "ML-DSA-87", &a::ML_DSA_87_SIGNING, &a::ML_DSA_87);
    }
    if want("falcon") {
        falcon(&mut rng, &msg, fn_dsa::FN_DSA_LOGN_512, "Falcon-512", 200);
        falcon(&mut rng, &msg, fn_dsa::FN_DSA_LOGN_1024, "Falcon-1024", 50);
    }
    if want("slh") {
        fips205_set!(&mut rng, &msg, slh_dsa_sha2_128s, "SLH-DSA-SHA2-128s", 20, 20, 500);
        fips205_set!(&mut rng, &msg, slh_dsa_shake_128s, "SLH-DSA-SHAKE-128s", 20, 20, 500);
        fips205_set!(&mut rng, &msg, slh_dsa_sha2_128f, "SLH-DSA-SHA2-128f", 200, 100, 500);
        fips205_set!(&mut rng, &msg, slh_dsa_shake_128f, "SLH-DSA-SHAKE-128f", 200, 100, 500);
    }
}
