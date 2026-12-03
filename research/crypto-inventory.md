# Cryptographic inventory of Telcoin Network at mainnet v1.0.0

Internal working document.
Not for publication as written.

Date: 3 December 2026.
Code: telcoin-network tag `v1.0.0`, commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`, with the contracts submodule at the commit that tag pins.
All `path:line` references are relative to the root of that checkout, as read on 3 December 2026.

## Method

Every claim in the planning-stage inventory was re-checked by opening the cited lines in the v1.0.0 source, and each was marked confirmed, corrected or not found.
Where a planning note and the code disagree, the code decides, and the disagreement is listed in the corrections table.
Each statement below says how it is known: **read** (the lines were opened), **inferred** (reasoning from lines that were read) or **not verified**.

## Exposure vocabulary

The two exposure columns use three fixed terms.

- `breaks`: the attack yields a forgery or recovers a secret key, so the protection no longer holds.
- `weakens`: the attack lowers the security margin without defeating it, and the entry says by how much.
- `none known`: no published attack of that kind applies to the mechanism.

"Large quantum computer" means a fault-tolerant machine able to run Shor's algorithm (which solves the discrete-logarithm problem behind elliptic-curve signatures) and Grover's algorithm (which gives at most a square-root speed-up to brute-force search, so a 256-bit preimage search drops to about 2^128 operations).
"Classical break of elliptic curves" means a hypothetical non-quantum advance that solves discrete logarithms on the curves in use, here BLS12-381, secp256k1, Ed25519 and P-256.

# Part A: consensus side

This part covers the consensus layer: batches, headers, votes, certificates, the committed order, the consensus and epoch chains, randomness, and the validator's BLS key.
The execution layer, contracts and upgrades are in Part B, and node-to-node links are in Part C.
Unless a note says otherwise, every `path:line` below was **read** at v1.0.0, and every exposure entry is **inferred** from the mechanism the cited lines implement.

## A1. Inventory table

Two terms recur.
A *digest* is the fixed-length output of a hash function.
*BLS12-381* is the pairing-friendly elliptic curve behind the validators' BLS signatures; the code uses the "min-sig" variant from the `blst` library, with 48-byte signatures and 96-byte compressed public keys (`crates/types/src/crypto/bls_keypair.rs:4`, `crates/types/src/crypto/bls_public_key.rs:90-100`, `crates/types/src/crypto/bls_signature.rs:81-91`).
Every BLS signature uses one hash-to-curve tag, `BLS_SIG_BLS12381G1_XMD:SHA-256_SSWU_RO_NUL_` (`crates/types/src/crypto/bls_keypair.rs:27`), and message types are kept apart by a 3-byte intent prefix of scope, version and application (`crates/types/src/crypto/intent.rs:9-10`, `crates/types/src/crypto/intent.rs:59-67`, `crates/types/src/crypto/intent.rs:106-114`).
BLAKE3 here always means a 32-byte output (`crates/types/src/crypto/mod.rs:266-268`).

| What is protected | Mechanism | Primitive and parameters | Where (path:line) | Exposure to a large quantum computer | Exposure to a classical break of elliptic curves | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| Batch (a worker's list of transactions) | Digest of the encoded batch; the header lists batch digests | BLAKE3-256 over transactions, epoch, beneficiary, base fee, worker id | `crates/types/src/worker/sealed_batch.rs:135-149` | `weakens`: Grover's square-root speed-up cuts a 256-bit preimage search to about 2^128 | `none known` | Batches carry no signature of their own; they are bound to consensus only through the header that lists their digest. `received_at` is excluded (`sealed_batch.rs:105-107`). |
| Header (a validator's proposal for one round) | Digest of the header's exact wire bytes | BLAKE3-256; preimage includes author id, round, epoch, timestamp, batch digests, parent digests, latest execution block and the seed signature | `crates/types/src/primary/header.rs:620-630`, `crates/types/src/primary/header.rs:295-329` | `weakens` (as above) | `none known` | A header has no author signature of its own (`header.rs:21-69`). It becomes authoritative only through the certificate over it. |
| Vote and certificate digest | Both reuse the header digest | BLAKE3-256 | `crates/types/src/primary/vote.rs:133-139`, `crates/types/src/primary/certificate.rs:483-489` | `weakens` | `none known` | Votes and certificates sign the same message: the encoded intent prefix plus header digest (`vote.rs:36-39`, `certificate.rs:282-284`). |
| Committed sub-DAG (the set of headers one leader commits) | `ConsensusDigest` over the ordered header digests, reputation scores, commit timestamp and seed-chain value | BLAKE3-256 | `crates/types/src/primary/output.rs:904-923` | `weakens` | `none known` | Certificate aggregate signatures are not in the digest (`output.rs:909-910`), but each header digest covers that header's seed signature. The sub-DAG stores headers without certificates (`output.rs:417-420`, `output.rs:448-451`). |
| Consensus header chain | Each `ConsensusHeader` digest covers the parent digest, the sub-DAG digest, the number and a zero 32-byte extra field | BLAKE3-256 | `crates/types/src/primary/block.rs:42-57`, `crates/types/src/primary/block.rs:67-80` | `weakens` | `none known` | The code comment states consensus digests are BLAKE3, not Keccak-256 (`block.rs:17-18`). |
| Consensus result digest | Digest of epoch, round, number and consensus header digest, which validators sign after executing | BLAKE3-256 | `crates/types/src/primary/block.rs:122-166` | `weakens` | `none known` | Signed as shown in the "consensus result signature" row. |
| Epoch record chain | `EpochDigest` of the whole encoded record; each record holds its parent's digest, both committees, the final execution block and the final consensus header | BLAKE3-256 | `crates/types/src/primary/epoch.rs:21-47` | `weakens` | `none known` | The record is accepted only with an epoch certificate (row below). |
| Validator identifier | `AuthorityIdentifier` is the digest of the compressed BLS public key | BLAKE3-256 of 96 bytes | `crates/types/src/committee.rs:296-301` | `weakens` (the hash); the key it names is broken (BLS rows) | `none known` for the hash | The committee is ordered by this identifier (`committee.rs:967-970`), which fixes the leader rotation. |
| Vote signature | Each voter signs intent (scope `ConsensusDigest`, application `Consensus`) plus header digest | BLS12-381 min-sig, single signature | `crates/types/src/primary/vote.rs:31-48`, `crates/types/src/crypto/mod.rs:290-294` | `breaks`: Shor's algorithm recovers a BLS secret key from its public key, so votes can be forged | `breaks` (if the break covers the BLS12-381 groups) | Voters refuse to vote until the header's seed signature checks out (`crates/consensus/primary/src/network/handler.rs:1548-1576`). |
| Certificate | One aggregated BLS signature plus a roaring bitmap of signers; built only from a quorum; verified by counting signers against the quorum threshold, then one aggregate verification over the same message for each signer's key | BLS12-381 aggregate; quorum 2N/3+1 (7 of 10) | `crates/types/src/primary/certificate.rs:29-38`, `certificate.rs:130-155`, `certificate.rs:225-251`, `certificate.rs:269-292`, `crates/types/src/crypto/bls_signature.rs:269-287` | `breaks`: with seven recovered keys an attacker can certify any header | `breaks` (as above) | A fetched certificate that is the parent of a directly verified one may be marked verified "indirectly", by hash link, without its own signature check (`certificate.rs:449-455`). Same-message aggregation relies on proof of possession against rogue-key attacks (inferred). |
| Header seed signature | The author signs a canonical message of epoch, round and the previous epoch record's digest; one valid value per author and round because BLS is deterministic | BLS12-381, intent scope `EpochCloseSeed` | `crates/types/src/primary/epoch.rs:259-297`, `crates/types/src/primary/header.rs:42-54`, verified at `crates/consensus/primary/src/network/handler.rs:1562-1576` | `breaks`: a recovered key lets anyone compute that validator's seed signatures for every future round | `breaks` | On mainnet the field is on the wire from genesis (`crates/types/src/forks.rs:259-293`). |
| Proof of possession | The validator signs intent prefix `0x000000`, its compressed public key and its execution address | BLS12-381 over 119 bytes | `crates/types/src/crypto/bls_signature.rs:198-214`, `crates/config/src/keys.rs:585-599` | `breaks` | `breaks` | Code comments say the `ConsensusRegistry` checks it through a native BLS precompile (`bls_signature.rs:198-205`); the contract is covered in Part B. An Ed25519 proof function also exists (`crates/types/src/crypto/network.rs:109-141`) but nothing calls it. |
| Consensus result signature | After executing an output each validator signs the consensus result digest and gossips it; a receiver accepts the hash once N/3+1 distinct committee keys have signed it | BLS12-381, intent scope `ConsensusDigest`; threshold N/3+1 (4 of 10) | `crates/consensus/executor/src/subscriber.rs:887-910`, `crates/consensus/primary/src/network/handler.rs:706-771` | `breaks`: four recovered keys suffice to make nodes accept a false tip hash | `breaks` | The signer must belong to the previous, current or next committee (`handler.rs:718-729`). This is the lowest signature threshold on the consensus side. |
| Epoch certificate | Outgoing committee members sign the record digest; votes are aggregated into one signature plus bitmap; valid with 2N/3+1 signers of the record's own committee | BLS12-381 aggregate, intent scope `EpochBoundary` | `crates/types/src/primary/epoch.rs:49-57`, `epoch.rs:59-111`, `epoch.rs:184-221` | `breaks`: five recovered keys of a ten-member committee let an attacker certify a record for that epoch, including a false next committee (the record may name a committee shrunk to seven, whose quorum is five; section A3) | `breaks` | This is the only signature a syncing node checks for history (section A3). |
| Leader selection | Round-robin over the committee sorted by identifier, `(round/2 - 1) mod N`; a poorly scoring leader is swapped for a good one chosen by a ChaCha12 generator seeded only by the round number | Fixed rule; ChaCha12 as a public deterministic shuffle, not a secret | `crates/consensus/primary/src/consensus/leader_schedule.rs:308-330`, `leader_schedule.rs:215-245` | `none known` | `none known` | Predictable by design. A leader is committed with support from N/3 rounded up (4 of 10) in the next round (`crates/consensus/primary/src/consensus/bullshark.rs:264-278`). |
| Epoch seed chain | Each epoch starts from a constant root; every commit folds in the leader's round and seed signature | Keccak-256 with domain tags `TN_EPOCH_SEED_ROOT_V1` and `TN_EPOCH_SEED_FOLD_V1` | `crates/types/src/primary/seed_chain.rs:33-37`, `seed_chain.rs:81-84`, `seed_chain.rs:115-124`, `crates/consensus/primary/src/consensus/bullshark.rs:316-347` | `breaks` (unpredictability): the hash is only weakened, but the inputs are BLS seed signatures, which a key holder can compute in advance | `breaks` (same reason) | The module documents an accepted last-actor bias even without any break: the closing leader can withhold a proposal whose seed it dislikes (`seed_chain.rs:20-27`). |
| Committee shuffle seed | The seed-chain value at the epoch's closing commit seeds the shuffle that picks the next committee; it is written to the closing block's `extra_data` | Keccak-256 seed chain (above) | `crates/types/src/primary/output.rs:327-329`, `crates/tn-reth/src/payload.rs:91-100`, `crates/tn-reth/src/evm/block.rs:2136-2137`, `crates/node/src/manager/node/close_epoch.rs:1105-1116` | `breaks` (unpredictability, as above) | `breaks` | Covered by the sub-DAG digest, so nodes agree on it; agreement is not unpredictability. |
| PREVRANDAO (the EVM randomness value, stored as `mix_hash`) | Keccak-256 of a domain tag, the seed-chain value, the consensus block number and the batch index | Keccak-256, domain `TN_PREVRANDAO_V1` | `crates/types/src/primary/output.rs:336-386`, `crates/engine/src/payload_builder.rs:241`, `payload_builder.rs:343`, `crates/tn-reth/src/evm/block.rs:2161` | `breaks` (unpredictability, as above) | `breaks` | Active from genesis on mainnet builds (`crates/types/src/forks.rs:393-428`). The code warns contracts not to rely on it alone (`output.rs:348-356`). |
| Order of headers within a round | Stable sort by round, then by BLAKE3 of a domain tag, the next seed-chain value and the header digest | BLAKE3-256, domain `TN_INTRA_ROUND_ORDER_V1` | `crates/consensus/primary/src/consensus/utils.rs:17`, `utils.rs:101-135` | `breaks` (unpredictability of the order, as above); the rule itself stays deterministic | `breaks` (same) | Active from genesis on mainnet builds (`crates/types/src/forks.rs:687-731`). |
| BLS key generation | 32 bytes from a ChaCha12 generator seeded from the operating system, passed to `blst` key generation | `StdRng::from_os_rng`, `blst` `key_gen` | `crates/config/src/keys.rs:479-480`, `crates/types/src/crypto/bls_keypair.rs:33-41` | `none known` for generation; the resulting key is exposed as in the BLS rows | `none known` | The secret key is a 32-byte scalar (`bls_keypair.rs:43-45`). |
| BLS key at rest | `bls.kw` holds Base58 of salt (12 bytes), nonce (12 bytes) and ciphertext; the wrapping key comes from the passphrase | AES-256-GCM-SIV; PBKDF2-HMAC-SHA256 with 1,000,000 iterations | `crates/config/src/keys.rs:3-10`, `keys.rs:39`, `keys.rs:47-49`, `keys.rs:261-294` | `weakens`: Grover halves the effective AES key length to about 128 bits; the passphrase's own strength is the practical limit | `none known` | The reader also accepts a file wrapped at one iteration, with a loud warning (`keys.rs:41-44`, `keys.rs:321-345`). A cleartext `bls.key` exists without a passphrase (`keys.rs:492-499`), but a node refuses to start on mainnet with one (`crates/telcoin-network-cli/src/node.rs:510-526`). |
| Derived network keys | The Ed25519 secret is the BLAKE3 digest of a BLS signature over a public seed string (`primary network keypair`, `worker network keypair`); never stored | BLS12-381 signature, BLAKE3-256, Ed25519 | `crates/config/src/keys.rs:244-254`, `keys.rs:402-416`, `keys.rs:481-509`, `keys.rs:601-609` | `breaks`: Shor breaks Ed25519 directly, and a recovered BLS key also yields every network key | `breaks` | One root key: whoever holds the BLS secret holds the node's network identity. The seed string is signed raw, without an intent prefix (`keys.rs:605`). Transport use is in Part C. |
| Execution address | Each committee entry pairs the BLS key with an EVM address that receives fees and rewards; the node holds the address, not its private key | secp256k1 type aliases only | `crates/types/src/crypto/mod.rs:261-264`, `crates/types/src/committee.rs:286-288` | See Part B | See Part B | The mainnet genesis committee's addresses are of the form `0x…07a00005eedN` (`chain-configs/mainnet/committee.yaml:3-32`). |

## A2. How a block becomes final

Each step says whether it rests on a hash, a fixed rule or a signature.

1. A worker packs transactions into a batch, and the batch is identified by its BLAKE3 digest; the batch itself is not signed (`crates/types/src/worker/sealed_batch.rs:135-149`).
   **Hash.**
2. A validator proposes a header listing batch digests and parent certificate digests, and the header's identity is the BLAKE3 digest of its wire bytes, which include the author's BLS seed signature (`crates/types/src/primary/header.rs:21-69`, `header.rs:620-630`).
   **Hash**, over a field that is a **signature**.
3. Before voting, a validator checks that the peer asking for the vote is the header's author and that the seed signature verifies, then signs a BLS vote over the header digest (`crates/consensus/primary/src/network/handler.rs:1016-1028`, `handler.rs:1548-1576`, `crates/types/src/primary/vote.rs:31-48`).
   **Signature**; the author check leans on the transport identity covered in Part C.
4. When 2N/3+1 votes (7 of 10) are in hand, they are aggregated into a certificate with a signer bitmap, and every receiver counts the signers and verifies the aggregate before accepting it (`crates/types/src/primary/certificate.rs:130-155`, `certificate.rs:225-292`).
   **Signature.**
5. Each even round has one leader, fixed by round-robin over the committee sorted by identifier, with a deterministic swap for poorly scoring leaders (`crates/consensus/primary/src/consensus/leader_schedule.rs:215-245`, `leader_schedule.rs:308-330`).
   **Fixed rule.**
6. The leader's certificate is committed once certificates in the next round carrying at least N/3 rounded up of the voting power (4 of 10) list it as a parent (`crates/consensus/primary/src/consensus/bullshark.rs:264-278`).
   **Fixed rule**, applied to certificates that each rest on a signature.
7. The committed sub-DAG is the leader plus its not-yet-committed ancestors, found by a depth-first walk and sorted by round, then within a round by a BLAKE3 key that mixes in the epoch seed-chain value (`crates/consensus/primary/src/consensus/utils.rs:21-111`, `utils.rs:113-135`).
   **Fixed rule and hash**, but the seed-chain value is derived from BLS seed signatures (`crates/types/src/primary/seed_chain.rs:115-124`).
8. The sub-DAG receives a BLAKE3 digest over its header digests, reputation scores, commit timestamp and seed-chain value, and it is stored with headers only, not certificates (`crates/types/src/primary/output.rs:904-923`, `output.rs:448-451`).
   **Hash.**
9. A `ConsensusHeader` links the sub-DAG to the previous consensus header by BLAKE3 parent digest and a running number (`crates/types/src/primary/block.rs:42-80`).
   **Hash.**
10. The executor fetches every listed batch by its digest, and the engine builds one EVM block per batch, or a single empty block when the output holds no batch (`crates/consensus/executor/src/subscriber.rs:1066-1145`, `crates/engine/src/payload_builder.rs:239-253`, `payload_builder.rs:336-360`).
    **Hash** lookup.
11. Every executed block carries consensus values in its header: `parent_beacon_block_root` holds the consensus header digest, `ommers_hash` the batch digest, `nonce` the leader's epoch and round as `epoch << 32 | round`, `difficulty` the batch index and worker id as `batch_index << 16 | worker_id`, `mix_hash` the PREVRANDAO value, and `extra_data` the committee-shuffle seed on the epoch's closing block and nothing on other blocks (`crates/tn-reth/src/evm/block.rs:2131-2173`, `crates/tn-reth/src/evm/config.rs:252`, `crates/tn-reth/src/payload.rs:37-100`, `payload.rs:163-170`).
    At epoch close the node checks its closing block's beacon root, nonce epoch and `extra_data` against the epoch record (`crates/node/src/manager/node/close_epoch.rs:1746-1784`).
12. After executing, each validator signs a consensus result over the epoch, round, number and consensus header digest and gossips it, and a node that is not voting accepts that header as the tip once N/3+1 committee members (4 of 10) have signed the same result (`crates/consensus/executor/src/subscriber.rs:887-910`, `crates/consensus/primary/src/network/handler.rs:706-771`).
    **Signature.**

In short, once the set of certificates is fixed, the order of transactions follows from hashes and fixed rules alone (inferred from steps 5 to 9).
Which headers become certificates, and the seed value that breaks ties within a round, rest on BLS signatures (steps 3, 4 and 7).

## A3. How a node that starts from nothing decides which history is real

**Trust anchor.**
The only anchor is the genesis committee's BLS public keys, read from local configuration.
The epoch-0 record is checked against `get_committee_keys(0)` with an all-zero parent digest (`crates/storage/src/epoch_records.rs:1236-1238`), and the offline state import, `db load-state`, names the genesis committee as "the trust root for record verification" (`crates/telcoin-network-cli/src/db.rs:1720-1755`).
For mainnet that committee is the ten keys in `chain-configs/mainnet/committee.yaml:3-32`.

**How an epoch record is accepted.**
A downloaded record and its certificate pass only if all four checks hold (`crates/storage/src/epoch_records.rs:401-417`):

- the record is for the epoch slot that was requested;
- its parent digest equals the BLAKE3 digest of the previous trusted record (all zeros for epoch 0);
- its committee equals the previous record's `next_committee`, or is a subset of it with at least four members and at least two thirds of the expected size (`crates/types/src/primary/epoch.rs:145-162`);
- the certificate is over this record's digest, its bitmap names at least 2N/3+1 members of the record's own committee, and the aggregate BLS signature verifies (`crates/types/src/primary/epoch.rs:59-90`, `epoch.rs:109-111`).

The code documents that the two-thirds rule holds per step only, so a run of shrinking committees can fall to a quorum no larger than the original committee's fault bound (`crates/types/src/primary/epoch.rs:132-144`).

**How consensus headers are fetched and checked.**
The node starts from a hash it already trusts and walks backwards: it asks a peer for the output with that number, checks that the decoded header's digest equals the expected hash before buffering any batch, then continues with that header's `parent_hash` (`crates/state-sync/src/consensus.rs:222-292`).
A trusted hash comes either from a verified epoch record's `final_consensus` field (`crates/types/src/primary/epoch.rs:36-38`) or from gossiped consensus results signed by N/3+1 members of a committee in the current window (`crates/consensus/primary/src/network/handler.rs:489-521`, `handler.rs:706-771`).
Each epoch record also carries `final_state`, the number and hash of the epoch's last executed block (`crates/types/src/primary/epoch.rs:32-35`), and a node stops if its own closing block does not match it (`crates/node/src/manager/node/close_epoch.rs:1090-1100`).

**Whether certificate signatures are re-checked for history.**
They are not, because historical data no longer contains them: the committed sub-DAG keeps headers and drops certificates (`crates/types/src/primary/output.rs:417-420`, `output.rs:448-451`).
A search of `crates/state-sync/src` and the storage pack and epoch-record code found no call that re-verifies the seed signatures inside historical headers either (grep for `seed_signature`, `EpochSeedMessage` and `.verify(`; matches were in tests only).
So history rests on one BLS check per epoch (the epoch certificate) and on BLAKE3 links from there down to each batch (inferred from the above).

**Whether an operator can pin a trusted checkpoint.**
No.
A search of `crates/telcoin-network-cli/src` and `crates/config/src` for `checkpoint`, `trusted`, `weak`, `anchor` and `pin` found no flag, configuration key or environment variable that pins an epoch record, a consensus header hash or a block hash.
What does exist:

- `trusted_nodes`, a map of peer "hubs" that the code describes as "dial hints and retention policy, never proof of remote identity" (`crates/config/src/network.rs:82-86`);
- `bootstrap_peers`, dial hints for discovery (`crates/config/src/network.rs:73-81`);
- `db load-state`, which installs an exported state bundle but first verifies the bundle's whole epoch-record chain from the genesis committee (`crates/telcoin-network-cli/src/db.rs:195-214`, `db.rs:1589-1645`, `db.rs:2105-2135`);
- the environment variables `EXECUTION_ADDRESS`, `HEALTHCHECK_TCP_PORT`, `TN_ALLOW_FAUCET_ON_CHAIN`, `TN_BLS_PASSPHRASE`, `TN_BLS_PASSPHRASE_CREDENTIAL`, `TN_EXTERNAL_PRIMARY_ADDR`, `TN_EXTERNAL_WORKER_ADDRS`, `TN_PASSPHRASE_SOURCE` and `TN_TRACING_URL`, none of which concerns history.

**Consequence (inferred).**
Anyone holding the BLS secret keys of five of the ten members of any one committee can certify a false record for that epoch, including a `next_committee` of their own keys, and from there build a record chain and consensus chain that passes every check above.
Five is enough, not seven: the record may name a committee shrunk to seven of the expected ten, and the quorum is counted against the record's own committee, so it is two thirds of seven plus one (`crates/types/src/primary/epoch.rs:85-111`, `epoch.rs:145-162`; the comment at `epoch.rs:102` gives this example, as does `crates/state-sync/src/epoch.rs:192-193`).
An earlier version of this note said seven; the fact-check of the report corrected it.
A node syncing from genesis has no way to tell that chain from the real one.
A node that already holds the real records keeps them, since stored epoch records are first-write-wins (`crates/types/src/primary/seed_chain.rs:73-76`), but it would see two conflicting histories rather than a proof of which is real.

## A4. Committee facts

- **Size at mainnet genesis: ten.**
  `chain-configs/mainnet/committee.yaml` lists ten `protocol_key` entries for epoch 0 with one worker each (`committee.yaml:1-35`; counted with `grep -c protocol_key:`).
  These keys differ from the ten discarded placeholder keys the genesis tooling refuses (`crates/telcoin-network-cli/src/genesis/mod.rs:898-918`).
- **Voting power: equal.**
  Every authority has power one (`crates/types/src/committee.rs:23-26`), total power is the member count (`committee.rs:490-492`), and the committee file has no power field.
- **Quorum: 2N/3+1 with integer division, 7 at N = 10** (`crates/types/src/committee.rs:476-481`, `committee.rs:1195-1199`).
  It is used for certificates.
- **Validity: N/3 rounded up, 4 at N = 10** (`crates/types/src/committee.rs:483-488`).
  It is the support a leader needs to be committed (`crates/consensus/primary/src/consensus/bullshark.rs:275`).
- **Epoch certificate: 2N/3+1, 7 at N = 10**, counted against the record's own committee (`crates/types/src/primary/epoch.rs:109-111`).
- **Consensus result: N/3+1, 4 at N = 10** (`crates/consensus/primary/src/network/handler.rs:769-771`).
- **Epoch length: 21,600 seconds (six hours)**, a genesis parameter pinned by a check in the genesis tooling (`crates/telcoin-network-cli/src/genesis/mod.rs:655-660`).
- **Minimum and maximum.**
  A committee with fewer than two members is rejected when decoded (`crates/types/src/committee.rs:439-451`), and a record whose committee shrank mid-epoch must keep at least four members (`crates/types/src/primary/epoch.rs:157`).
  No maximum was found in node code (grep for `MAX_*COMMITTEE`, `MAX_*VALIDATOR` and size comparisons).
  Contract-side limits are in Part B.

## A5. Keys

- **Generation.**
  `KeyConfig::generate_and_save` creates the BLS key from 32 bytes drawn from a ChaCha12 generator seeded by the operating system, passed to `blst` key generation (`crates/config/src/keys.rs:474-480`, `crates/types/src/crypto/bls_keypair.rs:33-41`).
- **Storage formats.**
  With a passphrase the key is written as `bls.kw`, the Base58 encoding of a 12-byte salt, a 12-byte nonce and an AES-256-GCM-SIV ciphertext, under a key derived by PBKDF2-HMAC-SHA256 at 1,000,000 iterations (`crates/config/src/keys.rs:3-10`, `keys.rs:39`, `keys.rs:261-294`).
  Without one it is written in cleartext as `bls.key` (`keys.rs:492-499`).
  The reader also opens a file wrapped at a single iteration and warns loudly (`keys.rs:321-341`).
  Two seed files hold the fixed public strings from which network keys are derived (`keys.rs:500-509`).
- **Mainnet refuses a cleartext key.**
  The node will not start on chain id 731 (`crates/types/src/genesis.rs:119`) with a key read from `bls.key`, and "nothing lifts the refusal" (`crates/telcoin-network-cli/src/node.rs:510-526`).
- **Passphrase sources.**
  The `--bls-passphrase-source` option takes `env` (the default, variable `TN_BLS_PASSPHRASE`), `stdin`, `ask` (a terminal prompt), `no-passphrase`, or `credential` (a systemd credential) (`crates/telcoin-network-cli/src/cli.rs:19-34`, `cli.rs:55-64`, `crates/telcoin-network-cli/src/passphrase.rs:21-25`, `passphrase.rs:237-300`).
  The environment variable is removed and its memory overwritten after it is read (`passphrase.rs:36-51`).
- **Hardware modules: none.**
  No HSM, TPM, PKCS#11 or remote-signer code exists (grep for `hsm`, `tpm`, `pkcs11`, `enclave`, `kms` and `remote sign`); the only mentions are comments naming the `BlsSigner` trait as the place one could go (`crates/config/src/keys.rs:244-249`, `crates/types/src/crypto/mod.rs:271-288`).
  The one production signer holds the key in process memory (`crates/config/src/keys.rs:612-620`).
- **Network keys** are derived from the BLS key at start-up and never written to disk (`crates/config/src/keys.rs:250-254`, `keys.rs:601-609`).
- **Rotation: none in node code.**
  `update_protocol_key` only edits the local node configuration (`crates/config/src/node.rs:201-205`), and the validator's identity is the digest of its BLS key (`crates/types/src/committee.rs:296-301`).
  A grep of the registry contract found no function that changes a registered BLS key, only `getBlsPubkey`, `getCommitteeBlsPubkeys` and the private `_spendBLSPubkey` (`tn-contracts/src/consensus/ConsensusRegistry.sol:465`, `:472`, `:1073`); Part B covers the contract.

## A6. Crypto-agility

- **Hashing is an alias, not an abstraction.**
  `DefaultHashFunction` is a type alias for `blake3::Hasher` (`crates/types/src/crypto/mod.rs:266-268`).
  A `HashFunction` trait is declared (`mod.rs:212-242`), but nothing implements it: a grep of the workspace for `HashFunction` finds only the declaration and the alias.
  Callers use BLAKE3's own methods, for example `finalize().as_bytes()` (`crates/types/src/committee.rs:300`, `crates/types/src/worker/sealed_batch.rs:148`).
  The digest length is fixed at 32 bytes (`mod.rs:268`), and frozen golden vectors pin header bytes and digests (`crates/types/src/primary/header.rs:951-982`), so a hash change is a wire and storage break.
- **Signatures are not abstracted, although the module comment says the aliases select the algorithm** (`crates/types/src/crypto/mod.rs:1-8`).
  `Signer::sign` and `BlsSigner` return the concrete `BlsSignature` (`mod.rs:252-256`, `mod.rs:271-288`), and the intent-signing trait is implemented only for `BlsSignature` (`crates/types/src/crypto/bls_signature.rs:216-261`).
- **Spread.** 94 tracked non-test Rust files name a BLS type, with 1,621 occurrences on 1,545 lines.
  Method: `git grep -lE '\bBls(PublicKey|Signature|Keypair|AggregateSignature|Signer|PublicKeyBytes|PrivateKey)\b' -- '*.rs'`, then dropping paths matching `(^|/)tests?/|test_utils|test-utils|_tests?\.rs$|/tests?\.rs$|e2e-tests|benches/|test_fixtures|testing/` (ran).
  Files with in-file test modules are counted.
- **The `blst` library is imported** only in the three BLS files under `crates/types/src/crypto/` and in the BLS precompile `crates/tn-reth/src/evm/bls_precompile/mod.rs`; other matches are comments (ran).
  `Cargo.lock` pins `blst` 0.3.16 (`Cargo.lock:1795-1796`).
- **Hard-coded sizes** (non-test): 96-byte public keys at `crates/types/src/crypto/bls_keypair.rs:38` and `crates/types/src/crypto/bls_public_key.rs:12`, `:52`, `:75`, `:83`, `:94`, `:194`, `:202`; 192 bytes at `bls_public_key.rs:100`; 48-byte signatures at `crates/types/src/crypto/bls_signature.rs:87`; 48 and 96 bytes in the precompile at `crates/tn-reth/src/evm/bls_precompile/mod.rs:274`; and the 3 + 96 + 20 byte proof-of-possession layout (`bls_signature.rs:198-214`).
- **Precedent for fork-gated wire layouts.**
  Headers already have three wire layouts chosen by the header's own epoch (`crates/types/src/primary/header.rs:295-329`), the sub-DAG has two (`crates/types/src/primary/output.rs:457-460`), and the committee has a legacy layout (`crates/types/src/committee.rs:495`).
  The gates are per-epoch functions in `crates/types/src/forks.rs` (for example `forks.rs:259-293`), and mainnet builds have them on from genesis because the release script builds a `vX.Y.Z` tag without the `adiri` feature (`etc/release.sh:407-417`).
  Adding a second signature field behind such a gate would follow an existing pattern (inferred), but it would still be a coordinated hard fork.

## A7. Statements the public page may make, and what the code supports

"Supported" means the code at v1.0.0 bears the statement out as worded.
Where it does not, the third column gives wording the code does support.

| Statement | Supported? | Exact supported wording | Evidence |
| --- | --- | --- | --- |
| "Blocks and consensus records are chained with 256-bit hash functions (BLAKE3 and Keccak-256)." | Partly. Consensus records are chained with BLAKE3 only; Keccak-256 is used on the consensus side for randomness, not for chaining. EVM block chaining is outside Part A. | "Consensus records are chained with the 256-bit hash function BLAKE3, and every executed block records the hash of the consensus record that ordered it." Add "EVM blocks are chained with Keccak-256, as on Ethereum" only if Part B confirms it. | `crates/types/src/primary/block.rs:17-18`, `block.rs:67-80`, `crates/types/src/primary/epoch.rs:43-47`, `crates/types/src/primary/output.rs:904-923`, `crates/types/src/primary/seed_chain.rs:81-84`, `seed_chain.rs:115-124` |
| "Every block the EVM executes carries the digest of the consensus record that ordered it." | Yes, for every block after genesis. | "Every block after genesis carries the hash of the consensus record that ordered it." | `crates/tn-reth/src/payload.rs:71-73`, `payload.rs:167-170`, `crates/tn-reth/src/evm/block.rs:2169`, `crates/node/src/manager/node/close_epoch.rs:1749-1750` |
| "The order of transactions is fixed by rule once a leader is committed." | Yes, with the caveat that the rule's inputs include validators' signatures. | "Once a leader is committed, every honest node derives the same transaction order from fixed rules and hashes over data the validators have already signed." | `crates/consensus/primary/src/consensus/bullshark.rs:264-347`, `crates/consensus/primary/src/consensus/utils.rs:21-135`, `crates/consensus/executor/src/subscriber.rs:1066-1145` |
| "Validators sign votes, certificates and epoch records with BLS12-381." | Mostly. A certificate is not signed separately; it is an aggregate of vote signatures. Validators also sign consensus results and a per-round seed message. | "Validators sign their votes, epoch records and published consensus results with BLS12-381 signatures, and a certificate combines the votes of at least two thirds of the committee into one signature." | `crates/types/src/primary/vote.rs:31-48`, `crates/types/src/primary/certificate.rs:130-155`, `crates/types/src/primary/epoch.rs:49-57`, `crates/consensus/executor/src/subscriber.rs:896-900`, `crates/types/src/primary/epoch.rs:284-291` |
| "The network's randomness is derived from validators' BLS signatures." | Yes. | "The network's randomness, which picks the next committee, sets the EVM's PREVRANDAO value and breaks ties in transaction order, is derived by hashing validators' BLS signatures." Do not call it unbiasable: the code itself documents a last-actor bias. | `crates/types/src/primary/seed_chain.rs:1-27`, `seed_chain.rs:115-124`, `crates/types/src/primary/output.rs:336-380`, `crates/consensus/primary/src/consensus/utils.rs:101-135`, `crates/tn-reth/src/payload.rs:91-100` |
| "A new node trusts the genesis committee and a chain of signed epoch records." | Yes. | "A new node starts from the genesis committee's public keys alone, accepts each later committee through an epoch record signed by at least two thirds of that epoch's committee, and follows hash links from those records to every block." | `crates/storage/src/epoch_records.rs:401-417`, `epoch_records.rs:1236-1243`, `crates/types/src/primary/epoch.rs:59-111`, `crates/state-sync/src/consensus.rs:222-292` |
| "Records a node already holds cannot be altered without detection." | Partly. Altering a held record changes its hash and breaks every later link, but the node's own re-checks of stored data were not verified, and a signature break lets an attacker build a whole competing history that a new node would accept. | "Each consensus and epoch record contains the hash of the one before it, so a record that nodes already hold cannot be changed without changing every record after it." Pair it with: "A forged signature could still let an attacker present a competing history, which is why validator keys must change before such an attack is practical." | `crates/types/src/primary/block.rs:67-80`, `crates/types/src/primary/epoch.rs:21-47`, `crates/types/src/primary/seed_chain.rs:73-76`, section A3 |
| "Mainnet launched with ten validators of equal voting power." | Supported for the release configuration; the launch itself is an event the code cannot show. | "The mainnet genesis committee has ten validators, each with equal voting power." | `chain-configs/mainnet/committee.yaml:3-32`, `crates/types/src/committee.rs:23-26`, `committee.rs:490-492` |
| "Validator key files are encrypted with AES-256." | Yes on mainnet, with the passphrase as the real limit. Other chains allow a cleartext key. | "On mainnet a validator's signing key must be stored encrypted (AES-256-GCM-SIV, with the key derived from the operator's passphrase by one million rounds of PBKDF2-HMAC-SHA256); the node refuses to start with an unencrypted key." | `crates/config/src/keys.rs:3-10`, `keys.rs:39`, `keys.rs:261-294`, `crates/telcoin-network-cli/src/node.rs:510-526` |
| "A validator's network identity is independent of its BLS key." (tested because it is easy to assume) | No. | "A validator's network keys are derived from its BLS key, so the BLS key is the single root secret." | `crates/config/src/keys.rs:244-254`, `keys.rs:601-609` |

## A8. Corrections to the planning notes

The planning inventory's sections 1 to 5, 7, 8 and 10 were checked line by line.
They hold 77 distinct `path:line` citations.
72 were confirmed, some with a slightly wider line range or an abbreviated path; 4 were corrected; and 1 was not found at the cited lines, though its content was found elsewhere.
Five claims that carried no citation were also corrected, and one open question was settled.
The table lists all of these.

| Planning claim | Verdict | What the code says | Changes a public statement? |
| --- | --- | --- | --- |
| Intent scopes at `intent.rs:173-181` | Not found at those lines; the file has 137 lines | Scopes are at `crates/types/src/crypto/intent.rs:59-67`; the values in the note are right | No |
| "There is also an ed25519 proof for the network key (`crypto/network.rs:367-392`)" | Corrected | The functions are at `crates/types/src/crypto/network.rs:109-141`, and nothing in the repository calls them (workspace grep for `proof_of_possession_network`) | Yes: do not say network keys carry a proof of possession in use |
| Hash "one alias plus a `HashFunction` trait (`crypto/mod.rs:212-268`), so it is swappable in code" | Corrected | The trait has no implementation anywhere; the alias points at `blake3::Hasher`, and callers use BLAKE3's own methods (`crates/types/src/crypto/mod.rs:212-242`, `mod.rs:266-268`, `crates/types/src/committee.rs:300`) | Yes: do not call the hashing "pluggable" or "agile" |
| "BLS types appear in about 90 non-test files (about 1,900 occurrences)" | Corrected | 94 files and 1,621 occurrences by the method in section A6 | No |
| "Hard-coded 48/96/192 byte lengths: about 8 in `types/crypto`" | Corrected | 10 non-test sites in `crates/types/src/crypto/` (section A6) | No |
| "keccak256 is used on the consensus side in two places" | Corrected (minor) | A third, legacy use hashes the leader certificate's aggregate signature for epochs before the seed fork (`crates/types/src/primary/output.rs:698-702`, `output.rs:880-882`); mainnet builds never use it (`crates/types/src/forks.rs:259-293`) | No |
| Committee floor "`epoch.rs:166-173`" | Corrected | The floor of four is at `crates/types/src/primary/epoch.rs:157`, inside `committee_compatible` (`epoch.rs:145-162`); lines 166-173 are the `EpochVote` struct. A decoded committee also needs at least two members (`crates/types/src/committee.rs:439-451`) | No |
| Leader-seeded ordering gate "`forks.rs:665-690`" | Corrected (minor) | The gate is `crates/types/src/forks.rs:667-689`; line 665 is an adiri-only compile-time assertion | No |
| "The engine builds one EVM block per batch" | Corrected (incomplete) | Also one empty block when an output has no batch (`crates/engine/src/payload_builder.rs:239-253`) | No |
| Executed-block fields list (`parent_beacon_block_root`, `nonce`, `mix_hash`, `extra_data`) | Corrected (incomplete) | Also `ommers_hash` = batch digest and `difficulty` = `batch_index << 16 \| worker_id` (`crates/tn-reth/src/evm/block.rs:2131-2134`, `crates/tn-reth/src/evm/config.rs:252`) | No |
| Paths `consensus/utils.rs`, `leader_schedule.rs`, `bullshark.rs` | Corrected (paths) | Full paths are under `crates/consensus/primary/src/consensus/` | No |
| "I did not check which features the release binaries are actually built with" | Settled | The release script builds a `vX.Y.Z` tag with no features and an `-adiri` tag with `adiri` (`etc/release.sh:407-417`), so mainnet builds have the seed, PREVRANDAO and ordering gates on from genesis | Supports the randomness statement |
| "SHA-256 appears only inside the BLS hash-to-curve step and the key-file password hashing" | Confirmed for the searched scope only | True for `crates/types`, `crates/config` and `crates/consensus`; the rest of the workspace was not swept | No |
| Certificate verification "with `aggregate_verify` ... after a 2f+1 count" | Confirmed, with an addition | A fetched parent of a directly verified certificate can be marked verified indirectly without its own signature check (`crates/types/src/primary/certificate.rs:449-455`) | No |
| "Rotation probably means exit and re-register (not verified)" | Still open | No rotation in node code (`crates/config/src/node.rs:201-205`); a grep of the registry shows no key-update function, but the contract is Part B's | Yes, if the page mentions re-keying |

## A9. Where the repository's own documentation disagrees with the code

| Document and line | What it says | What the code says |
| --- | --- | --- |
| `docs/src/canonical-updates.md:197` | During sync, "every `ConsensusHeader` contains certificates with aggregated BLS signatures that can be verified against the known committee" | Committed sub-DAGs hold headers without certificates, so there is nothing to re-verify (`crates/types/src/primary/output.rs:417-420`, `output.rs:448-451`); sync checks only digests (`crates/state-sync/src/consensus.rs:222-292`) |
| `docs/src/canonical-updates.md:24` and `:214` | The sub-DAG "contains ordered certificates" | It contains headers (`crates/types/src/primary/output.rs:417-420`) |
| `docs/src/canonical-updates.md:23` | A `ConsensusHeader`'s `parent_hash` is a "Keccak-256 hash" | It is BLAKE3 (`crates/types/src/primary/block.rs:17-18`, `block.rs:67-80`) |
| `docs/src/canonical-updates.md:98` | An `EpochRecord`'s `parent_hash` is a "Keccak-256 hash" | It is BLAKE3 (`crates/types/src/primary/epoch.rs:43-47`) |
| `docs/src/canonical-updates.md:27` | Header digest is `hash(parent_hash \|\| sub_dag.digest() \|\| number)` | It also hashes a 32-byte zero extra field (`crates/types/src/primary/block.rs:76-78`) |
| `docs/src/canonical-updates.md:189` | About one epoch record "per day" | Mainnet epochs last six hours, so four records a day (`crates/telcoin-network-cli/src/genesis/mod.rs:655-660`) |
| `docs/src/canonical-updates.md:136` | A valid certificate "proves that at least 2/3 + 1 honest validators agreed" | It proves 2N/3+1 signers, of whom up to the fault bound may be dishonest; at N = 10 that is 7 signers and at least 4 honest (inferred from `crates/types/src/primary/epoch.rs:109-111`) |
| `docs/src/canonical-updates.md:145` | Long-range forks are "Mitigated" because an attacker would need "super-quorum signatures at every epoch" | Accurate as written, but it shows the mitigation rests wholly on BLS signatures, which a quantum computer would break (inferred) |
| Module comment `crates/types/src/crypto/mod.rs:1-8` | Type aliases select the signature algorithm, so changing an alias changes the crypto | Signature types are concrete `BlsSignature` throughout (`mod.rs:252-256`, `mod.rs:271-288`) |
| Doc comment `crates/types/src/crypto/bls_signature.rs:155-156` | The proof-of-possession message uses the uncompressed, EVM-padded public key | The message uses the 96-byte compressed key (`bls_signature.rs:198-214`) |
| Comment `crates/tn-reth/src/evm/block.rs:2136` | Closing-block `extra_data` is "keccak256(bls_sig)" | On mainnet it is the seed-chain value (`crates/tn-reth/src/payload.rs:91-100`, `crates/types/src/forks.rs:259-293`) |
| Comment `crates/tn-reth/src/payload.rs:44-47` | `batch_index` is used as the block's `difficulty` | The header's `difficulty` is `batch_index << 16 \| worker_id` (`crates/tn-reth/src/evm/config.rs:252`) |

`docs/src/evm-compatibility.md:123` describes `mix_hash` in line with the code (`crates/types/src/primary/output.rs:336-386`).

## Not verified (Part A)

- That the published v1.0.0 binaries were built by `etc/release.sh` without features: the script was read, the build was not observed.
- That mainnet launched with the `chain-configs/mainnet/committee.yaml` shipped in v1.0.0: that is an event, not code.
- That the `ConsensusRegistry` verifies proofs of possession on-chain and has no way to change a registered BLS key: comments and a grep only; Part B reads the contract.
- That workers re-hash fetched batches against the requested digest: the worker crate was not read; `crates/tn-reth/src/env/execution.rs:1162` hints at an execution-side check (grep only).
- How a downloaded epoch pack verifies its own committee (`crates/state-sync/src/consensus.rs:413-414` says it does; the storage pack code was not read).
- Whether a node re-verifies epoch records or consensus headers it loads from its own disk.
- Whether `blst` `aggregate_verify` rejects anything for repeated messages, how rogue-key attacks are excluded beyond proof of possession, and what the `NUL` suffix of the hash-to-curve tag denotes in the BLS specification: no external specification was opened.
- The details of `blst` key generation beyond the call site.
- Whether a certificate always includes its author's own vote (`crates/consensus/primary/src/network/handler.rs:1548-1555` says it can, not that it must).
- The general cost figures for quantum attacks (Grover's square-root bound on AES and hash preimages, Shor's algorithm on elliptic curves): stated in this file without a source opened today; they need citing from the external research before publication.
- Nothing was executed except read-only `grep`, `git grep` and `git rev-parse` commands; no test or binary was run.

# Part B: execution layer, contracts and upgrades

This part covers the execution layer (transactions, accounts, precompiles and state), the system contracts and genesis accounts, how protocol upgrades are switched on, and what could be observed on the live networks on 3 December 2026.
Unless a note says otherwise, every `path:line` below was **read** at v1.0.0, and every exposure entry is **inferred** from the mechanism the cited lines implement.
Contract paths start with `tn-contracts/` and refer to the submodule commit `8ee062a` that v1.0.0 pins.
A few lines come from dependency crates rather than from the repository; these were read in the crate sources at the exact versions `Cargo.lock` pins, and are cited as `crate-version/path:line`.

## B1. Inventory table

Some terms first.
*secp256k1 ECDSA* is the elliptic-curve signature scheme that Ethereum accounts use.
A *precompile* is a contract at a fixed address whose behaviour is built into the node instead of being written in EVM bytecode.
*EIP-712* is Ethereum's format for signing structured data off chain, and *ERC-1271* is the interface through which a contract account says whether a signature is valid for it.
A *Safe* is a multi-signature wallet contract: a transaction runs only when a set number of its owners (the threshold) have signed it.

| What is protected | Mechanism | Primitive and parameters | Where (path:line) | Exposure to a large quantum computer | Exposure to a classical break of elliptic curves | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| Transaction authorisation (every account) | The sender signs the transaction; nodes recover the sender's address from the signature | secp256k1 ECDSA with the EIP-2 low-`s` rule; reth's `TransactionSigned` is the only transaction type | `crates/types/src/lib.rs:89-91`, `crates/tn-reth/src/txn_pool.rs:1187-1195`, `crates/batch-validator/src/validator.rs:351-374` | `breaks`: Shor's algorithm recovers the private key from the public key, and any signed transaction reveals the public key | `breaks` | Every validator recovers each signer before it votes on a batch (`validator.rs:152-154`), and execution recovers them again, dropping any transaction whose signer cannot be recovered (`crates/tn-reth/src/env/execution.rs:323-334`). No other signature scheme is accepted for transactions (B2). |
| Address derivation | An account address is the last 20 bytes of the Keccak-256 hash of the uncompressed public key | Keccak-256, 160-bit address | `alloy-consensus-1.8.3/src/crypto.rs:349-356` | `weakens`: while an account has never signed, only the hash is public, and Grover's algorithm cuts a search for a key matching a 160-bit address to about 2^80; after the first signature the row above applies | `none known` while the public key is unpublished; `breaks` once the account has signed | Ethereum's scheme, unchanged. TN does not re-implement it: it re-exports reth's transaction type (`crates/types/src/lib.rs:89-91`). |
| State, transaction and receipt tries | Merkle Patricia tries hashed with Keccak-256; each block header commits to the roots | Keccak-256 | `crates/tn-reth/src/evm/block.rs:2123-2124`, `crates/tn-reth/src/evm/block.rs:2151-2153`, `alloy-trie-0.9.5/src/hash_builder/mod.rs:214`, `alloy-trie-0.9.5/src/nodes/rlp.rs:106` | `weakens`: Grover cuts a 256-bit preimage search to about 2^128 | `none known` | Same construction as Ethereum. Consensus digests use BLAKE3 instead (Part A). |
| `ecrecover` precompile, `0x01` | Recovers a signer address from an ECDSA signature for contracts | secp256k1 | `revm-precompile-32.1.0/src/lib.rs:117-128` (the base set every later set extends), `crates/tn-reth/src/evm/factory.rs:63-69` | `breaks` | `breaks` | Every contract that trusts an ECDSA signature inherits this row: Safe owner checks, delegated-stake signatures, Permit2. |
| alt_bn128 (BN254) add, multiply and pairing, `0x06`-`0x08` | Curve arithmetic and pairing checks, mainly for zero-knowledge proof verifiers | BN254 pairing-friendly curve | `revm-precompile-32.1.0/src/lib.rs:141-148`, `revm-precompile-32.1.0/src/lib.rs:159-163` | `breaks` | `breaks` | Standard Ethereum precompiles. |
| KZG point evaluation, `0x0a` | Checks an opening of a KZG polynomial commitment (EIP-4844) | BLS12-381 pairing with Ethereum's trusted-setup parameters | `revm-precompile-32.1.0/src/lib.rs:184-198`, `crates/tn-reth/src/txn_pool.rs:339` | `breaks`: the binding of the commitment rests on a discrete-logarithm assumption | `breaks` | Reachable only as a precompile call, because blob transactions are refused (B2). The crate includes it only when a KZG back end is compiled (`lib.rs:186-187`); `c-kzg` 2.1.7 is in the lock file (`Cargo.lock:2051-2052`), so it is most likely present (inferred). |
| BLS12-381 precompiles, `0x0b`-`0x11` (EIP-2537) | G1 and G2 addition and multi-scalar multiplication, pairing check, mapping to the curve | BLS12-381 | `revm-precompile-32.1.0/src/lib.rs:200-208`, `revm-precompile-32.1.0/src/bls12_381_const.rs:7-19` | `breaks` | `breaks` | Added by the Prague rules, which mainnet runs. |
| Hash precompiles: SHA-256 `0x02`, RIPEMD-160 `0x03`, BLAKE2 compression `0x09` | Hash functions for contracts | SHA-256 (256-bit), RIPEMD-160 (160-bit), BLAKE2b compression function | `revm-precompile-32.1.0/src/lib.rs:121-126`, `revm-precompile-32.1.0/src/lib.rs:164-165` | `weakens`: preimage search falls to about 2^128 for SHA-256 and BLAKE2, and to about 2^80 for RIPEMD-160 | `none known` | RIPEMD-160's short output already limits classical collision resistance to about 2^80 (inferred from its length). `identity` (`0x04`) only copies bytes. `modexp` (`0x05`) is big-number arithmetic that contracts can use for RSA checks, which Shor's algorithm also breaks. |
| P-256 signature precompile (`P256VERIFY`, EIP-7951) | Not present | Not applicable | `revm-precompile-32.1.0/src/lib.rs:210-218` (Osaka set only); mainnet sets no Osaka time (`chain-configs/mainnet/genesis.yaml:2-17`); code default `crates/types/src/genesis.rs:86` | Not present | Not present | P-256 checks at genesis run in Solidity verifiers instead (row "Smart-account signatures"). |
| TEL issuance precompile, `0x7e1` | Native-token `mint`, `claim`, `burn` and `totalSupply`; authority is the caller's address, not a signature | No cryptography of its own; storage keys are Keccak-256 mapping slots | `crates/tn-reth/src/evm/tel_precompile/mod.rs:94-102`, `crates/tn-reth/src/evm/tel_precompile/burnable.rs:111-150`, `crates/tn-reth/src/evm/tel_precompile/helpers.rs:19-37` | `breaks` indirectly: whoever holds three governance Safe owner keys controls issuance | `breaks` indirectly | On mainnet a mint waits seven days and pays only the governance Safe (`burnable.rs:3-16`, `burnable.rs:85`). The faucet variant, an instant mint by role, is compiled only with the `faucet` feature that `adiri` turns on (`crates/tn-reth/Cargo.toml:148-153`). |
| BLS verification precompile, `0xb151` | `blsVerify(signature, pubkey, message)`, using the same `blst` code consensus uses | BLS12-381 min-sig: 48-byte G1 signature, 96-byte compressed G2 public key, hash-to-curve inside the verify | `crates/tn-reth/src/evm/bls_precompile/mod.rs:1-13`, `crates/tn-reth/src/evm/bls_precompile/mod.rs:30-37`, `crates/tn-reth/src/evm/bls_precompile/mod.rs:47-64` | `breaks` | `breaks` | Any contract may call it. Among the system contracts its caller is the registry's proof-of-possession check (`bls_precompile/mod.rs:10-13`). |
| Validator public key in the registry | The 96-byte compressed BLS key is stored per validator; a reverse index keyed by the Keccak-256 hash of the key's x-coordinate stops a key being registered twice | BLS12-381 G2 point; Keccak-256 key id | `tn-contracts/src/consensus/ConsensusRegistry.sol:39`, `ConsensusRegistry.sol:42`, `ConsensusRegistry.sol:1073-1097`, `ConsensusRegistry.sol:1161`, `ConsensusRegistry.sol:1646` | `breaks`: the stored public key is public for good, so the matching secret key could be derived and the validator's consensus signatures forged | `breaks` | Written only at staking (`:1161`) and by the genesis constructor (`:1646`). Nothing replaces it, and a registered key is never released (`docs/src/staking/how-to-stake.md:342`, `how-to-stake.md:346-347`). The node reads these keys back as each epoch's committee (`crates/tn-reth/src/env/epoch.rs:283-290`). |
| Proof of possession at staking | The registry checks a BLS signature over `intent prefix, public key, validator address` by a static call to `0xb151` | BLS12-381 min-sig | `ConsensusRegistry.sol:1005-1023`, `ConsensusRegistry.sol:1029-1070` (call at `:1062`) | `breaks`: a forged proof would let a key be registered without its secret key | `breaks` | The proof alone admits no one: staking also requires the staking address to hold a ConsensusNFT that the registry owner minted (`:584-605`, `:608-629`, `:941-954`). The key's flag bits are checked so the stored point is well formed (`:1048-1049`). |
| Delegated-stake authorisation | A third party may stake for a validator if the validator signs an EIP-712 `Delegation` message | secp256k1 ECDSA through `ecrecover` for ordinary accounts and for accounts carrying an EIP-7702 delegation; ERC-1271 for contract accounts | `tn-contracts/src/consensus/StakeManager.sol:9`, `StakeManager.sol:21`, `StakeManager.sol:30-33`, `ConsensusRegistry.sol:630-648`, `ConsensusRegistry.sol:1109-1125` | `breaks` | `breaks` | The registry owner skips the signature check entirely (`ConsensusRegistry.sol:632-633`). Each delegation carries a nonce and a deadline (`:630-647`). |
| Registry ownership | OpenZeppelin `Ownable` with single-step `transferOwnership`; the owner is the governance Safe | Authority by caller address, so in the end the Safe owners' ECDSA keys | `ConsensusRegistry.sol:28`, `ConsensusRegistry.sol:1572-1579`; owner-only functions at `:350`, `:357`, `:941`, `:957`, `:973`, `:980`, `:985`, `:1551`, `:1557`, `:1662-1665`; `transferOwnership` at `tn-contracts/lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/access/Ownable.sol:84`; owner slot in `chain-configs/mainnet/genesis.yaml:450` | `breaks` indirectly, through the Safe owners | `breaks` indirectly | The owner admits and ejects validators (ConsensusNFT mint and burn), pauses staking, sets the next committee size and validator regions, changes the stake configuration, moves issuance funds and may skip delegation signatures. The genesis slot decodes to owner `0x…07a0` under the declared storage order; the same word gives a next committee size of 10, matching the ten genesis validators (inferred). |
| WorkerConfigs ownership | OpenZeppelin `Ownable2Step`; the owner sets each worker's fee policy | Authority by caller address | `tn-contracts/src/consensus/WorkerConfigs.sol:20`, `WorkerConfigs.sol:107-152`; owner slot in `chain-configs/mainnet/genesis.yaml:938` | `breaks` indirectly | `breaks` indirectly | Storage slot 0, where `Ownable` keeps its owner, holds `0x…07a0`, so the owner is the governance Safe (inferred). |
| Governance Safe owners | A 3-of-7 Safe at `0x…07a0`; each of the seven owners is an account with no code at genesis | secp256k1 ECDSA signatures, checked by the Safe contract (standard Safe behaviour, not re-read here) | `chain-configs/mainnet/genesis.yaml:28-45` (owner count `:34` = 7, threshold `:35` = 3); owners pinned by a test of the committed genesis at `crates/config/src/node.rs:861-876` | `breaks`: recovering three owner keys gives full control of the Safe | `breaks` | The Safe holds 99,914,983,000 TEL at genesis, owns the registry and WorkerConfigs, receives base fees (`crates/tn-reth/src/evm/handler.rs:7-15`) and is the only account that may mint TEL. No timelock contract stands in front of it: none is listed in `tn-contracts/deployments/deployments-mainnet.json`. Each owner holds 1,000 TEL to pay for gas (`node.rs:1199-1201`), so each owner's public key becomes visible at its first transaction (inferred). The Safe is itself a proxy whose logic contract is named in storage slot 0 (`genesis.yaml:33`; SafeL2 per `tn-contracts/deployments/genesis/precompile-config.yaml:16`). |
| TEL minting authority | Only the governance Safe may call `mint`, `claim` or `burn` at `0x7e1`; a mint can be claimed only seven days later | Authority by caller address | `crates/tn-reth/src/evm/tel_precompile/burnable.rs:3-16`, `burnable.rs:85`, `burnable.rs:111-150`; `crates/config/src/genesis.rs:47` | `breaks` indirectly (three Safe owner keys) | `breaks` indirectly | The delay makes an unauthorised mint visible for seven days. A second `mint` overwrites a pending one, which is how a mint is cancelled (`burnable.rs:14-16`), so the honest owners could cancel only if they act as a quorum of three themselves (inferred). |
| Smart-account signatures available at genesis | ERC-4337 EntryPoints v0.6, v0.7 and v0.8; the Safe 4337 module; a Safe WebAuthn (passkey) signer with the Daimo and FCL P-256 verifiers written in Solidity; Permit2 | secp256k1 for most wallets; P-256 for passkeys | `tn-contracts/deployments/genesis/precompile-config.yaml:61-77`, `precompile-config.yaml:204-240`; entries `erc4337.*` and `uniswapV4.Permit2` in `tn-contracts/deployments/deployments-mainnet.json`; present in `chain-configs/mainnet/genesis.yaml:419`, `:423`, `:681`, `:743`, `:755`, `:782`, `:798`, `:822`, `:863`, `:880` | `breaks` (P-256 and secp256k1 alike) | `breaks` | These contracts are the route that exists today for an account to use a different signature scheme, written in Solidity, with no protocol change (inferred). |

## B2. Transactions and EVM rules

**Accepted transaction types.**
One predicate, `batch_allowlisted_tx_type`, admits legacy, EIP-2930 and EIP-1559 transactions and nothing else (`crates/types/src/lib.rs:80-88`).
Its comment calls it "Deliberately fork-blind: uniform across chain configurations" (`lib.rs:85`), so the same three types apply on mainnet and on the Adiri testnet.
Blob transactions (EIP-4844) and set-code transactions (EIP-7702) are therefore refused everywhere.

**Where the other types are refused.**
Three refusals run inside every node and together make the rule binding:

1. The transaction pool refuses both types at admission (`crates/tn-reth/src/txn_pool.rs:326-338`).
2. The batch builder skips any transaction outside the allowlist (`crates/batch-builder/src/batch.rs:173-187`).
3. The batch validator rejects a whole batch that carries one (`crates/batch-validator/src/validator.rs:145-146`, `validator.rs:308-328`), and the sending peer is penalised (`crates/consensus/worker/src/network/error.rs:109-111`).
   Because a batch must pass this check before validators vote on it, no other type can reach a block.

Two further screens are optional edge filters:

4. The worker gateway, a reverse proxy that can sit in front of a worker's RPC, refuses both types (`bin/worker-gateway/src/proxy.rs:2773-2791`).
5. A public observer that forwards submissions to validators (`--forward-txs`) refuses them only when started with `--sanitize-txs` (`crates/tn-reth/src/rpc_tx_forward.rs:1-28`, `rpc_tx_forward.rs:213-226`).

The planning notes named the pool, builder, validator and RPC forwarding as "the four places"; the forwarding check is optional and the worker gateway was missing (B9).

**Active rule set.**
Mainnet's chain configuration sets every block-numbered fork through London at block 0 and Shanghai, Cancun and Prague at time 0, with no Osaka time (`chain-configs/mainnet/genesis.yaml:2-17`).
The code default does the same and sets Osaka to none (`crates/types/src/genesis.rs:71-86`).
The EVM rule set is chosen by block timestamp (`crates/tn-reth/src/evm/config.rs:169-174`), so mainnet runs Prague rules from genesis.
Not active: Osaka, and with it the `P256VERIFY` precompile (`revm-precompile-32.1.0/src/lib.rs:210-218`).
Blob gas is pinned and blob transactions are ignored in block building (`config.rs:196`), and headers carry zero excess blob gas (`crates/tn-reth/src/evm/block.rs:2126-2129`).
Prague's rules include EIP-7702, but because the type is refused at admission no account can attach code to itself on TN (inferred from the refusals above).
The repository's own EVM page says "All Ethereum hardfork rules through Prague/Pectra are active" (`docs/src/evm-compatibility.md:13`), which is true of the rule set but not of the transaction types (B9).

**Pinned versions.**

| Component | Version | Where |
| --- | --- | --- |
| Execution client (reth), vendored as source | 1.11.3 | `vendor/reth/Cargo.toml:2`; path dependencies at `Cargo.toml:144-187` |
| revm | 34.0.0 | `Cargo.toml:197`, `Cargo.lock:8195-8196` |
| revm-precompile | 32.1.0 | `Cargo.lock:8355-8356` |
| alloy-evm | 0.27.3 (requirement 0.27.2) | `Cargo.toml:195`, `Cargo.lock:318-319` |
| alloy | requirement 1.6.3; alloy-consensus resolves to 1.8.3, alloy-primitives to 1.5.7 | `Cargo.toml:193`, `Cargo.lock:147-148`, `Cargo.lock:433-434` |
| revm-inspectors | 0.34.3, patched locally | `Cargo.toml:338-339`, `Cargo.lock:8324-8325` |
| blst (BLS) | 0.3.16 | `Cargo.lock:1795-1796` |
| c-kzg | 2.1.7 | `Cargo.lock:2051-2052` |
| k256 and secp256k1 (ECDSA) | k256 0.13.4; secp256k1 0.27.0, 0.30.0 and 0.31.1 | `Cargo.lock:4786-4787`, `Cargo.lock:8841-8863` |

Which ECDSA library each recovery path uses was not traced.

## B3. System contracts

| Contract | Address | Stores per validator | Owner | Proxy? |
| --- | --- | --- | --- | --- |
| ConsensusRegistry (inherits StakeManager) | `0x07E1…17e1` (`crates/tn-reth/src/system_calls.rs:57-58`) | `ValidatorInfo`: address, activation and exit epochs, status, retired flag, stake version, region; no key (`tn-contracts/src/interfaces/IConsensusRegistry.sol:16-31`). The BLS public key (`ConsensusRegistry.sol:42`) and the key-id index (`:39`). Stake balance and delegation record, which holds the key hash, delegator and nonce (`StakeManager.sol:23-24`, `tn-contracts/src/interfaces/IStakeManager.sol:43-50`). A ConsensusNFT whose token id is the validator address (`IConsensusRegistry.sol:17`). Any queued stake-version change (`ConsensusRegistry.sol:58-60`). | Governance Safe (B1, inferred from the genesis slot) | No |
| Issuance | `0x07a0…07a0` (`crates/config/src/genesis.rs:49`) | Nothing; it holds the reward pool and pays out on the registry's instruction (`tn-contracts/src/consensus/Issuance.sol:25-45`) | None: only the registry address may call it (`Issuance.sol:17-23`) | No |
| WorkerConfigs | `0xFee0…FEe0` (`crates/config/src/genesis.rs:51`) | Nothing per validator; one fee policy per worker (`WorkerConfigs.sol:21-40`) | Governance Safe (inferred from the genesis slot) | No |

The protocol itself, not a transaction, calls the registry at each epoch's closing block: `applyIncentives`, `applySlashes` and `concludeEpoch(address[])`, then the WorkerConfigs fee write (`crates/tn-reth/src/evm/block.rs:42-55`).
These functions accept only the fixed system address `0xffff…fffE` (`tn-contracts/src/consensus/SystemCallable.sol:15-20`; `ConsensusRegistry.sol:101`, `:133`, `:190`).

**Can the code change?**
None of the three is a proxy.
Their runtime code is written directly into the genesis state (for the registry, `chain-configs/mainnet/genesis.yaml:443-445`), and a test checks the committed registry code against the build artifact (`crates/config/src/node.rs:754-805`).
An ERC-1967 proxy artifact is embedded in the node (`crates/config/src/genesis.rs:33-35`), but outside the embedding line it appears only in end-to-end tests (`crates/e2e-tests/tests/it/upgrade.rs:135-136`, `upgrade.rs:687-708`).
The only mechanism in the code that changes a system contract's code is a protocol code swap at a fork boundary, which replaces the code in place and keeps storage (B4).
The contracts append new storage variables at the end "for in-place upgrades" (`ConsensusRegistry.sol:54-58`, `WorkerConfigs.sol:43-47`), which shows the code swap is the intended upgrade path (inferred).
On mainnet the swap machinery from the Adiri forks is not compiled in, so a future change to system-contract code would need a new node release carrying a new fork (inferred from `crates/types/src/forks.rs:83-86`).

**Can a BLS key be replaced?**
No.
The registry writes `blsPubkeys` only when a validator stakes (`ConsensusRegistry.sol:1161`) and in the genesis constructor (`ConsensusRegistry.sol:1646`).
The staking guide confirms the registry "has no way to replace it" (`docs/src/staking/how-to-stake.md:347`): an operator who needs a new key must exit, unstake, and onboard a new validator address with new keys (`how-to-stake.md:346`).

## B4. How upgrades work

**How a fork is defined.**
There is no on-chain upgrade switch and no fork type: each protocol change is an epoch number compiled into the node, in `crates/types/src/forks.rs`.
A change is active for an epoch when `fork_active_at(epoch, fork)`, that is `epoch >= fork` (`forks.rs:244-248`).
Each gate reads the epoch carried inside the value being encoded, decoded or executed, never the node's own current epoch, so old data keeps its old rules when a node replays history (`forks.rs:193-196`, `forks.rs:253-257`).
The schedule is therefore part of the binary, chosen by whoever builds and deploys it; no contract or vote selects it (inferred from the constants being plain `pub const` items in source).

**What "active from genesis" means for mainnet.**
Every gate has a build-time function with two branches: an `adiri` build compares the epoch with its constant, and every other build returns `true` (`forks.rs:283-293`, and the same pattern at `forks.rs:418-428`, `forks.rs:556-566`, `forks.rs:721-731`, `forks.rs:888-898`, `forks.rs:993-1003`).
So a mainnet build runs every new behaviour from its first block, never carried the old layouts, and does not contain the fork constants at all (`forks.rs:216-217`, `forks.rs:502-503`, `forks.rs:649-650`, `forks.rs:817-818`, `forks.rs:956-957`).
Mainnet has no fork scheduled.
Under the `test-utils` feature an environment variable can move a fork epoch; a release build made with `cargo build -p telcoin-network` leaves that feature off (`forks.rs:295-310`).

**How a contract code swap is done.**
A swap fires once, in the block that closes the epoch before the fork, when the concluding epoch plus one equals the fork epoch (`forks.rs:234-237`; trigger at `crates/tn-reth/src/evm/block.rs:1922-1957`).
It refuses to run unless the deployed code hashes to a pinned pre-fork value, so the fleet either upgrades together or stops together (`block.rs:884-903`).
It then writes the new runtime code into the account while keeping its balance, nonce and storage (`block.rs:912-929`), and runs a one-time migration call on the new code (`block.rs:931-935`).
The new code's hash is pinned too, so a later rebuild of the contracts cannot change what a replay of that block produces (`forks.rs:25-37`, `forks.rs:57-67`).
The whole mechanism is compiled only into `adiri` builds; it is "not a general registry-upgrade path" (`forks.rs:83-86`, `forks.rs:1248-1250`).

**Does anything detect a node on a different schedule?**
Not on chain.
The code says so directly: "The full fork schedule is logged at startup so operators can diff it across the fleet; a compile-time constant that differs between binaries has no other in-protocol detection." (`forks.rs:205-207`, repeated at `forks.rs:364-365`, `forks.rs:475-477`, `forks.rs:631-633`, `forks.rs:805-807`, `forks.rs:946-948`).
A node with the wrong schedule shows up only through the consequences: it fails to decode the fleet's headers or forks away at its next commit (`forks.rs:209-214`, `forks.rs:355-357`, `forks.rs:643-647`, `forks.rs:812-815`).
Whether a chosen epoch is still in the future is guarded only by manual re-checking against the live chain (`forks.rs:106-111`, `forks.rs:1294-1295`); compile-time assertions check only the order between forks (`forks.rs:379`, `forks.rs:511`, `forks.rs:658`, `forks.rs:665`, `forks.rs:826-830`, `forks.rs:1297`).

**Forks on the Adiri testnet.**
The epochs below are from the constants.
"First block" is the first block whose `nonce` carries that epoch (the `nonce` packs `epoch << 32 | round`, `crates/types/src/helpers.rs:284-288`), found by a binary search over `eth_getBlockByNumber` on `https://rpc.adiri.tel` on 3 December 2026 between 17:41 and 17:44 UTC (**ran**).

| Fork | Constant and line | What it changed | First block of that epoch | Evidence the fork took effect |
| --- | --- | --- | --- | --- |
| Seed signature in consensus headers | `SEED_SIGNATURE_FORK_EPOCH = 383`, `forks.rs:218` | Headers carry a BLS seed signature; a new epoch seed chain drives the committee shuffle | 314,147 at 2026-08-13 14:21:35 UTC | Indirect (see below). The code refers to "the epoch-383 recovery" and a six-hour halt (`forks.rs:101-103`) |
| Registry and WorkerConfigs code swap | `CONSENSUS_REGISTRY_FORK_EPOCH = 407`, `forks.rs:180` | Replaced both contracts' code in place and ran `migrateValidatorSets()` | 318,219 at 2026-08-19 14:59:11 UTC | **Direct (ran).** The registry code hashes to the pinned pre-fork value `0x5318…ea53` at block 318,217 and to the pinned post-fork value `0xbd1a…d8ce` at block 318,218, the closing block of epoch 406 (`forks.rs:22-23`, `forks.rs:36-37`). WorkerConfigs moves from `0x5e8a…3bf2` to `0x5830…2ff7` in the same block (`forks.rs:54-55`, `forks.rs:66-67`). The code also records that "the epoch-407 fork ran" (`forks.rs:1269-1270`) |
| Governance Safe migration | `GOVERNANCE_SAFE_FORK_EPOCH = 554`, `forks.rs:1289` | Installed the Safe v1.4.1 contract suite, replaced two Safe contracts' code and moved the governance Safe onto SafeL2 | 439,145 at 2026-09-25 08:31:47 UTC | **Direct (ran).** Storage slot 0 of the Safe at `0x…07a0` names the old singleton `0x4167…461a` at block 439,143 and SafeL2 `0x29fc…c762` at block 439,144, the closing block of epoch 553. At that block SafeL2 gains code hashing to its pinned value `0xb1f9…81ff` and the old singleton's code changes from the pinned `0xcebd…6b77` to `0x1fe2…e1c4` (`forks.rs:1102-1103`, `forks.rs:1134-1144`) |
| Leader-seeded ordering | `LEADER_SEEDED_ORDERING_FORK_EPOCH = 567`, `forks.rs:651` | Same-round certificates ordered by a seeded key | 467,049 at 2026-09-28 14:31:54 UTC | Indirect |
| Multi-worker committee layout | `MULTI_WORKERS_FORK_EPOCH = 570`, `forks.rs:504` | New committee encoding | 479,181 at 2026-09-29 08:31:57 UTC | Indirect |
| PREVRANDAO from the seed chain | `PREVRANDAO_FORK_EPOCH = 574`, `forks.rs:373` | New derivation of the EVM `PREVRANDAO` value | 492,291 at 2026-09-30 08:32:03 UTC | Indirect |
| Millisecond timestamps | `SUBSECOND_TIMESTAMP_FORK_EPOCH = 747`, `forks.rs:819` | Headers and committed sub-DAGs carry milliseconds | 528,590 at 2026-11-12 14:33:20 UTC | Indirect |
| 61-slot leader window | `LEADER_SCHEDULE_WINDOW_FORK_EPOCH = Epoch::MAX`, `forks.rs:958` | Not scheduled ("Not yet armed", `forks.rs:941`) | Not applicable | Not activated |

`ADIRI_DUP_BATCH_EPOCH = 160` (`forks.rs:71`) is a replay cut-off for old duplicate batches, not a fork (`forks.rs:238-239`).
The four forks at 554, 567, 570 and 574 were armed in one release (`forks.rs:350-354`, `forks.rs:491-495`, `forks.rs:639-643`, `forks.rs:1274-1279`).
Each first-block time falls within a minute of the boundary the code projected for it (for example 2026-09-25 08:32 UTC for epoch 554, `forks.rs:1253`), which fits the six-hour epoch grid the comments describe.

The indirect evidence for the five forks without an on-chain trace is this (inferred from what was run and read):

- The public Adiri RPC node reports `0.18.0 (55e0c10ad2147d3e7da40f58e092b47bebfc5485)` from `web3_clientVersion` (**ran**).
  That commit is `release: v0.18.0-adiri (#1905)` of 24 November 2026, an ancestor of v1.0.0, and its `forks.rs` carries all seven constants at the epochs above (**ran**, `git show` read-only).
- That node follows the chain to epoch 831: its latest block, 546,949, carries epoch 831 in its `nonce`, and the registry's `getCurrentEpoch()` returns 831 (**ran**).
- Per the code, a node whose rules differ from the fleet's fails to decode post-fork headers (forks 383 and 747) or forks away (567 and 574) (`forks.rs:209-214`, `forks.rs:355-357`, `forks.rs:643-647`, `forks.rs:812-815`).
  A node carrying all seven forks that keeps following the chain is therefore consistent with the fleet having switched them all on.
  For 570 the code says a straggler fails only when it exchanges epoch records with an upgraded peer (`forks.rs:495-500`), so this argument is weakest there.

**The count.**
Scheduled in the code: seven Adiri forks at epochs 383, 407, 554, 567, 570, 574 and 747, plus one placeholder that is not scheduled.
Known to have activated: all seven activation epochs have passed on the live testnet; two (407 and 554) are confirmed directly from contract state on chain, and five rest on the indirect evidence above.
The number to stand behind is **seven**, with the sentence: "The Adiri testnet has switched on seven protocol changes, each at a set epoch, between August and November 2026."
If only directly observed activations may be printed, the number is two, and the sentence becomes: "On the Adiri testnet, contract code at protocol addresses has been replaced at a set epoch twice: the validator registry and fee-configuration contracts at epoch 407, and the governance multisig's contracts at epoch 554."

## B5. How far consensus and execution are separate

The separation is real in the ordering logic and partial everywhere else.

**At build time.**
The consensus crates (primary, worker, executor) use the EVM execution crate `tn-reth` only in tests (`crates/consensus/executor/Cargo.toml:27-33`, `crates/consensus/primary/Cargo.toml:43`, `crates/consensus/primary/Cargo.toml:63`, `crates/consensus/worker/Cargo.toml:34-40`).
They do depend on `tn-types`, which in turn depends on reth's primitive and chain-spec crates and on alloy (`crates/types/Cargo.toml:17-21`, `crates/types/Cargo.toml:41`), and which re-exports reth's transaction type (`crates/types/src/lib.rs:89-91`).
So consensus compiles without the execution engine, but not without Ethereum's transaction and chain types (inferred).

**At run time, consensus needs four things from the EVM side.**

1. *Batch fields*: a batch holds its transactions as opaque bytes, but also an EVM fee recipient (`beneficiary`) and the EVM base fee (`crates/types/src/worker/sealed_batch.rs:66-101`).
2. *Batch validation before voting*: the worker holds an `Arc<dyn BatchValidation>` (`crates/consensus/worker/src/worker.rs:37`; trait at `sealed_batch.rs:463-474`).
   The node builds that validator from the EVM environment (`crates/node/src/engine/inner.rs:263`).
   It decodes each transaction as an EIP-2718 envelope, applies the type allowlist, checks gas and base fee, and recovers every ECDSA signer (`crates/batch-validator/src/validator.rs:108-166`).
   A batch with an unrecoverable signature costs the sending peer a Severe penalty (`crates/consensus/worker/src/network/error.rs:113`).
3. *The committee*: each epoch's committee and its BLS keys are read from the ConsensusRegistry in EVM state (`crates/tn-reth/src/env/epoch.rs:283-290`), pinned to the epoch's start for consensus use (`epoch.rs:205-216`, `epoch.rs:327-329`).
   The next committee is drawn by a seeded shuffle in the epoch-closing block and written back through the `concludeEpoch` system call (`crates/tn-reth/src/evm/block.rs:42-49`).
4. *Headers*: every consensus header carries the hash and number of the latest execution block its author knew (`crates/types/src/primary/header.rs:37-41`).

**The hand-off.**
Ordered output leaves consensus as a stream of `ConsensusOutput` values received by the `ExecutorEngine` (`crates/engine/src/lib.rs:91-93`, `lib.rs:127-135`).
In production each output is executed through `execute_consensus_output_with_signers` (`crates/engine/src/payload_builder.rs:85`), after the signers are recovered in the background; a transaction whose signer cannot be recovered is dropped, identically on every node (`crates/tn-reth/src/env/execution.rs:323-334`).
An output with no batches produces no block unless it closes an epoch (`payload_builder.rs:31`, `payload_builder.rs:194-196`).
Each EVM block header records consensus data: the leader's epoch and round in `nonce`, the batch digest in `ommers_hash`, the worker and batch index in `difficulty` (`crates/tn-reth/src/evm/block.rs:2131-2134`).

**What a new transaction signature type would have to touch** (inferred from the code paths above; no design was examined):

- the transaction envelope, because TN uses reth's `TransactionSigned` and `PooledTransaction` unchanged (`crates/types/src/lib.rs:89-91`);
- the allowlist predicate (`lib.rs:86-88`) and each place that applies it: pool, batch builder, batch validator, worker gateway and forwarding precheck (B2);
- signature checks in the batch validator (`validator.rs:351-374`, through `crates/tn-reth/src/txn_pool.rs:1187-1195`), in pool recovery (`txn_pool.rs:1198`) and at execution (`execution.rs:323-334`);
- the peer-penalty mapping for the new failure cases (`error.rs:103-120`);
- a fork gate, so that blocks from before the change replay under the old rules (B4).

Headers, votes, certificates and the ordering rule treat batch contents as opaque bytes (`sealed_batch.rs:67-79`) and would not change.
The worker's batch validation would change, but it is a component the node injects behind a trait.
A smart account that verifies a different scheme in Solidity, through the ERC-4337 contracts already in genesis, needs no protocol change at all (inferred from B1).

## B6. Genesis facts

All figures below are from `chain-configs/mainnet/genesis.yaml`, **read** and tallied by a script that parsed every account's balance (**ran**).

- Chain id 731 (`genesis.yaml:3`; `crates/types/src/genesis.rs:119`).
- Genesis timestamp `0x6b0f5f55`, which is 2026-12-01 23:59:17 UTC (`genesis.yaml:21`).
- Gas limit 30,000,000 (`genesis.yaml:23`) and genesis base fee 10 gwei (`genesis.yaml:953`).
- 100 accounts in the allocation, 22 of them with a balance.

**Total supply and allocation.**
The balances sum to exactly 100,000,000,000 TEL, and the TEL precompile's total-supply slot holds the same figure (`genesis.yaml:51`).

| Holder class | Accounts | TEL | Source |
| --- | --- | --- | --- |
| Governance Safe `0x…07a0` | 1 | 99,914,983,000 | `genesis.yaml:28-30` |
| ConsensusRegistry, holding the ten genesis validators' stakes of 1,000,000 each | 1 | 10,000,000 | `genesis.yaml:443-444`; `crates/config/src/node.rs:1195` |
| Issuance contract (reward pool) | 1 | 65,000,000 | `genesis.yaml:440-441`; `node.rs:1203-1207` |
| Reserve Safes for the next ten validators, 1,000,000 each | 10 | 10,000,000 | first at `genesis.yaml:59`; `node.rs:878-895`, `node.rs:1197-1199` |
| Governance Safe owners, 1,000 each for gas | 7 | 7,000 | for example `genesis.yaml:689-691`; `node.rs:1199-1201` |
| LayerZero bridge accounts, 5,000 each, no code | 2 | 10,000 | `genesis.yaml:838`, `genesis.yaml:874`; `chain-configs/mainnet/accounts.yaml:6-11` |
| Genesis validator Safes | 10 | 0 | first at `genesis.yaml:239`; contracts with code and no balance |

The `node.rs` lines are a test that pins the committed genesis (the test module starts at `node.rs:647`); the balances themselves were read from `genesis.yaml`.
New TEL can be created only through the governance Safe's timelocked mint at `0x7e1` (B1).
No bridge contract is in the repository or in the mainnet deployment list; the contracts' security notes say only that bridging "is being migrated to LayerZero" (`tn-contracts/SECURITY.md:20`).

**Governance Safe.**
Threshold 3 (`genesis.yaml:35`), seven owners (`genesis.yaml:34`), each owner an account with no code at genesis.
Its logic contract, named in slot 0, is the SafeL2 singleton `0x29fc…c762` (`genesis.yaml:33`; `tn-contracts/deployments/genesis/precompile-config.yaml:16`).
It owns the registry and WorkerConfigs (B1) and receives base fees (`crates/tn-reth/src/evm/handler.rs:7-15`).

**Account-abstraction and passkey contracts present at genesis.**

| Contract | Address line in `genesis.yaml` | Label line in `precompile-config.yaml` |
| --- | --- | --- |
| ERC-4337 EntryPoint v0.6 | `:782` | `:204` |
| ERC-4337 EntryPoint v0.7 | `:423` | `:214` |
| ERC-4337 EntryPoint v0.8 | `:743` | `:224` |
| Safe 4337 module v0.3.0 | `:798` | `:236` |
| Safe WebAuthn signer factory | `:681` | `:61` |
| Safe WebAuthn signer singleton | `:755` | `:65` |
| Safe WebAuthn shared signer | `:822` | `:77` |
| Daimo P-256 verifier | `:880` | `:69` |
| FCL P-256 verifier | `:863` | `:73` |
| Permit2 | `:419` | `:232` |

All of these verify secp256k1 or P-256 signatures, so none adds post-quantum protection today (inferred).

## B7. Is mainnet producing blocks?

Not observed.
Every attempt to reach a mainnet node failed, so this part makes no claim either way about mainnet liveness.

What was tried on 3 December 2026 (all **ran**, standard read-only JSON-RPC calls only):

- `https://rpc.telcoin.network`, the only mainnet RPC URL in the deployment scripts (`tn-node-deployment/lib/common.sh:30`; also `wss://rpc.telcoin.network` in its docs, same host).
  The name resolves to three addresses behind an AWS load balancer whose name begins `rpc-mainnet-public` (3.218.102.234, 52.200.118.106, 184.196.93.153).
  `eth_chainId` and `eth_blockNumber` at 17:39:41 UTC, a plain HTTPS and HTTP request at about 17:40, one `eth_chainId` to each of the three addresses directly at 17:41, and `eth_blockNumber` again at 17:50:52 UTC all failed with "Connection timed out" before any TCP connection was made.
- `http://127.0.0.1:8545`: connection refused, and nothing on this host listens on port 8545 or 8546.

The deployment repository checked out here is at `scripts-v2.2.0` of 25 November 2026 and still says "Mainnet has not launched" (`tn-node-deployment/lib/common.sh:24-27`) and that the public RPC URL "is planned and set at launch; today it serves the testnet" (`tn-node-deployment/docs/partner/mainnet-node-requirements/mainnet-node-requirements.md:37`).
That text predates the v1.0.0 genesis, so it says nothing about mainnet today.
A genesis timestamp in the past is not evidence of block production, and none is inferred from it.

For comparison, the Adiri testnet endpoint `https://rpc.adiri.tel` answered (**ran**): chain id `0x7e1` (2017); `eth_blockNumber` 546,949 at 17:39:41 and at 17:43:29 UTC, then 546,950 at 17:51 UTC; latest block timestamp 2026-12-03 16:49:45 UTC with `nonce` `0x0000033f00002f50`, that is epoch 831 and round 12,112; registry `getCurrentEpoch()` 831, `owner()` `0x…07a0`, next committee size 5, and a current committee of 5 validators.
An EVM block is built only when consensus output carries a batch or closes an epoch (`crates/engine/src/payload_builder.rs:31`, `payload_builder.rs:194-196`), so on a quiet network a block number that does not move does not by itself mean consensus has stopped; the round in the latest block's `nonce` is the better signal.
To show mainnet liveness, the same calls are needed from a host that can reach a mainnet node: `eth_chainId` returning `0x2db`, two `eth_blockNumber` readings, and the latest block's timestamp and `nonce`.

## B8. Statements the public page may make, and what the code supports

| Statement | Supported? | Exact supported wording | Evidence |
| --- | --- | --- | --- |
| "Accounts are controlled by secp256k1 signatures, as on Ethereum." | Yes, for ordinary accounts | "Ordinary accounts are controlled by secp256k1 signatures, exactly as on Ethereum, and this is the only signature a transaction can carry." | Allowlist and transaction type `crates/types/src/lib.rs:86-91`; signer checks `crates/batch-validator/src/validator.rs:351-374`, `crates/tn-reth/src/txn_pool.rs:1187-1195`; address derivation `alloy-consensus-1.8.3/src/crypto.rs:349-356`. Smart accounts can check other schemes in Solidity, and P-256 passkey verifiers are in genesis (B6), so "all accounts" would overstate it. |
| "The network changes its rules through upgrades that switch on at a set epoch." | Yes | "Protocol upgrades ship in node releases and switch on at a set epoch, so every node changes rules at the same boundary." | `crates/types/src/forks.rs:244-248`, `forks.rs:193-196`, `forks.rs:234-237`, `crates/tn-reth/src/evm/block.rs:1922-1957`. The schedule is compiled into the binary, not voted on chain, and mainnet has no upgrade scheduled yet (B4). |
| "This has been done N times on the Adiri testnet." | Yes, N = 7, of which two are verified directly on chain | "The Adiri testnet has switched on seven protocol changes, each at a set epoch, between August and November 2026." | Seven constants (`forks.rs:180`, `:218`, `:373`, `:504`, `:651`, `:819`, `:1289`); all seven epochs passed on the live chain (current epoch 831); code swaps at epochs 407 and 554 observed in contract state; the other five inferred from the public node's build and chain progress (B4). If only direct observation may be printed, use N = 2 with the B4 wording. |
| "Ordering and execution are separate layers, so account signatures can change without redesigning consensus." | Partly | "Ordering and execution are separate layers: consensus orders transactions as opaque bytes, so a new account signature type changes how nodes check and execute transactions, not the ordering protocol." | `crates/types/src/worker/sealed_batch.rs:67-79`, `crates/consensus/worker/src/worker.rs:37`, `crates/node/src/engine/inner.rs:263`. Validators do check account signatures before voting (`validator.rs:108-166`) and read the committee from an EVM contract (`crates/tn-reth/src/env/epoch.rs:283-290`), so the change still reaches every node and needs a fork (B5). "Without touching consensus" would overstate it. |
| "Validator membership is decided by a contract on the chain." | Partly | "Validator membership is recorded and enforced on chain by a system contract: governance admits each validator, the validator stakes and registers its key there, and every epoch's committee is drawn from that contract and written back to it." | Admission by the owner `tn-contracts/src/consensus/ConsensusRegistry.sol:941-954`; staking and key registration `ConsensusRegistry.sol:584-605`, `:1029-1070`; committee drawn by the node and stored through a system call `crates/tn-reth/src/evm/block.rs:42-49`, `ConsensusRegistry.sol:101`; node reads it back `epoch.rs:283-290`. "Decided by a contract" hides that admission is a governance decision and selection is the protocol's shuffle. |
| "Mainnet is live and producing blocks." | Not observed | No wording supported by this research. Supportable instead: "The mainnet genesis, chain id 731, is fixed in the v1.0.0 release." | `chain-configs/mainnet/genesis.yaml:3`, `genesis.yaml:21`; every attempt to reach a mainnet node timed out (B7). |
| "A validator's BLS key can be replaced." | No | "A validator's BLS key is fixed for the life of its registration; changing it means exiting and joining again under a new address." | `ConsensusRegistry.sol:1161`, `:1646`; `docs/src/staking/how-to-stake.md:346-347` |
| "The system contracts can be upgraded." | Only by a protocol fork | "The system contracts are not proxies; their code can change only through a protocol upgrade that replaces it at a set epoch, as was done for the registry and fee-configuration contracts on the Adiri testnet." | B3, B4 |
| "Hash-based parts are not broken by quantum computers." | Yes | "The hashes that bind state and transactions (Keccak-256) are weakened, not broken, by known quantum algorithms." | B1 rows on tries and hash precompiles (exposure inferred) |

## B9. Corrections to the planning notes, and documentation that disagrees with the code

**Corrections to the planning notes.**
All 88 `path:line` citations in sections 1 to 8 of the planning notes were re-opened: 76 confirmed, 12 corrected (four of them only in their line ranges), and none not found.
The corrections are below, together with claims that were confirmed but need a qualifier.

| Planning-note claim | Finding | Right lines |
| --- | --- | --- |
| "Accepted on mainnet: legacy, EIP-2930 and EIP-1559" | The allowlist is the same on every chain, by design | `crates/types/src/lib.rs:80-88` (comment at `:85`) |
| Blobs and set-code transactions are rejected "at four points", the fourth being "RPC forwarding drops them" (`rpc_tx_forward.rs:222`) | Three refusals run inside every node (pool, builder, validator). The forwarding check is optional (`--sanitize-txs` on a forwarding observer) and returns an error rather than dropping. The worker gateway, a fifth screen, was missing. The project plan repeats "four explicit gates" | `crates/tn-reth/src/rpc_tx_forward.rs:1-28`, `rpc_tx_forward.rs:213-226`; `bin/worker-gateway/src/proxy.rs:2773-2791` |
| Batch builder strips them at `batch.rs:173-183`; validator rejects at `validator.rs:317-325` | Ranges slightly short | `crates/batch-builder/src/batch.rs:173-187`; `crates/batch-validator/src/validator.rs:308-328` |
| reth path dependencies at `Cargo.toml:144-186` | One line short | `Cargo.toml:144-187` |
| Delegation is checked by `ECDSA.tryRecoverCalldata` or ERC-1271 | `tryRecoverCalldata` is used only for accounts carrying an EIP-7702 delegation; every other account goes through Solady's `SignatureCheckerLib` (ECDSA for accounts without code, ERC-1271 for contracts) | `tn-contracts/src/consensus/ConsensusRegistry.sol:1118-1124` |
| Registry owner on mainnet is the governance Safe, citing `node.rs:1206` | `node.rs:1206` is a comment inside a test module. The claim holds on independent evidence: the registry's genesis storage slot decodes to `0x…07a0` | `chain-configs/mainnet/genesis.yaml:450`; test module starts `crates/config/src/node.rs:647` |
| Governance Safe 3-of-7 at `genesis.yaml:33-35` | Owner count and threshold are at `:34` and `:35`; `:33` is the Safe's logic-contract slot | `chain-configs/mainnet/genesis.yaml:33-35` |
| WorkerConfigs mainnet owner "not verified" | Slot 0 holds `0x…07a0`, so the owner is the governance Safe (inferred from storage order) | `chain-configs/mainnet/genesis.yaml:938` |
| TEL allocation from `node.rs:1188-1236` | Those lines are a test fixture. The balances were confirmed from `genesis.yaml` itself: they sum to exactly 100,000,000,000 TEL, matching the total-supply slot | `chain-configs/mainnet/genesis.yaml:28-30`, `:51`, `:440-444` (B6) |
| "The 407 swap is confirmed as having run"; others "proven on adiri" | The 407 and 554 forks are now confirmed from contract state on the live testnet; all seven epochs have passed; the other five are inferred | B4 |
| No on-chain detection of a different schedule | Confirmed, with a qualifier: a wrong schedule surfaces as a decode failure or a fork, not silently | `crates/types/src/forks.rs:205-214` |
| Committee read at `env/epoch.rs:217` | Line 217 is the tip read that consensus must not use; consensus uses the epoch-start read. The registry calls at `:285-289` are right | `crates/tn-reth/src/env/epoch.rs:205-216`, `epoch.rs:283-290`, `epoch.rs:327-329` |
| Hand-off into `execute_consensus_output` (`payload_builder.rs:58`); untrusted transactions dropped at `payload_builder.rs:115-117` | `execute_consensus_output` is kept only for tests; production calls `execute_consensus_output_with_signers`. Lines 115-117 are a counting comment; the drop happens during signer recovery | `crates/engine/src/payload_builder.rs:51-58`, `payload_builder.rs:85`; `crates/tn-reth/src/env/execution.rs:323-334` |
| "Consensus compiles without the EVM crates" | It compiles without the execution crate `tn-reth`, but not without reth's primitive and chain-spec crates, which `tn-types` depends on | `crates/types/Cargo.toml:17-21`, `crates/types/Cargo.toml:41` |
| KZG point evaluation listed as part of the standard set | Included only when a KZG back end is compiled; `c-kzg` is in the lock file, so present is likely but inferred | `revm-precompile-32.1.0/src/lib.rs:186-187`; `Cargo.lock:2051-2052` |

**Where the repository's documentation disagrees with the code.**

- `docs/src/evm-compatibility.md:111` says "the EIP-4844 transaction type is recognized"; the pool refuses blob transactions at admission and the batch validator rejects any batch carrying one (`crates/tn-reth/src/txn_pool.rs:326-338`, `crates/batch-validator/src/validator.rs:317-328`).
- `docs/src/evm-compatibility.md:13` says "All Ethereum hardfork rules through Prague/Pectra are active"; true of the EVM rule set, but Prague's EIP-7702 transactions are refused (`crates/types/src/lib.rs:86-88`).
- `docs/src/architecture/native-token.md:33-57` describes bridging TEL through Axelar as wTEL; the code instead allocates all 100,000,000,000 TEL at genesis, lets only the governance Safe mint more after a seven-day delay, deploys a WETH9-style WTEL at `0x…37E1` (`tn-contracts/src/WTEL.sol:6-13`, `chain-configs/mainnet/genesis.yaml:52-55`) and funds two LayerZero bridge accounts (`chain-configs/mainnet/accounts.yaml:6-11`; `tn-contracts/SECURITY.md:20`).
- `docs/src/canonical-updates.md:150-158` says consensus "has no dependency on EVM" and "does not parse, validate, or interpret transaction contents"; the batch validator decodes every transaction and recovers its signer before a validator votes (`crates/batch-validator/src/validator.rs:108-166`), and the committee comes from an EVM contract (`crates/tn-reth/src/env/epoch.rs:283-290`).
- Outside the node repository, the deployment scripts checked out here (`scripts-v2.2.0`, 25 November 2026) still say "Mainnet has not launched" (`tn-node-deployment/lib/common.sh:24`); they predate the v1.0.0 genesis.

## Not verified (Part B)

- Whether mainnet is producing blocks: no mainnet endpoint could be reached from this host (B7).
- Activation of the five Adiri forks that leave no trace in contract state (383, 567, 570, 574, 747): inferred from the public node's build and chain progress, not observed directly.
  Which build the Adiri validators themselves run was not checked.
- The feature flags of the shipped mainnet binary: the default feature set is empty (`crates/tn-reth/Cargo.toml:148`), but the release build command was not checked, so the absence of the `faucet` and `test-utils` features in the binary is not verified.
- The Safe contracts' own signature checking (ECDSA, ERC-1271, pre-approved hashes) was not re-read; it is described as standard Safe behaviour.
- Whether the seven governance Safe owners are ordinary key-pair accounts: they have no code at genesis, which is all that was checked, and whether their public keys are already exposed on mainnet needs mainnet access.
- The registry and WorkerConfigs owner values come from decoding storage slots by declaration order, not from compiler storage-layout output.
- What the LayerZero bridge path trusts, and what kind of accounts the two bridge addresses are.
- Which secp256k1 library each recovery path uses, and whether any genesis contract calls the BN254 or KZG precompiles.
- Classical security levels of the individual curves (for example BN254) were not checked against a source; the exposure columns rest on the general mechanisms only.

# Part C: node links (transport)

This part covers the links between nodes: how a node reaches another node, how the two agree on session keys, and how each proves who it is.
Paths without a prefix are relative to the telcoin-network checkout at tag `v1.0.0` (commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`).
`REG/` stands for the published crate sources at the locked versions, `~/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/`.
All lines were read on 2026-12-03.

## C.1 Inventory

Terms used below.
QUIC is the UDP-based transport protocol that carries every node link; it uses TLS 1.3 for its handshake.
A key exchange group is the mathematical setting in which the two ends agree on a session secret.
X25519MLKEM768 is a hybrid group: it runs the elliptic-curve exchange X25519 and the lattice-based key encapsulation ML-KEM-768 side by side and combines both results, so the session secret stays protected while either part holds.
A PeerId is the libp2p name of a node, computed from its network identity public key.

| What is protected | Mechanism | Primitive and parameters | Where (path:line) | Exposure to a large quantum computer | Exposure to a classical break of elliptic curves | Notes |
| --- | --- | --- | --- | --- | --- | --- |
| All node-to-node traffic (primary and worker networks) | Transport protocol | QUIC version 1 over UDP, through `libp2p-quic` 0.14.0 (patched) and quinn 0.11.9; no TCP, Noise or Yamux transport is built | `crates/network-libp2p/src/consensus.rs:953-964`; `crates/network-libp2p/Cargo.toml:12-19`; `patches/libp2p-quic/src/config.rs:144` (`support_draft_29: false`) | none known | none known | Read. The exposure lies in the rows below, not in QUIC itself. |
| Confidentiality and integrity of session data | TLS 1.3 record protection inside QUIC | TLS 1.3 only. Suites offered in order: ChaCha20-Poly1305 with SHA-256, AES-256-GCM with SHA-384, AES-128-GCM with SHA-256. Two nodes negotiate ChaCha20-Poly1305 | `REG/libp2p-tls-0.7.0/src/verifier.rs:48-57`; `src/lib.rs:48-58,76-88` | none known | none known | Read; suite negotiated between nodes ran (C.3). QUIC Initial packets, which carry the ClientHello and ServerHello, are keyed from the connection ID alone (`patches/quinn-proto/src/crypto/rustls.rs:56-58`) and so give no secrecy (inferred); they hold key shares and public parameters, no secrets. |
| Session keys between two v1.0.0 nodes | TLS 1.3 key exchange | X25519MLKEM768, code point `0x11EC`: X25519 plus ML-KEM-768. The client sends a hybrid share and an X25519 share | `REG/rustls-0.23.46/src/crypto/aws_lc_rs/mod.rs:254-262`; `src/client/hs.rs:291-314`; `src/msgs/enums.rs:257` | none known | none known | Negotiated: ran (C.3). The X25519 half falls to either attack; the session secret then still rests on ML-KEM-768. Resumed sessions also run a fresh hybrid exchange (ran). |
| Session keys with a peer that does not offer the hybrid group | TLS 1.3 key exchange, fallback | Offer order X25519MLKEM768, X25519 (`0x001D`), secp256r1 (`0x0017`), secp384r1 (`0x0018`); the client's order decides | `REG/rustls-0.23.46/src/server/hs.rs:549-583,646-657`; `src/server/tls13.rs:221-244` | breaks | breaks | Ran: a classical client gets X25519 or its own first choice. No v1.0.0 node falls back. Recorded traffic of such a session could be decrypted later (inferred). |
| Proof that the TLS endpoint holds the certificate key | TLS 1.3 CertificateVerify, both directions | ECDSA P-256 with SHA-256 certificate key, signed with aws-lc-rs, verified with ring | `REG/libp2p-tls-0.7.0/src/certificate.rs:45,57`; `src/verifier.rs:142-148,164-198`; `src/certificate.rs:305-366` | breaks | breaks | Read. Mutual: the listener demands a client certificate (`offer_client_auth` returns true, `verifier.rs:164-166`; rustls makes it mandatory by default, `REG/rustls-0.23.46/src/verify.rs:170-172`). |
| The TLS certificate | Self-signed X.509 certificate generated by libp2p-tls | ECDSA P-256 / SHA-256 key pair from `rcgen`; validity 1 January 1975 to 1 January 4096 (rcgen default, not overridden) | `REG/libp2p-tls-0.7.0/src/certificate.rs:88-121`; `REG/rcgen-0.13.2/src/certificate.rs:92-96`; `patches/libp2p-quic/src/config.rs:133-140` | breaks | breaks | Read. A new key pair is made each time a TLS configuration is built: once for the client role and once for the server role of each swarm, at start-up, then reused for every connection until the process stops (inferred from the lines cited). It is not short-lived in the sense of validity: the expiry check (`certificate.rs:383`) passes until 4096, and nothing revokes an old certificate. So anyone who recovers the key of any certificate a node has ever shown could present that certificate as the node at the transport layer indefinitely (inferred). |
| Binding of the certificate to the node's identity | libp2p TLS extension, critical, OID 1.3.6.1.4.1.53594.1.1 | Identity public key plus an identity-key signature over `libp2p-tls-handshake:` followed by the certificate's public key; for the node this is Ed25519 | `REG/libp2p-tls-0.7.0/src/certificate.rs:34,41,240-273,379-420`; `patches/libp2p-quic/src/connection/connecting.rs:66-88` | breaks | breaks | Read. The PeerId is taken from the identity key in the extension (`certificate.rs:299-301`). `libp2p-identity` is compiled with Ed25519 only (`Cargo.lock:4994-5010`), so other identity key types cannot be decoded (inferred). |
| The node's network identity | libp2p identity key pair, one per swarm (primary, each worker) | Ed25519; secret = first 32 bytes of BLAKE3 of the node's BLS signature over a fixed seed string | `crates/types/src/crypto/network.rs:14`; `crates/config/src/keys.rs:603-609,566-578`; `crates/types/src/crypto/mod.rs:267` | breaks | breaks | Read. See C.5: the BLS key is the single root. Recovering that one BLS secret yields every network secret of the node without attacking Ed25519 (inferred). |
| Gossip messages | gossipsub message signing, `MessageAuthenticity::Signed`, `ValidationMode::Strict` | Ed25519 signature by the author's network identity over `libp2p-pubsub:` plus the encoded message (`from`, `data`, `seqno`, `topic`) | `crates/network-libp2p/src/consensus.rs:771-775`; `crates/network-libp2p/src/gossip_config.rs:153,235-237`; `patches/libp2p-gossipsub/src/behaviour.rs:3080-3083`; `patches/libp2p-gossipsub/src/protocol.rs:47,248-290` | breaks | breaks | Read. Consensus content carried in gossip keeps its own BLS signatures (Part A); this row is about who may author a gossip message. |
| Which nodes may publish on committee topics | Publisher allowlist by validator BLS key | No new primitive: the gossip author's PeerId is mapped to a BLS key and checked against the topic's allowed set | `crates/network-libp2p/src/consensus.rs:2793-2818` | breaks | breaks | Read. Authorisation, not a signature. It inherits the gossip Ed25519 signature and the node-record binding below. |
| Node records (addresses and keys a node advertises through Kademlia) | Two signatures over a domain-separated encoding | BLS12-381 (minimal-signature variant) over label, chain id, role, worker id and info; Ed25519 co-signature by the network key over the same plus the BLS key | `crates/node-record/src/record.rs:146-190,271-284`; `crates/types/src/crypto/bls_keypair.rs:27,60-61` | breaks | breaks | Read. The record is what links a PeerId to a BLS key. Whoever can sign with a validator's BLS key can publish a record binding that validator to a network key of their choosing (inferred). |
| Request-response messages | Identity of the QUIC connection | No per-request signature: the requester is the TLS-authenticated PeerId, mapped to a BLS key through the peer manager | `crates/network-libp2p/src/consensus.rs:2200-2235` | breaks | breaks | Read. Inherits the certificate, identity and node-record rows. Messages that carry consensus objects keep their own BLS signatures (Part A). |
| QUIC stateless-reset and address-validation tokens | quinn token keys | HMAC-SHA256 with a random 64-byte key; HKDF-SHA256 then AES-256-GCM for Retry and NEW_TOKEN tokens | `patches/quinn-proto/src/config/mod.rs:193-203`; `patches/quinn-proto/src/crypto/ring_like.rs:8-33`; `crates/config/src/network/quic.rs:93` (Retry on by default) | none known | none known | Read. Symmetric keys held only by the node. |
| All TLS session secrets | TLS key logging hook | `rustls::KeyLogFile`, active when the `SSLKEYLOGFILE` environment variable names a file | `REG/libp2p-tls-0.7.0/src/lib.rs:65,90`; `docs/transport-patches/libp2p-quic/README.md:210-217` | none known | none known | Read. Not a cryptographic weakness, but if the variable is set every session secret, hybrid or not, is written to disk. The rule that it "must be unset in every node process" is documentation and CI only: no file under `crates/` or `bin/` clears it (read, `git grep SSLKEYLOGFILE`). Whether deployment scripts clear it was not checked. |

## C.2 Versions

The node resolves the following transport and cryptography crates (read, `Cargo.lock`).

| Crate | Version | Source | `Cargo.lock` line |
| --- | --- | --- | --- |
| `libp2p` | 0.57.0 | crates.io | 4874-4875 |
| `libp2p-quic` | 0.14.0 | in-tree patch `patches/libp2p-quic` | 5077-5078 |
| `libp2p-tls` | 0.7.0 | crates.io | 5164-5167 |
| `libp2p-identity` | 0.3.0 | crates.io | 4994-5010 |
| `libp2p-gossipsub` | 0.50.1 | in-tree patch `patches/libp2p-gossipsub` | 4965-4966 |
| `quinn` | 0.11.9 | crates.io | 6635-6636 |
| `quinn-proto` | 0.11.19 | in-tree patch `patches/quinn-proto` | 6656-6657 |
| `rustls` | 0.23.46 | crates.io | 8628-8640 |
| `rustls-webpki` | 0.103.16 | crates.io | 8714-8715 |
| `aws-lc-rs` | 1.18.1 | crates.io | 1518-1519 |
| `aws-lc-sys` | 0.45.0 | crates.io | 1528-1529 |
| `ring` | 0.17.14 | crates.io | 8414-8415 |
| `rcgen` | 0.13.2 | crates.io | 6874-6875 |
| `ed25519-dalek` | 3.0.0 | crates.io | 3028-3029 |

The workspace asks for `libp2p` 0.57.0 (read, `Cargo.toml:321`).
The `[patch.crates-io]` section replaces five crates with in-tree copies (read, `Cargo.toml:326-339`): `quinn-proto`, `libp2p-quic`, `libp2p-connection-limits`, `libp2p-gossipsub` and `revm-inspectors`.
None of the patches changes TLS, key exchange or signature code (read):
- `libp2p-quic` adds QUIC Retry for unvalidated source addresses and bounds on the queue of incoming connection attempts, to close a private advisory (`patches/libp2p-quic/PATCH.md:25-40`).
  Its diff touches the TLS crate only to name `libp2p-tls = "0.7.0"` as a registry dependency (`patches/libp2p-quic/upstream.diff:42,48`), and the record states that dependencies, features and crypto provider match upstream (`patches/libp2p-quic/PATCH.md:13-17`).
- `quinn-proto` adds counters for incoming connection attempts; it was moved to 0.11.19 for two RustSec advisories, with the Telcoin diff unchanged (`patches/quinn-proto/PATCH.md:7-16`).
  The diff does not touch `src/crypto/rustls.rs` (read, file list of `patches/quinn-proto/upstream.diff`).
- `libp2p-gossipsub` fixes promise expiry and protocol-rejection reporting (`patches/libp2p-gossipsub/PATCH.md:3`); `libp2p-connection-limits` fixes per-peer connection accounting (`patches/libp2p-connection-limits/PATCH.md:3-4`).
- `libp2p-tls` is not patched in the release; an upstream change to its verification path is recorded as a candidate only, "proposed, not carried or release-qualified" (`docs/transport-patches/libp2p-tls-6634/README.md:3`).

Two cryptography libraries are both live in the transport, for different jobs (read):
- aws-lc-rs supplies the TLS key exchange, the record ciphers and the signing key for the TLS certificate (`REG/libp2p-tls-0.7.0/src/lib.rs:48,76`, `src/certificate.rs:57`).
- ring verifies certificate self-signatures and TLS handshake signatures (`REG/libp2p-tls-0.7.0/src/certificate.rs:318-366`), and keys QUIC's stateless-reset and Retry tokens (`patches/quinn-proto/src/crypto/ring_like.rs:8-33`).
- `rustls` is built with the features `aws_lc_rs`, `logging`, `prefer-post-quantum`, `ring`, `std` and `tls12` in the node graph, as recorded by the repository's transport qualification (`docs/transport-patches/libp2p-quic/README.md:196-200`).
  The `ring` and `tls12` features do not change what libp2p uses, because `libp2p-tls` names the aws-lc-rs provider and TLS 1.3 explicitly (read, `REG/libp2p-tls-0.7.0/src/lib.rs:48-58`, `src/verifier.rs:48`).
- `libp2p-identity` is built with Ed25519 only: its dependency list in the lock has `ed25519-dalek` and no RSA, secp256k1 or P-256 crate (read, `Cargo.lock:4994-5010`).

## C.3 Key exchange

**Answer.**
Two nodes built from v1.0.0 negotiate the hybrid group X25519MLKEM768, code point `0x11EC` (read, `REG/rustls-0.23.46/src/msgs/enums.rs:257`).
The evidence is a handshake run on 2026-12-03 between a client and a server built from the same crate versions and features as `Cargo.lock`, configured the way the node configures them, with the negotiated group printed on both sides (ran).
That is stronger than reading the selection logic, which on its own shows only what the result must be.
It is weaker than a recorded handshake at these versions, and the repository has none: its committed evidence predates v1.0.0 (see "Recorded evidence" below).
It was not observed on the live network, and no node other than the probe's own endpoints was contacted.

**How the node builds its TLS configuration (read).**
- The swarm is built with `SwarmBuilder::with_existing_identity(keypair).with_tokio().with_quic_config(...)` and no other transport (`crates/network-libp2p/src/consensus.rs:953-964`).
- `with_quic_config` passes `libp2p_quic::Config::new(&keypair)` to the node's closure (`REG/libp2p-0.57.0/src/builder/phase/quic.rs:32-46`; the TCP phase it skips starts from a dummy transport, `REG/libp2p-0.57.0/src/builder/phase/tcp.rs:110`).
- `Config::new` wraps `libp2p_tls::make_client_config(keypair, None)` and `make_server_config(keypair)` in quinn's `QuicClientConfig` and `QuicServerConfig` unchanged (`patches/libp2p-quic/src/config.rs:133-140`).
- The node's closure changes only timeouts, stream and data limits, the Retry policy and queue bounds (`crates/config/src/network/quic.rs:104-112`, `crates/network-libp2p/src/consensus.rs:955-963`).
  No file under `crates/` or `bin/` sets a TLS configuration, key exchange group or crypto provider for the libp2p transport (read, `grep` for `client_tls_config`, `make_client_config`, `kx_groups`, `NamedGroup` and `aws_lc`).
- `make_client_config` and `make_server_config` start from `rustls::crypto::aws_lc_rs::default_provider()`, replace only the cipher suites, and allow TLS 1.3 only (`REG/libp2p-tls-0.7.0/src/lib.rs:48-58,76-88`, `src/verifier.rs:48-57`).
- `libp2p-tls` turns on rustls's `aws-lc-rs` and `prefer-post-quantum` features itself (`REG/libp2p-tls-0.7.0/Cargo.toml`, `[dependencies.rustls]`).
  With that feature the aws-lc-rs default list is X25519MLKEM768, X25519, secp256r1, secp384r1, in that order (`REG/rustls-0.23.46/src/crypto/aws_lc_rs/mod.rs:254-262`).
  Without it, X25519MLKEM768 would still be offered, but last (same lines).

**What a client sends and how a server chooses (read, rustls 0.23.46).**
- The client lists every configured group in provider order in its supported-groups extension (`REG/rustls-0.23.46/src/client/hs.rs:215-225`).
- It sends a key share for one group: the group remembered for that server name, or else the first in its list (`REG/rustls-0.23.46/src/client/tls13.rs:306-327`).
  When that group is a hybrid whose classical half is also configured, it adds a second share for the classical half at no extra cost (`REG/rustls-0.23.46/src/client/hs.rs:291-314`).
  A v1.0.0 node therefore sends an X25519MLKEM768 share and an X25519 share.
- The server walks the client's supported-groups list in the client's order and takes the first group it also supports (`REG/rustls-0.23.46/src/server/hs.rs:549-583,646-657`).
  If the client sent a share for that group the handshake goes ahead; otherwise the server asks for one with a HelloRetryRequest, an extra round trip in which the client sends a new key share (`REG/rustls-0.23.46/src/server/tls13.rs:221-244`).
- So the client's order decides, and two identical v1.0.0 configurations must select X25519MLKEM768 in a single round trip (inferred from the lines above; confirmed by the run below).

**The run (ran, 2026-12-03).**
A probe crate was built outside the repository, starting from a copy of the node's `Cargo.lock` and a byte-for-byte copy of `patches/quinn-proto`.
The lockfile it resolved has the same version and checksum as the node's for `libp2p-tls`, `libp2p-identity`, `libp2p-core`, `rustls`, `rustls-webpki`, `aws-lc-rs`, `aws-lc-sys`, `ring`, `quinn`, `quinn-proto`, `quinn-udp`, `rcgen`, `x509-parser` and `ed25519-dalek` (ran, field-by-field comparison).
It enabled the same `rustls` and `quinn` features as the node graph, plus quinn-proto's `__rustls-post-quantum-test` feature.
That feature is empty and only exposes the negotiated group in quinn's handshake data (read, `patches/quinn-proto/Cargo.toml:43`, `patches/quinn-proto/src/crypto/rustls.rs:60-77,262-271`).
The probe built its TLS configurations by calling `libp2p_tls::make_client_config(&key, None)` and `make_server_config(&key)` and wrapping them exactly as `libp2p-quic` does, with fresh Ed25519 identity keys, and connected a quinn client to a quinn server over UDP on the loopback interface, three times.
`SSLKEYLOGFILE` was unset.
Platform: Linux 7.0.0 x86_64, rustc 1.97.1.
The probe's source, its manifest and its full output are kept in `research/evidence/key-exchange-probe-2026-12-03/`.

```
[cfg] node client kx_groups (offer order): X25519MLKEM768 (0x11EC), X25519 (0x001D), secp256r1 (0x0017), secp384r1 (0x0018)
[cfg] node client cipher suites: TLS13_CHACHA20_POLY1305_SHA256, TLS13_AES_256_GCM_SHA384, TLS13_AES_128_GCM_SHA256
[udp] transport: QUIC v1 over UDP loopback, quinn 0.11.9, carried quinn-proto 0.11.19
[udp] client negotiated group: X25519MLKEM768 (0x11EC)
[udp] server negotiated group: X25519MLKEM768 (0x11EC)
[udp] ALPN client=Some("libp2p") server=Some("libp2p")
[udp] client saw server PeerId match: true
[udp] server saw client PeerId match: true
```

All three connections gave the same result.
The probe then drove further handshakes through rustls's QUIC interface in memory, to see the cipher suite, the handshake kind and the fallbacks (ran).

| Client | Server | Group negotiated (both sides agree) | Cipher suite | Handshake |
| --- | --- | --- | --- | --- |
| v1.0.0 node | v1.0.0 node | X25519MLKEM768 | TLS13_CHACHA20_POLY1305_SHA256 | full, one round trip |
| classical client (X25519, P-256, P-384) | v1.0.0 node | X25519 | (client's choice) | full |
| P-256-only client | v1.0.0 node | secp256r1 | (client's choice) | full |
| v1.0.0 node | classical server (X25519, P-256, P-384) | X25519 | TLS13_CHACHA20_POLY1305_SHA256 | full, no retry (the extra X25519 share is used) |
| v1.0.0 node | P-256-only server | secp256r1 | TLS13_CHACHA20_POLY1305_SHA256 | with HelloRetryRequest |
| v1.0.0 node | server preferring P-384 first, hybrid last | X25519MLKEM768 | TLS13_CHACHA20_POLY1305_SHA256 | full |
| client preferring P-384 first, hybrid last | v1.0.0 node | secp384r1 | (client's choice) | full |
| ML-KEM-768-only client | v1.0.0 node | none: refused, "NoKxGroupsInCommon" | none | failed |
| v1.0.0 node, reconnecting to the same server | v1.0.0 node | X25519MLKEM768 | TLS13_CHACHA20_POLY1305_SHA256 | resumed |

A resumed session still runs a fresh key exchange in the hybrid group, so resumption does not drop the post-quantum part (ran).

**Fallback order.**
A peer that does not offer the hybrid group gets the first group in its own list that the node supports: X25519, then secp256r1, then secp384r1 for a typical classical client (read and ran, above).
That session is protected only by elliptic-curve key exchange.
No v1.0.0 node is such a peer.
A node does not refuse a classical-only peer at the TLS layer: all four groups stay enabled by decision (`testing/quic-handshake/DECISION.md:3-6`).

**A side effect worth knowing (ran).**
`libp2p-quic` dials every peer under the same TLS server name, `"l"` (read, `patches/libp2p-quic/src/transport.rs:316-320`), and rustls remembers the last group used per server name (read, `REG/rustls-0.23.46/src/client/tls13.rs:1439-1443`).
After a node has once connected to a classical-only peer, its next connection to any peer opens with an X25519 share only.
Between two v1.0.0 nodes the server still selects X25519MLKEM768 and sends a HelloRetryRequest, so the session ends hybrid at the cost of one extra round trip (ran: one client configuration reused for a node, then a classical server, then another node).
This is not a downgrade between nodes, but any classical-only peer that a node dials can cause it.

**Size of the first flight (ran).**
The v1.0.0 ClientHello is 1,414 bytes of TLS handshake data, against 178 bytes for an X25519-only ClientHello.
The server's first flight is about 1,760 bytes, against 657 to 688 bytes for classical groups.
QUIC requires the first client datagram to be at least 1,200 bytes (read, `patches/quinn-proto/src/lib.rs:334-336`), so the hybrid ClientHello no longer fits in one Initial packet and takes two (inferred).

**What the repository's decision record says.**
- It retains X25519MLKEM768, X25519, secp256r1 and secp384r1 and keeps the provider's default order and post-quantum support (`testing/quic-handshake/DECISION.md:3-6`).
- It found that the group costs differ but not that they cause a capacity problem, and that reordering the server's list did not change the selected group (`DECISION.md:8-14`).
- Measured server-side key exchange medians were 36 µs for X25519 and 52 µs for X25519MLKEM768, and the P-384 server operation took about four times the hybrid one (`DECISION.md:35-43`).
- The denial-of-service point it records is that the listener's first-flight work, about 106 µs median with the hybrid group, happens before the client's certificate is available, so identity-based early refusal cannot avoid it (`DECISION.md:46-57,73-77`).
- The harness README adds that "Group cost alone does not authorize removing a supported group or post-quantum protection" (`testing/quic-handshake/README.md:120-121`).
- The decision records timings, not first-flight sizes in bytes.

**Recorded evidence, and why it does not settle v1.0.0 (read).**
- `testing/quic-handshake/evidence/2026-09-24-macos-arm64.json` records "group": "X25519MLKEM768" on both peers for the default scenario, but its `versions` field is rustls 0.23.37, aws-lc-rs 1.16.2, aws-lc-sys 0.39.1 and rustls-webpki 0.103.10, from an older node lockfile (`DECISION.md:18-21`).
- v1.0.0 locks rustls 0.23.46, aws-lc-rs 1.18.1, aws-lc-sys 0.45.0 and rustls-webpki 0.103.16.
  The harness pins were moved to those versions (`testing/quic-handshake/Cargo.toml:13-20`), but no new report was committed; the README allows a re-pin "without new measurements" (`testing/quic-handshake/README.md:51-53`).
- `docs/transport-patches/libp2p-quic/evidence/crypto-before.txt` lists the provider's groups, not a negotiated group; `ci-linux.json` records rustls 0.23.45 and no negotiated group.
- To close the gap, the repository's own harness was copied out of the tree, prepared from the registry copy of `libp2p-tls` 0.7.0, built with Rust 1.94 and `--locked` at the v1.0.0 pins, and run with five samples per scenario (ran, 2026-12-03, Linux x86_64).
  Its own version check passed, and every scenario gave the group the decision record reports: default and reversed-server X25519MLKEM768, reversed-client secp384r1, each single group as forced, reconnect one full then resumed with X25519MLKEM768, an ML-KEM-768-only client refused, and a wrong expected PeerId refused.

## C.4 Authentication

The hybrid group protects one thing: the confidentiality of a session against someone who records it today and tries to decrypt it later.
It does nothing to prove who is at the other end.
That proof rests entirely on classical signatures, all of which a large quantum computer would break (read, rows in C.1):
- the ECDSA P-256 signature with which each end proves it holds its TLS certificate key (`REG/libp2p-tls-0.7.0/src/certificate.rs:45,57`, `src/verifier.rs:142-148,192-198`);
- the Ed25519 signature in the certificate extension that binds that certificate to the node's PeerId (`REG/libp2p-tls-0.7.0/src/certificate.rs:240-273,398-420`);
- the BLS12-381 signature and Ed25519 co-signature on the node record that binds the PeerId to a validator's BLS key (`crates/node-record/src/record.rs:271-284`);
- the Ed25519 signature on every gossip message (`crates/network-libp2p/src/consensus.rs:771-775`).

No post-quantum signature is offered or accepted anywhere on this path (read):
- the TLS verifier lists only ECDSA, Ed25519 and RSA schemes (`REG/libp2p-tls-0.7.0/src/verifier.rs:88-102`);
- the certificate algorithm is fixed at P-256 (`REG/libp2p-tls-0.7.0/src/certificate.rs:45`);
- `libp2p-identity` 0.3.0 knows only Ed25519, RSA, secp256k1 and ECDSA identity keys (`REG/libp2p-identity-0.3.0/src/lib.rs:119-124`).

Authentication is attacked in real time, not after the fact: recording a handshake today does not let anyone impersonate a node later (inferred).
The weakness is that every public key involved is already published and long-lived.
Node records carry the network and BLS public keys, the network identity never changes while the BLS key stays the same (C.5), and old certificates stay valid until 4096 (C.1).
So on the day a large quantum computer exists, an attacker could act as any node at the transport layer at once, with no harvest needed (inferred).

Why confidentiality matters less here: almost everything these links carry is public within seconds, because transactions, batches, headers, certificates and votes end up in blocks or in consensus records that anyone can fetch.
A forged identity, by contrast, would let an attacker send requests and gossip as a validator's node, so authentication is the property whose loss would matter.

What is nonetheless private on these links (inferred from what the network carries; not traced message by message):
- transactions in worker batches for the short time before they are executed;
- the TLS session secrets themselves;
- no long-term key material crosses these links: every key involved is public or stays on its own node.
Which node talks to which, and when, is visible to an observer in any case, because QUIC Initial packets carry no secrecy (C.1).

## C.5 One root key

Every network identity key of a node is derived from its validator BLS key (read):
- the Ed25519 secret is the first 32 bytes of the BLAKE3 hash of the node's BLS signature over a seed string (`crates/config/src/keys.rs:603-609`, `crates/types/src/crypto/mod.rs:267`);
- the seed strings default to the public constants "primary network keypair" and "worker network keypair", read from `primary.seed` and `worker.seed` when present (`crates/config/src/keys.rs:402-406,481-482`, `crates/config/src/node.rs:20-22`);
- worker networks above 0 append the worker id to the seed (`crates/config/src/keys.rs:566-578`);
- the BLS signature uses BLS12-381 in the minimal-signature variant with a fixed domain tag (`crates/types/src/crypto/bls_keypair.rs:27,60-61`);
- the code's own note says the network keys "are derived from the BLS key" so they need not be stored on disk (`crates/config/src/keys.rs:250-254`).

What follows (inferred from the lines above):
- One secret controls everything a node signs: whoever obtains the BLS secret key, by theft or by a quantum computer working from the public BLS key, can compute every network identity of that node and does not need to attack Ed25519 or P-256 separately.
- The reverse does not hold: recovering an Ed25519 network secret does not reveal the BLS secret, because the derivation passes through a hash.
- BLS signatures are deterministic, so the network secret is only as secret as one BLS signature over a public string; any path that made a node publish its BLS signature over exactly that string would disclose its network key (whether such a path exists was not checked).
- The network identity cannot change without changing the BLS key or the seed file, and worker 0's identity is described as "advertised on-chain" and required to stay stable (`crates/config/src/keys.rs:561-565`).
  A move to post-quantum node identities is therefore tied to the BLS key's own migration and to a key type that the libp2p version in use does not offer (C.4).

## C.6 Statements the public page may make

| Statement | Supported? | Exact supported wording | Evidence |
| --- | --- | --- | --- |
| "Connections between nodes already use a hybrid post-quantum key exchange." | Yes, for nodes running the released v1.0.0 software. | "Connections between nodes use a hybrid key exchange that combines X25519 with ML-KEM-768." | C.3: offered first (read) and negotiated on both sides by endpoints built from the v1.0.0 crate versions (ran, 2026-12-03). Not observed on the live network. |
| "Node-to-node traffic recorded today cannot be decrypted later by a quantum computer." | Partly. "Cannot" is too strong. | "Node-to-node sessions are designed to resist later decryption by a quantum computer, provided ML-KEM-768 remains secure." | C.3 and C.1. It holds only for sessions where both ends negotiate the hybrid group (every v1.0.0 pair does; a classical-only peer does not), only while ML-KEM-768 holds, and only if session secrets are not written out through `SSLKEYLOGFILE`. |
| "Nodes authenticate each other with post-quantum signatures." | No. | None. The accurate form is internal: nodes authenticate with ECDSA P-256, Ed25519 and BLS12-381 signatures, which a large quantum computer would break. | C.1 and C.4. |
| "The links between nodes are quantum-safe." | No. | None. | Authentication is classical (C.4). |
| "A node's network keys are independent of its validator key." | No. | None. | Derived from the BLS key (C.5). |
| "Negotiation was confirmed on mainnet." | No. | None. | Confirmed on loopback with the same crate versions only (C.3). |

The single sentence I would allow on a public page (23 words):

> Connections between nodes use a hybrid key exchange (X25519 with ML-KEM-768) that guards recorded traffic against future quantum decryption; node authentication remains classical.

The second clause should not be dropped: without it the sentence reads as a claim that the links are post-quantum.

## C.7 Corrections to the planning notes

Against section 6 of the consensus inventory notes and the "Hybrid key exchange protects the transport" paragraph of the design review:
1. **Negotiation is now confirmed by a run.**
   Both notes say runtime negotiation was not confirmed.
   Two endpoints built from the v1.0.0 crate versions, configured as the node configures them, negotiated X25519MLKEM768 over QUIC on the loopback interface, and the repository's own harness re-run at the v1.0.0 pins gave the same result (ran, C.3).
   It has still not been observed between deployed nodes.
2. **The certificate is not short-lived.**
   The consensus notes call it "a short-lived ECDSA P-256 certificate" and the design review calls it "ephemeral".
   Its key is made once per TLS configuration at start-up and reused for the life of the process, and its validity runs from 1975 to 4096 because `libp2p-tls` keeps the `rcgen` default (read, `REG/rcgen-0.13.2/src/certificate.rs:92-96`, `REG/libp2p-tls-0.7.0/src/certificate.rs:88-121`).
   So a recovered certificate key would let its holder pass the transport check as that node indefinitely (inferred, C.1).
3. **The committed handshake evidence predates v1.0.0.**
   The design review suggests checking with `testing/quic-handshake`; its committed report and `DECISION.md` were measured with rustls 0.23.37 and aws-lc-rs 1.16.2, not the v1.0.0 versions rustls 0.23.46 and aws-lc-rs 1.18.1 (read, `testing/quic-handshake/DECISION.md:18-21`).
   Citing that report as evidence for v1.0.0 would be wrong; the re-run in C.3 is the evidence.
4. **ring is not merely "also present".**
   It verifies the certificate self-signature and the TLS handshake signatures in `libp2p-tls`, and keys quinn's tokens; aws-lc-rs does the key exchange, record encryption and certificate signing (read, C.2).
5. **The feature makes the hybrid group first, not present.**
   Without `prefer-post-quantum`, the aws-lc-rs provider still offers X25519MLKEM768, but last (read, `REG/rustls-0.23.46/src/crypto/aws_lc_rs/mod.rs:254-262`).
   With two v1.0.0 nodes the client's order decides the group (read, C.3), so it is the feature that makes the hybrid group the one negotiated.
6. **Authentication also rests on BLS, not only on P-256 and Ed25519.**
   The design review names "an ephemeral P-256 certificate bound to an Ed25519 identity" at `certificate.rs:57`.
   Line 57 is the signing-key line; the P-256 choice is at `certificate.rs:45`.
   The link from a PeerId to a validator is the node record, which carries a BLS12-381 signature (`crates/node-record/src/record.rs:271-284`), and the Ed25519 identity itself is derived from the BLS key (C.5).
7. **Line references.**
   The network-key derivation is at `crates/config/src/keys.rs:603-609`, not 601-608.
   The gossip authenticity setting is at `crates/network-libp2p/src/consensus.rs:771-775`.
   The publisher check sits in `verify_gossip` at `consensus.rs:2793-2818`; the cited 2803-2817 falls inside it.
8. **Tags.**
   The consensus notes tag "ed25519, P-256 and X25519 fallback" as vulnerable.
   Add the secp256r1 and secp384r1 fallbacks, the BLS12-381 node-record signature, and the ECDSA P-256 handshake signature.
   The fallbacks never apply between two v1.0.0 nodes; they apply only to a peer that does not offer the hybrid group (ran, C.3).
9. **A detail the notes miss.**
   Because `libp2p-quic` uses one TLS server name for every peer, one connection to a classical-only peer makes the node's next connection open with an X25519 share; between v1.0.0 nodes this costs one extra round trip but still ends in X25519MLKEM768 (ran, C.3).

The rest of section 6 matches the code: QUIC is the only transport, the cipher suites are as listed, the versions are as listed, and gossip is signed in strict mode (read).

## Not verified (Part C)

- That deployed mainnet nodes negotiate X25519MLKEM768: no live node was contacted, and the deployed binaries' build inputs were not checked against this lockfile.
- That the full `libp2p-quic` transport inside the node binary negotiates the same group: the run used quinn endpoints with the same TLS configuration and wrapping, and the transport's other settings (timeouts, Retry, queue bounds) were read, not run.
- Behaviour on platforms other than Linux x86_64 at the v1.0.0 versions; the committed macOS evidence is at older versions.
- The probe used rustc 1.97.1 and the harness Rust 1.94; the node's release toolchain was not checked.
- That the hybrid ClientHello takes two QUIC Initial packets on the wire: inferred from its size and the 1,200-byte minimum, not captured.
- That QUIC Initial packets give no secrecy: inferred from the key derivation in quinn; the QUIC specification was not opened.
- Whether any code path could make a node publish its BLS signature over the network seed string.
- Whether deployment scripts or service units unset `SSLKEYLOGFILE`.
- What on these links is private, message by message: the list in C.4 is inferred, not traced.
- The security and standard status of ML-KEM-768 itself: not assessed in this part.
