# Feasibility of hybrid validator signatures in the v1.0.0 codebase

**Internal.** Candid working assessment; not for publication as written.

Date: 3 December 2026.
Code: telcoin-network tag `v1.0.0`, commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`, contracts submodule at `8ee062a`.
Paths below are relative to the repository root at that commit.

**Method.**
The Rust node was read at the definition sites of every signed object and at every non-test sign and verify call site, and the reach of the BLS types was counted with a script that skips test directories and in-file test modules.
Message limits, storage retention, the epoch-record chain and the sync paths were read where they decide what a hybrid scheme would cost or protect.
Estimates are engineering judgement from that reading, not from writing or building any of the change.

Evidence tags: **read** (lines opened today), **ran** (a command whose output was seen), **inferred** (reasoning from those), **not verified**.

ML-DSA-65 sizes used throughout (FIPS 204, the post-quantum signature standard): public key 1,952 bytes, signature 3,309 bytes.
ML-DSA signatures do not aggregate, and a key can produce many valid signatures for one message.
These three facts are taken as given for this assessment; they were not re-checked against the standard here.

# Part A: the node

## A1. Where BLS lives in the node today

### The scheme

- The node uses `blst` in its `min_sig` form: signatures are 48-byte G1 points and public keys 96-byte G2 points (read: `crates/types/src/crypto/bls_keypair.rs:4`, `crates/types/src/crypto/bls_signature.rs:87-90`, `crates/types/src/crypto/bls_public_key.rs:94,100`).
- The strategy document's table gives BLS as a 48-byte key and a 96-byte signature, which is the other variant.
  For this network the BLS share of a hybrid certificate is 48 bytes, not 96 (inferred).
- Every signature uses one domain tag, `BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_` (read: `bls_keypair.rs:27`).
  Separation between message kinds comes from a 3-byte intent prefix whose scopes are proof of possession 0, epoch boundary 1, consensus digest 2, system message 3, epoch-close seed 4 (read: `crates/types/src/crypto/intent.rs:59-67`).
- The certificate quorum is `floor(2n/3)+1` (read: `crates/types/src/committee.rs:1197-1199`), so 7 of 10 and 34 of 50.
- The mainnet genesis committee has 10 members (ran: `grep -c protocol_key chain-configs/mainnet/committee.yaml` returned 10).

### Signed objects

"In digest" means the signature bytes are part of some hash that other data commits to.
"Persisted" says where the signature survives on disk.

| Object | Type and signature field | Signed message | Signer (call site) | Verifier (call site) | Signature in a digest? | Persisted, and for how long |
|---|---|---|---|---|---|---|
| Vote | `Vote.signature: BlsSignature` (`crates/types/src/primary/vote.rs:14-27`) | intent(scope 2) ‖ header digest (`vote.rs:36-39`) | certifier, `Vote::new` (`crates/consensus/primary/src/certifier.rs:383`) | vote aggregator, per vote (`crates/consensus/primary/src/aggregators/votes.rs:47-55`) | No | Not stored: the `Votes` table (cleared every epoch, `crates/storage/src/lib.rs:123`) keeps `VoteInfo`, which is epoch, round and vote digest only (`vote.rs:162-168`) |
| Certificate | one aggregate `BlsSignature` inside `SignatureVerificationState`, plus a signer bitmap (`crates/types/src/primary/certificate.rs:29-38,442-459`) | same message as the votes; the certificate digest is the header digest (`certificate.rs:483-489`) | aggregator builds it from verified votes (`votes.rs:61-72`, `certificate.rs:147-155`) | gossip receive (`crates/consensus/primary/src/network/handler.rs:636`), fetch and catch-up (`crates/consensus/primary/src/state_sync/cert_validator.rs:114-128`), core check (`certificate.rs:225-292`) | No | `Certificates` table, cleared every epoch (`lib.rs:124,127`); every certificate is also appended to a per-epoch certificate pack (`crates/consensus/primary/src/consensus/state.rs:734-736`) that nothing reads back (`crates/storage/src/certificate_pack.rs:6-7`); committed sub-DAGs keep headers only (`crates/types/src/primary/output.rs:418-420,448-451`) |
| Header seed signature | `HeaderInner.seed_signature: BlsSignature` (`crates/types/src/primary/header.rs:42-54`) | intent(scope 4) ‖ (epoch, round, prior epoch-record digest) (`crates/types/src/primary/epoch.rs:260-296`) | proposer (`crates/consensus/primary/src/proposer.rs:454-475`) | voter before voting (`handler.rs:1555-1576`) | **Yes**: in the header digest, so under every vote and certificate (`header.rs:47-49,623-627`); folded into the epoch seed chain at each commit (`crates/types/src/primary/seed_chain.rs:115`, `crates/consensus/primary/src/consensus/utils.rs:102-104`) | Durable: inside every header in the consensus chain packs |
| Consensus result | `ConsensusResult.signature` (`crates/types/src/primary/block.rs:122-139`) | intent(scope 2) ‖ blake3(epoch, round, number, header hash) (`block.rs:153-165`) | executor subscriber after each output (`crates/consensus/executor/src/subscriber.rs:896-900`) | gossip receive; accepted at `n/3+1` individual signers (`handler.rs:709-771`) | No | In memory only (tally map in the handler) (read: `handler.rs:748-754,782-783`) |
| Epoch vote | `EpochVote.signature` (`epoch.rs:169-182`) | intent(scope 1) ‖ epoch-record digest (`epoch.rs:50-57`) | node manager (`crates/node/src/manager/epoch_votes.rs:707,736,901`) | gossip receive (`handler.rs:904-916`, via `epoch.rs:187-193`) | No | Not stored as votes; aggregated into the epoch certificate |
| Epoch certificate | `EpochCertificate.signature`: one aggregate plus bitmap; no epoch field (`epoch.rs:200-211`) | as the epoch vote | aggregated by each node (`epoch_votes.rs:88-110`) | `verify_with_cert`, `2n/3+1` of the record's own committee (`epoch.rs:60-111`), on every accept path (`crates/storage/src/epoch_records.rs:401-417`) | No | `EpochRecordDb`, permanently (no prune path found by grep in `epoch_records.rs`) |
| Proof of possession | `BlsSignature` over intent(scope 0) ‖ compressed key(96) ‖ address(20) (`bls_signature.rs:198-214`) | as stated | `KeyConfig::generate_proof_of_possession_bls` (`crates/config/src/keys.rs:593-599`), exported by the key tool (`crates/telcoin-network-cli/src/keytool/export_staking_args.rs:61-79`) | on chain, via the BLS precompile (`crates/tn-reth/src/evm/bls_precompile/mod.rs:284`) | No | Contract state (Part B) |
| Node record | `NodeRecord.signature: BlsSignature` plus an ed25519 co-signature (`crates/node-record/src/record.rs:11-34`) | domain label ‖ network info (`record.rs:139-146`) | the node, for peer discovery | peers (`record.rs:281`) | No | Peer-record store (`KadRecords`, `lib.rs:138-141`) |
| Network keys (not a signature) | ed25519 keypairs derived as blake3(BLS signature over a seed string) (`keys.rs:601-609`) | n/a | derived at startup, never stored (`keys.rs:250-254,415-416`) | libp2p identity | n/a | Not stored |

Three facts from this table shape everything below.

1. **No consensus signature is inside a digest except the seed signature** (read: `certificate.rs:486-488`, `epoch.rs:43-47`, `block.rs:153-165`).
   Adding a second signature to votes, certificates, epoch votes, epoch certificates or consensus results changes no hash that anything commits to (inferred).
   This is what makes the non-unique ML-DSA signature harmless in those places.
2. **Certificates are not durable consensus data.**
   The epoch tables are cleared each epoch, the certificate pack is write-only, and the committed chain stores headers without certificates (read: rows above).
   Post-quantum certificate signatures can therefore be dropped once an epoch closes without weakening anything a syncing node checks today (inferred).
3. **The BLS secret is the root of every node identity.**
   The authority id is blake3 of the BLS public key (`committee.rs:296-301`), the committee map is keyed by it (`committee.rs:345`), and the libp2p keys are derived from a BLS signature (`keys.rs:601-609`).
   A post-quantum key must be generated independently: deriving it from the BLS key the way network keys are derived would hand it to anyone who recovers the BLS key (inferred).

### How far the concrete types reach

- A script over `git ls-files 'crates/*.rs'` that skips test directories, `test-utils` crates, benches and everything after a top-level `mod test` or `mod tests` counted 1,183 occurrences of the BLS type names (`BlsSignature`, `BlsPublicKey`, `BlsAggregateSignature`, `BlsKeypair`, `BlsSigner`, `BlsPublicKeyBytes`) in 78 files (ran).
  Including tests, `git grep -c` gives 1,895 occurrences in 138 files (ran).
- By type, non-test: `BlsPublicKey` 896, `BlsSignature` 108, `BlsAggregateSignature` 20, `BlsSigner` 13 (ran).
  By crate, non-test: network-libp2p 315, types 227, node 179, consensus/primary 167, consensus/worker 77, config 72, tn-reth 40, storage 33, node-record 31, others under 15 (ran).
- `blst` is imported in three files of `crates/types/src/crypto/` and in the BLS precompile only (ran: `git grep -l 'blst::'`, plus one integration test).
- Most of the reach is the public key used as an identity: peer maps, dial lists, committee keys.
  If the BLS key stays the validator's identity and the post-quantum key becomes an attribute of an authority, those 896 sites do not change (inferred).
  The signature types (108 and 20 sites) are what a hybrid scheme touches.
- Two spot checks support this: the worker crate names `BlsPublicKey` 106 times and `BlsKeypair` 6 times but no signature type, and the networking crate names the signature types 4 times in all, tests included (ran: `grep -rho` over `crates/consensus/worker/src` and `crates/network-libp2p/src`).

### Is signing behind a trait that could carry a second scheme?

Partly.
- `BlsSigner` (`crates/types/src/crypto/mod.rs:271-288`) is the seam meant for an enclave or signing service; production signing goes through it (`KeyConfig` implements it, `keys.rs:612-620`).
  It returns the concrete `BlsSignature` and exposes `public_key() -> BlsPublicKey`, so it cannot return a second signature as written.
- `Signer` (`mod.rs:253-256`) and `ProtocolSignature` (`bls_signature.rs:218-235`) also return or take concrete BLS types.
  The module comment says the aliases make the scheme swappable (`mod.rs:1-8`); for signatures they do not (read).
- Two production paths bypass `BlsSigner` and sign with the keypair directly: the proof of possession (`keys.rs:597-598`) and network-key derivation (`keys.rs:605`).
- Verdict: a second trait (or a widened one) is needed, but the call sites that request consensus signatures are few: `Vote::new`, `EpochRecord::sign_vote`, `EpochSeedMessage::sign`, and the subscriber's consensus result (read: rows above).

## A2. Work items

### Effort scale

One engineer-week is one experienced engineer on the codebase for five working days, including tests and review fixes.
**S** is under one engineer-week, **M** one to three, **L** three to eight, **XL** more than eight.
What drives each estimate is stated with it.
None of them includes an external audit, a testnet rehearsal or the contract work in Part B.

### How a change crosses the upgrade boundary today

The code already ships three wire layouts chosen by epoch, and the pattern fits most of what a hybrid scheme needs.

- `Header` has no serde derives; one borrowed view writes the fields, and it writes `seed_signature` and `created_at_millis` only when their fork is active for the header's own epoch (read: `header.rs:13-20,282-329`).
  The decoder reads the epoch first and then decides whether the gated fields follow (read: `header.rs:372-405`).
  The digest preimage is the wire bytes by construction (read: `header.rs:623-627`).
- `CommittedSubDag` and `Committee` use the same technique (read: `output.rs:410-415`, `committee.rs:336-341`).
- Fork points are compile-time constants.
  Adiri builds have real fork epochs; every other build treats each fork as active from genesis, and the comparison helper is compiled only for `adiri` and `test-utils` (read: `crates/types/src/forks.rs:244-293`).
- The rollout rule is written down: ship the gate-capable build with the constant at `Epoch::MAX` (dormant), then arm it at least 8 epochs ahead, and every validator, observer and RPC node must run the armed build before the epoch-closing block before the fork (read: `forks.rs:940-955`).
  A constant that differs between binaries "has no other in-protocol detection" than the startup log of the fork schedule (read: `forks.rs:946-948`).

The pattern fits any object whose epoch is decoded before the gated field: `Vote` (epoch is its third field, `vote.rs:14-27`), `EpochVote` and `ConsensusResult` (epoch first, `epoch.rs:170-182`, `block.rs:124-139`), `EpochRecord` (epoch first, `epoch.rs:22-39`) and `Certificate` (its header, which carries the epoch, comes first, `certificate.rs:29-38`) (read).
It does not fit `EpochCertificate`, which has no epoch field (read: `epoch.rs:200-211`); that one needs a sibling type (item 4).
Today `Vote`, `Certificate`, `EpochRecord`, `EpochVote`, `EpochCertificate` and `ConsensusResult` all use plain serde derives (read: `vote.rs:13`, `certificate.rs:27-28`, `epoch.rs:21,169,200`, `block.rs:123`), so each needs the hand-written treatment `Header` has.

### Item 0. A mainnet fork gate

- **Change.** Add a hybrid-signature fork constant and `hybrid_signatures_active(epoch)` beside the existing gates, with a mainnet value (the first mainnet fork that is not active from genesis), the `test-utils` environment override the other gates have (`forks.rs:295-316`), and an entry in the fork schedule the node logs at startup (`crates/telcoin-network-cli/src/node.rs:242-266`).
- **Compatibility.** This is the pattern itself; the new part is a mainnet build with a dormant gate.
  Every existing gate is active from genesis on mainnet (read: `forks.rs:259-260,283-293,956-957`), so no mainnet fork has yet gone through the dormant-then-armed sequence.
- **Tests.** The existing override mechanism lets end-to-end tests pin the fork epoch per process.
- **Effort.** S.
- **Risk.** Operational: a fleet member on the old binary at the fork epoch diverges and nothing in the protocol detects the mismatch beforehand.
  A protocol-level signal (for example an on-chain version a validator must report before the fork arms) would be new work and is not counted here.

### Item 1. A second key type and a signing interface that returns both

- **Change.** Add `PqPublicKey`, `PqSignature` and a private-key wrapper in `crates/types/src/crypto/`, with serde that writes raw bytes (as `BlsSignature` does, `bls_signature.rs:291-301`), base58 for human-readable formats, and a redacting `Debug` like `BlsKeypair`'s (`bls_keypair.rs:9-25`).
  Reuse the intent prefix so both schemes sign the same bytes for a given message.
  Add a signing trait that returns the pair (or a `request_pq_signature` method beside `request_signature_direct` on `BlsSigner`, `mod.rs:273-288`) and implement it for `KeyConfig`.
- **Files and types.** `crates/types/src/crypto/{mod.rs,new pq module}`, `crates/config/src/keys.rs`, the test signers that implement `BlsSigner` (for example `crates/storage/src/epoch_records.rs:3015`, `crates/telcoin-network-cli/src/db.rs:4219`).
- **A size consequence.** `ConsensusResult`, `EpochVote` and `SignatureVerificationState` derive `Copy` today (read: `block.rs:123`, `epoch.rs:169`, `certificate.rs:441`).
  A 3,309-byte field makes `Copy` a hidden 3 KB memcpy at every use; dropping `Copy` ripples into every site that relies on it.
  This is a mechanical but wide part of items 2 to 5 (inferred).
- **Tests.** Known-answer vectors from the chosen library, round-trip serde in bcs and YAML, sign and verify across the intent scopes, and a test that the signature is not compared by bytes anywhere it is used as an identity.
- **Effort.** M (one to three weeks).
  Driven by choosing and wrapping a library, not by the types themselves, which are small.
- **Risk.** Library maturity and side-channel behaviour of the signing code on validator hardware.
  The candidate crates and their status are an open decision (A5) and were not assessed here.

### Item 2. Votes carrying a second signature

- **Change.** `Vote` gains a `pq_signature` written only when the fork is active for the vote's epoch.
  `Vote::new` requests both signatures (`vote.rs:31-48`).
  The aggregator verifies both before counting a vote (`aggregators/votes.rs:47-55`) and keeps the PQ signature with the BLS one in `verified_votes` (`votes.rs:61`).
- **Compatibility.** Fits the header pattern: the epoch is decoded before the signature.
  Votes travel as RPC responses (`crates/consensus/primary/src/network/message.rs:228-231`), so the extra 3.3 KB is far inside the 1 MiB default request-response limit (read: `crates/config/src/network.rs:739`).
- **Tests.** Wire round trip on both sides of the gate, rejection of a vote with a valid BLS and invalid PQ signature and the reverse, a golden vector for the new layout.
- **Effort.** S.
  The struct, constructor and one verification site are small; the custom serde follows `Header`.
- **Risk.** Signing latency in the certifier's vote path; ML-DSA signing time on validator hardware was not measured here.

### Item 3. Certificates carrying a quorum of individual post-quantum signatures

- **Change.**
  - Wire layout: after the existing fields, when the fork is active for the header's epoch, a list of PQ signatures in signer-bitmap order.
    The bitmap already names the signers (`certificate.rs:35-37`), so no per-signature index is needed.
  - Construction: `new_internal` today pairs keys and BLS signatures in a `BTreeMap` and drops duplicates (`certificate.rs:96-164`); it must carry the PQ signature in the same entry so the list stays aligned with the bitmap.
  - Verification state: `SignatureVerificationState` holds one BLS signature in every variant and is part of the serialized certificate (read: `certificate.rs:33-34,441-459`).
    It needs a redesign so "verified" covers both schemes, and so the indirect path (`cert_validator.rs:314-324`) and the fetched path (`certificate.rs:472-481`) carry the PQ list unchanged.
  - Verification: `verify_signature` (`certificate.rs:269-292`) does one BLS aggregate check, then one ML-DSA check per signer.
    Cheap checks first: the BLS aggregate and the quorum count reject garbage before any ML-DSA work.
- **Where verification runs.** Gossip receive (`handler.rs:636`), certificate fetch and catch-up on the blocking pool in chunks of 50 (`cert_validator.rs:326-363`, `network.rs:854-855`), and the aggregator's own certificate (`votes.rs:85-86`).
  Catch-up verifies only certificates that are not parents of another fetched certificate, plus every 50th round (read: `cert_validator.rs:298-312`).
  That shortcut stays sound for a hybrid scheme because a child's header digest commits to its parents' digests (inferred).
- **Verification load (inferred from the code, per-signature cost not measured).**
  Each node verifies every certificate of a round: 10 × 7 = 70 ML-DSA verifications per round at committee size 10, 50 × 34 = 1,700 at 50.
  Mainnet headers are paced between 350 ms and 1 s (read: `chain-configs/mainnet/parameters.yaml`, `min_header_delay`, `max_header_delay`), so roughly 1 to 3 rounds per second: 70 to 210 verifications per second at 10, 1,700 to 5,100 at 50.
  A benchmark on validator hardware is needed before committing to committee size 50.
- **Can the signatures be dropped after commit?** Yes, and the code already does so for BLS (A1).
  Committed sub-DAGs keep headers only, epoch tables are cleared, and nothing reads the certificate pack.
  The one change needed is to strip PQ signatures before `certificate_pack.try_save` (`consensus/state.rs:734-736`), or the archive grows by about 0.24 MB per round at size 10 (20 to 62 GB a day) and 5.7 MB per round at size 50 (0.5 to 1.5 TB a day) (inferred from the sizes in item 9).
- **Compatibility.** Fits the header pattern via a hand-written `Certificate` serde.
  Message limits do not fit; see item 9.
- **Tests.** Golden vectors (none exist for certificates today, A1), a mixed-epoch certificate vector across the boundary, catch-up with forged PQ signatures on leaves and on parents, a property test that the PQ list stays aligned with the bitmap under duplicate and unknown votes, and an end-to-end epoch-boundary test with the fork armed mid-run.
- **Effort.** L (three to eight weeks).
  Driven by the verification-state redesign, the custom serde, and performance work on gossip and verification.
- **Risk.** Bandwidth and verification time at larger committees, and a new cost asymmetry: after BLS is broken, a message with a valid BLS aggregate and invalid PQ signatures costs a receiver up to a quorum of ML-DSA verifications before rejection.

### Item 4. Epoch records and their certificates

- **Change.**
  - `EpochRecord` gains `committee_pq` and `next_committee_pq`, parallel to the existing BLS key vectors (`epoch.rs:25-29`), written only for records whose epoch is at or after the fork.
    The record digest is blake3 over the encoding (`epoch.rs:43-47`), so the keys become part of what the record's signers attest.
    `committee_compatible` (`epoch.rs:145-162`) must check the pairs, not only the BLS keys.
  - `EpochVote` gains a gated `pq_signature`; its epoch is the first field.
  - `EpochCertificate` cannot be gated in place (no epoch field), so a sibling `EpochPqCertificate { epoch_hash, signatures, signed_authorities }` is the clean choice, stored in its own log in `EpochRecordDb` and returned beside the BLS certificate by the `EpochRecord` request (`message.rs:79`, `message.rs:237`).
  - Aggregation (`epoch_votes.rs:88-110`) collects the PQ list; `verify_with_cert` (`epoch.rs:60-90`) gains a PQ quorum check for fork-active records; `validate_record_against_anchor` (`epoch_records.rs:401-417`) applies it on every accept path.
- **Sizes.** At committee size 50 the two PQ key vectors add about 195 KB to a record, and the PQ certificate about 112.5 KB (inferred: 1,952 and 3,309 bytes times 50 and 34).
  Records are fetched by request, not gossiped (the vote carries only the hash, `epoch.rs:173-175`), so this fits the 1 MiB limit.
  One record per epoch makes storage negligible.
- **Compatibility.** Fits the header pattern for the record and the vote.
  `EpochRecordDb` is a versioned pack format (`EPOCH_PACK_VERSION`, `epoch_records.rs:55`); a new log is a format change that the storage crate's rules require to be versioned and migrated or refused (read: `crates/storage/CLAUDE.md`, "Formats and backends").
  The export bundle that `db load-state` checks against the genesis committee (read: `crates/telcoin-network-cli/src/db.rs:1617-1625`) must carry the PQ certificates too.
- **Tests.** Record digest vectors before and after the gate, a chain walk across the fork epoch, rejection of a fork-epoch record whose PQ keys disagree with the previous record's `next_committee_pq`, and a storage migration test.
- **Effort.** L at the low end (three to five weeks).
  Driven by `EpochRecordDb` (an actor with recovery invariants, about 6,300 lines) and by the anchoring rules in A3.
- **Risk.** This is the object a new node trusts, so a bug here breaks the chain of trust for every later node.

### Item 5. Consensus results

- **Change.** `ConsensusResult` gains a gated `pq_signature`; the subscriber signs both (`subscriber.rs:896-900`); the handler verifies both before counting (`handler.rs:762-766`).
- **Threshold.** A result is accepted once `n/3+1` committee members have signed it (read: `handler.rs:769-771`).
  That is safe while the DAG's certificates cannot be forged, because honest members then commit the same outputs.
  If certificates stay BLS-only (stage 1 in A4), an attacker who can forge them can feed honest members different DAGs, and two conflicting results can each collect `n/3+1` honest signatures (inferred).
  So in a stage where only results and records are hybrid, a node anchoring on results must require `2n/3+1` PQ signers, or treat results as hints and anchor on epoch records only.
- **Sizes.** About 3.5 KB per result, under the 12,000-byte gossip cap (inferred from `block.rs:124-139` plus 3,309 bytes).
- **Compatibility.** Fits the header pattern (epoch first); drops `Copy` (item 1).
- **Tests.** Tally behaviour under the equivocation cap (`handler.rs:772-790`) with the larger message, threshold tests on both sides of the fork.
- **Effort.** S to M (one to two weeks), mostly the threshold change and its effect on how quickly observers follow the tip.
- **Risk.** Raising the threshold slows observer and RPC nodes when members are offline.

### Item 6. The committee carrying a second public key, and the configuration files

- **Change.**
  - `AuthorityInner` holds the BLS key and execution address with derived serde (read: `committee.rs:266-273`); it gains a PQ public key.
    The BLS key stays the identity: the authority id stays blake3 of it (`committee.rs:296-301`) and the committee map stays keyed by it (`committee.rs:345`), so peer maps, dial lists and the 896 non-test `BlsPublicKey` sites (A1) do not change (inferred).
  - `Committee` already has an epoch-gated binary layout (`committee.rs:336-341,500`); a hybrid layout is a third arm of the same code.
  - The node builds each epoch's committee from the registry: `getCommitteeValidators(epoch)` and `getCommitteeBlsPubkeys(epoch)` at the epoch's start block (read: `crates/tn-reth/src/env/epoch.rs:282-291`, `470-482`).
    It needs a matching read of the committee's PQ keys, in the same pinned-state batch so both key sets derive from one block.
- **Interface needed from the registry (Part B).** A view returning the committee's PQ public keys for an epoch, ordered like `getCommitteeBlsPubkeys`, and a guarantee that every key it returns passed a PQ proof of possession at registration.
- **Configuration files.** `chain-configs/mainnet/committee.yaml` is the genesis committee, embedded in the binary (read: `crates/types/src/genesis.rs:149`) and written to the datadir only if missing (read: `crates/config/src/node.rs:184-188`).
  It should stay BLS-only: genesis is history, and changing it would change nothing a running node checks.
  The fork-epoch PQ anchor is a new embedded file, described in A3.
- **Tests.** Committee golden vectors for the third layout (the existing ones are `committee.rs:1921-2007`), a registry read across the fork epoch, a committee with a member whose PQ key is missing or does not decode.
- **Effort.** M on the node side (two to three weeks).
  Driven by the committee serde arm and the registry read path; the contract is Part B.
- **Risk.** What happens at the fork epoch to a validator with no registered PQ key is an open decision (A5) that this code must implement exactly.

### Item 7. Key generation, key files, passphrase and the hardware-module hook

- **Today.** One secret, the BLS key, generated from the OS random source (read: `keys.rs:474-484`) and stored either wrapped as `bls.kw` (AES-256-GCM-SIV under a PBKDF2-HMAC-SHA256 key at 1,000,000 rounds) or in cleartext as `bls.key` (read: `keys.rs:19,39,351-425`).
  The passphrase comes from `TN_BLS_PASSPHRASE`, a systemd credential, stdin or a prompt (read: `crates/telcoin-network-cli/src/passphrase.rs:20-45`).
  The network keys are derived from it and never stored (read: `keys.rs:250-254,601-609`).
- **Change.**
  - A second wrapped file (for example `pq.kw`, and a cleartext twin only where `bls.key` is allowed) using the same wrapping code with its own salt and nonce, and the same passphrase source.
    Storing the 32-byte key-generation seed rather than the expanded secret keeps the file the size of today's; whether the chosen library supports seed-based key generation was not verified.
  - The PQ key must be generated from fresh randomness, never derived from the BLS key (A1, fact 3).
  - `keytool generate validator|observer` (`crates/telcoin-network-cli/src/keytool/mod.rs:97-103`) creates both keys for new validators.
    Launched validators already have a BLS key and an on-chain identity, so they need a separate command that adds a PQ key to an existing datadir and refuses to overwrite one.
  - `node-info.yaml` and `export-staking-args` carry the BLS key and proof of possession today (read: `export_staking_args.rs:35-79`); they gain the PQ public key and PQ proof of possession in whatever form Part B's registration call takes.
  - Startup: at or after the fork epoch, a committee member without a loadable PQ key cannot sign votes; the node should refuse to start as a validator and say why, rather than start and miss every vote.
- **Hardware-module hook.** `BlsSigner` is the only signing seam (`mod.rs:271-288`), and two paths bypass it (`keys.rs:597-598,605`).
  A hybrid signer trait (item 1) should be the single seam for both schemes, and proof-of-possession generation should move behind it.
  Whether available hardware modules support ML-DSA was not verified.
- **Tests.** Wrap and unwrap round trip, wrong passphrase, mixed states (BLS wrapped and PQ cleartext, PQ missing), file permissions as the BLS path checks them (`keys.rs:157-210`), and the add-key command's refusal to overwrite.
- **Effort.** M (one to two weeks).
- **Risk.** Operations: a validator that loses its PQ key after the fork can no longer take part, and today's backup instructions cover one secret.

### Item 8. Catch-up and sync

- **What a node verifies for history today (read).**
  - Epoch records, from a genesis anchor: if epoch 0 is absent, the node seeds an unsigned epoch-0 record from the genesis committee's BLS keys (`crates/node/src/manager/node.rs:1357-1368`).
    Each later record must have the requested epoch, the previous record's digest as `parent_hash`, a committee compatible with the previous record's `next_committee`, and a BLS aggregate from `2n/3+1` of its own committee (`epoch_records.rs:401-417,1230-1249`).
  - Past epochs' consensus output, by hash: an imported epoch pack is authenticated from the record's `final_consensus` backwards through parent links (`crates/storage/src/consensus.rs:1074-1076`).
  - The current epoch's tip: a consensus result signed by `n/3+1` members (`handler.rs:769-771`), then outputs fetched backwards from that hash (`crates/state-sync/src/consensus.rs:222-231`).
  - Execution state: the record's `final_state` block hash (`epoch.rs:32-35`).
  - No certificate signature is re-checked for history; certificates are not part of the committed chain (A1).
- **What it would verify after the upgrade (inferred).**
  - Records before the fork epoch `F`: unchanged.
  - Record `F-1`, which carries committee `F`'s PQ keys but is signed only under BLS by committee `F-1`: its digest must equal a value pinned in the binary (A3).
  - Records from `F` on: the BLS check, plus a PQ quorum of `2n/3+1` over the record's own `committee_pq`, which must equal the previous record's `next_committee_pq`.
  - Results from `F` on: both signatures, with the threshold from item 5.
  - Validators catching up within an epoch: certificate PQ signatures on leaves, as for BLS today (item 3).
- **Files.** `epoch_records.rs` (`validate_record_against_anchor` becomes epoch-dependent), `crates/state-sync/src/epoch.rs` (record collection and the conflict evidence it logs, `epoch.rs:251-292`), the handler's result path, and the `db load-state` pre-import walk that shares the validator (`epoch_records.rs:387-391`).
- **Tests.** Sync from nothing across the fork epoch against honest peers; a peer serving a BLS-valid but PQ-invalid record after `F`; a peer serving an alternative record `F-1` (must fail the pin); a node that already stored records before upgrading.
- **Effort.** M (two to three weeks).
- **Risk.** Two acceptance paths drifting apart; the code already guards against this by sharing one validator (`epoch_records.rs:383-391`), and the new rules must go into that one function.

### Item 9. Message size limits

Sizes are inferred from the struct layouts read in A1 and the ML-DSA-65 sizes; a header with up to 50 parent digests adds about 2 KB.

| Message | Path and limit | Size today | Hybrid, committee 10 (quorum 7) | Hybrid, committee 50 (quorum 34) | Fits? |
|---|---|---|---|---|---|
| Certificate | gossip, 12,000 bytes, fixed network-wide (`crates/config/src/network.rs:598-607`) | header + 48-byte aggregate + bitmap, under 2 KB | about 24 KB (23,163 bytes of PQ signatures) | about 114 KB (112,506 bytes) | **No**: 2 times over at 10, 9.5 times at 50 |
| Vote | RPC response, 1 MiB default (`network.rs:739`) | under 200 bytes | about 3.5 KB | about 3.5 KB | Yes |
| Vote request with parents | RPC, 1 MiB; parents sent only after a `MissingParents` reply (`certifier.rs:162-247`) | small | up to 10 × 24 KB = 240 KB | up to 50 × 114 KB = 5.7 MB | No at 50 in the worst case |
| Certificate fetch | RPC, bounded by the requester's `max_response_size` (`message.rs:96-98`) | many per response | fewer per response | about 9 per MiB | Yes, with more round trips |
| Epoch vote | gossip, 12,000 | about 180 bytes | about 3.5 KB | about 3.5 KB | Yes |
| Consensus result | gossip, 12,000 | about 190 bytes | about 3.5 KB | about 3.5 KB | Yes |
| Epoch record and certificates | RPC, 1 MiB | small | about 64 KB | about 310 KB | Yes |

- The gossip cap is deliberately not operator-configurable: a node with a smaller cap rejects, and penalises, honest relayers of larger messages (read: `network.rs:598-606`).
  Raising it is safe only in the gate-capable build that every node runs before the fork arms, and it raises the bound for every topic, not only certificates (inferred).
- Per-round certificate traffic received by each node, before gossip duplication: about 0.24 MB at committee 10 and 5.7 MB at 50; at 1 to 3 rounds a second, 0.24 to 0.72 MB/s and 5.7 to 17 MB/s (46 to 137 Mbit/s) (inferred).
- Options for certificates: raise the gossip cap; gossip the BLS certificate and fetch the PQ list by request before admitting it to the DAG (more latency per round); or move certificates off gossip.
  Which one is a protocol decision, and it should be made from a load test, not from this table.
- **Effort.** M (two to three weeks) for the limit changes, the vote-request worst case, and the load tests that choose between the options.
- **Risk.** High: at committee 50 this is the item most likely to need a protocol change rather than a parameter change.

### Item 10. The header's seed signature and the randomness derived from it

- **What must stay BLS, and why.** The seed signature is folded into the epoch seed chain (`seed_chain.rs:115`), whose value seeds the committee shuffle at epoch close and the post-fork `PREVRANDAO` (read: `output.rs:382-386,430-439`).
  Its resistance to grinding rests on uniqueness; the code says so: "exactly one valid signature exists per `(key, message)`" (read: `epoch.rs:286-288`).
  An ML-DSA signature is not unique, so a proposer could choose among many valid signatures and steer the seed (inferred).
  The seed signature must stay BLS, or move to another unique signature or a verifiable random function, which is the other file's redesign.
- **What a quantum attacker gains here.** With recovered BLS keys an attacker can compute every validator's future seed signatures, so it can predict the shuffle and `PREVRANDAO` before the leaders propose (inferred).
  Once certificates are hybrid (stage 2 in A4), it cannot change a committed seed signature, because the header digest that contains it is covered by PQ-signed votes (inferred).
- **Effort in a first fork.** None: leave it as it is.
  The seed message binds the prior epoch record's digest (`epoch.rs:260-268`), so it inherits whatever anchoring item 4 gives the records.

### Item 11. Node identity and node records

- **Today.** Peer identities are ed25519 keys derived from the BLS key (`keys.rs:601-609`); node records carry a BLS signature and an ed25519 co-signature (`crates/node-record/src/record.rs:11-34,281`).
  Headers carry no author signature: a voter checks that the requesting peer's BLS key belongs to the header's author (read: `handler.rs:1016-1025`) and that the seed signature verifies under that key (`handler.rs:1570-1575`).
- **Recommendation: node records and transport identity out of scope for the first fork.**
  A forged record or an impersonated peer lets an attacker misdirect discovery, isolate a node, or deny service; it cannot produce a valid hybrid vote, certificate, epoch record or result (inferred).
  Replacing the libp2p identity depends on support in the transport stack that was not assessed here.
- **But header authorship needs one in-scope rule.** With BLS broken, an attacker can impersonate validator A at the transport layer (A's ed25519 key derives from A's BLS key) and compute A's seed signature, so honest voters would vote for a header A never made (inferred from `handler.rs:1016-1025,1570-1575`).
  Two small rules close this for fork-active epochs:
  1. a certificate is valid only if the header's author is among its PQ signers (the proposer already votes for its own header first, `certifier.rs:381-384`, so honest certificates already satisfy this; no such check exists today);
  2. a vote request carries the author's own vote, and a voter verifies its PQ signature before voting, so an impersonator cannot use up honest votes for A's slot.
  Both ride on item 2 and item 3; together they add about S.

### Item 12. Observability and operations

- **Metrics.** PQ sign and verify counts and latency, certificate size distribution, gossip size rejections, PQ verification failures by peer, and an alarm for a committee member with no PQ key in the next committee.
- **Logs.** The new gate in the fork schedule printed at startup (`crates/telcoin-network-cli/src/node.rs:242-266`).
- **CLI.** The add-key command and export fields (item 7); `db validate` and the export bundle aware of PQ certificates (item 4).
- **Operator instructions.** Generate and back up the second key, register it on chain (Part B) before the registration deadline, run the gate-capable build fleet-wide, then the armed build before the epoch-closing block before `F` (the existing rule, `forks.rs:950-955`).
- **Effort.** S to M (one to two weeks, including written instructions and a rehearsal script).
- **Risk.** Operator readiness, which decides whether the fork epoch can be armed at all.

## A3. Protecting the chain of trust for a network that has already launched

The strategy document assumed post-quantum keys in the genesis committee, so that a node could "verify PQ certificates back to genesis".
Mainnet launched with a BLS-only genesis committee (read: `chain-configs/mainnet/committee.yaml`, embedded at `crates/types/src/genesis.rs:149`), so that option is gone.
This section works out what a node syncing from nothing after the upgrade would trust instead.

### How the chain of trust works today

- An epoch record names its epoch, its committee, the next committee, the digest of the previous record, the last execution block of the epoch and the last consensus header of the epoch (read: `epoch.rs:22-39`).
  Its digest is blake3 over its encoding (`epoch.rs:43-47`).
- The record for epoch `E` is made at the start of `E+1` and signed by `E`'s committee, the outgoing one (read: `epoch.rs:19-20,166-168`).
- A new node has one trust root: the genesis committee shipped in the binary.
  It seeds an unsigned epoch-0 record from it (`node.rs:1357-1368`), then accepts each later record only if it links to the previous record's digest, its committee fits the previous `next_committee`, and `2n/3+1` of its committee signed it under BLS (`epoch_records.rs:401-417`).
  `db load-state` applies the same rules to a state bundle, back to the genesis committee (read: `crates/telcoin-network-cli/src/db.rs:1617-1625`).
- Everything else hangs off the records by hash: each epoch's consensus output is authenticated backwards from the record's `final_consensus` (`crates/storage/src/consensus.rs:1074-1076`), each consensus header commits to its parent (`block.rs:61-80`), and the execution state is named by `final_state`.
- There is no checkpoint setting other than genesis (ran: grep for `checkpoint`, `trusted_epoch` and similar under `crates/config/src`, `crates/telcoin-network-cli/src` and `crates/state-sync/src` found none).

Today, then, every link that carries trust from genesis to the tip is a BLS quorum signature, and every BLS public key of every past committee is public.
Once BLS can be broken, an attacker can forge an alternative chain of records from any epoch, and a node syncing forward from genesis has no way to tell (inferred; consistent with the planning inventory's finding).

### After a hybrid fork at epoch F

Call the first epoch whose committee signs under both schemes `F`.
Record `F-1` is the last BLS-only record; it is made at the start of `F` and must carry committee `F`'s PQ keys in `next_committee_pq` (item 4), but it is signed only by committee `F-1` under BLS.
Record `F` is the first one signed under both schemes.

**Does the first hybrid-signed record commit by hash to everything before it?**
Yes (inferred).
Record `F`'s `parent_hash` is the digest of record `F-1`, whose `parent_hash` is the digest of `F-2`, and so on to record 0.
Each record's `final_consensus` commits to its epoch's consensus headers through their parent links.
So a quorum of PQ signatures on record `F` attests the entire BLS-era history, and rewriting any of it would need a second preimage of blake3, not a broken signature.
The BLS signatures on records before `F` then add only classical assurance: a node anchored at or after `F` does not need them.

**What that does not cover by itself.**
Record `F-1` is the hinge: it carries committee `F`'s PQ keys, and only a BLS signature vouches for it.
An attacker able to forge BLS could forge a record `F-1` naming its own PQ keys for committee `F`, then sign every later record with them.
So the PQ keys of committee `F` must reach a new node by a route that does not rest on BLS alone.

**Where those keys can come from.**
The precedent is the genesis committee: a value shipped in the binary, trusted because the binary is.
The obvious pin, the digest of record `F-1`, is not available in time: that record exists only once `F` begins, but the armed binary must be on every node before the close of `F-1` (read: `forks.rs:950-955`).
Two workable anchors (inferred):

1. **A registration snapshot in the armed release.**
   Before the armed binary is cut, close PQ key registration for the fork, and embed in the binary (a new chain-config file beside `committee.yaml`) the map from each eligible validator's BLS key to its registered PQ key.
   A node then accepts record `F-1` only if every entry of its `next_committee_pq` matches the pinned map, and record `F` only if a PQ quorum of those pinned keys signed it.
   This anchor is known before the fork and is independent of BLS.
   A validator that registers after the snapshot cannot be in committee `F`; it enters later committees through records signed by hybrid committees, which is already a PQ-authenticated path.
2. **A record digest pinned in a later release.**
   Any release made after `F` can embed the digest of a hybrid-signed record (`F` or later) as a checkpoint.
   This also shortens the walk for new nodes, and repeating it in each release keeps the anchor recent.

Use both: the snapshot protects the fork itself, and rolling checkpoints in later releases keep new nodes from walking through a long tail.

**The binary becomes part of the chain of trust.**
Both anchors are only as strong as the way a node operator authenticates the binary or the chain-config file.
If releases are authenticated only with classical signatures, a quantum attacker who can forge a release could replace the pin.
How releases are signed is outside this file and was not checked here.

### How a node syncing from nothing would anchor after the upgrade

1. Take the trust root from the binary: genesis (as today), plus the PQ snapshot for `F` and, if present, the latest pinned checkpoint record digest.
2. Obtain record `F-1` (or the checkpoint record) from any peer and check it against the pin by hash and, for `F-1`, its `next_committee_pq` against the snapshot.
3. Walk backwards to genesis by `parent_hash`, checking digests only, if the node wants pre-`F` history.
   Walking forward from genesis with BLS checks, as the code does today, is not safe after BLS is broken: the store keeps one record per epoch and refuses a conflicting one (read: `epoch_records.rs:660-665`), so a forged record accepted early would block the honest one.
   A backward walk by hash for epoch records is new code; consensus headers are already walked backwards from a trusted hash (`crates/state-sync/src/consensus.rs:222-231`).
4. Walk forward from the anchor with the hybrid rules (item 8): BLS and PQ quorum, `committee_pq` equal to the previous `next_committee_pq`.
5. Import epoch packs by hash from each record's `final_consensus`, as today.
6. Follow the tip with consensus results under the threshold from item 5.

### What a trusted checkpoint setting would have to contain

| Field | Why | Exists today? |
|---|---|---|
| Chain id and genesis hash | binds the checkpoint to one chain | genesis hash constant exists (`crates/types/src/genesis.rs:162-163`) |
| Fork epoch `F` | tells the validator which rules apply to which record | new (item 0) |
| PQ snapshot: BLS key → PQ key for every validator eligible for committee `F`, or the hash of that list with the list shipped beside it | anchors committee `F`'s PQ keys without BLS | new |
| Checkpoint epoch and record digest (optional, per later release) | a recent PQ-signed anchor | new |
| Source and precedence: embedded for named chains, an explicit operator override otherwise, logged loudly at startup | it is the trust root, so an override must be visible | the embedded-genesis precedent exists (`crates/config/src/node.rs:184-188`); the override does not |

What exists: the embedded genesis committee and genesis hash, one shared record validator used by sync and by `db load-state` (`epoch_records.rs:383-417`), hash-authenticated pack import, and a backward hash walk for consensus headers.
What is new: the snapshot file and checkpoint setting, epoch-dependent record rules, a backward hash walk for records, refusal of a stored record that conflicts with a pin, and the same rules in `db load-state`.

### Item 13. Trusted checkpoint and anchoring

- **Change.** As listed above.
- **Effort.** M (two to three weeks), on top of item 8.
- **Risk.** A mistake in the pinned values halts every new node at the fork epoch; the values need an independent check before release, the way the genesis values were.

## A4. Staging

A "quantum-capable attacker" below is one who can recover a BLS or ed25519 secret key from its public key.
Every validator's BLS public key is public (it is in the committee files and the registry), so such an attacker can be assumed to hold all of them, not merely a quorum.
It is assumed not to hold any ML-DSA secret key, and not to break blake3.
Execution-layer accounts (secp256k1) are a separate exposure and are left out of every column.

### Option (a): low-rate trust anchors first

**Stage 1: epoch records, consensus results, and an anchored fork epoch.**
Items 0, 1, 4, 5, 6, 7, 8, 12 and 13.
Epoch votes, epoch certificates and consensus results carry ML-DSA signatures; records carry the committees' PQ keys; the armed release pins the PQ registration snapshot (A3); a PQ-anchored consensus result needs `2n/3+1` signers (item 5).
All the new messages fit today's limits (item 9), and the hot path gains one ML-DSA signature per validator per committed output and nothing per round.

After stage 1, a quantum-capable attacker **cannot** (inferred):
- make a node that syncs from nothing, or any node that checks records, accept a history the honest PQ-key holders did not sign;
- rewrite anything before the latest hybrid-signed record, which would need a quorum of ML-DSA forgeries or a blake3 second preimage;
- change the next committee or its keys, or the execution and consensus hashes a record names;
- get a forged consensus result past the `2n/3+1` PQ rule, so a client that waits for it has per-output finality the attacker cannot fake.

It **can still** (inferred):
- forge votes and certificates for every validator in the live DAG, so it can equivocate and feed honest validators different DAGs;
  the consequence is a halt rather than an undetected fork for record-checking nodes, because two conflicting records cannot both gather `2n/3+1` honest PQ signatures (each honest member signs one record per epoch, `epoch.rs:102-106`);
- before that halt, make nodes that follow the live DAG within the current epoch execute outputs that never get certified, so anyone treating a block as final before a PQ-signed result or record can be misled;
- if it feeds every honest validator the same DAG, shape it: censor, reorder, insert headers in honest validators' names, and choose which leaders commit, and the honest PQ signatures will then attest that history;
- predict the committee shuffle and `PREVRANDAO` (item 10), and disrupt discovery and connections (item 11).

**Stage 2: votes and certificates.**
Items 2, 3, 9 and the two authorship rules of item 11.

After stage 2, a quantum-capable attacker **cannot** forge votes or certificates, so it cannot equivocate in anyone's name, split the DAG, author headers for others, or shape ordering beyond what a classical Byzantine minority can (inferred).
It **can still** predict seed-derived randomness, impersonate peers at the transport layer (denial of service, isolation), forge node records, and record transport traffic for later decryption; none of these forges consensus state (inferred).

**Stage 3, separate work:** a unique post-quantum seed signature or verifiable random function to replace the BLS seed (item 10), post-quantum transport identity and key exchange, post-quantum release signing, and then a decision on retiring BLS.

### Option (b): everything in one fork

Same end state as stage 2, reached in one fork, one operator rollout and one audit, with no interim period in which the result threshold and the intra-epoch weakness matter.
Against it:
- no protection ships until the certificate size problem (item 9) is solved, and at committee 50 that may need a protocol change;
- the riskiest change (certificates on the hot path) and the most security-critical one (the anchor) land together, so a defect in either blocks both;
- the audit is larger and harder to scope.

### Recommendation

Stage 1 first.
It is the smallest step that gives a real guarantee: the history every new node, explorer, bridge or exchange relies on cannot be rewritten or faked by a quantum attacker from the fork epoch on, and the BLS-era history is frozen by hash.
It fits existing message limits and leaves the consensus hot path almost untouched.
It does not protect live consensus: until stage 2 a quantum-capable attacker can halt the chain and shape ordering, and intra-epoch blocks are only as final as the next PQ-signed result.
Stage 2 should follow once a load test has settled the certificate transport at the committee size the network intends to run, and stage 2's benchmarks can run in parallel with stage 1.
If only one thing could ship, records plus the pinned snapshot (items 0, 1, 4, 6, 7, 8, 13) already give the history guarantee at epoch granularity; consensus results (item 5) add per-output finality for clients.

## A5. Totals and the decisions needed

### Sum of the estimates

Ranges convert the scale as S = 0.5 to 1 engineer-week, M = 1 to 3, L = 3 to 8, narrowed where the item says so.

| Item | Rating | Engineer-weeks | Stage |
|---|---|---|---|
| 0. Mainnet fork gate | S | 0.5–1 | 1 |
| 1. Second key and signature types, hybrid signer | M | 1–3 | 1 |
| 2. Votes | S | 0.5–1 | 2 |
| 3. Certificates | L | 3–8 | 2 |
| 4. Epoch records and certificates | L (low) | 3–5 | 1 |
| 5. Consensus results | S–M | 1–2 | 1 |
| 6. Committee and registry read | M | 2–3 | 1 |
| 7. Keys, files, CLI, signer seam | M | 1–2 | 1 |
| 8. Catch-up and sync | M | 2–3 | 1 |
| 9. Message limits and load tests | M | 2–3 | 2 |
| 10. Seed signature | none in these stages | 0 | 3 |
| 11. Authorship rules (records and transport out of scope) | S | 0.5–1 | 2 |
| 12. Observability and operations | S–M | 1–2 | 1 |
| 13. Trusted checkpoint and anchoring | M | 2–3 | 1 |
| **Stage 1** | | **13.5–24** | |
| **Stage 2** | | **6–13** | |
| **Node total** | | **about 20–37** | |

Not included: Part B (registry, proof of possession, rotation, and any on-chain ML-DSA verification), the external audit, a testnet rehearsal of the fork, library evaluation beyond wrapping one, and any protocol redesign that item 9's load tests may force at committee 50.
With three engineers, stage 1 is roughly two to three months of calendar time before audit and rehearsal, plus the documented lead of at least 8 epochs between arming and the fork (`forks.rs:941-944`) (inferred).
Correction from the report's fact-check: this calendar figure has no derivation here; dividing 13.5 to 24 engineer-weeks evenly among three engineers gives 4.5 to 8 weeks, so read "two to three months" as an allowance for the critical path below, not as arithmetic.

### Critical path (stage 1)

1. Item 1 (types and library choice), because everything signs through it.
2. Part B's registry view and PQ proof of possession, because the committee's PQ keys come from the registry (item 6), and the registration snapshot must close before the armed release (A3).
3. Item 4 (records and the `EpochRecordDb` format change), then items 8 and 13 (the anchoring rules), which depend on it.
4. Audit of items 1, 4, 8 and 13, and an independent check of the pinned values.
5. Testnet rehearsal with the fork armed, then the mainnet arming release.

In parallel: items 0, 5, 7 and 12 once item 1's interfaces exist, and stage 2's benchmarks and certificate-transport prototype (items 3 and 9) from the start.

### What needs an external audit

- The ML-DSA library and its wrapping (item 1), including behaviour under malformed inputs and side channels on validator hardware.
- The record and anchoring rules (items 4, 8, 13): these decide what every future node trusts.
- For stage 2, the certificate verification-state redesign (item 3) and the authorship rules (item 11).
- Part B's contract changes.

### Open decisions

- **Parameter set.** ML-DSA-65 is assumed.
  A smaller set does not rescue the gossip cap: at the strategy document's ML-DSA-44 size of 2,420 bytes (not verified here), seven signatures are 16,940 bytes, still over 12,000 (inferred).
- **Library.** Which Rust implementation, pure Rust or a binding, its audit and validation status, and whether it supports seed-based key generation: not assessed here.
- **A validator without a registered PQ key at the fork.** Excluding it from committee eligibility at the snapshot is the simplest rule and keeps the anchor clean; the fork should not arm unless enough validators to fill the committee have registered.
  The alternative, letting it sign BLS-only, weakens every quorum it is counted in.
- **Consensus-result threshold.** Keep `n/3+1` as a liveness hint and anchor on records, or require `2n/3+1` PQ signers for a result to count as final (item 5).
- **Certificate transport for stage 2.** Raise the gossip cap, fetch PQ signatures by request, or move certificates off gossip, decided by load test at the intended committee size (item 9).
- **How long BLS stays.** At least until the seed signature has a unique post-quantum replacement (item 10), and arguably indefinitely, since the hybrid keeps classical security if ML-DSA is later broken, which is the strategy document's own argument for a hybrid.
- **Certificate archive.** Strip PQ signatures before the certificate pack, or stop writing the pack (item 3).

## A6. Comparison with the strategy document's section 7 table

The table's P0 rows, as far as they concern the node.

| Strategy P0 row | Its rating | This review | Why |
|---|---|---|---|
| PQ validator key registration and genesis configuration | Medium | Node side Medium to High (items 6, 7, 13: about 5–8 engineer-weeks); contract side in Part B | "Genesis configuration" no longer applies: mainnet launched with BLS-only genesis keys. Its replacement is a fork-epoch registration snapshot pinned in a release and a checkpoint setting (A3), which is new code and a new trust root to manage. |
| Hybrid consensus and epoch certificates | High | Split. Epoch records and certificates: Medium to High (items 4, 8; fits all message limits). Consensus votes and certificates: High (items 2, 3, 9, 11), with a protocol-change risk at committee 50 | A hybrid certificate exceeds the network-wide 12,000-byte gossip cap at committee 10 (`network.rs:598-607`), which the strategy's bandwidth table does not mention. The epoch side is cheaper than the rating suggests and gives most of the history guarantee on its own. |
| PQ-secured validator registry and governance | Medium–high | Node side Medium (item 6); the rest is Part B | The node needs one registry view and a proof-of-possession guarantee. |
| Independent cryptographic and consensus security audit | High | Agree | Add the anchoring rules and the pinned values (A3) to its scope; they are the new trust root. |

Points where the strategy document's reasoning, not only its ratings, does not fit the code:
- Its BLS row (48-byte key, 96-byte signature) is the other BLS variant; this network uses 48-byte signatures and 96-byte keys (A1).
- "Node synchronization: verify PQ certificates back to genesis" cannot happen on the launched network; history before the fork is protected by hash linkage from the first PQ-anchored record instead (A3).
- Its section 1 says consensus cryptography can change "without fundamentally altering the EVM".
  The committee and its keys are read from the registry contract (`env/epoch.rs:282-291`), proof of possession is checked by an EVM precompile (`bls_precompile/mod.rs:284`), and the seed signature feeds `PREVRANDAO` (`output.rs:382-386`), so the change does touch the execution layer, though not the transaction format.
- Its storage concern for certificates is avoidable: certificates are already not part of the committed chain, and PQ signatures can be dropped at epoch close (item 3).

## Not verified (Part A)

- ML-DSA-65 key and signature sizes, non-aggregation and non-uniqueness were taken as given, not re-checked against FIPS 204; the ML-DSA-44 size is the strategy document's.
- ML-DSA signing and verification times on validator hardware; every load figure here is a count of operations, not a time.
- Rounds per second on mainnet: inferred from the configured header delays, not measured.
- The mainnet epoch length, so per-epoch volumes in the epoch tables were not computed.
- Whether the certificate store removes certificates below the garbage-collection round before the epoch closes.
- Gossipsub duplication on the certificate topic; the bandwidth figures exclude it.
- Header sizes, estimated from the struct layouts rather than measured.
- Candidate Rust ML-DSA libraries, their audit and validation status, and seed-based key generation.
- Hardware-module support for ML-DSA, and post-quantum identity support in the transport stack.
- How releases are signed, which A3 makes part of the chain of trust.
- Everything on the contract side: whether the registry can store 1,952-byte keys at acceptable cost, and how PQ proof of possession would be verified on chain (Part B).
- No code was written or built; every effort figure is judgement from reading.

# Part B: the validator registry, proof of possession and key lifecycle

This part asks what it would take to give each validator a post-quantum key next to its BLS key, on the network as it runs today.
Paths are relative to the telcoin-network tree at tag `v1.0.0` (commit `b70e685`), with the contracts under `tn-contracts/` at `8ee062a`.
Each claim says how it is known: **read** (lines opened), **source** (a web page opened on 3 December 2026), **inferred** (reasoning from those), or **not verified**.

## B.1 How a validator's key reaches the committee today

A proof of possession (PoP) is a signature, made with a new secret key, over a message that names the matching public key.
It shows that whoever registers the public key also holds the secret key.

1. **Key generation.**
   The node generates one BLS12-381 key pair from the operating system's random source (`crates/config/src/keys.rs:479-480`), read.
   It stores the secret either wrapped under a passphrase (PBKDF2-HMAC-SHA256, then AES-GCM) or in a cleartext file (`crates/config/src/keys.rs:488-499`, `:6-8`), read.
   The node's two network keys (Ed25519, used by libp2p for the primary and worker swarms) are not independent: each is derived by hashing a BLS signature over a fixed seed string (`crates/config/src/keys.rs:481-484`, `:601-609`), read.
   A new BLS key therefore also means new network identities.
2. **Proof of possession: message and scope.**
   The signed message is 119 bytes: a 3-byte intent prefix `0x000000`, the 96-byte compressed G2 public key, and the 20-byte execution address (`crates/types/src/crypto/bls_signature.rs:198-214`), read.
   The prefix is the serialised intent "scope 0 (`ProofOfPossession`), version 0, application Telcoin" (`crates/types/src/crypto/intent.rs:59-60`, `:106-109`), read.
   The message carries no chain id, registry address, epoch or nonce, so one PoP stays valid for that key and address pair indefinitely, on any network that uses the same layout (inferred from the same lines).
   The operator produces it with `keytool generate validator`, or `keytool generate pop --address` for existing keys; both write `bls_public_key`, `proof_of_possession` and `execution_address` into `node-info.yaml` (`crates/telcoin-network-cli/src/keytool/generate.rs:28-57`, `crates/config/src/keys.rs:593-599`), read.
   The doc comment at `crates/types/src/crypto/bls_signature.rs:153-156` still describes an uncompressed, padded key in the message; the code beneath it uses the compressed key (read: a stale comment, no effect on behaviour).
3. **Whitelisting and the staking call.**
   Governance first mints a ConsensusNFT to the validator's address (`tn-contracts/src/consensus/ConsensusRegistry.sol:941-954`), read; the registry's owner on mainnet is the governance Safe (planning notes; not re-read here).
   The validator then calls `stake(blsPubkey, proofOfPossession)` with exactly the current stake amount (`ConsensusRegistry.sol:584-605`, `tn-contracts/src/consensus/StakeManager.sol:289`), read.
   A third party can stake for it with `delegateStake`, which also needs the validator's EIP-712 signature unless governance is the caller (`ConsensusRegistry.sol:608-649`, skip at `:633`), read.
   `keytool export-staking-args` turns `node-info.yaml` into the `stake()` arguments or calldata without touching the secret key (`crates/telcoin-network-cli/src/keytool/export_staking_args.rs:36-49`), read.
   The mainnet default stake is 1,000,000 TEL per validator (`crates/telcoin-network-cli/src/genesis/mod.rs:55-64`), read.
4. **Who verifies the PoP, and where.**
   The registry verifies it on chain in `_verifyProofOfPossession` (`ConsensusRegistry.sol:1029-1070`), read.
   It checks the key is 96 bytes with the compression flag set and the infinity flag clear (`:1038-1049`), rebuilds the 119-byte message itself (`:1010-1023`, `:1056`), and staticcalls the Telcoin BLS precompile at `0x…b151` with `blsVerify(signature, pubkey, message)` (`:1062-1066`).
   It then refuses a key whose x-coordinate has been used before, by any validator (`_spendBLSPubkey`, `_blsKeyId`, `:1073-1097`), read.
   The precompile runs the same `blst` verification the consensus layer uses, with subgroup checks and the protocol's domain-separation tag (`crates/tn-reth/src/evm/bls_precompile/mod.rs:1-37`, `crates/types/src/crypto/bls_signature.rs:190-196`), read.
   It charges 150,000 gas plus 12 gas per 32-byte word of arguments (`bls_precompile/mod.rs:80`, `:101`, `:123-127`), read.
   It is installed in every EVM the node builds, with no fork gate (`crates/tn-reth/src/evm/factory.rs:63-69`, `:88-94`; `bls_precompile/mod.rs:141-147`), read.
   It treats the message as opaque bytes up to 4,096 bytes long, so any contract can use it to check any BLS-signed message (`bls_precompile/mod.rs:10-13`, `:113`), read.
   For the ten genesis validators, the registry constructor ran the same check (`ConsensusRegistry.sol:1610-1613`) on a throwaway chain before genesis, and the resulting code and storage were copied into the genesis allocation (`crates/tn-reth/src/env/genesis.rs:5-20`), read.
5. **Storage in the registry.**
   `_recordStaked` writes the validator's `ValidatorInfo`, moves it to `Staked`, stores the key in `mapping(address => bytes) blsPubkeys` and credits the stake (`ConsensusRegistry.sol:1145-1165`, mapping at `:42`), read.
   `ValidatorInfo` holds no key: it is an address, two epoch numbers, a status, a retired flag, a stake version and a region (`tn-contracts/src/interfaces/IConsensusRegistry.sol:16-31`), read.
   A 96-byte key occupies four storage slots, one for the length and three for the data (`docs/src/staking/future-direction.md:136`, read; consistent with Solidity's layout for `bytes`, inferred).
6. **Activation.**
   Once its node is synced, the validator calls `activate()`, which sets `PendingActivation` with an activation epoch of the current epoch plus one (`ConsensusRegistry.sol:704-714`, `:1168-1173`), read.
   The next epoch-closing system call turns every `PendingActivation` validator into `Active` (`ConsensusRegistry.sol:1294-1301`), read.
7. **Committee selection.**
   In the block that closes each epoch, the node reads the eligible pool (`Active`, `PendingActivation` and `PendingExit`), draws a seeded Fisher-Yates shuffle, and adds `PendingExit` validators only when there are not enough others (`crates/tn-reth/src/evm/block.rs:2201-2249`), read.
   It passes the result to `concludeEpoch`, which stores it as the committee two epochs ahead (`ConsensusRegistry.sol:101-130`, `:1399-1427`), read.
   A committee chosen when epoch E closes therefore first serves in epoch E+3 (inferred from `:1409-1425`).
8. **How the node reads keys back each epoch.**
   On entering an epoch, the node pins the state of the previous epoch's closing block and calls `getCommitteeValidators(epoch)` and `getCommitteeBlsPubkeys(epoch)` (`crates/tn-reth/src/env/epoch.rs:235-295`), read.
   It decodes each key and builds the committee from (BLS key, execution address) pairs (`crates/node/src/manager/node/start_epoch.rs:242-283`, `:514-553`), read.
   Epoch 0 is the exception: its committee comes from `committee.yaml` on disk, with the worker count taken from chain state (`start_epoch.rs:537-543`), read.
   The node does not re-check any PoP when it reads the committee: it only decodes the bytes (`start_epoch.rs:265-273`), read.
   It relies on the registry having checked the PoP at registration (inferred).
   Each validator's consensus identifier, `AuthorityIdentifier`, is the BLAKE3 hash of its BLS public key (`crates/types/src/committee.rs:727-731`, `:778-785`; `crates/types/src/crypto/mod.rs:267`), read.
9. **What a published record holds.**
   Each mainnet validator file holds a name, the BLS public key, primary and worker network addresses and keys, the execution address and the PoP (`chain-configs/mainnet/validators/validator-00.yaml`), read.
   `committee.yaml` lists the ten BLS keys with their execution addresses (`chain-configs/mainnet/committee.yaml:2-31`), read.
   All ten execution addresses are the genesis validator Safes `0x…07a00005eed0` to `…eed9` (`tn-contracts/deployments/genesis/validator-safes.yaml:3-12`), read.
   A validator's own registry calls (`activate`, `beginExit`, and any new registration call) are therefore Safe transactions, approved by the Safe's owners with secp256k1 signatures (inferred; the owners and threshold of the validator Safes were not checked).

**Why BLS needs a proof of possession.**
Telcoin Network aggregates BLS signatures: a certificate carries one aggregate signature, checked against the combination of the signers' public keys (`BlsAggregateSignature`, `crates/types/src/crypto/bls_signature.rs:143-147`, read; aggregation in certificates per the consensus inventory, not re-read here).
Without a PoP, a dishonest registrant could choose its public key as a function of an honest validator's key, so that an aggregate claiming both had signed would verify with the dishonest party's secret alone.
This is the rogue-key attack.
Requiring a signature under the registered key, over a message naming that key, rules it out, because a key built from someone else's public key has no secret anyone knows.

**Whether the same reason applies to ML-DSA verified one by one.**
It does not.
When each ML-DSA (FIPS 204) signature is checked against its own signer's key, there is no combined key to manipulate, so the rogue-key attack has nothing to work on (inferred).
Three weaker reasons for some binding check remain.
- **Copying another validator's key.**
  If validator B registered validator A's ML-DSA public key, and the signed vote message did not name the signer, B could present A's ML-DSA signature as its own.
  An attacker able to forge B's BLS signature would then have a full hybrid vote for B without ever holding an ML-DSA key of its own (inferred).
  Refusing duplicate ML-DSA keys, as the registry already does for BLS, and putting the signer's identity inside every signed message both prevent this.
- **Squatting.**
  Without a PoP, an attacker who holds a ConsensusNFT could register a victim's published ML-DSA key first and so block the victim's registration under a duplicate check (inferred).
  Only governance-whitelisted addresses can register, which limits who can do this.
- **Operator error.**
  A PoP catches a validator registering a key it cannot sign with, before that validator's post-quantum votes start failing.

So a post-quantum PoP is good practice rather than a cryptographic necessity, and nothing requires it to be checked on chain.
If every node checks it when it reads the committee, and treats a key that fails as no key at all, consensus gets the same guarantee, provided the check is deterministic across the fleet (inferred).
FIPS 204 also folds a value derived from the public key into the message it signs, which ties each signature to one key (EIP-8051 draft shows `μ = H(tr‖message)`; source: https://eips.ethereum.org/EIPS/eip-8051, created 2025-10-15, opened 2026-12-03; that `tr` is a hash of the public key is not verified today).

## B.2 What the deployed registry can and cannot do

**No way to change the code from inside.**
The registry is a plain contract: no proxy pattern, no `delegatecall`, no `selfdestruct`, no initialiser (whole-file search of `ConsensusRegistry.sol` and `StakeManager.sol`), read.
Its runtime code was written straight into the genesis allocation (`crates/tn-reth/src/env/genesis.rs:22-34`), read.
The only way its code can change is for every node to overwrite the account's code at an agreed block, as the testnet did once (B.4).
That mechanism is compiled only into testnet builds today: it sits behind `#[cfg(feature = "adiri")]` and is described as "not a general registry-upgrade path" (`crates/types/src/forks.rs:73-86`), read.
A mainnet build contains no code-swap path at all (inferred from the same feature gate on every swap function in `crates/tn-reth/src/evm/block.rs:783-965`).

