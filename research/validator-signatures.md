Internal research note.
Not for publication as written: it is candid about weaknesses and uses unreleased benchmark numbers.

# Validator signatures: what a post-quantum scheme would cost

This note answers one question.
If Telcoin Network validators signed with a post-quantum scheme next to (or instead of) BLS12-381, what would it cost in bytes, bandwidth, storage and CPU at committees of 10, 25, 50 and 100, and which scheme fits which message?

It covers the validator signing keys only.
How BLS signatures feed the network's randomness (the epoch seed chain, PREVRANDAO and the committee shuffle) is covered in Part F of this note; Part B only flags the property Part F depends on.

**Sources.**
Code facts come from telcoin-network at tag `v1.0.0` (commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`), cited as `path:line` relative to the repository root.
External facts carry a URL, the page's own date where it has one, and the date it was opened (all opened 2026-12-03).
Each statement says how it is known: **read** (the lines were opened), **ran** (executed and the output seen), **source** (an external page that was opened), **inferred** (reasoning from those), or **not verified**.

**Terms.**
A *certificate* is a header plus proof that a quorum of validators voted for it.
A *quorum* is the number of votes a certificate needs (2f+1 in BFT terms, where f is the number of faulty validators tolerated).
*Aggregation* means combining many signatures into one short signature that a verifier checks against all the signers' keys at once; BLS supports it, none of the standardised post-quantum schemes do.
A *hybrid* signature here means a message carries both a BLS signature and a post-quantum signature, and is valid only if both verify.
*Stateful* hash-based schemes (LMS, XMSS) must never reuse a one-time key, so the signer has to keep a counter that survives crashes and restores.

## In brief

- Telcoin Network signs with BLS12-381 in the minimal-signature arrangement: 48-byte signatures and 96-byte public keys.
  The strategy document has these two sizes the wrong way round (D.1).
- At the launch size of 10 validators, a certificate carries 81 bytes of signatures today.
  With a hybrid BLS + ML-DSA-65 signature it would carry 23,259 bytes, and at 100 validators 222,040 bytes (C.2).
- At 10 validators and 350 ms rounds, each validator would receive about 670 KiB/s of signatures instead of 4.5 KiB/s, and archive 53.5 GiB a day instead of 0.19 GiB (C.3).
- No ML-DSA, SLH-DSA or hybrid certificate fits the node's 12,000-byte gossip limit at any committee size (C.5).
- CPU is not the obstacle.
  ML-DSA-65 verification with `aws-lc-rs` takes 33 µs, so a hybrid certificate check costs 2.5 ms at 10 validators against 2.2 ms today (E.2).
  Today's BLS check already grows with the quorum, to 17 ms at 100 validators, because the node uses `aggregate_verify` rather than `fast_aggregate_verify` (E.2.4).
- Library: `aws-lc-rs` for ML-DSA (already a dependency, stable API, fastest, with a FIPS path), and `libcrux-ml-dsa` as a second implementation.
  No Falcon or stateful-scheme crate is ready (E.1).
- Recommendation: keep BLS for high-rate messages; add hybrid ML-DSA-65 to epoch records and release signing first; keep any hybrid for as long as BLS is unbroken; never use stateful hash-based keys for validators.

## Part A. Parameter table

### A.1 BLS12-381 as Telcoin Network uses it

The node uses the *minimal-signature* variant of BLS12-381: signatures live in the smaller group G1 and public keys in the larger group G2.
This is the opposite of Ethereum's consensus layer, which puts public keys in G1 (48 bytes) and signatures in G2 (96 bytes).

| Item | Size on Telcoin Network | Evidence |
|---|---|---|
| Variant | `blst::min_sig` | read: `crates/types/src/crypto/bls_signature.rs:6-8`, `crates/types/src/crypto/bls_keypair.rs:4` |
| Hash-to-curve tag | `BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_` (hashes to G1, basic-scheme tag) | read: `crates/types/src/crypto/bls_keypair.rs:27` |
| Signature | 48 bytes, compressed G1 point | read: `crates/types/src/crypto/bls_signature.rs:87-90` (the 48-byte infinity encoding); ran: blst reports 48 bytes |
| Public key | 96 bytes compressed G2 point; 192 bytes uncompressed, accepted on input but never emitted | read: `crates/types/src/crypto/bls_public_key.rs:89-100` |
| Secret key | 32 bytes | read: `crates/types/src/crypto/bls_keypair.rs:44-46` |
| Registry check | the `ConsensusRegistry` rejects any key that is not exactly 96 bytes | read: `tn-contracts/src/consensus/ConsensusRegistry.sol:564` |

So on this network **the BLS public key is 96 bytes and the signature is 48 bytes**.
Part D returns to this because the strategy document has them the other way round.

### A.2 Comparison table

Sizes are in bytes and come from each scheme's own standard, with the table named in the last column.
"Unique" means that for a given key and message only one valid signature exists, so anyone can recompute it given the public key and check it was not chosen; this is the property the epoch seed chain relies on (see the randomness section).
"Aggregates" means many signatures on one message can be compressed into one signature of the same size without interaction.

| Scheme | Public key | Signature | Secret key | NIST category | Hardness assumption | Standard and status | Stateful | Unique | Aggregates | Size source |
|---|---|---|---|---|---|---|---|---|---|---|
| BLS12-381 min-sig (Telcoin) | 96 | 48 | 32 | none (classical only; broken by a large quantum computer) | discrete logarithm and co-CDH in pairing groups | IRTF CFRG draft `draft-irtf-cfrg-bls-signature-07`, active research-group draft, not an RFC (source, updated 2026-07-06) | no | yes | yes | code, A.1 |
| ML-DSA-44 | 1,312 | 2,420 | 2,560 | 2 | Module-LWE and a variant of Module-SIS (lattices) | FIPS 204, final, 13 Aug 2024 | no | no | no | FIPS 204 Table 2 |
| ML-DSA-65 | 1,952 | 3,309 | 4,032 | 3 | as above | FIPS 204, final | no | no | no | FIPS 204 Table 2 |
| ML-DSA-87 | 2,592 | 4,627 | 4,896 | 5 | as above | FIPS 204, final | no | no | no | FIPS 204 Table 2 |
| Falcon-512 (FN-DSA) | 897 | 666 | 1,281 in the Falcon spec; 1,345 in the `fn-dsa` encoding | 1 | short integer solutions over NTRU lattices | FIPS 206 not final: NIST still describes Falcon standardisation as "underway" (source, page updated 2026-12-02) | no | no | no | falcon-sign.info table; `fn-dsa` 0.4.0 README |
| Falcon-1024 (FN-DSA) | 1,793 | 1,280 | 2,305 in the Falcon spec; 2,369 in `fn-dsa` | 5 | as above | as above | no | no | no | as above |
| SLH-DSA-128s (SHA2 or SHAKE) | 32 | 7,856 | 64 | 1 | security of the hash function only | FIPS 205, final, 13 Aug 2024 | no | no | no | FIPS 205 Table 2; private key is 4n bytes |
| SLH-DSA-128f | 32 | 17,088 | 64 | 1 | as above | FIPS 205, final | no | no | no | FIPS 205 Table 2 |
| SLH-DSA-192s | 48 | 16,224 | 96 | 3 | as above | FIPS 205, final | no | no | no | FIPS 205 Table 2 |
| LMS (contrast): `LMS_SHA256_M32_H10` with `LMOTS_SHA256_N32_W8` | 56 | 1,452 | implementation-defined (a seed, an identifier and a counter) | not assigned in RFC 8554 | security of SHA-256 only | RFC 8554 (Informational, April 2019); also NIST SP 800-208 (not opened) | **yes**: at most 2^10 = 1,024 signatures per key | no | no | RFC 8554 Tables 1 and 2, lengths computed from its formulas |

Notes on the table:

- ML-DSA sizes and categories: source, FIPS 204 Table 1 ("Claimed security strength: Category 2, Category 3, Category 5") and Table 2 ("Sizes (in bytes) of keys and signatures of ML-DSA"), <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.204.pdf>, published 13 August 2024.
- FIPS 204 states that ML-DSA is "designed to be strongly existentially unforgeable under chosen message attack" and that its security "is based on the MLWE problem" plus a nonstandard variant of MSIS (source, FIPS 204 sections 3.1 and 3.2).
- FIPS 204 makes the *hedged* (randomised) signing procedure the default and permits a deterministic variant (source, FIPS 204 section 3.4); in neither case is the signature unique, because many valid signatures exist for one key and message.
- FIPS 204 Table 1 lists the expected number of signing attempts: 4.25, 5.1 and 3.85 for ML-DSA-44, -65 and -87 (source).
  Signing time therefore varies from call to call, which Part E measures.
- SLH-DSA sizes and categories: source, FIPS 205 Table 2 ("SLH-DSA parameter sets"), <https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.205.pdf>, published 13 August 2024.
  The private key is (SK.seed, SK.prf, PK.seed, PK.root), four n-byte values (source, FIPS 205 Algorithm 18), so 64 bytes for n = 16 and 96 bytes for n = 24.
- Falcon sizes: source, <https://falcon-sign.info/> (no page date), which lists public keys of 897 and 1,793 bytes and signatures of 666 and 1,280 bytes.
  The 1,281 and 2,305-byte secret keys are the Falcon round-3 specification's figures and are **not verified** here; the `fn-dsa` 0.4.0 README gives 1,345 and 2,369 bytes for its own encoding (read, from the published crate), and the crate produced those sizes (ran).
- The Falcon standard: source, <https://csrc.nist.gov/projects/post-quantum-cryptography> ("Updated December 02, 2026"), which says Falcon and HQC "were selected for ongoing standardization; that process is underway".
  The `fn-dsa` crate itself warns that keys it generates "MAY fail to be interoperable with the final FN-DSA standard" (read, `fn-dsa` 0.4.0 `src/lib.rs`).
  FIPS 206 is therefore treated as not final.
- LMS: source, RFC 8554 <https://www.rfc-editor.org/rfc/rfc8554> (April 2019), Table 1 (`LMOTS_SHA256_N32_W8`: n = 32, p = 34, 1,124-byte one-time signature) and Table 2 (`LMS_SHA256_M32_H10`: m = 32, h = 10).
  The LMS signature is 4 + 1,124 + 4 + 32 × 10 = 1,452 bytes and the public key 4 + 4 + 16 + 32 = 56 bytes (inferred from the RFC's encodings in sections 5.3 and 5.4).
  RFC 8554 section 1.1 warns: "Developers should not use the schemes described here except in systems that prevent the reuse of secret key states."
- Every size in the table except the LMS row and the Falcon secret key was also produced by the libraries in Part E (ran; the size rows of the benchmark output).
- The BLS "none" category is a statement about quantum attackers: Shor's algorithm solves the discrete-logarithm problem BLS rests on.
  Its classical security level is not restated here.

## Part B. What validators sign today, how often, and how big

### B.1 Wire encoding

Consensus messages are encoded with BCS, a compact binary format (read: `crates/types/src/codec.rs:180-182`).
BCS writes a byte string as a ULEB128 length prefix followed by the bytes, so a 48-byte BLS signature takes 49 bytes on the wire and a 3,309-byte ML-DSA-65 signature takes 3,311 (ran: the size probe in Part E, built with the `bcs` 0.1.6 the node's lockfile pins).
Signatures, public keys, digests and signer bitmaps are all written this way (read: `crates/types/src/crypto/bls_signature.rs:291-301`, `crates/types/src/crypto/mod.rs:38-49`, `crates/types/src/serde.rs:83-98`).

A vote signs `bcs(IntentMessage { intent, header_digest })`: a 3-byte intent prefix (scope, version, application) and the 32-byte digest with its 1-byte length prefix, 36 bytes in all (read: `crates/types/src/crypto/intent.rs:83-92,126-131`, `crates/types/src/crypto/mod.rs:292-294`; ran: the size probe prints 36).
The constant `INTENT_MESSAGE_LENGTH = 35` in `crates/types/src/crypto/mod.rs:269` does not match the bytes actually signed; this has no effect on cost (inferred).

The signer bitmap is a serialised roaring bitmap of committee indices (read: `crates/types/src/primary/certificate.rs:35-37`, `crates/types/src/serde.rs:83-98`).
With the `roaring` 0.10.12 the node pins, a bitmap of q signers is 16 + 2q bytes plus its length prefix: 31, 51, 85 and 152 bytes on the wire for q = 7, 17, 34 and 67, whether the signers are adjacent or spread out (ran: size probe).

### B.2 Every signed consensus message

All of these are BLS12-381 min-sig signatures with the validator's single protocol key (read: `crates/types/src/crypto/bls_keypair.rs:58-68`).
A different 3-byte intent prefix separates the message types: proof of possession 0, epoch boundary 1, consensus digest 2, system message 3, epoch-close seed 4 (read: `crates/types/src/crypto/intent.rs:59-67`).

| Message | Who signs | What the signature covers | Signatures on the wire today | Rule | Evidence (read) |
|---|---|---|---|---|---|
| Vote | every committee member, once for each other member's header, plus the proposer's own vote | intent 2 + header digest (36 bytes) | one signature, 49 bytes | the proposer checks each vote individually as it arrives and builds the certificate at the moment it reaches quorum | `crates/types/src/primary/vote.rs:14-27,31-47`; `crates/consensus/primary/src/aggregators/votes.rs:34-89`; `crates/consensus/primary/src/certifier.rs:381-394` |
| Certificate | the q voters, aggregated by the proposer | the same 36-byte vote message: the certificate digest is the header digest | one aggregate signature (49 bytes, plus a 1-byte state tag) and the signer bitmap; never individual signatures | `weight >= quorum_threshold`, then one `aggregate_verify` over q copies of the message with every public key re-validated | `crates/types/src/primary/certificate.rs:29-37,224-248,266-283,483-488`; `crates/types/src/crypto/bls_signature.rs:269-286` |
| Header seed signature | the header's author | intent 4 + `EpochSeedMessage { epoch, round, prior epoch record digest }` | one signature, 49 bytes, inside every header | each voter verifies it before voting; the header digest covers it | `crates/types/src/primary/header.rs:41-54`; `crates/types/src/primary/epoch.rs:260-296`; `crates/consensus/primary/src/network/handler.rs:1560-1575` |
| Epoch vote | each member of the outgoing committee | intent 1 + digest of the `EpochRecord` | one signature (49 bytes) plus the signer's 96-byte public key | gossiped; collected and aggregated | `crates/types/src/primary/epoch.rs:49-57,165-194` |
| Epoch certificate | the outgoing committee, aggregated | intent 1 + `EpochRecord` digest | one aggregate signature (49 bytes) and a signer bitmap | at least `(n * 2) / 3 + 1` signers, then one aggregate verify | `crates/types/src/primary/epoch.rs:59-111,196-221` |
| Consensus result | every validator, after each committed output | intent 2 + blake3(epoch, round, number, consensus header hash) | one signature (49 bytes) plus the signer's 96-byte public key, gossiped individually and never aggregated | a receiver accepts the result once `(committee.len() / 3) + 1` distinct members have signed it, verifying each signature first | `crates/types/src/primary/block.rs:122-165`; `crates/consensus/executor/src/subscriber.rs:894-912`; `crates/consensus/primary/src/network/handler.rs:705-771` |
| Proof of possession | each validator, once, at registration | intent 0 + 96-byte public key + 20-byte execution address (119 bytes) | one signature | verified on-chain through the BLS precompile | `crates/types/src/crypto/bls_signature.rs:149-214` |
| Node record | each node, for its peer-discovery record | the record's network information and domain | one BLS signature and an ed25519 co-signature by the network key | republished every 12 hours, records live 48 hours | `crates/node-record/src/record.rs:19-35,262-283`; `crates/config/src/network.rs:744-745` |

Three points matter for what follows.

- **Headers carry no author signature.** Apart from the seed signature, a header is not signed; the node checks that the network peer delivering it is the header's author (read: `crates/consensus/primary/src/network/handler.rs:1016-1026`).
  The peer identity is an ed25519 key derived from the BLS key, which is outside this note's scope.
- **The seed signature depends on BLS being unique.** The header comment says the signature "is constant for a given `(author, epoch, round)`" (read: `crates/types/src/primary/header.rs:42-44`), and the epoch seed chain folds it into the committee-shuffle randomness.
  None of the post-quantum schemes in Part A has that property, so none can simply replace this signature; the randomness section deals with what could.
- **Certificates are archived.** Every certificate that reaches consensus is written to a per-epoch, zstd-compressed certificate pack (read: `crates/consensus/primary/src/consensus/state.rs:734-735`; `crates/storage/src/certificate_pack.rs:1-8,633`).
  Signature bytes are random-looking and do not compress (inferred), so certificate signature material is persisted almost byte for byte.

### B.3 Quorum and threshold formulas

All validators have voting power 1 (read: `crates/types/src/committee.rs:25-26`), so every threshold is a count of signers.

| Rule | Formula in the code | Evidence (read) | n = 10 | n = 25 | n = 50 | n = 100 |
|---|---|---|---|---|---|---|
| Quorum (certificates, votes) | `2 * total_votes / 3 + 1` (integer division) | `crates/types/src/committee.rs:476-480,1197-1199` | 7 | 17 | 34 | 67 |
| Validity (f + 1) | `total_votes.div_ceil(3)` | `crates/types/src/committee.rs:483-487` | 4 | 9 | 17 | 34 |
| Epoch certificate | `((self.committee.len() * 2) / 3) + 1` | `crates/types/src/primary/epoch.rs:109-111` | 7 | 17 | 34 | 67 |
| Consensus result accepted | `(committee.len() / 3) + 1` | `crates/consensus/primary/src/network/handler.rs:771` | 4 | 9 | 17 | 34 |

Mainnet launched with 10 validators (read: `chain-configs/mainnet/committee.yaml`, ten `protocol_key` entries).

### B.4 Rates on mainnet

The mainnet parameters set `min_header_delay: 350ms` and `max_header_delay: 1s` (read: `chain-configs/mainnet/parameters.yaml:4-5`).
A validator proposes a header when it holds a quorum of parent certificates and either the 1-second timer has fired, or the round may advance and it has enough batches or the 350 ms timer has fired (read: `crates/consensus/primary/src/proposer.rs:1628-1641`).
The expected next leader shortens its own delays (read: `crates/consensus/primary/src/proposer.rs:650-687`), but a round still needs a quorum of headers from validators that wait the full 350 ms.
So in steady state a round takes at least 350 ms, and about 1 second when the leader is missing (inferred).
This note uses **350 ms per round, 2.857 rounds per second, 246,857 rounds per day** as the upper bound on rate, and therefore on cost; at one round per second every per-day figure falls to 35 % of the value shown.
The actual mainnet round time was not measured (not verified).

Leaders are elected only on even rounds (read: `crates/consensus/primary/src/proposer.rs:671-674`), so there is at most one committed output, and one consensus result per validator, every two rounds (inferred).
The mainnet epoch is 21,600 seconds (read: `crates/telcoin-network-cli/src/genesis/mod.rs:655-660`), so 4 epoch records and 4 epoch certificates are produced per day.

Per round, for a committee of n with quorum q (inferred from B.2 and the certifier, which requests a vote from every other member: `crates/consensus/primary/src/certifier.rs:390-394`):

- n headers, each with one seed signature;
- n(n − 1) votes sent, of which each proposer needs q − 1 plus its own;
- n certificates, each carrying the aggregate of q votes;
- at most n/2 consensus results.

Each validator, per round, signs n + 1 times (one seed signature, its own vote and n − 1 votes for others) plus at most half a consensus result.
It verifies n − 1 seed signatures, the q votes on its own header, n − 1 certificates (one q-key aggregate check each), and up to (n − 1)/2 consensus-result signatures.

| n | q | Headers per s | Votes sent per s | Certificates per s | Signatures made per validator per s | Certificates archived per day |
|---|---|---|---|---|---|---|
| 10 | 7 | 28.6 | 257 | 28.6 | 32.9 | 2,468,571 |
| 25 | 17 | 71.4 | 1,714 | 71.4 | 75.7 | 6,171,429 |
| 50 | 34 | 142.9 | 7,000 | 142.9 | 147.1 | 12,342,857 |
| 100 | 67 | 285.7 | 28,286 | 285.7 | 290.0 | 24,685,714 |

"Signatures made" is (n + 1) × 2.857 plus 1.43 consensus results per second.

## Part C. Bytes, bandwidth, storage and keys at 10, 25, 50 and 100 validators

### C.1 Formulas and assumptions

Let n be the committee size, q = ⌊2n/3⌋ + 1 the quorum, s the post-quantum signature size and k the post-quantum public key size from Part A.
Let pre(x) be the BCS length prefix of an x-byte string (1 byte below 128, 2 bytes below 16,384, 3 bytes below 2,097,152) and B(q) = 16 + 2q + pre(16 + 2q) the signer bitmap (31, 51, 85, 152 bytes; ran).

- Vote: 49 bytes of BLS signature if the design keeps BLS, plus s + pre(s) if it adds a post-quantum signature.
- Certificate: a 1-byte verification-state tag, the 49-byte BLS aggregate if kept, then a BCS vector of q post-quantum signatures, pre(q) + q(s + pre(s)), then B(q).
- Epoch certificate: the certificate figure less the 1-byte tag.
- Consensus result: one signature, the same as a vote.
- Produced per round (network-wide): n certificates plus the n·q votes that formed them.
- Received per validator per round: (n − 1) certificates, (n − 1) votes answering its own vote requests, and (n − 1) 49-byte header seed signatures.
- Archive growth per validator: n certificates per round, every round, written to the certificate pack (B.2).
- Rate: 2.857 rounds per second, 246,857 rounds per day (B.4).
  At one round per second, multiply every per-second and per-day figure by 0.35.
- KiB, MiB and GiB are powers of 1,024.

Assumptions, each stated because the result depends on it:

1. **Certificates carry the q individual post-quantum signatures.** Every node verifies every certificate it receives on its own (read: `crates/types/src/primary/certificate.rs:224-248`), and only the proposer ever sees the votes, so the signatures must travel in the certificate.
   A certificate carrying only a hash of the signatures would not let a receiver check it; the bytes would have to arrive some other way.
   No standardised post-quantum scheme aggregates (Part A).
2. **The header seed signature stays BLS in every design**, 49 bytes per header, because no post-quantum scheme in Part A gives a unique signature (B.2).
   For the post-quantum-only rows this means BLS is not actually removed; those rows show the signature cost alone.
3. **Only signature material is counted**: headers, batches, transactions and gossip overhead are not.
   Gossip can deliver one certificate several times; that multiplier was not measured, so the received figures are one copy of each message.
4. **The archive keeps certificates as today.** A design could drop post-quantum signatures from the archive once checked, since the committed history is chained by hashes (inferred from B.2); the archive column shows the cost of not doing so.
5. **The PQ-only and hybrid encodings are this note's assumption**: the code has no such fields yet.
   The framing adds 2 bytes per post-quantum signature, under 0.1 % of the totals.

### C.2 Signature material per message

| Scheme | Vote | Consensus result | Certificate n=10 (q=7) | n=25 (q=17) | n=50 (q=34) | n=100 (q=67) |
|---|---|---|---|---|---|---|
| BLS only (today) | 49 | 49 | 81 (0.1 KiB) | 101 (0.1 KiB) | 135 (0.1 KiB) | 202 (0.2 KiB) |
| ML-DSA-44 | 2,422 | 2,422 | 16,987 (16.6 KiB) | 41,227 (40.3 KiB) | 82,435 (80.5 KiB) | 162,428 (158.6 KiB) |
| ML-DSA-65 | 3,311 | 3,311 | 23,210 (22.7 KiB) | 56,340 (55.0 KiB) | 112,661 (110.0 KiB) | 221,991 (216.8 KiB) |
| Falcon-512 | 668 | 668 | 4,709 (4.6 KiB) | 11,409 (11.1 KiB) | 22,799 (22.3 KiB) | 44,910 (43.9 KiB) |
| SLH-DSA-128s | 7,858 | 7,858 | 55,039 (53.7 KiB) | 133,639 (130.5 KiB) | 267,259 (261.0 KiB) | 526,640 (514.3 KiB) |
| Hybrid BLS + ML-DSA-65 | 3,360 | 3,360 | 23,259 (22.7 KiB) | 56,389 (55.1 KiB) | 112,710 (110.1 KiB) | 222,040 (216.8 KiB) |
| Hybrid BLS + ML-DSA-44 | 2,471 | 2,471 | 17,036 (16.6 KiB) | 41,276 (40.3 KiB) | 82,484 (80.6 KiB) | 162,477 (158.7 KiB) |

At the launch size of n = 10, a hybrid BLS + ML-DSA-65 certificate carries **23,259 bytes** of signature material against **81 bytes** today: 287 times as much.
The epoch certificate is one byte smaller than the certificate in each cell.
Four epoch certificates a day add at most 888,156 bytes a day even at n = 100 with the hybrid, which is negligible.

### C.3 Per round, per second, per hour, per day

#### n = 10, q = 7

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 81 | 4,240 (4.1 KiB) | 1,611 (1.6 KiB) | 4.5 KiB/s | 15.8 MiB | 0.37 GiB | 0.19 GiB |
| ML-DSA-44 | 16,987 | 339,410 (331.5 KiB) | 175,122 (171.0 KiB) | 488.6 KiB/s | 1,717.8 MiB | 40.26 GiB | 39.05 GiB |
| ML-DSA-65 | 23,210 | 463,870 (453.0 KiB) | 239,130 (233.5 KiB) | 667.2 KiB/s | 2,345.7 MiB | 54.98 GiB | 53.36 GiB |
| Falcon-512 | 4,709 | 93,850 (91.7 KiB) | 48,834 (47.7 KiB) | 136.3 KiB/s | 479.0 MiB | 11.23 GiB | 10.83 GiB |
| SLH-DSA-128s | 55,039 | 1,100,450 (1,074.7 KiB) | 566,514 (553.2 KiB) | 1,580.7 KiB/s | 5,557.1 MiB | 130.24 GiB | 126.54 GiB |
| Hybrid BLS + ML-DSA-65 | 23,259 | 467,790 (456.8 KiB) | 240,012 (234.4 KiB) | 669.7 KiB/s | 2,354.3 MiB | 55.18 GiB | 53.47 GiB |
| Hybrid BLS + ML-DSA-44 | 17,036 | 343,330 (335.3 KiB) | 176,004 (171.9 KiB) | 491.1 KiB/s | 1,726.5 MiB | 40.46 GiB | 39.17 GiB |

#### n = 25, q = 17

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 101 | 23,350 (22.8 KiB) | 4,776 (4.7 KiB) | 13.3 KiB/s | 46.8 MiB | 1.10 GiB | 0.58 GiB |
| ML-DSA-44 | 41,227 | 2,060,025 (2,011.7 KiB) | 1,048,752 (1,024.2 KiB) | 2,926.2 KiB/s | 10,287.4 MiB | 241.11 GiB | 236.96 GiB |
| ML-DSA-65 | 56,340 | 2,815,675 (2,749.7 KiB) | 1,432,800 (1,399.2 KiB) | 3,997.8 KiB/s | 14,054.7 MiB | 329.41 GiB | 323.82 GiB |
| Falcon-512 | 11,409 | 569,125 (555.8 KiB) | 291,024 (284.2 KiB) | 812.0 KiB/s | 2,854.7 MiB | 66.91 GiB | 65.57 GiB |
| SLH-DSA-128s | 133,639 | 6,680,625 (6,524.0 KiB) | 3,397,104 (3,317.5 KiB) | 9,478.5 KiB/s | 33,322.9 MiB | 781.01 GiB | 768.10 GiB |
| Hybrid BLS + ML-DSA-65 | 56,389 | 2,837,725 (2,771.2 KiB) | 1,435,152 (1,401.5 KiB) | 4,004.3 KiB/s | 14,077.7 MiB | 329.95 GiB | 324.10 GiB |
| Hybrid BLS + ML-DSA-44 | 41,276 | 2,082,075 (2,033.3 KiB) | 1,051,104 (1,026.5 KiB) | 2,932.8 KiB/s | 10,310.5 MiB | 241.65 GiB | 237.24 GiB |

#### n = 50, q = 34

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 135 | 90,050 (87.9 KiB) | 11,417 (11.1 KiB) | 31.9 KiB/s | 112.0 MiB | 2.62 GiB | 1.55 GiB |
| ML-DSA-44 | 82,435 | 8,239,150 (8,046.0 KiB) | 4,160,394 (4,062.9 KiB) | 11,608.2 KiB/s | 40,810.2 MiB | 956.49 GiB | 947.61 GiB |
| ML-DSA-65 | 112,661 | 11,261,750 (10,997.8 KiB) | 5,685,029 (5,551.8 KiB) | 15,862.2 KiB/s | 55,765.7 MiB | 1,307.01 GiB | 1,295.06 GiB |
| Falcon-512 | 22,799 | 2,275,550 (2,222.2 KiB) | 1,152,284 (1,125.3 KiB) | 3,215.1 KiB/s | 11,303.0 MiB | 264.91 GiB | 262.08 GiB |
| SLH-DSA-128s | 267,259 | 26,721,550 (26,095.3 KiB) | 13,483,134 (13,167.1 KiB) | 37,620.4 KiB/s | 132,259.0 MiB | 3,099.82 GiB | 3,072.19 GiB |
| Hybrid BLS + ML-DSA-65 | 112,710 | 11,347,500 (11,081.5 KiB) | 5,689,831 (5,556.5 KiB) | 15,875.6 KiB/s | 55,812.8 MiB | 1,308.11 GiB | 1,295.62 GiB |
| Hybrid BLS + ML-DSA-44 | 82,484 | 8,324,900 (8,129.8 KiB) | 4,165,196 (4,067.6 KiB) | 11,621.6 KiB/s | 40,857.3 MiB | 957.59 GiB | 948.17 GiB |

#### n = 100, q = 67

| Scheme | Certificate | Produced per round (n certs + n*q votes) | Received per validator per round | Per second | Per hour | Per day | Archive growth per validator per day |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 202 | 348,500 (340.3 KiB) | 29,700 (29.0 KiB) | 82.9 KiB/s | 291.3 MiB | 6.83 GiB | 4.64 GiB |
| ML-DSA-44 | 162,428 | 32,470,200 (31,709.2 KiB) | 16,325,001 (15,942.4 KiB) | 45,549.7 KiB/s | 160,135.6 MiB | 3,753.18 GiB | 3,734.28 GiB |
| ML-DSA-65 | 221,991 | 44,382,800 (43,342.6 KiB) | 22,309,749 (21,786.9 KiB) | 62,248.2 KiB/s | 218,841.3 MiB | 5,129.09 GiB | 5,103.65 GiB |
| Falcon-512 | 44,910 | 8,966,600 (8,756.4 KiB) | 4,517,073 (4,411.2 KiB) | 12,603.4 KiB/s | 44,309.0 MiB | 1,038.49 GiB | 1,032.50 GiB |
| SLH-DSA-128s | 526,640 | 105,312,600 (102,844.3 KiB) | 52,920,153 (51,679.8 KiB) | 147,656.7 KiB/s | 519,105.5 MiB | 12,166.54 GiB | 12,107.64 GiB |
| Hybrid BLS + ML-DSA-65 | 222,040 | 44,716,000 (43,668.0 KiB) | 22,319,451 (21,796.3 KiB) | 62,275.3 KiB/s | 218,936.4 MiB | 5,131.32 GiB | 5,104.78 GiB |
| Hybrid BLS + ML-DSA-44 | 162,477 | 32,803,400 (32,034.6 KiB) | 16,334,703 (15,951.9 KiB) | 45,576.7 KiB/s | 160,230.7 MiB | 3,755.41 GiB | 3,735.41 GiB |

At n = 10 the hybrid BLS + ML-DSA-65 design moves one validator's received signature traffic from 4.5 KiB/s to about **670 KiB/s** (about 5.5 Mbit/s each way, before gossip duplication), and its certificate archive from 0.19 GiB to **53.5 GiB a day**, about 19.1 TiB a year (inferred from the table).
At n = 100 the same design needs about 61 MiB/s per validator and 5 TiB of archive a day, which is not a workable design.
Falcon-512 costs about a fifth of ML-DSA-65; SLH-DSA-128s costs about 2.4 times as much as ML-DSA-65.

### C.4 Public keys

Each validator's public key appears in the committee, twice in every epoch record (`committee` and `next_committee`, read: `crates/types/src/primary/epoch.rs:22-39`), and once in the `ConsensusRegistry`.
The registry stores the key as `bytes` in `mapping(address => bytes) blsPubkeys` (read: `tn-contracts/src/consensus/ConsensusRegistry.sol:42`).
Solidity stores a `bytes` value of 32 bytes or more as one slot holding the length plus the data in consecutive slots from keccak256 of that slot (source: <https://docs.soliditylang.org/en/latest/internals/layout_in_storage.html>, "latest" docs, opened 2026-12-03), so a k-byte key needs 1 + ⌈k/32⌉ slots.
Writing a fresh slot costs `SSTORE_SET_GAS` 20,000 (source: EIP-2200, <https://eips.ethereum.org/EIPS/eip-2200>, status Final) plus `COLD_SLOAD_COST` 2,100 on first access in the transaction (source: EIP-2929, <https://eips.ethereum.org/EIPS/eip-2929>, status Final): 22,100 gas per slot.
That Telcoin Network's EVM uses this post-Berlin gas schedule was not checked (not verified).

| Scheme | Key bytes per validator (raw) | Committee n=10 | n=25 | n=50 | n=100 | Epoch record keys n=100 (2n, wire) | Registry slots | Registry SSTORE gas |
|---|---|---|---|---|---|---|---|---|
| BLS only (today) | 96 | 960 | 2,400 | 4,800 | 9,600 | 19,400 (18.9 KiB) | 4 | 88,400 |
| ML-DSA-44 | 1,312 | 13,120 | 32,800 | 65,600 | 131,200 | 262,800 (256.6 KiB) | 42 | 928,200 |
| ML-DSA-65 | 1,952 | 19,520 | 48,800 | 97,600 | 195,200 | 390,800 (381.6 KiB) | 62 | 1,370,200 |
| Falcon-512 | 897 | 8,970 | 22,425 | 44,850 | 89,700 | 179,800 (175.6 KiB) | 30 | 663,000 |
| SLH-DSA-128s | 32 | 320 | 800 | 1,600 | 3,200 | 6,600 (6.4 KiB) | 2 | 44,200 |
| Hybrid BLS + ML-DSA-65 | 2,048 | 20,480 | 51,200 | 102,400 | 204,800 | 410,200 (400.6 KiB) | 66 | 1,458,600 |
| Hybrid BLS + ML-DSA-44 | 1,408 | 14,080 | 35,200 | 70,400 | 140,800 | 282,200 (275.6 KiB) | 46 | 1,016,600 |

Registering an ML-DSA-65 key would cost about 1.37 million gas in storage writes alone, once per validator; the existing hash-to-validator index slot and calldata are extra.
The registry also checks a proof of possession on-chain through a BLS precompile (B.2); a post-quantum key would need its own verification precompile for that check, which the execution layer does not have (inferred; the precompile is out of this note's scope).

### C.5 Size limits

Two limits matter.
The gossip payload limit is a network-wide constant, `MAX_GOSSIP_MESSAGE_SIZE = 12_000` bytes, whose comment says "The largest legitimate gossip message is a `Certificate`; 12,000 bytes is sized to accommodate it" (read: `crates/config/src/network.rs:593-607`).
Certificates are published on gossip (read: `crates/consensus/primary/src/network/mod.rs:2017-2022`), and a node that relays an oversized payload is banned by its peers (read: the same comment, `crates/config/src/network.rs:595-600`).
Request-response messages are capped by `max_rpc_message_size`, 1 MiB by default (read: `crates/config/src/network.rs:739`); a vote request carries the header plus any parent certificates the voter is missing (read: `crates/consensus/primary/src/network/message.rs:61-67`; `crates/consensus/primary/src/certifier.rs:162-218`).

The gossip payload below is 1 enum byte, an estimated header and the certificate's signature material.
The header estimate is 142 + 35·10 + 33·n bytes (ten batches, the mainnet maximum in `chain-configs/mainnet/parameters.yaml:2`, and n parents), from the field list in `crates/types/src/primary/header.rs:21-58` and the BCS rules above (inferred).
The vote request is the worst case where the voter is missing all n parents.

| Scheme | n | Certificate gossip payload (est.) | vs 12,000 | Vote request with n missing parents | vs 1 MiB | Epoch record + certificate (keys + sigs) | vs 1 MiB |
|---|---|---|---|---|---|---|---|
| BLS only (today) | 10 | 904 | fits | 9,853 | fits | 2,220 | fits |
| BLS only (today) | 25 | 1,419 | fits | 36,768 | fits | 5,150 | fits |
| BLS only (today) | 50 | 2,278 | fits | 115,993 | fits | 10,034 | fits |
| BLS only (today) | 100 | 3,995 | fits | 403,193 | fits | 19,801 | fits |
| ML-DSA-44 | 10 | 17,810 | over | 178,913 | fits | 43,466 | fits |
| ML-DSA-44 | 25 | 42,545 | over | 1,064,918 | over | 107,126 | fits |
| ML-DSA-44 | 50 | 84,578 | over | 4,230,993 | over | 214,034 | fits |
| ML-DSA-44 | 100 | 166,221 | over | 16,625,793 | over | 425,427 | fits |
| ML-DSA-65 | 10 | 24,033 | over | 241,143 | fits | 62,489 | fits |
| ML-DSA-65 | 25 | 57,658 | over | 1,442,743 | over | 154,239 | fits |
| ML-DSA-65 | 50 | 114,804 | over | 5,742,293 | over | 308,260 | fits |
| ML-DSA-65 | 100 | 225,784 | over | 22,582,093 | over | 612,990 | fits |
| Falcon-512 | 10 | 5,532 | fits | 56,133 | fits | 22,888 | fits |
| Falcon-512 | 25 | 12,727 | over | 319,468 | fits | 56,558 | fits |
| Falcon-512 | 50 | 24,942 | over | 1,249,193 | over | 112,898 | fits |
| Falcon-512 | 100 | 48,703 | over | 4,873,993 | over | 224,909 | fits |
| SLH-DSA-128s | 10 | 55,862 | over | 559,433 | fits | 55,898 | fits |
| SLH-DSA-128s | 25 | 134,957 | over | 3,375,218 | over | 135,488 | fits |
| SLH-DSA-128s | 50 | 269,402 | over | 13,472,193 | over | 270,758 | fits |
| SLH-DSA-128s | 100 | 530,433 | over | 53,046,993 | over | 533,439 | fits |
| Hybrid BLS + ML-DSA-65 | 10 | 24,082 | over | 241,633 | fits | 64,478 | fits |
| Hybrid BLS + ML-DSA-65 | 25 | 57,707 | over | 1,443,968 | over | 159,138 | fits |
| Hybrid BLS + ML-DSA-65 | 50 | 114,853 | over | 5,744,743 | over | 318,009 | fits |
| Hybrid BLS + ML-DSA-65 | 100 | 225,833 | over | 22,586,993 | over | 632,439 | fits |
| Hybrid BLS + ML-DSA-44 | 10 | 17,859 | over | 179,403 | fits | 45,455 | fits |
| Hybrid BLS + ML-DSA-44 | 25 | 42,594 | over | 1,066,143 | over | 112,025 | fits |
| Hybrid BLS + ML-DSA-44 | 50 | 84,627 | over | 4,233,443 | over | 223,783 | fits |
| Hybrid BLS + ML-DSA-44 | 100 | 166,270 | over | 16,630,693 | over | 444,876 | fits |

The result: **with today's 12,000-byte gossip limit, no ML-DSA, SLH-DSA or hybrid certificate fits at any committee size, including the launch size of 10.**
Falcon-512 fits only at n = 10.
Adding post-quantum certificates therefore needs a protocol change to the gossip limit (a network-wide constant and a ban rule) or to how certificates travel, as well as the new fields.
From n = 25, a vote request carrying a full set of missing parents also passes the 1 MiB request limit for every post-quantum design except Falcon-512, which passes it from n = 50.
Consensus results and epoch votes carry one signature and one key each, under 8 kB, so they fit; epoch records with their certificates fit the 1 MiB limit at every size (inferred from the formulas above).

## Part D. Check of the strategy document's numbers

The document checked is the December 2026 technical strategy kept in `research/input-technical-strategy-2026-12.md`.
Its section 2 holds the property table and the bandwidth table; its section 5 names the network cryptography.
Every number in both sections is listed below.

### D.1 Section 2, property table

| Claim in the strategy | Verdict | Correct figure for Telcoin Network | Evidence |
|---|---|---|---|
| BLS public key 48 B | **Wrong** | 96 bytes (compressed G2 point) | read: `crates/types/src/crypto/bls_public_key.rs:89-94`; `tn-contracts/src/consensus/ConsensusRegistry.sol:564` |
| BLS signature 96 B | **Wrong** | 48 bytes (compressed G1 point) | read: `crates/types/src/crypto/bls_signature.rs:87-90`; ran: blst output |
| ML-DSA-44 public key 1,312 B, signature 2,420 B | Right | as stated | source: FIPS 204 Table 2 |
| ML-DSA-65 public key 1,952 B, signature 3,309 B | Right | as stated | source: FIPS 204 Table 2 |
| ML-DSA-87 public key 2,592 B, signature 4,627 B | Right | as stated | source: FIPS 204 Table 2 |
| NIST PQ category: BLS none, ML-DSA 2, 3, 5 | Right | as stated | source: FIPS 204 Table 1 |
| Quantum-resistant: BLS no, ML-DSA yes | Right | as stated | source: FIPS 204 section 3.2; Part A |

The two BLS sizes are swapped.
48-byte keys and 96-byte signatures are the *minimal-public-key* arrangement Ethereum's consensus layer uses; Telcoin Network uses the *minimal-signature* arrangement, in which the signature is the small element (Part A.1).
The table needs no other correction.

### D.2 Section 2, bandwidth table

The strategy's formula is "Hybrid signature payload = 96 bytes + quorum × individual PQ signature size", with ML-DSA-65 signatures of 3,309 bytes.

| Validators | Quorum (strategy) | Quorum (code) | Strategy payload | Strategy arithmetic | Corrected raw payload: 48 + q × 3,309 | On the wire with bitmap and framing (C.2) |
|---|---|---|---|---|---|---|
| 10 | 7 | 7, right | 23,259 B, 22.7 KiB | right for its formula | 23,211 B (22.7 KiB) | 23,259 B (22.7 KiB) |
| 25 | 17 | 17, right | 56,349 B, 55.0 KiB | right for its formula | 56,301 B (55.0 KiB) | 56,389 B (55.1 KiB) |
| 50 | 34 | 34, right | 112,602 B, 110.0 KiB | right for its formula | 112,554 B (109.9 KiB) | 112,710 B (110.1 KiB) |
| 100 | 67 | 67, right | 221,799 B, 216.6 KiB | right for its formula | 221,751 B (216.6 KiB) | 222,040 B (216.8 KiB) |

- **Quorum = floor(2n/3) + 1: right.** It is exactly the code's formula (read: `crates/types/src/committee.rs:476-480,1197-1199`).
- **The 96-byte BLS term: wrong.** The aggregate BLS signature in a certificate is 48 bytes, so every row of the strategy's payload is 48 bytes too high.
  The error is under 0.3 % of each total, so the conclusions drawn from the table are unaffected.
- **The arithmetic itself is right** for the formula given, and so are the KiB conversions.
- **"Approximately 23 KB per certificate" with 10 validators: right** (23,211 to 23,259 bytes, depending on whether the bitmap and framing are counted).
- **The n = 10 match is a coincidence.** The strategy's 23,259 bytes equals this note's full wire figure because the 48 bytes it overstates are almost exactly offset by the 31-byte bitmap and the framing it leaves out.
  At larger committees the bitmap grows and the two diverge.

What the table leaves out matters more than its errors:

- **The rate.** A committee of 10 produces about 28.6 certificates per second at the mainnet round time (B.4).
  At that rate a hybrid ML-DSA-65 design means about 670 KiB/s of received signature traffic per validator and 53.5 GiB a day of certificate archive at n = 10 (C.3).
- **The gossip limit.** No certificate in this table fits the network's 12,000-byte gossip payload limit, which its own comment says was sized to fit a certificate, meaning today's BLS certificate (C.5).
  "Could potentially use individual post-quantum signatures in consensus certificates" is right only with a protocol change to that limit or to how certificates travel.
- **The header seed signature.** It must stay a unique signature, so the hybrid does not remove the need for BLS (or a replacement unique scheme) in headers (B.2).
- **Verification cost.** Each certificate then needs q post-quantum verifications on top of the BLS check; Part E measures this.

### D.3 Section 5, network communications

| Claim | Verdict | Evidence |
|---|---|---|
| ML-KEM is standardised under FIPS 203 | Right: FIPS 203, "Module-Lattice-Based Key-Encapsulation Mechanism Standard", final, 13 August 2024, specifies ML-KEM-512, ML-KEM-768 and ML-KEM-1024 | source: <https://csrc.nist.gov/pubs/fips/203/final>, opened 2026-12-03 |
| ML-DSA is standardised under FIPS 204 | Right: final, 13 August 2024 | source: FIPS 204 cover page |
| X25519 + ML-KEM-768 for session keys | A sound choice, but a planning note says the node's QUIC transport already prefers the hybrid X25519MLKEM768 group through rustls with `aws-lc-rs`. That was not checked here; `research/crypto-inventory.md`, Part C, section C.3, confirms it by a run on the v1.0.0 library versions | `research/crypto-inventory.md` C.3 |
| AES-256-GCM or ChaCha20-Poly1305 | No number to check; both are symmetric ciphers with 256-bit keys | not verified here |
| "Classical signatures + ML-DSA" for node identity, "Classical + PQ signatures" for releases | No number to check; Part E and the recommendation cover the signature choice | Part E |

The planning note's claim that "Signatures are 48 bytes (G1), public keys 96 bytes compressed (192 uncompressed, G2), secret keys 32 bytes" is confirmed (Part A.1).

## Part E. Rust libraries and a micro-benchmark

### E.1 Libraries

Versions and release dates come from the crates.io API (source: `https://crates.io/api/v1/crates/<name>`, opened 2026-12-03).
README statements were read from each crate as published on crates.io; the blst audit and AWS-LC certificates come from the projects' own pages, cited in the notes.
"Built here" means the crate compiled and ran in this note's benchmark (ran).

| Family | Crate | Kind | Version (date) | Licence | Audit or validation | Constant-time claim | API stability | Built here |
|---|---|---|---|---|---|---|---|---|
| BLS | `blst` | C and assembly with Rust bindings | 0.3.16 in the release lockfile (2025-09-19); latest 0.3.17 (2026-07-24) | Apache-2.0 | NCC Group audit, January 2021; Galois formal verification "on-going" (source: GitHub README) | none stated (source: GitHub README) | 0.3.x, long-lived | yes |
| ML-DSA | `aws-lc-rs` | Rust bindings to AWS-LC (C) | 1.18.1 in the release lockfile (2026-09-01); latest 1.19.0 (2026-10-28) | ISC AND (Apache-2.0 OR ISC) | the `fips` feature binds AWS-LC-FIPS 4.x, "submitted to NIST for certification"; AWS-LC-FIPS 1.0 to 3.1 hold FIPS 140-3 certificates and 4.0 is in process; whether ML-DSA is inside an approved boundary is not stated there (not verified) | not verified | ML-DSA-44/65/87 are in the stable `signature` module in both 1.18.1 and 1.19.0; the old `unstable::signature` names are deprecated aliases | yes (1.19.0) |
| ML-DSA | `libcrux-ml-dsa` (Cryspen) | pure Rust, portable and AVX2 | 0.0.12 (2026-11-19) | Apache-2.0 | field arithmetic, NTT and serialisation of the portable and AVX2 code "formally verified using hax and F*" (README) | not checked | 0.0.x: pre-1.0, API may change | yes (`simd256`) |
| ML-DSA | `ml-dsa` (RustCrypto) | pure Rust | 0.1.2 (2026-10-31); 0.1.0 was 2026-05-17 | Apache-2.0 OR MIT | "has never been independently audited!" (README) | none stated | 0.1.x on the `signature` traits | yes |
| ML-DSA | `fips204` (IntegrityChain) | pure Rust, no `unsafe`, `no_std` | 0.5.0 (2026-10-23); before that 0.4.6 (2024-12-22) | MIT OR Apache-2.0 | none stated | key generation and signing "constant-time within each attempt", checked by source review and dudect (README) | 0.x | yes |
| ML-DSA | `pqcrypto-mldsa` | bindings to PQClean (C) | 0.1.2 (2025-08-05) | MIT OR Apache-2.0 | not checked | not checked | 0.x | no |
| Falcon | `fn-dsa` (Pornin) | pure Rust; AVX2 at runtime; hardware floating point on x86-64 and AArch64 | 0.4.0 (2026-07-22) | Unlicense | none stated; warns keys "MAY fail to be interoperable with the final FN-DSA standard" | "best-effort" (README) | 0.x; will change when FIPS 206 is published | yes |
| Falcon | `pqcrypto-falcon` | bindings to PQClean (C) | 0.4.1 (2025-08-05) | MIT OR Apache-2.0 | not checked | not checked | 0.x | no |
| Falcon | `falcon-rust` | pure Rust | 0.3.1 (2026-08-20) | MIT | not checked | not checked | 0.x | no |
| SLH-DSA | `fips205` (IntegrityChain) | pure Rust, no `unsafe` | 0.5.0 (2026-10-23) | MIT OR Apache-2.0 | none stated | key generation and signing "never branch, loop or index memory on secret data" (README) | 0.x | yes |
| SLH-DSA | `slh-dsa` (RustCrypto) | pure Rust | 0.1.0 (2024-08-18) is the only stable release; 0.2.0-rc.5 (2026-04-28) | Apache-2.0 OR MIT | not checked | not checked | 0.1.0 **fails to compile** against the current `signature` crate (ran) | no |
| SLH-DSA | `pqcrypto-sphincsplus` | bindings to PQClean (C) | 0.7.2 (2025-08-05) | MIT OR Apache-2.0 | not checked | not checked | 0.x | no |
| Stateful | `lms-signature` (RustCrypto), `hbs-lms`, `xmss` | pure Rust | 0.1.0-rc.2 (2026-02-02); 0.1.1 (2023-05-17); 0.1.0-pre.0 (2026-03-03) | Apache-2.0 OR MIT; Apache-2.0; MIT/Apache-2.0 | not checked | not checked | none has a stable release | no |

Notes:

- `aws-lc-rs` is already in the release's dependency tree at 1.18.1 (read: `Cargo.lock:1518-1520`), with `aws-lc-sys` 0.45.0 (read: `Cargo.lock:1528-1530`), so adopting it for ML-DSA adds no new supply-chain dependency (inferred).
  Its ML-DSA API in 1.18.1 is `aws_lc_rs::signature::{PqdsaKeyPair, ML_DSA_65, ML_DSA_65_SIGNING}`; the `unstable::signature` re-exports carry `#[deprecated(note = "use aws_lc_rs::signature::ML_DSA_44")]` and similar (read: `aws-lc-rs-1.18.1/src/unstable/signature.rs:38-83` and `aws-lc-rs-1.19.0/src/signature.rs:1169-1191` in the crates.io sources).
- `aws-lc-rs` 1.19.0 has no Falcon or SLH-DSA (read: no match for either name anywhere in its `src/`).
- AWS-LC FIPS status: source, <https://github.com/aws/aws-lc/blob/main/crypto/fipsmodule/FIPS.md> (opened 2026-12-03), listing certificates 4631, 4816, 5146, 5298, 5314 and 5429, and AWS-LC-FIPS v4.0 as "submitted to NIST for FIPS 140-3 validation".
  The page defers to each module's Security Policy for the approved algorithms, which was not opened.
- blst: source, <https://github.com/supranational/blst> (opened 2026-12-03): "An initial audit of this library was conducted by NCC Group in January 2021" and "Formal verification of this library by Galois is on-going".

**Which library for a consensus client today.**
For ML-DSA, `aws-lc-rs`.
It is already a dependency of the release, its ML-DSA API is stable, it was the fastest implementation measured (E.2), and it has a FIPS-validation path through `aws-lc-fips-sys` that the pure-Rust crates lack.
Its cost is C code inside the consensus process, which `blst` already is.
`libcrux-ml-dsa` is the best second implementation, for differential testing or a pure-Rust build: its arithmetic is formally verified and it is within 1.6 times the speed of `aws-lc-rs` on verification, but a 0.0.x version number means its API is not settled.
RustCrypto `ml-dsa` and `fips204` work and are usable for tools, but one says it has never been audited and the other states no audit, and both are 2.4 to 3.7 times slower to verify.

**Not ready for a consensus client:** every Falcon crate (no final standard, and `fn-dsa` says its keys may not interoperate with it); RustCrypto `slh-dsa` (the only stable release does not build); and every stateful-scheme crate (no stable release).
`fips205` works and is fine for low-rate signing such as release artefacts, but nothing at validator rates should use SLH-DSA (E.2).

### E.2 Benchmark

**Setup** (ran, 2026-12-03):

- CPU: Intel Core i7-10700K, 8 cores and 16 threads, 3.8 GHz base, with AVX2 and ADX but no SHA extensions; frequency governor `powersave` with turbo, so the clock was not fixed.
- Linux 7.0.0; rustc and cargo 1.97.1; release profile with `opt-level = 3`, thin LTO and one codegen unit; no `target-cpu` flag, so each library chose its code path by its own run-time CPU detection.
- Crates: `blst` 0.3.16 (the version in the release lockfile), `aws-lc-rs` 1.19.0, `libcrux-ml-dsa` 0.0.12 with the `simd256` feature, `ml-dsa` 0.1.2, `fips204` 0.5.0, `fn-dsa` 0.4.0 and `fips205` 0.5.0.
  RustCrypto `slh-dsa` 0.1.0 was left out because it does not compile (E.1).
- Method: each call timed on its own with `std::time::Instant`, after a warm-up of one tenth of the iteration count; the median and 95th percentile (p95) are nearest-rank.
  Every signing call signs a new message, so the rejection-sampling loop in ML-DSA varies as it would in service.
  Messages are 35 bytes; the real signed message is 36 (B.1), which makes no measurable difference.
- Threads: every run was pinned to one logical core with `taskset`.
  `blst` verifies aggregates on a thread pool sized from the CPU affinity mask, so a pinned run measures the single-core CPU cost.
  One unpinned run measured latency with all cores available (below).
- Noise: the host was shared, with a load average of 2.1 to 3.5 during the runs.
  Three pinned runs were made (two on core 6, one on core 11).
  The table gives, for each operation, the lowest median of the three and that run's p95.
  A few medians differed by up to 3.6 times between runs (`fips204` ML-DSA-65 verification, 121.5 µs against 437.5 µs), and some p95 values show the same interference.
  Read single figures as ±30 %; the ordering between libraries held in every run.
- Two earlier runs signed the same message on every call, which fixes the number of rejection-sampling attempts; their signing rows were discarded.

The appendix gives the source and the exact commands.

#### E.2.1 Every operation, single core

| Scheme | Library | Operation | Iterations | Median (µs) | p95 (µs) | Pinned run |
|---|---|---|---|---|---|---|
| BLS12-381 min-sig | blst 0.3.16 | keygen | 2,000 | 148.6 | 153.8 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | sign | 2,000 | 118.6 | 149.2 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | verify (sig+pk checks) | 2,000 | 848.2 | 900.0 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | decode 48-byte signature | 2,000 | 10.0 | 10.1 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 7 signatures | 1,000 | 240.2 | 269.3 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=7 (node's call) | 1,000 | 2,222.9 | 2,564.8 | P2 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=7 (contrast) | 1,000 | 815.0 | 881.9 | P2 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 17 signatures | 1,000 | 583.6 | 641.7 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=17 (node's call) | 1,000 | 4,686.4 | 4,962.6 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=17 (contrast) | 1,000 | 826.2 | 877.1 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 34 signatures | 1,000 | 1,169.3 | 1,336.8 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=34 (node's call) | 500 | 8,933.1 | 22,696.2 | P1 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=34 (contrast) | 500 | 845.3 | 895.2 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate 67 signatures | 1,000 | 2,306.2 | 2,456.9 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | aggregate_verify q=67 (node's call) | 500 | 16,951.6 | 23,128.8 | P3 |
| BLS12-381 min-sig | blst 0.3.16 | fast_aggregate_verify q=67 (contrast) | 500 | 876.3 | 936.2 | P3 |
| ML-DSA-44 | ml-dsa 0.1.2 | keygen | 1,000 | 158.9 | 195.1 | P3 |
| ML-DSA-44 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 352.3 | 1,283.7 | P2 |
| ML-DSA-44 | ml-dsa 0.1.2 | verify | 2,000 | 58.9 | 61.8 | P2 |
| ML-DSA-65 | ml-dsa 0.1.2 | keygen | 1,000 | 253.6 | 298.7 | P3 |
| ML-DSA-65 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 627.6 | 2,233.8 | P3 |
| ML-DSA-65 | ml-dsa 0.1.2 | verify | 2,000 | 80.7 | 93.8 | P3 |
| ML-DSA-87 | ml-dsa 0.1.2 | keygen | 1,000 | 391.9 | 444.3 | P3 |
| ML-DSA-87 | ml-dsa 0.1.2 | sign (deterministic, fresh digest per call) | 2,000 | 693.7 | 2,212.2 | P3 |
| ML-DSA-87 | ml-dsa 0.1.2 | verify | 2,000 | 120.7 | 135.7 | P1 |
| ML-DSA-44 | fips204 0.5.0 | keygen | 1,000 | 102.5 | 126.6 | P3 |
| ML-DSA-44 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 226.3 | 727.3 | P2 |
| ML-DSA-44 | fips204 0.5.0 | verify | 2,000 | 72.6 | 97.7 | P3 |
| ML-DSA-65 | fips204 0.5.0 | keygen | 1,000 | 175.5 | 180.9 | P2 |
| ML-DSA-65 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 394.2 | 1,106.1 | P3 |
| ML-DSA-65 | fips204 0.5.0 | verify | 2,000 | 121.5 | 124.0 | P2 |
| ML-DSA-87 | fips204 0.5.0 | keygen | 1,000 | 273.4 | 320.7 | P2 |
| ML-DSA-87 | fips204 0.5.0 | sign (hedged, fresh digest per call) | 2,000 | 486.4 | 1,271.0 | P2 |
| ML-DSA-87 | fips204 0.5.0 | verify | 2,000 | 207.9 | 214.1 | P3 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 28.7 | 30.6 | P1 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 65.5 | 190.9 | P2 |
| ML-DSA-44 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 31.6 | 32.5 | P2 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 52.8 | 54.5 | P1 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 114.6 | 305.1 | P2 |
| ML-DSA-65 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 52.0 | 57.7 | P2 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | keygen | 1,000 | 84.7 | 99.7 | P1 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | sign (hedged, fresh digest per call) | 2,000 | 154.2 | 365.2 | P2 |
| ML-DSA-87 | libcrux-ml-dsa 0.0.12 (simd256) | verify | 2,000 | 85.6 | 88.1 | P2 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | keygen | 1,000 | 26.1 | 28.2 | P3 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 64.2 | 186.7 | P3 |
| ML-DSA-44 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 20.3 | 20.8 | P2 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | keygen | 1,000 | 42.2 | 44.2 | P3 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 96.9 | 290.2 | P3 |
| ML-DSA-65 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 33.2 | 33.8 | P2 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | keygen | 1,000 | 61.0 | 91.2 | P3 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | sign (hedged, fresh digest per call) | 2,000 | 124.7 | 320.6 | P3 |
| ML-DSA-87 | aws-lc-rs 1.19.0 | verify (parsed key) | 2,000 | 50.9 | 52.8 | P2 |
| Falcon-512 | fn-dsa 0.4.0 | keygen | 200 | 1,771.6 | 3,169.0 | P2 |
| Falcon-512 | fn-dsa 0.4.0 | sign (fresh digest per call) | 2,000 | 185.3 | 228.7 | P3 |
| Falcon-512 | fn-dsa 0.4.0 | verify | 2,000 | 9.5 | 9.6 | P3 |
| Falcon-1024 | fn-dsa 0.4.0 | keygen | 50 | 7,573.7 | 19,781.3 | P3 |
| Falcon-1024 | fn-dsa 0.4.0 | sign (fresh digest per call) | 2,000 | 369.1 | 421.8 | P3 |
| Falcon-1024 | fn-dsa 0.4.0 | verify | 2,000 | 18.0 | 18.2 | P3 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | keygen | 20 | 135,988.4 | 137,308.5 | P3 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | sign (hedged) | 20 | 1,039,505.0 | 1,191,670.2 | P3 |
| SLH-DSA-SHA2-128s | fips205 0.5.0 | verify | 500 | 1,078.5 | 1,151.6 | P2 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | keygen | 20 | 216,262.3 | 219,672.9 | P2 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | sign (hedged) | 20 | 1,653,475.2 | 3,510,542.7 | P3 |
| SLH-DSA-SHAKE-128s | fips205 0.5.0 | verify | 500 | 1,496.5 | 1,596.3 | P1 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | keygen | 200 | 2,100.5 | 2,235.1 | P3 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | sign (hedged) | 100 | 49,976.6 | 51,364.8 | P3 |
| SLH-DSA-SHA2-128f | fips205 0.5.0 | verify | 500 | 2,832.1 | 3,003.0 | P2 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | keygen | 200 | 3,340.1 | 3,535.5 | P2 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | sign (hedged) | 100 | 79,989.1 | 82,748.9 | P3 |
| SLH-DSA-SHAKE-128f | fips205 0.5.0 | verify | 500 | 4,591.5 | 4,870.4 | P2 |

P1 and P2 ran on core 6, P3 on core 11.

#### E.2.2 Verification cost per certificate

A certificate check today is one `aggregate_verify` over q keys (B.2).
A post-quantum certificate needs q separate verifications; the hybrid needs both.
The figures are single-core medians from E.2.1 (inferred by arithmetic).

| Design | Certificate q=7 | q=17 | q=34 | q=67 |
|---|---|---|---|---|
| BLS only (today) | 2.22 ms | 4.69 ms | 8.93 ms | 16.95 ms |
| ML-DSA-44 (aws-lc-rs) only | 0.14 ms | 0.35 ms | 0.69 ms | 1.36 ms |
| ML-DSA-65 (aws-lc-rs) only | 0.23 ms | 0.56 ms | 1.13 ms | 2.22 ms |
| ML-DSA-65 (libcrux) only | 0.36 ms | 0.88 ms | 1.77 ms | 3.48 ms |
| ML-DSA-65 (ml-dsa, pure Rust) only | 0.56 ms | 1.37 ms | 2.74 ms | 5.41 ms |
| Falcon-512 (fn-dsa) only | 0.07 ms | 0.16 ms | 0.32 ms | 0.64 ms |
| SLH-DSA-SHA2-128s (fips205) only | 7.55 ms | 18.33 ms | 36.67 ms | 72.26 ms |
| Hybrid BLS + ML-DSA-65 (aws-lc-rs) | 2.46 ms | 5.25 ms | 10.06 ms | 19.18 ms |
| Hybrid BLS + ML-DSA-65 (ml-dsa, pure Rust) | 2.79 ms | 6.06 ms | 11.68 ms | 22.36 ms |
| Hybrid BLS + ML-DSA-44 (aws-lc-rs) | 2.37 ms | 5.03 ms | 9.62 ms | 18.31 ms |

#### E.2.3 Verification CPU per validator, per round and per second

Per round each validator checks n − 1 certificates, the q votes on its own header, n − 1 header seed signatures (BLS in every design, B.2) and up to (n − 1)/2 consensus results (B.4).
CPU per round = (n − 1)·C + q·V + (n − 1)·S + ((n − 1)/2)·V, where C is the certificate cost from E.2.2, V one vote or result signature (a BLS single verification of 848 µs including the key check, plus the post-quantum verification) and S the BLS seed check.
Per second multiplies by 2.857 rounds; "cores" is CPU seconds per second (inferred by arithmetic).

| Design | n = 10: CPU per round | n = 10: CPU per second (share of one core) | n = 25: per round; cores | n = 50: per round; cores | n = 100: per round; cores |
|---|---|---|---|---|---|
| BLS only (today) | 37.4 ms | 107 ms/s (11 %) | 157 ms; 0.45 cores | 529 ms; 1.51 cores | 1,861 ms; 5.32 cores |
| ML-DSA-44 (aws-lc-rs) only | 9.1 ms | 26 ms/s (3 %) | 29 ms; 0.08 cores | 77 ms; 0.22 cores | 221 ms; 0.63 cores |
| ML-DSA-65 (aws-lc-rs) only | 10.1 ms | 29 ms/s (3 %) | 35 ms; 0.10 cores | 99 ms; 0.28 cores | 308 ms; 0.88 cores |
| ML-DSA-65 (libcrux) only | 11.5 ms | 33 ms/s (3 %) | 43 ms; 0.12 cores | 131 ms; 0.37 cores | 435 ms; 1.24 cores |
| ML-DSA-65 (ml-dsa, pure Rust) only | 13.6 ms | 39 ms/s (4 %) | 56 ms; 0.16 cores | 181 ms; 0.52 cores | 629 ms; 1.80 cores |
| Falcon-512 (fn-dsa) only | 8.3 ms | 24 ms/s (2 %) | 25 ms; 0.07 cores | 58 ms; 0.17 cores | 148 ms; 0.42 cores |
| SLH-DSA-SHA2-128s (fips205) only | 88.0 ms | 251 ms/s (25 %) | 492 ms; 1.40 cores | 1,901 ms; 5.43 cores | 7,363 ms; 21.04 cores |
| Hybrid BLS + ML-DSA-65 (aws-lc-rs) | 39.9 ms | 114 ms/s (11 %) | 172 ms; 0.49 cores | 586 ms; 1.67 cores | 2,085 ms; 5.96 cores |
| Hybrid BLS + ML-DSA-65 (ml-dsa, pure Rust) | 43.4 ms | 124 ms/s (12 %) | 193 ms; 0.55 cores | 668 ms; 1.91 cores | 2,406 ms; 6.87 cores |
| Hybrid BLS + ML-DSA-44 (aws-lc-rs) | 38.9 ms | 111 ms/s (11 %) | 166 ms; 0.48 cores | 564 ms; 1.61 cores | 1,998 ms; 5.71 cores |

For comparison, today's BLS design with `fast_aggregate_verify` for certificates would need 24.7 ms per round (0.07 cores) at n = 10 and 269.5 ms per round (0.77 cores) at n = 100 (inferred).

#### E.2.4 What the numbers show

- **Today's BLS certificate check is the largest signature cost, and it grows with the quorum.**
  The node calls `aggregate_verify` with the same message repeated q times (B.2), which hashes the message, checks a key and runs a pairing step once per signer: 2.2 ms at q = 7 rising to 17.0 ms at q = 67.
  `fast_aggregate_verify`, which adds the keys first and makes one check, stays at 0.8 to 0.9 ms for every q (ran).
  At n = 100 and 350 ms rounds, today's design needs 5.3 cores for signature checks alone; with `fast_aggregate_verify` it would need about 0.8 (inferred by the same formula).
- That change is not a drop-in edit.
  The IRTF draft defines `FastAggregateVerify` only in its proof-of-possession scheme (section 3.3.4) with the tag `BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_POP_` (section 4.2.3), and its basic scheme's aggregate check returns INVALID "If any two input messages are equal" (section 3.1.1) (source: <https://datatracker.ietf.org/doc/html/draft-irtf-cfrg-bls-signature-07>, published 6 July 2026, opened 2026-12-03).
  The node signs under the basic-scheme tag (A.1) and relies on the registry's proof-of-possession check (B.2).
  A switch is therefore a ciphersuite decision for the protocol's owners, outside this note's scope.
- **Post-quantum verification is cheap.** ML-DSA-65 through `aws-lc-rs` verifies in 33 µs, so the 67 verifications a certificate needs at n = 100 cost 2.2 ms, the same as today's BLS check at n = 10.
  A hybrid adds 7 % (n = 10) to 12 % (n = 100) to today's verification CPU.
  The cost of post-quantum certificates is in bytes (Part C), not in CPU.
- **Library choice matters by about 2.4 times.** The same ML-DSA-65 certificate check at q = 67 costs 2.2 ms with `aws-lc-rs`, 3.5 ms with `libcrux-ml-dsa` and 5.4 ms with RustCrypto `ml-dsa`.
- **SLH-DSA is too slow at validator rates.** One SLH-DSA-SHA2-128s verification takes 1.08 ms and one signature about 1.04 s, so a validator could not sign its n + 1 messages per round in time.
  Verification alone would need 21 cores at n = 100.
- **Falcon-512 is the fastest to verify** (9.5 µs) and has the smallest signature, but key generation takes 1.8 ms, signing relies on floating point, and the standard is not final (A.2, E.1).
- **Signing is not a constraint.** A validator makes n + 1 signatures per round (B.4).
  With BLS at 119 µs plus ML-DSA-65 at 97 µs, that is about 7 ms of CPU per second at n = 10 and 63 ms per second at n = 100 (inferred).
  ML-DSA signing time varies with the rejection-sampling loop: the p95 is about three times the median, consistent with FIPS 204's expected 5.1 attempts for ML-DSA-65 (Table 1).
  A 0.3 ms p95 signature delays a vote by a negligible amount against a 350 ms round.
- **Threads hide latency, not cost.** Unpinned, `aggregate_verify` at q = 67 took 3.7 ms of wall time but 41.4 ms of process CPU time, compared with 17.0 ms on one core (ran, one unpinned run on a loaded host).
  Spreading the check across cores made the certificate faster to accept and the node's total CPU use higher.

## Recommendation (Parts A to E)

> This section is this note's judgement, drawn from Parts A to E.
> It is inferred, not measured.

**1. High-rate messages (votes, certificates, consensus results): keep BLS, and do not add per-certificate post-quantum signatures to today's protocol.**

- A hybrid BLS + ML-DSA-65 certificate carries 23,259 bytes of signatures against 81 today.
  It does not fit the 12,000-byte gossip limit at any committee size, and at n = 10 it adds about 670 KiB/s of received traffic and 53.5 GiB a day of archive per validator (C.3, C.5).
- CPU is not the obstacle: a hybrid adds 7 to 12 % to today's verification work (E.2.4).
- When the DAG itself needs post-quantum protection, use ML-DSA-65 through `aws-lc-rs`, as a hybrid with BLS, together with three protocol changes that the numbers here make necessary:
  - certificates travel on gossip without their post-quantum signature set, and a node that needs the set fetches it by request;
  - the archive checks the post-quantum signatures and then drops them, keeping the BLS aggregate and the hash chain;
  - vote requests that carry missing parents get a size rule that holds at n ≥ 25 (C.5).
- Even with those changes every validator still receives every signature once, so the design is workable at 10 to 25 validators and not at 100 (C.3).
- ML-DSA-44 is 27 % smaller than ML-DSA-65, at category 2 instead of 3 (A.2); it is the choice if size dominates.
- Not Falcon until FIPS 206 is final and a Rust implementation matches it; it would then be the small option, at about a fifth of ML-DSA-65's bytes.
- Not SLH-DSA at these rates: one signature takes about a second (E.2.4).

**2. Low-rate trust anchors: start here.**

- Epoch records: add an ML-DSA-65 signature from each validator next to the BLS one.
  At n = 10 the epoch certificate grows to 23,258 bytes, four times a day, about 93 kB a day (C.2).
  A node that syncs from genesis learns each committee from these records, so they are what a forger who could break BLS would rewrite.
  Signatures made before BLS breaks, under post-quantum keys registered before it breaks, keep that history checkable (inferred).
- Registry: storing a 1,952-byte key costs about 1.37 million gas per validator (C.4).
  Storing a 32-byte hash of the key (one slot, 22,100 gas) and carrying the key itself in the epoch record would cost less (inferred; not designed here).
- Release artefacts and other rare signatures: ML-DSA-65 or ML-DSA-87 alongside the current key.
  SLH-DSA-SHA2-128s suits a long-lived root key, because its security rests on the hash function alone and a one-second signing time does not matter there.
- The header seed signature stays BLS until the randomness design changes, because no post-quantum scheme is unique (B.2; see the randomness section).

**3. Hybrid with BLS, and for how long: hybrid, for as long as BLS is not broken.**

- Both signatures must verify.
- The BLS half costs 49 bytes per message, and its aggregate check already runs today; the post-quantum half is where the bytes are.
  Removing BLS would save almost nothing and would remove the defence against a flaw in young ML-DSA code (E.1).
- So the end of the hybrid is not a date.
  It is the point at which a quantum computer able to break BLS12-381 is judged near enough that BLS no longer adds security.
- The seed signature is the exception and follows the randomness design.

**4. Stateful hash-based schemes (LMS, XMSS): not for validator keys.**

- A validator signs n + 1 times per round, 32.9 times a second at n = 10 and 290 at n = 100 (B.4).
- An `LMS_SHA256_M32_H10` key (1,024 signatures) would last 31 seconds.
  The largest single-tree set in RFC 8554, `LMS_SHA256_M32_H25` (2^25 signatures, Table 2), would last 11.8 days at n = 10 and 1.3 days at n = 100 (inferred by arithmetic).
- Restoring from backup is the deciding problem.
  A validator restored from a backup, or a standby started with the same key, signs again with one-time keys it has already used.
  RFC 8554 section 1.1 says not to use these schemes "except in systems that prevent the reuse of secret key states" (A.2).
- Validators are restored and moved between hosts as routine operations.
  The only reliable protection is a counter outside the node, in a hardware module, which this network's validators do not require.
- No Rust implementation has a stable release (E.1).
- Acceptable only for a rarely used, centrally held key, such as a release root, in a hardware module that keeps the state.
  NIST SP 800-208 sets requirements for that case; it was not opened.

**5. How this differs from Ethereum's direction.**

- Ethereum's post-quantum plan replaces BLS with "hash-based signatures (leanXMSS)" and proposes "a SNARK-based aggregation approach using a minimal zkVM".
  The same page says protocol upgrades "could be completed by 2029" and calls full post-quantum consensus "longer term" (source: <https://pq.ethereum.org/>, last updated 27 June 2026, opened 2026-12-03).
- The underlying paper's schemes "are variants of the XMSS signature scheme", aggregated "via (hash-based) succinct arguments" (source: <https://eprint.iacr.org/2025/055>, revised 12 September 2025, opened 2026-12-03).
- Ethereum has to combine signatures from a very large validator set, so individual post-quantum signatures cannot travel and proof-based aggregation is required.
  Telcoin Network launches with 10 validators, where individual ML-DSA signatures are affordable in bytes once the transport changes (C.3).
- Telcoin Network forms up to 28.6 certificates a second at n = 10 and 286 at n = 100 (B.4).
  A succinct proof per certificate at that rate is a much heavier demand than per-slot aggregation.
  Proving cost was not measured here (not verified).
- ML-DSA is a NIST standard with a validation path in a library the node already ships (E.1); leanXMSS is a new, unstandardised scheme.
- How Ethereum's design manages XMSS key state across restores was not examined (not verified).

## Part F. Randomness

At v1.0.0 the network has one source of randomness, and it is built from validators' BLS signatures.
This part traces how that value is made and used, what each user of it needs, why a post-quantum signature cannot simply take the place of the BLS signature in it, and which replacement we recommend.

Evidence tags: **read** means the cited lines were opened at tag v1.0.0; **ran** means a command was run and its output seen; **source** means an outside page opened on 2026-12-03; **inferred** means our reasoning from those.
All paths are relative to the telcoin-network repository root.

The mainnet release build carries no cargo features (read: `etc/release.sh:1737-1768`, `etc/Dockerfile:20-22`).
Without the `adiri` feature, the three fork gates involved here (seed signature, seeded PREVRANDAO, leader-seeded ordering) are active from genesis (read: `crates/types/src/forks.rs:283-293`, `:418-428`, `:709-730`).
Everything below therefore describes mainnet from its first block.

### F.1 How it works today

**What each proposer signs.**
For every header it builds, a validator signs an `EpochSeedMessage` made of the epoch, the header's round, and the digest of the previous epoch's record (read: `crates/types/src/primary/epoch.rs:260-275`).
The message is wrapped in an intent with scope 4, `EpochCloseSeed`, and the consensus application id, so a seed signature can never be mistaken for a vote or any other signed object (read: `crates/types/src/crypto/intent.rs:58-67`, `:111-112`; `epoch.rs:280-282`).
It is signed with the validator's BLS12-381 protocol key in the minimal-signature setting, using the basic-scheme domain tag (read: `crates/consensus/primary/src/proposer.rs:454-456`; `crates/config/src/keys.rs:612-614`; `crates/types/src/crypto/bls_keypair.rs:27`, `:59-62`).
The signature is made immediately before the header is built, so that a signature for round `r` does not exist before the validator proposes at `r` (read: `proposer.rs:443-447`).

**Where it travels.**
The 48-byte signature is a mandatory header field, `seed_signature`, and it is covered by the header digest, so votes and the certificate cover it too (read: `crates/types/src/primary/header.rs:42-54`, `:620-629`).

**When it is checked.**
Each voter checks the seed signature before voting, against its own view of the epoch and the previous epoch record, and refuses to vote if it fails (read: `crates/consensus/primary/src/network/handler.rs:1548-1576`).
Verification asks `blst` to check that the signature lies in the prime-order subgroup (read: `crates/types/src/crypto/bls_signature.rs:250-256`; the first argument of `verify` is `sig_groupcheck` in `blst` 0.3.16, `src/lib.rs:1123-1131` of the crate source).
A certificate needs 2f+1 votes, and at most f validators are faulty, so a certified header from a faulty author has had its seed signature checked by at least f+1 honest voters (inferred).
No other path checks it: the only non-test users of `EpochSeedMessage::new` and `seed_signature()` are the proposer, the vote handler, the sub-DAG constructor and the ordering code (ran: `grep -rn` over `crates/`), so later receivers rely on the certificate covering the header digest (inferred).

**How the signatures are folded into a seed.**
Each epoch starts from a public constant, `keccak256("TN_EPOCH_SEED_ROOT_V1" || epoch)` (read: `crates/types/src/primary/seed_chain.rs:81-84`; used at the first commit of an epoch, `crates/consensus/primary/src/consensus/state.rs:420-421`).
Each committed leader then extends the chain: the new value is `keccak256("TN_EPOCH_SEED_FOLD_V1" || previous value || leader round || leader's seed signature)` (read: `seed_chain.rs:115-124`; `crates/types/src/primary/output.rs:690-719`).
Leaders are folded in commit order, oldest first, and the running value is carried from one commit to the next in consensus state (read: `crates/consensus/primary/src/consensus/bullshark.rs:316-347`).
The result is stored as the committed sub-DAG's `randomness` and hashed into the sub-DAG digest (read: `output.rs:904-922`).
That digest feeds the consensus header digest, which becomes each executed block's `parent_beacon_block_root`, so every node must reach the same value or execution forks (read: the type's own documentation, `seed_chain.rs:43-52`).
Cross-epoch entropy enters only through the signed message, which binds the previous epoch record's digest; the root deliberately does not (read: `seed_chain.rs:63-80`).

**Where the three users read it.**

| User | How it reads the seed | Where |
|---|---|---|
| Next-committee shuffle | The epoch's closing commit is the first whose commit time reaches the epoch boundary. Its seed goes to the last payload of that commit, is written into the closing block's `extra_data`, and seeds a `StdRng` that drives a Fisher-Yates shuffle of the eligible validators, truncated to the committee size and then sorted by address. | read: `crates/node/src/manager/node/run_epoch.rs:809-812`; `output.rs:862-871`; `crates/tn-reth/src/payload.rs:91-99`, `:129-134`; `crates/tn-reth/src/evm/block.rs:1528-1570`, `:2218-2249` |
| EVM `PREVRANDAO` (`mix_hash`) | `keccak256("TN_PREVRANDAO_V1" \|\| seed \|\| consensus block number \|\| batch index)` for every block the commit produces. | read: `output.rs:362-380`; `crates/engine/src/payload_builder.rs:241`, `:343` |
| Order of certificates within a round | Within each round of the committed sub-DAG, certificates are sorted by `blake3("TN_INTRA_ROUND_ORDER_V1" \|\| seed \|\| certificate digest)`, where the seed is the chain value this commit is about to store. | read: `crates/consensus/primary/src/consensus/utils.rs:101-109`, `:129-135` |

The committee that the closing block of epoch N selects is the committee for epoch N+3: `concludeEpoch` starts epoch N+1 and writes the new committee two epochs beyond it (read: `tn-contracts/src/consensus/ConsensusRegistry.sol:1409`, `:1424-1425`).
Leader selection does not use the seed: leaders rotate round-robin, and the replacement for a poorly performing leader is drawn from a `ChaCha12Rng` seeded only by the round number (read: `crates/consensus/primary/src/consensus/leader_schedule.rs:215-231`).

**Why a leader cannot choose its contribution.**
BLS signing is deterministic, and for a given public key and message exactly one point in the subgroup verifies (the code relies on this, `epoch.rs:286-288`).
The bytes folded are the compressed re-encoding of the parsed point, so two encodings of one point cannot give two seeds (read: `seed_chain.rs:121`; `blst` 0.3.16 `src/lib.rs:1490-1496`).
The epoch, round and previous-record digest are fixed before the leader acts (read: `epoch.rs:236-245`).
So the leader holds no free input to the value it contributes (inferred).

**What a leader can still influence.**
The code accepts and documents one residual, which it calls last-actor bias: the committing leader can compute the seed its commit will produce before it broadcasts, and withhold or delay its header if it dislikes the result, losing that commit (read: `seed_chain.rs:20-27`; `output.rs:348-356`; `forks.rs:367-371`).
That is possible because the leader can compute its own signature at any time from the start of the epoch, and the previous chain value is known once the previous leader is committed, which is decided by the certificates of the round before the leader proposes (inferred from `bullshark.rs:195-214`, `:264-278`).
Reading the code turned up three further levers, all inferred and none tested:

- **Choosing whether its commit closes the epoch.**
  A header's timestamp has no lower bound beyond being later than its parents, and may lead the voter's clock by up to 250 ms by default (read: `handler.rs:1698-1712`, `:1425-1434`; `crates/config/src/network.rs:852`).
  The commit time is taken from the leader's timestamp (read: `output.rs:663-672`).
  A leader whose commit falls near the boundary can therefore date its header just before or just after it, deciding whether its own value or a later commit's value seeds the shuffle, without losing its commit.
- **Choosing which earlier leaders are folded.**
  A leader picks at least 2f+1 parents from the previous round.
  When an earlier leader lacked direct support, whether it is committed (and folded) before the current leader depends on a path existing between them (read: `bullshark.rs:416-433`).
  Parent choice can therefore add or remove a fold step.
- **Seeing its own commit's outputs before choosing its payload.**
  The leader signs and builds its header in the same step (read: `proposer.rs:454-477`), after the previous commit is known, so it knows every `PREVRANDAO` value and the within-round order of its commit before it fixes its own batches.

A related claim in the code is too strong.
The ordering comment says a proposer cannot evaluate the seed while it builds its header (read: `utils.rs:121-123`).
That holds for every proposer except the next leader: the leader of round L knows its own round-L signature in advance and, when it builds its round L-1 header, can usually predict the value after the round L-2 commit from the round L-2 leader certificate it already holds.
It can therefore grind its own round L-1 header digest to choose where its certificate sits within that round of its own commit (inferred, not tested).

**When a leader is skipped.**
If a round's leader has no certificate, or too little support, nothing is folded for that round and the chain keeps its last committed value (read: `bullshark.rs:256-278`, `:345-347`).
If a later committed leader is linked to the skipped one, the skipped leader is committed first and folded in round order (read: `bullshark.rs:416-433`, `:289-347`).
If it is never linked, its signature is never folded, although its certificate may still be executed inside a later sub-DAG (inferred).
Validators other than the leader cannot change a leader's contribution; by withholding support they can only delay its commit, or, if it is never linked, remove it (inferred).
A coalition holding k consecutive leader slots near the boundary has up to 2^k propose-or-withhold combinations, and so up to 2^k candidate shuffle seeds (inferred).

### F.2 What each user of the seed needs

A value is *predictable* if some party can compute it before the inputs it affects are fixed, and *biasable* if some party can choose between two or more outcomes.

| User | If the value is predictable in advance | If one validator can bias it | Who is harmed |
|---|---|---|---|
| Next-committee shuffle | Little direct harm. The committee for epoch N+3 is published when epoch N closes, about two epochs before it serves (read: `ConsensusRegistry.sol:1424-1425`), so knowing the seed a few rounds early adds nothing unless it can also be steered. | A validator that can choose among candidate seeds can pick the one that seats more of the validators it controls, or removes particular honest ones. Repeated over epochs this compounds toward a third of a committee (enough to stop progress) or two thirds (enough to break safety) (inferred). | The protocol, and so every user. |
| EVM `PREVRANDAO` | The committing leader knows every value its commit will produce before it chooses its own batches (F.1), so it can win any contract that settles a bet on `PREVRANDAO` in the same block, using its own transactions. Other users' transactions in that commit were fixed before the value became public (inferred). | One propose-or-withhold choice per commit, which the code accepts (read: `output.rs:348-356`). | Contracts that read `PREVRANDAO`, and their users. The code tells contracts not to rely on it alone (read: `output.rs:355-356`; `forks.rs:367-371`). |
| Order within a round | A proposer that could compute the sort key before fixing its header could grind its header digest to pick its place in the round, and so the execution order of its transactions. Today only the next leader can, for its own previous-round certificate (F.1). | Withholding re-draws the order of a whole commit, which is worth little. | Users whose transactions are ordered; the protocol only needs every node to derive the same order. |

The shuffle has the strictest requirement.
It is the only user whose bias turns into consensus power, and the effect carries from one committee into the next.
It consumes one value per epoch, which also makes it the user that can best afford a slower, stronger mechanism (inferred).

`PREVRANDAO` is consumed every block, but the code already disclaims it as an unbiasable source, as Ethereum's definition of the opcode does: each proposer has "1 bit of influence power per slot", and applications should use "future randomness with a reasonably high lookahead" (source: EIP-4399, final, created 2021-10-30, https://eips.ethereum.org/EIPS/eip-4399, opened 2026-12-03).
For `PREVRANDAO` a replacement must be no worse than today, not unbiasable.

The shuffle only changes membership when more validators are eligible than there are seats: if the pool is exactly the committee size, the shuffle only permutes it and the result is then sorted (read: `block.rs:1533-1534`, `:2222-2249`).
The genesis committee has 10 members (ran: `grep -c protocol_key chain-configs/mainnet/committee.yaml`).
Whether the mainnet pool exceeds the committee size today was not checked.

Whatever replaces the BLS signature must keep five properties that the current design relies on:

1. **Canonical.**
   Every honest node folds byte-identical inputs, or execution forks (read: `seed_chain.rs:10-13`, `:43-52`).
2. **Unique.**
   For a given validator, epoch and round there is exactly one acceptable contribution, so the contributor has no candidate set to search.
3. **Unpredictable to others.**
   Nobody but the contributor can compute a contribution before it is published (read: `seed_chain.rs:14-18`).
4. **Cheap to check.**
   Every voter checks every header's contribution before voting (F.1).
5. **Never blocks a proposal.**
   The input to the contribution must be available when the header is built (read: `epoch.rs:243-244`).

### F.3 Why a post-quantum signature cannot simply replace the seed signature

Two properties are easy to confuse here.
A signing algorithm is *deterministic* if an honest signer who runs it twice on the same key and message gets the same output.
A signature scheme is *unique* if the verifier accepts exactly one signature for each key and message, so that even the holder of the secret key cannot produce a second one.
For randomness the party to guard against is the signer itself, so the property that matters is uniqueness.
BLS has it: exactly one point in the subgroup satisfies the verification equation for a given key and message, which is why the code can say there is exactly one valid signature per `(key, message)` (read: `epoch.rs:286-288`).

None of the standardised post-quantum signature schemes is unique.

- **ML-DSA (FIPS 204, published 13 August 2024).**
  The default signing mode is "hedged": it mixes fresh randomness `rnd` into the private seed, and a fully deterministic mode with `rnd` set to zero is also permitted (source: FIPS 204 section 3.4, https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.204.pdf, opened 2026-12-03).
  The standard states that "The same verification algorithm will work to verify signatures produced by either variant" (FIPS 204 section 3.4).
  The per-signature seed is `H(K || rnd || μ)` with `K` a private value, and this is "the only difference" between the two modes (FIPS 204 section 6.2).
  A verifier cannot see `K`, so it cannot tell whether `rnd` was zero, and a signer can produce a different valid signature for each `rnd` it tries (inferred).
- **SLH-DSA (FIPS 205, published 13 August 2024).**
  The signer derives a randomiser `R` from either fresh randomness (the default, "hedged") or a public value (the deterministic mode), and places `R` at the start of the signature (source: FIPS 205 section 9.2, https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.205.pdf, opened 2026-12-03).
  Verification reads `R` back from the signature and hashes the message with it (FIPS 205 Algorithm 20, lines 5 and 8).
  Any `R` the signer picks therefore yields a valid signature (inferred).
- **FN-DSA (Falcon).**
  An IETF draft of May 2026 still calls FIPS 206 "forthcoming" and states that "FN-DSA only offers randomized signing" (source: draft-ietf-lamps-fn-dsa-certificates-00, 20 May 2026, section 9, https://datatracker.ietf.org/doc/html/draft-ietf-lamps-fn-dsa-certificates, opened 2026-12-03).
  Whether FIPS 206 has since been finalised was not verified here.

Strong unforgeability does not help.
FIPS 204 says ML-DSA is designed so that an adversary "cannot create any additional valid signatures" (FIPS 204 section 3.1), but that adversary does not hold the key.
The leader does.

So if the seed chain folded an ML-DSA, SLH-DSA or FN-DSA signature in place of the BLS one, the committing leader could sign its seed message many times and keep whichever signature gives the shuffle, `PREVRANDAO` values or ordering it prefers.
Today's single propose-or-withhold choice would become a search limited only by how many signatures the leader can make and fold in the time it has (inferred).
A protocol rule requiring the deterministic mode cannot be enforced, because no verifier can detect a breach (inferred from FIPS 204 sections 3.4 and 6.2).
Hashing the signature first changes nothing, and folding the public message instead of the signature removes the leader's contribution altogether.

The primitive that has the right property is a verifiable random function (VRF): a keyed function whose output comes with a proof, where "it is infeasible to find proofs for more than one VRF output" for a given input (source: RFC 9381 section 3.1, August 2023, https://www.rfc-editor.org/rfc/rfc9381.html, opened 2026-12-03).
RFC 9381 requires this to hold even when keys are generated maliciously (section 3.3).
A unique signature followed by a hash, which is how the seed chain uses BLS, behaves as a VRF.
The VRFs that RFC 9381 standardises use the P-256 and edwards25519 curves (section 5.5), so they fall to a quantum computer for the same reason BLS does.

### F.4 What an attacker who can forge BLS signatures gains from the randomness

This section takes an attacker who can recover a validator's BLS secret key from its public key, as a large enough quantum computer would allow, and looks only at the randomness; forged votes are covered elsewhere in this report.

**Uniqueness survives; secrecy does not.**
Even with the secret key there is exactly one valid seed signature per message, so the attacker gains no choice of value (inferred from F.3).
It gains knowledge.
Every input to the seed message is public once an epoch starts (read: `epoch.rs:260-267`), so one recovered key gives that validator's contribution for every round of the epoch.
All public keys are published, so an attacker able to recover them all knows every contribution in advance, and the epoch's future seed chain becomes a known function of which leaders end up committed (inferred).

**Prediction.**
Property 3 of F.2 is lost for that attacker.
It can know a block's `PREVRANDAO` before the block's transactions are fixed, and win any contract that bets on it.
If it also runs a validator, it can grind its own header digests to choose their place in each round, as only the next leader can today.
The horizon is one epoch, because the next epoch's messages bind a record that does not yet exist (inferred from `epoch.rs:265-267`), but BLS keys are long-lived, so one recovered key gives that horizon every epoch until it is replaced (inferred).
Past seeds are already public, so nothing is lost retroactively.

**Bias.**
Knowledge alone does not move the seed.
It does turn other capabilities into targeted bias.
Today a party who can make a leader miss its slot, by running that leader or by delaying its messages, does not know whether the miss helps it.
An attacker who can compute every candidate outcome in advance can pick which leaders to suppress near the end of an epoch to steer the shuffle, with up to 2^k outcomes for k leaders it can suppress (inferred).
If the attacker holds a validator's key it also inherits that validator's own propose-or-withhold choices, since it can act as that validator.
The validator's network identity offers no separate protection: its ed25519 network key is derived from a BLS signature made with the same key (read: `crates/config/src/keys.rs:600-608`).

### F.5 Options for a post-quantum randomness source

"Bias" below is compared with today's baseline: one propose-or-withhold choice per commit for the committing leader, plus the levers listed in F.1.

| Option | How it works | Relies on | Bias and withholding compared with today | Added to wire and registry | Change to this codebase | Maturity |
|---|---|---|---|---|---|---|
| A. Keep the BLS seed signature inside a hybrid | Headers keep the BLS seed signature and the fold is unchanged; a post-quantum signature takes over authentication elsewhere. | BLS pairings for secrecy; BLS uniqueness, which is algebraic and holds even for a quantum attacker (inferred). | Same as today against everyone. Against an attacker who can recover BLS keys, contributions become predictable (F.4). | Nothing new; keeps the 48-byte field, a registered BLS key per validator and a pairing check per header. | None. | Running on mainnet. |
| B. Per-validator hash-chain commitment | Each validator registers the tip of a hash chain; the header for round `r` reveals the chain value for position `r`, and a verifier checks it by hashing forward to the last value it accepted, as one-time password chains do (source: RFC 1760, February 1995, https://www.rfc-editor.org/rfc/rfc1760.html, opened 2026-12-03). The fold uses the revealed value in place of the signature. | Hash preimage and collision resistance only. | Same as today: the value is fixed at registration, so the leader keeps only its propose-or-withhold choice. Secret from everyone else, including a quantum attacker, unless the chain secret itself is stolen. | 32 bytes per header instead of 48; one 32-byte commitment per validator per commitment period, which must be registered under a post-quantum-safe authority. | New header field behind a fork gate; commitment storage and rotation; vote check becomes a hash; fold and all three users unchanged. | Hash chains are long established; their use as a consensus beacon here would be new design work. |
| C. Commit-reveal within the epoch | Each validator commits to a hash of a secret early in the epoch and reveals it late; the shuffle seed hashes all reveals. | Hashes only. | Worse: every validator who reveals late can withhold, so k colluding validators get 2^k outcomes rather than only the leaders near the boundary. Recovering a withheld value needs publicly verifiable secret sharing, for which no post-quantum scheme was checked here. Gives one value per epoch, so it cannot serve `PREVRANDAO` or ordering. | Two 32-byte values per validator per epoch. | Moderate; a second mechanism beside the seed chain. | Well known; Ethereum's RANDAO gives each proposer "1 bit of influence power per slot" (EIP-4399). |
| D. Seed from the committed DAG's digests | Fold the leader's header digest, or the sub-DAG digest, instead of a signature. | Hashes only. | Much worse: header digests cover proposer-chosen fields, so a proposer can try as many variants as it can hash, and the leader can also vary its parent set. The code moved off exactly this for `PREVRANDAO` and ordering for that reason (read: `forks.rs:319-328`, `:593-598`; `utils.rs:81-85`). | None. | Small. | Rejected by the codebase's own history. |
| E. Lattice-based VRF | Replace the BLS seed signature with a VRF output and proof under a lattice key. | Module-SIS and Module-LWE for LB-VRF (source: ePrint 2020/1222, FC 2021, revised 2021-03-25, https://eprint.iacr.org/2020/1222, opened 2026-12-03). | Same as today if uniqueness holds. | LB-VRF: 84-byte value and a proof of about 5 KB per evaluation, against 48 bytes today; a VRF public key per validator. | Smallest protocol change (same header slot), but a new cryptographic dependency. | Research only. LB-VRF is "few-time": outputs per key are limited (ePrint 2020/1222). LaV is long-term and claims the shortest outputs among such proposals, with no sizes in its abstract (source: ePrint 2022/141, CRYPTO 2023, revised 2023-09-01, https://eprint.iacr.org/2022/141, opened 2026-12-03). A hash-based VRF, X-VRF (ePrint 2021/302, ESORICS 2022), had its uniqueness broken by a maliciously built key (source: Bodaghi and Safavi-Naini, "Breaking X-VRF", FC 2024 preproceedings, https://fc24.ifca.ai/preproceedings/213.pdf, opened 2026-12-03). No standard was found. |
| F. Combine B with A during the transition | Headers carry both the BLS seed signature and the hash-chain value, and the fold hashes both. | Unpredictable if either part is; unique because both parts are (inferred). | Same as today against everyone; against a quantum attacker the hash-chain part keeps contributions secret. | 80 bytes per header plus the commitment. | As B, plus keeping A until BLS is retired. | As B. |

A further combination would pass the closing seed through a verifiable delay function, which "requires a specified number of sequential steps to evaluate" (source: Boneh, Bonneau, Bünz and Fisch, ePrint 2018/601, CRYPTO 2018, https://eprint.iacr.org/2018/601, opened 2026-12-03), so the closing leader could not evaluate the shuffle seed before it must broadcast.
That would remove a bias that exists today regardless of quantum computers; the post-quantum status of practical delay functions was not checked here.

### F.6 Recommendation

**Recommendation:** replace the BLS seed signature with a per-validator, round-indexed hash-chain commitment (option B), introduced first alongside the BLS signature (option F), with the BLS part dropped from the fold when BLS is retired.

Reasoning:

- It depends only on hash functions, which this report treats as the quantum-resistant part of the design.
- It keeps today's bias exactly: the contribution is fixed before the epoch, so the leader can still only propose or withhold.
  It neither fixes nor worsens the last-actor residual the code already accepts.
- It is smaller on the wire than today (32 bytes against 48), cheaper to check (a hash against a pairing), and leaves the fold, the root and all three users as they are.
- A lattice VRF would be a closer drop-in, but it adds kilobytes per header, has no standard, and a related construction has already lost its uniqueness to a malformed key.
- Running B beside the BLS signature first means a mistake in the new mechanism cannot make the seed weaker than today.

Open design questions:

1. **Where the commitment lives.**
   In the `ConsensusRegistry`, set by a transaction signed with the validator's post-quantum key, or inside the DAG and the epoch record.
   Either way it must be fixed before its epoch starts, authenticated by something a quantum attacker cannot forge, and reachable by a node that syncs from epoch records alone.
2. **Indexing and length.**
   Indexing by round stops a validator from shifting its value by skipping headers, but a verifier that missed many rounds must hash across the gap, and the number of rounds per epoch has no fixed bound.
   A Merkle tree of per-round values gives logarithmic proofs in any order at the cost of larger reveals.
   Every hash step should be domain-separated by validator, epoch and position.
3. **Rotation.**
   One chain per epoch keeps chains short and limits what a stolen chain secret reveals; a longer period means fewer registrations.
4. **Backup and restore.**
   Deriving each epoch's chain from the validator's long-term post-quantum secret key through a key-derivation function means a node restored from backup regenerates the same chain.
   Revealing a value twice is harmless, so a restored or duplicated node cannot equivocate on its seed.
   The cost is that whoever steals that key can compute all future chain values, which is no worse than a stolen BLS key today.
5. **Fallback when a value is withheld or lost.**
   A validator that cannot reveal cannot have its headers certified, so it drops out until a new commitment takes effect; the seed then simply skips its contribution, as it does for a missed leader today.
   The delay before a replacement commitment takes effect needs to be set.
6. **Registration timing.**
   The first commit of an epoch folds onto a public constant root, so a commitment registered after the leader schedule is known lets its owner aim that first value.
   Registering before the schedule is fixed would close this.
   Rooting each epoch in the previous epoch's closing seed would too, but the code deliberately keeps every node-local input out of the root (read: `seed_chain.rs:63-80`), so that change needs the same care.
7. **Whether to address last-actor bias at the same time.**
   The levers in F.1 are classical and independent of this change; a delay function or a longer lookahead for the shuffle would be separate work.

### Not verified (Part F)

- How often the levers in F.1 can be used in practice (timestamp choice near the boundary, parent selection, the next leader grinding its previous-round header).
  They are read from the code and reasoned about, not tested.
- Whether the mainnet eligible pool exceeds the committee size, which is what gives the shuffle seed any effect on membership.
- The current publication status of FIPS 206 (FN-DSA) after May 2026.
- LaV's proof and key sizes, and whether any post-quantum VRF or publicly verifiable secret-sharing scheme has been standardised or audited.
- Whether practical delay functions exist that are secure against quantum attackers.
- The release binaries' actual build features; the release script's checks were read, not the published images.

## Appendix. Benchmark source and commands

The benchmark is a standalone Cargo crate with its own workspace, kept in `research/evidence/signature-benchmark-2026-12-03/` with its lockfile, the output of every run and the two scripts.
The runs reported in E.2 used this source under an earlier package name; the renamed build was checked to run and to reproduce the Falcon-512 rows within 4 %.
The Part C and E.2 arithmetic was done with the two Python scripts in that directory (`scripts/calc.py` and `scripts/consolidate.py`); they implement the formulas stated in C.1 and E.2.3.

Commands, from the crate's directory:

```
cargo build --release
taskset -c 6 ./target/release/pq-sig-bench        # every scheme on one core (P1, P2); P3 used taskset -c 11
taskset -c 6 ./target/release/pq-sig-bench bls    # one family only: bls, mldsa, falcon or slh
./target/release/pq-sig-bench bls                 # unpinned: blst uses its thread pool
./target/release/sizes                            # BCS and signer-bitmap sizes (B.1, C.1)
```

The directory's `README.md` lists each file.

## Not verified (Parts A to E)

- **The actual mainnet round time.** Every per-second and per-day figure assumes 350 ms rounds, the fastest the parameters allow (B.4).
  At one round per second they fall to 35 %.
- **Gossip duplication.** Received traffic counts one copy of each message; the gossip layer's real multiplier was not measured (C.1).
- **The header size** used in the gossip-limit check is estimated from the field list, not serialised (C.5).
  The conclusion does not depend on it, because the signature material alone exceeds 12,000 bytes.
- **That each validator verifies each certificate exactly once.** No verification cache or skipped path was looked for beyond the lines cited in C.1.
- **The epoch length on the running network.** 21,600 seconds is the genesis default in the code (B.4); the deployed value was not checked.
- **The gas schedule of the node's EVM.** Registry costs assume post-Berlin rules (C.4).
- **FIPS status of ML-DSA in AWS-LC.** Whether ML-DSA is an approved algorithm inside a validated AWS-LC module needs the module's Security Policy, which was not opened (E.1).
- **Constant-time behaviour** of `aws-lc-rs` and `libcrux-ml-dsa` ML-DSA, and of `blst`, was not checked (E.1).
- **Falcon.** Sizes come from the Falcon submission's site; FIPS 206 is not final, and its sizes and secret-key encoding may differ (A.2).
- **NIST SP 800-208**, the guidance for stateful hash-based signatures, was not opened (Recommendation, point 4).
- **Hybrid key exchange on the node's transport.** That the QUIC transport already negotiates X25519MLKEM768 through rustls with `aws-lc-rs` was not checked in this note (D.3); `research/crypto-inventory.md`, Part C, section C.3, confirms it separately.
- **Ethereum.** Its validator count, how its XMSS variant handles key state, and the cost of its proof-based aggregation were not examined (Recommendation, point 5).
- **Benchmark limits.** The host was shared and its clock not fixed, so single figures carry about ±30 %.
  Mean signing time was not measured, only median and p95.
  No ARM machine and no validator-class server was measured.
  The multi-threaded `blst` figure comes from one run on a loaded host (E.2).
