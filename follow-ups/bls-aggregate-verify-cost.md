Internal. Not for publication.

# Certificate checks use `aggregate_verify` over one repeated message, whose cost grows with the quorum

Status: observation, read in the code at v1.0.0; cost figures come from the research's own benchmark, not rerun for this note; the equivalence argument below is inferred.

## Summary

The node checks each certificate's aggregate BLS signature with `blst`'s `aggregate_verify`, passing the same message once per signer, which does one hash-to-curve and one pairing step per signer.
`blst` also offers `fast_aggregate_verify`, which adds the signers' public keys first and does one check; the research measured it flat at about 0.85 ms against 2.2 ms (7 signers) to 17 ms (67 signers) for the current call.
Because every signer signs the same message under the same domain tag, the two calls should accept exactly the same certificates, so the switch looks possible without changing what validators sign; the catch is that the standard draft names fast aggregate verification only in a different ciphersuite, and `fast_aggregate_verify` does not validate each key itself.
This is a possible speed-up at large committees, not a defect.

## Evidence

All `TN` paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.
`blst` 0.3.16 is the version the research reports in the release lock file; its source was read from the local cargo registry.

| Where | What it shows | How we know |
|---|---|---|
| `crates/types/src/crypto/bls_signature.rs:269-286` | `ValidatorAggregateSignature::verify_secure` encodes the message once, pushes it once per public key, and calls `aggregate_verify(true, &messages, DST_G1, &pk_s, true)`. | read |
| `crates/types/src/primary/certificate.rs:225-250`, `:268-290` | A certificate is checked for quorum weight, then its aggregate signature is verified once and the result cached as `VerifiedDirectly`; a `VerifiedIndirectly` state also exists. | read |
| `crates/types/src/crypto/bls_keypair.rs:27` | `DST_G1` is `BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_`, the basic-scheme tag. | read |
| `blst` 0.3.16, `src/lib.rs:1194-1268` | `aggregate_verify` runs one pairing-accumulate step per (key, message) pair across a thread pool, validates each key when asked, and does not check that messages differ ("TODO - check msg uniqueness?"). | read |
| `blst` 0.3.16, `src/lib.rs:1273-1293` | `fast_aggregate_verify` takes any domain tag, sums the keys without validating them ("pks are assumed to be verified for proof of possession, which implies that they are already group-checked"), then runs one single-key check. | read |
| `research/validator-signatures.md`, E.2.1 | Single-core medians on the research machine: `aggregate_verify` 2,222.9 µs at q = 7, 4,686.4 µs at q = 17, 8,933.1 µs at q = 34, 16,951.6 µs at q = 67; `fast_aggregate_verify` 815.0 to 876.3 µs over the same range. | not rerun; the research reports these as ran on 2026-12-03 |
| `research/validator-signatures.md`, E.2.4 | The IRTF BLS draft defines `FastAggregateVerify` only in its proof-of-possession scheme, with a different tag, and its basic scheme rejects aggregates with repeated messages. | not reopened; as cited by the research |

## Hypothesis

**Why the two calls should agree (inferred).**
In the minimal-signature setting a certificate check asks whether the pairing of the aggregate signature with the generator equals the product, over signers, of the pairing of the hashed message with each key.
When every signer signs the same message, that product equals the pairing of the hashed message with the sum of the keys, which is exactly what `fast_aggregate_verify` checks.
So for the same domain tag, both calls accept the same certificates, and the switch would change no signature and no wire format.
This is an algebraic argument, not a test.

**What the switch would and would not change.**

- **Cost.** Per the research's figures, certificate checking at q = 67 would fall from about 17 ms to under 1 ms of one core, and its estimate for all signature checks at n = 100 falls from about 5.3 cores to about 0.8 (both from the research, not rerun).
  At today's mainnet committee of 10 the saving is about 1.4 ms per certificate.
- **Key validation.** `aggregate_verify` with `pks_validate = true` checks every key on every call; `fast_aggregate_verify` checks none.
  The switch is safe only if committee keys are validated once when the committee is loaded, or are known to be valid because the registry's proof-of-possession check implies it; neither was traced for this note.
- **Standards conformance.** The node already aggregates over a repeated message under the basic-scheme tag, which the draft's basic scheme does not allow, and relies on registration-time proof of possession to rule out rogue-key forgeries (research B.2).
  A switch keeps that assumption exactly; it does not add a new one (inferred).
  Moving to the draft's proof-of-possession tag as well would make the code match the draft's naming, but would change what every validator signs, so it would need a fork.

It would be harmless to leave as is while committees are small: at q = 7 the check is about 2 ms.
It matters if committees grow towards 50 or 100, where the research estimates certificate checks dominate signature CPU.

## How to investigate

1. Confirm the algebraic argument with a test: sign one message with q fresh keys under `DST_G1`, aggregate, and check that `aggregate_verify` over q copies and `fast_aggregate_verify` agree, for valid certificates and for each kind of invalid one (wrong signer set, one bad signature, a key not in the committee).
2. Trace where committee BLS keys are parsed (`crates/types/src/crypto/bls_public_key.rs`, committee construction) and whether any path runs `key_validate`; if not, add a one-time validation at committee load.
3. Measure how many certificates a validator verifies directly per round in steady state, since `VerifiedIndirectly` and the batched checks during catch-up (`certificate_verification_round_interval` and `certificate_verification_chunk_size`, `crates/config/src/network.rs:854-855`) mean not every certificate costs a full check.
4. Rerun the research's benchmark on validator-class hardware, unpinned, since `blst` spreads `aggregate_verify` over all cores and the wall-clock and CPU costs differ.
5. Ask the protocol's owners whether a non-draft combination (fast aggregation under the basic-scheme tag) is acceptable, given that the current call already departs from the draft's basic scheme.

## Files to start from

- `crates/types/src/crypto/bls_signature.rs` (lines 240-290)
- `crates/types/src/crypto/bls_public_key.rs`
- `crates/types/src/primary/certificate.rs` (lines 200-300)
- `crates/types/src/crypto/bls_keypair.rs` (line 27)
- `blst` 0.3.16: `src/lib.rs` (lines 1140-1300)
- `research/validator-signatures.md`, Part E and the appendix (benchmark source and commands)

## Reproduction

The research's benchmark already shows the cost difference (`research/validator-signatures.md`, E.2.1 and the appendix).
The agreement of the two calls is not yet shown; the unit test in step 1 would show it without touching the node.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested beyond the research's benchmark, and not addressed by that review, which leaves the ciphersuite choice to the protocol's owners.
The review's reasoning is in `research/validator-signatures.md`, Part E, sections E.2 and E.2.4.