**No way to add data to an existing validator.**
The `ValidatorInfo` record has no spare field (`IConsensusRegistry.sol:16-31`), read.
The only owner function that edits a validator's record is `setValidatorRegion`, which writes one `uint8` (`ConsensusRegistry.sol:350-354`), read.
None of the owner's other functions (`mint`, `burn`, `pause`, `setNextCommitteeSize`, `upgradeStakeVersion`, `allocateIssuance`, `issuanceWithdrawal`, `setTopUpAuthorityRequired`) touches keys (`ConsensusRegistry.sol:357-372`, `:941-988`, `:1551-1559`, `:1662-1683`), read.
There is nowhere in the registry to put a 1,952-byte post-quantum key.

**No way to replace a BLS key.**
In the whole contract, `blsPubkeys[...]` is written in exactly two places: `_recordStaked`, which runs only for a validator whose status is still `Undefined` (`ConsensusRegistry.sol:1161`, guarded at `:601` and `:629`), and the constructor (`:1646`), read.
The reverse index is also written by the one-time testnet migration `migrateValidatorSets`, which re-keys entries but never changes a stored key (`:321-347`), read.
The operator documentation agrees: the registry "has no way to replace it" (`docs/src/staking/how-to-stake.md:347`), read.
This confirms the planning note on this point.

