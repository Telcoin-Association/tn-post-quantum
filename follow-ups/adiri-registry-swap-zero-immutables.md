Internal. Not for publication.

# The testnet's registry code swap installed code whose EIP-712 immutables are zero

Status: confirmed in the repository at v1.0.0 (read and ran read-only checks); the live testnet was not queried.

## Summary

At epoch 407 the testnet (adiri) replaced the `ConsensusRegistry` runtime code in place with the build artifact's compile-time bytecode.
That bytecode has its five EIP-712 immutables, which a constructor would normally fill in, set to zero, so the registry builds its signing domain from zero name and version hashes.
The likely effect on the testnet is that `delegateStake` rejects delegation signatures made in the standard EIP-712 way; it does not appear to accept anything it should refuse.
Mainnet genesis does not have this defect, but any future code swap that reuses the same mechanism would bring it to mainnet.

## Evidence

All `TN` paths are at tag v1.0.0 (commit `b70e685c`), read on 3 December 2026.
"Immutable" here means a Solidity value fixed by the constructor and stored inside the runtime code rather than in storage.

| Where | What it shows | How we know |
|---|---|---|
| `crates/types/src/forks.rs:180` | `CONSENSUS_REGISTRY_FORK_EPOCH` is 407. | read |
| `crates/types/src/forks.rs:1265-1269` | Re-read on 2026-09-22: "the registry carries the post-fork code (the epoch-407 fork ran)". | read |
| `crates/tn-reth/src/evm/block.rs:776-804` | The swap's code is the embedded artifact's `deployedBytecode.object`, decoded as is; nothing patches it. | read |
| `crates/tn-reth/src/evm/block.rs:884-929` | The swap refuses unless the live code hash equals the pinned pre-fork hash, then commits the new code with storage untouched. | read |
| `crates/types/src/forks.rs:25-37`, `:2399-2414` | `CONSENSUS_REGISTRY_POST_FORK_CODE_HASH` is `0xbd1ade…`, and a test pins it to the embedded artifact so replays install identical bytes. | read |
| `tn-contracts/artifacts/ConsensusRegistry.json` | `deployedBytecode.immutableReferences` lists five 32-byte sites (offsets 17775, 17808, 17843, 17923, 17961); all five are zero in the artifact; the runtime code's keccak-256 is `0xbd1ade0e…cd8ce`, equal to the post-fork pin. | ran (`follow-ups/scripts/keccak.py`, a local pure-Python keccak checked against the empty-string test vector) |
| `tn-contracts/lib/solady/src/utils/EIP712.sol:39-43` | The five immutables: `_cachedThis`, `_cachedChainId`, `_cachedNameHash`, `_cachedVersionHash`, `_cachedDomainSeparator`. | read |
| `tn-contracts/lib/solady/src/utils/EIP712.sol:139-146`, `:268-288`, `:292-299` | `_hashTypedData` uses the cached separator unless the cached chain id or address differ from the live ones; with zero immutables they always differ, so it rebuilds the separator from `_cachedNameHash` and `_cachedVersionHash`, both zero, plus the live chain id and address. | read |
| `tn-contracts/src/consensus/StakeManager.sol:334-336` | The intended domain is name "Telcoin StakeManager", version "1"; `_domainNameAndVersionMayChange` is not overridden, so the cached hashes are used. | read (the override search covered `src/consensus/`) |
| `tn-contracts/lib/solady/src/utils/EIP712.sol:241-261` | `eip712Domain()` reports the name and version from `_domainNameAndVersion()`, not the zero hashes the contract actually signs over. | read |
| `tn-contracts/src/consensus/ConsensusRegistry.sol:608-650` | For any caller other than the owner, `delegateStake` checks the validator's signature over `_hashTypedData(structHash)` and reverts with `NotValidator` if it fails. | read |
| `tn-contracts/src/consensus/ConsensusRegistry.sol:550-575` | `delegationDigest` returns the digest computed the same way, so it reflects the zero-hash domain. | read |
| `crates/tn-reth/src/env/genesis.rs:13-20`, `:513-519` | Mainnet genesis splices the code the constructor installed, not the artifact, because the artifact splice once "shipped `ConsensusRegistry` with its five Solady EIP712 immutables zero" (issue #1278). | read |
| `crates/config/src/node.rs:744-829` | A test fails if any immutable site in the mainnet genesis registry code is all zero. | read |
| `chain-configs/mainnet/genesis.yaml` (registry account code) | The five sites hold non-zero values, including keccak("Telcoin StakeManager") `0x272255a0…` and chain id `0x2db` (731). | ran (read-only Python over the file) |
| `chain-configs/testnet/genesis.yaml` (registry account code) | The testnet's pre-swap registry code hashes to the pre-fork pin `0x5318ebc5…`, and contains neither keccak("Telcoin StakeManager") nor keccak("1"). | ran (`follow-ups/scripts/registry_code_check.py`) |

## Hypothesis

**What it breaks on the testnet (inferred).**
Since epoch 407 the testnet registry signs over a domain separator built from zero name and version hashes.
A validator that signs a delegation with a standard EIP-712 tool, using the domain the contract advertises through `eip712Domain()`, produces a signature over a different digest, and `delegateStake` reverts with `NotValidator`.
A signature over the raw digest returned by `delegationDigest` would still pass, because both use the same computation.
The owner's own `delegateStake` calls skip the signature check and are unaffected.
The separator still includes the live chain id and the registry address, so signatures stay bound to this chain and this contract; the zero hashes do not appear to make any signature valid that should not be (inferred).
This matches the research's statement that the testnet "most probably" carries the defect; it was not checked against the live testnet.

**Whether the swap introduced it.**
The testnet's pre-swap registry code contains neither expected hash, which suggests its immutables were zero too, from testnet genesis, so the swap may have carried the defect forward rather than introduced it.
That is not shown: the pre-swap code's immutable offsets are not recorded in the repository, and its domain name may have differed.

**Why it must not be repeated (inferred).**
Mainnet's registry is correct today because genesis spliced constructor-patched code.
A future mainnet code swap that installed `deployedBytecode.object` as the testnet's did would replace correct code with zero-immutable code and break standard EIP-712 delegation on mainnet.
Because the swap mechanism pins the exact bytes it installs for replay (`forks.rs:25-37`), such a mistake, once executed on chain, would have to be kept for ever in replays and corrected only by a further swap.
The testnet swap code is compiled only into testnet builds (`block.rs:783`, `:863-864`, both `#[cfg(feature = "adiri")]`), so a mainnet swap would be new code, which is the place to get this right.

It would be harmless on the testnet if nobody relies on non-owner delegation there, or if every integrator signs the digest returned by `delegationDigest`.

## How to investigate

1. Query the live testnet registry: call `eip712Domain()` and `delegationDigest(...)` for a known validator, and compare the digest with one computed off-chain from name "Telcoin StakeManager", version "1", the testnet chain id and the registry address.
   A mismatch confirms the defect on the live chain.
2. Fetch the live registry runtime code and read the five sites at the offsets in the artifact's `immutableReferences`.
3. For the testnet, decide whether to fix it (a further swap with patched immutables, behind the same kind of pinned gate) or document that delegated staking there needs the `delegationDigest` route.
4. For any future mainnet swap, require the swapped code to be the artifact with each `immutableReferences` site patched to the value the mainnet constructor would have set (cached address, chain id 731, name hash, version hash, separator), plus a test that `delegationDigest` equals an independently computed EIP-712 digest after the swap.
   The research lists this among the tests needed before a mainnet swap.

## Files to start from

- `crates/tn-reth/src/evm/block.rs` (lines 20-70, 776-940)
- `crates/types/src/forks.rs` (lines 1-180, 1260-1272, 2395-2420)
- `crates/tn-reth/src/env/genesis.rs` (lines 1-50, 495-540)
- `crates/config/src/node.rs` (lines 744-830)
- `tn-contracts/lib/solady/src/utils/EIP712.sol`, `tn-contracts/src/consensus/StakeManager.sol`, `tn-contracts/src/consensus/ConsensusRegistry.sol` (lines 545-650)
- `tn-contracts/artifacts/ConsensusRegistry.json` (`deployedBytecode.immutableReferences`)

## Reproduction

A query against the testnet, as in step 1 above, would show the behaviour directly.
Without network access, a unit test can install the artifact's runtime code at the registry address in a test EVM, call `delegationDigest`, and compare it with the standard EIP-712 digest; the two should differ.
The same test against the mainnet genesis code should show them equal.

## Scope

Noticed during the post-quantum review of 3 December 2026 at v1.0.0; not tested against the live testnet, and not addressed by that review.
The review's reasoning is in `research/hybrid-feasibility.md`, Part B, section B.4 ("Storage layout and code-swap safety", paragraphs "Immutables" and "What the testnet's swap did").
