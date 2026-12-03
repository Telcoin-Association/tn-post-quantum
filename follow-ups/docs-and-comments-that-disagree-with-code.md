Internal. Not for publication.

# Documentation and code comments that disagree with the code, and unused code

Status: checklist; every entry below was confirmed on 3 December 2026 by opening both the statement and the code at tag v1.0.0 (commit `b70e685c`).

None of these is known to cause a fault.
Each is a place where a reader, an integrator or an auditor would be misled about what the code does.
Paths are relative to the repository root.
"Read" means both sides were opened; "inferred" marks a conclusion drawn from what was read.

## Documentation pages

| File and line | What it says | What the code does | Evidence |
|---|---|---|---|
| `docs/src/canonical-updates.md:23` | A `ConsensusHeader`'s `parent_hash` is a "Keccak-256 hash of the previous `ConsensusHeader`". | The header digest is BLAKE3; the type's own comment says "Consensus-layer digests are BLAKE3 ..., not Keccak-256". | read: `crates/types/src/primary/block.rs:17-18`, `:64-80`; `crates/types/src/crypto/mod.rs:266-267` |
| `docs/src/canonical-updates.md:98` | An `EpochRecord`'s `parent_hash` is a "Keccak-256 hash of the previous `EpochRecord`". | The record digest is computed with `DefaultHashFunction`, which is `blake3::Hasher`. | read: `crates/types/src/primary/epoch.rs:43-47`; `crates/types/src/crypto/mod.rs:266-267` |
| `docs/src/canonical-updates.md:27` | The header digest is `hash(parent_hash \|\| sub_dag.digest() \|\| number)`. | It also hashes a 32-byte zero "extra" field after the number. | read: `crates/types/src/primary/block.rs:72-78` |
| `docs/src/canonical-updates.md:24`, `:214` | The sub-DAG "contains ordered certificates". | `CommittedSubDag` holds headers, not certificates: "it stores Headers without certificates". | read: `crates/types/src/primary/output.rs:418-420`, `:448-451` |
| `docs/src/canonical-updates.md:197` | During sync, "every `ConsensusHeader` contains certificates with aggregated BLS signatures that can be verified against the known committee". | There are no certificates in a consensus header to verify; sync checks each fetched output's header digest against an already-verified hash. | read: `crates/types/src/primary/output.rs:448-451`; `crates/state-sync/src/consensus.rs:222-244` |
| `docs/src/canonical-updates.md:136` | "A valid certificate proves that at least 2/3 + 1 honest validators agreed". | The threshold counts signers, `(n * 2) / 3 + 1`; up to the fault bound of them may be dishonest (at n = 10: 7 signers, at least 4 honest). | read: `crates/types/src/primary/epoch.rs:109-111`; the honest count is inferred |
| `docs/src/canonical-updates.md:189` | One epoch record "per epoch (approximately one per day)". | Mainnet epochs are six hours, so about four records a day; a test pins the mainnet genesis registry's epoch duration to 21,600 s. | read: `crates/telcoin-network-cli/src/genesis/mod.rs:655-660`, `:728-745` |
| `docs/src/canonical-updates.md:152-154` | Consensus "has no dependency on EVM" and "does not parse, validate, or interpret transaction contents". | The batch validator decodes every transaction, checks its type and gas, and recovers its signer; the committee is read from an EVM contract. | read: `crates/batch-validator/src/validator.rs:108-166`; `crates/tn-reth/src/env/epoch.rs:282-290` |
| `docs/src/evm-compatibility.md:7-11` | "TN supports all standard transaction types", then lists legacy, EIP-2930 and EIP-1559. | Those three are the only types allowed; EIP-4844 and EIP-7702 transactions are refused. | read: `crates/types/src/lib.rs:80-88`; `crates/tn-reth/src/txn_pool.rs:326-338` |
| `docs/src/evm-compatibility.md:13` | "All Ethereum hardfork rules through Prague/Pectra are active." | EIP-7702, a Prague transaction type, is refused at the pool and in batches. Whether every other Prague EVM rule is active was not checked here. | read: `crates/tn-reth/src/txn_pool.rs:326-338`; `crates/batch-validator/src/validator.rs:308-328` |
| `docs/src/evm-compatibility.md:111` | "While the EIP-4844 transaction type is recognized, blob gas pricing is effectively disabled." | Blob transactions are not processed with pricing disabled; the pool refuses them at admission and the batch validator rejects any batch carrying one. | read: `crates/tn-reth/src/txn_pool.rs:326-338`; `crates/batch-validator/src/validator.rs:308-328` |
| `docs/src/architecture/native-token.md:33-57` | TEL would be bridged through Axelar's Interchain Token mechanism as wrapped wTEL, unwrapped via WETH9. | Genesis deploys a WETH9-style `WTEL` at `0x…37e1` and funds two accounts described as the LayerZero bridge's; the contracts' security notes say bridging "is being migrated to LayerZero". | read: `tn-contracts/src/WTEL.sol:6-15`; `chain-configs/mainnet/genesis.yaml:52-55`; `chain-configs/mainnet/accounts.yaml:6-11`; `tn-contracts/SECURITY.md:20` |