**What a validator must do today to change its consensus key.**
It must leave and join again under a different address.
1. A retired address can never be whitelisted again: `mint` rejects it (`ConsensusRegistry.sol:941-945`), and `unstake` retires the address permanently (`:917-932`, `:1205-1216`), read.
   So governance must mint a ConsensusNFT to a new execution address, and that address stakes a full second stake with the new key and its PoP (B.1 steps 3 to 6).
   For a genesis validator this means giving up its genesis Safe address for good (inferred).
2. The old address calls `beginExit()`, which needs `Active` status and passes the committee-size check because a `PendingExit` validator still counts as eligible (`ConsensusRegistry.sol:895-914`, `:1509-1512`), read.
3. The protocol exits a `PendingExit` validator only at an epoch close where it sits in none of the current, next and newly chosen committees (`ConsensusRegistry.sol:1303-1318`), read.
   With ten eligible validators and a committee of ten, the shuffle tops the committee up from `PendingExit` validators (`crates/tn-reth/src/evm/block.rs:2218-2233`), read.
   So the exiting validator keeps being reselected, and never leaves, until either the replacement is eligible or governance lowers the committee size with `setNextCommitteeSize` (`ConsensusRegistry.sol:357-372`), read and inferred.
4. Once `Exited`, the stake can be withdrawn one epoch after the exit epoch (`ConsensusRegistry.sol:1515-1525`), read.

