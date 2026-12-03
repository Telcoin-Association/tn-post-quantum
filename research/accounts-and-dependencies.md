**Internal.** Research input for the post-quantum report; candid about weaknesses; not for publication as written.

# Accounts and dependencies: where account signatures stand, and how they can move

This file answers one question for Telcoin Network mainnet at release v1.0.0.
User accounts are controlled by secp256k1 ECDSA keys, as on Ethereum.
What are the realistic ways to give those accounts post-quantum signatures on this particular EVM, in what order, at what cost, and how does each relate to what Ethereum is standardising?

The Association's stated position is to follow Ethereum's standards for accounts rather than invent its own.
Parts A and B show what following means in practice, and what can be done before those standards are final without diverging from them.
Part C (privileged keys and external dependencies: the governance multisig, the bridge, release signing) is a separate section appended to this file.

## Scope and evidence

- Code: telcoin-network at tag `v1.0.0`, commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`, with the contracts submodule at `8ee062a`.
  Paths are relative to the repository root and were read on 2026-12-03.
- Pinned third-party crates are cited by crate name, version and file, for example `revm-precompile 32.1.0 src/lib.rs:201`.
  The versions come from the repository's `Cargo.lock`; the files are the published crate sources in the local cargo registry.
- External facts carry a URL, the page's own date where it shows one, and the date opened (2026-12-03).
- Each statement says how it is known: **read** (the lines were opened), **ran** (executed and output seen), **source** (a web page opened), **inferred** (reasoning from those), or **not verified**.

Terms used throughout:

- An **externally owned account (EOA)** is an ordinary account whose only control is one secp256k1 private key.
  Its address is the last 20 bytes of the keccak256 hash of the public key, so the public key itself appears on chain only once the account signs a transaction.
- A **smart account** (or contract account) is an account whose rules for authorising a transfer are code, so it can check any signature scheme its code implements.
- A **precompile** is a function built into the node at a fixed address, which contracts call like a contract but which runs as native code at a fixed gas price.
- **ERC-4337** is Ethereum's application-layer account abstraction.
  A user signs a "user operation"; a **bundler** collects user operations and submits them in an ordinary transaction to a shared **EntryPoint** contract, which asks each smart account to validate its own operation and then executes it.
- A **post-quantum (PQ) signature** scheme is one believed to resist a large quantum computer.
  The ones that matter here are ML-DSA (FIPS 204, lattice-based), Falcon (lattice-based, to be standardised by NIST as FN-DSA in FIPS 206) and SLH-DSA (FIPS 205, hash-based).
  Whether FIPS 206 has been published was **not verified** today; the pages found describe it as a draft expected "in late 2026 early 2027" (IETF draft `draft-ietf-lamps-fn-dsa-certificates`, May 2026, search result only).

## Part A. Where accounts stand at v1.0.0

### Summary

Mainnet runs Ethereum's Prague rule set with nothing after it.
Only three transaction types are accepted (legacy, EIP-2930, EIP-1559), and every one is authorised by a secp256k1 ECDSA signature that the pool, the batch validator and the execution engine each recover.
EIP-7702 and blob transactions are refused at four separate points.
The precompile set is Prague's plus two Telcoin additions.
Every signature-related precompile on the chain is elliptic-curve or pairing-based, and so breakable by a large quantum computer; the only hash precompiles are SHA-256, RIPEMD-160 and BLAKE2f.
Genesis already contains the ERC-4337 EntryPoints v0.6, v0.7 and v0.8, the Safe 4337 module, Safe's WebAuthn passkey signer and two Solidity P-256 verifiers, so smart accounts with non-ECDSA validation can be deployed today.
One transaction may use up to 30,000,000 gas, because the block and batch limit is 30,000,000 and no per-transaction cap applies before Ethereum's Osaka rules.

### Table A1. The facts, each with its source

| # | Item | State at v1.0.0 | Where | How known |
|---|---|---|---|---|
| A1 | Chain id and block gas limit | Chain id 731; genesis gas limit `0x1c9c380` (30,000,000) | `chain-configs/mainnet/genesis.yaml:3`, `:23`; `crates/types/src/genesis.rs:91` | read |
| A2 | EVM rule set active | Shanghai, Cancun and Prague all from time 0, and nothing later | `chain-configs/mainnet/genesis.yaml:15-17`; `crates/types/src/genesis.rs:83-85` | read |
| A3 | How the rule set is chosen | By block timestamp from the chain spec, through reth's `revm_spec_by_timestamp_and_block_number` | `crates/tn-reth/src/evm/config.rs:130`, `:170-179` | read |
| A4 | Not active: Osaka | `osaka_time = None`, so Osaka's additions are absent: the P256VERIFY precompile at `0x100` (EIP-7951), the per-transaction gas cap of 16,777,216 (EIP-7825) and the Osaka modexp repricing | `crates/types/src/genesis.rs:86`; `revm-precompile 32.1.0 src/lib.rs:210-218`; `revm-context 13.0.0 src/cfg.rs:378-383`; `revm-primitives 22.1.0 src/eip7825.rs:12` | read |
| A5 | Accepted transaction types | Legacy, EIP-2930 and EIP-1559 only, by one shared predicate described as "deliberately fork-blind" | `crates/types/src/lib.rs:80-88` | read |
| A6 | Refused: EIP-4844 (blob) and EIP-7702 (set-code), point 1 of 4 | Transaction pool refuses both at admission (`.no_eip4844()`, `.no_eip7702()`) | `crates/tn-reth/src/txn_pool.rs:326-338` | read |
| A7 | Refused, point 2 of 4 | Batch builder skips any type outside the allowlist and marks it invalid | `crates/batch-builder/src/batch.rs:173-186` | read |
| A8 | Refused, point 3 of 4 | Batch validator rejects a whole batch carrying one (`InvalidTx4844`, `UnsupportedTxType`) | `crates/batch-validator/src/validator.rs:145-146`, `:308-328` | read |
| A9 | Refused, point 4 of 4 | RPC forwarding returns `TxTypeNotSupported` | `crates/tn-reth/src/rpc_tx_forward.rs:222-226` | read |
| A10 | Reason the code gives for refusing EIP-7702 | Only that the network does not execute the type: "TN never mines either type", so an admitted one "can never be executed". The denial-of-service reason in the same comment concerns blob sidecars only. No security or design reason for refusing 7702 is recorded. | `crates/tn-reth/src/txn_pool.rs:326-336`; `crates/batch-builder/src/batch.rs:173-175` | read |
| A11 | Transaction signature scheme | secp256k1 ECDSA only: transactions are reth's standard `TransactionSigned` | `crates/types/src/lib.rs:89-91` | read |
| A12 | Where the ECDSA signer is recovered | Pool admission (`recover_signer`), batch validation before a vote (`verify_signatures`), and execution (`recover_signers`) | `crates/tn-reth/src/txn_pool.rs:1192`; `crates/batch-validator/src/validator.rs:351-373`; `crates/engine/src/payload_builder.rs:287` | read |
| A13 | How precompiles are assembled | The stock set for the active spec (`PrecompileSpecId::from_spec_id`), then the two Telcoin precompiles added on top, identically for every EVM the node builds | `crates/tn-reth/src/evm/factory.rs:63-69`, `:88-94` | read |
| A14 | Precompiles: elliptic-curve or pairing-based (quantum-vulnerable) | `0x01` ecrecover (secp256k1); `0x06`-`0x08` alt_bn128 add, mul, pairing; `0x0a` KZG point evaluation (BLS12-381 pairing); `0x0b`-`0x11` BLS12-381 operations (EIP-2537); `0xb151` Telcoin `blsVerify` (BLS12-381 signature check via `blst`) | `revm-precompile 32.1.0 src/lib.rs:117-207`, `src/bls12_381_const.rs:7-19`, `src/kzg_point_evaluation.rs:18`; `crates/tn-reth/src/evm/bls_precompile/mod.rs:47-64` | read |
| A15 | Precompiles: hash-based | `0x02` SHA-256, `0x03` RIPEMD-160, `0x09` BLAKE2f | `revm-precompile 32.1.0 src/hash.rs:10-15`, `src/blake2.rs:11` | read |
| A16 | Precompiles: neither | `0x04` identity (copy); `0x05` modexp (big-integer arithmetic, not a signature scheme); `0x7e1` Telcoin TEL issuance (no cryptography) | `revm-precompile 32.1.0 src/identity.rs:9`, `src/modexp.rs:15-25`; `crates/tn-reth/src/evm/tel_precompile/mod.rs:101-102` | read |
| A17 | Telcoin precompile gating | Neither Telcoin precompile is gated by fork: both are registered on every EVM from genesis. Both addresses hold one `0xfe` byte of code in genesis. | `crates/tn-reth/src/evm/factory.rs:67-68`; `crates/tn-reth/src/evm/bls_precompile/mod.rs:130-147`; `chain-configs/mainnet/genesis.yaml:46-58` | read |
| A18 | Telcoin `blsVerify` price | 150,000 gas plus 12 gas per 32-byte word of arguments | `crates/tn-reth/src/evm/bls_precompile/mod.rs:80`, `:101`, `:123-128` | read |
| A19 | ERC-4337 EntryPoints in genesis | v0.6 at `0x5FF1…2789`, v0.7 at `0x0000…a032`, v0.8 at `0x4337…f108`, each with its sender-creator helper. No later EntryPoint is in genesis. | `tn-contracts/deployments/deployments-mainnet.json:45-49`; `tn-contracts/deployments/genesis/precompile-config.yaml:204-231`; `chain-configs/mainnet/genesis.yaml:782`, `:423`, `:743` | read |
| A20 | Safe account-abstraction pieces in genesis | Safe 4337 module v0.3.0 and Safe module setup v0.3.0; Safe singletons v1.3.0, v1.4.1 (the unlabelled `0x4167…461a`, whose bytecode carries the string "1.4.1") and v1.5.0 | `tn-contracts/deployments/genesis/precompile-config.yaml:2-5`, `:81-195`, `:236-243`; `chain-configs/mainnet/genesis.yaml:798` | read |
| A21 | Passkey (P-256) contracts in genesis | Safe WebAuthn signer factory, singleton and shared signer; Daimo P-256 verifier; FCL P-256 verifier. All are Solidity elliptic-curve verifiers, so quantum-vulnerable. | `tn-contracts/deployments/genesis/precompile-config.yaml:61-80`; `chain-configs/mainnet/genesis.yaml:755`, `:863`, `:880` | read |
| A22 | Other genesis contracts that matter for accounts | Permit2 (`0x0000…8BA3`); deterministic deployers CreateX, the Arachnid CREATE2 proxy and the Safe singleton factory, which let a verifier be deployed at the same address as on other chains | `tn-contracts/deployments/genesis/precompile-config.yaml:46`, `:197`, `:232`, `:668`; `chain-configs/mainnet/genesis.yaml:419` | read |
| A23 | Mainnet genesis carries the whole precompile configuration | A test asserts every account in `precompile-config.yaml` is in mainnet genesis with identical code and storage | `crates/config/src/node.rs:1136-1180`; `crates/config/src/genesis.rs:38` | read |
| A24 | Gas ceiling for one transaction | 30,000,000: the batch and execution block limit is fixed at 30,000,000, and the batch builder evicts any transaction whose gas limit exceeds it. No per-transaction cap applies under Prague (revm's cap is `u64::MAX` before Osaka), and reth's pool cap `max_tx_gas_limit` defaults to none. | `crates/types/src/worker/sealed_batch.rs:236-240`; `crates/engine/src/payload_builder.rs:338`; `crates/batch-builder/src/batch.rs:166-171`; `revm-context 13.0.0 src/cfg.rs:378-383`; `vendor/reth/crates/node/core/src/args/txpool.rs:273` | read |
| A25 | Size ceiling for one transaction | 131,072 bytes by reth's pool default (`DEFAULT_MAX_TX_INPUT_BYTES`, 4 × 32 KiB), which an operator may raise as far as the 1,000,000-byte batch limit | `vendor/reth/crates/transaction-pool/src/validate/constants.rs:5`, `:12`; `crates/tn-reth/src/txn_pool.rs:298-307`; `crates/types/src/worker/sealed_batch.rs:251-253` | read |
| A26 | Telcoin gas-limit penalty | A transaction whose gas limit exceeds 210,000 and which uses less than 10% of it is charged a quadratic penalty on the unused gas. It does not touch a well-estimated transaction. | `crates/tn-reth/src/evm/utils.rs:13-23`, `:53-81`; `crates/tn-reth/src/evm/handler.rs:126` | read |
| A27 | How an upgrade is scheduled | Telcoin forks are compile-time epoch constants in one module. Mainnet builds treat every existing fork as active from genesis, and nothing is scheduled. A binary with a different constant has "no other in-protocol detection". Execution-layer (Ethereum) forks are separate: they are timestamps in the chain spec (A3). | `crates/types/src/forks.rs:205-207`, `:244-248`, `:283-293` | read |
| A28 | Pinned execution stack | reth 1.11.3 (vendored source), revm 34.0.0, revm-precompile 32.1.0, revm-primitives 22.1.0, alloy-evm 0.27.3, alloy-consensus 1.8.3 | `vendor/reth/Cargo.toml:2`; `Cargo.toml:193-197`; `Cargo.lock:147-148`, `:318-319`, `:8195-8196`, `:8355-8356`, `:8379-8380` | read |
| A29 | Osaka support already in the pinned stack | The pinned revm already implements Osaka and knows an `AMSTERDAM` spec; switching Osaka on is a chain-spec timestamp, not a dependency upgrade | `revm-precompile 32.1.0 src/lib.rs:433-445`; `revm-context 13.0.0 src/cfg.rs:378-383` | read; whether reth 1.11.3 handles every Osaka change correctly for this chain is not verified |

### Where the project's own document disagrees with the code

`docs/src/evm-compatibility.md` is the page integrators read.
It is wrong or incomplete in four places that matter for accounts.

- Line 7 says the network "supports all standard transaction types", then lists only three.
  EIP-4844 and EIP-7702 are standard on Ethereum and both are refused (A6 to A9, **read**).
- Line 13 says "All Ethereum hardfork rules through Prague/Pectra are active."
  The Prague EVM rules are active, but EIP-7702, the main account change in that fork, cannot be used because its transaction type is refused (**read**).
- Line 111 says the EIP-4844 type "is recognized".
  The pool refuses it at admission (A6, **read**).
- Lines 206-217, the summary table, list Ethereum's transaction types without EIP-7702 and do not say that P256VERIFY (EIP-7951, in Ethereum's Osaka fork) is absent here (**read**).

### What Part A means for post-quantum accounts

- A plain EOA has exactly one control: its secp256k1 key.
  There is no protocol route to attach any other rule to an EOA, because EIP-7702 is refused (**inferred** from A5 to A11).
- Every transaction that enters a block, including an ERC-4337 bundler's, is ECDSA-signed (**read**: A11, A12).
- Smart accounts can already run any verifier written in Solidity, within 30,000,000 gas and about 128 KiB per transaction (**inferred** from A19 to A25).
- There is no post-quantum or general hash-based signature precompile.
  A Solidity post-quantum verifier must build on the EVM's own `KECCAK256` opcode and the SHA-256 precompile (**inferred** from A14 to A16).
- Adding a precompile, or enabling an Ethereum fork, requires a coordinated release of the node, because Telcoin forks and Ethereum fork times are both set in the node's code (**inferred** from A2, A3, A27).

## Part B. Paths, in the order they could be taken

### What an account loses, and when

A large quantum computer running Shor's algorithm could compute a secp256k1 private key from its public key.
For an EOA that means anyone who sees the public key could sign as the owner and move everything the account holds (**inferred**).
The public key is not stored on chain, but anyone can recover it from any signature the key has made.
The network itself recovers it from every transaction at pool admission, batch validation and execution (A12, **read**).
An EOA that has never signed anything is protected only by the keccak256 hash in its address, which a quantum computer is not expected to invert (**inferred**).
An EOA that has sent one transaction, or published one signed message (a token `permit`, an EIP-712 order, a 7702 authorisation), is exposed (**inferred**).

Every path below is judged against that model: what it needs on this network, what it protects, what it leaves exposed, what it costs, how mature it is, and how it relates to Ethereum's standards.

### Sources for Part B

Opened on 2026-12-03.
"Changed" is the date of the last commit to the specification file in the `ethereum/EIPs` or `ethereum/ERCs` repository, read through the GitHub API the same day.

| Ref | Document | Status on 2026-12-03 | Created | Changed |
|---|---|---|---|---|
| S1 | ERC-4337, Account Abstraction Using Alt Mempool, https://eips.ethereum.org/EIPS/eip-4337 | Final | 2021-09-29 | 2026-06-02 |
| S2 | ERC-7562, Account Abstraction Validation Scope Rules, https://eips.ethereum.org/EIPS/eip-7562 | Review | 2023-09-01 | 2026-10-23 |
| S3 | EIP-7702, Set Code for EOAs, https://eips.ethereum.org/EIPS/eip-7702 | Final | 2024-05-07 | 2025-10-07 |
| S4 | EIP-7701, Native Account Abstraction, https://eips.ethereum.org/EIPS/eip-7701 | Withdrawn, "Superseded by EIP-8141" | 2024-05-01 | 2026-06-02 |
| S5 | EIP-7932, Secondary Signature Algorithms, https://eips.ethereum.org/EIPS/eip-7932 | Draft | 2025-04-12 | 2026-06-03 |
| S6 | EIP-7951, Precompile for secp256r1 Curve Support, https://eips.ethereum.org/EIPS/eip-7951 | Final | 2025-05-27 | 2026-01-21 |
| S7 | EIP-8051, Precompile for ML-DSA signature verification, https://eips.ethereum.org/EIPS/eip-8051 | Draft | 2025-10-15 | 2026-02-06 |
| S8 | EIP-8052, Precompile for Falcon support, https://eips.ethereum.org/EIPS/eip-8052 | Draft | 2025-10-17 | 2026-02-17 |
| S9 | EIP-8355, Precompiles for ML-DSA Verification, https://eips.ethereum.org/EIPS/eip-8355 | Draft | 2026-07-30 | 2026-09-01 |
| S10 | EIP-8141, Frame Transaction, https://eips.ethereum.org/EIPS/eip-8141 | Draft | 2026-01-29 | 2026-11-01 |
| S11 | EIP-7851, Code-Controlled EOA Delegation (key deactivation), https://eips.ethereum.org/EIPS/eip-7851 | Draft | 2024-12-27 | 2026-11-05 |
| S12 | EIP-8151, Account Code Restricted ecRecover, https://eips.ethereum.org/EIPS/eip-8151 | Draft | 2026-02-09 | 2026-11-16 |
| S13 | EIP-7607, Hardfork Meta: Fusaka, https://eips.ethereum.org/EIPS/eip-7607 | Final; mainnet activation 2025-12-03 21:49:11 UTC | | 2026-02-04 |
| S14 | EIP-7773, Hardfork Meta: Glamsterdam, https://eips.ethereum.org/EIPS/eip-7773 | Last Call, deadline 2026-12-31; Sepolia 2026-10-06; mainnet date blank | 2024-09-26 | 2026-11-30 |
| S15 | EIP-8081, Hardfork Meta: Hegotá, https://eips.ethereum.org/EIPS/eip-8081 | Draft; activation TBD | 2025-11-11 | 2026-10-20 |
| S16 | ethereum.org, Hegotá roadmap page, https://ethereum.org/en/roadmap/hegota/ | Page last updated 2026-10-16; mainnet "expected" Q2 2027, "Date not yet confirmed" | | |
| S17 | ZKNox ETHFALCON README, https://raw.githubusercontent.com/ZKNoxHQ/ETHFALCON/main/README.md | Undated; refers to "the 2026-11-16 audit fixes" | | |
| S18 | ZKNox ETHDILITHIUM README, https://raw.githubusercontent.com/ZKNoxHQ/ETHDILITHIUM/main/README.md | Undated | | |
| S19 | Fireblocks, ML-DSA-44 EVM verifier blog post, https://www.fireblocks.com/blog/post-quantum-signatures-ethereum-cheaper-gas | Published 2026-09-02; code at https://github.com/fireblocks-labs/evm-ml-dsa-verifier | | |
| S20 | "SPHINCS-: Efficient Stateless Post-Quantum Signature Verification on the EVM", https://ethresear.ch/t/sphincs-minus-efficient-stateless-post-quantum-signature-verification-on-the-evm/25165 | Forum post, 2026-06-12; code at `nconsigny/SPHINCS-` on GitHub | | |
| S21 | "How to hard-fork to save most users' funds in a quantum emergency", https://ethresear.ch/t/how-to-hard-fork-to-save-most-users-funds-in-a-quantum-emergency/18901 | Forum post, 2024-03-09 | | |

### Path 1. A post-quantum smart account through the ERC-4337 EntryPoints already in genesis

**What it is.**
A user deploys a smart account whose `validateUserOp` function checks a post-quantum signature with a verifier written in Solidity.
The user signs user operations with the post-quantum key; a bundler wraps them in an ordinary transaction to an EntryPoint, which calls the account to validate each one and then executes it.
ERC-4337 leaves the signature format to the account: "the `signature` field usage is not defined by the protocol" (S1, **source**).

**What it needs on this network.**
Nothing at protocol level.
EntryPoints v0.6, v0.7 and v0.8 are in genesis as Ethereum's canonical bytecode, pinned by code-hash tests (A19; `tn-contracts/test/genesis/GenesisEntryPointV08Parity.t.sol:37-38`, **read**).
Deterministic deployers are in genesis too, so a verifier and an account factory can be deployed at the same addresses they have on other chains (A22, **read**).
What is needed is off chain: a bundler serving chain 731, and wallet software that can hold the post-quantum key and sign user operations.
Whether any bundler serves chain 731 today is **not verified**.

**Cost against this network's limits.**
The table gives each verifier's gas as its authors measured it.
None of these figures was re-run for this report.

| Verifier (source) | Scheme | NIST-compliant? | Verification gas as published | Signature bytes |
|---|---|---|---|---|
| ZKNox `ZKNOX_falcon` (S17), main branch | Falcon-512 | Yes | 3.8M | 666 (S8) |
| ZKNox `ZKNOX_ethfalcon` (S17), main branch | Falcon-512, Keccak hash-to-point | No: the EIP-8052 "EVM-friendly" variant | 1.4M | 666 (S8) |
| ZKNox experimental Falcon-512 builds (S17) | Falcon-512 | Yes | 727k (`falcon_fused`); 447k (`falcon8`, eight-lane) | 2,404 bytes of calldata in the compacted form these builds take |
| ZKNox experimental Falcon-1024 (S17) | Falcon-1024 | Yes | 846k to 910k across test vectors | 4,484 bytes of calldata |
| ZKNox `Dilithium` (S18), main branch | ML-DSA-44 | Yes | 8.1M | 2,420 (S7, S9) |
| ZKNox `ETHDilithium` (S18), main branch | ML-DSA-44, Keccak variant | No: the EIP-8051 "ML-DSA-ETH" variant | 4.9M | 2,420 |
| ZKNox experimental packed verifier (S18) | ML-DSA-44; ML-DSA-65 | Yes | 1.20M; 1.54M | 2,420; 3,309 (S9) |
| Fireblocks `evm-ml-dsa-verifier` (S19) | ML-DSA-44 | Yes ("fully FIPS 204-compliant") | 1.23M, plus about 4.1M gas once per key to deploy the 20,545-byte expanded public key as contract code | 2,420 |
| SPHINCS- (S20) | SLH-DSA-SHA2-128-24, a limited-signature-count parameter set | Presented as "FIPS-aligned" | 142k | 3,856 |
| SPHINCS- (S20) | Keccak twin of the above | No ("breaks FIPS 205 compliance") | 94k | 3,856 |

Notes on the table, all from the cited pages (**source**):

- The ZKNox Falcon figures assume the public key is supplied already transformed (its NTT precomputed) and the signature in a compacted form; uncompressed test inputs cost about 900k more (S17).
- The experimental ZKNox builds are on branches, not on `main`, and exclude the 21,000 base cost and calldata (S17, S18).
- The SPHINCS- parameter sets allow a bounded number of signatures per key, "2^14 to 2^20 vs. the standard's 2^64" (S20); a wallet must count signatures and rotate the key before the bound.
- Every verifier in the table is unaudited by its authors' own statements: ZKNox says "DO NOT USE IN PRODUCTION, LOSS OF FUND WILL OCCUR" (S17, S18); Fireblocks calls its verifier "still research code that hasn't been audited" (S19); SPHINCS- reports a Lean 4 proof but no independent audit (S20).

Against this network's limits (**inferred** from A24 to A26 and the table):

- **Gas.** One transaction may use up to 30,000,000 gas (A24).
  Every verifier above fits, including the most expensive (8.1M), with room for the EntryPoint's own work.
  If Osaka is later switched on, the 16,777,216 per-transaction cap still fits any single verification above (A4).
  For scale, a plain TEL transfer is 21,000 gas, so a post-quantum user operation costs roughly 5 to 400 times as much in gas.
- **Calldata.** At 16 gas per non-zero byte (`revm-context-interface 14.0.0 src/cfg/gas.rs:76`, **read**), a 2,420-byte ML-DSA-44 signature adds at most about 39,000 gas, a 3,856-byte SLH-DSA signature about 62,000, and a 666-byte Falcon signature about 11,000.
- **Size.** All signatures above are far below the 131,072-byte transaction limit (A25).
- **Penalty.** The network's gas-limit penalty (A26) applies only when a transaction uses under 10% of its gas limit, so a bundler that estimates gas closely pays nothing extra.

The binding constraint is not the network but the shared ERC-4337 mempool rules (ERC-7562, status Review, S2, **source**).
Bundlers following them drop any user operation whose `verificationGasLimit` is not below `MAX_VERIFICATION_GAS` of 500,000, or whose size exceeds 8,192 bytes.
Only the hash-based SPHINCS- verifiers and the experimental eight-lane Falcon build fit under 500,000 gas.
Every NIST ML-DSA verifier and the main-branch Falcon verifiers exceed it.
**Inferred:** until a precompile (Path 2) makes verification cheap, most post-quantum accounts here need a bundler configured to relax that rule, or the user submits the bundle themselves.

**Who can bundle.**
The EntryPoint is a public contract, and ERC-4337 aims to "Allow any bundler (think: block builder) to participate" (S1, **source**).
On this network a bundle is an ordinary EIP-1559 transaction, so anyone with TEL for gas can submit one, including the account's owner from any funded EOA (A5, A11, **inferred**).
Whether the canonical EntryPoint bytecode restricts who may call `handleOps` was **not verified** (no source is vendored: `tn-contracts/test/genesis/GenesisERC4337Parity.t.sol:38`).

**What remains ECDSA, and whether it matters for the account's funds.**

- *The bundler's own transaction.*
  It is ECDSA-signed, like every transaction here (A11).
  Someone who forges the bundler's key can spend the bundler's TEL and its EntryPoint deposit, delay bundles, or resubmit a user operation exactly as the user signed it.
  They cannot make the EntryPoint execute an operation the account's `validateUserOp` rejected, so the account's funds stay safe (**inferred** from S1).
  If one bundler is attacked or stops, another bundler, or the user, can submit instead.
- *A paymaster that signs with ECDSA.*
  A forger can drain the paymaster's deposit, not the account (**inferred**).
- *The account's own admin paths.*
  These matter most.
  Any ECDSA owner, guardian, module, upgrade key or fallback that can move funds or change the validation rule reopens the exposure.
  A Safe whose owners are ordinary EOAs is exactly this case.
  The account must require the post-quantum signature both to spend and to change its own policy (**inferred**).
- *The old EOA.*
  Path 1 gives the user a new address.
  Assets, token approvals and roles left at the old EOA stay under its ECDSA key (**inferred**).

**Maturity.**
The account standard is final (S1), but its mempool rules are still in review (S2).
The post-quantum verifiers are research code, unaudited, with gas figures that have fallen several-fold during 2026 on experimental branches (S17 to S19).
No ERC yet standardises a post-quantum account or a post-quantum verifier interface.
ZKNox's Falcon verifier exposes the ERC-7913 `verify(bytes pubkey, bytes32 digest, bytes sig)` shape (S17); the status of ERC-7913 was **not verified**.

**Relation to Ethereum's standards.**
This path **follows** a final Ethereum standard (ERC-4337) and needs no protocol change, so it cannot diverge at protocol level.
The one choice that can age badly is the scheme variant.
The Keccak variants (ETHFALCON, ETHDilithium, the SPHINCS- Keccak twin) are not NIST schemes, and only two of the three precompile drafts offer them (S7, S8; S9 does not).
**Inferred:** an account that will later move its verification to a standard precompile should use the NIST variant, since every precompile draft includes it, and should be built so that its verifier and key can be replaced under post-quantum authority.

**Address continuity.** No: Path 1 always creates a new address.

### Path 2. A native post-quantum verification precompile

**What it is.**
A precompile that verifies an ML-DSA or Falcon signature in native code for a few thousand gas, instead of the 0.4M to 8M gas a Solidity verifier costs (Path 1 table).
It changes nothing for EOAs.
It makes Path 1 cheap, and it lets multisigs, contract administration and the later protocol paths (3 and 4) use post-quantum signatures without a large gas bill.

**The drafts there are to follow.**

| Draft | Scheme | Address | Input | Output | Gas | Fork status |
|---|---|---|---|---|---|---|
| EIP-8051 (S7) | ML-DSA-44 only, NIST and a Keccak "ML-DSA-ETH" variant | `0x12` (NIST), `0x13` (ETH variant) | 32-byte message, 2,420-byte signature, 20,512-byte *expanded* public key: 22,964 bytes | 32 bytes, 1 or 0 | 4,500 each | In neither the Glamsterdam nor the Hegotá list (S14, S15) |
| EIP-8355 (S9) | ML-DSA-44, -65 and -87, pure FIPS 204, empty context | `0x12`, `0x13`, `0x14` | standard public key (1,312 / 1,952 / 2,592 bytes), signature, then a message of any length | 32 bytes; never reverts | 6,500 / 9,000 / 13,500 plus 6 per message word | "Declined for Inclusion" in Hegotá (S15) |
| EIP-8052 (S8) | Falcon-512, NIST and Keccak hash-to-point | "TBD by ACD", outside `0x0100`-`0x01FF` | three precompiles: hash-to-point (32-byte hash, 666-byte signature) and core (signature, 896-byte key, 896-byte challenge) | core returns 32-byte 1, or no data when invalid | 1,000 + 2,000 = 3,000 per signature | In neither list (S14, S15) |
| EIP-7932 (S5) | none itself; a registry of signature algorithms and a `sigrecover` precompile | `0x12` | per algorithm | signer address | 3,000 base | In neither list (S14, S15) |

All four are Drafts (**source**).
Three of them claim address `0x12` for different functions, and the two ML-DSA drafts are incompatible in key format, message format and price (S9 lists the differences itself, **source**).
EIP-8051 and EIP-8052 have not changed since February 2026 (S7, S8 change dates, **source**).
The prices are estimates, not measurements: EIP-8051 derives its 4,500 from a count of hash calls, EIP-8052 interpolates its figure from published benchmark results, and EIP-8355 says its costs "require benchmarking against a reference implementation" (**source**).
No ML-DSA or Falcon precompile is scheduled for any Ethereum fork as of today (S14, S15, **source**).

**How it would be added here.**
Each step is **inferred** from the code cited.

1. Write the precompile as a module beside `bls_precompile`, registered with `map.apply_precompile(&ADDRESS, …)` as `add_bls_precompile` does (`crates/tn-reth/src/evm/bls_precompile/mod.rs:141-147`).
2. Register it in both EVM constructors, `create_evm` and `create_evm_with_inspector` (`crates/tn-reth/src/evm/factory.rs:63-69`, `:88-94`).
   The module's own documentation makes identical precompile sets on every path "a determinism requirement" (`factory.rs:6-10`, **read**).
3. Gate it on a fork.
   The two existing Telcoin precompiles are registered unconditionally because they exist from genesis (A17).
   A new one must be absent before its activation and present after it on every node, or the same call returns different results and the chain splits.
   The factory picks the stock set from the spec id alone (`factory.rs:64-66`), so the gate needs either an Ethereum-style timestamp in the chain spec (the mechanism the rule set already uses, A3) or an epoch constant in `crates/types/src/forks.rs`, tested with `fork_active_at` as that module requires of new gates (`forks.rs:220-228`, **read**), with the epoch made visible to the factory.
4. Copy the draft's behaviour and nothing else.
   The Telcoin precompiles use Solidity-style selector dispatch, reject attached value, and consume all gas on any refusal (`bls_precompile/mod.rs:17-26`; `docs/src/evm-compatibility.md:53-56`, **read**).
   The drafts specify a raw byte layout and their own failure rules, and a drop-in must match them byte for byte.
   The `0xfe` placeholder code the Telcoin addresses carry exists to keep a storage-holding account from being cleared and to make a bypassed call fail (`docs/src/evm-compatibility.md:21`, **read**).
   A stateless verifier has no storage to protect, so the first reason does not apply to it (**inferred**).
5. Price it with the draft's formula, after measuring native verification time on validator hardware.
   If the draft under-prices verification here, the precompile becomes a cheap way to load validators.
6. Ship it in a coordinated node release.
   A fork is a constant compiled into the binary, with no in-protocol detection of a mismatch (A27), so every validator must upgrade before the activation point.
7. Change bundler configuration.
   ERC-7562 lets user-operation validation call only precompiles `0x01` to `0x11` and P256VERIFY (S2, rule OP-062, **source**).
   Bundlers here would have to allow the new address, or post-quantum user operations would be dropped from the shared mempool.

**What it protects and what it leaves exposed.**
It protects nothing by itself.
It lowers the price of protection for any account that chooses Path 1 or, later, Paths 3 and 4.
At 3,000 to 13,500 gas per verification it would fit inside ERC-7562's 500,000-gas validation budget and inside EIP-8141's 100,000-gas `MAX_VERIFY_GAS` (S10, **inferred**).
Every EOA stays exactly as exposed as before.

**Cost.**
Per verification: the draft's gas plus calldata.
Calldata dominates EIP-8051: its 22,964-byte input, if sent as calldata on each use, costs up to about 367,000 gas at 16 gas per non-zero byte, roughly eighty times its own 4,500-gas price (**inferred**).
EIP-8355 takes the standard 1,312-byte key, about 3,732 bytes in all for ML-DSA-44, so up to about 60,000 gas of calldata (**inferred**).
To the network: an implementation reviewed against NIST test vectors, an audit, and a coordinated release.
Native verification time was not measured for this file (**not verified**).

**Maturity.**
The schemes are standardised (FIPS 204 for ML-DSA; Falcon's FIPS 206 status **not verified**).
The precompile interfaces are not: three conflicting drafts, none scheduled, two of them idle since February 2026.

**What breaks if the draft changes after the network ships it.**
**Inferred** throughout.

- *Gas only.*
  The network reprices at a later fork.
  Contracts are unaffected unless they pass a fixed gas stipend.
- *Input layout, key format or message format.*
  Every contract that calls the address with the old layout breaks if the address changes behaviour.
  The network must either keep the old behaviour at that address for ever, which is a permanent divergence from Ethereum, or break deployed accounts.
- *Address.*
  If Ethereum assigns the address to a different function (`0x12` already has three claimants), the network cannot adopt that Ethereum fork unchanged.
- *A variant dropped.*
  Keys used with a Keccak variant cannot be checked by a NIST-only standard precompile; the accounts must rotate keys, which is possible only if they were built to allow it under post-quantum authority.
- *Before activation.*
  A call to an empty address succeeds with no return data.
  EIP-8052's core returns no data for an invalid signature too.
  A caller that accepts only an exact 32-byte value of 1 fails closed in every case.

**Following without diverging.**
Copying a draft "exactly", address included, is a bet on which draft wins, and today it cannot be done without picking a side in a three-way collision at `0x12`.
The lower-risk form (**inferred**):

- copy one draft's input layout, output and gas formula byte for byte, preferring EIP-8355 for ML-DSA because it takes the standard public key and pure FIPS 204, which is what signing devices and libraries produce;
- place it at an address no Ethereum draft claims, announced as provisional;
- have accounts reach it through a replaceable verifier contract, so that each account can switch verifier under post-quantum authority;
- when Ethereum finalises a precompile, adopt it at Ethereum's address as part of adopting that Ethereum fork, and keep the provisional address as a permanent alias.

That is "anticipate": it moves before Ethereum without taking an address Ethereum may later use for something else.

**Address continuity.** Not applicable: the precompile serves whatever account calls it.

### Path 3. Enabling EIP-7702

**What it would add.**
EIP-7702 (Final, S3) lets an EOA sign an authorisation that sets its code to a "delegation indicator", `0xef0100` followed by the address of an implementation contract (**source**).
From then on, calls to the EOA run that contract's code, while the address, balance, tokens and approvals stay where they are.
An EOA could delegate to an implementation that validates post-quantum signatures and use it through ERC-4337, which supports 7702 accounts (S1, **source**).
Short of an emergency fork (Path 6), that is the only route by which an existing address can gain post-quantum validation without moving its assets.
Which of the three genesis EntryPoints implements ERC-4337's 7702 support was **not verified**.

**Why the code refuses it today.**
The only reason given is that the network does not execute the type: "TN never mines either type", so an admitted one "can never be executed" (`crates/tn-reth/src/txn_pool.rs:326-328`, **read**).
The denial-of-service reasoning in the same comment is about blob sidecars only (`txn_pool.rs:329-336`, **read**).
No security or design objection to EIP-7702 is recorded at any of the four refusal points (A6 to A10, **read**).

**What it needs on this network.**
A network upgrade, small in code (**inferred** from the lines cited).

- The EVM already runs Prague rules (A2), and Prague is the fork that defines EIP-7702, so revm already implements delegation and authorisation processing; what is missing is the transaction type's admission.
- Admit type 4 in the shared predicate `batch_allowlisted_tx_type` (`crates/types/src/lib.rs:86-88`), which the batch builder, the batch validator and RPC forwarding all use, and drop `.no_eip7702()` from the pool (`txn_pool.rs:338`).
- The predicate is "Deliberately fork-blind" (`lib.rs:85`).
  Past batches contain no type-4 transactions, so history is unaffected, but rollout is not: a node still on the old binary rejects any batch carrying one and charges the sender a Medium penalty (`crates/consensus/worker/src/network/error.rs:109-111`, **read**).
  Admission therefore has to switch on at a fork point all validators share (A27).
- Review the network's own changes to transaction processing for type-4 transactions: the gas-limit penalty (A26), the batch gas sum, and authorisation lists in batch validation (**not verified**).
- Decide on chain-id-0 authorisations.
  EIP-7702 allows "chain ID may be 0 to allow any chain" (S3, **source**), so an authorisation a user once signed with chain id 0 for another network would become usable here if the account's nonce matches (**inferred**).

**Why it does not by itself remove the exposure.**
Delegation adds code to the account; it takes nothing away from the key.
Under EIP-7702 the original key can still send ordinary transactions from the account, sign a new authorisation pointing at any other code, or clear the delegation (**inferred** from S3, which describes no way to revoke the key).
Any contract that checks signatures with `ecrecover`, such as a token `permit`, also keeps accepting the original key (S11, **source**).
The authorisation is itself an ECDSA signature, so it publishes the public key if nothing else had.
So a quantum attacker who derives the key can still take the account, post-quantum validation code or not (**inferred**).
EIP-7702 is a necessary first step for keeping an address, not a protection.
It becomes one only together with key deactivation (Path 5).

**Cost.**
Per authorisation, 12,500 gas, or 25,000 when the account is empty (S3, **source**), plus the per-operation cost of whatever validation the delegated code runs (Path 1 or 2).

**Maturity and relation to Ethereum.**
Final, and part of the Prague rule set this network already claims to run.
Ethereum has run it since Prague activated at timestamp 1746612311, 7 May 2025 (`revm-primitives 22.1.0 src/hardfork.rs:72-73`, **read**).
Enabling it **follows** Ethereum exactly and closes a gap the network's own documentation does not admit (`docs/src/evm-compatibility.md:13`, see Part A).

**Address continuity.** Yes: this is the path that keeps an existing EOA address.

### Path 4. Native account abstraction: frame transactions (EIP-8141)

**What it is.**
EIP-7701, the earlier native account abstraction proposal, is Withdrawn, "Superseded by EIP-8141" (S4, **source**).
EIP-8141 (Draft, S10) adds a transaction type, `0x06`, made of "frames": calls that validate the transaction, approve gas payment and execute the user's operations (**source**).
A `VERIFY` frame runs the account's own code, which ends with a new `APPROVE` opcode (`0xaa`); the transaction carries signature entries of type `ARBITRARY`, `SECP256K1` or `P256`, and a post-quantum signature would be an `ARBITRARY` entry checked by account code (S10, **source**).
EOAs keep working through "default code", which requires a valid secp256k1 signature (S10, **source**).
So frame transactions remove the bundler and its ECDSA envelope from Path 1, but leave every EOA exactly as exposed as today (**inferred**).
The roadmap page describes them as "a step towards" quantum resistance, not a solution (S16, **source**).

**What must be adopted from upstream.**
EIP-8141 requires EIP-1559, 2718, 2780, 3529, 3607, 4844, 7594, 7702, 7708, 7778, 7825, 7976 and 8037 (S10, **source**).
Set against this network's rule set (**inferred** from S10, S13, S14 and A2):

| Required EIP | In which Ethereum fork | State here |
|---|---|---|
| 1559, 2718, 3529, 3607 | London and earlier | active |
| 4844 | Cancun | rules active, blob transactions refused (A6) |
| 7702 | Prague | rules active, transaction type refused (Path 3) |
| 7594 (PeerDAS), 7825 (transaction gas cap) | Fusaka / Osaka (S13) | not active (A4); PeerDAS concerns blob data, which this network does not carry |
| 2780, 7708, 7778, 7976, 8037 | Glamsterdam (S14, "Scheduled for Inclusion") | not active |
| 8141 itself | Hegotá (S15, "Scheduled for Inclusion") | not active |

**How many forks.**
Three Ethereum forks separate mainnet's Prague rules from EIP-8141: Osaka (Fusaka), Amsterdam (Glamsterdam) and Hegotá (**inferred**).
Ethereum activated Fusaka on 2025-12-03 (S13); Glamsterdam is in Last Call with no mainnet date (S14); Hegotá is "expected on mainnet" in Q2 2027, "Date not yet confirmed" (S16, **source**).
The pinned execution stack can run Osaka today, and revm knows the Amsterdam spec by name, but its list of specs ends at `AMSTERDAM` (`revm-primitives 22.1.0 src/hardfork.rs:73-80`, **read**).
Frame transactions therefore need an upgrade of the vendored reth and revm to versions implementing Hegotá (**inferred**).
Whether any released reth or revm implements Hegotá yet was **not verified**.
Whether revm 34 fully implements the Glamsterdam EIPs was **not verified**.

**What this network must do beyond the upstream code.**
This is the largest network-specific design question in Part B (**inferred**).
Workers vote on batches only after recovering every transaction's ECDSA signer (A12), and a batch with an unrecoverable signature costs the peer that sent it a Severe penalty (`crates/consensus/worker/src/network/error.rs:113`, **read**).
A frame transaction whose validity comes from account code has no signer to recover without running that code against current state.
The network would have to choose between running `VERIFY` frames during batch validation, with a gas bound such as EIP-8141's mempool `MAX_VERIFY_GAS` of 100,000 (S10), or admitting such transactions to batches unverified and letting execution discard invalid ones, which opens a way to fill batches without paying.
It must also extend the type allowlist, the pool and RPC forwarding, as in Path 3.

**What it protects.**
Accounts that adopt account code get post-quantum validation natively, with no bundler.
Paired with a post-quantum precompile (Path 2), verification fits EIP-8141's 100,000-gas mempool bound; without one, only the cheapest hash-based Solidity verifiers come near it (Path 1 table, **inferred**).
EOAs stay exposed until Path 5.

**Maturity and relation to Ethereum.**
Draft, last changed 2026-11-01, scheduled for an Ethereum fork that has no date (S10, S15, S16).
Adopting it before Ethereum ships it would be leading on an unfinished specification; adopting it after is following.

**Address continuity.** Yes for any account with code, including an EOA delegated under Path 3; EIP-8141 itself creates no new address.

### Path 5. Retiring ECDSA

#### Per account

**A smart account.**
An account built under Path 1 (or later Path 4) with post-quantum-only validation has no ECDSA key to retire.
This is available today, at the price of a new address (**inferred**).

**An existing EOA.**
Retiring its key needs three things, each a network upgrade (**inferred** from S3, S11, S12).

1. EIP-7702 (Path 3), so the address can hold post-quantum validation code.
2. Key deactivation, so the original key can no longer authorise transactions or new delegations.
   EIP-7851 (Draft, S11) adds a second indicator, `0xef0101`, meaning "delegated, ECDSA disabled", and a self-only opcode `SETSELFDELEGATE` priced at 9,500 gas whose opcode number is still "TBD".
   The switch is irreversible, and it needs the account to be 7702-delegated first.
   Ethereum declined EIP-7851 for Hegotá (S15, "Declined for Inclusion", **source**).
3. A change to `ecrecover`, so contracts stop accepting the retired key's signatures (token `permit`, EIP-712 orders).
   EIP-7851 leaves this to a separate proposal (S11).
   EIP-8151 (Draft, S12) makes `ecrecover` return nothing unless the recovered address has no code or exactly a 7702 delegation indicator; it requires EIP-8038, a Glamsterdam change, and is "Considered for Inclusion" in Hegotá (S15, **source**).

On this network the first is small (Path 3).
The second and third have no settled Ethereum form.
Adopting EIP-7851 now would be leading on a draft Ethereum has just declined to schedule, with an opcode number that does not exist yet, so the risk of divergence is high (**inferred**).

#### Network-wide sunset

A sunset means that from some fork on, the network refuses ECDSA-authorised transactions, either from every account or from accounts that have not set a post-quantum policy, and restricts `ecrecover` to match (**inferred**).
What it needs here (**inferred**):

- A post-quantum way for every holder to move first: Paths 3 and 5 for existing addresses, or Path 1 or 4 with a new address.
- A non-ECDSA envelope for relayed transactions.
  Today every bundle is ECDSA-signed (Path 1), so before a full sunset relayers need frame transactions (Path 4) or a comparable type.
- A decision for accounts that never migrate: frozen, with recovery under Path 6.
- The enforcement points.
  They are the same four that refuse EIP-7702 today, the pool, batch builder, batch validator and RPC forwarding (A6 to A9), plus the execution engine's signer recovery (A12), all switched at one fork point (A27).
  Protocol system calls run "outside normal transaction rules" (`crates/tn-reth/src/evm/mod.rs:22-24`, **read**), so epoch closing does not depend on ECDSA transactions.
- Wallet and signing-device support for the replacement scheme, and a long public notice period.

None of the Ethereum pages opened for this file proposes a network-wide ECDSA sunset (**source**: absence in S1 to S16).
A network-specific sunset would be "lead" by definition; scheduling it only after Ethereum has a deactivation standard keeps it "follow".

### Path 6. Emergency recovery if elliptic-curve keys become forgeable before migration

#### Which accounts are protected only by a hash

| Account | Public key visible on chain? | Position if secp256k1 keys become forgeable |
|---|---|---|
| EOA that has never signed anything | No; only the keccak256-derived address | Funds are safe while it stays unused, but its first ECDSA transaction reveals the key, and an attacker able to derive keys fast enough could race that transaction. It needs a non-ECDSA way to move. |
| EOA that has sent a transaction or published a signed message | Yes, recoverable from any signature | Exposed |
| EOA delegated under EIP-7702 (if enabled) | Yes; the authorisation is a signature | Exposed unless its key was deactivated (Path 5) |
| Smart account with post-quantum-only validation (Path 1) | No ECDSA key exists | Not exposed |
| Safe or other multisig whose owners are EOAs | The owners' keys, once they have signed | Exposed through the owners |
| Contract with an ECDSA administrator (owner, upgrader, minter) | The administrator's key | Exposed through the administrator |
| Contract with no privileged key | None | Not exposed itself |

All rows are **inferred** from the exposure model at the start of Part B.
Which genesis accounts here are EOAs, and whether they have signed, belongs to Part C.

#### The freeze-and-prove-seed idea

The proposal (S21, **source**) is an emergency hard fork that reverts blocks after "the first block where it's clear that large-scale theft is happening" and disables EOA transactions.
It adds a transaction type that accepts a STARK proof that the sender knows a secret `x` with `keccak(priv_to_pub(hashes[i](x)))[12:] = A` for an approved hash chain `hashes[i]`.
In practice that is a BIP-32 derivation from a seed phrase.
If the proof verifies, the account's code is switched to new validation code, and batched proofs keep each user's secret private from the aggregator.
A STARK is a proof system built on hash functions, which is why the proposal treats it as safe against a quantum computer (**not verified** here beyond that reliance).
Keys that were not derived through a hash chain, such as a raw random key, cannot be saved this way (S21, **source**).

What it would need here (**inferred**):

- *A freeze.*
  A fork that refuses ECDSA transactions at the four enforcement points (Path 5), released and activated quickly across all validators (A27).
- *No rollback.*
  The proposal reverts blocks after theft has begun; this network's consensus commits are final, and nothing in the code read for this file supports reverting committed blocks (**not verified**).
  Here the freeze has to come before theft, on evidence of capability, not after it.
- *A hash-based proof verifier.*
  A STARK verifier as a precompile, or in Solidity with a large gas cost that was **not verified** here.
  Proof size bounds the design: one search result reports a Bitcoin seed-knowledge STARK of about 1.7 MB (search snippet only, **not verified**), above both the 131,072-byte transaction default and the 1,000,000-byte batch limit (A25), so proofs would need to be aggregated or recursive as the proposal suggests.
- *A way to give the account code.*
  The switch to new validation code needs the code-setting machinery of Path 3 or 4.
- *Wallet tooling.*
  The holder must generate the proof from the seed on their own device, so the seed never leaves it.

#### Contract accounts and multisigs

A freeze on EOA transactions leaves code accounts untouched, but a Safe cannot act while its owners are frozen.
Recovery runs through the owners: each owner recovers their own EOA by the seed proof, which turns it into a smart account, and then signs for the Safe as a contract owner.
Whether the Safe versions in genesis accept contract signatures from owners was **not verified**.
A contract whose administrator key was not seed-derived has no recovery except an irregular state change at a fork, which is a governance decision, not a protocol feature (**inferred**).

Before any emergency, owners can do the cheap thing: swap their ECDSA owners for post-quantum signer contracts, as the Safe passkey signer contracts already in genesis do for P-256 (A21, **inferred**).

**Address continuity.** Yes: recovery switches an account's code in place.

### Order, and what the first account upgrade should contain

**Now, with no upgrade.**
Path 1 works today for anyone willing to take a new address, a gas bill of roughly 0.1M to 8M per operation, unaudited verifiers, and a bundler that relaxes the 500,000-gas validation rule.
It is suitable now for pilots and for high-value institutional accounts that can afford an audit of their own verifier (**inferred**).

**First network upgrade for accounts** (recommended content, **inferred** from Paths 2 to 4):

1. Admit EIP-7702 transactions from a fork point (Path 3), with a decision on chain-id-0 authorisations.
2. Adopt Ethereum's Osaka rules, which the pinned client already implements (A29): EIP-7951 P256VERIFY, EIP-7825's per-transaction cap and the other execution-layer changes of Fusaka (S13).
   This is not itself a post-quantum step, since P-256 is an elliptic curve, but it is the first of the three forks between mainnet and frame transactions.
3. Add one post-quantum verification precompile at a provisional address, copying one Ethereum draft's interface and gas exactly (Path 2), after native benchmarks.
4. Correct `docs/src/evm-compatibility.md` (Part A).

That upgrade gives existing addresses a route to post-quantum validation and makes that validation cheap.
It does not remove any EOA's exposure, because the original key keeps full control until key deactivation exists (Path 5).

**Later, following Ethereum:** Glamsterdam, then Hegotá with frame transactions (Path 4); key deactivation and the `ecrecover` change once Ethereum schedules them (Path 5); a network-wide sunset last.
**Prepared in advance, used only in an emergency:** Path 6.

### Follow, anticipate or lead

| Path | Stance | Trigger for taking it |
|---|---|---|
| 1. Post-quantum smart account via ERC-4337 | Follow | Now. Move a given account to production when its verifier has an independent audit. |
| 2. Post-quantum verification precompile | Anticipate | Build now; ship after native benchmarks confirm the draft's gas. Add Ethereum's own address when an ML-DSA or Falcon precompile appears under "Scheduled for Inclusion" in an Ethereum fork meta EIP (today none does: S14, S15) or reaches Last Call. |
| 3. EIP-7702 | Follow | Next network upgrade. EIP-7702 is Final and part of the Prague rules mainnet already runs. |
| Osaka (Fusaka) adoption, a prerequisite of Path 4 | Follow | Next network upgrade. Live on Ethereum since 2025-12-03 (S13). |
| 4. Frame transactions (EIP-8141) | Follow | Start the network-specific batch-validation design when EIP-8141 reaches Last Call; activate after Hegotá is live on Ethereum mainnet, with Glamsterdam adopted first. |
| 5a. Per-account key deactivation and `ecrecover` change | Follow | When a key-deactivation EIP and an `ecrecover` EIP (EIP-8151 or a successor) are scheduled in an Ethereum fork. EIP-7851 was declined for Hegotá. |
| 5b. Network-wide ECDSA sunset | Follow; lead only if a quantum emergency forces it | After 3, 4 and 5a are live and mainstream wallets sign the replacement schemes, with notice measured in years. |
| 6. Emergency freeze and seed-proof recovery | Anticipate (prepare, do not ship) | Write the specification, the release runbook and the wallet proof tooling now; activate only on credible public evidence that secp256k1 keys can be derived. No Ethereum standard exists to follow. |

### Address continuity

- **Keeps the address:** Path 3 (EIP-7702 delegation), Path 4 for any account with code, Path 5 (deactivation happens in place) and Path 6 (recovery switches code in place).
- **New address:** Path 1.
  The holder moves assets from the EOA to a new smart account; anything left at the old address stays under the ECDSA key.
- **Not applicable:** Path 2, which only changes what verification costs.

An EOA can keep its address *and* lose its ECDSA exposure only through Path 3 followed by Path 5, and Path 5 has no scheduled Ethereum standard today (**inferred**).
Until then, the strategy document's "Permanent EVM address" with evolvable authentication is reachable only for new smart accounts created under Path 1 (**inferred**).

### Wallets

A path is usable only when signing devices and wallet software support the scheme (**inferred**).
That means generating and storing a post-quantum key, signing in that scheme on the device, and building user operations or new transaction types for the account.
Device limits are real: the SPHINCS- authors measured signing on a secure element at 47.5 s and 390 s for two of their parameter sets, and their limited-signature-count sets require the wallet to count signatures (S20, **source**).
The passkey signers in genesis (A21) and EIP-7951 are P-256, an elliptic curve, so passkey wallets are not a post-quantum route as they stand (**inferred**).
Choosing a NIST scheme (FIPS 204 or 205, or Falcon once FIPS 206 is final) over a Keccak variant keeps the account usable with general-purpose signing hardware and libraries (**inferred**).

### Not verified (Parts A and B)

- Whether any ERC-4337 bundler serves chain 731 today.
- Whether the canonical EntryPoint bytecode in genesis restricts who may call `handleOps`, and which of the three EntryPoints implements ERC-4337's EIP-7702 support.
- The EntryPoint's own gas overhead per user operation on this network; none of the verifier gas figures was re-run.
- The status of ERC-7913 and of FIPS 206.
- Native verification time of ML-DSA and Falcon in Rust on validator hardware, and so whether the drafts' gas prices are safe here.
- Whether reth 1.11.3 handles every Osaka change correctly for this chain, and whether revm 34 implements the Glamsterdam EIPs.
- How the network's own transaction rules (gas-limit penalty, batch gas sum, batch validation) would treat EIP-7702 authorisation lists.
- Whether the Safe versions in genesis accept contract signatures from owners.
- The gas cost and proof size of a STARK verifier for seed-knowledge proofs; the 1.7 MB figure is from a search snippet only.
- Whether any procedure exists to revert committed blocks on this network.
- The feature flags of the release build: the KZG point-evaluation precompile (`0x0a`) is assumed present because `c-kzg` is in `Cargo.lock` (line 2051) and the pool configures KZG settings (`crates/tn-reth/src/txn_pool.rs:339`).
- Which genesis accounts are EOAs and whether they have signed; that is Part C's subject.

## Part C. Privileged keys and external dependencies

This part is internal and candid about weaknesses.
It covers every key that holds power over Telcoin Network or over TEL at v1.0.0, other than validator consensus (BLS) keys and ordinary user accounts.
It describes what a forged signature would allow, not how one would be made.

Paths without a repository prefix are relative to the telcoin-network checkout at tag `v1.0.0` (commit `b70e685c1d88cdf3a9d2fdcd40431bbf0cab61a0`), with contracts under `tn-contracts/` at `8ee062a`.
Each statement says how it is known: **read** (the lines were opened), **ran** (a command was run and its output seen), **source** (a web page opened on 2026-12-03), **inferred** (reasoning from those), or **not verified**.

Terms used below:

- A **Safe** is a widely used multi-signature wallet contract: an account that moves funds or calls contracts only when a set number (the **threshold**) of its listed **owners** sign.
- A **cryptographically relevant quantum computer** (CRQC) is one large enough to recover an elliptic-curve private key from its public key.
  Every key in this part except the hash-based ones falls to such a machine: secp256k1 ECDSA (Ethereum accounts), Ed25519 (the release keys) and P-256.
- An Ethereum-style address is a hash of the public key.
  The public key itself becomes visible the first time the key signs anything that is published, because a signature lets anyone recover it.
  Until then only the hash is public, and a quantum computer gives no practical shortcut through the hash.
- A **timelock** or **delay** makes an approved action wait a fixed time before it can run, so that others can see it and react.

### Register

| Key or dependency | Holder | Algorithm | What it controls | What a forged signature allows | Public key already exposed? | Mitigation without an upgrade | Mitigation needing an upgrade | Evidence |
|---|---|---|---|---|---|---|---|---|
| Governance Safe `0x…07a0` | Seven owner accounts; who holds them is not in the repository | Safe v1.4.1, 3 of 7; owner accounts have no code at genesis, so most likely secp256k1 ECDSA keys (inferred) | 99,914,983,000 TEL (99.915% of genesis supply); every base fee and gas penalty; sole caller of TEL mint, claim and burn; owner of ConsensusRegistry and WorkerConfigs; the same seven owners run twenty more Safes | Three forged owner signatures move the whole balance at once, and exercise every power in rows 2, 3 and 6; nothing stands in front of them | At genesis, addresses only (nonce 0, no code); an owner's key becomes public at its first signature on any EVM chain, and every Safe execution publishes at least three owner signatures | Timelock guard on the Safe; registry and WorkerConfigs ownership moved to a timelock; most of the balance moved into a delayed vault; separate owner sets; a post-quantum contract signer as owner once a verifier exists | Protocol code and storage swap at a fork (precedent: adiri's governance-Safe migration); move mint authority and fee recipient off the hard-coded address; a post-quantum verification precompile | read: `crates/config/src/node.rs:864-876,1002-1003,1188-1236`, `chain-configs/mainnet/genesis.yaml:28-45`, `chain-configs/mainnet/parameters.yaml:15`; ran: slot keys with `cast keccak` |
| Ten validator Safes `0x…07a00005eed0-9` and ten reserve Safes `0x…07310005eed0-9` | The same seven owners, same order | Safe v1.5.0, 3 of 7, no module, no guard | The execution address of every genesis validator, whose 1,000,000 TEL stakes (10,000,000 in all) sit in the registry; 1,000,000 TEL in each reserve Safe (10,000,000 in all) | The same three signatures exit all ten genesis validators and unstake their stakes, and spend the reserve balances | As row 1 | Give each Safe its own owners, or at least not the governance owners | As row 1 | read: `crates/config/src/node.rs:878-895,932-1044,1095-1133`, `chain-configs/mainnet/committee.yaml:3-33` |
| ConsensusRegistry and WorkerConfigs ownership | The governance Safe | Inherits row 1 | Validator whitelist (ConsensusNFT mint and burn), committee size, pause, stake versions (stake amount, issuance per epoch, epoch length), Issuance top-up and withdrawal, delegation without the validator's signature; worker fee strategy and worker count | Eject any validator and send its stake to Issuance, then withdraw Issuance's TEL; admit validators of the attacker's choosing; shrink the committee; pause staking | Not a key of its own | Transfer registry ownership to a timelock contract (single-step `Ownable`, so a wrong address is permanent); WorkerConfigs is two-step | The contracts are not proxies: any code change is a protocol code swap at a fork | read: `tn-contracts/src/consensus/ConsensusRegistry.sol:28,350-372,633,665,941-988,1551-1559,1662-1683`, `tn-contracts/src/consensus/WorkerConfigs.sol:20,107-166`, `chain-configs/mainnet/genesis.yaml:450,938`; ran: slot `0x0d` decoded |
| Validator execution addresses (validators that join after genesis) | Each operator | secp256k1 ECDSA if an ordinary account; a Safe's owners if a Safe | `stake`, `activate`, `beginExit` for its own validator; claiming, unstaking and version changes, shared with its delegator if it has one | Puts the validator in the exit queue, so it leaves the committee at a later epoch boundary; after exit, unstakes 1,000,000 TEL plus rewards to the stake's recipient | Yes, from the first staking transaction | Use a Safe or a separate delegator as the stake's owner; governance can burn a compromised validator | A post-quantum transaction type or account scheme | read: `tn-contracts/src/consensus/ConsensusRegistry.sol:584-605,704-732,895-932,1294-1320,1515-1529` |
| Delegation signatures | The validator's execution key | EIP-712 typed data; recovered by `ecrecover` for an ordinary account, or checked by the contract (ERC-1271) for a contract account | Who may fund a whitelisted validator's stake and receive its stake and rewards | Lets someone else stake into a whitelisted validator slot with a consensus key of their own and become the recipient, before the real operator stakes | The signature is published as call data, which reveals the signer's public key | Governance stakes on operators' behalf (the owner path needs no signature); operators raise their nonce; contract validator addresses | Post-quantum verification for this check | read: `tn-contracts/src/consensus/ConsensusRegistry.sol:608-656,1099-1125`, `tn-contracts/src/consensus/StakeManager.sol:31-33,334-336` |
| TEL mint, claim and burn; Issuance contract | Governance Safe only, by hard-coded address | Inherits row 1 | New TEL to `0x…07a0` after a 7-day wait; burning TEL held by the precompile; Issuance's 65,000,000 TEL reward pool | Unbounded new supply after a public 7-day wait, cancellable only by the same Safe; Issuance drained through the registry owner | Not a key of its own | Watch for `Mint` events; the authority itself cannot move | Change the authority, or add an independent veto | read: `crates/tn-reth/src/evm/tel_precompile/burnable.rs:1-19,68-85,111-200,231-296,361-409`, `tn-contracts/src/consensus/Issuance.sol:18-52` |
| System caller `0xff…fffe` | Nobody: the node synthesises these calls | None | Epoch close, rewards, slashing, per-epoch worker base fees | Nothing to forge: no key exists, and no signature is checked | No key exists | None needed | None | read: `tn-contracts/src/consensus/SystemCallable.sol:15-20`, `crates/tn-reth/src/system_calls.rs:27-29,45`, `crates/tn-reth/src/evm/mod.rs:220-240` |
| LayerZero bridge | Not in the repository; two genesis accounts hold 5,000 TEL each and have no code | Not verified; an ordinary account would be secp256k1 ECDSA | Not visible from here: no bridge contract is in genesis or in the mainnet deployments file | Per LayerZero's documentation, the application owner or delegate can reconfigure verification, and one compromised verifier on a single-verifier path can forge any message | Not verified | Pin at least two independent verifiers, put owner and delegate behind a multisig with a delay (not verified as deployed) | Not a protocol matter; a bridge is only as strong as the weaker chain | read: `chain-configs/mainnet/accounts.yaml:6-11`, `crates/config/src/node.rs:1209-1212`, `tn-contracts/SECURITY.md:18-20`, `tn-contracts/deployments/deployments-mainnet.json:1-131`; source: LayerZero v2 docs |
| Stablecoin and other issuer keys | None at genesis | n/a | Nothing: every stablecoin, stablecoin manager and pool entry is the zero address | n/a | n/a | n/a | n/a | read: `tn-contracts/deployments/deployments-mainnet.json:11-13,19-44,66-131` |
| Release-signing keys | Two maintainers in the shared allowlist; the deployment scripts' keyring holds a third | OpenPGP v4, Ed25519 primary keys (sign and certify) generated on YubiKeys, expiring November 2028 | Which node binary, container image and chain-config files operators' deployment scripts install; release tags for source builds | One forged signature by any key the scripts ship is enough for them to accept a release, if the attacker can also place it where they download from; chain-config files are pinned separately | Yes: the public keys are published, and so is every release signature | Raise the threshold to two, and make the scripts count it; publish digests through independent channels; add a second, post-quantum signature next to the OpenPGP one | Off-chain, no network upgrade involved | ran: `gpg --show-keys`, `gpg --list-packets`; read: `KEYS.md:36-48` in tn-release-signing, `docs/src/maintainers/releasing.md:88-93,326,383-417` |
| Commit attestation key | Maintainers with the MAINTAINER role | secp256k1 ECDSA transaction key on the adiri testnet | The CI check that a commit was tested locally, which the release steps also read | Marks an untested commit as tested; it does not sign a release or merge anything | Yes, inferred: every attestation is a signed transaction | None needed beyond the release signatures | None | read: `.github/ACTIONS.md:6,173,420`, `.github/scripts/verify_commit_hash.sh:26`, `docs/src/maintainers/releasing.md:123` |
| TLS for the installer host, GitHub, the container registry and RPC endpoints; operators' SSH keys | Certificate authorities and hosting providers; operators | Not verified (web certificates are typically ECDSA P-256 or RSA) | The first installer download, which embeds the release keys; every later download path; remote access to nodes | A forged certificate for the installer host can serve an installer that trusts other keys | Yes, by design | Publish the installer's digest out of band; follow the wider internet's migration | None in the protocol | read: `install.sh:1-23,29,66` in tn-node-deployment (`scripts-v2.2.0`), `docs/src/maintainers/releasing.md:390-391` |

### 1. The governance multisig

**What it is.**
The governance multisig is a Safe at `0x00000000000000000000000000000000000007a0` (read: `crates/config/src/genesis.rs:47`).
It is a Safe v1.4.1: its proxy points at the v1.4.1 `SafeL2` singleton `0x29fc…c762` with the v1.4.1 fallback handler (read: `chain-configs/mainnet/genesis.yaml:33,40`, `tn-contracts/deployments/genesis/precompile-config.yaml:12,16`, `crates/config/src/node.rs:1002-1003`).
It has seven owners and a threshold of three (read: `crates/config/src/node.rs:864-876`; `chain-configs/mainnet/genesis.yaml:34-35`).
At genesis it has no module, no guard and a Safe nonce of zero (ran: the storage slot keys computed with `cast keccak` match an empty module list at `genesis.yaml:43`, and neither the guard slot nor the nonce slot is set in `genesis.yaml:33-45`).
A **module** is a contract a Safe allows to act without owner signatures, and a **guard** is a contract that can veto each Safe transaction (source: <https://docs.safe.global/advanced/smart-account-modules> and <https://docs.safe.global/advanced/smart-account-guards>, undated, opened 2026-12-03).

**Its owners' keys.**
The seven owner addresses carry no code and nonce zero at genesis, and each holds 1,000 TEL to pay gas (read: `chain-configs/mainnet/genesis.yaml:689-691` and the six like it; `crates/config/src/node.rs:1199-1202,1227-1233`).
They are therefore most likely ordinary accounts with secp256k1 ECDSA keys, though an undeployed contract wallet cannot be ruled out from genesis alone (inferred).
Who holds them, and on what hardware, is not in the repository (not verified).

**Its balance.**
It holds 99,914,983,000 TEL of the 100,000,000,000 TEL genesis supply, or 99.915% (read: `crates/config/src/node.rs:1191-1194,1214`; ran: the genesis balance `0x142d7bca19f6382c062600000` converts to that figure, and the precompile's supply slot to 100,000,000,000 TEL, `genesis.yaml:30,51`).

**Every power it holds.**

- It spends its own balance with any three owner signatures.
- It receives every base fee and every gas-limit penalty: the node credits them to the configured base-fee address instead of burning them, and mainnet configures `0x…07a0` (read: `crates/tn-reth/src/evm/handler.rs:5-15`, `chain-configs/mainnet/parameters.yaml:15`).
  The code says that address "only changes via a hard fork" (read: `crates/tn-reth/src/lib.rs:235-236`).
- It is the only account that may call `mint`, `claim` and `burn` on the TEL precompile, by hard-coded address (read: `crates/tn-reth/src/evm/tel_precompile/burnable.rs:27,111-150`); see item 6.
- It owns the ConsensusRegistry and WorkerConfigs contracts (item 3).
- Its seven owners and threshold are copied onto ten validator Safes and ten reserve Safes (item 2).

Taken together, one set of three owner signatures reaches 99,999,983,000 TEL, all of the genesis supply except the owners' 7,000 TEL of gas money and the bridge accounts' 10,000 TEL (inferred: the governance balance, plus the 10,000,000 TEL of genesis stakes reachable through the validator Safes or a registry burn and Issuance withdrawal, plus Issuance's 65,000,000 TEL, plus the reserve Safes' 10,000,000 TEL; `crates/config/src/node.rs:1213-1236`).
The same signatures also decide who validates (item 3).

**What stands in front of it.**
Nothing on chain.
The Safe has no guard, no module and no delay (above).
The only timelock in the system is the 7-day wait on new TEL, and a pending mint can be cancelled only by the same Safe, by minting zero over it (read: `crates/tn-reth/src/evm/tel_precompile/burnable.rs:14-16,153-200`).
Spending the existing 99.9% needs no mint at all.
The remaining defence is social: validators running a new binary that rewrites the Safe's state at an epoch boundary, as adiri's governance-Safe migration did at epoch 554 (read: `crates/types/src/forks.rs:1262-1289`).
That defence takes days to organise, depends on the release-signing keys (item 9), and cannot undo a transfer that has already left the chain over a bridge (inferred).

**Mitigations, with what each protects and what it costs.**

- *A delay guard on the Safe.*
  A guard can block any Safe transaction (source: Safe guards page above).
  One published design, the SaferSafes timelock guard, makes every owner-executed transaction wait a fixed delay after it is scheduled, and lets a subset of owners, starting at one, cancel it (source: <https://specs.optimism.io/protocol/safer-safes.html>, undated, status "Production", opened 2026-12-03).
  It is written for Safe v1.4.1, the governance Safe's version (source: same page).
  It protects the balance and every power: a forger's transaction becomes public and cancellable, and the worst case becomes a stalemate in which neither side can act, which buys time for a fork response.
  It costs a wait on every governance action, emergencies included, such as pausing staking or burning a misbehaving validator.
  A faulty guard can lock the Safe (source: Safe guards page: "a broken Guard can cause a denial of service for a Safe").
  It does not delay module transactions, so the Safe must keep no module (source: SaferSafes page).
  Whether that guard has been deployed or tested on this chain is not verified.
- *Moving the bulk of the balance behind a time-locked or vesting contract.*
  A timelock contract such as OpenZeppelin's `TimelockController` (proposer, executor and canceller roles and a minimum delay) is already vendored with the contracts (read: `tn-contracts/lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/governance/TimelockController.sol:25-27,225,334`).
  With most of the TEL in such a vault and only a working tranche in the Safe, a forger's immediate gain is capped at the tranche, and the rest can move only after a public delay (inferred).
  It costs planned treasury operations, and it helps only if the canceller role sits with keys other than the proposer's.
  It needs no network upgrade, because any contract can be deployed and native TEL can be sent to it (inferred).
- *Splitting powers from holdings.*
  Some powers can move without an upgrade: the balance, the registry's ownership (single-step `Ownable.transferOwnership`, so a wrong address is permanent), WorkerConfigs' ownership (two-step), and the owners of the twenty other Safes (read: `tn-contracts/lib/openzeppelin-contracts-upgradeable/lib/openzeppelin-contracts/contracts/access/Ownable.sol:76,84`; `tn-contracts/src/consensus/WorkerConfigs.sol:20`).
  Two powers cannot: mint, claim and burn stay with the hard-coded `0x…07a0`, and so does the base-fee income (above).
  The Safe therefore keeps accumulating fees and must be swept regularly (inferred).
  The registry has a single owner, so a fast path for emergencies (pause, burn) alongside a slow path for withdrawals would need an intermediate owner contract that applies different delays per function (inferred).
- *Owner-key practices.*
  An owner that has never signed has exposed only its address, which is a hash.
  Every Safe execution publishes the signatures of at least three owners in its call data, and the account that submits it publishes its own transaction signature (inferred from how Safe executions and Ethereum transactions are built; not checked on this chain).
  Owners should therefore use their keys for this Safe only, on no other chain, and submit through a separate gas account rather than their own (inferred).
  The one practice that defeats "harvest now, forge later" with today's tools is rotation: the three owners who sign an action also sign, in the same batch, the replacement of their own keys by fresh ones, so the current owners' public keys are never published (inferred).
  It does not help against an attacker who can recover a key while the transaction is still pending, and it costs a new key ceremony after every use.
- *A post-quantum signer once a verifier exists on chain.*
  A Safe owner may be a contract that checks signatures itself (ERC-1271), and genesis already carries such signer contracts for passkeys (P-256), which are themselves quantum-vulnerable (read: `tn-contracts/deployments/genesis/precompile-config.yaml:61-77`).
  A contract owner that verified a post-quantum signature in Solidity could be added without a network upgrade, at a gas cost not measured here.
  It helps only if the ECDSA owners can no longer reach the threshold without it, which means replacing them or adding a guard that requires the post-quantum owner's signature (inferred).
  A module would be the wrong shape: Safe's own documentation says "A malicious module can take over a Safe" (source: Safe modules page above), so a post-quantum module adds a second door rather than a lock.
  A verification precompile for a standard scheme would make this cheaper but needs a network upgrade.

### 2. The validator and reserve multisigs

The ten genesis validators stake from ten Safes at `0x…07a00005eed0` to `0x…07a00005eed9`, one per validator (read: `tn-contracts/deployments/genesis/validator-safes.yaml:3-12`, `chain-configs/mainnet/committee.yaml:3-33`).
Each is a Safe v1.5.0 proxy with no module, no guard, no module guard and no balance of its own; its 1,000,000 TEL stake is held by the registry (read: `crates/config/src/node.rs:932-995,1215`).
Ten reserve Safes at `0x…07310005eed0` to `0x…07310005eed9` hold 1,000,000 TEL each, to stake the next ten validators to join (read: `crates/config/src/node.rs:878-895,1095-1133,1197-1199`).

All twenty have exactly the governance Safe's seven owners, in the same order, with the same threshold of three (read: `crates/config/src/node.rs:997-1044,1095-1102`; `chain-configs/mainnet/genesis.yaml:239-256` against `:28-45`).
So the people who run the genesis validators' nodes and hold their BLS keys do not control those validators' stakes: the governance owners do (inferred).
A forger who reaches three owner signatures can put all ten genesis validators into the exit queue and, after they exit, unstake their 10,000,000 TEL to the validator Safes they already control, and can spend the reserves (inferred from `tn-contracts/src/consensus/ConsensusRegistry.sol:895-932` and the absence of delegations at genesis, `:1572-1659`).
The shared arrangement also multiplies exposure: one owner signature on any of the twenty-one Safes publishes a key that controls all of them (inferred).

Without an upgrade, each Safe's owners can be swapped for a set of its own, for example the operator's own keys together with keys held for governance, and the reserve balances can wait in the delayed vault of item 1 until a validator is ready to stake.
The cost is more keys to manage and twenty owner-change transactions.

### 3. Registry ownership and the contracts' immutability

The ConsensusRegistry, which holds the validator set and the stakes, inherits OpenZeppelin's single-step `Ownable` (read: `tn-contracts/src/consensus/ConsensusRegistry.sol:5,28,1572-1580`).
Its owner at genesis is the governance Safe (ran: storage slot `0x0d` at `chain-configs/mainnet/genesis.yaml:450` decodes to owner `0x…07a0`, staking not paused, next committee size 10).
WorkerConfigs, which holds each worker's fee strategy (EIP-1559 or static), inherits `Ownable2Step` and is also owned by the governance Safe (read: `tn-contracts/src/consensus/WorkerConfigs.sol:20,57-63`, `tn-contracts/src/interfaces/IWorkerConfigs.sol:15-18`, owner slot at `chain-configs/mainnet/genesis.yaml:938`).

What the registry owner can do to validators (read: `tn-contracts/src/consensus/ConsensusRegistry.sol`):

- whitelist an address as a validator by minting it the non-transferable ConsensusNFT (`:941-954`; `StakeManager.sol:123-162`);
- burn a validator's NFT, which ejects it from the current and upcoming committees at once and sends its whole stake to the Issuance contract, refusing only if the committee would become empty (`:957-970,1321-1396`);
- set the next committee size anywhere from one to the number of eligible validators (`:357-372`), and set a validator's region (`:350-354`);
- pause and unpause staking, activation, exits, claims and unstaking, but not the protocol's own epoch calls (`:1549-1559`);
- define new stake versions: stake amount, issuance per epoch and epoch length (`:1662-1683`);
- add TEL to Issuance and withdraw any amount of Issuance's TEL to itself (`:973-982`; `Issuance.sol:38-48`);
- stake on a validator's behalf without the validator's signature (`:632-644`), and top up a slashed stake at any time (`:663-669`), or restrict top-ups to itself (`:985-988`).

A forger of the owner can therefore eject honest validators one by one, whitelist and fund validators of its own with the Safe's TEL, and choose the committee within a few epochs (inferred from the functions above and from committees being fixed ahead at each epoch close, `:1294-1320`; not exercised in a test here).
A governance key compromise is therefore also a consensus compromise, whatever the strength of the validators' BLS keys (inferred).
The WorkerConfigs owner can change the fee strategy and worker count (read: `tn-contracts/src/consensus/WorkerConfigs.sol:107-166`).

Neither contract is a proxy.
Their runtime code is written into the genesis state and checked against the build artefact (read: `crates/config/src/node.rs:744-829`).
A fix to either, or an internal delay or second owner, needs a protocol code swap: a new node release, every validator running it before a set epoch, and the swap executed in that epoch's closing block, as adiri did for both contracts at epoch 407 (read: `crates/types/src/forks.rs:94,148,180`).
That route depends on the release-signing keys of item 9.
Without an upgrade, ownership can move to a timelock or to an intermediate owner contract, as item 1 describes.

### 4. Validators' execution addresses

Every validator has two keys.
Its BLS key signs consensus messages and is covered elsewhere in this report.
Its execution address is an ordinary Ethereum-style account, the one governance whitelists with the ConsensusNFT and the one the committee file lists as `execution_address` (read: `chain-configs/mainnet/committee.yaml:3-33`; `tn-contracts/src/consensus/StakeManager.sol:110-115`).

For the ten genesis validators the execution addresses are the validator Safes of item 2, so their execution "key" is the governance owners' three-of-seven.
A validator that joins later uses whatever address governance whitelists: an ordinary account with a secp256k1 key, or a contract such as a Safe.
Mainnet batches accept only legacy, EIP-2930 and EIP-1559 transactions, so an ordinary account cannot turn itself into a smart account with an EIP-7702 transaction (read: `crates/types/src/lib.rs:86-88`).

What the execution address does (read: `tn-contracts/src/consensus/ConsensusRegistry.sol`):

- it stakes, with a BLS proof of possession, and activates (`:584-605,704-714`);
- it alone can put the validator into the exit queue (`:895-914`) and raise its delegation nonce (`:652-656`);
- it, or its delegator if it has one, can claim rewards, unstake and change stake version (`:716-732,917-932`);
- stake and rewards are paid to the delegator if one exists, and otherwise to the execution address itself (`StakeManager.sol:306-314`).

A forged signature from the execution key therefore allows three things (inferred from the functions above):

- taking the validator out of the committee: the exit completes at the epoch close where the protocol leaves the validator out of the current and upcoming committees (`:1294-1320`), and the registry checks at every epoch close that the remaining eligible validators can still fill the committee (`:125,1480-1484`);
- for a validator without a delegator, unstaking its 1,000,000 TEL and rewards to an address the forger already controls, one epoch after the exit (`:1515-1527`);
- for a validator with a delegator, disruption only: the money still goes to the delegator.

Epochs are planned at six hours (read: `crates/config/src/node.rs:1205`), so these steps take hours to a day or so, not weeks (inferred).
With ten validators and ten seats at genesis, an exit cannot complete until the committee size is lowered or another validator joins (inferred; the node's committee selection was not read for this part).

The execution address is a long-lived key: it cannot be changed, because the NFT is soulbound and a retired validator must rejoin under a new address (read: `tn-contracts/src/consensus/StakeManager.sol:123-136`; `ConsensusRegistry.sol:1202-1204`).
Its public key is published by the first staking transaction (inferred).
Without an upgrade, an operator can use a Safe as the execution address and keep the stake's money with a separate delegator.
Governance can burn a compromised validator, but a burn confiscates the stake to Issuance, so it punishes the honest operator as well (read: `ConsensusRegistry.sol:1365-1396`).
A real fix is a post-quantum account or transaction type, which needs an upgrade.

### 5. Delegation signatures

Anyone may fund a whitelisted validator's stake with `delegateStake` and become the recipient of that stake and its rewards (read: `tn-contracts/src/consensus/ConsensusRegistry.sol:608-649`).
Unless the caller is the registry owner, it must present the validator's signature over an EIP-712 typed message naming the BLS key, the validator, the delegator, the stake version, a nonce and a deadline (read: `:632-644`; `StakeManager.sol:31-33,334-336`).
EIP-712 is the Ethereum standard for signing structured data, so the signature is an ordinary account signature over a hash of those fields.
The check recovers the signer with `ecrecover` for an ordinary account and asks the contract itself (ERC-1271) for a contract account (read: `ConsensusRegistry.sol:1109-1125`; `tn-contracts/lib/solady/src/utils/SignatureCheckerLib.sol:4-5,78-79`).
The `tryRecoverCalldata` branch applies only to an account carrying an EIP-7702 designator, which mainnet's transaction rules do not let an ordinary account acquire (read: `ConsensusRegistry.sol:1118-1122`; `crates/types/src/lib.rs:86-88`).

A forged delegation signature lets someone other than the validator's chosen backer stake into a whitelisted slot, with a BLS key of their own, and collect that slot's stake and rewards (inferred).
The proof of possession does not prevent this: it proves control of the BLS key being registered and names the validator address, but anyone can produce one for a key they generate (read: `ConsensusRegistry.sol:1005-1023,1050-1069`; inferred).
The attacker must put up the 1,000,000 TEL stake, the slot must not have staked yet, and the nonce and deadline stop reuse (read: `:629-634,646-647`).
The outcome is a governance-approved committee seat run by the wrong party, which governance can then burn at the cost of the stake.
The signature is published in call data and reveals the validator's public key (inferred).
Without an upgrade, governance can stake on operators' behalf through the owner path (at the price of more reliance on item 1), and operators can raise their nonce to void outstanding signatures.

### 6. TEL issuance and minting authority

All 100,000,000,000 TEL exist from genesis, and every TEL sits in one of 22 pinned accounts (read: `crates/config/src/node.rs:1188-1266`).
New TEL can come only from the TEL precompile at `0x…07e1` (read: `crates/tn-reth/src/evm/tel_precompile/burnable.rs:1-19`):

- `mint(amount)` may be called only by `0x…07a0`, and always mints to `0x…07a0` (`:68-73,111-130,153-200`);
- the mint stays pending for seven days (`TIMELOCK_DURATION = 604800`) and is credited only when `0x…07a0` calls `claim` after that (`:75-85,231-296`);
- a second `mint` overwrites the pending one and restarts the clock, so `mint(0)` cancels (`:14-16`);
- `burn` may be called only by `0x…07a0`, and only destroys TEL the precompile itself holds, so governance cannot burn anyone else's balance (`:361-409`; inferred from the debit at `:394`).

The contracts' security notes are stale here: they say the precompile supports "the full ERC20 interface", while the precompile's own documentation says that surface has been removed and only `totalSupply` is readable (read: `tn-contracts/SECURITY.md:12-14`; `crates/tn-reth/src/evm/tel_precompile/README.md:3,82`).
So no transfer, approval or permit signature runs through the precompile.

The `faucet` build feature removes the timelock and lets other addresses mint; it is compiled only into faucet and adiri builds and is left out of default and mainnet builds (read: `bin/telcoin-network/Cargo.toml:18-22,32-35`; `burnable.rs:77-83`).
Whether the published v1.0.0 binary was built without it is not verified here.

The Issuance contract at `0x07a07a…07a0` holds 65,000,000 TEL to pay validators' epoch rewards (read: `crates/config/src/node.rs:1203-1207,1216`).
Only the registry may call it or send it TEL, and the registry owner may withdraw any amount of it to itself (read: `tn-contracts/src/consensus/Issuance.sol:18-23,38-52`; `ConsensusRegistry.sol:973-982`).
Base fees are not burned but paid to `0x…07a0` (item 1), so the fee stream adds to governance's balance without creating TEL.

A forged governance signature does not need the mint to take almost all TEL (item 1).
What the mint adds is unbounded new supply after a public seven-day wait.
The honest owners can cancel only by racing the same Safe, and a forger with three keys can re-mint each time, so the likely outcome is a visible stalemate (inferred).
Draining Issuance would stop validators' rewards (inferred).

Without an upgrade, the mint authority cannot move.
What can be done is to watch the precompile's `Mint` and `Claim` events (`burnable.rs:57-60`) and to keep Issuance funded in small tranches rather than in bulk, which costs more frequent governance transactions, each of which publishes owner signatures.
With an upgrade, the authority can move to a separate address with an independent veto, follow a fixed schedule, or be removed.

### 7. The bridge

**What the repository establishes.**
Genesis funds two accounts that the configuration calls "the LayerZero bridge's accounts", `0x9F403140Bc0574D7d36eA472b82DAa1Bbd4eF327` and `0xBaEb92889696217A3A6be2175E5a95dC4cFFC9f7`, with 5,000 TEL each (read: `chain-configs/mainnet/accounts.yaml:6-11`; `crates/config/src/node.rs:1209-1212`).
Neither carries code at genesis (read: `chain-configs/mainnet/genesis.yaml:838-839,874-875`).
No bridge contract is in genesis, and the mainnet deployments file lists no bridge entry (read: `tn-contracts/deployments/deployments-mainnet.json:1-131`).
The contracts' security notes say only that bridging "is being migrated to LayerZero" and that the details are out of scope (read: `tn-contracts/SECURITY.md:18-20`).
The architecture page on the native token still describes an older Axelar design with wrapped TEL and is stale (read: `docs/src/architecture/native-token.md:33-57`).
So any bridge contract was deployed after genesis by ordinary transactions, and what the two accounts are for is not stated (not verified).

**How LayerZero v2 is secured, from its public documentation** (all source, docs.layerzero.network, undated, opened 2026-12-03):

- An application that uses LayerZero (an "OApp") sends a message through an endpoint contract on each chain; the endpoint is described as "Immutable: Cannot be upgraded or changed" (<https://docs.layerzero.network/v2/concepts/layerzero-protocol-architecture>).
- Decentralized verifier networks (DVNs) each check a message's hash and record it on the destination chain; "LayerZero is agnostic to how a DVN is implemented", and a multisig of signers is one listed approach (<https://docs.layerzero.network/v2/workers/off-chain/dvn-overview>).
  Which signature schemes the DVNs use is not stated there (not verified).
- An application sets which DVNs are required, which are optional and how many must agree; unset values fall back to defaults, and "LayerZero Labs can change the default DVN set for any EID at any time" (<https://docs.layerzero.network/v2/developers/evm/configuration/dvn-executor-config>).
- The same page warns: "A single-DVN configuration means a compromise of that one verifier results in unrestricted forged messages on the pathway."
- Executors deliver verified messages and cannot forge them: "a compromised Executor cannot forge messages, because verification is independent", though they can delay or censor (<https://docs.layerzero.network/v2/concepts/permissionless-execution/executors>).
- The application's owner controls its peers and policy, and its delegate controls verification: "The Delegate independently controls all Endpoint and security configuration, with no signature required from the Owner" (<https://docs.layerzero.network/v2/developers/evm/technical-reference/transfer-ownership>).
  The same page recommends a multisig for both roles.

**Who would sign what.**
The DVN operators sign, or otherwise attest, each message's hash on the receiving chain.
The owner and delegate keys on each chain sign configuration changes, including which DVNs to trust.
A forged owner or delegate signature can therefore replace the verifiers and then pass forged messages, and a forged DVN signature can pass forged messages wherever that DVN alone, or with others also forged, meets the threshold (inferred from the pages above).

**Why the bridge is only as strong as the weaker chain.**
A DVN attests to what it reads on the sending chain after a number of confirmations (source: DVN overview page, "Wait for confirmations").
If either chain's own consensus can be forged, a DVN faithfully relays a forged history, and the other chain releases or mints TEL for a lock or burn that never happened (inferred).
That loss sits on the other chain and cannot be undone by forking Telcoin Network alone, a point the stale architecture page already makes (read: `docs/src/architecture/native-token.md:89`).
So the bridge inherits the quantum exposure of Telcoin Network's BLS committee, of the other chain's validator and account keys, of the DVN operators' keys and of the owner and delegate keys on both sides, and is broken by whichever falls first (inferred).

**What is unknown from here.**
The bridge contracts' addresses on each chain, their owner and delegate (and whether that is the governance Safe), the DVN set and threshold, the number of confirmations, any rate limit, the amount of TEL locked, and who holds the two genesis accounts are all not verified.
No chain was queried for this part.

**Mitigations.**
None needs a network upgrade, because the bridge is an application.
Pin at least two independent required DVNs on every pathway rather than relying on defaults, and put owner and delegate behind a multisig with a delay (source: the two LayerZero pages above; inferred for the delay).
Post-quantum protection for DVN and admin keys depends on the DVN operators and on the other chains, and is outside Telcoin Network's control (inferred).

### 8. Stablecoin and other issuer keys

No issuer has keys on mainnet at genesis.
The mainnet deployments file sets the stablecoin implementation and manager, all 23 `eXYZ` currency tokens, the `admin` entry and every Uniswap pool to the zero address (read: `tn-contracts/deployments/deployments-mainnet.json:11-13,19-44,66-131`).
The stablecoin contract with minter and burner roles exists only under the contracts' `testnet` directory (read: `tn-contracts/src/testnet/Stablecoin.sol:19,31-32,74`).
Genesis does carry general-purpose contracts: Safe singletons and factories, ERC-4337 entry points v0.6 to v0.8, Permit2, CreateX, and Safe's passkey signer with two P-256 verifiers (read: `tn-contracts/deployments/genesis/precompile-config.yaml:2-240`).
In their standard versions these have no owner key, but that was not checked contract by contract here (not verified).
Any issuer that deploys later will bring its own minter and admin keys, most likely ECDSA, and they will belong in this register then (inferred).
Contracts deployed after genesis were not checked.

### 9. Release signing and distribution

**The keys.**
The maintainer keys that may sign a release live in the shared `tn-release-signing` repository, which v1.0.0 carries as the `release/` submodule at commit `813fcf4` (read: `docs/src/maintainers/releasing.md:86-93`; ran: `git ls-tree HEAD release`).
The key files and `KEYS.md` at that commit are byte-identical to the standalone checkout at `e36bc65` that was examined (ran: `cmp`).
There are two keys, one per maintainer, each generated on a YubiKey and never exported (read: `KEYS.md:32-39` in tn-release-signing; `yubikey-setup.sh:32-33,1157`).

| Primary key fingerprint | Primary key | Subkeys | OpenPGP version | Created | Expires |
|---|---|---|---|---|---|
| `95A38484E1CBD31D773F6AF928FD56AD2F9FAE47` | Ed25519 (EdDSA, 255 bits), sign and certify | Ed25519 authentication; Curve25519 (cv25519) encryption | 4 | 2026-11-17 | 2028-11-16 |
| `32F886ADE9C3A88218E4B67CA0A69159FC76DBFD` | Ed25519 (EdDSA, 255 bits), sign and certify | Ed25519 authentication; Curve25519 (cv25519) encryption | 4 | 2026-11-11 | 2028-11-10 |

(ran: `gpg --show-keys --with-colons` and `gpg --list-packets` on each `keys/*.asc` file with a throwaway `GNUPGHOME`, GnuPG 2.4.8; nothing was imported into any user keyring.)

The threshold is one: "Signatures required: 1." (read: `KEYS.md:46-53`; `docs/src/maintainers/releasing.md:326`).
The deployment scripts that install and update nodes build their own keyring from `lib/release-keys/` of the signed script release a host runs (read: `docs/src/maintainers/releasing.md:391`).
At the tn-node-deployment checkout examined (tag `scripts-v2.2.0`, commit `dd06c54`, 25 November 2026), that directory holds three Ed25519 keys: the two above and a third, `9D72ECBEE3AA983FA8671DA511423DE08DDE052C`, which is not in the shared allowlist (ran: `gpg --show-keys` on `lib/release-keys/*.asc`).
The scripts' own threshold is also one (read: `install.sh:66`, `update-scripts.sh:58-73` in tn-node-deployment).
Which script release the mainnet hosts run today is not verified.

**How an operator verifies a release** (read: `docs/src/maintainers/releasing.md:383-400`):

1. The scripts download `SHA256SUMS`, its detached signature `SHA256SUMS.asc`, `IMAGE_DIGEST` and the tarball from the GitHub release.
2. They run `gpgv` with the keyring of keys they ship, and accept the release when at least one signature is good and none is bad, expired or revoked.
3. `SHA256SUMS` must list exactly the image digest file, the node tarball and the network's `committee.yaml`, `genesis.yaml` and `parameters.yaml`, and the three chain-config hashes must equal the ones the script release pins.
4. The tarball and the image digest are checked against `SHA256SUMS`, and the image is pulled by digest from the network's repository.
5. A host that builds from source checks the release tag's signature by the same rule.

**What a forged release signature would allow.**
Anyone who can forge one signature from any key the scripts ship, and can also place files where the scripts download them, can make every host that updates install a node binary and image of their choosing (inferred from the steps above).
That binary runs with the validator's BLS key and could leak it, sign anything with it, or halt or split the network on every updated validator at once (inferred).
The chain-config files cannot be changed this way, because their hashes are pinned in the script release (read: `docs/src/maintainers/releasing.md:396-397`).
A forged signature on a script release, made by the same keys at the same threshold, could change those pins and the keyring itself (inferred from `update-scripts.sh:58-73`).
The forgery alone is not enough: the attacker also needs to publish to the GitHub release and the container registry, or to impersonate them to the host (item 10).
Ed25519 falls to a CRQC, the public keys are published in three repositories and in the installer, and a YubiKey does not help once the private key can be computed from the public one (inferred).

**What a post-quantum or hybrid release signature could use today.**

- The OpenPGP standard for post-quantum keys is RFC 9980, "Post-Quantum Cryptography in OpenPGP", a Proposed Standard published in June 2026 (source: <https://www.rfc-editor.org/info/rfc9980> and <https://datatracker.ietf.org/doc/draft-ietf-openpgp-pqc/>, page updated 2026-06-30, both opened 2026-12-03).
  It requires ML-DSA-65 combined with Ed25519 as a composite signature, recommends ML-DSA-87 with Ed448, and allows stand-alone SLH-DSA, a hash-based scheme (source: datatracker page).
- Its post-quantum signature algorithms work only in version 6 keys: "All PQ(/T) asymmetric algorithms are to be used only in v6 (and newer) keys and certificates" (source: rfc-editor page, section 3.5).
  The maintainer keys are version 4 (ran, above), so a post-quantum signature needs a new key, not a new subkey on the existing ones (inferred).
- GnuPG, whose `gpgv` the scripts run, supports post-quantum encryption (Kyber, ML-KEM) in its 2.5 series but not post-quantum signatures: "There is no support at present for PQC in signing/certifying algorithms" (source: <https://lists.gnupg.org/pipermail/gnupg-users/2026-April/068249.html>, 13 April 2026; <https://lists.gnupg.org/pipermail/gnupg-devel/2026-May/036269.html>, GnuPG 2.5.20 announcement, 13 May 2026).
  So today's scripts cannot check a post-quantum OpenPGP signature (inferred).
- The Sequoia OpenPGP library added RFC 9980 support in version 2.4.0, with the OpenSSL and Rust Crypto back ends (source: <https://gitlab.com/sequoia-pgp/sequoia/-/raw/main/openpgp/NEWS>; crates.io lists 2.4.0 on 2026-07-02 and 2.5.1 on 2026-12-01, <https://crates.io/api/v1/crates/sequoia-openpgp/versions>).
  Whether its `sq` command-line tool exposes this in a released version is not verified.
- OpenSSL 3.5.0, released on 8 April 2025, supports ML-KEM, ML-DSA and SLH-DSA (source: <https://openssl-library.org/news/openssl-3.5-notes/>).
- Whether any YubiKey model can hold a post-quantum signing key is not verified.

A hybrid release signature could keep today's Ed25519 OpenPGP signature over `SHA256SUMS`, which every deployed script checks, and add a second detached signature over the same file from a version 6 RFC 9980 key made with Sequoia, either the ML-DSA-65+Ed25519 composite or SLH-DSA (inferred design).
A plain ML-DSA or SLH-DSA signature made with OpenSSL 3.5 would also work, outside OpenPGP (inferred).
The scripts would then need a new signed script release that ships the post-quantum public key and requires both signatures, and a verifier for the second one on every host (inferred).
Until the scripts require it, the second signature protects only operators who check it by hand.

**The interim measure: publishing artefact digests through several channels.**
Publishing the SHA-256 of `SHA256SUMS`, of the image and of the installer through several independent channels (for example the release page, the project website, a signed announcement and a commit in the deployment repository) means a forger must alter every channel an operator compares, not just forge one signature (inferred).
SHA-256 itself is not the weak point here (inferred; hash functions are treated elsewhere in this report).
It does not solve four things (inferred):

- each channel is itself protected by classical keys (TLS certificates, account logins), so an attacker able to forge those can alter several channels;
- it works only if operators or their scripts actually compare, and today's scripts do not;
- it says nothing about who built the artefact, so it does not help if the build itself is compromised, unless the build is reproducible and others rebuild it;
- it is a stopgap with a short life: once signatures and TLS can be forged at scale, nothing in the chain of trust is post-quantum.

### 10. Transport and web trust

New operators install with `curl --proto '=https' --tlsv1.2 -fsSL https://install.telcoin.network | bash` (read: `install.sh:12-16` in tn-node-deployment).
That installer embeds the release keys and downloads the scripts from GitHub over HTTPS (read: `install.sh:1-10,29,378-379`).
So a new host's whole chain of trust starts with the TLS certificate of the installer's host; later updates are checked against the keys already installed (inferred).
Releases come from GitHub and images from the GitHub container registry (read: `docs/src/maintainers/releasing.md:390,398`), users and tools reach the chain through RPC endpoints over TLS, and operators reach their hosts with SSH keys (not verified per host).
These certificates and keys follow the wider internet's migration to post-quantum algorithms, which browser, operating-system, certificate-authority and SSH vendors set, not this project (inferred).
The one cheap step in the project's hands is to publish the installer's digest and the release key fingerprints through independent channels, as `KEYS.md:44` already suggests for the fingerprints (read).

### 11. "Harvest now, forge later"

"Harvest now, forge later" means recording public keys today and, once a CRQC exists, computing the matching private keys and signing with them.
Unlike recorded encrypted traffic, a recovered key is only dangerous if it still holds power on the day it is recovered.
What matters is therefore which keys are public now and will still be empowered then.

**Public already, whatever is done later:**

- the three release-signing Ed25519 public keys, in the shared allowlist, in the v1.0.0 `release/` submodule, in the deployment scripts' keyring and embedded in the installer, together with every release signature made so far (read and ran, item 9);
- the validators' BLS public keys, in `chain-configs/mainnet/committee.yaml` and in the registry's storage (read: `chain-configs/mainnet/committee.yaml:3-33`), which other parts of this report cover;
- every key that has signed a transaction or a Safe approval that was published, on this chain or on any other chain where the same address is used, including validator execution keys from their first staking transaction and validators' keys inside delegation signatures (inferred);
- the commit attestation key, through its transactions on adiri (inferred);
- TLS certificate keys and SSH host keys, which are public by design.

At genesis on 1 December 2026 at 23:59:17 UTC no ordinary account on this chain had sent a transaction: every owner account starts with nonce zero (ran: genesis timestamp `0x6b0f5f55` at `chain-configs/mainnet/genesis.yaml:21`; read: `:689-691` and the six like it).
What has been signed since genesis, and whether the same addresses have signed on other chains, was not checked.

**Not exposed by publication** (only a hash of the key is public, or there is no key at all):

- governance, validator-Safe and reserve-Safe owner keys that have never signed anything anywhere: genesis and the code publish only their addresses (read: `crates/config/src/node.rs:864-872`);
- the two bridge accounts, if they have never sent a transaction (not verified);
- the execution keys of validators not yet onboarded;
- accounts that have no private key at all: the system caller `0xff…fffe`, the governance Safe, the registry, Issuance, WorkerConfigs, the validator and reserve Safes and the precompiles, whose power comes from code and from their owners' keys.
  Taking one over without its owners would mean finding a key whose public-key hash equals a fixed address, a hash problem that quantum computers are not expected to make practical (inferred).

The second list is fragile: an owner key leaves it the first time it signs, and every governance action takes three.
The rotation practice in item 1 is the only way, with today's tools, to keep the empowered owners in that list (inferred).

### Ranking by consequence (assessment)

This ranking is an assessment, not a measured result.

1. **The governance owner keys, three of seven.**
   Through the governance Safe, the twenty validator and reserve Safes, ownership of the registry and WorkerConfigs, the mint and the fee income, they reach 99,999,983,000 of the 100,000,000,000 TEL and decide who validates.
   Nothing on chain stands in front of them, and the only recovery is a hard fork that itself depends on item 2.
2. **The release-signing keys, with the installer's TLS certificate.**
   One forged signature from any of three Ed25519 keys, with a way to deliver files, puts arbitrary code on every validator that updates.
   The consequence can equal item 1, and these keys are the most exposed: their public keys are already published.
   They rank second only because forging alone does not deliver a release.
3. **The bridge's verification and administration keys.**
   They can release or mint TEL on another chain for transfers that never happened, up to whatever the bridge holds or permits; the configuration is unknown from here.
4. **Validators' execution keys and delegation signatures.**
   Each reaches one validator's stake and committee seat; many forged at once could thin the committee.
5. **The commit attestation key.**
   It gates continuous integration, not releases.
6. **Transport and SSH keys.**
   They follow the wider internet's migration, and matter here mainly as the first link of item 2.

The system caller is not a key, and no issuer holds keys on mainnet at genesis.

### Not verified (Part C)

- Who holds the seven governance owner keys, on what hardware, and whether any of them has signed on any chain.
- Anything after genesis: governance transactions, guards or modules added, ownership transfers, contracts deployed (no chain was queried).
- The bridge's contracts, owner and delegate, DVN set and threshold, confirmations, rate limits, locked TEL, and who holds the two genesis bridge accounts.
- The signature schemes the DVNs use.
- Whether the published v1.0.0 binary was built without the `faucet` feature.
- Which script release mainnet hosts run, and why the scripts' keyring at `scripts-v2.2.0` holds a third key that is not in the shared allowlist.
- Whether the SaferSafes guard or a Zodiac delay contract has been deployed or tested on this chain, and the gas cost of verifying a post-quantum signature in Solidity.
- Whether Sequoia's `sq` tool exposes RFC 9980 keys in a released version, and whether any YubiKey can hold a post-quantum signing key.
- How the node selects committees, and so whether a pending exit can complete while ten validators fill ten seats.
- That the standard genesis contracts (Safe, ERC-4337, Permit2, CreateX, passkey signers) carry no owner key, contract by contract.
- The certificate algorithms of the installer host, GitHub, the container registry and the RPC endpoints, and operators' SSH key types.
- That each Safe execution publishes its signers' signatures, and that the attestation key's public key is on adiri; both are inferred from how these systems work, not checked on chain.