## Code comments

| File and line | What it says | What the code does | Evidence |
|---|---|---|---|
| `crates/types/src/crypto/mod.rs:1-8` | Module doc: "Type aliases selecting the signature algorithm", and "change type aliases to update codebase with new crypto". | There is no signature-algorithm alias; the module re-exports the concrete BLS types, and `Signer` and `BlsSigner` return `BlsSignature` directly. | read: `crates/types/src/crypto/mod.rs:18-22`, `:252-256`, `:271-288` |
| `crates/types/src/crypto/bls_signature.rs:154-155` | The proof-of-possession message is `EIP2537([BlsPublicKey]) \|\| [Address]`, "uncompressed with G2 point coordinates padded to 64-byte EVM words". | The message is the intent prefix, the 96-byte compressed key and the 20-byte address. | read: `crates/types/src/crypto/bls_signature.rs:159-165`, `:196-214` |
| `crates/types/src/crypto/network.rs:109-111` | The network-key proof of possession "is used to verify network signatures for newly discovered peers". | Neither the generating nor the verifying function is called anywhere in the repository (see "Unused code"). | read: `crates/types/src/crypto/network.rs:109-141`; ran: `git grep -n proof_of_possession_network` |
| `crates/types/src/primary/output.rs:418` | The `headers` field of `CommittedSubDagInner` is "The sequence of committed certificates." | The field is `Vec<Header>`; the type's own later comment says it stores headers without certificates. | read: `crates/types/src/primary/output.rs:418-420`, `:448-451` |
| `crates/tn-reth/src/evm/block.rs:2136` | "use keccak256(bls_sig) if closing epoch or Bytes::default" for `extra_data`. | `extra_data` is `ctx.close_epoch`, which on mainnet is the epoch seed chain value; keccak of the aggregate signature applies only to pre-fork testnet epochs. | read: `crates/tn-reth/src/evm/block.rs:2136-2137`; `crates/tn-reth/src/payload.rs:91-99`; `crates/types/src/forks.rs:283-293` |
| `crates/tn-reth/src/payload.rs:44-46` | `batch_index` is "Used as executed block header's `difficulty`." | `difficulty` is `batch_index << 16 \| worker_id`; the nearby comment at `block.rs:2134` ("worker id and batch index") is accurate. | read: `crates/tn-reth/src/evm/config.rs:252`; `crates/tn-reth/src/evm/block.rs:2134` |
| `crates/types/src/forks.rs:88-90` | The registry migration "does not re-key legacy entries" of the BLS reverse index. | The contract's `migrateValidatorSets` deletes each keccak-keyed entry and re-keys it by `_blsKeyId`. | read: `tn-contracts/src/consensus/ConsensusRegistry.sol:321-333` (source at the pinned submodule commit; that the deployed artifact was built from this exact source was not checked) |
| `crates/tn-reth/src/env/genesis.rs:43-44` | The registry's "deployed code (~28.8 KB)". | The artifact's runtime code is 35,248 bytes. | read: `tn-contracts/artifacts/ConsensusRegistry.json`; ran: byte length of `deployedBytecode.object` |

## Unused code

| File and line | What it is | What uses it | Evidence |
|---|---|---|---|
| `crates/types/src/crypto/mod.rs:212-242` | `HashFunction`, a trait meant to abstract the hash function. | No type implements it; hashing goes through the `DefaultHashFunction` alias for `blake3::Hasher` and BLAKE3's own methods. | read: `crates/types/src/crypto/mod.rs:212-242`, `:266-267`; ran: `git grep -n "HashFunction\b"`, which finds only the definition apart from `DefaultHashFunction` |
| `crates/types/src/crypto/network.rs:109-141` | `generate_proof_of_possession_network` and `verify_proof_of_possession_network`, a proof that a node holds its network key. | Nothing calls either function. | ran: `git grep -n proof_of_possession_network` over the whole repository, which finds only the two definitions |

## Related, kept elsewhere

- The ordering comment at `crates/consensus/primary/src/consensus/utils.rs:121-123` says no proposer can evaluate the seed while building its header; the disagreement there is an inference, not something both sides show directly, so it is in `seed-influence-by-header-choice.md` rather than this table.
- Outside this repository, the deployment scripts' notice at `tn-node-deployment/lib/common.sh:24`, at tag `scripts-v2.2.0`, still says "Mainnet has not launched" (read).
- Considered and left out: the summary table in `docs/src/evm-compatibility.md:204-217` omits EIP-7702 and P256VERIFY but says nothing false about this network; and `testing/quic-handshake/DECISION.md:17-24` reports older library versions but dates its measurement and says later trees resolve newer versions.

## Scope

Collected during the post-quantum review of 3 December 2026 at v1.0.0; not addressed by that review.
The review's lists are in `research/crypto-inventory.md` sections A8, A9 and B9, `research/hybrid-feasibility.md` (the list at the end of Part B, after "Not verified (Part B)"), and `research/accounts-and-dependencies.md` ("Where the project's own document disagrees with the code").