The timeline, if the replacement calls `activate()` and the old address calls `beginExit()` in the same epoch E (inferred from the lines above and B.1 step 7):

| Epoch close | What happens |
|---|---|
| end of E | Replacement becomes `Active`. The committee chosen for E+3 holds the replacement and not the old key. The old key still sits in the committees for E+1 and E+2, so it stays `PendingExit`. |
| end of E+1 | Old key still seated in E+2; no change. |
| end of E+2 | Old key is in none of E+3, E+4, E+5, so it becomes `Exited` with exit epoch E+3. |
| from start of E+4 | Old stake can be withdrawn. |

The new key first signs in epoch E+3, three epoch boundaries after the two transactions.
Mainnet epochs last 21,600 seconds, six hours (`crates/telcoin-network-cli/src/genesis/mod.rs:660`, `:741-744`; `crates/node/src/manager/node/run_epoch.rs:154`), read.
A key change therefore takes 12 to 18 hours of epoch time after both transactions land, and the old stake returns after 18 to 24 hours (inferred).
On top of that come the governance multisig transaction to mint the new NFT, a second 1,000,000 TEL held until the old stake returns, and running the old and new nodes side by side for three epochs.
A validator that cannot find the second stake can exit first instead, but governance must then shrink the committee to nine while it is away (inferred).
The new BLS key also brings a new `AuthorityIdentifier` (B.1 step 8) and new network keys (B.1 step 1).
The published peer map `chain-configs/mainnet/committee_peers.yaml` is keyed by BLS public key (`committee_peers.yaml:3-4`), read, so it goes out of date for that validator (inferred).

## B.3 Routes to registering a post-quantum key

**Work common to every route.**
Every route needs the same node work, whatever happens on chain (inferred).
- `keytool` must generate and store an ML-DSA-65 key pair next to the BLS key, and produce its PoP and a BLS cross-signature, under a new intent scope (the existing scopes stop at 4, `crates/types/src/crypto/intent.rs:59-67`, read).
- The epoch-entry read (B.1 step 8) must also fetch each committee member's post-quantum key, pinned to the same closing block, and the committee type must carry it next to the BLS key (`crates/types/src/committee.rs:269-293` holds only the BLS key and address today, read).
- Consensus must use the keys, which is the hybrid-certificate work assessed elsewhere in this document.

**Cost yardsticks.**
These figures are used throughout this section.
- A fresh storage slot costs 22,100 gas: 20,000 to set it from zero plus 2,100 for first access (`SSTORE_SET`, `COLD_SLOAD_COST` in revm-context-interface 14.0.0, `src/cfg/gas.rs:63`, `:93`, the version pinned at `Cargo.lock:8243-8244`), read.
- An ML-DSA-65 public key of 1,952 bytes stored as Solidity `bytes` takes 62 slots, one for the length and 61 for the data, costing 1,370,200 gas (inferred).
- Its 3,309-byte PoP signature takes 105 slots, 2,320,500 gas (inferred).
- A 32-byte hash of either takes one slot, 22,100 gas.
- The calldata for a key plus a PoP is about 5.5 KB, roughly 90,000 gas at 16 gas per non-zero byte (inferred; calldata pricing not re-read).
- A BLS cross-signature check through the existing precompile costs about 150,200 gas (B.1 step 4).
- The ceiling for one transaction is the 30,000,000-gas batch limit (`crates/types/src/worker/sealed_batch.rs:236-240`, checked against the sum of transaction gas limits at `crates/batch-validator/src/validator.rs:273-296`; genesis `gasLimit` `0x1c9c380` at `chain-configs/mainnet/genesis.yaml:23`), read.
- A transaction is also limited to 128 KiB of encoded size by reth's pool default (`vendor/reth/crates/transaction-pool/src/validate/constants.rs:7-12`), which an operator may raise only up to the minimum batch size (`crates/tn-reth/src/txn_pool.rs:298-307`), read.
- The draft EIP-8051 precompile takes a different input from these figures: an "expanded" public key of 20,512 bytes, a 2,420-byte signature and a 32-byte message.
  It covers only the NIST level II parameter set (ML-DSA-44) and prices a verification at 4,500 gas (source: https://eips.ethereum.org/EIPS/eip-8051, Draft, created 2025-10-15, opened 2026-12-03).
- Storing a key in that expanded form would take 642 slots, 14,188,200 gas, close to half the ceiling, and an ML-DSA-65 equivalent would be larger still (inferred).
  Any on-chain design should store the 1,952-byte standard encoding and expand it inside the verifier.

**Route 1: swapped registry with an on-chain ML-DSA check through a new precompile.**
- *On chain:* a new registry version, swapped in at a fork, adds `registerPqKey(pqPubkey, pqPop)` for an `Active` or `Staked` validator, stores the key in a new mapping appended after `claimableRewards` (`ConsensusRegistry.sol:72`), checks for duplicates, and adds `getCommitteePqPubkeys(epoch)`.
- *Node:* a new ML-DSA-65 verification precompile, gated to start at the fork, and a mainnet version of the code-swap machinery that today exists only in testnet builds (B.2, B.4).
- *Precompile:* yes; *code swap:* yes.
- *Ownership:* the validator's address authorises the call, and the registry checks the ML-DSA PoP on chain through the precompile.
- *Storage:* 62 slots per validator, about 1.5 million gas per registration including the precompile at a price in the EIP-8051 range, 5% of the ceiling (inferred).
- *Main risk:* two new consensus-critical components arrive together, in the contract that holds every stake and drives every epoch close.
  Any failure in the boundary block stops the node rather than diverging (`crates/tn-reth/src/evm/block.rs:69-71`), read, so a swap or migration bug halts the chain.
  The precompile is also open to every user, so its pricing and its handling of malformed input become new attack surface (inferred).

**Route 2: swapped registry, BLS cross-signature on chain, ML-DSA PoP checked by nodes.**
- *On chain:* as route 1, except that `registerPqKey` also takes a BLS signature over the post-quantum key's hash, the validator's address, the chain id and the registry's address, under a new intent scope.
  The registry checks it against the validator's stored BLS key through the existing `0x…b151` precompile.
  It stores the ML-DSA PoP signature next to the key, without checking it.
- *Node:* on reading the committee, each node verifies every ML-DSA PoP and treats a key that fails as absent.
  Duplicate keys must then be resolved among valid entries off chain too: a duplicate check on chain would let a whitelisted squatter block a victim with a key it cannot prove (inferred).
- *Precompile:* no; *code swap:* yes.
- *Ownership:* the validator's address (a Safe transaction, B.1 step 9) and the BLS key both authorise the binding on chain.
  The ML-DSA self-signature is checked by every node, deterministically, when it reads the committee.
- *Storage:* 62 plus 105 slots, about 4.0 million gas per registration, 13% of the ceiling (inferred).
- *Main risk:* the registry swap, as in route 1.
  The off-chain check must give the same answer on every node; that is the same exposure a precompile has, since both run native code outside the EVM (inferred).

**Route 3: only a hash on chain, with the key carried elsewhere.**
- *On chain:* one slot holding a hash of the post-quantum key, in the registry (swap) or in a separate contract (route 4).
  It is bound to the validator by its address and by a BLS cross-signature, as in route 2.
- *Where the key travels:* in the validator's published record and the release's chain configuration, in a new peer-to-peer request answered by each validator, or in both.
  The on-chain hash authenticates the key whatever channel delivers it, and the ML-DSA PoP can travel with it.
- *Precompile:* no; *code swap:* only if the hash lives in the registry.
- *Storage:* one or two slots, about 0.2 million gas including the BLS check (inferred).
- *Main risk:* availability.
  A node that cannot obtain a committee member's full key cannot check that member's post-quantum signatures, and a node syncing from genesis needs every historical key, so the keys need a permanent archive and a new network protocol (inferred).
  The saving, about 1.35 million gas once per validator, is small against the ceiling, so this route trades a cheap one-off cost for a permanent operational dependency.

**Route 4: a separate new contract, with no change to the registry's code.**
- *On chain:* a small new contract, here called the post-quantum key registry, deployed by an ordinary transaction from a dedicated deployer, so its address is known in advance.
  Alternatively it can be written into state at a fork, as the testnet's governance Safe fork wrote new contract code at epoch 554 (`crates/tn-reth/src/evm/block.rs:33-41`), read.
  Its `register(pqPubkey, pqPop, blsCrossSig)` would:
  - accept only an address that holds a ConsensusNFT, using the registry's public ERC-721 `ownerOf` view, which the registry itself uses for the same test (`StakeManager.sol:21`, `:316-323`), read;
  - read that validator's BLS key through the public `getBlsPubkey` (`ConsensusRegistry.sol:465-469`), read;
  - check the cross-signature through `0x…b151`, which accepts any message (B.1 step 4);
  - store the key and the PoP.
  It can also carry rotation from the start (B.6).
- *Node:* the release that activates hybrid consensus pins the contract's address and code hash, fails closed if either differs, and reads keys from it at the same pinned header as the committee.
  ML-DSA PoPs and duplicates are checked off chain, as in route 2.
- *Precompile:* no; *code swap:* no.
  Everything the contract needs already exists in v1.0.0, so registration can open, and all ten keys can be seen and checked, before anyone schedules the activation epoch (inferred).
- *Ownership:* as in route 2.
- *Storage:* as in route 2, about 4.0 million gas per registration (inferred).
- *Main risk:* the node now trusts a second contract.
  The pins must be exactly right, and the contract must be audited, though it is small and holds no value.
  Registration is authorised by secp256k1 (the Safe) and BLS, both breakable by a quantum computer, which is acceptable only because registration happens before such a computer exists; every later change must need the post-quantum key (B.6).

**Route 5: keys in the release's chain configuration for the ten, on chain only for later joiners.**
- *Off chain:* a new file next to `committee.yaml` lists each existing validator's ML-DSA key, its PoP and a BLS cross-signature, keyed by BLS key.
  It is embedded in the binary, as the mainnet committee file already is (`crates/types/src/genesis.rs:149`, written to the data directory at `crates/config/src/node.rs:185-188`), read.
  Nodes verify every signature on load and refuse to start on a mismatch.
- *On chain:* nothing for the ten; route 4 (or 1 to 3) for anyone who joins or changes keys later.
- *Precompile:* no; *code swap:* no.
- *Ownership:* checked by every node on load, and vouched for by the reviewed, signed release that carries the file.
- *Storage:* none on chain for the ten.
- *Main risk:* two sources of truth for the same kind of fact, chain state for later joiners and the binary for the ten.
  Any key change for one of the ten then needs a new release, and the release cannot be cut until the slowest operator has delivered its key (inferred).
  The on-chain route still has to be built, so this route only postpones it.

**Which route is least risky.**
Route 4 is the least risky, used for all validators including the ten (inferred).
- It leaves the registry alone: the contract holding all ten stakes keeps the exact bytes that genesis tested (`crates/config/src/node.rs:744-809`), read.
  The fatal-on-failure epoch close (B.4) is never exposed to a code swap.
- It needs no new precompile: ownership of the post-quantum key is checked by nodes off chain, and the binding is authorised on chain with tools that already exist.
- It separates registration from activation.
  Keys can be registered and checked weeks before the hybrid release activates, which turns the activation rule (B.5) into a simple check.
- Its storage, about 4 million gas per validator, is 13% of the per-transaction ceiling and is paid once per validator.

Route 5 is a reasonable fallback for the ten if deploying a contract ahead of the release is not wanted, at the price of a second code path.
Route 3 is a refinement worth taking only if the validator set grows to hundreds and the epoch-entry read of full keys becomes a cost (inferred).

**The working assumption does not hold.**
Neither a post-quantum verification precompile nor a registry code swap is needed before validators can register post-quantum keys for consensus (inferred from the routes above).
A precompile becomes necessary only when a contract itself must check an ML-DSA signature: post-quantum-authorised key rotation enforced inside a contract (B.6), post-quantum governance, or post-quantum smart accounts.
A registry code swap becomes necessary only to fold post-quantum keys into the registry itself, or to let a validator replace its BLS key without leaving (B.6).
Both are worth doing later, separately, each with its own audit.

## B.4 Storage layout and code-swap safety

A code swap replaces the registry account's runtime code in place and keeps its storage, balance and nonce.
The constructor never runs again.
Three things constrain the new code: the storage layout, the immutables, and the values the constructor set.

**Storage layout.**
The embedded artifact carries no `storageLayout` section (keys of `tn-contracts/artifacts/ConsensusRegistry.json`, ran), so the layout below is derived from the sources and has not been checked with the compiler (inferred).
Solidity lays out the state of every base contract before the derived contract's own.

| Slots | Contract | Variables |
|---|---|---|
| 0-5 | OpenZeppelin `ERC721` | `_name`, `_symbol`, `_owners`, `_balances`, `_tokenApprovals`, `_operatorApprovals` |
| 6-9 | `ERC721Enumerable` | `_ownedTokens`, `_ownedTokensIndex`, `_allTokens`, `_allTokensIndex` |
| 10-13 | `StakeManager` | `versions`, `balances`, `delegations`, then `stakeVersion` (`uint8`) |
| 13 (packed) | `Pausable`, `Ownable` | `_paused`, `_owner` |
| 14-50 | `ConsensusRegistry` | `currentEpoch`/`epochPointer`/`nextCommitteeSize` (packed), `undistributedIssuance`, `validators`, `blsPubkeyHashToValidator`, `epochInfo[4]`, `futureEpochInfo[4]` (three slots per entry), `blsPubkeys`, `validatorSets`, `eligibleValidatorCount`, `pendingVersionChanges`, `versionChangeRequests`, `claimableRefunds`, `topUpAuthorityRequired`, `claimableRewards` |

Sources: `lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/token/ERC721/ERC721.sol:23-34`, `…/ERC721/extensions/ERC721Enumerable.sol:18-22`, `…/utils/Pausable.sol:18`, `…/access/Ownable.sol:21` (all under `tn-contracts/`, mapped by `tn-contracts/remappings.txt`), `StakeManager.sol:22-25`, `ConsensusRegistry.sol:34-72`, read.
Solady's `ReentrancyGuard` uses a fixed slot far from this range (`lib/solady/src/utils/ReentrancyGuard.sol:18-21`), read.
The `_owner` value in slot 13 agrees with the planning note that slot `0x0d` of the genesis registry holds the governance Safe (inferred).
The rules that follow are inferred from this layout.
- New state may only be appended after `claimableRewards`, in `ConsensusRegistry` itself.
  The contract's own comments already state this rule (`ConsensusRegistry.sol:56-57`, `:71`), read.
- No variable may be added to `StakeManager` or to any library base: that would move every one of the registry's own slots.
- `EpochInfo` must not gain a field, because it sits in the fixed arrays `epochInfo[4]` and `futureEpochInfo[4]`, and a longer struct would move everything after them.
- `ValidatorInfo` sits only in a mapping, so a trailing field would not move other storage.
  But the node decodes `ValidatorInfo` and `EpochInfo` from view calls (`crates/tn-reth/src/env/epoch.rs:248-286`), read, so changing either changes the node's interface (inferred).
- A new `mapping(address => bytes)` for post-quantum keys at the tail is the simplest safe addition (inferred).

**Immutables.**
The registry inherits Solady's `EIP712`, which keeps five values in the runtime code rather than in storage: the deploying address, the chain id, the name hash, the version hash and the domain separator (`lib/solady/src/utils/EIP712.sol:39-43`, `:54-67`), read.
In the artifact these five 32-byte sites are all zero (artifact `deployedBytecode.immutableReferences` inspected; ran).
If the cached address or chain id does not match, Solady rebuilds the separator, but from the cached name and version hashes (`EIP712.sol:117-123`, `:268-288`, `:292-299`), read.
Zeroed sites therefore give a domain separator built from zero name and version hashes, which breaks the EIP-712 signatures `delegateStake` checks.
That defect shipped once and was fixed for mainnet genesis by splicing the code the constructor actually installed (issue #1278; `crates/tn-reth/src/env/genesis.rs:13-20`, `:513-519`; test at `crates/config/src/node.rs:744-809`), read.
A swap must patch the five sites with correct values, or carry no immutables at all (inferred).

**Values the constructor set.**
Everything the constructor wrote is in storage and survives a code-only swap: the NFT name and symbol, the genesis stake config, the committee, the keys and the NFTs (`ConsensusRegistry.sol:1572-1659`), read.
Any new variable that needs a starting value must be filled by a one-time system call in the swap block, because the constructor does not run (inferred, and the pattern the testnet used).

**Code size.**
The registry's runtime code is 35,248 bytes today (artifact, ran), above the 24,576-byte EIP-170 limit on ordinary deployments.
The genesis ceremony lifts that limit for this one deployment (`crates/tn-reth/src/env/genesis.rs:43-46`, read, which still gives the older figure of about 28.8 KB).
A swap writes code directly, so no limit applies, but each swap makes the registry harder to test with ordinary tooling (inferred).

**What the testnet's swap did.**
The testnet ran one registry swap, at epoch 407, together with a `WorkerConfigs` swap (`crates/types/src/forks.rs:73-180`), read.
The repository records that it ran: on 2026-09-22 the live testnet registry "carries the post-fork code" (`forks.rs:1265-1270`), read.
- *Trigger:* a compile-time epoch constant in testnet builds only.
  The swap fires once, as the first step of the block that closes epoch 406, before the boundary system calls, because those calls already needed the new code (`crates/tn-reth/src/evm/block.rs:24-32`, `:63-67`, `:845-849`), read.
- *Supply of new code:* the artifact's compile-time `deployedBytecode.object`, embedded in the binary (`block.rs:776-804`), read.
- *Safety gate:* it refuses to run unless the live code hash equals a pinned pre-swap hash (`block.rs:884-903`; `forks.rs:6-23`), read.
  It pins the post-swap hash too, because replaying the fork block must install identical bytes for ever (`forks.rs:25-37`; test at `forks.rs:2399-2414`), read.
- *Storage:* a code-only commit with an empty storage map, so the storage root is untouched (`block.rs:912-929`), read.
  It then calls `migrateValidatorSets()` to fill the appended per-status sets and the cached eligible count (`block.rs:931-938`; `ConsensusRegistry.sol:310-347`), read.
- *History:* the node chooses the old or new read interface by the registry's code hash, so blocks before the fork still replay byte for byte (`forks.rs:12-16`; `block.rs:526-536`), read.
- *Immutables:* nothing.
  The keccak of today's artifact equals the pinned post-swap hash `0xbd1ade…`, and its five immutable sites are zero (ran); the registry source and artifact have not changed since the commit that pin names (read-only `git log 0fb6b01..HEAD`, ran).
  So the testnet registry has, since epoch 407, most probably carried the zero-name, zero-version EIP-712 domain separator that issue #1278 fixed on mainnet (inferred; not checked against the live testnet).
- *Documentation drift:* `forks.rs:88-92` says the migration "does not re-key legacy entries" of the BLS reverse index, but the migration in the contract does re-key them (`ConsensusRegistry.sol:327-333`), read.

**What must be tested before a mainnet swap** (inferred from the above).
1. A compiler-generated storage-layout comparison between the deployed mainnet registry and the new one: every existing slot unchanged, additions only at the tail.
2. Immutables patched for chain 731 and the production address, with a test that `delegationDigest` matches an independently computed EIP-712 digest after the swap.
3. A pre-swap gate pinned to the mainnet genesis registry's code hash, and a pinned post-swap hash.
4. A mainnet code path for the swap: today's is testnet-only and would be new code in a mainnet build.
5. A legacy-read route for every view whose interface changes, and a replay from genesis across the fork with matching state roots.
6. Any migration call bounded well inside the 100,000,000-gas system-call limit (`crates/tn-reth/src/evm/mod.rs:90`, read).
7. A rehearsal on a throwaway chain id seeded from a copy of mainnet state, including an epoch close on the new code.
8. An external audit of the new contract and of the swap code, since a failure in the boundary block stops every node (`block.rs:69-71`).

## B.5 Activation rule at the upgrade epoch

**The facts the rule must respect.**
- The quorum is ⌊2n/3⌋ + 1 with one vote per member (`crates/types/src/committee.rs:1195-1199`, `:490-492`), read.
  For n = 10 that is 7, so three members can be faulty or absent.
- Forks are epoch numbers compiled into the binary (`crates/types/src/forks.rs:220-248`), read.
  The activation epoch, here called A, is fixed when the release is cut, and changing it needs another release.
- The committee that serves epoch A is chosen when epoch A−3 closes (B.1 step 7).
  Any rule about who sits in A's committee must already apply at that close.
- `concludeEpoch` reverts unless the new committee has exactly `nextCommitteeSize` members (`ConsensusRegistry.sol:115-117`), read.
  The node refuses to build a committee smaller than that size (`crates/tn-reth/src/evm/block.rs:2189-2195`), read.
  Either failure in the boundary block stops every node (`block.rs:69-71`), read.
  A node-side filter that drops members without keys, unless governance first lowers `nextCommitteeSize`, would therefore halt the chain (inferred).

**Options, for ten members and a quorum of seven** (k is the number of members with no valid post-quantum key at A; all rows inferred).

| Option | What happens at A | Consequence |
|---|---|---|
| Wait for all | A is armed only once all ten keys are registered and checked. | Full hybrid security from A. The upgrade date depends on the slowest operator. As a runtime rule ("activate at the first epoch when all have keys"), it makes the fork epoch depend on chain state, which complicates every fork-gated format and every replay. As a release gate, applied before the arming release is cut, it costs nothing at runtime. |
| Keep the missing in the committee, count only hybrid votes | Members without keys sit in the committee, but their votes cannot count. | Only 10−k usable votes against a quorum of 7. At k = 3 any single further fault stops the chain; at k ≥ 4 it stops at A. Never acceptable. |
| Keep the missing in the committee, accept their BLS-only votes | A mixed certificate is accepted. | Against a quantum adversary each such member is forgeable, so it uses up one of the three faults the committee tolerates. At k = 3 the committee tolerates no further fault against that adversary. It defeats the purpose and should not ship. |
| Exclude the missing | Governance lowers `nextCommitteeSize` to 10−k before A−3 closes, and the node's selection prefers keyed validators, using keyless ones only to fill a shortfall (the same pattern the node already uses for `PendingExit`, `block.rs:2215-2233`). | k = 1: n = 9, quorum 7, tolerates 2. k = 2: n = 8, quorum 6, tolerates 2. k = 3: n = 7, quorum 5, tolerates 2. k = 4: n = 6, quorum 5, tolerates 1. Excluded validators earn no rewards until they register, which is a strong incentive. It needs a governance transaction at the right moment and a change to committee selection. |
| Registration deadline D before A | Keys must be registered by the close of epoch D, with D at most A−3, so the committee chosen for A can be checked. | Readiness is visible on chain before A, and the operators who are late are known in time to act. It needs on-chain registration that works before the hybrid release, which route 4 gives and routes 1 and 2 do not, because they need the swap first (B.3). |

**Recommendation** (inferred).
Combine the deadline with a release gate and keep exclusion as a fallback.
1. Open registration through the separate contract (route 4) before the hybrid release exists.
2. Cut the release that arms A only once all ten keys are registered and every node-side check passes on the live data.
   A should sit at least three epoch boundaries after the release reaches the fleet, which at six-hour epochs is a matter of days, not weeks.
   Correction from the report's fact-check: the binding lead is the eight epochs between arming and activation that the fork rules ask for (`crates/types/src/forks.rs:941-955`; A2 and A5), which is longer than the three-epoch committee lead; registration therefore closes before the arming release is cut, at least eight epochs before A.
3. Build the exclusion path into the same release, for validators who join later or lose their key: keyed validators first, keyless ones only to fill a shortfall.
   Pair it with a governance runbook that lowers `nextCommitteeSize`, never below seven, and treat more than three missing keys as a reason to postpone A with a new release rather than activate.
4. Never accept BLS-only votes after A.
   Correction from the report's fact-check: under the staging Part A recommends (A4), this rule applies at stage 1 to epoch votes and consensus-result signatures only; DAG votes and certificates stay BLS-only by design until stage 2, so applying it to every vote at A would reject them all.

## B.6 Rotation and recovery

The registry has no rotation today (B.2).
This section sketches one, for the two keys separately, and then an emergency replacement of every key at once (all inferred unless cited).

**The identifier problem.**
A validator's consensus identifier is the BLAKE3 hash of its BLS public key (B.1 step 8), and its two network keys are derived from the BLS key too (B.1 step 1).
So replacing the BLS key changes the validator's consensus identity and its peer identities.
Replacing only the post-quantum key changes neither, provided the identifier stays derived from the BLS key.
Per-epoch consensus components are rebuilt at every epoch start (`crates/node/src/manager/node/start_epoch.rs:285-297`), read, so an identity that changes exactly at an epoch boundary fits the existing structure.
An identity that changes mid-epoch does not.
A cleaner long-term design would derive the identifier from the execution address, which never changes.
But the identifier is carried on the wire as the author of every header and vote (`crates/types/src/primary/header.rs:23`, `crates/types/src/primary/vote.rs:22-24`; serialisation at `crates/types/src/committee.rs:733-765`), read, so changing its derivation is a fork-gated wire change of its own and should not ride on this work.

**Rotating the post-quantum key** (route 4 contract, no registry change).
- *Call:* `rotatePqKey(newKey, newPop, oldKeySignature)`, sent from the validator's address.
- *Authorisation:* the validator's address, plus a signature by the current post-quantum key over the new key's hash, the validator's address, a rotation counter, the chain id and the contract's address, under its own intent scope.
  After a quantum computer exists, the address check (secp256k1, through the Safe) and any BLS signature give no protection, so the old post-quantum key's signature is the authorisation that matters.
- *Who checks the old key's signature:* nodes off chain when they read keys, as for the PoP; the contract stores it.
  A post-quantum precompile would let the contract check it itself, which is cleaner but not required.
- *Timing:* the contract records the new key as pending with an effective epoch at least one boundary away; nodes switch keys only at an epoch start.
  The delay gives the current key holder time to cancel.
- *Lost post-quantum key:* before activation, re-registration authorised by the address and the BLS key alone is acceptable, behind a delay of a few epochs.
  After activation, a validator that has lost its post-quantum key should leave and re-join under a new address, as today.
  Any recovery that skips the post-quantum key reopens the quantum attack it exists to close.

**Rotating the BLS key** (needs a registry code swap, because only the registry can change `blsPubkeys`).
- *Call:* `rotateBlsKey(newBlsKey, newBlsPop)`, sent from the validator's address.
  After activation it must also carry a signature by the post-quantum key.
- *PoP:* still required for the new BLS key, for the rogue-key reason in B.1.
  The duplicate check must keep the old key's identifier marked as spent, so it can never be registered again.
- *Timing:* the new key waits in a pending slot and is applied inside the epoch-closing system call, so the read at the next epoch start, pinned to that closing block, returns it.
  The validator then appears under a new identifier from the next epoch.
- *Node:* historical certificates must still verify against the keys in force at the time.
  The node already pins committee reads to a chosen block (`crates/tn-reth/src/env/epoch.rs:410-420`), read, but every caller would have to pin to the epoch's own start state rather than a later one.
  The published peer maps keyed by BLS key go out of date (B.2).

**Emergency replacement of every key at once.**
This would be needed if BLS12-381 or ML-DSA were broken, or a key-generation flaw were found.
It should go through the fork mechanism, because no transaction can be trusted if the signature scheme authorising it is broken.
1. Each operator generates new keys offline and delivers the public keys and PoPs out of band.
   The release builders confirm each delivery with the operator through a channel that does not rely on the broken scheme.
2. The release embeds the table of new keys and an epoch F.
   In the block that closes epoch F−1, the node writes the new keys into state directly: storage writes into the registry and the post-quantum key contract, or a one-time system-only function, as `migrateValidatorSets` was on the testnet.
   There is precedent: the testnet's governance Safe fork wrote storage slots directly at a boundary (`crates/tn-reth/src/evm/block.rs:1434-1446`), read.
3. Committees are lists of addresses, so the committees already chosen for F, F+1 and F+2 stay valid and simply read the new keys at each epoch start.
   Every identifier and every peer identity changes at F, so the bootstrap and peer files must change in the same release.
4. Doing the same by leaving and re-joining would take at least three epochs per validator, a new address each and a spare stake each (B.2), and cannot be done for all ten at once while the committee size check holds.
   The fork route is the only realistic one.

## B.7 Effort

Scale, in engineer-weeks of implementation and test, excluding calendar time spent waiting for audits: **S** under 1, **M** 1 to 3, **L** 3 to 8, **XL** more than 8.
These are judgements from the code read for this part, not measurements (inferred).

| Item | Size | What drives it |
|---|---|---|
| `keytool`: ML-DSA-65 key generation, passphrase wrapping, PoP, BLS cross-signature, export of call arguments | M | Choosing and pinning an ML-DSA crate; a new key file beside `bls.kw` with the same wrapping (`crates/config/src/keys.rs:261-343`); a new intent scope. |
| Separate post-quantum key contract (route 4), with rotation and delay | M | Small surface and no value held; invariant and fuzz tests; pinning its address and code hash in the node. External audit: about one auditor-week. |
| Node: read keys at epoch start, carry them in the committee, verify PoPs and rotation signatures off chain, resolve duplicates | L | The committee type has fork-gated wire layouts (`crates/types/src/committee.rs:495-507`), so a new field is a gated format change. Every node must reach identical verdicts, which needs replay and determinism tests. |
| Committee selection that prefers keyed validators, plus the activation gate and governance runbook (B.5) | S to M | Mirrors the existing `PendingExit` back-fill; the danger is the fatal boundary, so it needs boundary tests at sizes 6 to 10. |
| Keys in the release's chain configuration (route 5, fallback only) | S | Embedded file, load-time checks. |
| ML-DSA verification precompile (not on the critical path) | M, plus audit | EIP-8051 does not fit as drafted (level II only, expanded keys), so the interface and gas price are Telcoin's own; fork gate; malformed-input fuzzing. |
| Registry code swap on mainnet (routes 1 and 2, or BLS rotation) | XL, plus a full registry audit | A mainnet swap path does not exist yet; immutable patching; a compiler storage-layout diff; legacy-read routing; replay from genesis; rehearsal on a copy of mainnet state. The single testnet swap needed a long pre-deploy checklist (`crates/types/src/forks.rs:129-179`). |
| BLS key rotation inside the registry | L on top of the swap | Identifier and peer identity change at the boundary; historical key reads pinned per epoch. |
| Emergency re-key fork, prepared and rehearsed in advance | M | Direct state writes at a boundary, out-of-band key collection, peer-file regeneration. |

The least risky path (route 4, `keytool`, the node read path and the activation gate) comes to about M + M + L + M, roughly 7 to 14 engineer-weeks plus one small contract audit.
Correction from the report's fact-check: on this document's own scale (S under 1, M 1 to 3, L 3 to 8) the four rows sum to 6 to 17 engineer-weeks, or 5.5 to 17 with the activation gate at S as its row allows, so "7 to 14" does not follow from the table.
Only the contract and `keytool` rows (2 to 6 engineer-weeks) need no network upgrade; the node read path and keyed-first selection (3.5 to 11) ship with the first upgrade.
The read path overlaps item 6 of Part A and `keytool` overlaps item 7, both of which stage 1's 13.5 to 24 already counts.
That excludes the hybrid certificate and epoch-certificate work, which other parts of this document size.
Choosing routes 1 or 2 instead adds the XL swap and a full registry audit, and route 1 adds the precompile.

## B.8 Comparison with the strategy document's section 7

| Strategy row | Strategy rating | This review | Why |
|---|---|---|---|
| P0 "PQ validator key registration and genesis configuration" | Medium | Medium for registration, if it is done beside the registry (route 4). The "genesis configuration" half is no longer available. | Mainnet launched with BLS-only keys, so registration must be added to a live chain. Without a registry swap it is a small contract, `keytool` work and a node read path (B.3, B.7). |
| P0 "PQ-secured validator registry and governance" | Medium–high | High, and better split in two. | Registering keys does not need the registry to change. Making the registry itself post-quantum-secured (rotation checked inside the contract, a post-quantum owner) needs a swap of a non-upgradeable contract with no mainnet swap path, and a precompile: XL (B.4, B.7). The owner and the validator addresses are Safes controlled by secp256k1 keys (B.1 step 9; owner per planning notes), so governance hardening is account-level work, separate from validator keys. |
| P1 "ML-DSA EVM precompile" | Medium | Medium, but off the critical path for validator keys. | Ownership of a post-quantum key can be checked by nodes off chain (B.1, B.3). The draft EIP-8051 covers only ML-DSA-44 with 20,512-byte expanded keys, so it does not fit the ML-DSA-65 choice as written (source above). |
| Section 3: "Proof of possession: Support PQ key ownership verification" | (no rating) | Needed for hygiene, not for the rogue-key reason. | One-by-one verification has no aggregate key to attack; duplicate refusal and signer identity in every signed message do the essential work (B.1). |
| Section 3: "Validator key rotation: Require PQ authorization" | (no rating) | Agree. | No rotation exists today, for either key (B.2). Post-quantum key rotation fits the separate contract; BLS rotation needs the registry swap (B.6). |

Two smaller corrections to the strategy document affect these rows.
- It lists a BLS public key as 48 bytes and a signature as 96 bytes.
  Telcoin Network uses the opposite arrangement: 96-byte G2 public keys and 48-byte G1 signatures (`crates/tn-reth/src/evm/bls_precompile/mod.rs:30-33`), read.
- Its case for doing this "at genesis" no longer applies.
  History before the activation epoch stays signed by BLS alone whatever route is chosen (inferred).

## Not verified (Part B)

- Live mainnet state: that the registry still carries its genesis code and ten unchanged validators, its owner value, and each validator Safe's owners and threshold; no endpoint was queried.
- The testnet registry's EIP-712 domain separator since the epoch-407 swap: inferred to be built from zero name and version hashes from the swapped bytes, not read from the live chain.
- The storage layout in B.4: derived from the sources, not produced by the compiler.
- That consensus certificates carry aggregated BLS signatures: taken from the consensus inventory, not re-read for this part.
- FIPS 204 details: that `tr` is a hash of the public key, the ML-DSA-65 matrix dimensions, and the size of an expanded ML-DSA-65 key.
- That independent ML-DSA implementations agree on every malformed input, which the off-chain check (and any precompile) depends on.
- Calldata pricing and the EIP-7623 floor in the pinned revm; whole-transaction gas totals in B.3 are estimates, not executed.
- The mainnet stake per validator: taken from the genesis command's default of 1,000,000 TEL, not decoded from genesis state.
- That every caller of the historical key reads pins to the epoch's own start state (`crates/node/src/engine/inner.rs:400-445` not read).
- All effort sizes in B.7.

Documentation that disagrees with the code, found along the way (all read):
- `crates/types/src/forks.rs:88-92` says the testnet migration does not re-key the BLS reverse index; `ConsensusRegistry.sol:327-333` does.
- `crates/tn-reth/src/env/genesis.rs:43-46` gives the registry's code as about 28.8 KB; the artifact is 35,248 bytes.
- `crates/types/src/crypto/bls_signature.rs:153-156` describes an uncompressed key in the PoP message; the code uses the compressed key.
